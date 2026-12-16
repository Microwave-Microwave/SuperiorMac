import { invoke } from "@tauri-apps/api/core";
import type {
  AccessoryBattery,
  ActionSpec,
  AiUsageReport,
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
  SwitchProfile,
  SystemSnapshot,
  TextSnippet,
  TimerState,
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

// Browser-only preview state so `npm run dev` renders accurately in browsers as well as Tauri
const PREVIEW_MODULES: ModuleStatus[] = [
  { id: "notch_hub", name: "Notch Hub", category: "Notch & Widgets", enabled: true, summary: "Media controls, Pomodoro timers, quick notes & drop zone anchored to the Mac notch." },
  { id: "widget_dock", name: "Widget Dock", category: "Notch & Widgets", enabled: false, summary: "Translucent floating macOS widgets for live stats, battery, and quick tasks." },
  { id: "window_snapping", name: "Window Snapping", category: "Windows", enabled: true, summary: "Precision halves, thirds, quarters, maximize, center & undo window layouts." },
  { id: "scrolling_windows", name: "Scrolling Windows", category: "Windows", enabled: false, summary: "PaperWM/niri-inspired horizontal window strip with fluid column widths." },
  { id: "window_switcher", name: "Window Switcher", category: "Windows", enabled: true, summary: "Instant fuzzy window catalog & Alt-Tab switcher across open apps." },
  { id: "command_bar", name: "Command Bar", category: "Productivity", enabled: true, summary: "Unified launcher for apps, all 24 tools, inline math, snippets & clipboard." },
  { id: "clipboard_history", name: "Clipboard History", category: "Productivity", enabled: true, summary: "Local SQLite clipboard manager that skips password managers & concealed items." },
  { id: "text_snippets", name: "Text Snippets", category: "Productivity", enabled: true, summary: "Reusable text templates with dynamic {{date}}, {{uuid}} & {{clipboard}} expansion." },
  { id: "file_shelf", name: "File Shelf", category: "Productivity", enabled: true, summary: "Temporary drag-and-drop parking tray with one-click convert & archive actions." },
  { id: "keyboard_sounds", name: "Keyboard Sounds", category: "Keyboard & Input", enabled: false, summary: "Low-latency pure-Rust DSP mechanical switch acoustics (Topre, MX Blue/Red/Brown, Model F)." },
  { id: "input_remapper", name: "Hyper Key & Gestures", category: "Keyboard & Input", enabled: false, summary: "Native zero-latency macOS hidutil Caps Lock -> Hyper Key & global hotkeys." },
  { id: "shortcut_cheatsheet", name: "Shortcut Cheat Sheet", category: "Keyboard & Input", enabled: false, summary: "Instant searchable reference for SuperiorMac & macOS keyboard shortcuts." },
  { id: "screenshots_ocr", name: "Screenshots & OCR", category: "Capture & Screen", enabled: true, summary: "Native macOS screencapture paired with offline Apple Vision text recognition." },
  { id: "screen_recorder", name: "Screen Recorder", category: "Capture & Screen", enabled: false, summary: "Hardware-encoded screen & audio recorder with local recordings library." },
  { id: "screen_tools", name: "Color, Ruler & Spotlight", category: "Capture & Screen", enabled: true, summary: "HEX/RGB/HSL/OKLCH color picker, WCAG 2.1 contrast auditor, screen ruler & spotlight." },
  { id: "disk_cleanup", name: "Disk Cleanup", category: "Storage & Files", enabled: true, summary: "Parallel cache scanner & BLAKE3 duplicate finder with safe macOS Trash removal." },
  { id: "file_converter", name: "File Converter", category: "Storage & Files", enabled: true, summary: "In-process Rust image/zstd/zip converter plus Apple Silicon VideoToolbox ffmpeg." },
  { id: "display_control", name: "Display Control", category: "System & Hardware", enabled: true, summary: "Display enumeration, dark mode toggle, brightness control & software dimming shade." },
  { id: "audio_control", name: "Audio & Focus Sounds", category: "System & Hardware", enabled: true, summary: "CoreAudio device routing, system/mic volume & procedural ambient focus soundscapes." },
  { id: "battery_care", name: "Battery Care", category: "System & Hardware", enabled: true, summary: "Live AppleSmartBattery telemetry, Bluetooth accessory batteries & auditable SMC helper." },
  { id: "menu_bar", name: "Menu Bar & Stats", category: "System & Hardware", enabled: true, summary: "Live CPU/RAM/Battery menu bar telemetry, calendar & tray controls." },
  { id: "power_focus", name: "Keep Awake & Focus", category: "Power, Privacy & AI", enabled: true, summary: "Native caffeinate Keep Awake, Pomodoro/break timers, Auto Quit & Clean Mode." },
  { id: "screen_shield", name: "Screen Share Shield", category: "Power, Privacy & AI", enabled: true, summary: "One-click presentation safety: hide desktop icons & clean workspace before sharing." },
  { id: "ai_usage", name: "AI Usage Center", category: "Power, Privacy & AI", enabled: true, summary: "Offline-first token & session tracker for Claude Code, Codex, Gemini & Cursor." },
];

const previewState = {
  modules: [...PREVIEW_MODULES],
  notes: [
    { id: "n1", content: "Review SuperiorMac Rust modules & MCP tools", completed: false, updated_at: new Date().toISOString() },
    { id: "n2", content: "Verify authentic macOS HIG polish", completed: false, updated_at: new Date().toISOString() },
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
  darkMode: false,
  volume: { output_volume: 64, output_muted: false, input_volume: 75, alert_volume: 50 } as VolumeState,
};

export const api = {
  listModules: () => call<ModuleStatus[]>("list_modules", undefined, () => [...previewState.modules]),
  setModuleEnabled: (id: string, enabled: boolean) =>
    call<ModuleStatus>("set_module_enabled", { id, enabled }, () => {
      const m = previewState.modules.find((x) => x.id === id)!;
      m.enabled = enabled;
      return { ...m };
    }),
  getConfigToml: () =>
    call<string>(
      "get_config_toml",
      undefined,
      () => `[general]\ntheme = "system"\ncommand_bar_shortcut = "Alt+Space"\n\n[ai_usage]\nlocal_logs_enabled = true\npoll_anthropic_limits = false\npoll_openai_limits = false\n\n[mcp]\nallow_destructive_actions = false\n`
    ),
  updateConfigToml: (raw: string) => call<unknown>("update_config_toml", { raw }, () => ({ ok: true })),
  getConfigPath: () => call<string>("get_config_path", undefined, () => "~/.config/superiormac/config.toml"),
  listActions: (query?: string) =>
    call<ActionSpec[]>("list_actions", { query }, () => [
      { id: "timer.pomodoro", module: "notch_hub", title: "Start 25m Pomodoro", description: "Starts a 25-minute focus timer in Notch Hub.", destructive: false },
      { id: "power.keep_awake_on", module: "power_focus", title: "Keep Mac Awake (60m)", description: "Prevents display and system sleep for 60 minutes.", destructive: false },
      { id: "shield.toggle", module: "screen_shield", title: "Toggle Screen Share Shield", description: "Hides or restores Desktop icons cleanly.", destructive: false },
      { id: "display.dark_mode", module: "display_control", title: "Toggle macOS Dark Mode", description: "Switches Light and Dark appearance.", destructive: false },
      { id: "window.left", module: "window_snapping", title: "Snap Window Left Half", description: "Snaps active window to left half.", destructive: false },
      { id: "window.maximize", module: "window_snapping", title: "Maximize Window", description: "Fills the active screen with configured gap.", destructive: false },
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
        { id: "window.left", kind: "action", title: "Snap Window Left Half", subtitle: "Window Snapping", payload: "window.left", score: 70 },
        { id: "display.dark_mode", kind: "action", title: "Toggle macOS Dark Mode", subtitle: "Display Control", payload: "display.dark_mode", score: 68 },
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
      dark_mode: previewState.darkMode,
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
      { name: "AirPods Pro", kind: "Headphones", battery_percent: null, left_percent: 94, right_percent: 91, case_percent: 80, connected: true },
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
      { app_name: "SuperiorMac", bundle_id: "dev.superiormac.app", title: "SuperiorMac", pid: 1001, x: 140, y: 80, width: 1140, height: 760, is_frontmost: true },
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

  listSwitchProfiles: () =>
    call<SwitchProfile[]>("list_switch_profiles", undefined, () => [
      { id: "topre", name: "Topre (HHKB)", feel: "Thocky Tactile", description: "Deep electrostatic-capacitive thock.", click_hz: 420, body_hz: 165, decay_ms: 48, clickiness: 0.22 },
      { id: "mx_blue", name: "Cherry MX Blue", feel: "Clicky", description: "Crisp high-frequency click jacket snap.", click_hz: 2600, body_hz: 320, decay_ms: 36, clickiness: 0.85 },
      { id: "mx_brown", name: "Cherry MX Brown", feel: "Tactile", description: "Gentle tactile bump with balanced resonance.", click_hz: 1100, body_hz: 240, decay_ms: 40, clickiness: 0.38 },
      { id: "mx_red", name: "Cherry MX Red", feel: "Linear", description: "Smooth linear travel with clean clack.", click_hz: 820, body_hz: 210, decay_ms: 34, clickiness: 0.25 },
      { id: "model_f", name: "IBM Model F", feel: "Buckling Spring", description: "Iconic metallic ping and crisp spring actuation.", click_hz: 3200, body_hz: 480, decay_ms: 62, clickiness: 0.95 },
    ]),
  previewKeystroke: (profileId: string, volume: number, isSpacebar: boolean) =>
    call<void>("preview_keystroke", { profileId, volume, isSpacebar }, () => undefined),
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
  toggleDarkMode: () =>
    call<boolean>("toggle_dark_mode", undefined, () => {
      previewState.darkMode = !previewState.darkMode;
      return previewState.darkMode;
    }),
  nudgeBrightness: (up: boolean) => call<void>("nudge_brightness", { up }, () => undefined),
  setDisplayDimming: (pct: number) => call<number>("set_display_dimming", { pct }, () => pct),

  listAudioDevices: () =>
    call<AudioDevice[]>("list_audio_devices", undefined, () => [
      { name: "MacBook Air Speakers", manufacturer: "Apple Inc.", is_input: false, is_output: true, is_default_output: true, is_default_input: false, transport: "builtin", sample_rate: 48000 },
      { name: "MacBook Air Microphone", manufacturer: "Apple Inc.", is_input: true, is_output: false, is_default_output: false, is_default_input: true, transport: "builtin", sample_rate: 48000 },
    ]),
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
