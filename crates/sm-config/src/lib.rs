use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// All 30 SuperiorMac modules (complete 24-tool catalogue parity + 6 power-user bonus tools).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleId {
    // Storage
    DiskCleanup,
    FileConverter,
    // Notch & Widgets
    NotchHub,
    WidgetDock,
    // Windows
    WindowManager,
    WindowSwitcher,
    // Productivity
    CommandBar,
    ClipboardHistory,
    FileShelf,
    TextSnippets,
    AppShortcuts,
    // Keyboard & Trackpad
    ShortcutCheatSheet,
    KeyboardSounds,
    KeyboardCleanMode,
    MouseCursor,
    MiddleClick,
    TrackpadGestures,
    KeyboardRemapping,
    // Display & Sound
    DisplayControl,
    AudioControl,
    // Privacy & Power
    ScreenShield,
    KeepAwake,
    BatteryCare,
    AutoQuit,
    // Capture, Screen & AI (SuperiorMac Extras)
    ScreenshotsOcr,
    ScreenRecorder,
    ScreenTools,
    MenuBar,
    AiUsage,
    ConfigMcp,
}

impl ModuleId {
    pub const ALL: &'static [ModuleId] = &[
        // Storage
        ModuleId::DiskCleanup,
        ModuleId::FileConverter,
        // Notch & Widgets
        ModuleId::NotchHub,
        ModuleId::WidgetDock,
        // Windows
        ModuleId::WindowManager,
        ModuleId::WindowSwitcher,
        // Productivity
        ModuleId::CommandBar,
        ModuleId::ClipboardHistory,
        ModuleId::FileShelf,
        ModuleId::TextSnippets,
        ModuleId::AppShortcuts,
        // Keyboard & Trackpad
        ModuleId::ShortcutCheatSheet,
        ModuleId::KeyboardSounds,
        ModuleId::KeyboardCleanMode,
        ModuleId::MouseCursor,
        ModuleId::MiddleClick,
        ModuleId::TrackpadGestures,
        ModuleId::KeyboardRemapping,
        // Display & Sound
        ModuleId::DisplayControl,
        ModuleId::AudioControl,
        // Privacy & Power
        ModuleId::ScreenShield,
        ModuleId::KeepAwake,
        ModuleId::BatteryCare,
        ModuleId::AutoQuit,
        // Capture, Screen & AI
        ModuleId::ScreenshotsOcr,
        ModuleId::ScreenRecorder,
        ModuleId::ScreenTools,
        ModuleId::MenuBar,
        ModuleId::AiUsage,
        ModuleId::ConfigMcp,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::DiskCleanup => "disk_cleanup",
            Self::FileConverter => "file_converter",
            Self::NotchHub => "notch_hub",
            Self::WidgetDock => "widget_dock",
            Self::WindowManager => "window_manager",
            Self::WindowSwitcher => "window_switcher",
            Self::CommandBar => "command_bar",
            Self::ClipboardHistory => "clipboard_history",
            Self::FileShelf => "file_shelf",
            Self::TextSnippets => "text_snippets",
            Self::AppShortcuts => "app_shortcuts",
            Self::ShortcutCheatSheet => "shortcut_cheatsheet",
            Self::KeyboardSounds => "keyboard_sounds",
            Self::KeyboardCleanMode => "keyboard_clean_mode",
            Self::MouseCursor => "mouse_cursor",
            Self::MiddleClick => "middle_click",
            Self::TrackpadGestures => "trackpad_gestures",
            Self::KeyboardRemapping => "keyboard_remapping",
            Self::DisplayControl => "display_control",
            Self::AudioControl => "audio_control",
            Self::ScreenShield => "screen_shield",
            Self::KeepAwake => "keep_awake",
            Self::BatteryCare => "battery_care",
            Self::AutoQuit => "auto_quit",
            Self::ScreenshotsOcr => "screenshots_ocr",
            Self::ScreenRecorder => "screen_recorder",
            Self::ScreenTools => "screen_tools",
            Self::MenuBar => "menu_bar",
            Self::AiUsage => "ai_usage",
            Self::ConfigMcp => "config_mcp",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::DiskCleanup => "Disk Cleanup",
            Self::FileConverter => "File Converter",
            Self::NotchHub => "Notch Hub",
            Self::WidgetDock => "Widget Dock",
            Self::WindowManager => "Window Manager",
            Self::WindowSwitcher => "Window Switcher",
            Self::CommandBar => "Command Bar",
            Self::ClipboardHistory => "Clipboard History",
            Self::FileShelf => "File Shelf",
            Self::TextSnippets => "Text Snippets",
            Self::AppShortcuts => "App Shortcuts",
            Self::ShortcutCheatSheet => "Shortcut Cheat Sheet",
            Self::KeyboardSounds => "Keyboard Sounds",
            Self::KeyboardCleanMode => "Keyboard Clean Mode",
            Self::MouseCursor => "Mouse & Cursor",
            Self::MiddleClick => "Middle Click",
            Self::TrackpadGestures => "Trackpad Gestures",
            Self::KeyboardRemapping => "Keyboard Remapping",
            Self::DisplayControl => "Display Control",
            Self::AudioControl => "Audio Control",
            Self::ScreenShield => "Screen Share Shield",
            Self::KeepAwake => "Keep Awake",
            Self::BatteryCare => "Battery Care",
            Self::AutoQuit => "Auto Quit",
            Self::ScreenshotsOcr => "Screenshots & OCR",
            Self::ScreenRecorder => "Screen Recorder",
            Self::ScreenTools => "Color & Screen Tools",
            Self::MenuBar => "Menu Bar & Stats",
            Self::AiUsage => "AI Usage Center",
            Self::ConfigMcp => "Config & MCP Server",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::DiskCleanup | Self::FileConverter => "Storage",
            Self::NotchHub | Self::WidgetDock => "Notch & Widgets",
            Self::WindowManager | Self::WindowSwitcher => "Windows",
            Self::CommandBar
            | Self::ClipboardHistory
            | Self::FileShelf
            | Self::TextSnippets
            | Self::AppShortcuts => "Productivity",
            Self::ShortcutCheatSheet
            | Self::KeyboardSounds
            | Self::KeyboardCleanMode
            | Self::MouseCursor
            | Self::MiddleClick
            | Self::TrackpadGestures
            | Self::KeyboardRemapping => "Keyboard & Trackpad",
            Self::DisplayControl | Self::AudioControl => "Display & Sound",
            Self::ScreenShield | Self::KeepAwake | Self::BatteryCare | Self::AutoQuit => {
                "Privacy & Power"
            }
            Self::ScreenshotsOcr
            | Self::ScreenRecorder
            | Self::ScreenTools
            | Self::MenuBar
            | Self::AiUsage
            | Self::ConfigMcp => "Capture & AI",
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        let normalized = s.trim().to_lowercase().replace('-', "_");
        // Back-compat aliases from v0.1.0
        match normalized.as_str() {
            "window_snapping" | "scrolling_windows" => return Some(Self::WindowManager),
            "input_remapper" => return Some(Self::KeyboardRemapping),
            "power_focus" => return Some(Self::KeepAwake),
            _ => {}
        }
        Self::ALL
            .iter()
            .copied()
            .find(|m| m.id() == normalized || m.display_name().to_lowercase() == normalized)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SuperiorMacConfig {
    pub general: GeneralConfig,
    pub modules: BTreeMap<String, bool>,
    pub notch_hub: NotchHubConfig,
    pub clipboard: ClipboardConfig,
    pub keyboard_sounds: KeyboardSoundsConfig,
    pub battery: BatteryConfig,
    pub window_manager: WindowManagerConfig,
    pub input: InputConfig,
    pub app_shortcuts: Vec<AppShortcutBinding>,
    pub ai_usage: AiUsageConfig,
    pub power: PowerConfig,
    pub menu_bar: MenuBarConfig,
    pub audio: AudioConfig,
    pub mcp: McpConfig,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    #[serde(default = "default_true")]
    pub master_enabled: bool,
    pub launch_at_login: bool,
    pub theme: String, // "system" | "light" | "dark"
    pub accent_color: String,
    pub show_menu_bar_icon: bool,
    pub command_bar_shortcut: String,
    pub clipboard_shortcut: String,
    pub window_switcher_shortcut: String,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            master_enabled: true,
            launch_at_login: false,
            theme: "system".to_string(),
            accent_color: "blue".to_string(),
            show_menu_bar_icon: true,
            command_bar_shortcut: "Alt+Space".to_string(),
            clipboard_shortcut: "Cmd+Shift+V".to_string(),
            window_switcher_shortcut: "Alt+Tab".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct NotchHubConfig {
    pub media_auto_pause: bool,
    pub show_clock_at_rest: bool,
    pub show_ai_agent_alerts: bool,
    pub show_drop_shelf: bool,
}

impl Default for NotchHubConfig {
    fn default() -> Self {
        Self {
            media_auto_pause: true,
            show_clock_at_rest: true,
            show_ai_agent_alerts: true,
            show_drop_shelf: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppShortcutBinding {
    pub app_name: String,
    pub shortcut: String,
}

impl Default for AppShortcutBinding {
    fn default() -> Self {
        Self {
            app_name: "Terminal".to_string(),
            shortcut: "⌥⌘T".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    pub smooth_mouse_scroll: bool,
    pub reverse_mouse_scroll: bool,
    pub cursor_spotlight_enabled: bool,
    pub cursor_spotlight_radius: u16,
    pub three_finger_middle_click: bool,
    pub gesture_left_edge_brightness: bool,
    pub gesture_right_edge_volume: bool,
    pub gesture_top_right_mute: bool,
    pub gesture_corner_play_pause: bool,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            smooth_mouse_scroll: true,
            reverse_mouse_scroll: false,
            cursor_spotlight_enabled: false,
            cursor_spotlight_radius: 140,
            three_finger_middle_click: false,
            gesture_left_edge_brightness: true,
            gesture_right_edge_volume: true,
            gesture_top_right_mute: true,
            gesture_corner_play_pause: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ClipboardConfig {
    pub max_items: usize,
    pub poll_interval_ms: u64,
    pub skip_concealed: bool,
    pub excluded_apps: Vec<String>,
}

impl Default for ClipboardConfig {
    fn default() -> Self {
        Self {
            max_items: 500,
            poll_interval_ms: 450,
            skip_concealed: true,
            excluded_apps: vec![
                "com.1password.1password".into(),
                "com.agilebits.onepassword7".into(),
                "com.bitwarden.desktop".into(),
                "org.keepassxc.keepassxc".into(),
                "com.dashlane.dashlanephonefinal".into(),
                "com.lastpass.LastPass".into(),
                "com.apple.keychainaccess".into(),
                "com.apple.Passwords".into(),
                "net.antelle.keeweb".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyboardSoundsConfig {
    pub profile: String,
    pub volume: f32,
    pub include_mouse_clicks: bool,
    pub play_key_up: bool,
    pub custom_sound_path: Option<String>,
    pub custom_spacebar_path: Option<String>,
}

impl Default for KeyboardSoundsConfig {
    fn default() -> Self {
        Self {
            profile: "nk_cream".to_string(),
            volume: 0.65,
            include_mouse_clicks: false,
            play_key_up: true,
            custom_sound_path: None,
            custom_spacebar_path: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct BatteryConfig {
    pub charge_limit_enabled: bool,
    pub charge_limit_percent: u8,
    pub pause_for_calendar_trips: bool,
    pub auto_discharge_enabled: bool,
}

impl Default for BatteryConfig {
    fn default() -> Self {
        Self {
            charge_limit_enabled: false,
            charge_limit_percent: 80,
            pause_for_calendar_trips: false,
            auto_discharge_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowManagerConfig {
    pub gap_px: u16,
    pub show_snap_preview: bool,
    pub scrolling_default_width_pct: u8,
}

impl Default for WindowManagerConfig {
    fn default() -> Self {
        Self {
            gap_px: 8,
            show_snap_preview: true,
            scrolling_default_width_pct: 50,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AiUsageConfig {
    pub local_logs_enabled: bool,
    pub poll_anthropic_limits: bool,
    pub poll_openai_limits: bool,
    pub lookback_days: u32,
}

impl Default for AiUsageConfig {
    fn default() -> Self {
        Self {
            local_logs_enabled: true,
            poll_anthropic_limits: false,
            poll_openai_limits: false,
            lookback_days: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PowerConfig {
    pub keep_awake_while_ai_works: bool,
    pub break_interval_minutes: u32,
    pub break_duration_seconds: u32,
    pub auto_quit_idle_minutes: u32,
    pub auto_quit_apps: Vec<String>,
}

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            keep_awake_while_ai_works: true,
            break_interval_minutes: 25,
            break_duration_seconds: 300,
            auto_quit_idle_minutes: 30,
            auto_quit_apps: vec!["Preview".into(), "Calculator".into()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MenuBarConfig {
    pub show_cpu: bool,
    pub show_memory: bool,
    pub show_battery: bool,
    pub show_network: bool,
    pub refresh_interval_secs: u64,
}

impl Default for MenuBarConfig {
    fn default() -> Self {
        Self {
            show_cpu: true,
            show_memory: true,
            show_battery: true,
            show_network: false,
            refresh_interval_secs: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    pub output_priority: Vec<String>,
    pub input_priority: Vec<String>,
    pub focus_sound: String,
    pub focus_volume: f32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            output_priority: vec![],
            input_priority: vec![],
            focus_sound: "none".to_string(),
            focus_volume: 0.35,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct McpConfig {
    pub allow_destructive_actions: bool,
}

impl Default for SuperiorMacConfig {
    fn default() -> Self {
        let mut modules = BTreeMap::new();
        for m in ModuleId::ALL {
            let enabled = matches!(
                m,
                ModuleId::DiskCleanup
                    | ModuleId::FileConverter
                    | ModuleId::NotchHub
                    | ModuleId::WindowManager
                    | ModuleId::WindowSwitcher
                    | ModuleId::CommandBar
                    | ModuleId::ClipboardHistory
                    | ModuleId::FileShelf
                    | ModuleId::TextSnippets
                    | ModuleId::AppShortcuts
                    | ModuleId::DisplayControl
                    | ModuleId::AudioControl
                    | ModuleId::ScreenShield
                    | ModuleId::KeepAwake
                    | ModuleId::BatteryCare
                    | ModuleId::ScreenshotsOcr
                    | ModuleId::ScreenTools
                    | ModuleId::MenuBar
                    | ModuleId::AiUsage
                    | ModuleId::ConfigMcp
            );
            modules.insert(m.id().to_string(), enabled);
        }

        Self {
            general: GeneralConfig::default(),
            modules,
            notch_hub: NotchHubConfig::default(),
            clipboard: ClipboardConfig::default(),
            keyboard_sounds: KeyboardSoundsConfig::default(),
            battery: BatteryConfig::default(),
            window_manager: WindowManagerConfig::default(),
            input: InputConfig::default(),
            app_shortcuts: vec![
                AppShortcutBinding { app_name: "Terminal".into(), shortcut: "⌥⌘T".into() },
                AppShortcutBinding { app_name: "Finder".into(), shortcut: "⌥⌘F".into() },
                AppShortcutBinding { app_name: "Safari".into(), shortcut: "⌥⌘B".into() },
            ],
            ai_usage: AiUsageConfig::default(),
            power: PowerConfig::default(),
            menu_bar: MenuBarConfig::default(),
            audio: AudioConfig::default(),
            mcp: McpConfig::default(),
        }
    }
}

impl SuperiorMacConfig {
    pub fn default_config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("superiormac").join("config.toml")
    }

    pub fn data_dir() -> PathBuf {
        let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("superiormac")
    }

    pub fn load() -> Result<Self> {
        Self::load_from(&Self::default_config_path())
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            let cfg = Self::default();
            let _ = cfg.save_to(path);
            return Ok(cfg);
        }
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config at {}", path.display()))?;
        let mut cfg: Self = toml::from_str(&content)
            .with_context(|| format!("Failed to parse TOML config at {}", path.display()))?;
        for m in ModuleId::ALL {
            cfg.modules.entry(m.id().to_string()).or_insert(false);
        }
        Ok(cfg)
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::default_config_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let rendered = toml::to_string_pretty(self)?;
        fs::write(path, rendered)?;
        Ok(())
    }

    pub fn is_enabled(&self, module: ModuleId) -> bool {
        self.modules.get(module.id()).copied().unwrap_or(false)
    }

    /// Returns `true` only when BOTH the master SuperiorMac switch AND the individual module are enabled.
    pub fn is_active(&self, module: ModuleId) -> bool {
        self.general.master_enabled && self.is_enabled(module)
    }

    pub fn set_enabled(&mut self, module: ModuleId, enabled: bool) {
        self.modules.insert(module.id().to_string(), enabled);
    }

    pub fn to_toml_string(&self) -> Result<String> {
        Ok(toml::to_string_pretty(self)?)
    }

    pub fn from_toml_str(raw: &str) -> Result<Self> {
        let mut cfg: Self = toml::from_str(raw)?;
        for m in ModuleId::ALL {
            cfg.modules.entry(m.id().to_string()).or_insert(false);
        }
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_contains_all_30_modules() {
        let cfg = SuperiorMacConfig::default();
        assert_eq!(ModuleId::ALL.len(), 30);
        assert_eq!(cfg.modules.len(), 30);
        assert!(!cfg.ai_usage.poll_anthropic_limits);
        assert!(!cfg.ai_usage.poll_openai_limits);
    }

    #[test]
    fn roundtrip_toml_serialization() {
        let mut cfg = SuperiorMacConfig::default();
        cfg.set_enabled(ModuleId::KeyboardSounds, true);
        cfg.battery.charge_limit_percent = 75;
        let s = cfg.to_toml_string().unwrap();
        let parsed = SuperiorMacConfig::from_toml_str(&s).unwrap();
        assert!(parsed.is_enabled(ModuleId::KeyboardSounds));
        assert_eq!(parsed.battery.charge_limit_percent, 75);
    }
}
