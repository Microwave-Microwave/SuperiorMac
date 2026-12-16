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

/// Reads built-in display hardware brightness (0.0..=1.0) via macOS `DisplayServices.framework`.
pub fn get_display_brightness() -> Option<f32> {
    #[cfg(target_os = "macos")]
    {
        use std::ffi::{c_char, c_void, CString};

        #[link(name = "CoreGraphics", kind = "framework")]
        extern "C" {
            fn CGMainDisplayID() -> u32;
        }
        extern "C" {
            fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        }

        const RTLD_NOW: i32 = 2;
        unsafe {
            let path = CString::new(
                "/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices",
            )
            .ok()?;
            let handle = dlopen(path.as_ptr(), RTLD_NOW);
            if handle.is_null() {
                return None;
            }
            let sym = CString::new("DisplayServicesGetBrightness").ok()?;
            let ptr = dlsym(handle, sym.as_ptr());
            if ptr.is_null() {
                return None;
            }
            let get_fn: extern "C" fn(u32, *mut f32) -> i32 = std::mem::transmute(ptr);
            let mut val: f32 = -1.0;
            if get_fn(CGMainDisplayID(), &mut val) == 0 && (0.0..=1.0).contains(&val) {
                return Some(val);
            }
        }
        None
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Sets built-in display hardware brightness smoothly (0.0..=1.0) via `DisplayServices.framework`.
pub fn set_display_brightness(level: f32) -> Result<f32> {
    let clamped = level.clamp(0.02, 1.0);
    #[cfg(target_os = "macos")]
    {
        use std::ffi::{c_char, c_void, CString};

        #[link(name = "CoreGraphics", kind = "framework")]
        extern "C" {
            fn CGMainDisplayID() -> u32;
        }
        extern "C" {
            fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
            fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        }

        const RTLD_NOW: i32 = 2;
        unsafe {
            let path = CString::new(
                "/System/Library/PrivateFrameworks/DisplayServices.framework/DisplayServices",
            )?;
            let handle = dlopen(path.as_ptr(), RTLD_NOW);
            if !handle.is_null() {
                let sym = CString::new("DisplayServicesSetBrightness")?;
                let ptr = dlsym(handle, sym.as_ptr());
                if !ptr.is_null() {
                    let set_fn: extern "C" fn(u32, f32) -> i32 = std::mem::transmute(ptr);
                    if set_fn(CGMainDisplayID(), clamped) == 0 {
                        return Ok(clamped);
                    }
                }
            }
        }
    }
    Ok(clamped)
}

/// Adjusts built-in display brightness step smoothly via native DisplayServices (fallback to System Events).
pub fn nudge_brightness(up: bool) -> Result<()> {
    if let Some(cur) = get_display_brightness() {
        let next = if up { cur + 0.0625 } else { cur - 0.0625 };
        if set_display_brightness(next).is_ok() {
            return Ok(());
        }
    }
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
