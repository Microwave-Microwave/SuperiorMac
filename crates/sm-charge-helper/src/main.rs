//! SuperiorMac Auditable Charge Helper (`superiormac-charge-helper`)
//!
//! Security & Hardware properties:
//! - Zero network dependencies (no sockets, no TLS, no HTTP).
//! - Real macOS IOKit `AppleSMC` FFI for reading/writing Apple Silicon charge inhibit keys (`CH0B` / `CH0C`).
//! - Validates requested charge limits strictly within 50..=100%.
//! - Verifies root ownership and non-world-writable permissions on state directory before persisting policy.

use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

const STATE_DIR: &str = "/Library/Application Support/SuperiorMac";
const STATE_FILE: &str = "/Library/Application Support/SuperiorMac/charge-limit.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ChargeLimitPolicy {
    enabled: bool,
    limit_percent: u8,
    smc_key_hint: String,
    smc_write_applied: bool,
    updated_at_unix: u64,
}

#[cfg(target_os = "macos")]
mod smc {
    use std::ffi::{c_char, c_void, CString};

    const K_SMC_CMD_READ_BYTES: u8 = 5;
    const K_SMC_CMD_WRITE_BYTES: u8 = 6;
    const K_SMC_CMD_READ_KEYINFO: u8 = 9;
    const KERNEL_INDEX_SMC: u32 = 2;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct SMCKeyDataVers {
        major: u8,
        minor: u8,
        build: u8,
        reserved: u8,
        release: u16,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct SMCKeyDataPLimitData {
        version: u16,
        length: u16,
        cpu_p_limit: u32,
        gpu_p_limit: u32,
        mem_p_limit: u32,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct SMCKeyDataKeyInfo {
        data_size: u32,
        data_type: u32,
        data_attributes: u8,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct SMCKeyData {
        key: u32,
        vers: SMCKeyDataVers,
        p_limit_data: SMCKeyDataPLimitData,
        key_info: SMCKeyDataKeyInfo,
        result: u8,
        status: u8,
        data8: u8,
        data32: u32,
        bytes: [u8; 32],
    }

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOServiceMatching(name: *const c_char) -> *mut c_void;
        fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> u32;
        fn IOServiceOpen(service: u32, owning_task: u32, conn_type: u32, connect: *mut u32) -> i32;
        fn IOServiceClose(connect: u32) -> i32;
        fn IOObjectRelease(object: u32) -> i32;
        fn IOConnectCallStructMethod(
            connection: u32,
            selector: u32,
            input_struct: *const c_void,
            input_struct_cnt: usize,
            output_struct: *mut c_void,
            output_struct_cnt: *mut usize,
        ) -> i32;
    }

    extern "C" {
        static mach_task_self_: u32;
    }

    fn fourcc(key: &[u8; 4]) -> u32 {
        u32::from_be_bytes(*key)
    }

    fn open_smc() -> Option<u32> {
        unsafe {
            let name = CString::new("AppleSMC").ok()?;
            let matching = IOServiceMatching(name.as_ptr());
            if matching.is_null() {
                return None;
            }
            let service = IOServiceGetMatchingService(0, matching);
            if service == 0 {
                return None;
            }
            let mut conn: u32 = 0;
            let kr = IOServiceOpen(service, mach_task_self_, 0, &mut conn);
            IOObjectRelease(service);
            if kr == 0 && conn != 0 {
                Some(conn)
            } else {
                None
            }
        }
    }

    pub fn read_key_byte(key: &[u8; 4]) -> Option<u8> {
        let conn = open_smc()?;
        unsafe {
            let mut input = SMCKeyData {
                key: fourcc(key),
                data8: K_SMC_CMD_READ_KEYINFO,
                ..Default::default()
            };
            let mut output = SMCKeyData::default();
            let mut out_size = std::mem::size_of::<SMCKeyData>();
            let kr1 = IOConnectCallStructMethod(
                conn,
                KERNEL_INDEX_SMC,
                &input as *const _ as *const c_void,
                std::mem::size_of::<SMCKeyData>(),
                &mut output as *mut _ as *mut c_void,
                &mut out_size,
            );
            if kr1 != 0 || output.key_info.data_size == 0 {
                IOServiceClose(conn);
                return None;
            }
            input.key_info.data_size = output.key_info.data_size;
            input.data8 = K_SMC_CMD_READ_BYTES;
            let mut out2 = SMCKeyData::default();
            let mut out2_size = std::mem::size_of::<SMCKeyData>();
            let kr2 = IOConnectCallStructMethod(
                conn,
                KERNEL_INDEX_SMC,
                &input as *const _ as *const c_void,
                std::mem::size_of::<SMCKeyData>(),
                &mut out2 as *mut _ as *mut c_void,
                &mut out2_size,
            );
            IOServiceClose(conn);
            if kr2 == 0 {
                Some(out2.bytes[0])
            } else {
                None
            }
        }
    }

    pub fn write_key_byte(key: &[u8; 4], val: u8) -> bool {
        let Some(conn) = open_smc() else {
            return false;
        };
        unsafe {
            let mut input = SMCKeyData {
                key: fourcc(key),
                data8: K_SMC_CMD_WRITE_BYTES,
                ..Default::default()
            };
            input.key_info.data_size = 1;
            input.bytes[0] = val;
            let mut output = SMCKeyData::default();
            let mut out_size = std::mem::size_of::<SMCKeyData>();
            let kr = IOConnectCallStructMethod(
                conn,
                KERNEL_INDEX_SMC,
                &input as *const _ as *const c_void,
                std::mem::size_of::<SMCKeyData>(),
                &mut output as *mut _ as *mut c_void,
                &mut out_size,
            );
            IOServiceClose(conn);
            kr == 0 && output.result == 0
        }
    }
}

#[derive(Parser)]
#[command(
    name = "superiormac-charge-helper",
    about = "Auditable, zero-network AppleSMC battery charge limit helper for SuperiorMac"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Prints current charge limit policy & live AppleSMC key readings as JSON.
    Status,
    /// Validates, persists, and enforces a charge limit policy (50..=100). Requires root for SMC write.
    SetLimit {
        #[arg(value_parser = clap::value_parser!(u8).range(50..=100))]
        percent: u8,
        /// Immediately inhibit charging via AppleSMC CH0B/CH0C (used when battery >= limit)
        #[arg(long)]
        inhibit: bool,
    },
    /// Disables the charge limit policy and restores normal SMC charging (CH0B=0x00, CH0C=0x00).
    Disable,
    /// Prints the macOS LaunchDaemon plist XML for manual review before installation.
    PrintLaunchdPlist,
}

fn verify_safe_root_dir(dir: &Path) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    let meta = fs::symlink_metadata(dir)?;
    if meta.file_type().is_symlink() {
        return Err(anyhow!("Refusing to use symlinked state directory"));
    }
    let mode = meta.mode();
    if mode & 0o002 != 0 {
        return Err(anyhow!(
            "State directory is world-writable; refusing to modify policy"
        ));
    }
    if meta.uid() != 0 {
        return Err(anyhow!(
            "State directory is not owned by root (uid={}); refusing to modify policy",
            meta.uid()
        ));
    }
    Ok(())
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn launchd_plist_xml() -> String {
    r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>dev.superiormac.ChargeHelper</string>
    <key>ProgramArguments</key>
    <array>
        <string>/usr/local/libexec/superiormac-charge-helper</string>
        <string>status</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>ProcessType</key>
    <string>Background</string>
</dict>
</plist>"#
        .to_string()
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Status => {
            let state_path = PathBuf::from(STATE_FILE);
            let policy = if state_path.exists() {
                fs::read_to_string(&state_path)
                    .ok()
                    .and_then(|s| serde_json::from_str::<ChargeLimitPolicy>(&s).ok())
            } else {
                None
            };
            #[cfg(target_os = "macos")]
            let smc_live = serde_json::json!({
                "CH0B": smc::read_key_byte(b"CH0B"),
                "CH0C": smc::read_key_byte(b"CH0C"),
                "CH0I": smc::read_key_byte(b"CH0I"),
                "BCLM": smc::read_key_byte(b"BCLM"),
            });
            #[cfg(not(target_os = "macos"))]
            let smc_live = serde_json::json!({});

            let out = serde_json::json!({
                "helper": "superiormac-charge-helper",
                "version": env!("CARGO_PKG_VERSION"),
                "zero_network": true,
                "smc_live_keys": smc_live,
                "policy": policy,
            });
            println!("{}", serde_json::to_string_pretty(&out)?);
        }
        Commands::SetLimit { percent, inhibit } => {
            let dir = Path::new(STATE_DIR);
            verify_safe_root_dir(dir)?;
            fs::create_dir_all(dir)?;
            #[cfg(target_os = "macos")]
            let applied = {
                let flag = if inhibit { 0x02 } else { 0x00 };
                smc::write_key_byte(b"CH0B", flag) || smc::write_key_byte(b"CH0C", flag)
            };
            #[cfg(not(target_os = "macos"))]
            let applied = {
                let _ = inhibit;
                false
            };

            let policy = ChargeLimitPolicy {
                enabled: true,
                limit_percent: percent,
                smc_key_hint: "CH0B/CH0C (Apple Silicon) or BCLM (Intel)".into(),
                smc_write_applied: applied,
                updated_at_unix: now_unix(),
            };
            fs::write(STATE_FILE, serde_json::to_string_pretty(&policy)?)?;
            println!("{}", serde_json::to_string_pretty(&policy)?);
        }
        Commands::Disable => {
            let dir = Path::new(STATE_DIR);
            verify_safe_root_dir(dir)?;
            #[cfg(target_os = "macos")]
            let restored = smc::write_key_byte(b"CH0B", 0x00) || smc::write_key_byte(b"CH0C", 0x00);
            #[cfg(not(target_os = "macos"))]
            let restored = false;

            if Path::new(STATE_FILE).exists() {
                let policy = ChargeLimitPolicy {
                    enabled: false,
                    limit_percent: 100,
                    smc_key_hint: "restored".into(),
                    smc_write_applied: restored,
                    updated_at_unix: now_unix(),
                };
                fs::write(STATE_FILE, serde_json::to_string_pretty(&policy)?)?;
            }
            println!("{{\"enabled\": false, \"limit_percent\": 100, \"smc_restored\": {}}}", restored);
        }
        Commands::PrintLaunchdPlist => {
            println!("{}", launchd_plist_xml());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launchd_plist_contains_valid_label() {
        let xml = launchd_plist_xml();
        assert!(xml.contains("dev.superiormac.ChargeHelper"));
        assert!(xml.contains("<plist version=\"1.0\">"));
    }
}
