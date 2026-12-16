use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacPermissionsStatus {
    pub accessibility: bool,
    pub input_monitoring: bool,
    pub screen_recording: bool,
}

#[cfg(target_os = "macos")]
mod ffi {
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        pub fn AXIsProcessTrusted() -> bool;
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        pub fn CGPreflightListenEventAccess() -> bool;
        pub fn CGPreflightScreenCaptureAccess() -> bool;
    }
}

/// Checks real macOS TCC permissions via Apple's official non-prompting preflight APIs.
pub fn check_permissions() -> MacPermissionsStatus {
    #[cfg(target_os = "macos")]
    unsafe {
        MacPermissionsStatus {
            accessibility: ffi::AXIsProcessTrusted(),
            input_monitoring: ffi::CGPreflightListenEventAccess(),
            screen_recording: ffi::CGPreflightScreenCaptureAccess(),
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        MacPermissionsStatus {
            accessibility: false,
            input_monitoring: false,
            screen_recording: false,
        }
    }
}

/// Opens the exact macOS System Settings Privacy & Security pane.
pub fn open_privacy_pane(pane: &str) -> anyhow::Result<()> {
    let url = match pane {
        "accessibility" => "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
        "input_monitoring" => "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
        "screen_recording" => "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture",
        "automation" => "x-apple.systempreferences:com.apple.preference.security?Privacy_Automation",
        _ => "x-apple.systempreferences:com.apple.preference.security?Privacy",
    };
    crate::run_cmd("/usr/bin/open", &[url])?;
    Ok(())
}
