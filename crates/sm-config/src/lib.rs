use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// All 24 SuperiorMac modules with stable IDs for TOML config, CLI, MCP, and UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleId {
    NotchHub,
    WidgetDock,
    WindowSnapping,
    ScrollingWindows,
    WindowSwitcher,
    CommandBar,
    ClipboardHistory,
    TextSnippets,
    FileShelf,
    KeyboardSounds,
    InputRemapper,
    ShortcutCheatSheet,
    DiskCleanup,
    FileConverter,
    ScreenshotsOcr,
    ScreenRecorder,
    ScreenTools,
    DisplayControl,
    AudioControl,
    BatteryCare,
    MenuBar,
    PowerFocus,
    ScreenShield,
    AiUsage,
}

impl ModuleId {
    pub const ALL: &'static [ModuleId] = &[
        ModuleId::NotchHub,
        ModuleId::WidgetDock,
        ModuleId::WindowSnapping,
        ModuleId::ScrollingWindows,
        ModuleId::WindowSwitcher,
        ModuleId::CommandBar,
        ModuleId::ClipboardHistory,
        ModuleId::TextSnippets,
        ModuleId::FileShelf,
        ModuleId::KeyboardSounds,
        ModuleId::InputRemapper,
        ModuleId::ShortcutCheatSheet,
        ModuleId::DiskCleanup,
        ModuleId::FileConverter,
        ModuleId::ScreenshotsOcr,
        ModuleId::ScreenRecorder,
        ModuleId::ScreenTools,
        ModuleId::DisplayControl,
        ModuleId::AudioControl,
        ModuleId::BatteryCare,
        ModuleId::MenuBar,
        ModuleId::PowerFocus,
        ModuleId::ScreenShield,
        ModuleId::AiUsage,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::NotchHub => "notch_hub",
            Self::WidgetDock => "widget_dock",
            Self::WindowSnapping => "window_snapping",
            Self::ScrollingWindows => "scrolling_windows",
            Self::WindowSwitcher => "window_switcher",
            Self::CommandBar => "command_bar",
            Self::ClipboardHistory => "clipboard_history",
            Self::TextSnippets => "text_snippets",
            Self::FileShelf => "file_shelf",
            Self::KeyboardSounds => "keyboard_sounds",
            Self::InputRemapper => "input_remapper",
            Self::ShortcutCheatSheet => "shortcut_cheatsheet",
            Self::DiskCleanup => "disk_cleanup",
            Self::FileConverter => "file_converter",
            Self::ScreenshotsOcr => "screenshots_ocr",
            Self::ScreenRecorder => "screen_recorder",
            Self::ScreenTools => "screen_tools",
            Self::DisplayControl => "display_control",
            Self::AudioControl => "audio_control",
            Self::BatteryCare => "battery_care",
            Self::MenuBar => "menu_bar",
            Self::PowerFocus => "power_focus",
            Self::ScreenShield => "screen_shield",
            Self::AiUsage => "ai_usage",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::NotchHub => "Notch Hub",
            Self::WidgetDock => "Widget Dock",
            Self::WindowSnapping => "Window Snapping",
            Self::ScrollingWindows => "Scrolling Windows",
            Self::WindowSwitcher => "Window Switcher",
            Self::CommandBar => "Command Bar",
            Self::ClipboardHistory => "Clipboard History",
            Self::TextSnippets => "Text Snippets",
            Self::FileShelf => "File Shelf",
            Self::KeyboardSounds => "Keyboard Sounds",
            Self::InputRemapper => "Hyper Key & Gestures",
            Self::ShortcutCheatSheet => "Shortcut Cheat Sheet",
            Self::DiskCleanup => "Disk Cleanup",
            Self::FileConverter => "File Converter",
            Self::ScreenshotsOcr => "Screenshots & OCR",
            Self::ScreenRecorder => "Screen Recorder",
            Self::ScreenTools => "Color, Ruler & Spotlight",
            Self::DisplayControl => "Display Control",
            Self::AudioControl => "Audio & Focus Sounds",
            Self::BatteryCare => "Battery Care",
            Self::MenuBar => "Menu Bar & Stats",
            Self::PowerFocus => "Keep Awake & Focus",
            Self::ScreenShield => "Screen Share Shield",
            Self::AiUsage => "AI Usage Center",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::NotchHub | Self::WidgetDock => "Notch & Widgets",
            Self::WindowSnapping | Self::ScrollingWindows | Self::WindowSwitcher => "Windows",
            Self::CommandBar | Self::ClipboardHistory | Self::TextSnippets | Self::FileShelf => {
                "Productivity"
            }
            Self::KeyboardSounds | Self::InputRemapper | Self::ShortcutCheatSheet => {
                "Keyboard & Input"
            }
            Self::ScreenshotsOcr | Self::ScreenRecorder | Self::ScreenTools => "Capture & Screen",
            Self::DiskCleanup | Self::FileConverter => "Storage & Files",
            Self::DisplayControl | Self::AudioControl | Self::BatteryCare | Self::MenuBar => {
                "System & Hardware"
            }
            Self::PowerFocus | Self::ScreenShield | Self::AiUsage => "Power, Privacy & AI",
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        let normalized = s.trim().to_lowercase().replace('-', "_");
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
    pub clipboard: ClipboardConfig,
    pub keyboard_sounds: KeyboardSoundsConfig,
    pub battery: BatteryConfig,
    pub window_manager: WindowManagerConfig,
    pub ai_usage: AiUsageConfig,
    pub power: PowerConfig,
    pub menu_bar: MenuBarConfig,
    pub audio: AudioConfig,
    pub mcp: McpConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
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
    pub profile: String, // "mx_red", "mx_blue", "mx_brown", "mx_black", "topre", "model_f", "macbook"
    pub volume: f32,
    pub include_mouse_clicks: bool,
}

impl Default for KeyboardSoundsConfig {
    fn default() -> Self {
        Self {
            profile: "topre".to_string(),
            volume: 0.55,
            include_mouse_clicks: false,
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
    /// Strictly opt-in: never reads Keychain or contacts Anthropic unless true.
    pub poll_anthropic_limits: bool,
    /// Strictly opt-in: never reads ~/.codex/auth.json or contacts OpenAI unless true.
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
    pub break_interval_minutes: u32,
    pub break_duration_seconds: u32,
    pub auto_quit_idle_minutes: u32,
    pub auto_quit_apps: Vec<String>,
}

impl Default for PowerConfig {
    fn default() -> Self {
        Self {
            break_interval_minutes: 25,
            break_duration_seconds: 300,
            auto_quit_idle_minutes: 30,
            auto_quit_apps: vec![],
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
    pub focus_sound: String, // "none" | "brown_noise" | "pink_noise" | "white_noise" | "rain"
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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct McpConfig {
    pub allow_destructive_actions: bool,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            allow_destructive_actions: false,
        }
    }
}

impl Default for SuperiorMacConfig {
    fn default() -> Self {
        let mut modules = BTreeMap::new();
        for m in ModuleId::ALL {
            // Enable core non-intrusive modules by default; opt-in for heavy/hook modules.
            let enabled = matches!(
                m,
                ModuleId::NotchHub
                    | ModuleId::WindowSnapping
                    | ModuleId::WindowSwitcher
                    | ModuleId::CommandBar
                    | ModuleId::ClipboardHistory
                    | ModuleId::TextSnippets
                    | ModuleId::FileShelf
                    | ModuleId::DiskCleanup
                    | ModuleId::FileConverter
                    | ModuleId::ScreenshotsOcr
                    | ModuleId::ScreenTools
                    | ModuleId::DisplayControl
                    | ModuleId::AudioControl
                    | ModuleId::BatteryCare
                    | ModuleId::MenuBar
                    | ModuleId::PowerFocus
                    | ModuleId::ScreenShield
                    | ModuleId::AiUsage
            );
            modules.insert(m.id().to_string(), enabled);
        }

        Self {
            general: GeneralConfig::default(),
            modules,
            clipboard: ClipboardConfig::default(),
            keyboard_sounds: KeyboardSoundsConfig::default(),
            battery: BatteryConfig::default(),
            window_manager: WindowManagerConfig::default(),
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
        // Ensure all 24 modules have entries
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
    fn default_config_contains_all_24_modules() {
        let cfg = SuperiorMacConfig::default();
        assert_eq!(ModuleId::ALL.len(), 24);
        assert_eq!(cfg.modules.len(), 24);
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
