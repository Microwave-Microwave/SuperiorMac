export interface ModuleStatus {
  id: string;
  name: string;
  category: string;
  enabled: boolean;
  summary: string;
}

export interface AppShortcutBinding {
  app_name: string;
  shortcut: string;
}

export interface SuperiorMacConfig {
  general: {
    master_enabled: boolean;
    launch_at_login: boolean;
    theme: "system" | "light" | "dark";
    accent_color: string;
    show_menu_bar_icon: boolean;
    command_bar_shortcut: string;
    clipboard_shortcut: string;
    window_switcher_shortcut: string;
  };
  modules: Record<string, boolean>;
  notch_hub: {
    media_auto_pause: boolean;
    show_clock_at_rest: boolean;
    show_ai_agent_alerts: boolean;
    show_drop_shelf: boolean;
  };
  clipboard: {
    max_items: number;
    poll_interval_ms: number;
    skip_concealed: boolean;
    excluded_apps: string[];
  };
  keyboard_sounds: {
    profile: string;
    volume: number;
    include_mouse_clicks: boolean;
    play_key_up: boolean;
    custom_sound_path: string | null;
    custom_spacebar_path: string | null;
  };
  battery: {
    charge_limit_enabled: boolean;
    charge_limit_percent: number;
    pause_for_calendar_trips: boolean;
    auto_discharge_enabled: boolean;
  };
  window_manager: {
    gap_px: number;
    show_snap_preview: boolean;
    scrolling_default_width_pct: number;
  };
  input: {
    smooth_mouse_scroll: boolean;
    reverse_mouse_scroll: boolean;
    cursor_spotlight_enabled: boolean;
    cursor_spotlight_radius: number;
    three_finger_middle_click: boolean;
    gesture_left_edge_brightness: boolean;
    gesture_right_edge_volume: boolean;
    gesture_top_right_mute: boolean;
    gesture_corner_play_pause: boolean;
  };
  app_shortcuts: AppShortcutBinding[];
  ai_usage: {
    local_logs_enabled: boolean;
    poll_anthropic_limits: boolean;
    poll_openai_limits: boolean;
    lookback_days: number;
  };
  power: {
    keep_awake_while_ai_works: boolean;
    break_interval_minutes: number;
    break_duration_seconds: number;
    auto_quit_idle_minutes: number;
    auto_quit_apps: string[];
  };
  menu_bar: {
    show_cpu: boolean;
    show_memory: boolean;
    show_battery: boolean;
    show_network: boolean;
    refresh_interval_secs: number;
  };
  audio: {
    output_priority: string[];
    input_priority: string[];
    focus_sound: string;
    focus_volume: number;
  };
  mcp: {
    allow_destructive_actions: boolean;
  };
}

export interface SystemSnapshot {
  hostname: string;
  os_version: string;
  arch: string;
  cpu_usage_pct: number;
  cpu_cores: number;
  memory_used_gb: number;
  memory_total_gb: number;
  memory_pct: number;
  disk_used_gb: number;
  disk_total_gb: number;
  disk_pct: number;
  uptime_secs: number;
  dark_mode: boolean;
  desktop_icons_hidden: boolean;
}

export interface BatteryStatus {
  present: boolean;
  percent: number;
  is_charging: boolean;
  external_connected: boolean;
  fully_charged: boolean;
  cycle_count: number;
  health_percent: number;
  temperature_c: number;
  voltage_v: number;
  amperage_ma: number;
  power_watts: number;
  adapter_watts: number | null;
  time_remaining_min: number | null;
  design_capacity_mah: number;
  max_capacity_mah: number;
  current_capacity_mah: number;
}

export interface AccessoryBattery {
  name: string;
  kind: string;
  battery_percent: number | null;
  left_percent: number | null;
  right_percent: number | null;
  case_percent: number | null;
  connected: boolean;
}

export interface DisplayInfo {
  id: string;
  name: string;
  resolution: string;
  is_builtin: boolean;
  is_retina: boolean;
  is_main: boolean;
  connection_type: string;
}

export interface AudioDevice {
  name: string;
  manufacturer: string;
  is_input: boolean;
  is_output: boolean;
  is_default_output: boolean;
  is_default_input: boolean;
  transport: string;
  sample_rate: number | null;
}

export interface AppAudioEntry {
  app_name: string;
  volume: number;
  supports_volume: boolean;
  is_playing: boolean;
}

export interface VolumeState {
  output_volume: number;
  output_muted: boolean;
  input_volume: number;
  alert_volume: number;
}

export interface NowPlayingInfo {
  app: string;
  title: string;
  artist: string;
  album: string;
  is_playing: boolean;
  position_secs: number;
  duration_secs: number;
  artwork_data_url?: string | null;
}

export interface TimerState {
  active: boolean;
  label: string;
  total_secs: number;
  remaining_secs: number;
  started_at_epoch: number | null;
}

export interface QuickNote {
  id: string;
  content: string;
  completed: boolean;
  updated_at: string;
}

export interface NotchHubSnapshot {
  now_playing: NowPlayingInfo | null;
  timer: TimerState;
  battery: BatteryStatus;
  notes: QuickNote[];
  shelf_count: number;
  keep_awake_active: boolean;
  shield_active: boolean;
}

export interface WindowInfo {
  app_name: string;
  bundle_id: string;
  title: string;
  pid: number;
  x: number;
  y: number;
  width: number;
  height: number;
  is_frontmost: boolean;
}

export interface ScrollingStripState {
  active_index: number;
  width_percent: number;
  columns: string[];
}

export interface ShortcutCheatItem {
  category: string;
  action: string;
  keys: string;
}

export interface ClipboardEntry {
  id: string;
  content: string;
  content_type: string;
  source_app: string | null;
  pinned: boolean;
  created_at: string;
}

export interface TextSnippet {
  id: string;
  keyword: string;
  title: string;
  body: string;
  folder: string;
  use_count: number;
  updated_at: string;
}

export interface ShelfItem {
  id: string;
  path: string;
  name: string;
  size_bytes: number;
  is_managed_copy: boolean;
  added_at: string;
}

export interface SwitchProfile {
  id: string;
  name: string;
  feel: string;
  description: string;
  supports_key_up: boolean;
  is_custom: boolean;
}

export interface CleanupCategory {
  id: string;
  name: string;
  description: string;
  path: string;
  size_bytes: number;
  file_count: number;
  safe_to_clear: boolean;
  exists: boolean;
}

export interface DiskScanReport {
  categories: CleanupCategory[];
  total_reclaimable_bytes: number;
  scanned_at: string;
}

export interface DuplicateGroup {
  hash: string;
  size_bytes: number;
  wasted_bytes: number;
  files: string[];
}

export interface ConversionPreset {
  id: string;
  name: string;
  category: string;
  target_format: string;
  description: string;
}

export interface ConversionResult {
  input_path: string;
  output_path: string;
  input_bytes: number;
  output_bytes: number;
  savings_pct: number;
  engine: string;
}

export interface ParsedColor {
  r: number;
  g: number;
  b: number;
  hex: string;
  rgb: string;
  hsl: string;
  oklch: string;
  relative_luminance: number;
  contrast_on_white: number;
  contrast_on_black: number;
}

export interface ContrastReport {
  fg_hex: string;
  bg_hex: string;
  ratio: number;
  aa_normal: boolean;
  aa_large: boolean;
  aaa_normal: boolean;
  aaa_large: boolean;
}

export interface ColorEntry {
  id: string;
  hex: string;
  rgb: string;
  hsl: string;
  oklch: string;
  label: string | null;
  picked_at: string;
}

export interface KeepAwakeState {
  active: boolean;
  reason: string | null;
  minutes: number | null;
  pid: number | null;
}

export interface RecordingState {
  active: boolean;
  output_path: string | null;
  started_at: string | null;
}

export interface ShieldState {
  active: boolean;
  desktop_icons_hidden: boolean;
}

export interface AiToolUsage {
  tool: string;
  installed: boolean;
  session_count: number;
  message_count: number;
  input_tokens: number;
  output_tokens: number;
  cache_read_tokens: number;
  estimated_cost_usd: number;
  status_note: string;
  dashboard_url: string;
}

export interface AiUsageReport {
  tools: AiToolUsage[];
  total_tokens: number;
  total_estimated_cost_usd: number;
  live_polling_enabled: boolean;
  generated_at: string;
}

export interface CommandBarResult {
  id: string;
  kind: string;
  title: string;
  subtitle: string;
  payload: string;
  score: number;
}

export interface ActionSpec {
  id: string;
  module: string;
  title: string;
  description: string;
  destructive: boolean;
}

export interface UpdateInfo {
  current_version: string;
  latest_version: string;
  update_available: boolean;
  release_name: string;
  release_notes: string;
  published_at: string | null;
  html_url: string;
  download_url: string | null;
  asset_name: string | null;
  asset_size_bytes: number;
  checksum_url: string | null;
  repo: string;
}

export interface UpdateProgressEvent {
  stage: string;
  percent: number;
  downloaded_bytes: number;
  total_bytes: number;
  message: string;
}
