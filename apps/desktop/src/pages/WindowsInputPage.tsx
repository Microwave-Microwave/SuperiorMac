import React, { useEffect, useState } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Keyboard,
  RefreshCw,
  RotateCcw,
  Volume2,
  X,
} from "lucide-react";
import { api } from "../api";
import { MacSwitch } from "../components/MacControls";
import type { ScrollingStripState, ShortcutCheatItem, SwitchProfile, WindowInfo } from "../types";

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

export function WindowsInputPage({ onToast }: { onToast: (msg: string) => void }) {
  const [windows, setWindows] = useState<WindowInfo[]>([]);
  const [targetApp, setTargetApp] = useState<string>("");
  const [strip, setStrip] = useState<ScrollingStripState | null>(null);
  const [switches, setSwitches] = useState<SwitchProfile[]>([]);
  const [selectedSwitch, setSelectedSwitch] = useState("topre");
  const [volume, setVolume] = useState(0.55);
  const [hyperKey, setHyperKey] = useState(false);
  const [cheatsheet, setCheatsheet] = useState<ShortcutCheatItem[]>([]);
  const [cheatQuery, setCheatQuery] = useState("");

  const refreshWindows = async () => {
    const w = await api.listWindows();
    setWindows(w);
  };

  useEffect(() => {
    refreshWindows();
    api.listSwitchProfiles().then(setSwitches);
    api.getHyperKey().then(setHyperKey);
    api.getCheatsheet().then(setCheatsheet);
  }, []);

  const handleSnap = async (layout: string) => {
    try {
      await api.snapWindow(layout, targetApp || undefined);
      onToast(`Snapped ${targetApp || "front window"} → ${layout.replace("_", " ")}`);
    } catch (e) {
      onToast(`Snap requires Accessibility permission: ${String(e)}`);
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
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          Window Snapping (Accessibility Layout Engine)
        </div>
        <div style={{ display: "flex", gap: 8, alignItems: "center" }}>
          <select
            className="mac-input"
            style={{ width: 190, height: 28, padding: "0 8px" }}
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

      <div className="mac-card mac-card-pad">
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
      </div>

      <div className="mac-section-header">Scrolling Windows (Horizontal Strip) & Live Window Switcher</div>
      <div className="mac-card">
        <div className="mac-row">
          <div>
            <div className="mac-row-label">PaperWM / niri Scrolling Strip</div>
            <div className="mac-row-sub">
              Current column width: <span className="tabular">{strip?.width_percent ?? 50}%</span> · Focus adjacent windows along a horizontal canvas.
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
                onToast(`Strip column width → ${s.width_percent}%`);
              }}
            >
              Cycle Width ({strip?.width_percent ?? 50}%)
            </button>
          </div>
        </div>

        <div className="mac-row">
          <div className="mac-row-label">Running Windows ({windows.length})</div>
          <button type="button" className="mac-btn subtle" onClick={refreshWindows}>
            <RefreshCw size={12} /> Refresh
          </button>
        </div>

        <div style={{ maxHeight: 210, overflowY: "auto" }}>
          {windows.map((w) => (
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

      <div className="mac-section-header">Keyboard Sounds (Pure-Rust DSP Switch Synthesizer) & Hyper Key</div>
      <div className="mac-card">
        <div className="mac-row">
          <div>
            <div className="mac-row-label">Native macOS Hyper Key (hidutil)</div>
            <div className="mac-row-sub">
              Remaps Caps Lock → F18 via Apple’s zero-latency kernel HID layer. No stuck keys or background CPU.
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

        <div className="mac-row">
          <div>
            <div className="mac-row-label">Switch Acoustic Volume</div>
            <div className="mac-row-sub">Synthesized in real time with rodio — zero copyrighted audio assets.</div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 10, width: 220 }}>
            <Volume2 size={14} color="var(--mac-text-secondary)" />
            <input
              type="range"
              className="mac-slider"
              style={{ flex: 1 }}
              min={0.1}
              max={1}
              step={0.05}
              value={volume}
              onChange={(e) => setVolume(Number(e.target.value))}
            />
            <span className="tabular" style={{ width: 34, fontSize: 11.5 }}>{Math.round(volume * 100)}%</span>
          </div>
        </div>

        <div className="mac-card-pad">
          <div className="mac-grid-3">
            {switches.map((sw) => {
              const active = sw.id === selectedSwitch;
              return (
                <div
                  key={sw.id}
                  onClick={() => {
                    setSelectedSwitch(sw.id);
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
                  <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
                    <span style={{ fontWeight: 600, fontSize: 12.5 }}>{sw.name}</span>
                    <span className="mac-badge">{sw.feel}</span>
                  </div>
                  <div style={{ fontSize: 11, color: "var(--mac-text-secondary)", marginTop: 4 }}>{sw.description}</div>
                  <div style={{ display: "flex", gap: 6, marginTop: 8 }}>
                    <button
                      type="button"
                      className="mac-btn"
                      onClick={(e) => {
                        e.stopPropagation();
                        setSelectedSwitch(sw.id);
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
                        setSelectedSwitch(sw.id);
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
      <div className="mac-card">
        <div className="mac-row">
          <input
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
