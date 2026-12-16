mod commands;
mod overlays;

use commands::AppState;
use sm_config::ModuleId;
use sm_modules::SuperiorMacEngine;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = Arc::new(
        SuperiorMacEngine::init().expect("Failed to initialize SuperiorMac Rust engine"),
    );

    // Start real macOS background daemons (CGEventTap Keyboard Sounds, Clipboard watcher, AI Keep Awake, Auto Quit)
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
                    if shortcut.matches(Modifiers::ALT, Code::Space)
                        && cfg.is_enabled(ModuleId::CommandBar)
                    {
                        let _ = overlays::toggle_command_bar(app);
                    } else if cfg.is_enabled(ModuleId::WindowManager) {
                        let eng = Arc::clone(&shortcut_engine);
                        let layout = if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::ArrowLeft) {
                            Some("left_half")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::ArrowRight) {
                            Some("right_half")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::Enter) {
                            Some("maximize")
                        } else if shortcut.matches(Modifiers::CONTROL | Modifiers::ALT, Code::KeyC) {
                            Some("center")
                        } else {
                            None
                        };
                        if let Some(l) = layout {
                            std::thread::spawn(move || {
                                let _ = eng.snap_window(l, None);
                            });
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
                let tauri_theme = match cfg.general.theme.as_str() {
                    "dark" => Some(tauri::Theme::Dark),
                    "light" => Some(tauri::Theme::Light),
                    _ => None,
                };
                let _ = window.set_theme(tauri_theme);

                #[cfg(target_os = "macos")]
                {
                    use window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
                    let _ = apply_vibrancy(&window, NSVisualEffectMaterial::Sidebar, None, None);
                }
            }

            // Register real system-wide macOS global hotkeys
            let gs = app.global_shortcut();
            let _ = gs.register(Shortcut::new(Some(Modifiers::ALT), Code::Space));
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
                Code::Enter,
            ));
            let _ = gs.register(Shortcut::new(
                Some(Modifiers::CONTROL | Modifiers::ALT),
                Code::KeyC,
            ));

            // Spawn enabled floating macOS overlays immediately on launch
            let _ = overlays::ensure_notch_window(app.handle(), cfg.is_enabled(ModuleId::NotchHub));
            if cfg.is_enabled(ModuleId::WidgetDock) {
                let _ = overlays::set_widget_dock_visible(app.handle(), true);
            }

            // Native macOS menu bar tray icon with live stats & quick actions
            let show_item = MenuItem::with_id(app, "show", "Open SuperiorMac", true, None::<&str>)?;
            let cmd_item = MenuItem::with_id(app, "cmd", "Command Bar (⌥Space)", true, None::<&str>)?;
            let notch_item = MenuItem::with_id(app, "notch", "Toggle Notch Hub Overlay", true, None::<&str>)?;
            let dock_item = MenuItem::with_id(app, "dock", "Toggle Widget Dock", true, None::<&str>)?;
            let shelf_item = MenuItem::with_id(app, "shelf", "Toggle File Shelf", true, None::<&str>)?;
            let awake_item = MenuItem::with_id(app, "awake", "Keep Awake (60m)", true, None::<&str>)?;
            let shield_item = MenuItem::with_id(app, "shield", "Toggle Screen Share Shield", true, None::<&str>)?;
            let pomo_item = MenuItem::with_id(app, "pomodoro", "Start 25m Pomodoro", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit SuperiorMac", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &cmd_item,
                    &notch_item,
                    &dock_item,
                    &shelf_item,
                    &awake_item,
                    &shield_item,
                    &pomo_item,
                    &quit_item,
                ],
            )?;

            let te = Arc::clone(&tray_engine);
            let _tray = TrayIconBuilder::with_id("superiormac-tray")
                .title("⌘")
                .tooltip("SuperiorMac — Open-Source macOS Utility Suite")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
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
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            // Live macOS Menu Bar Stats updater (updates real menu bar title when menu_bar module is enabled)
            let stats_app = app.handle().clone();
            let stats_eng = Arc::clone(&tray_engine);
            std::thread::spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_secs(3));
                let cfg = stats_eng.get_config();
                if let Some(tray) = stats_app.tray_by_id("superiormac-tray") {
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
            commands::show_main_window,
            commands::get_permissions,
            commands::open_privacy_pane,
            commands::is_keyboard_tap_active,
            commands::list_modules,
            commands::set_module_enabled,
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
            commands::list_switch_profiles,
            commands::preview_keystroke,
            commands::preview_focus_sound,
            commands::set_focus_sound,
            commands::get_focus_sound,
            commands::pick_screen_color_native,
            commands::scan_disk_cleanup,
            commands::find_disk_duplicates,
            commands::trash_path,
            commands::list_conversion_presets,
            commands::convert_file_cmd,
            commands::capture_screenshot,
            commands::run_ocr,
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
            commands::set_display_dimming,
            commands::list_audio_devices,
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running SuperiorMac desktop application");
}
