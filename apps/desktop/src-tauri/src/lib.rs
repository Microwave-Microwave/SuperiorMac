mod commands;
mod overlays;
mod updater;

use commands::AppState;
use sm_config::{ModuleId, SuperiorMacConfig};
use sm_modules::SuperiorMacEngine;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, RunEvent, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

static REGISTERED_APP_SHORTCUTS: OnceLock<Mutex<Vec<Shortcut>>> = OnceLock::new();

fn app_shortcut_registry() -> &'static Mutex<Vec<Shortcut>> {
    REGISTERED_APP_SHORTCUTS.get_or_init(|| Mutex::new(Vec::new()))
}

#[cfg(target_os = "macos")]
fn activate_macos_app(window: &WebviewWindow) {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_app_kit::{NSWindow, NSWindowCollectionBehavior};
    unsafe {
        if let Ok(ns_win_ptr) = window.ns_window() {
            let ns_win = &*(ns_win_ptr as *const NSWindow);
            // Move window onto whichever macOS Space/Desktop the user is currently viewing
            let current = ns_win.collectionBehavior();
            ns_win.setCollectionBehavior(current | NSWindowCollectionBehavior::MoveToActiveSpace);
            let _: () = msg_send![ns_win, makeKeyAndOrderFront: std::ptr::null::<AnyObject>()];
        }
        let ns_app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if !ns_app.is_null() {
            let _: () = msg_send![ns_app, unhide: std::ptr::null::<AnyObject>()];
            let _: () = msg_send![ns_app, activateIgnoringOtherApps: true];
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn activate_macos_app(_window: &WebviewWindow) {}

fn apply_main_window_chrome(window: &WebviewWindow, theme: &str) {
    let tauri_theme = match theme {
        "dark" => Some(tauri::Theme::Dark),
        "light" => Some(tauri::Theme::Light),
        _ => None,
    };
    let _ = window.set_theme(tauri_theme);

    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
        let _ = apply_vibrancy(window, NSVisualEffectMaterial::Sidebar, None, None);
    }
}

/// Guarantees the `"main"` SuperiorMac window is visible, unminimized, and brought to the front.
/// Recreates `"main"` from `tauri.conf.json` if it was somehow destroyed, so launching from
/// Applications, Spotlight, Dock, or Menu Bar can NEVER fail to open the window.
pub fn show_or_recreate_main_window(app: &AppHandle) -> Option<WebviewWindow> {
    #[cfg(target_os = "macos")]
    let _ = app.show();

    let win = if let Some(existing) = app.get_webview_window("main") {
        existing
    } else {
        let cfg_win = app.config().app.windows.first()?.clone();
        let rebuilt = WebviewWindowBuilder::from_config(app, &cfg_win).ok()?.build().ok()?;
        let theme = app
            .try_state::<AppState>()
            .map(|s| s.engine.get_config().general.theme)
            .unwrap_or_else(|| "system".to_string());
        apply_main_window_chrome(&rebuilt, &theme);
        rebuilt
    };

    let _ = win.unminimize();
    let _ = win.show();
    let _ = win.set_focus();
    activate_macos_app(&win);
    Some(win)
}

/// Parses human-friendly macOS shortcut strings such as "⌥⌘T", "Cmd+Alt+T", "Ctrl+Shift+K"
/// into a `tauri_plugin_global_shortcut::Shortcut`.
pub fn parse_shortcut_str(raw: &str) -> Option<Shortcut> {
    let mut mods = Modifiers::empty();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Handle macOS glyph notation ("⌥⌘T", "⌃⇧F", etc.) as well as "+" delimited ("Cmd+Alt+T")
    let mut key_token = String::new();
    if trimmed.contains('+') {
        for part in trimmed.split('+') {
            let p = part.trim().to_ascii_lowercase();
            match p.as_str() {
                "cmd" | "command" | "super" | "meta" | "⌘" => mods |= Modifiers::SUPER,
                "alt" | "opt" | "option" | "⌥" => mods |= Modifiers::ALT,
                "ctrl" | "control" | "⌃" => mods |= Modifiers::CONTROL,
                "shift" | "⇧" => mods |= Modifiers::SHIFT,
                other => key_token = other.to_string(),
            }
        }
    } else {
        for ch in trimmed.chars() {
            match ch {
                '⌘' => mods |= Modifiers::SUPER,
                '⌥' => mods |= Modifiers::ALT,
                '⌃' => mods |= Modifiers::CONTROL,
                '⇧' => mods |= Modifiers::SHIFT,
                c if !c.is_whitespace() => key_token.push(c.to_ascii_lowercase()),
                _ => {}
            }
        }
    }

    let code = match key_token.as_str() {
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "left" => Code::ArrowLeft,
        "right" => Code::ArrowRight,
        "up" => Code::ArrowUp,
        "down" => Code::ArrowDown,
        _ => return None,
    };

    Some(Shortcut::new(if mods.is_empty() { None } else { Some(mods) }, code))
}

/// Synchronizes dynamic global shortcuts for the `app_shortcuts` module whenever config changes.
pub fn sync_app_shortcuts(app: &AppHandle, cfg: &SuperiorMacConfig) {
    let gs = app.global_shortcut();
    let mut reg = app_shortcut_registry()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    for old in reg.drain(..) {
        let _ = gs.unregister(old);
    }
    if !cfg.is_active(ModuleId::AppShortcuts) {
        return;
    }
    for binding in &cfg.app_shortcuts {
        if let Some(sc) = parse_shortcut_str(&binding.shortcut) {
            if gs.register(sc).is_ok() {
                reg.push(sc);
            }
        }
    }
}

/// Applies the master SuperiorMac On/Off switch immediately to all floating overlays, hotkeys, and tray.
pub fn sync_master_service_overlays(app: &AppHandle, cfg: &SuperiorMacConfig) {
    let master = cfg.general.master_enabled;
    sync_app_shortcuts(app, cfg);
    let _ = overlays::set_notch_visible(app, master && cfg.is_enabled(ModuleId::NotchHub));
    let _ = overlays::set_widget_dock_visible(app, master && cfg.is_enabled(ModuleId::WidgetDock));
    if !master {
        let _ = overlays::set_file_shelf_visible(app, false);
        overlays::hide_command_bar(app);
        let _ = overlays::set_cursor_spotlight(app, false, cfg.input.cursor_spotlight_radius);
        let _ = overlays::set_dimming_shade(app, 0);
        if let Some(tray) = app.tray_by_id("superiormac-tray") {
            let _ = tray.set_title(Some("⌘ Paused"));
        }
    } else {
        if cfg.is_enabled(ModuleId::MouseCursor) && cfg.input.cursor_spotlight_enabled {
            let _ = overlays::set_cursor_spotlight(app, true, cfg.input.cursor_spotlight_radius);
        }
        if let Some(tray) = app.tray_by_id("superiormac-tray") {
            let _ = tray.set_title(Some("⌘"));
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = Arc::new(
        SuperiorMacEngine::init().expect("Failed to initialize SuperiorMac Rust engine"),
    );

    // Start real macOS background daemons (Unified CGEventTap, MultitouchSupport, Media Auto Pause, Clipboard, AI Keep Awake, Auto Quit)
    engine.start_desktop_daemons();

    let tray_engine = Arc::clone(&engine);
    let shortcut_engine = Arc::clone(&engine);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let cfg = shortcut_engine.get_config();
                    if !cfg.general.master_enabled {
                        return;
                    }
                    if shortcut.matches(Modifiers::ALT, Code::Space)
                        && cfg.is_enabled(ModuleId::CommandBar)
                    {
                        let _ = overlays::toggle_command_bar(app);
                        return;
                    }

                    if shortcut.matches(Modifiers::SUPER | Modifiers::SHIFT, Code::KeyV)
                        && cfg.is_enabled(ModuleId::ClipboardHistory)
                    {
                        if let Some(w) = show_or_recreate_main_window(app) {
                            let _ = w.emit("app:navigate", ("productivity", "clipboard_history"));
                        }
                        return;
                    }

                    if cfg.is_enabled(ModuleId::WindowManager) {
                        if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::KeyZ) {
                            let eng = Arc::clone(&shortcut_engine);
                            std::thread::spawn(move || {
                                let _ = eng.undo_window_snap();
                            });
                            return;
                        }
                        let layout = if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::ArrowLeft) {
                            Some("left_half")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::ArrowRight) {
                            Some("right_half")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::ArrowUp) {
                            Some("top_half")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::ArrowDown) {
                            Some("bottom_half")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::Enter) {
                            Some("maximize")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::KeyC) {
                            Some("center")
                        } else {
                            None
                        };
                        if let Some(l) = layout {
                            let eng = Arc::clone(&shortcut_engine);
                            std::thread::spawn(move || {
                                let _ = eng.snap_window(l, None);
                            });
                            return;
                        }
                    }

                    if cfg.is_enabled(ModuleId::AppShortcuts) {
                        for binding in &cfg.app_shortcuts {
                            if let Some(parsed) = parse_shortcut_str(&binding.shortcut) {
                                if parsed == *shortcut {
                                    let target = binding.app_name.clone();
                                    std::thread::spawn(move || {
                                        let _ = sm_macos::windows::activate_app(&target);
                                    });
                                    return;
                                }
                            }
                        }
                    }
                })
                .build(),
        )
        .manage(AppState {
            engine: Arc::clone(&engine),
        })
        .setup(move |app| {
            let cfg = tray_engine.get_config();

            // Apply persisted theme and native macOS vibrancy material right on launch
            if let Some(window) = app.get_webview_window("main") {
                apply_main_window_chrome(&window, &cfg.general.theme);
            }

            // Register core system-wide macOS global hotkeys + dynamic App Shortcuts
            let gs = app.global_shortcut();
            let _ = gs.register(Shortcut::new(Some(Modifiers::ALT), Code::Space));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::SUPER | Modifiers::SHIFT),
                Code::KeyV,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::ArrowLeft,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::ArrowRight,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::ArrowUp,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::ArrowDown,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::Enter,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::KeyC,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::KeyZ,
            ));
            sync_app_shortcuts(app.handle(), &cfg);

            // Spawn enabled floating macOS overlays immediately on launch + 60Hz native cursor loop
            let _ = overlays::ensure_notch_window(app.handle(), cfg.is_active(ModuleId::NotchHub));
            if cfg.is_active(ModuleId::WidgetDock) {
                let _ = overlays::set_widget_dock_visible(app.handle(), true);
            }
            if cfg.is_active(ModuleId::MouseCursor) && cfg.input.cursor_spotlight_enabled {
                let _ = overlays::set_cursor_spotlight(
                    app.handle(),
                    true,
                    cfg.input.cursor_spotlight_radius,
                );
            }
            overlays::start_overlay_cursor_loop(app.handle().clone());

            // Wire live OS-level Keyboard & Trackpad Clean Mode hardware event streams
            // via non-blocking channels so CGEventTap & MultitouchSupport callbacks
            // NEVER block or get disabled by macOS timeout!
            {
                let (key_tx, key_rx) =
                    std::sync::mpsc::sync_channel::<sm_macos::events::CleanModeKeyEvent>(256);
                let clean_key_app = app.handle().clone();
                let clean_key_engine = Arc::clone(&tray_engine);
                std::thread::spawn(move || {
                    while let Ok(ev) = key_rx.recv() {
                        if ev.unlock_triggered {
                            clean_key_engine.set_clean_mode(false);
                            let _ = overlays::set_clean_mode_overlay(&clean_key_app, false);
                        }
                        let _ = clean_key_app.emit_to("clean_mode", "clean_mode:key", &ev);
                    }
                });
                sm_macos::events::set_clean_mode_key_listener(move |ev| {
                    let _ = key_tx.try_send(ev);
                });

                let (touch_tx, touch_rx) =
                    std::sync::mpsc::sync_channel::<Vec<sm_macos::multitouch::CleanTouchContact>>(8);
                let clean_touch_app = app.handle().clone();
                std::thread::spawn(move || {
                    while let Ok(contacts) = touch_rx.recv() {
                        let _ = clean_touch_app.emit_to("clean_mode", "clean_mode:touch", &contacts);
                    }
                });
                sm_macos::multitouch::set_clean_mode_touch_listener(move |contacts| {
                    let _ = touch_tx.try_send(contacts);
                });
            }

            // Native macOS menu bar tray icon with live stats & quick actions
            let show_item = MenuItem::with_id(app, "show", "Open SuperiorMac", true, None::<&str>)?;
            let master_item = MenuItem::with_id(
                app,
                "toggle_master",
                if cfg.general.master_enabled {
                    "Pause All SuperiorMac Services"
                } else {
                    "Resume All SuperiorMac Services"
                },
                true,
                None::<&str>,
            )?;
            let cmd_item = MenuItem::with_id(app, "cmd", "Command Bar (⌥Space)", true, None::<&str>)?;
            let notch_item = MenuItem::with_id(app, "notch", "Toggle Notch Hub Overlay", true, None::<&str>)?;
            let dock_item = MenuItem::with_id(app, "dock", "Toggle Widget Dock", true, None::<&str>)?;
            let shelf_item = MenuItem::with_id(app, "shelf", "Toggle File Shelf", true, None::<&str>)?;
            let awake_item = MenuItem::with_id(app, "awake", "Keep Awake (60m)", true, None::<&str>)?;
            let shield_item = MenuItem::with_id(app, "shield", "Toggle Screen Share Shield", true, None::<&str>)?;
            let pomo_item = MenuItem::with_id(app, "pomodoro", "Start 25m Pomodoro", true, None::<&str>)?;
            let update_item = MenuItem::with_id(app, "check_updates", "Check for Updates…", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit SuperiorMac", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &master_item,
                    &cmd_item,
                    &notch_item,
                    &dock_item,
                    &shelf_item,
                    &awake_item,
                    &shield_item,
                    &pomo_item,
                    &update_item,
                    &quit_item,
                ],
            )?;

            let te = Arc::clone(&tray_engine);
            let master_item_handle = master_item.clone();
            let _tray = TrayIconBuilder::with_id("superiormac-tray")
                .title(if cfg.general.master_enabled { "⌘" } else { "⌘ Paused" })
                .tooltip("SuperiorMac — Open-Source macOS Utility Suite")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show" => {
                        let _ = show_or_recreate_main_window(app);
                    }
                    "toggle_master" => {
                        let next = !te.get_config().general.master_enabled;
                        if let Ok(updated) = te.set_master_enabled(next) {
                            sync_master_service_overlays(app, &updated);
                            let _ = master_item_handle.set_text(if next {
                                "Pause All SuperiorMac Services"
                            } else {
                                "Resume All SuperiorMac Services"
                            });
                            let _ = app.emit("app:master-changed", next);
                        }
                    }
                    "cmd" => {
                        let _ = overlays::toggle_command_bar(app);
                    }
                    "notch" => {
                        let currently = overlays::is_notch_visible(app);
                        let _ = overlays::set_notch_visible(app, !currently);
                    }
                    "dock" => {
                        let cur = app
                            .get_webview_window("widget_dock")
                            .and_then(|w| w.is_visible().ok())
                            .unwrap_or(false);
                        let _ = overlays::set_widget_dock_visible(app, !cur);
                    }
                    "shelf" => {
                        let cur = app
                            .get_webview_window("file_shelf")
                            .and_then(|w| w.is_visible().ok())
                            .unwrap_or(false);
                        let _ = overlays::set_file_shelf_visible(app, !cur);
                    }
                    "awake" => {
                        let _ = te.run_action("power.keep_awake_on");
                    }
                    "shield" => {
                        let _ = te.run_action("shield.toggle");
                    }
                    "pomodoro" => {
                        let _ = te.run_action("timer.pomodoro");
                    }
                    "check_updates" => {
                        if let Some(w) = show_or_recreate_main_window(app) {
                            let _ = w.emit("app:check-updates", ());
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Live macOS Menu Bar Stats updater
            let stats_app = app.handle().clone();
            let stats_eng = Arc::clone(&tray_engine);
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let cfg = stats_eng.get_config();
                if let Some(tray) = stats_app.tray_by_id("superiormac-tray") {
                    if !cfg.general.master_enabled {
                        let _ = tray.set_title(Some("⌘ Paused"));
                        continue;
                    }
                    if !cfg.is_enabled(ModuleId::MenuBar) {
                        let _ = tray.set_title(Some("⌘"));
                        continue;
                    }
                    let snap = stats_eng.system_snapshot();
                    let batt = stats_eng.battery_status().ok();
                    let mut parts = Vec::new();
                    if cfg.menu_bar.show_cpu {
                        parts.push(format!("{:.0}%", snap.cpu_usage_pct));
                    }
                    if cfg.menu_bar.show_memory {
                        parts.push(format!("{:.0}G", snap.memory_used_gb));
                    }
                    if cfg.menu_bar.show_battery {
                        if let Some(b) = batt.filter(|b| b.present) {
                            parts.push(format!("{}%", b.percent));
                        }
                    }
                    let title = if parts.is_empty() {
                        "⌘".to_string()
                    } else {
                        format!("⌘ {}", parts.join(" · "))
                    };
                    let _ = tray.set_title(Some(&title));
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::set_window_theme,
            commands::set_notch_expanded,
            commands::set_notch_visible,
            commands::is_notch_visible,
            commands::toggle_floating_command_bar,
            commands::hide_floating_command_bar,
            commands::set_widget_dock_visible,
            commands::set_file_shelf_visible,
            commands::set_clean_mode_fullscreen,
            commands::set_cursor_spotlight,
            commands::show_main_window,
            commands::get_permissions,
            commands::open_privacy_pane,
            commands::is_keyboard_tap_active,
            commands::is_multitouch_active,
            commands::list_modules,
            commands::set_module_enabled,
            commands::set_master_enabled,
            commands::get_config,
            commands::get_config_toml,
            commands::update_config_toml,
            commands::update_config,
            commands::get_config_path,
            commands::list_actions,
            commands::run_action,
            commands::command_bar_search,
            commands::launch_app,
            commands::get_notch_hub,
            commands::start_timer,
            commands::stop_timer,
            commands::media_control,
            commands::list_notes,
            commands::add_note,
            commands::toggle_note,
            commands::delete_note,
            commands::list_windows,
            commands::snap_window,
            commands::undo_window_snap,
            commands::scrolling_windows,
            commands::quit_app_by_name,
            commands::set_hyper_key,
            commands::get_hyper_key,
            commands::get_cheatsheet,
            commands::list_clipboard,
            commands::copy_text,
            commands::toggle_clipboard_pin,
            commands::delete_clipboard,
            commands::clear_clipboard,
            commands::list_snippets,
            commands::upsert_snippet,
            commands::delete_snippet,
            commands::expand_snippet,
            commands::list_shelf_items,
            commands::add_shelf_file,
            commands::remove_shelf_item,
            commands::reveal_file,
            commands::zip_shelf_items,
            commands::list_switch_profiles,
            commands::preview_keystroke,
            commands::import_custom_key_sound,
            commands::pick_file_dialog,
            commands::preview_focus_sound,
            commands::set_focus_sound,
            commands::get_focus_sound,
            commands::pick_screen_color_native,
            commands::scan_disk_cleanup,
            commands::find_disk_duplicates,
            commands::trash_path,
            commands::clear_cache_category,
            commands::list_conversion_presets,
            commands::convert_file_cmd,
            commands::capture_screenshot,
            commands::run_ocr,
            commands::read_image_thumbnail,
            commands::copy_image_to_clipboard,
            commands::start_recording,
            commands::stop_recording,
            commands::get_recording_state,
            commands::analyze_color,
            commands::save_color,
            commands::list_colors,
            commands::get_system_snapshot,
            commands::get_battery_status,
            commands::get_accessory_batteries,
            commands::list_displays,
            commands::toggle_dark_mode,
            commands::nudge_brightness,
            commands::get_display_brightness,
            commands::set_display_brightness,
            commands::set_display_dimming,
            commands::list_audio_devices,
            commands::set_default_audio_device,
            commands::list_app_audio_levels,
            commands::set_app_volume,
            commands::get_volume_state,
            commands::set_output_volume,
            commands::set_output_muted,
            commands::set_input_volume,
            commands::get_keep_awake,
            commands::start_keep_awake,
            commands::stop_keep_awake,
            commands::detect_active_ai_agents,
            commands::toggle_screen_shield,
            commands::get_ai_usage,
            commands::get_mcp_snippet,
            commands::get_app_version,
            commands::check_for_updates,
            commands::download_and_install_update,
            commands::open_external_url,
        ])
        .on_window_event(|window, event| {
            // Closing the main window (red X / Cmd+W) hides it instead of destroying it,
            // keeping Notch Hub & Menu Bar alive while ensuring instant reopen from Applications/Dock.
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building SuperiorMac desktop application")
        .run(|app_handle, event| {
            #[cfg(target_os = "macos")]
            if let RunEvent::Reopen { .. } = event {
                // Always show & focus the main window when launched from Applications, Spotlight,
                // or the Dock — even if Notch Hub or another overlay window is already visible.
                let _ = show_or_recreate_main_window(app_handle);
            }
            let _ = (app_handle, event);
        });
}
