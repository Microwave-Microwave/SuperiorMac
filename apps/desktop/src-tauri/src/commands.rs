use sm_config::{ModuleId, SuperiorMacConfig};
use sm_macos::audio::{AppAudioEntry, AudioDevice, VolumeState};
use sm_macos::battery::{AccessoryBattery, BatteryStatus};
use sm_macos::displays::DisplayInfo;
use sm_macos::system::SystemSnapshot;
use sm_macos::windows::{ScreenRect, WindowInfo};
use sm_modules::{
    ai_usage::AiUsageReport,
    disk_cleanup::{DiskScanReport, DuplicateGroup},
    file_converter::{ConversionPreset, ConversionResult},
    keyboard_sounds::SwitchProfile,
    productivity::{CommandBarResult, TimerState},
    screen_tools::{ContrastReport, ParsedColor},
    windows_input::{ScrollingStripState, ShortcutCheatItem},
    ActionSpec, KeepAwakeState, ModuleStatus, NotchHubSnapshot, RecordingState, ShieldState,
    SuperiorMacEngine,
};
use sm_storage::{ClipboardEntry, ColorEntry, QuickNote, ShelfItem, TextSnippet};
use std::path::Path;
use std::sync::Arc;
use tauri::{AppHandle, State, Theme, WebviewWindow};

pub struct AppState {
    pub engine: Arc<SuperiorMacEngine>,
}

fn err_str(e: anyhow::Error) -> String {
    e.to_string()
}

async fn run_blocking<T: Send + 'static, F: FnOnce() -> T + Send + 'static>(
    f: F,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())
}

// --- Native Window Theme Sync & Floating Notch Overlay ---

#[tauri::command]
pub fn set_window_theme(window: WebviewWindow, theme: String) -> Result<(), String> {
    let target = match theme.as_str() {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None,
    };
    window.set_theme(target).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_notch_expanded(app: AppHandle, expanded: bool) -> Result<(), String> {
    crate::overlays::set_notch_expanded(&app, expanded)
}

#[tauri::command]
pub fn set_notch_visible(app: AppHandle, visible: bool) -> Result<bool, String> {
    crate::overlays::set_notch_visible(&app, visible)
}

#[tauri::command]
pub fn is_notch_visible(app: AppHandle) -> bool {
    crate::overlays::is_notch_visible(&app)
}

#[tauri::command]
pub fn toggle_floating_command_bar(app: AppHandle) -> Result<bool, String> {
    crate::overlays::toggle_command_bar(&app)
}

#[tauri::command]
pub fn hide_floating_command_bar(app: AppHandle) {
    crate::overlays::hide_command_bar(&app);
}

#[tauri::command]
pub fn set_widget_dock_visible(app: AppHandle, visible: bool) -> Result<bool, String> {
    crate::overlays::set_widget_dock_visible(&app, visible)
}

#[tauri::command]
pub fn set_file_shelf_visible(app: AppHandle, visible: bool) -> Result<bool, String> {
    crate::overlays::set_file_shelf_visible(&app, visible)
}

#[tauri::command]
pub fn set_clean_mode_fullscreen(
    app: AppHandle,
    state: State<'_, AppState>,
    active: bool,
) -> Result<bool, String> {
    state.engine.set_clean_mode(active);
    let res = crate::overlays::set_clean_mode_overlay(&app, active);
    if res.is_err() && active {
        state.engine.set_clean_mode(false);
    }
    res
}

#[tauri::command]
pub fn set_cursor_spotlight(app: AppHandle, active: bool, radius: u16) -> Result<bool, String> {
    crate::overlays::set_cursor_spotlight(&app, active, radius)
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<(), String> {
    let _ = crate::show_or_recreate_main_window(&app);
    Ok(())
}

#[tauri::command]
pub fn get_permissions() -> sm_macos::permissions::MacPermissionsStatus {
    sm_macos::permissions::check_permissions()
}

#[tauri::command]
pub fn open_privacy_pane(pane: String) -> Result<(), String> {
    sm_macos::permissions::open_privacy_pane(&pane).map_err(err_str)
}

#[tauri::command]
pub fn is_keyboard_tap_active(state: State<'_, AppState>) -> bool {
    state.engine.is_keyboard_tap_active()
}

#[tauri::command]
pub fn is_multitouch_active(state: State<'_, AppState>) -> bool {
    state.engine.is_multitouch_active()
}

// --- Core & Config ---

fn sync_app_runtime(app: &AppHandle, cfg: &SuperiorMacConfig) {
    let spot_on = cfg.is_active(ModuleId::MouseCursor) && cfg.input.cursor_spotlight_enabled;
    let _ = crate::overlays::set_cursor_spotlight(app, spot_on, cfg.input.cursor_spotlight_radius);
    crate::sync_app_shortcuts(app, cfg);
}

#[tauri::command]
pub fn list_modules(state: State<'_, AppState>) -> Vec<ModuleStatus> {
    state.engine.list_modules()
}

#[tauri::command]
pub fn set_module_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<ModuleStatus, String> {
    let status = state.engine.set_module_enabled(&id, enabled).map_err(err_str)?;
    let cfg = state.engine.get_config();
    let active = cfg.general.master_enabled && enabled;
    match status.id.as_str() {
        "notch_hub" => {
            let _ = crate::overlays::set_notch_visible(&app, active);
        }
        "widget_dock" => {
            let _ = crate::overlays::set_widget_dock_visible(&app, active);
        }
        "file_shelf" => {
            let _ = crate::overlays::set_file_shelf_visible(&app, active);
        }
        _ => {}
    }
    sync_app_runtime(&app, &cfg);
    Ok(status)
}

#[tauri::command]
pub fn set_master_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<SuperiorMacConfig, String> {
    let updated = state.engine.set_master_enabled(enabled).map_err(err_str)?;
    crate::sync_master_service_overlays(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> SuperiorMacConfig {
    state.engine.get_config()
}

#[tauri::command]
pub fn get_config_toml(state: State<'_, AppState>) -> Result<String, String> {
    state.engine.get_config_toml().map_err(err_str)
}

#[tauri::command]
pub fn update_config_toml(
    app: AppHandle,
    state: State<'_, AppState>,
    raw: String,
) -> Result<SuperiorMacConfig, String> {
    let cfg = state.engine.update_config_toml(&raw).map_err(err_str)?;
    sync_app_runtime(&app, &cfg);
    Ok(cfg)
}

#[tauri::command]
pub fn update_config(
    app: AppHandle,
    state: State<'_, AppState>,
    config: SuperiorMacConfig,
) -> Result<SuperiorMacConfig, String> {
    let cfg = state.engine.update_config(config).map_err(err_str)?;
    sync_app_runtime(&app, &cfg);
    Ok(cfg)
}

#[tauri::command]
pub fn get_config_path() -> String {
    SuperiorMacConfig::default_config_path()
        .to_string_lossy()
        .to_string()
}

// --- Actions & Command Bar ---

#[tauri::command]
pub fn list_actions(state: State<'_, AppState>, query: Option<String>) -> Vec<ActionSpec> {
    state.engine.list_actions(query.as_deref())
}

#[tauri::command]
pub async fn run_action(state: State<'_, AppState>, action_id: String) -> Result<String, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.run_action(&action_id).map_err(err_str)).await?
}

#[tauri::command]
pub async fn command_bar_search(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<CommandBarResult>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.command_bar_search(&query)).await
}

#[tauri::command]
pub async fn launch_app(app_name: String) -> Result<(), String> {
    run_blocking(move || sm_macos::windows::activate_app(&app_name).map_err(err_str)).await?
}

// --- Notch Hub, Timers & Notes ---

#[tauri::command]
pub async fn get_notch_hub(state: State<'_, AppState>) -> Result<NotchHubSnapshot, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.notch_hub_snapshot()).await
}

#[tauri::command]
pub fn start_timer(state: State<'_, AppState>, label: String, minutes: u64) -> TimerState {
    state.engine.start_timer(&label, minutes)
}

#[tauri::command]
pub fn stop_timer(state: State<'_, AppState>) -> TimerState {
    state.engine.stop_timer()
}

#[tauri::command]
pub async fn media_control(action: String) -> Result<(), String> {
    run_blocking(move || sm_macos::audio::media_command(&action).map_err(err_str)).await?
}

#[tauri::command]
pub fn list_notes(state: State<'_, AppState>) -> Result<Vec<QuickNote>, String> {
    state.engine.storage.list_notes().map_err(err_str)
}

#[tauri::command]
pub fn add_note(state: State<'_, AppState>, content: String) -> Result<QuickNote, String> {
    state.engine.storage.add_note(&content).map_err(err_str)
}

#[tauri::command]
pub fn toggle_note(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    state.engine.storage.toggle_note(&id).map_err(err_str)
}

#[tauri::command]
pub fn delete_note(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.storage.delete_note(&id).map_err(err_str)
}

// --- Windows & Input ---

#[tauri::command]
pub async fn list_windows(state: State<'_, AppState>) -> Result<Vec<WindowInfo>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.list_windows()).await
}

#[tauri::command]
pub async fn snap_window(
    state: State<'_, AppState>,
    layout: String,
    app_name: Option<String>,
) -> Result<ScreenRect, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || {
        engine
            .snap_window(&layout, app_name.as_deref())
            .map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub async fn undo_window_snap(state: State<'_, AppState>) -> Result<bool, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.undo_window_snap().map_err(err_str)).await?
}

#[tauri::command]
pub async fn scrolling_windows(
    state: State<'_, AppState>,
    cmd: String,
    arg: Option<String>,
) -> Result<ScrollingStripState, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || {
        engine
            .scrolling_windows_command(&cmd, arg.as_deref())
            .map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub async fn quit_app_by_name(app_name: String) -> Result<(), String> {
    run_blocking(move || sm_macos::windows::quit_app(&app_name).map_err(err_str)).await?
}

#[tauri::command]
pub async fn set_hyper_key(state: State<'_, AppState>, enabled: bool) -> Result<bool, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.set_hyper_key(enabled).map_err(err_str)).await?
}

#[tauri::command]
pub fn get_hyper_key(state: State<'_, AppState>) -> bool {
    state.engine.is_hyper_key_active()
}

#[tauri::command]
pub fn get_cheatsheet() -> Vec<ShortcutCheatItem> {
    sm_modules::windows_input::built_in_cheatsheet()
}

// --- Clipboard, Snippets & File Shelf ---

#[tauri::command]
pub async fn list_clipboard(
    state: State<'_, AppState>,
    query: Option<String>,
) -> Result<Vec<ClipboardEntry>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || {
        let _ = engine.poll_clipboard_once();
        engine
            .storage
            .list_clipboard(query.as_deref(), 100)
            .map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub fn copy_text(state: State<'_, AppState>, text: String) -> Result<(), String> {
    sm_macos::clipboard::set_clipboard_text(&text).map_err(err_str)?;
    let kind = sm_macos::clipboard::classify_clipboard_text(&text);
    let _ = state
        .engine
        .storage
        .add_clipboard(&text, kind, Some("SuperiorMac"), 500);
    Ok(())
}

#[tauri::command]
pub fn toggle_clipboard_pin(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    state.engine.storage.toggle_clipboard_pin(&id).map_err(err_str)
}

#[tauri::command]
pub fn delete_clipboard(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.storage.delete_clipboard(&id).map_err(err_str)
}

#[tauri::command]
pub fn clear_clipboard(state: State<'_, AppState>, keep_pinned: bool) -> Result<usize, String> {
    state
        .engine
        .storage
        .clear_clipboard(keep_pinned)
        .map_err(err_str)
}

#[tauri::command]
pub fn list_snippets(state: State<'_, AppState>) -> Result<Vec<TextSnippet>, String> {
    state.engine.list_snippets().map_err(err_str)
}

#[tauri::command]
pub fn upsert_snippet(
    state: State<'_, AppState>,
    id: Option<String>,
    keyword: String,
    title: String,
    body: String,
    folder: String,
) -> Result<TextSnippet, String> {
    state
        .engine
        .storage
        .upsert_snippet(id.as_deref(), &keyword, &title, &body, &folder)
        .map_err(err_str)
}

#[tauri::command]
pub fn delete_snippet(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.storage.delete_snippet(&id).map_err(err_str)
}

#[tauri::command]
pub fn expand_snippet(
    state: State<'_, AppState>,
    id: String,
    body: String,
) -> Result<String, String> {
    let expanded = sm_modules::snippets::expand_snippet_template(&body, None);
    let _ = state.engine.storage.increment_snippet_use(&id);
    let _ = sm_macos::clipboard::set_clipboard_text(&expanded);
    Ok(expanded)
}

#[tauri::command]
pub fn list_shelf_items(state: State<'_, AppState>) -> Result<Vec<ShelfItem>, String> {
    state.engine.storage.list_shelf_items().map_err(err_str)
}

#[tauri::command]
pub fn add_shelf_file(state: State<'_, AppState>, path: String) -> Result<ShelfItem, String> {
    state
        .engine
        .add_file_to_shelf(Path::new(&path))
        .map_err(err_str)
}

#[tauri::command]
pub fn remove_shelf_item(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.engine.storage.remove_shelf_item(&id).map_err(err_str)
}

#[tauri::command]
pub fn reveal_file(path: String) -> Result<(), String> {
    sm_macos::system::reveal_in_finder(Path::new(&path)).map_err(err_str)
}

#[tauri::command]
pub async fn zip_shelf_items(state: State<'_, AppState>) -> Result<String, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.zip_shelf_items().map_err(err_str)).await?
}

// --- Keyboard & Focus Sounds ---

#[tauri::command]
pub fn list_switch_profiles() -> Vec<SwitchProfile> {
    sm_modules::keyboard_sounds::switch_profiles()
}

#[tauri::command]
pub fn preview_keystroke(
    state: State<'_, AppState>,
    profile_id: String,
    volume: f32,
    is_spacebar: bool,
) {
    let cfg = state.engine.get_config();
    sm_modules::keyboard_sounds::play_keystroke_preview(
        &profile_id,
        volume,
        is_spacebar,
        cfg.keyboard_sounds.custom_sound_path,
        cfg.keyboard_sounds.custom_spacebar_path,
    );
}

#[tauri::command]
pub async fn import_custom_key_sound(
    state: State<'_, AppState>,
    src_path: String,
    is_spacebar: bool,
) -> Result<SuperiorMacConfig, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || {
        let saved_path =
            sm_modules::keyboard_sounds::import_custom_sound(Path::new(&src_path), is_spacebar)
                .map_err(err_str)?;
        let mut cfg = engine.get_config();
        cfg.keyboard_sounds.profile = "custom".to_string();
        if is_spacebar {
            cfg.keyboard_sounds.custom_spacebar_path = Some(saved_path);
        } else {
            cfg.keyboard_sounds.custom_sound_path = Some(saved_path);
        }
        engine.update_config(cfg).map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub async fn pick_file_dialog(
    prompt: String,
    extensions: Vec<String>,
    directory: bool,
) -> Result<Option<String>, String> {
    run_blocking(move || {
        sm_macos::system::pick_file_dialog(&prompt, &extensions, directory).map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub fn preview_focus_sound(kind: String, volume: f32) {
    sm_modules::keyboard_sounds::play_focus_sound_sample(&kind, volume, 2.2);
}

#[tauri::command]
pub fn set_focus_sound(
    state: State<'_, AppState>,
    kind: String,
    volume: f32,
) -> Option<String> {
    state.engine.set_focus_sound(&kind, volume)
}

#[tauri::command]
pub fn get_focus_sound(state: State<'_, AppState>) -> Option<String> {
    state.engine.current_focus_sound()
}

#[tauri::command]
pub async fn pick_screen_color_native() -> Result<String, String> {
    run_blocking(|| sm_macos::capture::pick_screen_color_native().map_err(err_str)).await?
}

// --- Disk Cleanup & File Converter ---

#[tauri::command]
pub async fn scan_disk_cleanup() -> Result<DiskScanReport, String> {
    run_blocking(sm_modules::disk_cleanup::scan_cleanup_categories).await
}

#[tauri::command]
pub async fn find_disk_duplicates(
    path: String,
    min_bytes: u64,
) -> Result<Vec<DuplicateGroup>, String> {
    run_blocking(move || {
        sm_modules::disk_cleanup::find_duplicates(Path::new(&path), min_bytes, 40).map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub async fn trash_path(path: String) -> Result<(), String> {
    run_blocking(move || sm_modules::disk_cleanup::safe_trash_path(Path::new(&path)).map_err(err_str))
        .await?
}

#[tauri::command]
pub async fn clear_cache_category(category_id: String) -> Result<usize, String> {
    run_blocking(move || {
        sm_modules::disk_cleanup::clear_safe_category_to_trash(&category_id).map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub fn list_conversion_presets() -> Vec<ConversionPreset> {
    sm_modules::file_converter::built_in_presets()
}

#[tauri::command]
pub async fn convert_file_cmd(
    input_path: String,
    target_format: String,
    out_dir: Option<String>,
) -> Result<ConversionResult, String> {
    run_blocking(move || {
        sm_modules::file_converter::convert_file(
            Path::new(&input_path),
            &target_format,
            out_dir.as_deref().map(Path::new),
        )
        .map_err(err_str)
    })
    .await?
}

// --- Capture, OCR, Recorder & Color/Screen Tools ---

#[tauri::command]
pub async fn capture_screenshot(
    state: State<'_, AppState>,
    mode: String,
) -> Result<String, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.capture_screenshot(&mode).map_err(err_str)).await?
}

#[tauri::command]
pub async fn run_ocr(state: State<'_, AppState>, image_path: String) -> Result<String, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.ocr_file(Path::new(&image_path), &[]).map_err(err_str)).await?
}

#[tauri::command]
pub async fn read_image_thumbnail(
    state: State<'_, AppState>,
    image_path: String,
) -> Result<String, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || {
        engine
            .read_image_thumbnail_data_url(Path::new(&image_path))
            .map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub async fn copy_image_to_clipboard(
    state: State<'_, AppState>,
    image_path: String,
) -> Result<(), String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || {
        engine
            .copy_image_to_clipboard(Path::new(&image_path))
            .map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub fn start_recording(
    state: State<'_, AppState>,
    include_audio: bool,
) -> Result<RecordingState, String> {
    state.engine.start_recording(include_audio).map_err(err_str)
}

#[tauri::command]
pub fn stop_recording(state: State<'_, AppState>) -> RecordingState {
    state.engine.stop_recording()
}

#[tauri::command]
pub fn get_recording_state(state: State<'_, AppState>) -> RecordingState {
    state.engine.recording_state()
}

#[tauri::command]
pub fn analyze_color(fg: String, bg: String) -> Result<(ParsedColor, ContrastReport), String> {
    let parsed = sm_modules::screen_tools::parse_hex_color(&fg).map_err(err_str)?;
    let contrast = sm_modules::screen_tools::wcag_contrast(&fg, &bg).map_err(err_str)?;
    Ok((parsed, contrast))
}

#[tauri::command]
pub fn save_color(
    state: State<'_, AppState>,
    hex: String,
    label: Option<String>,
) -> Result<ColorEntry, String> {
    state
        .engine
        .pick_and_save_color(&hex, label.as_deref())
        .map_err(err_str)
}

#[tauri::command]
pub fn list_colors(state: State<'_, AppState>) -> Result<Vec<ColorEntry>, String> {
    state.engine.storage.list_colors(40).map_err(err_str)
}

// --- System, Displays, Audio, Battery, Power, Shield, AI & MCP ---

#[tauri::command]
pub async fn get_system_snapshot(state: State<'_, AppState>) -> Result<SystemSnapshot, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.system_snapshot()).await
}

#[tauri::command]
pub async fn get_battery_status(state: State<'_, AppState>) -> Result<BatteryStatus, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.battery_status().map_err(err_str)).await?
}

#[tauri::command]
pub async fn get_accessory_batteries(
    state: State<'_, AppState>,
) -> Result<Vec<AccessoryBattery>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.accessory_batteries()).await
}

#[tauri::command]
pub async fn list_displays(state: State<'_, AppState>) -> Result<Vec<DisplayInfo>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.list_displays().map_err(err_str)).await?
}

#[tauri::command]
pub async fn toggle_dark_mode() -> Result<bool, String> {
    run_blocking(|| sm_macos::displays::toggle_dark_mode().map_err(err_str)).await?
}

#[tauri::command]
pub async fn nudge_brightness(up: bool) -> Result<(), String> {
    run_blocking(move || sm_macos::displays::nudge_brightness(up).map_err(err_str)).await?
}

#[tauri::command]
pub async fn get_display_brightness() -> Result<Option<f32>, String> {
    run_blocking(sm_macos::displays::get_display_brightness).await
}

#[tauri::command]
pub async fn set_display_brightness(level: f32) -> Result<f32, String> {
    run_blocking(move || sm_macos::displays::set_display_brightness(level).map_err(err_str)).await?
}

#[tauri::command]
pub fn set_display_dimming(
    app: AppHandle,
    state: State<'_, AppState>,
    pct: u8,
) -> Result<u8, String> {
    let v = state.engine.set_dimming(pct);
    crate::overlays::set_dimming_shade(&app, v)
}

#[tauri::command]
pub async fn list_audio_devices(state: State<'_, AppState>) -> Result<Vec<AudioDevice>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.list_audio_devices().map_err(err_str)).await?
}

#[tauri::command]
pub async fn set_default_audio_device(name: String, is_input: bool) -> Result<(), String> {
    run_blocking(move || {
        sm_macos::audio::set_default_audio_device_by_name(&name, is_input).map_err(err_str)
    })
    .await?
}

#[tauri::command]
pub async fn list_app_audio_levels() -> Result<Vec<AppAudioEntry>, String> {
    run_blocking(sm_macos::audio::list_app_audio_levels).await
}

#[tauri::command]
pub async fn set_app_volume(app_name: String, percent: u8) -> Result<(), String> {
    run_blocking(move || sm_macos::audio::set_app_volume(&app_name, percent).map_err(err_str))
        .await?
}

#[tauri::command]
pub async fn get_volume_state(state: State<'_, AppState>) -> Result<VolumeState, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.volume_state().map_err(err_str)).await?
}

#[tauri::command]
pub async fn set_output_volume(percent: u8) -> Result<(), String> {
    run_blocking(move || sm_macos::audio::set_output_volume(percent).map_err(err_str)).await?
}

#[tauri::command]
pub async fn set_output_muted(muted: bool) -> Result<(), String> {
    run_blocking(move || sm_macos::audio::set_output_muted(muted).map_err(err_str)).await?
}

#[tauri::command]
pub async fn set_input_volume(percent: u8) -> Result<(), String> {
    run_blocking(move || sm_macos::audio::set_input_volume(percent).map_err(err_str)).await?
}

#[tauri::command]
pub fn get_keep_awake(state: State<'_, AppState>) -> KeepAwakeState {
    state.engine.keep_awake_state()
}

#[tauri::command]
pub fn start_keep_awake(
    state: State<'_, AppState>,
    minutes: Option<u64>,
    reason: Option<String>,
) -> Result<KeepAwakeState, String> {
    state
        .engine
        .start_keep_awake(minutes, None, reason)
        .map_err(err_str)
}

#[tauri::command]
pub fn stop_keep_awake(state: State<'_, AppState>) -> KeepAwakeState {
    state.engine.stop_keep_awake()
}

#[tauri::command]
pub async fn detect_active_ai_agents(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.detect_active_ai_agents()).await
}

#[tauri::command]
pub async fn toggle_screen_shield(state: State<'_, AppState>) -> Result<ShieldState, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.toggle_screen_shield().map_err(err_str)).await?
}

#[tauri::command]
pub async fn get_ai_usage(state: State<'_, AppState>) -> Result<AiUsageReport, String> {
    let engine = Arc::clone(&state.engine);
    run_blocking(move || engine.ai_usage_report()).await
}

#[tauri::command]
pub fn get_mcp_snippet() -> String {
    serde_json::to_string_pretty(&sm_mcp::client_config_snippet("superiormac"))
        .unwrap_or_default()
}

// --- GitHub Releases Auto-Updater ---

#[tauri::command]
pub fn get_app_version() -> String {
    crate::updater::CURRENT_VERSION.to_string()
}

#[tauri::command]
pub async fn check_for_updates() -> Result<crate::updater::UpdateInfo, String> {
    run_blocking(|| crate::updater::check_for_updates().map_err(err_str)).await?
}

#[tauri::command]
pub async fn download_and_install_update(
    app: AppHandle,
    info: crate::updater::UpdateInfo,
) -> Result<(), String> {
    run_blocking(move || crate::updater::download_and_install_update(&app, &info).map_err(err_str))
        .await?
}

#[tauri::command]
pub async fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Only http/https URLs are supported".to_string());
    }
    run_blocking(move || {
        sm_macos::run_cmd("/usr/bin/open", &[&url])
            .map(|_| ())
            .map_err(err_str)
    })
    .await?
}
