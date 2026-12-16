use crate::{run_cmd, run_osascript};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Child, Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSnapshot {
    pub hostname: String,
    pub os_version: String,
    pub arch: String,
    pub cpu_usage_pct: f32,
    pub cpu_cores: usize,
    pub memory_used_gb: f64,
    pub memory_total_gb: f64,
    pub memory_pct: f32,
    pub disk_used_gb: f64,
    pub disk_total_gb: f64,
    pub disk_pct: f32,
    pub uptime_secs: u64,
    pub dark_mode: bool,
    pub desktop_icons_hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEventItem {
    pub title: String,
    pub start: String,
    pub calendar: String,
}

/// Reads real-time CPU, RAM, disk, uptime, and OS info via `sysinfo`.
pub fn read_system_snapshot() -> SystemSnapshot {
    use sysinfo::{Disks, System};
    let mut sys = System::new_all();
    sys.refresh_cpu_usage();
    std::thread::sleep(std::time::Duration::from_millis(80));
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let cpu_usage_pct = (sys.global_cpu_usage() * 10.0).round() / 10.0;
    let cpu_cores = sys.cpus().len();
    let mem_total = sys.total_memory() as f64 / 1_073_741_824.0;
    let mem_used = sys.used_memory() as f64 / 1_073_741_824.0;
    let mem_pct = if mem_total > 0.0 {
        ((mem_used / mem_total) * 1000.0).round() as f32 / 10.0
    } else {
        0.0
    };

    let disks = Disks::new_with_refreshed_list();
    let (disk_used, disk_total) = disks
        .iter()
        .find(|d| d.mount_point() == Path::new("/"))
        .map(|d| {
            let total = d.total_space() as f64 / 1_000_000_000.0;
            let avail = d.available_space() as f64 / 1_000_000_000.0;
            ((total - avail).max(0.0), total)
        })
        .unwrap_or((0.0, 0.0));
    let disk_pct = if disk_total > 0.0 {
        ((disk_used / disk_total) * 1000.0).round() as f32 / 10.0
    } else {
        0.0
    };

    let os_version = System::long_os_version().unwrap_or_else(|| "macOS".to_string());
    let hostname = System::host_name().unwrap_or_else(|| "Mac".to_string());

    SystemSnapshot {
        hostname,
        os_version,
        arch: std::env::consts::ARCH.to_string(),
        cpu_usage_pct,
        cpu_cores,
        memory_used_gb: (mem_used * 100.0).round() / 100.0,
        memory_total_gb: (mem_total * 100.0).round() / 100.0,
        memory_pct: mem_pct,
        disk_used_gb: (disk_used * 10.0).round() / 10.0,
        disk_total_gb: (disk_total * 10.0).round() / 10.0,
        disk_pct,
        uptime_secs: System::uptime(),
        dark_mode: crate::displays::is_dark_mode(),
        desktop_icons_hidden: are_desktop_icons_hidden(),
    }
}

/// Checks whether Finder desktop icons are hidden (Screen Share Shield).
pub fn are_desktop_icons_hidden() -> bool {
    run_cmd("/usr/bin/defaults", &["read", "com.apple.finder", "CreateDesktop"])
        .map(|s| s.eq_ignore_ascii_case("false") || s == "0")
        .unwrap_or(false)
}

/// Hides or restores macOS Desktop icons cleanly (Screen Share Shield).
pub fn set_desktop_icons_hidden(hidden: bool) -> Result<()> {
    let val = if hidden { "false" } else { "true" };
    run_cmd(
        "/usr/bin/defaults",
        &["write", "com.apple.finder", "CreateDesktop", "-bool", val],
    )?;
    let _ = run_cmd("/usr/bin/killall", &["Finder"]);
    Ok(())
}

/// Spawns Apple's native `/usr/bin/caffeinate` sleep assertion (auto-cleans on drop/kill).
pub fn spawn_caffeinate(minutes: Option<u64>, watch_pid: Option<u32>) -> Result<Child> {
    let mut cmd = Command::new("/usr/bin/caffeinate");
    cmd.args(["-d", "-i", "-m"]);
    if let Some(m) = minutes {
        cmd.args(["-t", &(m * 60).to_string()]);
    }
    if let Some(pid) = watch_pid {
        cmd.args(["-w", &pid.to_string()]);
    }
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    Ok(cmd.spawn()?)
}

/// Displays a native macOS Notification Center banner.
pub fn send_notification(title: &str, body: &str) -> Result<()> {
    let t = title.replace('"', "\\\"");
    let b = body.replace('"', "\\\"");
    run_osascript(&format!(
        "display notification \"{}\" with title \"{}\"",
        b, t
    ))?;
    Ok(())
}

/// Moves a file or folder safely to macOS Trash via Finder (never hard-deletes).
pub fn move_to_trash(path: &Path) -> Result<()> {
    let abs = std::fs::canonicalize(path)?;
    let p = abs.to_string_lossy().replace('"', "\\\"");
    run_osascript(&format!(
        "tell application \"Finder\" to delete POSIX file \"{}\"",
        p
    ))?;
    Ok(())
}

/// Enables or resets macOS native Caps Lock -> F18 (Hyper Key) remapping via `/usr/bin/hidutil`.
pub fn set_hyper_key_enabled(enabled: bool) -> Result<()> {
    let payload = if enabled {
        r#"{"UserKeyMapping":[{"HIDKeyboardModifierMappingSrc":0x700000039,"HIDKeyboardModifierMappingDst":0x70000006D}]}"#
    } else {
        r#"{"UserKeyMapping":[]}"#
    };
    run_cmd("/usr/bin/hidutil", &["property", "--set", payload])?;
    Ok(())
}

/// Reveals a file in Finder.
pub fn reveal_in_finder(path: &Path) -> Result<()> {
    run_cmd("/usr/bin/open", &["-R", &path.to_string_lossy()])?;
    Ok(())
}

/// Checks if a CLI tool exists on PATH.
pub fn command_exists(name: &str) -> bool {
    Command::new("/usr/bin/which")
        .arg(name)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Opens a native macOS Finder file or folder picker dialog and returns the selected POSIX path.
pub fn pick_file_dialog(prompt: &str, extensions: &[String], directory: bool) -> Result<Option<String>> {
    let safe_prompt = prompt.replace('"', "\\\"");
    let script = if directory {
        format!(
            "try\nreturn POSIX path of (choose folder with prompt \"{}\")\non error number -128\nreturn \"\"\nend try",
            safe_prompt
        )
    } else if extensions.is_empty() {
        format!(
            "try\nreturn POSIX path of (choose file with prompt \"{}\")\non error number -128\nreturn \"\"\nend try",
            safe_prompt
        )
    } else {
        let ext_list = extensions
            .iter()
            .map(|e| format!("\"{}\"", e.trim_start_matches('.').replace('"', "")))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "try\nreturn POSIX path of (choose file of type {{{}}} with prompt \"{}\")\non error number -128\nreturn \"\"\nend try",
            ext_list, safe_prompt
        )
    };
    let out = run_osascript(&script)?;
    let trimmed = out.trim();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        Ok(Some(trimmed.to_string()))
    }
}
