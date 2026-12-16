use serde::{Deserialize, Serialize};
use sm_macos::windows::{ScreenRect, SnapLayout};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScrollingStripState {
    pub active_index: usize,
    pub width_percent: u8,
    pub columns: Vec<String>,
}

impl Default for ScrollingStripState {
    fn default() -> Self {
        Self {
            active_index: 0,
            width_percent: 50,
            columns: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutCheatItem {
    pub category: String,
    pub action: String,
    pub keys: String,
}

pub fn parse_snap_layout(name: &str) -> Option<SnapLayout> {
    match name.trim().to_lowercase().replace('-', "_").as_str() {
        "left" | "left_half" => Some(SnapLayout::LeftHalf),
        "right" | "right_half" => Some(SnapLayout::RightHalf),
        "top" | "top_half" => Some(SnapLayout::TopHalf),
        "bottom" | "bottom_half" => Some(SnapLayout::BottomHalf),
        "top_left" => Some(SnapLayout::TopLeft),
        "top_right" => Some(SnapLayout::TopRight),
        "bottom_left" => Some(SnapLayout::BottomLeft),
        "bottom_right" => Some(SnapLayout::BottomRight),
        "left_third" => Some(SnapLayout::LeftThird),
        "center_third" => Some(SnapLayout::CenterThird),
        "right_third" => Some(SnapLayout::RightThird),
        "left_two_thirds" => Some(SnapLayout::LeftTwoThirds),
        "right_two_thirds" => Some(SnapLayout::RightTwoThirds),
        "maximize" | "full" => Some(SnapLayout::Maximize),
        "center" => Some(SnapLayout::Center),
        _ => None,
    }
}

/// Computes a PaperWM/niri-style scrolling column rect for a given width percentage (33, 50, 66, 80, 100).
pub fn compute_scrolling_column_rect(screen: &ScreenRect, width_pct: u8, gap: i32) -> ScreenRect {
    let pct = width_pct.clamp(25, 100) as f32 / 100.0;
    let usable_w = (screen.width - gap * 2).max(320);
    let col_w = ((usable_w as f32) * pct) as i32;
    ScreenRect {
        x: screen.x + (screen.width - col_w) / 2,
        y: screen.y + gap,
        width: col_w,
        height: (screen.height - gap * 2).max(240),
    }
}

pub fn built_in_cheatsheet() -> Vec<ShortcutCheatItem> {
    vec![
        ShortcutCheatItem { category: "SuperiorMac".into(), action: "Open Command Bar".into(), keys: "⌥ Space".into() },
        ShortcutCheatItem { category: "SuperiorMac".into(), action: "Clipboard History".into(), keys: "⌘ ⇧ V".into() },
        ShortcutCheatItem { category: "SuperiorMac".into(), action: "Window Switcher".into(), keys: "⌥ Tab".into() },
        ShortcutCheatItem { category: "SuperiorMac".into(), action: "Snap Left / Right Half".into(), keys: "⌃ ⌥ ← / →".into() },
        ShortcutCheatItem { category: "SuperiorMac".into(), action: "Maximize Window".into(), keys: "⌃ ⌥ ↩".into() },
        ShortcutCheatItem { category: "SuperiorMac".into(), action: "Toggle Screen Share Shield".into(), keys: "⌃ ⌥ S".into() },
        ShortcutCheatItem { category: "macOS System".into(), action: "Spotlight Search".into(), keys: "⌘ Space".into() },
        ShortcutCheatItem { category: "macOS System".into(), action: "Lock Screen".into(), keys: "⌃ ⌘ Q".into() },
        ShortcutCheatItem { category: "macOS System".into(), action: "Screenshot Selection".into(), keys: "⌘ ⇧ 4".into() },
        ShortcutCheatItem { category: "macOS System".into(), action: "Screen Record / Capture Bar".into(), keys: "⌘ ⇧ 5".into() },
        ShortcutCheatItem { category: "macOS System".into(), action: "Force Quit Applications".into(), keys: "⌥ ⌘ ⎋".into() },
        ShortcutCheatItem { category: "macOS System".into(), action: "Emoji & Symbols".into(), keys: "⌃ ⌘ Space".into() },
        ShortcutCheatItem { category: "Finder".into(), action: "Toggle Hidden Files".into(), keys: "⌘ ⇧ .".into() },
        ShortcutCheatItem { category: "Finder".into(), action: "Go to Folder".into(), keys: "⌘ ⇧ G".into() },
        ShortcutCheatItem { category: "Finder".into(), action: "Move Item to Trash".into(), keys: "⌘ ⌫".into() },
        ShortcutCheatItem { category: "Finder".into(), action: "Quick Look Preview".into(), keys: "Space".into() },
    ]
}
