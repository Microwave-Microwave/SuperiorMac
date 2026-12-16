use crate::run_osascript;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowInfo {
    pub app_name: String,
    pub bundle_id: String,
    pub title: String,
    pub pid: i32,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub is_frontmost: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SnapLayout {
    LeftHalf,
    RightHalf,
    TopHalf,
    BottomHalf,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    LeftThird,
    CenterThird,
    RightThird,
    LeftTwoThirds,
    RightTwoThirds,
    Maximize,
    Center,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppShortcutItem {
    pub menu: String,
    pub title: String,
    pub shortcut: String,
}

/// Computes target window coordinates for any SnapLayout on a given screen frame + gap.
pub fn compute_snap_rect(screen: &ScreenRect, layout: SnapLayout, gap: i32) -> ScreenRect {
    let gx = screen.x + gap;
    let gy = screen.y + gap;
    let gw = (screen.width - gap * 2).max(200);
    let gh = (screen.height - gap * 2).max(200);
    let half_w = (gw - gap) / 2;
    let half_h = (gh - gap) / 2;
    let third_w = (gw - gap * 2) / 3;

    match layout {
        SnapLayout::LeftHalf => ScreenRect { x: gx, y: gy, width: half_w, height: gh },
        SnapLayout::RightHalf => ScreenRect { x: gx + half_w + gap, y: gy, width: half_w, height: gh },
        SnapLayout::TopHalf => ScreenRect { x: gx, y: gy, width: gw, height: half_h },
        SnapLayout::BottomHalf => ScreenRect { x: gx, y: gy + half_h + gap, width: gw, height: half_h },
        SnapLayout::TopLeft => ScreenRect { x: gx, y: gy, width: half_w, height: half_h },
        SnapLayout::TopRight => ScreenRect { x: gx + half_w + gap, y: gy, width: half_w, height: half_h },
        SnapLayout::BottomLeft => ScreenRect { x: gx, y: gy + half_h + gap, width: half_w, height: half_h },
        SnapLayout::BottomRight => ScreenRect { x: gx + half_w + gap, y: gy + half_h + gap, width: half_w, height: half_h },
        SnapLayout::LeftThird => ScreenRect { x: gx, y: gy, width: third_w, height: gh },
        SnapLayout::CenterThird => ScreenRect { x: gx + third_w + gap, y: gy, width: third_w, height: gh },
        SnapLayout::RightThird => ScreenRect { x: gx + (third_w + gap) * 2, y: gy, width: third_w, height: gh },
        SnapLayout::LeftTwoThirds => ScreenRect { x: gx, y: gy, width: third_w * 2 + gap, height: gh },
        SnapLayout::RightTwoThirds => ScreenRect { x: gx + third_w + gap, y: gy, width: third_w * 2 + gap, height: gh },
        SnapLayout::Maximize => ScreenRect { x: gx, y: gy, width: gw, height: gh },
        SnapLayout::Center => {
            let cw = (gw as f32 * 0.72) as i32;
            let ch = (gh as f32 * 0.78) as i32;
            ScreenRect {
                x: gx + (gw - cw) / 2,
                y: gy + (gh - ch) / 2,
                width: cw,
                height: ch,
            }
        }
    }
}

/// Gets the primary desktop visible bounds (below menu bar).
pub fn get_main_screen_bounds() -> ScreenRect {
    if let Ok(raw) = run_osascript(
        r#"tell application "Finder" to get bounds of window of desktop"#,
    ) {
        let nums: Vec<i32> = raw
            .split(',')
            .filter_map(|s| s.trim().parse::<i32>().ok())
            .collect();
        if nums.len() == 4 {
            // Reserve 28px top menu bar height
            return ScreenRect {
                x: nums[0],
                y: nums[1] + 28,
                width: nums[2] - nums[0],
                height: (nums[3] - nums[1] - 28).max(400),
            };
        }
    }
    ScreenRect { x: 0, y: 28, width: 1440, height: 872 }
}

/// Returns running GUI apps via NSWorkspace / System Events.
pub fn list_running_windows() -> Vec<WindowInfo> {
    let mut results = Vec::new();
    let script = r#"
        tell application "System Events"
            set frontName to name of first application process whose frontmost is true
            set outLines to ""
            repeat with p in (every application process whose background only is false)
                set pname to name of p
                set pbid to ""
                try
                    set pbid to bundle identifier of p
                end try
                set ppid to unix id of p
                set isFront to (pname is frontName)
                set wtitle to pname
                set wx to 0
                set wy to 0
                set ww to 0
                set wh to 0
                try
                    if (count of windows of p) > 0 then
                        set w to front window of p
                        set wtitle to name of w
                        set {wx, wy} to position of w
                        set {ww, wh} to size of w
                    end if
                end try
                set outLines to outLines & pname & "||" & pbid & "||" & wtitle & "||" & ppid & "||" & wx & "||" & wy & "||" & ww & "||" & wh & "||" & isFront & linefeed
            end repeat
            return outLines
        end tell
    "#;

    if let Ok(raw) = run_osascript(script) {
        for line in raw.lines() {
            let parts: Vec<&str> = line.split("||").collect();
            if parts.len() >= 9 {
                results.push(WindowInfo {
                    app_name: parts[0].to_string(),
                    bundle_id: parts[1].to_string(),
                    title: parts[2].to_string(),
                    pid: parts[3].parse().unwrap_or(0),
                    x: parts[4].parse().unwrap_or(0),
                    y: parts[5].parse().unwrap_or(0),
                    width: parts[6].parse().unwrap_or(0),
                    height: parts[7].parse().unwrap_or(0),
                    is_frontmost: parts[8].trim().eq_ignore_ascii_case("true"),
                });
            }
        }
    }
    results
}

/// Gets the frontmost application's bundle identifier using native AppKit (`NSWorkspace`).
pub fn frontmost_app_bundle_id() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::NSWorkspace;
        let ws = NSWorkspace::sharedWorkspace();
        if let Some(app) = ws.frontmostApplication() {
            if let Some(bid) = app.bundleIdentifier() {
                return Some(bid.to_string());
            }
        }
        None
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Snaps the frontmost window (or a specific app's front window) to a target rectangle via Accessibility.
pub fn set_window_rect(app_name: Option<&str>, rect: &ScreenRect) -> Result<()> {
    let target = match app_name {
        Some(name) if !name.is_empty() => format!("process \"{}\"", name.replace('"', "\\\"")),
        _ => "first application process whose frontmost is true".to_string(),
    };
    let script = format!(
        r#"tell application "System Events"
            tell {target}
                if (count of windows) > 0 then
                    set position of front window to {{{x}, {y}}}
                    set size of front window to {{{w}, {h}}}
                end if
            end tell
        end tell"#,
        target = target,
        x = rect.x,
        y = rect.y,
        w = rect.width,
        h = rect.height
    );
    run_osascript(&script)?;
    Ok(())
}

/// Activates (focuses) an application by name.
pub fn activate_app(app_name: &str) -> Result<()> {
    let safe = app_name.replace('"', "\\\"");
    run_osascript(&format!("tell application \"{}\" to activate", safe))?;
    Ok(())
}

/// Quits an application cleanly by name.
pub fn quit_app(app_name: &str) -> Result<()> {
    let safe = app_name.replace('"', "\\\"");
    run_osascript(&format!("tell application \"{}\" to quit", safe))?;
    Ok(())
}

/// Lists installed macOS apps from `/Applications`, `/System/Applications`, and `~/Applications`.
pub fn list_installed_apps() -> Vec<(String, String)> {
    let mut apps = Vec::new();
    let mut dirs_to_scan = vec![
        std::path::PathBuf::from("/Applications"),
        std::path::PathBuf::from("/System/Applications"),
    ];
    if let Some(home) = dirs::home_dir() {
        dirs_to_scan.push(home.join("Applications"));
    }

    for dir in dirs_to_scan {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) == Some("app") {
                    if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                        apps.push((stem.to_string(), path.to_string_lossy().to_string()));
                    }
                }
            }
        }
    }
    apps.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    apps.dedup_by(|a, b| a.0 == b.0);
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snap_rect_calculations() {
        let screen = ScreenRect { x: 0, y: 28, width: 1440, height: 872 };
        let left = compute_snap_rect(&screen, SnapLayout::LeftHalf, 8);
        let right = compute_snap_rect(&screen, SnapLayout::RightHalf, 8);
        assert_eq!(left.x, 8);
        assert_eq!(left.width, right.width);
        assert_eq!(right.x, left.x + left.width + 8);
    }
}
