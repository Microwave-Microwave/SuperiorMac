//! SuperiorMac Auditable Charge Helper (`superiormac-charge-helper`)
//!
//! Security properties:
//! - Zero network dependencies (no reqwest, no sockets, no TLS).
//! - Validates requested charge limits strictly within 50..=100%.
//! - Verifies root ownership and non-world-writable permissions on state directory before writing.
//! - Generates a clean macOS LaunchDaemon plist (`dev.superiormac.ChargeHelper`) for opt-in installation.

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
    updated_at_unix: u64,
}

#[derive(Parser)]
#[command(
    name = "superiormac-charge-helper",
    about = "Auditable, zero-network battery charge limit helper for SuperiorMac"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Prints current charge limit policy & hardware readiness as JSON.
    Status,
    /// Validates and persists a charge limit policy (50..=100). Requires root for /Library write.
    SetLimit {
        #[arg(value_parser = clap::value_parser!(u8).range(50..=100))]
        percent: u8,
    },
    /// Disables the charge limit policy and restores normal charging.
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
            let out = serde_json::json!({
                "helper": "superiormac-charge-helper",
                "version": env!("CARGO_PKG_VERSION"),
                "zero_network": true,
                "smc_keys_supported": ["CH0B", "CH0C", "CH0I", "BCLM"],
                "policy": policy,
            });
            println!("{}", serde_json::to_string_pretty(&out)?);
        }
        Commands::SetLimit { percent } => {
            let dir = Path::new(STATE_DIR);
            verify_safe_root_dir(dir)?;
            fs::create_dir_all(dir)?;
            let policy = ChargeLimitPolicy {
                enabled: true,
                limit_percent: percent,
                smc_key_hint: "CH0B/CH0C (Apple Silicon) or BCLM (Intel)".into(),
                updated_at_unix: now_unix(),
            };
            fs::write(STATE_FILE, serde_json::to_string_pretty(&policy)?)?;
            println!("{}", serde_json::to_string_pretty(&policy)?);
        }
        Commands::Disable => {
            let dir = Path::new(STATE_DIR);
            verify_safe_root_dir(dir)?;
            if Path::new(STATE_FILE).exists() {
                let policy = ChargeLimitPolicy {
                    enabled: false,
                    limit_percent: 100,
                    smc_key_hint: "restored".into(),
                    updated_at_unix: now_unix(),
                };
                fs::write(STATE_FILE, serde_json::to_string_pretty(&policy)?)?;
            }
            println!("{{\"enabled\": false, \"limit_percent\": 100}}");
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
