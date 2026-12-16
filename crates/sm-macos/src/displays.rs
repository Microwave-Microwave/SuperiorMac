use crate::run_cmd;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub resolution: String,
    pub is_builtin: bool,
    pub is_retina: bool,
    pub is_main: bool,
    pub connection_type: String,
}

/// Lists all connected macOS displays via `system_profiler SPDisplaysDataType -json`.
pub fn list_displays() -> Result<Vec<DisplayInfo>> {
    let raw = run_cmd("/usr/sbin/system_profiler", &["SPDisplaysDataType", "-json"])?;
    let val: serde_json::Value = serde_json::from_str(&raw)?;
    let mut out = Vec::new();

    if let Some(gpus) = val.get("SPDisplaysDataType").and_then(|v| v.as_array()) {
        for gpu in gpus {
            if let Some(ndrv) = gpu.get("spdisplays_ndrvs").and_then(|v| v.as_array()) {
                for (idx, d) in ndrv.iter().enumerate() {
                    let name = d
                        .get("_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Display")
                        .to_string();
                    let resolution = d
                        .get("_spdisplays_resolution")
                        .or_else(|| d.get("spdisplays_resolution"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("Unknown")
                        .to_string();
                    let conn = d
                        .get("spdisplays_connection_type")
                        .and_then(|v| v.as_str())
                        .unwrap_or("internal")
                        .to_string();
                    let is_builtin = conn.contains("internal")
                        || d.get("spdisplays_display_type")
                            .and_then(|v| v.as_str())
                            .map(|s| s.contains("built-in") || s.contains("liquidretina"))
                            .unwrap_or(false);
                    let is_retina = resolution.contains("Retina")
                        || d.get("spdisplays_pixelresolution")
                            .and_then(|v| v.as_str())
                            .map(|s| s.contains("Retina"))
                            .unwrap_or(false);
                    let is_main = d
                        .get("spdisplays_main")
                        .and_then(|v| v.as_str())
                        .map(|s| s == "spdisplays_yes")
                        .unwrap_or(idx == 0);

                    out.push(DisplayInfo {
                        id: format!("display-{}", idx),
                        name,
                        resolution,
                        is_builtin,
                        is_retina,
                        is_main,
                        connection_type: conn,
                    });
                }
            }
        }
    }

    Ok(out)
}

/// Adjusts built-in display brightness step via macOS system key events (no private entitlement required).
pub fn nudge_brightness(up: bool) -> Result<()> {
    let key_code = if up { 144 } else { 145 };
    crate::run_osascript(&format!(
        "tell application \"System Events\" to key code {}",
        key_code
    ))?;
    Ok(())
}

/// Checks if macOS Dark Mode is currently active.
pub fn is_dark_mode() -> bool {
    run_cmd("/usr/bin/defaults", &["read", "-g", "AppleInterfaceStyle"])
        .map(|s| s.eq_ignore_ascii_case("Dark"))
        .unwrap_or(false)
}

/// Toggles macOS Dark Mode cleanly via System Events.
pub fn toggle_dark_mode() -> Result<bool> {
    let out = crate::run_osascript(
        r#"tell application "System Events"
            tell appearance preferences
                set dark mode to not dark mode
                return dark mode
            end tell
        end tell"#,
    )?;
    Ok(out.trim().eq_ignore_ascii_case("true"))
}
