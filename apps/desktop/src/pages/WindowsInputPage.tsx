import React, { useEffect, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Keyboard,
  RefreshCw,
  RotateCcw,
  Sparkles,
  Upload,
  Volume2,
  X,
} from "lucide-react";
import { api } from "../api";
import { MacSwitch } from "../components/MacControls";
import { MacToolIcon } from "../components/ToolIcons";
import type {
  ScrollingStripState,
  ShortcutCheatItem,
  SuperiorMacConfig,
  SwitchProfile,
  WindowInfo,
} from "../types";

const SNAP_PRESETS = [
  { id: "left_half", label: "Left Half", box: { left: "2%", top: "4%", width: "47%", height: "92%" } },
  { id: "right_half", label: "Right Half", box: { left: "51%", top: "4%", width: "47%", height: "92%" } },
  { id: "top_half", label: "Top Half", box: { left: "2%", top: "4%", width: "96%", height: "44%" } },
  { id: "bottom_half", label: "Bottom Half", box: { left: "2%", top: "52%", width: "96%", height: "44%" } },
  { id: "left_third", label: "Left Third", box: { left: "2%", top: "4%", width: "30%", height: "92%" } },
  { id: "center_third", label: "Center Third", box: { left: "35%", top: "4%", width: "30%", height: "92%" } },
  { id: "right_third", label: "Right Third", box: { left: "68%", top: "4%", width: "30%", height: "92%" } },
  { id: "left_two_thirds", label: "Left 2/3", box: { left: "2%", top: "4%", width: "63%", height: "92%" } },
  { id: "top_left", label: "Top Left", box: { left: "2%", top: "4%", width: "47%", height: "44%" } },
  { id: "top_right", label: "Top Right", box: { left: "51%", top: "4%", width: "47%", height: "44%" } },
  { id: "maximize", label: "Maximize", box: { left: "2%", top: "4%", width: "96%", height: "92%" } },
  { id: "center", label: "Center", box: { left: "14%", top: "12%", width: "72%", height: "76%" } },
];

export function WindowsInputPage({
  config,
  onUpdateConfig,
  onOpenCleanMode,
  onToast,
}: {
  config: SuperiorMacConfig | null;
  onUpdateConfig: (updater: (prev: SuperiorMacConfig) => SuperiorMacConfig, toastMsg?: string) => void;
  onOpenCleanMode: () => void;
  onToast: (msg: string) => void;
}) {
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const [targetApp, setTargetApp] = useState<string>("");
  const [strip, setStrip] = useState<ScrollingStripState | null>(null);
  const [switches, setSwitches] = useState<SwitchProfile[]>([]);
  const [hyperKey, setHyperKey] = useState(false);
  const [cheatsheet, setCheatsheet] = useState<ShortcutCheatItem[]>([]);
  const [cheatQuery, setCheatQuery] = useState("");
  const [tapActive, setTapActive] = useState(false);
  const [mtActive, setMtActive] = useState(false);
  const [sandboxText, setSandboxText] = useState("");
  const [winQuery, setWinQuery] = useState("");

  const selectedSwitch = config?.keyboard_sounds.profile ?? "nk_cream";
  const volume = config?.keyboard_sounds.volume ?? 0.65;
  const playKeyUp = config?.keyboard_sounds.play_key_up ?? true;
  const includeMouseClicks = config?.keyboard_sounds.include_mouse_clicks ?? false;
  const windowGapPx = config?.window_manager.gap_px ?? 8;
  const customKeyPath = config?.keyboard_sounds.custom_sound_path ?? null;
  const customSpacePath = config?.keyboard_sounds.custom_spacebar_path ?? null;
  const spotlightRadius = config?.input.cursor_spotlight_radius ?? 140;
  const activeSwitchObj = switches.find((s) => s.id === selectedSwitch);

  const handleImportCustomSound = async (isSpacebar: boolean) => {
    try {
      const picked = await api.pickFileDialog(
        isSpacebar
          ? "Choose a custom Spacebar audio file (.wav, .mp3, .ogg, .flac)"
          : "Choose a custom Keystroke audio file (.wav, .mp3, .ogg, .flac)",
        ["wav", "mp3", "ogg", "flac"],
        false
      );
      if (!picked) return;
      const updated = await api.importCustomKeySound(picked, isSpacebar);
      onUpdateConfig(() => updated, `Imported custom ${isSpacebar ? "spacebar" : "key"} sound`);
      api.previewKeystroke("custom", volume, isSpacebar);
    } catch (e) {
      onToast(String(e));
    }
  };

  const refreshWindows = async () => {
    try {
      setWindows(await api.listWindows());
    } catch {
      // ignore if Automation not yet granted
    }
  };

  useEffect(() => {
    refreshWindows();
    api.listSwitchProfiles().then(setSwitches);
    api.getHyperKey().then(setHyperKey);
    api.getCheatsheet().then(setCheatsheet);
    api.isKeyboardTapActive().then(setTapActive).catch(() => {});
    api.isMultitouchActive().then(setMtActive).catch(() => {});
  }, []);

  const handleSnap = async (layout: string) => {
    try {
      await api.snapWindow(layout, targetApp || undefined);
      onToast(`Snapped ${targetApp || "front window"} → ${layout.replace("_", " ")}`);
    } catch (e) {
      onToast(`Grant Accessibility in System Settings to snap windows (${String(e)})`);
    }
  };

  const filteredCheats = cheatsheet.filter(
    (c) =>
      !cheatQuery ||
      c.action.toLowerCase().includes(cheatQuery.toLowerCase()) ||
      c.category.toLowerCase().includes(cheatQuery.toLowerCase())
  );

  return (
    <div className="mac-page-max">
      <div className="mac-row-header">
        <div className="mac-section-header" style={{ margin: 0 }}>
          Window Manager — Snapping & Scrolling Strip
        </div>
        <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
          <select
            id="window-snap-target-app"
            name="window-snap-target-app"
            className="mac-input"
            style={{ width: 190, height: 29, padding: "0 8px" }}
            value={targetApp}
            onChange={(e) => setTargetApp(e.target.value)}
          >
            <option value="">Frontmost Window</option>
            {windows.map((w) => (
              <option key={`${w.pid}-${w.app_name}`} value={w.app_name}>
                {w.app_name}
              </option>
            ))}
          </select>
          <button
            type="button"
            className="mac-btn"
            onClick={async () => {
              const ok = await api.undoWindowSnap();
              onToast(ok ? "Restored previous window geometry" : "Nothing in undo stack");
            }}
          >
            <RotateCcw size={13} /> Undo
          </button>
        </div>
      </div>

      <div className="mac-card mac-card-pad" data-module-anchor="window_manager">
        <div style={{ display: "grid", gridTemplateColumns: "repeat(6, minmax(0, 1fr))", gap: 8 }}>
          {SNAP_PRESETS.map((p) => (
            <button key={p.id} type="button" className="snap-tile" onClick={() => handleSnap(p.id)}>
              <div className="snap-preview-box">
                <div className="snap-preview-fill" style={p.box} />
              </div>
              <span>{p.label}</span>
            </button>
          ))}
        </div>
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            gap: 12,
            marginTop: 12,
            paddingTop: 10,
            borderTop: "1px solid var(--mac-border)",
            flexWrap: "wrap",
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
            <span style={{ fontSize: 11.5, color: "var(--mac-text-secondary)" }}>Global hotkeys:</span>
            <kbd className="mac-kbd">⌃⌥←/→/↑/↓</kbd>
            <kbd className="mac-kbd">⌃⌥↵ Max</kbd>
            <kbd className="mac-kbd">⌃⌥C Center</kbd>
            <kbd className="mac-kbd">⌃⌥Z Undo</kbd>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <span style={{ fontSize: 11.5, color: "var(--mac-text-secondary)" }}>Window Gap</span>
            <input
              id="window-manager-gap"
              name="window-manager-gap"
              type="range"
              className="mac-slider"
              style={{ width: 96 }}
              min={0}
              max={24}
              step={2}
              value={windowGapPx}
              onChange={(e) => {
                const gap = Number(e.target.value);
                onUpdateConfig((c) => ({
                  ...c,
                  window_manager: { ...c.window_manager, gap_px: gap },
                }));
              }}
            />
            <span className="tabular" style={{ fontSize: 11.5, width: 34, fontWeight: 600 }}>
              {windowGapPx}px
            </span>
          </div>
        </div>
      </div>

      <div className="mac-card">
        <div className="mac-row">
          <div>
            <div className="mac-row-label">Scrolling Windows (PaperWM / niri Strip)</div>
            <div className="mac-row-sub">
              Column width: <span className="tabular">{strip?.width_percent ?? config?.window_manager.scrolling_default_width_pct ?? 50}%</span> · Glide between full-height windows side by side.
            </div>
          </div>
          <div style={{ display: "flex", gap: 6 }}>
            <button
              type="button"
              className="mac-btn"
              onClick={async () => setStrip(await api.scrollingWindows("focus_left"))}
            >
              <ArrowLeft size={13} /> Left
            </button>
            <button
              type="button"
              className="mac-btn"
              onClick={async () => setStrip(await api.scrollingWindows("focus_right"))}
            >
              Right <ArrowRight size={13} />
            </button>
            <button
              type="button"
              className="mac-btn primary"
              onClick={async () => {
                const s = await api.scrollingWindows("cycle_width");
                setStrip(s);
                onUpdateConfig((c) => ({
                  ...c,
                  window_manager: { ...c.window_manager, scrolling_default_width_pct: s.width_percent },
                }));
                onToast(`Strip column width → ${s.width_percent}%`);
              }}
            >
              Cycle Width ({strip?.width_percent ?? config?.window_manager.scrolling_default_width_pct ?? 50}%)
            </button>
          </div>
        </div>

        <div className="mac-row" data-module-anchor="window_switcher">
          <div className="mac-row-label">Window Switcher — Open Windows ({windows.length})</div>
          <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
            <input
              id="window-switcher-filter"
              name="window-switcher-filter"
              className="mac-input"
              style={{ width: 190, height: 28, padding: "0 9px" }}
              placeholder="Filter windows..."
              value={winQuery}
              onChange={(e) => setWinQuery(e.target.value)}
            />
            <button type="button" className="mac-btn subtle" onClick={refreshWindows}>
              <RefreshCw size={12} /> Refresh
            </button>
          </div>
        </div>

        <div style={{ maxHeight: 200, overflowY: "auto" }}>
          {windows
            .filter(
              (w) =>
                !winQuery ||
                w.app_name.toLowerCase().includes(winQuery.toLowerCase()) ||
                w.title.toLowerCase().includes(winQuery.toLowerCase())
            )
            .map((w) => (
            <div key={`${w.pid}-${w.app_name}`} className="mac-row" style={{ padding: "8px 16px" }}>
              <div style={{ minWidth: 0, flex: 1 }}>
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  <span style={{ fontWeight: 600 }}>{w.app_name}</span>
                  {w.is_frontmost && <span className="mac-badge blue">Frontmost</span>}
                  <span className="tabular" style={{ fontSize: 11, color: "var(--mac-text-tertiary)" }}>
                    {w.width}×{w.height}
                  </span>
                </div>
                <div className="mac-row-sub" style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                  {w.title}
                </div>
              </div>
              <div style={{ display: "flex", gap: 6 }}>
                <button
                  type="button"
                  className="mac-btn subtle"
                  onClick={async () => {
                    await api.launchApp(w.app_name);
                    onToast(`Focused ${w.app_name}`);
                  }}
                >
                  Focus
                </button>
                <button
                  type="button"
                  className="mac-btn subtle"
                  onClick={async () => {
                    await api.quitAppByName(w.app_name);
                    onToast(`Requested quit for ${w.app_name}`);
                    setTimeout(refreshWindows, 400);
                  }}
                >
                  <X size={12} />
                </button>
              </div>
            </div>
          ))}
        </div>
      </div>

      <div className="mac-row-header">
        <div className="mac-section-header" style={{ margin: 0 }}>
          Mouse & Cursor, Middle Click & Trackpad Gestures (Persisted)
        </div>
        <div style={{ display: "flex", gap: 6 }}>
          <span className={`mac-badge ${tapActive ? "green" : "orange"}`}>
            CGEventTap: {tapActive ? "Active" : "Needs Input Monitoring"}
          </span>
          <span className={`mac-badge ${mtActive ? "green" : "orange"}`}>
            Multitouch: {mtActive ? "Active" : "Standby"}
          </span>
        </div>
      </div>
      <div className="mac-grid-2">
        <div className="mac-card" data-module-anchor="mouse_cursor">
          <div className="mac-row">
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <MacToolIcon id="mouse_cursor" size={28} />
              <div>
                <div className="mac-row-label">Smooth Mouse Scrolling</div>
                <div className="mac-row-sub">Inertia-smoothed wheel scrolling for external mice (Trackpad untouched).</div>
              </div>
            </div>
            <MacSwitch
              checked={Boolean(config?.input.smooth_mouse_scroll)}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, input: { ...c.input, smooth_mouse_scroll: v } }),
                  `Smooth scroll ${v ? "on" : "off"}`
                )
              }
            />
          </div>
          <div className="mac-row">
            <div>
              <div className="mac-row-label">Reverse External Mouse Scroll</div>
              <div className="mac-row-sub">Invert scroll direction for mice only while keeping Trackpad natural scroll.</div>
            </div>
            <MacSwitch
              checked={Boolean(config?.input.reverse_mouse_scroll)}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, input: { ...c.input, reverse_mouse_scroll: v } }),
                  `Reverse mouse scroll ${v ? "on" : "off"}`
                )
              }
            />
          </div>
          <div className="mac-row">
            <div>
              <div className="mac-row-label">Cursor Spotlight (Demo Highlight · {spotlightRadius}px)</div>
              <div className="mac-row-sub">Click-through macOS pointer halo for presentations & recordings.</div>
            </div>
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <input
                id="cursor-spotlight-radius"
                name="cursor-spotlight-radius"
                type="range"
                className="mac-slider"
                style={{ width: 82 }}
                min={70}
                max={260}
                step={10}
                value={spotlightRadius}
                onChange={(e) => {
                  const r = Number(e.target.value);
                  onUpdateConfig((c) => ({
                    ...c,
                    input: { ...c.input, cursor_spotlight_radius: r },
                  }));
                }}
              />
              <MacSwitch
                checked={Boolean(config?.input.cursor_spotlight_enabled)}
                onChange={(v) =>
                  onUpdateConfig(
                    (c) => ({ ...c, input: { ...c.input, cursor_spotlight_enabled: v } }),
                    `Cursor spotlight ${v ? "enabled" : "disabled"}`
                  )
                }
              />
            </div>
          </div>
          <div className="mac-row" data-module-anchor="middle_click">
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <MacToolIcon id="middle_click" size={28} />
              <div>
                <div className="mac-row-label">Three-Finger Middle Click</div>
                <div className="mac-row-sub">Tap trackpad with 3 fingers to open links in new tabs.</div>
              </div>
            </div>
            <MacSwitch
              checked={Boolean(config?.input.three_finger_middle_click)}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, input: { ...c.input, three_finger_middle_click: v } }),
                  `Three-finger middle click ${v ? "enabled" : "disabled"}`
                )
              }
            />
          </div>
        </div>

        <div className="mac-card" data-module-anchor="trackpad_gestures">
          <div className="mac-row">
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <MacToolIcon id="trackpad_gestures" size={28} />
              <div>
                <div className="mac-row-label">Right-Edge Volume Slide</div>
                <div className="mac-row-sub">Slide along the trackpad’s right edge to adjust volume.</div>
              </div>
            </div>
            <MacSwitch
              checked={Boolean(config?.input.gesture_right_edge_volume)}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, input: { ...c.input, gesture_right_edge_volume: v } }),
                  "Saved trackpad gesture"
                )
              }
            />
          </div>
          <div className="mac-row">
            <div>
              <div className="mac-row-label">Left-Edge Brightness Slide</div>
              <div className="mac-row-sub">Slide along the left edge to control display brightness.</div>
            </div>
            <MacSwitch
              checked={Boolean(config?.input.gesture_left_edge_brightness)}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, input: { ...c.input, gesture_left_edge_brightness: v } }),
                  "Saved trackpad gesture"
                )
              }
            />
          </div>
          <div className="mac-row">
            <div>
              <div className="mac-row-label">Corner Double-Tap Play / Pause & Mute</div>
              <div className="mac-row-sub">Tap trackpad corners for instant playback & mute control.</div>
            </div>
            <MacSwitch
              checked={Boolean(config?.input.gesture_corner_play_pause)}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, input: { ...c.input, gesture_corner_play_pause: v } }),
                  "Saved trackpad gesture"
                )
              }
            />
          </div>
        </div>
      </div>

      <div className="mac-section-header">Keyboard Sounds, Keyboard Remapping (Hyper Key) & Clean Mode</div>
      <div className="mac-card">
        <div className="mac-row" data-module-anchor="keyboard_remapping">
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <MacToolIcon id="keyboard_remapping" size={28} />
            <div>
              <div className="mac-row-label">Native macOS Hyper Key (hidutil)</div>
              <div className="mac-row-sub">
                Remaps Caps Lock → F18 via Apple’s zero-latency kernel HID layer.
              </div>
            </div>
          </div>
          <MacSwitch
            checked={hyperKey}
            onChange={async (v) => {
              try {
                const next = await api.setHyperKey(v);
                setHyperKey(next);
                onToast(next ? "Caps Lock remapped to Hyper Key (F18)" : "Restored default Caps Lock");
              } catch (e) {
                onToast(String(e));
              }
            }}
          />
        </div>

        <div className="mac-row" data-module-anchor="keyboard_clean_mode">
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <MacToolIcon id="keyboard_clean_mode" size={28} />
            <div>
              <div className="mac-row-label">Keyboard Clean Mode</div>
              <div className="mac-row-sub">Lock screen & keyboard safely while wiping your MacBook.</div>
            </div>
          </div>
          <button type="button" className="mac-btn" onClick={onOpenCleanMode}>
            <Sparkles size={12} /> Enter Clean Mode
          </button>
        </div>

        <div className="mac-row" data-module-anchor="keyboard_sounds">
          <div>
            <div className="mac-row-label">Studio Switch Acoustics & Volume</div>
            <div className="mac-row-sub">
              Real MIT-licensed studio recordings (down, up, spacebar, enter, backspace) + custom audio upload.
            </div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 10, width: 220 }}>
            <Volume2 size={14} color="var(--mac-text-secondary)" />
            <input
              id="keyboard-sound-volume"
              name="keyboard-sound-volume"
              type="range"
              className="mac-slider"
              style={{ flex: 1 }}
              min={0.1}
              max={1}
              step={0.05}
              value={volume}
              onChange={(e) => {
                const vol = Number(e.target.value);
                onUpdateConfig((c) => ({
                  ...c,
                  keyboard_sounds: { ...c.keyboard_sounds, volume: vol },
                }));
              }}
            />
            <span className="tabular" style={{ width: 34, fontSize: 11.5 }}>{Math.round(volume * 100)}%</span>
          </div>
        </div>

        <div className="mac-row">
          <div>
            <div className="mac-row-label">Key-Up Release Sound</div>
            <div className="mac-row-sub">Play subtle physical key-return acoustics when releasing keys.</div>
          </div>
          <MacSwitch
            checked={playKeyUp}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, keyboard_sounds: { ...c.keyboard_sounds, play_key_up: v } }),
                `Key-up release sound ${v ? "on" : "off"}`
              )
            }
          />
        </div>

        <div className="mac-row">
          <div>
            <div className="mac-row-label">Tactile Mouse Click Sounds</div>
            <div className="mac-row-sub">Play a crisp micro-switch click on left and right mouse clicks.</div>
          </div>
          <MacSwitch
            checked={includeMouseClicks}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, keyboard_sounds: { ...c.keyboard_sounds, include_mouse_clicks: v } }),
                `Mouse click sounds ${v ? "on" : "off"}`
              )
            }
          />
        </div>

        <div className="mac-row">
          <div style={{ flex: 1, minWidth: 0 }}>
            <div className="mac-row-label">Custom Keystroke Audio (.wav, .mp3, .ogg, .flac)</div>
            <div className="mac-row-sub" style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
              {customKeyPath
                ? `Key: ${customKeyPath.split("/").pop()}${customSpacePath ? ` · Space: ${customSpacePath.split("/").pop()}` : ""}`
                : "Upload your own switch recording to replace built-in packs."}
            </div>
          </div>
          <div style={{ display: "flex", gap: 6 }}>
            <button
              type="button"
              className="mac-btn"
              onClick={() => handleImportCustomSound(false)}
            >
              <Upload size={12} /> Upload Key
            </button>
            <button
              type="button"
              className="mac-btn subtle"
              onClick={() => handleImportCustomSound(true)}
            >
              <Upload size={12} /> Spacebar
            </button>
          </div>
        </div>

        <div className="mac-row" style={{ background: "var(--mac-recessed)" }}>
          <input
            id="keyboard-sound-sandbox"
            name="keyboard-sound-sandbox"
            className="mac-input"
            placeholder={`Type here to audition ${activeSwitchObj?.name ?? "NovelKeys Cream"} live...`}
            value={sandboxText}
            onChange={(e) => setSandboxText(e.target.value)}
            onKeyDown={(e) => {
              if (!e.repeat) {
                api.previewKeystroke(selectedSwitch, volume, e.code === "Space");
              }
            }}
          />
          {sandboxText && (
            <button type="button" className="mac-btn subtle" onClick={() => setSandboxText("")}>
              Clear
            </button>
          )}
        </div>

        <div className="mac-card-pad">
          <div className="mac-grid-3">
            {switches.map((sw) => {
              const active = sw.id === selectedSwitch;
              return (
                <div
                  key={sw.id}
                  onClick={() => {
                    onUpdateConfig(
                      (c) => ({ ...c, keyboard_sounds: { ...c.keyboard_sounds, profile: sw.id } }),
                      `Selected ${sw.name}`
                    );
                    api.previewKeystroke(sw.id, volume, false);
                  }}
                  style={{
                    padding: 12,
                    borderRadius: 9,
                    border: `1px solid ${active ? "var(--mac-blue)" : "var(--mac-border)"}`,
                    background: active ? "var(--mac-blue-soft)" : "var(--mac-recessed)",
                    cursor: "pointer",
                  }}
                >
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 6 }}>
                    <span style={{ fontWeight: 600, fontSize: 12.5 }}>{sw.name}</span>
                    <span className={`mac-badge ${active ? "blue" : ""}`}>{sw.feel}</span>
                  </div>
                  <div style={{ fontSize: 11, color: "var(--mac-text-secondary)", marginTop: 4 }}>{sw.description}</div>
                  <div style={{ display: "flex", gap: 6, marginTop: 8 }}>
                    <button
                      type="button"
                      className="mac-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        onUpdateConfig((c) => ({
                          ...c,
                          keyboard_sounds: { ...c.keyboard_sounds, profile: sw.id },
                        }));
                        api.previewKeystroke(sw.id, volume, false);
                      }}
                    >
                      <Keyboard size={12} /> Key
                    </button>
                    <button
                      type="button"
                      className="mac-btn subtle"
                      onClick={(e) => {
                        e.stopPropagation();
                        api.previewKeystroke(sw.id, volume, true);
                      }}
                    >
                      Spacebar
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </div>

      <div className="mac-section-header">Shortcut Cheat Sheet</div>
      <div className="mac-card" data-module-anchor="shortcut_cheatsheet">
        <div className="mac-row">
          <input
            id="shortcut-cheatsheet-filter"
            name="shortcut-cheatsheet-filter"
            className="mac-input"
            placeholder="Filter shortcuts by action or category..."
            value={cheatQuery}
            onChange={(e) => setCheatQuery(e.target.value)}
          />
        </div>
        <div className="mac-card-pad">
          <div className="mac-grid-2">
            {filteredCheats.map((item) => (
              <div
                key={`${item.category}-${item.action}`}
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  padding: "7px 10px",
                  borderRadius: 7,
                  background: "var(--mac-recessed)",
                }}
              >
                <div>
                  <div style={{ fontSize: 12.5, fontWeight: 500 }}>{item.action}</div>
                  <div style={{ fontSize: 10.5, color: "var(--mac-text-tertiary)" }}>{item.category}</div>
                </div>
                <kbd className="mac-kbd">{item.keys}</kbd>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
