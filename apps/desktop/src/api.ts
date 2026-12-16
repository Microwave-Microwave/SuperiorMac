import { invoke } from "@tauri-apps/api/core";
import type {
  AccessoryBattery,
  ActionSpec,
  AiUsageReport,
  AppAudioEntry,
  AudioDevice,
  BatteryStatus,
  ClipboardEntry,
  ColorEntry,
  CommandBarResult,
  ContrastReport,
  ConversionPreset,
  ConversionResult,
  DiskScanReport,
  DisplayInfo,
  DuplicateGroup,
  KeepAwakeState,
  ModuleStatus,
  NotchHubSnapshot,
  ParsedColor,
  QuickNote,
  RecordingState,
  ScrollingStripState,
  ShelfItem,
  ShieldState,
  ShortcutCheatItem,
  SuperiorMacConfig,
  SwitchProfile,
  SystemSnapshot,
  TextSnippet,
  TimerState,
  UpdateInfo,
  VolumeState,
  WindowInfo,
} from "./types";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export const isTauriRuntime = () =>
  typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);

async function call<T>(cmd: string, args?: Record<string, unknown>, fallback?: () => T): Promise<T> {
  if (isTauriRuntime()) {
    return invoke<T>(cmd, args);
  }
  if (fallback) {
    return fallback();
  }
  throw new Error(`Command '${cmd}' requires the native Tauri desktop runtime`);
}

const PREVIEW_CONFIG_KEY = "superiormac_preview_config_v2";

const PREVIEW_MODULES_DEF: Omit<ModuleStatus, "enabled">[] = [
  { id: "disk_cleanup", name: "Disk Cleanup", category: "Storage", summary: "See what fills your disk, find BLAKE3 byte-for-byte duplicates & safely Trash caches." },
  { id: "file_converter", name: "File Converter", category: "Storage", summary: "Convert images, video, audio & archives locally via Rust image/zstd/zip & VideoToolbox ffmpeg." },
  { id: "notch_hub", name: "Notch Hub", category: "Notch & Widgets", summary: "Your notch with a purpose: timers, music, Media Auto Pause, AI agents, notes & file drop." },
  { id: "widget_dock", name: "Widget Dock", category: "Notch & Widgets", summary: "Translucent floating macOS widgets for live stats, battery, clipboard & quick tasks." },
  { id: "window_manager", name: "Window Manager", category: "Windows", summary: "Snap windows into halves, thirds, quarters & Fill the Rest, or glide in Scrolling mode." },
  { id: "window_switcher", name: "Window Switcher", category: "Windows", summary: "Switch to any open window across apps with live geometry & instant fuzzy search." },
  { id: "command_bar", name: "Command Bar", category: "Productivity", summary: "Open any app, run any SuperiorMac action, calculate math, snippets & clipboard from ⌘K." },
  { id: "clipboard_history", name: "Clipboard History", category: "Productivity", summary: "Searchable local SQLite clipboard history that skips password managers & concealed items." },
  { id: "file_shelf", name: "File Shelf", category: "Productivity", summary: "Park files mid-drag, convert or zip them in place, then drop anywhere cleanly." },
  { id: "text_snippets", name: "Text Snippets", category: "Productivity", summary: "Type short abbreviations with dynamic {{date}}, {{time}}, {{uuid}} & {{clipboard}} expansion." },
  { id: "app_shortcuts", name: "App Shortcuts", category: "Productivity", summary: "Open or switch to your favorite Mac apps instantly with dedicated global shortcuts." },
  { id: "shortcut_cheatsheet", name: "Shortcut Cheat Sheet", category: "Keyboard & Trackpad", summary: "Instant searchable reference for every SuperiorMac & macOS keyboard shortcut." },
  { id: "keyboard_sounds", name: "Keyboard Sounds", category: "Keyboard & Trackpad", summary: "Low-latency pure-Rust DSP mechanical switches (Topre, MX Blue/Red/Brown/Black, Model F)." },
  { id: "keyboard_clean_mode", name: "Keyboard Clean Mode", category: "Keyboard & Trackpad", summary: "Lock your display & keyboard cleanly while wiping dust off your MacBook." },
  { id: "mouse_cursor", name: "Mouse & Cursor", category: "Keyboard & Trackpad", summary: "Smooth mouse scrolling, natural scroll tuning & cursor spotlight highlight for demos." },
  { id: "middle_click", name: "Middle Click", category: "Keyboard & Trackpad", summary: "Three-finger trackpad tap to middle-click links, tabs & canvas panning." },
  { id: "trackpad_gestures", name: "Trackpad Gestures", category: "Keyboard & Trackpad", summary: "Slide along trackpad edges for volume & brightness, and tap corners to mute or play." },
  { id: "keyboard_remapping", name: "Keyboard Remapping", category: "Keyboard & Trackpad", summary: "Zero-latency Apple hidutil Caps Lock → Hyper Key (F18) & custom key remaps." },
  { id: "display_control", name: "Display Control", category: "Display & Sound", summary: "Built-in & external display info, Dark Mode switch, brightness & software dimming shade." },
  { id: "audio_control", name: "Audio Control", category: "Display & Sound", summary: "CoreAudio device switcher, output/mic volume controls & Rust DSP ambient focus sounds." },
  { id: "screen_shield", name: "Screen Share Shield", category: "Privacy & Power", summary: "Share your screen cleanly: hide Desktop icons & clutter with one click before calls." },
  { id: "keep_awake", name: "Keep Awake", category: "Privacy & Power", summary: "Keep Mac awake on timers or automatically while Claude Code / Codex / AI agents work." },
  { id: "battery_care", name: "Battery Care", category: "Privacy & Power", summary: "Live AppleSmartBattery wattage/health/cycles, Bluetooth batteries & auditable SMC charge limit." },
  { id: "auto_quit", name: "Auto Quit", category: "Privacy & Power", summary: "Automatically hide or quit idle apps you haven't used for a while to save RAM & battery." },
  { id: "screenshots_ocr", name: "Screenshots & OCR", category: "Capture & AI", summary: "Native macOS screencapture paired with 100% offline Apple Vision text recognition." },
  { id: "screen_recorder", name: "Screen Recorder", category: "Capture & AI", summary: "Hardware-encoded screen & audio recorder ready for instant MP4 or Palette GIF export." },
  { id: "screen_tools", name: "Color & Screen Tools", category: "Capture & AI", summary: "HEX/RGB/HSL/OKLCH color picker, WCAG 2.1 AA/AAA contrast auditor & screen utilities." },
  { id: "menu_bar", name: "Menu Bar & Stats", category: "Capture & AI", summary: "Live CPU, unified memory, storage & battery tray telemetry right in your macOS menu bar." },
  { id: "ai_usage", name: "AI Usage Center", category: "Capture & AI", summary: "Offline-first token, session & cost tracker for Claude Code, Codex, Gemini & Cursor." },
  { id: "config_mcp", name: "Config & MCP Server", category: "Capture & AI", summary: "Dotfiles-ready config.toml live editor, CLI & 11-tool JSON-RPC 2.0 MCP server." },
];

function defaultPreviewConfig(): SuperiorMacConfig {
  const modules: Record<string, boolean> = {};
  const enabledDefaults = new Set([
    "disk_cleanup", "file_converter", "notch_hub", "window_manager", "window_switcher",
    "command_bar", "clipboard_history", "file_shelf", "text_snippets", "app_shortcuts",
    "display_control", "audio_control", "screen_shield", "keep_awake", "battery_care",
    "screenshots_ocr", "screen_tools", "menu_bar", "ai_usage", "config_mcp",
  ]);
  for (const m of PREVIEW_MODULES_DEF) {
    modules[m.id] = enabledDefaults.has(m.id);
  }
  return {
    general: {
      master_enabled: true,
      launch_at_login: false,
      theme: "light",
      accent_color: "blue",
      show_menu_bar_icon: true,
      command_bar_shortcut: "Alt+Space",
      clipboard_shortcut: "Cmd+Shift+V",
      window_switcher_shortcut: "Alt+Tab",
    },
    modules,
    notch_hub: {
      media_auto_pause: true,
      show_clock_at_rest: true,
      show_ai_agent_alerts: true,
      show_drop_shelf: true,
    },
    clipboard: {
      max_items: 500,
      poll_interval_ms: 450,
      skip_concealed: true,
      excluded_apps: ["com.1password.1password", "com.bitwarden.desktop", "com.apple.Passwords"],
    },
    keyboard_sounds: {
      profile: "nk_cream",
      volume: 0.65,
      include_mouse_clicks: false,
      play_key_up: true,
      custom_sound_path: null,
      custom_spacebar_path: null,
    },
    battery: { charge_limit_enabled: false, charge_limit_percent: 80, pause_for_calendar_trips: false, auto_discharge_enabled: false },
    window_manager: { gap_px: 8, show_snap_preview: true, scrolling_default_width_pct: 50 },
    input: {
      smooth_mouse_scroll: true,
      reverse_mouse_scroll: false,
      cursor_spotlight_enabled: false,
      cursor_spotlight_radius: 140,
      three_finger_middle_click: false,
      gesture_left_edge_brightness: true,
      gesture_right_edge_volume: true,
      gesture_top_right_mute: true,
      gesture_corner_play_pause: true,
    },
    app_shortcuts: [
      { app_name: "Terminal", shortcut: "⌥⌘T" },
      { app_name: "Finder", shortcut: "⌥⌘F" },
      { app_name: "Safari", shortcut: "⌥⌘B" },
    ],
    ai_usage: { local_logs_enabled: true, poll_anthropic_limits: false, poll_openai_limits: false, lookback_days: 30 },
    power: { keep_awake_while_ai_works: true, break_interval_minutes: 25, break_duration_seconds: 300, auto_quit_idle_minutes: 30, auto_quit_apps: ["Preview", "Calculator"] },
    menu_bar: { show_cpu: true, show_memory: true, show_battery: true, show_network: false, refresh_interval_secs: 2 },
    audio: { output_priority: [], input_priority: [], focus_sound: "none", focus_volume: 0.35 },
    mcp: { allow_destructive_actions: false },
  };
}

function loadPreviewConfig(): SuperiorMacConfig {
  try {
    const raw = localStorage.getItem(PREVIEW_CONFIG_KEY);
    if (raw) return { ...defaultPreviewConfig(), ...JSON.parse(raw) };
  } catch {
    // ignore
  }
  return defaultPreviewConfig();
}

function savePreviewConfig(cfg: SuperiorMacConfig): SuperiorMacConfig {
  try {
    localStorage.setItem(PREVIEW_CONFIG_KEY, JSON.stringify(cfg));
  } catch {
    // ignore
  }
  return cfg;
}

const previewState = {
  config: loadPreviewConfig(),
  notes: [
    { id: "n1", content: "Review SuperiorMac 30-tool suite & MCP tools", completed: false, updated_at: new Date().toISOString() },
    { id: "n2", content: "Verify persistent settings & macOS icons", completed: false, updated_at: new Date().toISOString() },
  ] as QuickNote[],
  clipboard: [
    { id: "c1", content: "cargo test --workspace", content_type: "code", source_app: "com.apple.Terminal", pinned: true, created_at: new Date().toISOString() },
    { id: "c2", content: "https://github.com/superiormac/superiormac", content_type: "url", source_app: "com.apple.Safari", pinned: false, created_at: new Date().toISOString() },
    { id: "c3", content: "#007AFF", content_type: "color", source_app: "SuperiorMac", pinned: false, created_at: new Date().toISOString() },
  ] as ClipboardEntry[],
  snippets: [
    { id: "s1", keyword: ";date", title: "Current ISO Date", body: "{{date}}", folder: "Dates", use_count: 14, updated_at: new Date().toISOString() },
    { id: "s2", keyword: ";uuid", title: "Random UUID v4", body: "{{uuid}}", folder: "Dev", use_count: 9, updated_at: new Date().toISOString() },
    { id: "s3", keyword: ";pr", title: "PR Summary Template", body: "## Summary\n- \n\n## Verification\n- [ ] Tested locally ({{date}})", folder: "Dev", use_count: 5, updated_at: new Date().toISOString() },
  ] as TextSnippet[],
  timer: { active: false, label: "Pomodoro", total_secs: 1500, remaining_secs: 1500, started_at_epoch: null } as TimerState,
  keepAwake: { active: false, reason: null, minutes: null, pid: null } as KeepAwakeState,
  shield: { active: false, desktop_icons_hidden: false } as ShieldState,
  hyperKey: false,
  volume: { output_volume: 64, output_muted: false, input_volume: 75, alert_volume: 50 } as VolumeState,
};

export const api = {
  setWindowTheme: (theme: "light" | "dark" | "system") =>
    call<void>("set_window_theme", { theme }, () => undefined),
  setNotchExpanded: (expanded: boolean) =>
    call<void>("set_notch_expanded", { expanded }, () => undefined),
  setNotchVisible: (visible: boolean) =>
    call<boolean>("set_notch_visible", { visible }, () => visible),
  isNotchVisible: () => call<boolean>("is_notch_visible", undefined, () => true),
  toggleFloatingCommandBar: () =>
    call<boolean>("toggle_floating_command_bar", undefined, () => false),
  hideFloatingCommandBar: () =>
    call<void>("hide_floating_command_bar", undefined, () => undefined),
  setWidgetDockVisible: (visible: boolean) =>
    call<boolean>("set_widget_dock_visible", { visible }, () => visible),
  setFileShelfVisible: (visible: boolean) =>
    call<boolean>("set_file_shelf_visible", { visible }, () => visible),
  setCleanModeFullscreen: (active: boolean) =>
    call<boolean>("set_clean_mode_fullscreen", { active }, () => active),
  setCursorSpotlight: (active: boolean, radius: number) =>
    call<boolean>("set_cursor_spotlight", { active, radius }, () => active),
  showMainWindow: () => call<void>("show_main_window", undefined, () => undefined),
  getPermissions: () =>
    call<{ accessibility: boolean; input_monitoring: boolean; screen_recording: boolean }>(
      "get_permissions",
      undefined,
      () => ({ accessibility: true, input_monitoring: true, screen_recording: false })
    ),
  openPrivacyPane: (pane: string) =>
    call<void>("open_privacy_pane", { pane }, () => undefined),
  isKeyboardTapActive: () => call<boolean>("is_keyboard_tap_active", undefined, () => true),
  isMultitouchActive: () => call<boolean>("is_multitouch_active", undefined, () => true),
  setFocusSound: (kind: string, volume: number) =>
    call<string | null>("set_focus_sound", { kind, volume }, () => (kind === "none" ? null : kind)),
  getFocusSound: () => call<string | null>("get_focus_sound", undefined, () => null),
  pickScreenColorNative: () =>
    call<string>("pick_screen_color_native", undefined, () => "#0A84FF"),
  getConfig: () => call<SuperiorMacConfig>("get_config", undefined, () => ({ ...previewState.config })),
  updateConfig: (config: SuperiorMacConfig) =>
    call<SuperiorMacConfig>("update_config", { config }, () => {
      previewState.config = savePreviewConfig(config);
      return { ...previewState.config };
    }),
  listModules: () =>
    call<ModuleStatus[]>("list_modules", undefined, () =>
      PREVIEW_MODULES_DEF.map((m) => ({ ...m, enabled: Boolean(previewState.config.modules[m.id]) }))
    ),
  setModuleEnabled: (id: string, enabled: boolean) =>
    call<ModuleStatus>("set_module_enabled", { id, enabled }, () => {
      previewState.config.modules[id] = enabled;
      savePreviewConfig(previewState.config);
      const def = PREVIEW_MODULES_DEF.find((x) => x.id === id)!;
      return { ...def, enabled };
    }),
  setMasterEnabled: (enabled: boolean) =>
    call<SuperiorMacConfig>("set_master_enabled", { enabled }, () => {
      previewState.config.general.master_enabled = enabled;
      savePreviewConfig(previewState.config);
      return structuredClone(previewState.config);
    }),
  getConfigToml: () =>
    call<string>(
      "get_config_toml",
      undefined,
      () => `[general]\ntheme = "${previewState.config.general.theme}"\ncommand_bar_shortcut = "Alt+Space"\n\n[notch_hub]\nmedia_auto_pause = ${previewState.config.notch_hub.media_auto_pause}\n\n[ai_usage]\nlocal_logs_enabled = true\npoll_anthropic_limits = false\npoll_openai_limits = false\n`
    ),
  updateConfigToml: (raw: string) => call<SuperiorMacConfig>("update_config_toml", { raw }, () => previewState.config),
  getConfigPath: () => call<string>("get_config_path", undefined, () => "~/.config/superiormac/config.toml"),
  listActions: (query?: string) =>
    call<ActionSpec[]>("list_actions", { query }, () => [
      { id: "timer.pomodoro", module: "notch_hub", title: "Start 25m Pomodoro", description: "Starts a 25-minute focus timer in Notch Hub.", destructive: false },
      { id: "power.keep_awake_on", module: "keep_awake", title: "Keep Mac Awake (60m)", description: "Prevents display and system sleep for 60 minutes.", destructive: false },
      { id: "shield.toggle", module: "screen_shield", title: "Toggle Screen Share Shield", description: "Hides or restores Desktop icons cleanly.", destructive: false },
      { id: "window.left", module: "window_manager", title: "Snap Window Left Half", description: "Snaps active window to left half.", destructive: false },
      { id: "window.maximize", module: "window_manager", title: "Maximize Window", description: "Fills the active screen with configured gap.", destructive: false },
    ]),
  runAction: (actionId: string) =>
    call<string>("run_action", { actionId }, () => `Executed ${actionId}`),
  commandBarSearch: (query: string) =>
    call<CommandBarResult[]>("command_bar_search", { query }, () => {
      const res: CommandBarResult[] = [];
      const q = query.trim();
      if (/^[0-9+\-*/(). ]+$/.test(q) && /[+\-*/]/.test(q)) {
        try {
          const val = Function(`"use strict"; return (${q})`)();
          if (typeof val === "number" && isFinite(val)) {
            res.push({ id: "calc", kind: "calc", title: `= ${val}`, subtitle: `Copy result of ${q}`, payload: String(val), score: 120 });
          }
        } catch {
          // ignore
        }
      }
      const actions = [
        { id: "timer.pomodoro", kind: "action", title: "Start 25m Pomodoro", subtitle: "Notch Hub focus timer", payload: "timer.pomodoro", score: 80 },
        { id: "shield.toggle", kind: "action", title: "Toggle Screen Share Shield", subtitle: "Hide/restore Desktop icons", payload: "shield.toggle", score: 75 },
        { id: "power.keep_awake_on", kind: "action", title: "Keep Mac Awake (60m)", subtitle: "Prevent sleep via caffeinate", payload: "power.keep_awake_on", score: 72 },
        { id: "window.left", kind: "action", title: "Snap Window Left Half", subtitle: "Window Manager", payload: "window.left", score: 70 },
      ];
      return [...res, ...actions.filter((a) => !q || a.title.toLowerCase().includes(q.toLowerCase()))];
    }),
  launchApp: (appName: string) => call<void>("launch_app", { appName }, () => undefined),

  getSystemSnapshot: () =>
    call<SystemSnapshot>("get_system_snapshot", undefined, () => ({
      hostname: "MacBook-Air.local",
      os_version: "macOS 27.2.1",
      arch: "aarch64",
      cpu_usage_pct: 14.2,
      cpu_cores: 10,
      memory_used_gb: 15.8,
      memory_total_gb: 24.0,
      memory_pct: 65.8,
      disk_used_gb: 384.9,
      disk_total_gb: 494.3,
      disk_pct: 77.9,
      uptime_secs: 42310,
      dark_mode: previewState.config.general.theme === "dark",
      desktop_icons_hidden: previewState.shield.active,
    })),
  getBatteryStatus: () =>
    call<BatteryStatus>("get_battery_status", undefined, () => ({
      present: true,
      percent: 82,
      is_charging: true,
      external_connected: true,
      fully_charged: false,
      cycle_count: 102,
      health_percent: 92.9,
      temperature_c: 30.4,
      voltage_v: 12.84,
      amperage_ma: 1889,
      power_watts: 24.26,
      adapter_watts: 65,
      time_remaining_min: 54,
      design_capacity_mah: 4629,
      max_capacity_mah: 4299,
      current_capacity_mah: 3525,
    })),
  getAccessoryBatteries: () =>
    call<AccessoryBattery[]>("get_accessory_batteries", undefined, () => [
      { name: "AirPods Pro 2", kind: "Headphones", battery_percent: null, left_percent: 94, right_percent: 91, case_percent: 80, connected: true },
    ]),
  getNotchHub: () =>
    call<NotchHubSnapshot>("get_notch_hub", undefined, () => ({
      now_playing: { app: "Music", title: "Midnight City", artist: "M83", album: "Hurry Up, We're Dreaming", is_playing: true, position_secs: 92, duration_secs: 243 },
      timer: previewState.timer,
      battery: { present: true, percent: 82, is_charging: true, external_connected: true, fully_charged: false, cycle_count: 102, health_percent: 92.9, temperature_c: 30.4, voltage_v: 12.84, amperage_ma: 1889, power_watts: 24.26, adapter_watts: 65, time_remaining_min: 54, design_capacity_mah: 4629, max_capacity_mah: 4299, current_capacity_mah: 3525 },
      notes: previewState.notes,
      shelf_count: 0,
      keep_awake_active: previewState.keepAwake.active,
      shield_active: previewState.shield.active,
    })),
  startTimer: (label: string, minutes: number) =>
    call<TimerState>("start_timer", { label, minutes }, () => {
      previewState.timer = { active: true, label, total_secs: minutes * 60, remaining_secs: minutes * 60, started_at_epoch: Math.floor(Date.now() / 1000) };
      return previewState.timer;
    }),
  stopTimer: () =>
    call<TimerState>("stop_timer", undefined, () => {
      previewState.timer = { ...previewState.timer, active: false };
      return previewState.timer;
    }),
  mediaControl: (action: string) => call<void>("media_control", { action }, () => undefined),
  listNotes: () => call<QuickNote[]>("list_notes", undefined, () => [...previewState.notes]),
  addNote: (content: string) =>
    call<QuickNote>("add_note", { content }, () => {
      const n = { id: crypto.randomUUID(), content, completed: false, updated_at: new Date().toISOString() };
      previewState.notes = [n, ...previewState.notes];
      return n;
    }),
  toggleNote: (id: string) =>
    call<boolean>("toggle_note", { id }, () => {
      const n = previewState.notes.find((x) => x.id === id)!;
      n.completed = !n.completed;
      return n.completed;
    }),
  deleteNote: (id: string) =>
    call<void>("delete_note", { id }, () => {
      previewState.notes = previewState.notes.filter((x) => x.id !== id);
    }),

  listWindows: () =>
    call<WindowInfo[]>("list_windows", undefined, () => [
      { app_name: "SuperiorMac", bundle_id: "dev.superiormac.desktop", title: "SuperiorMac", pid: 1001, x: 140, y: 80, width: 1140, height: 760, is_frontmost: true },
      { app_name: "Terminal", bundle_id: "com.apple.Terminal", title: "zsh — SuperMac", pid: 1002, x: 40, y: 60, width: 820, height: 560, is_frontmost: false },
      { app_name: "Finder", bundle_id: "com.apple.finder", title: "Developer", pid: 1003, x: 220, y: 120, width: 920, height: 600, is_frontmost: false },
    ]),
  snapWindow: (layout: string, appName?: string) => call<unknown>("snap_window", { layout, appName }, () => ({ ok: true })),
  undoWindowSnap: () => call<boolean>("undo_window_snap", undefined, () => true),
  scrollingWindows: (cmd: string, arg?: string) =>
    call<ScrollingStripState>("scrolling_windows", { cmd, arg }, () => ({
      active_index: 0,
      width_percent: arg ? Number(arg) || 50 : 50,
      columns: ["SuperiorMac", "Terminal", "Finder"],
    })),
  quitAppByName: (appName: string) => call<void>("quit_app_by_name", { appName }, () => undefined),
  setHyperKey: (enabled: boolean) =>
    call<boolean>("set_hyper_key", { enabled }, () => {
      previewState.hyperKey = enabled;
      return enabled;
    }),
  getHyperKey: () => call<boolean>("get_hyper_key", undefined, () => previewState.hyperKey),
  getCheatsheet: () =>
    call<ShortcutCheatItem[]>("get_cheatsheet", undefined, () => [
      { category: "SuperiorMac", action: "Open Command Bar", keys: "⌥ Space" },
      { category: "SuperiorMac", action: "Clipboard History", keys: "⌘ ⇧ V" },
      { category: "SuperiorMac", action: "Window Switcher", keys: "⌥ Tab" },
      { category: "SuperiorMac", action: "Snap Left / Right Half", keys: "⌃ ⌥ ← / →" },
      { category: "macOS System", action: "Lock Screen", keys: "⌃ ⌘ Q" },
      { category: "Finder", action: "Toggle Hidden Files", keys: "⌘ ⇧ ." },
    ]),

  listClipboard: (query?: string) =>
    call<ClipboardEntry[]>("list_clipboard", { query }, () =>
      previewState.clipboard.filter((c) => !query || c.content.toLowerCase().includes(query.toLowerCase()))
    ),
  copyText: (text: string) =>
    call<void>("copy_text", { text }, () => {
      navigator.clipboard?.writeText(text).catch(() => {});
    }),
  toggleClipboardPin: (id: string) =>
    call<boolean>("toggle_clipboard_pin", { id }, () => {
      const c = previewState.clipboard.find((x) => x.id === id)!;
      c.pinned = !c.pinned;
      return c.pinned;
    }),
  deleteClipboard: (id: string) =>
    call<void>("delete_clipboard", { id }, () => {
      previewState.clipboard = previewState.clipboard.filter((x) => x.id !== id);
    }),
  clearClipboard: (keepPinned: boolean) =>
    call<number>("clear_clipboard", { keepPinned }, () => {
      const before = previewState.clipboard.length;
      previewState.clipboard = keepPinned ? previewState.clipboard.filter((c) => c.pinned) : [];
      return before - previewState.clipboard.length;
    }),

  listSnippets: () => call<TextSnippet[]>("list_snippets", undefined, () => [...previewState.snippets]),
  upsertSnippet: (id: string | null, keyword: string, title: string, body: string, folder: string) =>
    call<TextSnippet>("upsert_snippet", { id, keyword, title, body, folder }, () => {
      const s: TextSnippet = { id: id || crypto.randomUUID(), keyword, title, body, folder, use_count: 0, updated_at: new Date().toISOString() };
      previewState.snippets = [s, ...previewState.snippets.filter((x) => x.id !== s.id)];
      return s;
    }),
  deleteSnippet: (id: string) =>
    call<void>("delete_snippet", { id }, () => {
      previewState.snippets = previewState.snippets.filter((x) => x.id !== id);
    }),
  expandSnippet: (id: string, body: string) =>
    call<string>("expand_snippet", { id, body }, () => body.replace("{{date}}", new Date().toISOString().slice(0, 10))),

  listShelfItems: () => call<ShelfItem[]>("list_shelf_items", undefined, () => []),
  addShelfFile: (path: string) => call<ShelfItem>("add_shelf_file", { path }),
  removeShelfItem: (id: string) => call<void>("remove_shelf_item", { id }, () => undefined),
  revealFile: (path: string) => call<void>("reveal_file", { path }, () => undefined),
  zipShelfItems: () => call<string>("zip_shelf_items", undefined, () => "~/Desktop/SuperiorMac_Shelf.zip"),

  listSwitchProfiles: () =>
    call<SwitchProfile[]>("list_switch_profiles", undefined, () => [
      { id: "nk_cream", name: "NovelKeys Cream", feel: "Creamy Linear", description: "Studio-recorded POM linear switch with warm, creamy marbly bottom-out.", supports_key_up: true, is_custom: false },
      { id: "holy_panda", name: "Drop Holy Panda", feel: "Thocky Tactile", description: "Iconic rounded tactile bump with deep, resonant studio thock.", supports_key_up: true, is_custom: false },
      { id: "alpaca", name: "Durock Alpaca", feel: "Smooth Linear", description: "Buttery smooth JWK linear with clean low-mid housing acoustic.", supports_key_up: true, is_custom: false },
      { id: "ink_black", name: "Gateron Ink Black", feel: "Deep Linear", description: "Heavy darkened linear with muted, deep studio thock.", supports_key_up: true, is_custom: false },
      { id: "topre", name: "Topre (HHKB)", feel: "Electro-Capacitive", description: "Classic rubber-dome capacitive thock with soft cushioned return.", supports_key_up: true, is_custom: false },
      { id: "tealios", name: "Turquoise Tealios", feel: "Crisp Linear", description: "Bright, crisp high-clarity polycarbonate clack.", supports_key_up: true, is_custom: false },
      { id: "box_navy", name: "Kailh Box Navy", feel: "Thick Clicky", description: "Heavy click-bar switch with unmistakable crisp dual actuation.", supports_key_up: true, is_custom: false },
      { id: "model_f", name: "IBM Buckling Spring", feel: "Buckling Spring", description: "Authentic vintage metallic spring snap and resonance.", supports_key_up: true, is_custom: false },
      { id: "custom", name: "Custom Sound", feel: "User Audio", description: "Your own imported WAV, MP3, OGG, or FLAC key & spacebar audio files.", supports_key_up: false, is_custom: true },
    ]),
  previewKeystroke: (profileId: string, volume: number, isSpacebar: boolean) =>
    call<void>("preview_keystroke", { profileId, volume, isSpacebar }, () => undefined),
  importCustomKeySound: (srcPath: string, isSpacebar: boolean) =>
    call<SuperiorMacConfig>("import_custom_key_sound", { srcPath, isSpacebar }, () => {
      previewState.config.keyboard_sounds.profile = "custom";
      if (isSpacebar) previewState.config.keyboard_sounds.custom_spacebar_path = srcPath;
      else previewState.config.keyboard_sounds.custom_sound_path = srcPath;
      return savePreviewConfig({ ...previewState.config });
    }),
  pickFileDialog: (prompt: string, extensions: string[] = [], directory = false) =>
    call<string | null>("pick_file_dialog", { prompt, extensions, directory }, () => null),
  previewFocusSound: (kind: string, volume: number) =>
    call<void>("preview_focus_sound", { kind, volume }, () => undefined),

  scanDiskCleanup: () =>
    call<DiskScanReport>("scan_disk_cleanup", undefined, () => ({
      categories: [
        { id: "user_caches", name: "App Caches", description: "Temporary cached files recreated automatically.", path: "~/Library/Caches", size_bytes: 2_450_000_000, file_count: 14200, safe_to_clear: true, exists: true },
        { id: "homebrew_cache", name: "Homebrew Cache", description: "Downloaded Homebrew bottle archives.", path: "~/Library/Caches/Homebrew", size_bytes: 820_000_000, file_count: 184, safe_to_clear: true, exists: true },
        { id: "cargo_cache", name: "Cargo Registry Cache", description: "Downloaded Rust crate archives.", path: "~/.cargo/registry/cache", size_bytes: 410_000_000, file_count: 612, safe_to_clear: true, exists: true },
      ],
      total_reclaimable_bytes: 3_680_000_000,
      scanned_at: new Date().toISOString(),
    })),
  findDiskDuplicates: (path: string, minBytes: number) =>
    call<DuplicateGroup[]>("find_disk_duplicates", { path, minBytes }, () => []),
  trashPath: (path: string) => call<void>("trash_path", { path }, () => undefined),
  clearCacheCategory: (categoryId: string) =>
    call<number>("clear_cache_category", { categoryId }, () => 3),

  listConversionPresets: () =>
    call<ConversionPreset[]>("list_conversion_presets", undefined, () => [
      { id: "web-webp", name: "Web-Ready WebP", category: "Image", target_format: "webp", description: "Fast Rust-native conversion to compact WebP." },
      { id: "archive-zstd", name: "Zstandard (.zst)", category: "Archive", target_format: "zst", description: "Ultra-fast Zstd compression in pure Rust." },
      { id: "video-mp4", name: "H.264 MP4 (VideoToolbox)", category: "Video", target_format: "mp4", description: "Apple Silicon hardware-encoded MP4 via ffmpeg." },
      { id: "video-gif", name: "High-Quality Palette GIF", category: "Video", target_format: "gif", description: "2-pass palettegen GIF optimized for docs." },
    ]),
  convertFile: (inputPath: string, targetFormat: string, outDir?: string) =>
    call<ConversionResult>("convert_file_cmd", { inputPath, targetFormat, outDir }),

  captureScreenshot: (mode: string) => call<string>("capture_screenshot", { mode }),
  runOcr: (imagePath: string) => call<string>("run_ocr", { imagePath }),
  readImageThumbnail: (imagePath: string) =>
    call<string>("read_image_thumbnail", { imagePath }, () => ""),
  copyImageToClipboard: (imagePath: string) =>
    call<void>("copy_image_to_clipboard", { imagePath }, () => undefined),
  startRecording: (includeAudio: boolean) => call<RecordingState>("start_recording", { includeAudio }),
  stopRecording: () => call<RecordingState>("stop_recording", undefined, () => ({ active: false, output_path: null, started_at: null })),
  getRecordingState: () => call<RecordingState>("get_recording_state", undefined, () => ({ active: false, output_path: null, started_at: null })),

  analyzeColor: (fg: string, bg: string) =>
    call<[ParsedColor, ContrastReport]>("analyze_color", { fg, bg }, () => [
      { r: 0, g: 122, b: 255, hex: fg.toUpperCase(), rgb: "rgb(0, 122, 255)", hsl: "hsl(211, 100%, 50%)", oklch: "oklch(0.603 0.218 257.4)", relative_luminance: 0.21, contrast_on_white: 4.02, contrast_on_black: 5.23 },
      { fg_hex: fg.toUpperCase(), bg_hex: bg.toUpperCase(), ratio: 4.02, aa_normal: false, aa_large: true, aaa_normal: false, aaa_large: false },
    ]),
  saveColor: (hex: string, label?: string) =>
    call<ColorEntry>("save_color", { hex, label }, () => ({
      id: crypto.randomUUID(),
      hex,
      rgb: "rgb(0, 122, 255)",
      hsl: "hsl(211, 100%, 50%)",
      oklch: "oklch(0.603 0.218 257.4)",
      label: label ?? null,
      picked_at: new Date().toISOString(),
    })),
  listColors: () => call<ColorEntry[]>("list_colors", undefined, () => []),

  listDisplays: () =>
    call<DisplayInfo[]>("list_displays", undefined, () => [
      { id: "display-0", name: "Built-in Liquid Retina Display", resolution: "2560 x 1664 Retina", is_builtin: true, is_retina: true, is_main: true, connection_type: "internal" },
    ]),
  toggleDarkMode: () => call<boolean>("toggle_dark_mode", undefined, () => true),
  nudgeBrightness: (up: boolean) => call<void>("nudge_brightness", { up }, () => undefined),
  getDisplayBrightness: () => call<number | null>("get_display_brightness", undefined, () => 0.62),
  setDisplayBrightness: (level: number) =>
    call<number>("set_display_brightness", { level }, () => level),
  setDisplayDimming: (pct: number) => call<number>("set_display_dimming", { pct }, () => pct),

  listAudioDevices: () =>
    call<AudioDevice[]>("list_audio_devices", undefined, () => [
      { name: "MacBook Air Speakers", manufacturer: "Apple Inc.", is_input: false, is_output: true, is_default_output: true, is_default_input: false, transport: "builtin", sample_rate: 48000 },
      { name: "MacBook Air Microphone", manufacturer: "Apple Inc.", is_input: true, is_output: false, is_default_output: false, is_default_input: true, transport: "builtin", sample_rate: 48000 },
    ]),
  setDefaultAudioDevice: (name: string, isInput: boolean) =>
    call<void>("set_default_audio_device", { name, isInput }, () => undefined),
  listAppAudioLevels: () =>
    call<AppAudioEntry[]>("list_app_audio_levels", undefined, () => [
      { app_name: "Music", volume: 82, supports_volume: true, is_playing: true },
    ]),
  setAppVolume: (appName: string, percent: number) =>
    call<void>("set_app_volume", { appName, percent }, () => undefined),
  getVolumeState: () => call<VolumeState>("get_volume_state", undefined, () => ({ ...previewState.volume })),
  setOutputVolume: (percent: number) =>
    call<void>("set_output_volume", { percent }, () => {
      previewState.volume.output_volume = percent;
    }),
  setOutputMuted: (muted: boolean) =>
    call<void>("set_output_muted", { muted }, () => {
      previewState.volume.output_muted = muted;
    }),
  setInputVolume: (percent: number) =>
    call<void>("set_input_volume", { percent }, () => {
      previewState.volume.input_volume = percent;
    }),

  getKeepAwake: () => call<KeepAwakeState>("get_keep_awake", undefined, () => ({ ...previewState.keepAwake })),
  startKeepAwake: (minutes?: number, reason?: string) =>
    call<KeepAwakeState>("start_keep_awake", { minutes, reason }, () => {
      previewState.keepAwake = { active: true, minutes: minutes ?? 60, reason: reason ?? "Manual", pid: 4242 };
      return previewState.keepAwake;
    }),
  stopKeepAwake: () =>
    call<KeepAwakeState>("stop_keep_awake", undefined, () => {
      previewState.keepAwake = { active: false, minutes: null, reason: null, pid: null };
      return previewState.keepAwake;
    }),
  detectActiveAiAgents: () => call<string[]>("detect_active_ai_agents", undefined, () => ["Claude Code", "Gemini CLI"]),
  toggleScreenShield: () =>
    call<ShieldState>("toggle_screen_shield", undefined, () => {
      previewState.shield = { active: !previewState.shield.active, desktop_icons_hidden: !previewState.shield.desktop_icons_hidden };
      return previewState.shield;
    }),

  getAiUsage: () =>
    call<AiUsageReport>("get_ai_usage", undefined, () => ({
      tools: [
        { tool: "Claude Code", installed: true, session_count: 1256, message_count: 4210, input_tokens: 128_000_000, output_tokens: 18_400_000, cache_read_tokens: 840_000_000, estimated_cost_usd: 912.4, status_note: "Counted locally from ~/.claude/projects (offline).", dashboard_url: "https://claude.ai/settings/usage" },
        { tool: "OpenAI Codex", installed: true, session_count: 912, message_count: 2100, input_tokens: 0, output_tokens: 0, cache_read_tokens: 0, estimated_cost_usd: 0, status_note: "Counted locally from ~/.codex (offline).", dashboard_url: "https://chatgpt.com/codex/settings/usage" },
        { tool: "Gemini / Antigravity", installed: true, session_count: 338, message_count: 0, input_tokens: 0, output_tokens: 0, cache_read_tokens: 0, estimated_cost_usd: 0, status_note: "Counted locally from ~/.gemini (offline).", dashboard_url: "https://aistudio.google.com" },
        { tool: "Cursor", installed: false, session_count: 0, message_count: 0, input_tokens: 0, output_tokens: 0, cache_read_tokens: 0, estimated_cost_usd: 0, status_note: "Not detected on this Mac.", dashboard_url: "https://cursor.com/dashboard" },
      ],
      total_tokens: 986_400_000,
      total_estimated_cost_usd: 912.4,
      live_polling_enabled: false,
      generated_at: new Date().toISOString(),
    })),

  getMcpSnippet: () =>
    call<string>(
      "get_mcp_snippet",
      undefined,
      () => JSON.stringify({ mcpServers: { superiormac: { command: "superiormac", args: ["mcp", "serve"] } } }, null, 2)
    ),
  getAppVersion: () => call<string>("get_app_version", undefined, () => "0.1.0"),
  checkForUpdates: () =>
    call<UpdateInfo>("check_for_updates", undefined, () => ({
      current_version: "0.1.0",
      latest_version: "0.1.0",
      update_available: false,
      release_name: "SuperiorMac v0.1.0",
      release_notes: "You are running the latest version of SuperiorMac.",
      published_at: null,
      html_url: "https://github.com/Microwave-Microwave/SuperiorMac/releases",
      download_url: null,
      asset_name: null,
      asset_size_bytes: 0,
      checksum_url: null,
      repo: "Microwave-Microwave/SuperiorMac",
    })),
  downloadAndInstallUpdate: (info: UpdateInfo) =>
    call<void>("download_and_install_update", { info }, () => undefined),
  openExternalUrl: (url: string) =>
    call<void>("open_external_url", { url }, () => {
      window.open(url, "_blank", "noopener,noreferrer");
    }),
};

export function formatBytes(bytes: number): string {
  const units = ["B", "KB", "MB", "GB", "TB"];
  let v = bytes;
  let i = 0;
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  return `${v.toFixed(i === 0 ? 0 : 1)} ${units[i]}`;
}

export function formatDuration(secs: number): string {
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}
