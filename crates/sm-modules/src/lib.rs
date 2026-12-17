pub mod ai_usage;
pub mod disk_cleanup;
pub mod file_converter;
pub mod keyboard_sounds;
pub mod productivity;
pub mod screen_tools;
pub mod snippets;
pub mod windows_input;

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use sm_config::{ModuleId, SuperiorMacConfig};
use sm_macos::audio::{AudioDevice, NowPlayingInfo, VolumeState};
use sm_macos::battery::{AccessoryBattery, BatteryStatus};
use sm_macos::displays::DisplayInfo;
use sm_macos::system::SystemSnapshot;
use sm_macos::windows::{ScreenRect, WindowInfo};
use sm_storage::{ClipboardEntry, ColorEntry, QuickNote, ShelfItem, Storage, TextSnippet};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleStatus {
    pub id: String,
    pub name: String,
    pub category: String,
    pub enabled: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionSpec {
    pub id: String,
    pub module: String,
    pub title: String,
    pub description: String,
    pub destructive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeepAwakeState {
    pub active: bool,
    pub reason: Option<String>,
    pub minutes: Option<u64>,
    pub pid: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingState {
    pub active: bool,
    pub output_path: Option<String>,
    pub started_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShieldState {
    pub active: bool,
    pub desktop_icons_hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotchHubSnapshot {
    pub now_playing: Option<NowPlayingInfo>,
    pub timer: productivity::TimerState,
    pub battery: BatteryStatus,
    pub notes: Vec<QuickNote>,
    pub shelf_count: usize,
    pub keep_awake_active: bool,
    pub shield_active: bool,
}

pub struct SuperiorMacEngine {
    pub config: Arc<RwLock<SuperiorMacConfig>>,
    pub storage: Arc<Storage>,
    timer: Mutex<productivity::TimerState>,
    keep_awake_child: Mutex<Option<(Child, KeepAwakeState)>>,
    recording_child: Mutex<Option<(Child, RecordingState)>>,
    scrolling_strip: Mutex<windows_input::ScrollingStripState>,
    window_undo_stack: Mutex<Vec<(String, ScreenRect)>>,
    hyper_key_active: Mutex<bool>,
    clean_mode_active: Mutex<bool>,
    display_dimming_pct: Mutex<u8>,
    focus_sound: keyboard_sounds::FocusSoundController,
    event_flags: sm_macos::events::EventTapFlags,
    multitouch_flags: sm_macos::multitouch::MultitouchFlags,
    keyboard_tap_active: Arc<AtomicBool>,
    multitouch_active: AtomicBool,
}

impl SuperiorMacEngine {
    pub fn init() -> Result<Self> {
        let config = SuperiorMacConfig::load().unwrap_or_default();
        let storage = match Storage::open_default() {
            Ok(s) => s,
            Err(_) => {
                // Recover automatically from a corrupt/truncated SQLite database so launch NEVER crashes
                let data_dir = SuperiorMacConfig::data_dir();
                let db_path = data_dir.join("superiormac.db");
                let _ = std::fs::rename(&db_path, data_dir.join("superiormac.db.corrupt"));
                let _ = std::fs::remove_file(data_dir.join("superiormac.db-wal"));
                let _ = std::fs::remove_file(data_dir.join("superiormac.db-shm"));
                Storage::open_default().or_else(|_| Storage::open_in_memory())?
            }
        };
        snippets::seed_default_snippets(&storage);
        Ok(Self::from_parts(config, storage))
    }

    pub fn init_ephemeral() -> Result<Self> {
        let config = SuperiorMacConfig::default();
        let storage = Storage::open_in_memory()?;
        snippets::seed_default_snippets(&storage);
        Ok(Self::from_parts(config, storage))
    }

    fn from_parts(config: SuperiorMacConfig, storage: Storage) -> Self {
        let default_w = config.window_manager.scrolling_default_width_pct;
        let master = config.general.master_enabled;
        let event_flags = sm_macos::events::EventTapFlags {
            keyboard_sounds: Arc::new(AtomicBool::new(config.is_active(ModuleId::KeyboardSounds))),
            mouse_click_sounds: Arc::new(AtomicBool::new(
                master && config.keyboard_sounds.include_mouse_clicks,
            )),
            text_snippets: Arc::new(AtomicBool::new(config.is_active(ModuleId::TextSnippets))),
            smooth_mouse_scroll: Arc::new(AtomicBool::new(
                config.is_active(ModuleId::MouseCursor) && config.input.smooth_mouse_scroll,
            )),
            reverse_mouse_scroll: Arc::new(AtomicBool::new(
                config.is_active(ModuleId::MouseCursor) && config.input.reverse_mouse_scroll,
            )),
            clean_mode_lock: Arc::new(AtomicBool::new(false)),
        };
        let multitouch_flags = sm_macos::multitouch::MultitouchFlags {
            middle_click: Arc::new(AtomicBool::new(
                master
                    && (config.is_enabled(ModuleId::MiddleClick)
                        || config.input.three_finger_middle_click),
            )),
            gestures_enabled: Arc::new(AtomicBool::new(
                config.is_active(ModuleId::TrackpadGestures),
            )),
            right_edge_volume: Arc::new(AtomicBool::new(config.input.gesture_right_edge_volume)),
            left_edge_brightness: Arc::new(AtomicBool::new(
                config.input.gesture_left_edge_brightness,
            )),
            corner_play_pause: Arc::new(AtomicBool::new(config.input.gesture_corner_play_pause)),
            top_right_mute: Arc::new(AtomicBool::new(config.input.gesture_top_right_mute)),
            clean_mode_active: Arc::new(AtomicBool::new(false)),
        };
        Self {
            config: Arc::new(RwLock::new(config)),
            storage: Arc::new(storage),
            timer: Mutex::new(productivity::TimerState::default()),
            keep_awake_child: Mutex::new(None),
            recording_child: Mutex::new(None),
            scrolling_strip: Mutex::new(windows_input::ScrollingStripState {
                width_percent: default_w,
                ..Default::default()
            }),
            window_undo_stack: Mutex::new(Vec::new()),
            hyper_key_active: Mutex::new(false),
            clean_mode_active: Mutex::new(false),
            display_dimming_pct: Mutex::new(0),
            focus_sound: keyboard_sounds::FocusSoundController::new(),
            event_flags,
            multitouch_flags,
            keyboard_tap_active: Arc::new(AtomicBool::new(false)),
            multitouch_active: AtomicBool::new(false),
        }
    }

    fn sync_runtime_flags(&self, cfg: &SuperiorMacConfig) {
        let master = cfg.general.master_enabled;
        self.event_flags
            .keyboard_sounds
            .store(cfg.is_active(ModuleId::KeyboardSounds), Ordering::Relaxed);
        self.event_flags
            .mouse_click_sounds
            .store(master && cfg.keyboard_sounds.include_mouse_clicks, Ordering::Relaxed);
        self.event_flags
            .text_snippets
            .store(cfg.is_active(ModuleId::TextSnippets), Ordering::Relaxed);
        self.event_flags.smooth_mouse_scroll.store(
            cfg.is_active(ModuleId::MouseCursor) && cfg.input.smooth_mouse_scroll,
            Ordering::Relaxed,
        );
        self.event_flags.reverse_mouse_scroll.store(
            cfg.is_active(ModuleId::MouseCursor) && cfg.input.reverse_mouse_scroll,
            Ordering::Relaxed,
        );

        self.multitouch_flags.middle_click.store(
            master
                && (cfg.is_enabled(ModuleId::MiddleClick)
                    || cfg.input.three_finger_middle_click),
            Ordering::Relaxed,
        );
        self.multitouch_flags
            .gestures_enabled
            .store(cfg.is_active(ModuleId::TrackpadGestures), Ordering::Relaxed);
        self.multitouch_flags
            .right_edge_volume
            .store(cfg.input.gesture_right_edge_volume, Ordering::Relaxed);
        self.multitouch_flags
            .left_edge_brightness
            .store(cfg.input.gesture_left_edge_brightness, Ordering::Relaxed);
        self.multitouch_flags
            .corner_play_pause
            .store(cfg.input.gesture_corner_play_pause, Ordering::Relaxed);
        self.multitouch_flags
            .top_right_mute
            .store(cfg.input.gesture_top_right_mute, Ordering::Relaxed);
    }

    /// Master switch that pauses or resumes all SuperiorMac background hooks, sounds, and daemons
    /// while preserving each individual module's saved toggle state.
    pub fn set_master_enabled(&self, enabled: bool) -> Result<SuperiorMacConfig> {
        let cfg = {
            let mut guard = self.config.write().unwrap_or_else(|e| e.into_inner());
            guard.general.master_enabled = enabled;
            guard.save()?;
            guard.clone()
        };
        self.sync_runtime_flags(&cfg);
        if !enabled {
            self.focus_sound.stop();
            let _ = self.stop_keep_awake();
        }
        Ok(cfg)
    }

    /// Starts all real macOS background engines for the desktop app:
    /// 1. Unified CGEventTap (Keyboard Sounds + Auto-Expanding Text Snippets + Mouse Smooth/Reverse Scroll)
    /// 2. MultitouchSupport Trackpad Engine (3-Finger Middle Click + Edge/Corner Gestures)
    /// 3. Clipboard History Watcher (password-manager aware)
    /// 4. AI-Aware Keep Awake + Auto Quit + Media Auto Pause daemon
    pub fn start_desktop_daemons(self: &Arc<Self>) {
        // 1. Unified CGEventTap (Keyboard Sounds down + up, Auto-Expanding Snippets, Mouse Smooth/Reverse Scroll)
        let cfg_arc = Arc::clone(&self.config);
        let storage_arc = Arc::clone(&self.storage);
        let flags = self.event_flags.clone();
        let typed_buf = Arc::new(Mutex::new(String::with_capacity(64)));
        let tap_active_flag = Arc::clone(&self.keyboard_tap_active);
        let tap_ok = sm_macos::events::spawn_global_event_tap(
            flags,
            tap_active_flag,
            move |keycode, ch, is_up, is_repeat| {
                let cfg = cfg_arc.read().unwrap_or_else(|e| e.into_inner()).clone();
                if !cfg.general.master_enabled {
                    return;
                }
                if cfg.is_enabled(ModuleId::KeyboardSounds)
                    && !is_repeat
                    && (!is_up || cfg.keyboard_sounds.play_key_up)
                {
                    let kind = keyboard_sounds::KeyKind::from_macos_keycode(keycode);
                    keyboard_sounds::global_player().play_key(
                        &cfg.keyboard_sounds.profile,
                        cfg.keyboard_sounds.volume,
                        kind,
                        is_up,
                        cfg.keyboard_sounds.custom_sound_path.clone(),
                        cfg.keyboard_sounds.custom_spacebar_path.clone(),
                    );
                }
                if !is_up && cfg.is_enabled(ModuleId::TextSnippets) {
                    let mut buf = typed_buf.lock().unwrap_or_else(|e| e.into_inner());
                    if keycode == 51 {
                        buf.pop();
                    } else if let Some(c) = ch {
                        buf.push(c);
                        // UTF-8 safe trimming by character count (never panics on non-ASCII keyboards!)
                        while buf.chars().count() > 40 {
                            buf.remove(0);
                        }
                        if let Ok(snips) = storage_arc.list_snippets() {
                            if let Some(matched) = snips
                                .into_iter()
                                .find(|s| s.keyword.len() >= 2 && buf.ends_with(&s.keyword))
                            {
                                let kw_len = matched.keyword.chars().count();
                                buf.clear();
                                let expanded =
                                    snippets::expand_snippet_template(&matched.body, None);
                                let _ = storage_arc.increment_snippet_use(&matched.id);
                                std::thread::spawn(move || {
                                    if sm_macos::clipboard::set_clipboard_text(&expanded).is_ok() {
                                        sm_macos::events::replace_typed_keyword_with_paste(kw_len);
                                    }
                                });
                            }
                        }
                    } else {
                        buf.clear();
                    }
                }
            },
        );
        self.keyboard_tap_active.store(tap_ok, Ordering::Relaxed);

        // 2. Native MultitouchSupport Trackpad Engine (Middle Click + Trackpad Gestures)
        let mt_ok = sm_macos::multitouch::start_multitouch_engine(self.multitouch_flags.clone());
        self.multitouch_active.store(mt_ok, Ordering::Relaxed);

        // 3. Real Clipboard History watcher (lazy: sleeps quietly if disabled)
        let clip_engine = Arc::clone(self);
        std::thread::spawn(move || loop {
            let interval = clip_engine.get_config().clipboard.poll_interval_ms.max(350);
            let _ = clip_engine.poll_clipboard_once();
            std::thread::sleep(std::time::Duration::from_millis(interval));
        });

        // 4. Real AI-Aware Keep Awake + Auto Quit + Media Auto Pause daemon
        let power_engine = Arc::clone(self);
        std::thread::spawn(move || {
            use std::collections::HashMap;
            use std::time::Instant;
            let mut last_active: HashMap<String, Instant> = HashMap::new();
            let mut ai_held_awake = false;
            let mut paused_music_for_browser = false;

            loop {
                std::thread::sleep(std::time::Duration::from_secs(6));
                let cfg = power_engine.get_config();
                if !cfg.general.master_enabled {
                    continue;
                }

                // Media Auto Pause (ONLY pauses Apple Music/Spotify while a browser video plays — NEVER pauses the browser!)
                if cfg.is_enabled(ModuleId::NotchHub) && cfg.notch_hub.media_auto_pause {
                    let browser_playing = sm_macos::audio::is_browser_media_playing();
                    if browser_playing {
                        if let Some(np) = sm_macos::audio::get_now_playing() {
                            let is_music_app = np.app.eq_ignore_ascii_case("Music")
                                || np.app.eq_ignore_ascii_case("Spotify");
                            if np.is_playing && is_music_app {
                                let _ = sm_macos::audio::media_command("pause");
                                paused_music_for_browser = true;
                            }
                        }
                    } else if paused_music_for_browser {
                        let _ = sm_macos::audio::media_command("play");
                        paused_music_for_browser = false;
                    }
                }

                // AI-aware Keep Awake
                if cfg.is_enabled(ModuleId::KeepAwake) && cfg.power.keep_awake_while_ai_works {
                    let agents = power_engine.detect_active_ai_agents();
                    if !agents.is_empty() && !power_engine.keep_awake_state().active {
                        let _ = power_engine.start_keep_awake(
                            None,
                            None,
                            Some(format!("AI active: {}", agents.join(", "))),
                        );
                        ai_held_awake = true;
                    } else if agents.is_empty() && ai_held_awake {
                        power_engine.stop_keep_awake();
                        ai_held_awake = false;
                    }
                } else if ai_held_awake {
                    power_engine.stop_keep_awake();
                    ai_held_awake = false;
                }

                // Auto Quit idle apps
                if cfg.is_enabled(ModuleId::AutoQuit) && !cfg.power.auto_quit_apps.is_empty() {
                    let now = Instant::now();
                    let wins = power_engine.list_windows();
                    let idle_secs = (cfg.power.auto_quit_idle_minutes.max(1) as u64) * 60;
                    for w in &wins {
                        if w.is_frontmost {
                            last_active.insert(w.app_name.clone(), now);
                        } else {
                            last_active.entry(w.app_name.clone()).or_insert(now);
                        }
                    }
                    for target in &cfg.power.auto_quit_apps {
                        let is_running = wins.iter().any(|w| w.app_name == *target && !w.is_frontmost);
                        if is_running {
                            if let Some(seen) = last_active.get(target) {
                                if now.duration_since(*seen).as_secs() >= idle_secs {
                                    let _ = sm_macos::windows::quit_app(target);
                                    last_active.remove(target);
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    pub fn is_keyboard_tap_active(&self) -> bool {
        self.keyboard_tap_active.load(Ordering::Relaxed)
    }

    pub fn is_multitouch_active(&self) -> bool {
        self.multitouch_active.load(Ordering::Relaxed)
    }

    pub fn set_focus_sound(&self, kind: &str, volume: f32) -> Option<String> {
        self.focus_sound.start(kind, volume)
    }

    pub fn current_focus_sound(&self) -> Option<String> {
        self.focus_sound.current()
    }

    // --- Module Registry & Config ---

    pub fn list_modules(&self) -> Vec<ModuleStatus> {
        let cfg = self.config.read().unwrap();
        ModuleId::ALL
            .iter()
            .map(|&m| ModuleStatus {
                id: m.id().to_string(),
                name: m.display_name().to_string(),
                category: m.category().to_string(),
                enabled: cfg.is_enabled(m),
                summary: module_description(m).to_string(),
            })
            .collect()
    }

    pub fn set_module_enabled(&self, id: &str, enabled: bool) -> Result<ModuleStatus> {
        let m = ModuleId::from_str_id(id)
            .ok_or_else(|| anyhow!("Unknown module id: {}", id))?;
        let snapshot = {
            let mut cfg = self.config.write().unwrap();
            cfg.set_enabled(m, enabled);
            let _ = cfg.save();
            cfg.clone()
        };
        self.sync_runtime_flags(&snapshot);
        Ok(ModuleStatus {
            id: m.id().to_string(),
            name: m.display_name().to_string(),
            category: m.category().to_string(),
            enabled,
            summary: module_description(m).to_string(),
        })
    }

    pub fn get_config(&self) -> SuperiorMacConfig {
        self.config.read().unwrap().clone()
    }

    pub fn get_config_toml(&self) -> Result<String> {
        self.config.read().unwrap().to_toml_string()
    }

    pub fn update_config_toml(&self, raw: &str) -> Result<SuperiorMacConfig> {
        let parsed = SuperiorMacConfig::from_toml_str(raw)?;
        parsed.save()?;
        *self.config.write().unwrap() = parsed.clone();
        self.sync_runtime_flags(&parsed);
        Ok(parsed)
    }

    pub fn update_config(&self, cfg: SuperiorMacConfig) -> Result<SuperiorMacConfig> {
        cfg.save()?;
        *self.config.write().unwrap() = cfg.clone();
        self.sync_runtime_flags(&cfg);
        Ok(cfg)
    }

    // --- Unified Action Registry (Command Bar, CLI, MCP) ---

    pub fn list_actions(&self, filter: Option<&str>) -> Vec<ActionSpec> {
        let all = vec![
            ActionSpec { id: "timer.pomodoro".into(), module: "notch_hub".into(), title: "Start 25m Pomodoro".into(), description: "Starts a 25-minute focus timer in Notch Hub.".into(), destructive: false },
            ActionSpec { id: "timer.short_break".into(), module: "power_focus".into(), title: "Start 5m Break Timer".into(), description: "Starts a 5-minute eye/stretch break timer.".into(), destructive: false },
            ActionSpec { id: "timer.stop".into(), module: "notch_hub".into(), title: "Stop Active Timer".into(), description: "Stops the current Pomodoro or break timer.".into(), destructive: false },
            ActionSpec { id: "window.left".into(), module: "window_snapping".into(), title: "Snap Window Left Half".into(), description: "Moves and resizes front window to left half.".into(), destructive: false },
            ActionSpec { id: "window.right".into(), module: "window_snapping".into(), title: "Snap Window Right Half".into(), description: "Moves and resizes front window to right half.".into(), destructive: false },
            ActionSpec { id: "window.maximize".into(), module: "window_snapping".into(), title: "Maximize Window".into(), description: "Fills the active screen with configured gap.".into(), destructive: false },
            ActionSpec { id: "window.center".into(), module: "window_snapping".into(), title: "Center Window".into(), description: "Centers front window at 72% x 78%.".into(), destructive: false },
            ActionSpec { id: "power.keep_awake_on".into(), module: "power_focus".into(), title: "Keep Mac Awake (60m)".into(), description: "Prevents display and system sleep for 60 minutes.".into(), destructive: false },
            ActionSpec { id: "power.keep_awake_off".into(), module: "power_focus".into(), title: "Allow Mac to Sleep".into(), description: "Releases any active SuperiorMac sleep assertion.".into(), destructive: false },
            ActionSpec { id: "shield.toggle".into(), module: "screen_shield".into(), title: "Toggle Screen Share Shield".into(), description: "Hides or restores Desktop icons for clean screen sharing.".into(), destructive: false },
            ActionSpec { id: "display.dark_mode".into(), module: "display_control".into(), title: "Toggle macOS Dark Mode".into(), description: "Switches macOS between Light and Dark appearance.".into(), destructive: false },
            ActionSpec { id: "audio.mute_toggle".into(), module: "audio_control".into(), title: "Toggle System Mute".into(), description: "Mutes or unmutes macOS audio output.".into(), destructive: false },
            ActionSpec { id: "audio.mic_mute".into(), module: "audio_control".into(), title: "Mute Microphone".into(), description: "Sets macOS microphone input volume to 0%.".into(), destructive: false },
            ActionSpec { id: "media.play_pause".into(), module: "notch_hub".into(), title: "Play / Pause Media".into(), description: "Toggles playback in Apple Music or Spotify.".into(), destructive: false },
            ActionSpec { id: "media.next".into(), module: "notch_hub".into(), title: "Next Track".into(), description: "Skips to the next track in Music or Spotify.".into(), destructive: false },
            ActionSpec { id: "clipboard.clear".into(), module: "clipboard_history".into(), title: "Clear Unpinned Clipboard".into(), description: "Deletes all unpinned clipboard history items.".into(), destructive: true },
            ActionSpec { id: "capture.region".into(), module: "screenshots_ocr".into(), title: "Capture Screen Region".into(), description: "Interactive macOS screenshot saved to ~/Pictures/SuperiorMac.".into(), destructive: false },
            ActionSpec { id: "sound.keystroke_preview".into(), module: "keyboard_sounds".into(), title: "Preview Keyboard Switch".into(), description: "Plays the configured mechanical switch sound.".into(), destructive: false },
            ActionSpec { id: "notify.ping".into(), module: "notch_hub".into(), title: "Send Test Notification".into(), description: "Posts a native macOS Notification Center banner.".into(), destructive: false },
        ];

        match filter.filter(|s| !s.trim().is_empty()) {
            Some(q) => all
                .into_iter()
                .filter(|a| {
                    productivity::fuzzy_score(q, &a.id) > 0
                        || productivity::fuzzy_score(q, &a.title) > 0
                        || productivity::fuzzy_score(q, &a.description) > 0
                })
                .collect(),
            None => all,
        }
    }

    pub fn run_action(&self, action_id: &str) -> Result<String> {
        match action_id {
            "timer.pomodoro" => {
                self.start_timer("Pomodoro", 25);
                Ok("Started 25-minute Pomodoro timer.".into())
            }
            "timer.short_break" => {
                self.start_timer("Short Break", 5);
                Ok("Started 5-minute break timer.".into())
            }
            "timer.stop" => {
                self.stop_timer();
                Ok("Stopped active timer.".into())
            }
            "window.left" => {
                self.snap_window("left_half", None)?;
                Ok("Snapped front window to left half.".into())
            }
            "window.right" => {
                self.snap_window("right_half", None)?;
                Ok("Snapped front window to right half.".into())
            }
            "window.maximize" => {
                self.snap_window("maximize", None)?;
                Ok("Maximized front window.".into())
            }
            "window.center" => {
                self.snap_window("center", None)?;
                Ok("Centered front window.".into())
            }
            "power.keep_awake_on" => {
                self.start_keep_awake(Some(60), None, Some("Quick action".into()))?;
                Ok("Mac will stay awake for 60 minutes.".into())
            }
            "power.keep_awake_off" => {
                self.stop_keep_awake();
                Ok("Released Keep Awake assertion.".into())
            }
            "shield.toggle" => {
                let s = self.toggle_screen_shield()?;
                Ok(if s.active {
                    "Screen Share Shield enabled (Desktop icons hidden).".into()
                } else {
                    "Screen Share Shield disabled (Desktop icons restored).".into()
                })
            }
            "display.dark_mode" => {
                let dark = sm_macos::displays::toggle_dark_mode()?;
                Ok(if dark {
                    "Switched macOS to Dark Mode.".into()
                } else {
                    "Switched macOS to Light Mode.".into()
                })
            }
            "audio.mute_toggle" => {
                let st = sm_macos::audio::get_volume_state()?;
                sm_macos::audio::set_output_muted(!st.output_muted)?;
                Ok(if !st.output_muted {
                    "Muted system audio.".into()
                } else {
                    "Unmuted system audio.".into()
                })
            }
            "audio.mic_mute" => {
                sm_macos::audio::set_input_volume(0)?;
                Ok("Microphone muted (input volume 0%).".into())
            }
            "media.play_pause" => {
                sm_macos::audio::media_command("play_pause")?;
                Ok("Toggled media playback.".into())
            }
            "media.next" => {
                sm_macos::audio::media_command("next")?;
                Ok("Skipped to next track.".into())
            }
            "clipboard.clear" => {
                let n = self.storage.clear_clipboard(true)?;
                Ok(format!("Cleared {} unpinned clipboard items.", n))
            }
            "capture.region" => {
                let p = self.capture_screenshot("region")?;
                Ok(format!("Saved screenshot to {}", p))
            }
            "sound.keystroke_preview" => {
                let cfg = self.config.read().unwrap().keyboard_sounds.clone();
                keyboard_sounds::play_keystroke_preview(
                    &cfg.profile,
                    cfg.volume,
                    false,
                    cfg.custom_sound_path.clone(),
                    cfg.custom_spacebar_path.clone(),
                );
                Ok(format!("Played {} switch preview.", cfg.profile))
            }
            "notify.ping" => {
                sm_macos::system::send_notification("SuperiorMac", "All 24 Rust modules ready.")?;
                Ok("Sent macOS notification.".into())
            }
            other => Err(anyhow!("Unknown action id: {}", other)),
        }
    }

    // --- System & Hardware ---

    pub fn system_snapshot(&self) -> SystemSnapshot {
        sm_macos::system::read_system_snapshot()
    }

    pub fn battery_status(&self) -> Result<BatteryStatus> {
        sm_macos::battery::read_battery_status()
    }

    pub fn accessory_batteries(&self) -> Vec<AccessoryBattery> {
        sm_macos::battery::read_bluetooth_batteries()
    }

    pub fn list_displays(&self) -> Result<Vec<DisplayInfo>> {
        sm_macos::displays::list_displays()
    }

    pub fn get_dimming(&self) -> u8 {
        *self.display_dimming_pct.lock().unwrap()
    }

    pub fn set_dimming(&self, pct: u8) -> u8 {
        let clamped = pct.min(80);
        *self.display_dimming_pct.lock().unwrap() = clamped;
        clamped
    }

    pub fn list_audio_devices(&self) -> Result<Vec<AudioDevice>> {
        sm_macos::audio::list_audio_devices()
    }

    pub fn volume_state(&self) -> Result<VolumeState> {
        sm_macos::audio::get_volume_state()
    }

    // --- Notch Hub & Timers ---

    pub fn start_timer(&self, label: &str, minutes: u64) -> productivity::TimerState {
        let mut t = self.timer.lock().unwrap();
        t.start(label, minutes);
        t.current_snapshot()
    }

    pub fn stop_timer(&self) -> productivity::TimerState {
        let mut t = self.timer.lock().unwrap();
        t.stop();
        t.current_snapshot()
    }

    pub fn timer_snapshot(&self) -> productivity::TimerState {
        self.timer.lock().unwrap().current_snapshot()
    }

    pub fn notch_hub_snapshot(&self) -> NotchHubSnapshot {
        NotchHubSnapshot {
            now_playing: sm_macos::audio::get_now_playing(),
            timer: self.timer_snapshot(),
            battery: self.battery_status().unwrap_or(BatteryStatus {
                present: false,
                percent: 100,
                is_charging: false,
                external_connected: true,
                fully_charged: true,
                cycle_count: 0,
                health_percent: 100.0,
                temperature_c: 0.0,
                voltage_v: 0.0,
                amperage_ma: 0,
                power_watts: 0.0,
                adapter_watts: None,
                time_remaining_min: None,
                design_capacity_mah: 0,
                max_capacity_mah: 0,
                current_capacity_mah: 0,
            }),
            notes: self.storage.list_notes().unwrap_or_default(),
            shelf_count: self.storage.list_shelf_items().map(|v| v.len()).unwrap_or(0),
            keep_awake_active: self.keep_awake_state().active,
            shield_active: sm_macos::system::are_desktop_icons_hidden(),
        }
    }

    // --- Command Bar ---

    pub fn command_bar_search(&self, query: &str) -> Vec<productivity::CommandBarResult> {
        let mut results = Vec::new();
        let q = query.trim();

        // 1. Instant math evaluator
        if let Some(val) = productivity::eval_simple_math(q) {
            results.push(productivity::CommandBarResult {
                id: format!("calc:{}", val),
                kind: "calc".into(),
                title: format!("= {}", val),
                subtitle: format!("Copy result of {}", q),
                payload: val.to_string(),
                score: 120,
            });
        }

        // 2. SuperiorMac actions
        for act in self.list_actions(Some(q)) {
            let score = productivity::fuzzy_score(q, &act.title)
                .max(productivity::fuzzy_score(q, &act.id));
            results.push(productivity::CommandBarResult {
                id: act.id.clone(),
                kind: "action".into(),
                title: act.title,
                subtitle: act.description,
                payload: act.id,
                score: score + 20,
            });
        }

        // 3. Installed macOS Apps
        for (name, path) in sm_macos::windows::list_installed_apps() {
            let score = productivity::fuzzy_score(q, &name);
            if score > 0 {
                results.push(productivity::CommandBarResult {
                    id: format!("app:{}", name),
                    kind: "app".into(),
                    title: name.clone(),
                    subtitle: path,
                    payload: name,
                    score: score + 10,
                });
            }
        }

        // 4. Snippets
        if let Ok(snips) = self.storage.list_snippets() {
            for s in snips {
                let score = productivity::fuzzy_score(q, &s.keyword)
                    .max(productivity::fuzzy_score(q, &s.title));
                if score > 0 {
                    results.push(productivity::CommandBarResult {
                        id: format!("snippet:{}", s.id),
                        kind: "snippet".into(),
                        title: format!("{} ({})", s.title, s.keyword),
                        subtitle: s.body.chars().take(60).collect(),
                        payload: s.body,
                        score,
                    });
                }
            }
        }

        // 5. Clipboard entries
        if !q.is_empty() {
            if let Ok(clips) = self.storage.list_clipboard(Some(q), 6) {
                for c in clips {
                    results.push(productivity::CommandBarResult {
                        id: format!("clip:{}", c.id),
                        kind: "clipboard".into(),
                        title: c.content.chars().take(72).collect(),
                        subtitle: format!("Clipboard ({})", c.content_type),
                        payload: c.content,
                        score: 45,
                    });
                }
            }
        }

        results.sort_by_key(|a| std::cmp::Reverse(a.score));
        results.truncate(18);
        results
    }

    // --- Clipboard History (with Password Manager Exclusion) ---

    pub fn poll_clipboard_once(&self) -> Result<Option<ClipboardEntry>> {
        let cfg = self.config.read().unwrap_or_else(|e| e.into_inner()).clone();
        if !cfg.is_active(ModuleId::ClipboardHistory) {
            return Ok(None);
        }
        if cfg.clipboard.skip_concealed && sm_macos::clipboard::is_clipboard_concealed() {
            return Ok(None);
        }
        let front_bid = sm_macos::windows::frontmost_app_bundle_id();
        if let Some(ref bid) = front_bid {
            if cfg.clipboard.excluded_apps.iter().any(|ex| ex == bid) {
                return Ok(None);
            }
        }
        let text = match sm_macos::clipboard::get_clipboard_text() {
            Ok(t) if !t.trim().is_empty() => t,
            _ => return Ok(None),
        };
        let kind = sm_macos::clipboard::classify_clipboard_text(&text);
        let entry = self.storage.add_clipboard(
            &text,
            kind,
            front_bid.as_deref(),
            cfg.clipboard.max_items,
        )?;
        Ok(Some(entry))
    }

    // --- Windows & Input ---

    pub fn list_windows(&self) -> Vec<WindowInfo> {
        sm_macos::windows::list_running_windows()
    }

    pub fn snap_window(&self, layout_name: &str, app_name: Option<&str>) -> Result<ScreenRect> {
        let layout = windows_input::parse_snap_layout(layout_name)
            .ok_or_else(|| anyhow!("Unknown snap layout: {}", layout_name))?;
        let gap = self.config.read().unwrap().window_manager.gap_px as i32;
        let screen = sm_macos::windows::get_main_screen_bounds();
        let rect = sm_macos::windows::compute_snap_rect(&screen, layout, gap);

        // Save current frontmost geometry to undo stack
        if let Some(front) = self.list_windows().into_iter().find(|w| w.is_frontmost) {
            if front.width > 0 && front.height > 0 {
                self.window_undo_stack.lock().unwrap().push((
                    front.app_name,
                    ScreenRect {
                        x: front.x,
                        y: front.y,
                        width: front.width,
                        height: front.height,
                    },
                ));
            }
        }

        sm_macos::windows::set_window_rect(app_name, &rect)?;
        Ok(rect)
    }

    pub fn undo_window_snap(&self) -> Result<bool> {
        if let Some((app, rect)) = self.window_undo_stack.lock().unwrap().pop() {
            sm_macos::windows::set_window_rect(Some(&app), &rect)?;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn scrolling_windows_command(&self, cmd: &str, arg: Option<&str>) -> Result<windows_input::ScrollingStripState> {
        let gap = self.config.read().unwrap().window_manager.gap_px as i32;
        let screen = sm_macos::windows::get_main_screen_bounds();
        let windows = self.list_windows();

        let mut strip = self.scrolling_strip.lock().unwrap();
        strip.columns = windows.iter().map(|w| w.app_name.clone()).collect();

        match cmd {
            "focus_left" | "left" => {
                if !strip.columns.is_empty() {
                    strip.active_index = strip.active_index.saturating_sub(1);
                    let app = strip.columns[strip.active_index].clone();
                    let _ = sm_macos::windows::activate_app(&app);
                }
            }
            "focus_right" | "right" => {
                if !strip.columns.is_empty() {
                    strip.active_index = (strip.active_index + 1).min(strip.columns.len() - 1);
                    let app = strip.columns[strip.active_index].clone();
                    let _ = sm_macos::windows::activate_app(&app);
                }
            }
            "width" => {
                let pct: u8 = arg.and_then(|s| s.parse().ok()).unwrap_or(50);
                strip.width_percent = pct.clamp(25, 100);
                let rect = windows_input::compute_scrolling_column_rect(&screen, strip.width_percent, gap);
                let _ = sm_macos::windows::set_window_rect(None, &rect);
            }
            "cycle_width" => {
                strip.width_percent = match strip.width_percent {
                    0..=39 => 50,
                    40..=59 => 66,
                    60..=85 => 100,
                    _ => 33,
                };
                let rect = windows_input::compute_scrolling_column_rect(&screen, strip.width_percent, gap);
                let _ = sm_macos::windows::set_window_rect(None, &rect);
            }
            _ => {}
        }

        Ok(strip.clone())
    }

    pub fn set_hyper_key(&self, enabled: bool) -> Result<bool> {
        sm_macos::system::set_hyper_key_enabled(enabled)?;
        *self.hyper_key_active.lock().unwrap() = enabled;
        Ok(enabled)
    }

    pub fn is_hyper_key_active(&self) -> bool {
        *self.hyper_key_active.lock().unwrap()
    }

    // --- Capture & OCR ---

    pub fn capture_screenshot(&self, mode: &str) -> Result<String> {
        let dir = dirs::picture_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("SuperiorMac");
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let path = dir.join(format!("SuperiorMac_{}.png", ts));
        let sm = match mode {
            "full" | "fullscreen" => sm_macos::capture::ScreenshotMode::FullScreen,
            "window" => sm_macos::capture::ScreenshotMode::Window,
            _ => sm_macos::capture::ScreenshotMode::Region,
        };
        let saved = sm_macos::capture::capture_screenshot(sm, &path)?;
        Ok(saved.to_string_lossy().to_string())
    }

    pub fn ocr_file(&self, path: &Path, languages: &[String]) -> Result<String> {
        sm_macos::capture::recognize_text_vision(path, languages)
    }

    /// Generates a lightweight JPEG thumbnail data URL (`data:image/jpeg;base64,...`) for instant preview.
    pub fn read_image_thumbnail_data_url(&self, path: &Path) -> Result<String> {
        let img = image::open(path)?;
        let thumb = img.thumbnail(640, 400);
        let mut buf = std::io::Cursor::new(Vec::new());
        thumb.write_to(&mut buf, image::ImageFormat::Jpeg)?;
        let b64 = encode_base64(&buf.into_inner());
        Ok(format!("data:image/jpeg;base64,{}", b64))
    }

    /// Copies an image file directly onto the macOS system pasteboard (PNG format).
    pub fn copy_image_to_clipboard(&self, path: &Path) -> Result<()> {
        let abs = std::fs::canonicalize(path)?;
        let safe = abs.to_string_lossy().replace('"', "\\\"");
        sm_macos::run_osascript(&format!(
            "set the clipboard to (read (POSIX file \"{}\") as «class PNGf»)",
            safe
        ))?;
        Ok(())
    }

    /// Zips all currently parked File Shelf items into a timestamped archive on ~/Desktop.
    pub fn zip_shelf_items(&self) -> Result<String> {
        use std::io::{Read, Write};
        let items = self.storage.list_shelf_items()?;
        if items.is_empty() {
            anyhow::bail!("No files parked on the File Shelf");
        }
        let desktop = dirs::desktop_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("/tmp"));
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let out_path = desktop.join(format!("SuperiorMac_Shelf_{}.zip", ts));
        let file = std::fs::File::create(&out_path)?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        let mut added = 0usize;
        for item in items {
            let p = PathBuf::from(&item.path);
            if p.is_file() {
                if let Ok(mut src) = std::fs::File::open(&p) {
                    let mut buf = Vec::new();
                    if src.read_to_end(&mut buf).is_ok()
                        && zip.start_file(&item.name, options).is_ok()
                        && zip.write_all(&buf).is_ok()
                    {
                        added += 1;
                    }
                }
            }
        }
        zip.finish()?;
        if added == 0 {
            let _ = std::fs::remove_file(&out_path);
            anyhow::bail!("No readable files found on the File Shelf");
        }
        Ok(out_path.to_string_lossy().to_string())
    }

    pub fn start_recording(&self, include_audio: bool) -> Result<RecordingState> {
        let mut guard = self.recording_child.lock().unwrap();
        if let Some((_, ref st)) = *guard {
            return Ok(st.clone());
        }
        let dir = dirs::video_dir()
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("SuperiorMac Recordings");
        let ts = chrono::Local::now().format("%Y%m%d_%H%M%S");
        let path = dir.join(format!("Recording_{}.mov", ts));
        let child = sm_macos::capture::start_screen_recording(&path, include_audio)?;
        let st = RecordingState {
            active: true,
            output_path: Some(path.to_string_lossy().to_string()),
            started_at: Some(chrono::Utc::now().to_rfc3339()),
        };
        *guard = Some((child, st.clone()));
        Ok(st)
    }

    pub fn stop_recording(&self) -> RecordingState {
        let mut guard = self.recording_child.lock().unwrap();
        if let Some((mut child, mut st)) = guard.take() {
            // Send SIGINT so screencapture finalizes the .mov moov atom cleanly
            let pid = child.id();
            let _ = sm_macos::run_cmd("/bin/kill", &["-INT", &pid.to_string()]);
            let _ = child.wait();
            st.active = false;
            return st;
        }
        RecordingState {
            active: false,
            output_path: None,
            started_at: None,
        }
    }

    pub fn recording_state(&self) -> RecordingState {
        let guard = self.recording_child.lock().unwrap();
        guard
            .as_ref()
            .map(|(_, st)| st.clone())
            .unwrap_or(RecordingState {
                active: false,
                output_path: None,
                started_at: None,
            })
    }

    // --- Power, Keep Awake, Clean Mode & Screen Share Shield ---

    pub fn start_keep_awake(
        &self,
        minutes: Option<u64>,
        watch_pid: Option<u32>,
        reason: Option<String>,
    ) -> Result<KeepAwakeState> {
        self.stop_keep_awake();
        let child = sm_macos::system::spawn_caffeinate(minutes, watch_pid)?;
        let st = KeepAwakeState {
            active: true,
            reason,
            minutes,
            pid: Some(child.id()),
        };
        *self.keep_awake_child.lock().unwrap() = Some((child, st.clone()));
        Ok(st)
    }

    pub fn stop_keep_awake(&self) -> KeepAwakeState {
        let mut guard = self.keep_awake_child.lock().unwrap();
        if let Some((mut child, _)) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        KeepAwakeState {
            active: false,
            reason: None,
            minutes: None,
            pid: None,
        }
    }

    pub fn keep_awake_state(&self) -> KeepAwakeState {
        let mut guard = self.keep_awake_child.lock().unwrap();
        if let Some((ref mut child, ref st)) = *guard {
            if let Ok(Some(_)) = child.try_wait() {
                *guard = None;
                return KeepAwakeState {
                    active: false,
                    reason: None,
                    minutes: None,
                    pid: None,
                };
            }
            return st.clone();
        }
        KeepAwakeState {
            active: false,
            reason: None,
            minutes: None,
            pid: None,
        }
    }

    pub fn toggle_screen_shield(&self) -> Result<ShieldState> {
        let currently_hidden = sm_macos::system::are_desktop_icons_hidden();
        let next = !currently_hidden;
        sm_macos::system::set_desktop_icons_hidden(next)?;
        Ok(ShieldState {
            active: next,
            desktop_icons_hidden: next,
        })
    }

    pub fn set_clean_mode(&self, active: bool) -> bool {
        *self.clean_mode_active.lock().unwrap_or_else(|e| e.into_inner()) = active;
        self.event_flags
            .clean_mode_lock
            .store(active, Ordering::Relaxed);
        self.multitouch_flags
            .clean_mode_active
            .store(active, Ordering::Relaxed);
        active
    }

    pub fn is_clean_mode_active(&self) -> bool {
        *self.clean_mode_active.lock().unwrap_or_else(|e| e.into_inner())
    }

    // --- File Shelf & Colors ---

    pub fn add_file_to_shelf(&self, path: &Path) -> Result<ShelfItem> {
        let meta = std::fs::metadata(path)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        self.storage
            .add_shelf_item(&path.to_string_lossy(), &name, meta.len(), false)
    }

    pub fn pick_and_save_color(&self, hex: &str, label: Option<&str>) -> Result<ColorEntry> {
        let parsed = screen_tools::parse_hex_color(hex)?;
        self.storage
            .add_color(&parsed.hex, &parsed.rgb, &parsed.hsl, &parsed.oklch, label)
    }

    pub fn list_snippets(&self) -> Result<Vec<TextSnippet>> {
        self.storage.list_snippets()
    }

    pub fn ai_usage_report(&self) -> ai_usage::AiUsageReport {
        let cfg = self.config.read().unwrap();
        ai_usage::build_local_ai_usage_report(
            cfg.ai_usage.poll_anthropic_limits || cfg.ai_usage.poll_openai_limits,
        )
    }

    /// Detects active AI coding agent CLI processes (Claude Code, Codex, Gemini, Cursor)
    /// for AI-aware Keep Awake.
    pub fn detect_active_ai_agents(&self) -> Vec<String> {
        let out = sm_macos::run_cmd("/bin/ps", &["-eo", "comm="]).unwrap_or_default();
        let mut found = Vec::new();
        for (needle, label) in [
            ("claude", "Claude Code"),
            ("codex", "OpenAI Codex"),
            ("gemini", "Gemini CLI"),
            ("Cursor", "Cursor"),
        ] {
            if out.lines().any(|l| l.contains(needle)) {
                found.push(label.to_string());
            }
        }
        found
    }
}

impl Drop for SuperiorMacEngine {
    fn drop(&mut self) {
        self.stop_keep_awake();
        self.stop_recording();
    }
}

fn module_description(m: ModuleId) -> &'static str {
    match m {
        ModuleId::DiskCleanup => "See what fills your disk, find BLAKE3 byte-for-byte duplicates & safely Trash caches.",
        ModuleId::FileConverter => "Convert images, video, audio & archives locally via Rust image/zstd/zip & VideoToolbox ffmpeg.",
        ModuleId::NotchHub => "Your notch with a purpose: timers, music, Media Auto Pause, AI agents, notes & file drop.",
        ModuleId::WidgetDock => "Translucent floating macOS widgets for live stats, battery, clipboard & quick tasks.",
        ModuleId::WindowManager => "Snap windows into halves, thirds, quarters & Fill the Rest, or glide in Scrolling mode.",
        ModuleId::WindowSwitcher => "Switch to any open window across apps with live geometry & instant fuzzy search.",
        ModuleId::CommandBar => "Open any app, run any SuperiorMac action, calculate math, snippets & clipboard from ⌘K.",
        ModuleId::ClipboardHistory => "Searchable local SQLite clipboard history that skips password managers & concealed items.",
        ModuleId::FileShelf => "Park files mid-drag, convert or zip them in place, then drop anywhere cleanly.",
        ModuleId::TextSnippets => "Type short abbreviations with dynamic {{date}}, {{time}}, {{uuid}} & {{clipboard}} expansion.",
        ModuleId::AppShortcuts => "Open or switch to your favorite Mac apps instantly with dedicated global shortcuts.",
        ModuleId::ShortcutCheatSheet => "Instant searchable reference for every SuperiorMac & macOS keyboard shortcut.",
        ModuleId::KeyboardSounds => "Low-latency pure-Rust DSP mechanical switches (Topre, MX Blue/Red/Brown/Black, Model F).",
        ModuleId::KeyboardCleanMode => "Lock your display & keyboard cleanly while wiping dust off your MacBook.",
        ModuleId::MouseCursor => "Smooth mouse scrolling, natural scroll tuning & cursor spotlight highlight for demos.",
        ModuleId::MiddleClick => "Three-finger trackpad tap to middle-click links, tabs & canvas panning.",
        ModuleId::TrackpadGestures => "Slide along trackpad edges for volume & brightness, and tap corners to mute or play.",
        ModuleId::KeyboardRemapping => "Zero-latency Apple hidutil Caps Lock → Hyper Key (F18) & custom key remaps.",
        ModuleId::DisplayControl => "Built-in & external display info, Dark Mode switch, brightness & software dimming shade.",
        ModuleId::AudioControl => "CoreAudio device switcher, output/mic volume controls & Rust DSP ambient focus sounds.",
        ModuleId::ScreenShield => "Share your screen cleanly: hide Desktop icons & clutter with one click before calls.",
        ModuleId::KeepAwake => "Keep Mac awake on timers or automatically while Claude Code / Codex / AI agents work.",
        ModuleId::BatteryCare => "Live AppleSmartBattery wattage/health/cycles, Bluetooth batteries & auditable SMC charge limit.",
        ModuleId::AutoQuit => "Automatically hide or quit idle apps you haven't used for a while to save RAM & battery.",
        ModuleId::ScreenshotsOcr => "Native macOS screencapture paired with 100% offline Apple Vision text recognition.",
        ModuleId::ScreenRecorder => "Hardware-encoded screen & audio recorder ready for instant MP4 or Palette GIF export.",
        ModuleId::ScreenTools => "HEX/RGB/HSL/OKLCH color picker, WCAG 2.1 AA/AAA contrast auditor & screen utilities.",
        ModuleId::MenuBar => "Live CPU, unified memory, storage & battery tray telemetry right in your macOS menu bar.",
        ModuleId::AiUsage => "Offline-first token, session & cost tracker for Claude Code, Codex, Gemini & Cursor.",
        ModuleId::ConfigMcp => "Dotfiles-ready config.toml live editor, CLI & 11-tool JSON-RPC 2.0 MCP server.",
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_lists_all_30_modules_and_runs_actions() {
        let engine = SuperiorMacEngine::init_ephemeral().unwrap();
        assert_eq!(engine.list_modules().len(), 30);
        assert!(!engine.list_actions(None).is_empty());

        let msg = engine.run_action("timer.pomodoro").unwrap();
        assert!(msg.contains("Pomodoro"));
        assert!(engine.timer_snapshot().active);

        let calc = engine.command_bar_search("1920 / 2");
        assert_eq!(calc[0].kind, "calc");
        assert_eq!(calc[0].payload, "960");
    }
}
