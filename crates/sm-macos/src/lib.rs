pub mod audio;
pub mod battery;
pub mod capture;
pub mod clipboard;
pub mod displays;
pub mod events;
pub mod helper;
pub mod multitouch;
pub mod permissions;
pub mod system;
pub mod windows;

use anyhow::{anyhow, Result};
use std::process::Command;

/// Helper to execute a macOS system command and capture stdout as UTF-8.
pub fn run_cmd(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program).args(args).output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(anyhow!(
            "{} exited with {}: {}",
            program,
            output.status,
            stderr
        ))
    }
}

/// Helper to run an AppleScript snippet safely via stdin (avoids shell escaping bugs).
pub fn run_osascript(script: &str) -> Result<String> {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = Command::new("/usr/bin/osascript")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(script.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(anyhow!(
            "osascript failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}
