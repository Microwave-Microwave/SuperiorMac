mod commands;
mod notch;

use commands::AppState;
use sm_modules::SuperiorMacEngine;
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let engine = Arc::new(
        SuperiorMacEngine::init().expect("Failed to initialize SuperiorMac Rust engine"),
    );

    // Lightweight lazy clipboard watcher: only polls when clipboard_history module is enabled
    let bg_engine = Arc::clone(&engine);
    std::thread::spawn(move || loop {
        let interval = bg_engine.get_config().clipboard.poll_interval_ms.max(300);
        let _ = bg_engine.poll_clipboard_once();
        std::thread::sleep(std::time::Duration::from_millis(interval));
    });

    let tray_engine = Arc::clone(&engine);

    tauri::Builder::default()
        .manage(AppState {
            engine: Arc::clone(&engine),
        })
        .setup(move |app| {
            // Apply persisted theme and native macOS vibrancy material right on launch
            if let Some(window) = app.get_webview_window("main") {
                let saved_theme = tray_engine.get_config().general.theme;
                let tauri_theme = match saved_theme.as_str() {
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

            // Spawn the real physical-notch floating Notch Hub overlay if enabled in config.toml
            let notch_enabled = tray_engine
                .get_config()
                .is_enabled(sm_config::ModuleId::NotchHub);
            let _ = notch::ensure_notch_window(app.handle(), notch_enabled);

            // Native macOS menu bar tray icon with quick actions
            let show_item = MenuItem::with_id(app, "show", "Open SuperiorMac", true, None::<&str>)?;
            let notch_item =
                MenuItem::with_id(app, "notch", "Toggle Notch Hub Overlay", true, None::<&str>)?;
            let awake_item =
                MenuItem::with_id(app, "awake", "Keep Awake (60m)", true, None::<&str>)?;
            let shield_item = MenuItem::with_id(
                app,
                "shield",
                "Toggle Screen Share Shield",
                true,
                None::<&str>,
            )?;
            let pomo_item =
                MenuItem::with_id(app, "pomodoro", "Start 25m Pomodoro", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Quit SuperiorMac", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &show_item,
                    &notch_item,
                    &awake_item,
                    &shield_item,
                    &pomo_item,
                    &quit_item,
                ],
            )?;

            let te = Arc::clone(&tray_engine);
            let _tray = TrayIconBuilder::new()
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
                    "notch" => {
                        let currently = notch::is_notch_visible(app);
                        let _ = notch::set_notch_visible(app, !currently);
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

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::set_window_theme,
            commands::set_notch_expanded,
            commands::set_notch_visible,
            commands::is_notch_visible,
            commands::show_main_window,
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
