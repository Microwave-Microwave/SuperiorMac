import React, { useState } from "react";
import { api } from "../api";
import { MacMeterRing, MacSegmented, MacSwitch, NotchHubPill } from "../components/MacControls";
import { MacToolIcon } from "../components/ToolIcons";
import type { BatteryStatus, ModuleStatus, NotchHubSnapshot, SystemSnapshot } from "../types";

const CATEGORIES = [
  "All",
  "Storage",
  "Notch & Widgets",
  "Windows",
  "Productivity",
  "Keyboard & Trackpad",
  "Display & Sound",
  "Privacy & Power",
  "Capture & AI",
];

function routeForModule(m: ModuleStatus): string {
  switch (m.id) {
    case "config_mcp":
      return "config";
    case "disk_cleanup":
    case "file_converter":
    case "screenshots_ocr":
    case "screen_recorder":
    case "screen_tools":
      return "capture";
    case "window_manager":
    case "window_switcher":
    case "shortcut_cheatsheet":
    case "keyboard_sounds":
    case "keyboard_clean_mode":
    case "mouse_cursor":
    case "middle_click":
    case "trackpad_gestures":
    case "keyboard_remapping":
      return "windows";
    case "notch_hub":
    case "widget_dock":
    case "command_bar":
    case "clipboard_history":
    case "file_shelf":
    case "text_snippets":
    case "app_shortcuts":
      return "productivity";
    default:
      return "system";
  }
}

export function OverviewPage({
  modules,
  system,
  battery,
  notchHub,
  theme,
  onToggleTheme,
  onToggleModule,
  onOpenCommandBar,
  onOpenCleanMode,
  onRefresh,
  onToast,
  onNavigate,
}: {
  modules: ModuleStatus[];
  system: SystemSnapshot | null;
  battery: BatteryStatus | null;
  notchHub: NotchHubSnapshot | null;
  theme: "light" | "dark";
  onToggleTheme: () => void;
  onToggleModule: (id: string, enabled: boolean) => void;
  onOpenCommandBar: () => void;
  onOpenCleanMode: () => void;
  onRefresh: () => void;
  onToast: (msg: string) => void;
  onNavigate: (page: string) => void;
}) {
  const [statusFilter, setStatusFilter] = useState<"all" | "enabled" | "disabled">("all");
  const [category, setCategory] = useState<string>("All");
  const enabledCount = modules.filter((m) => m.enabled).length;

  const visibleModules = modules.filter((m) => {
    if (category !== "All" && m.category !== category) return false;
    if (statusFilter === "enabled") return m.enabled;
    if (statusFilter === "disabled") return !m.enabled;
    return true;
  });

  const quickActions = [
    {
      label: "Command Bar",
      sub: "⌘K · Search & math",
      iconId: "command_bar",
      run: () => onOpenCommandBar(),
    },
    {
      label: notchHub?.keep_awake_active ? "Allow Sleep" : "Keep Awake",
      sub: notchHub?.keep_awake_active ? "Active now" : "Stay awake 60m",
      iconId: "keep_awake",
      run: async () => {
        try {
          if (notchHub?.keep_awake_active) {
            await api.stopKeepAwake();
            onToast("Released Keep Awake");
          } else {
            await api.startKeepAwake(60, "Overview quick action");
            onToast("Keeping Mac awake for 60 minutes");
          }
          onRefresh();
        } catch (e) {
          onToast(String(e));
        }
      },
    },
    {
      label: "Screen Share Shield",
      sub: system?.desktop_icons_hidden ? "Desktop hidden" : "Hide desktop icons",
      iconId: "screen_shield",
      run: async () => {
        try {
          const s = await api.toggleScreenShield();
          onToast(s.active ? "Desktop icons hidden" : "Desktop icons restored");
          onRefresh();
        } catch (e) {
          onToast(String(e));
        }
      },
    },
    {
      label: "25m Focus",
      sub: notchHub?.timer.active ? "Timer running" : "Notch Pomodoro",
      iconId: "notch_hub",
      run: async () => {
        if (notchHub?.timer.active) {
          await api.stopTimer();
          onToast("Timer stopped");
        } else {
          await api.startTimer("Pomodoro", 25);
          onToast("Started 25m Pomodoro");
        }
        onRefresh();
      },
    },
    {
      label: theme === "dark" ? "Light Mode" : "Dark Mode",
      sub: theme === "dark" ? "Currently Dark (saved)" : "Currently Light (saved)",
      iconId: "display_control",
      run: () => onToggleTheme(),
    },
    {
      label: "Clean Mode",
      sub: "Lock screen to wipe",
      iconId: "keyboard_clean_mode",
      run: () => onOpenCleanMode(),
    },
  ];

  return (
    <div className="mac-page-max">
      <NotchHubPill hub={notchHub} onRefresh={onRefresh} onToast={onToast} />

      <div className="mac-grid-4">
        <MacMeterRing
          label="CPU"
          valueText={`${system?.cpu_usage_pct.toFixed(1) ?? "0.0"}%`}
          subtext={`${system?.cpu_cores ?? 0} Apple Silicon cores`}
          percent={system?.cpu_usage_pct ?? 0}
          color="var(--mac-blue)"
        />
        <MacMeterRing
          label="MEMORY"
          valueText={`${system?.memory_used_gb.toFixed(1) ?? "0"} GB`}
          subtext={`of ${system?.memory_total_gb.toFixed(0) ?? "0"} GB unified`}
          percent={system?.memory_pct ?? 0}
          color="var(--mac-purple)"
        />
        <MacMeterRing
          label="STORAGE"
          valueText={`${system?.disk_used_gb.toFixed(0) ?? "0"} GB`}
          subtext={`of ${system?.disk_total_gb.toFixed(0) ?? "0"} GB APFS`}
          percent={system?.disk_pct ?? 0}
          color="var(--mac-orange)"
        />
        <MacMeterRing
          label="BATTERY"
          valueText={`${battery?.percent ?? 100}%`}
          subtext={
            battery?.present
              ? `${battery.health_percent.toFixed(1)}% health · ${battery.power_watts.toFixed(1)}W`
              : "AC Power"
          }
          percent={battery?.percent ?? 100}
          color="var(--mac-green)"
        />
      </div>

      <div className="mac-section-header">Quick Controls</div>
      <div className="mac-grid-3">
        {quickActions.map((qa) => (
          <button
            key={qa.label}
            type="button"
            className="mac-card mac-card-pad"
            onClick={qa.run}
            style={{
              display: "flex",
              alignItems: "center",
              gap: 11,
              cursor: "pointer",
              textAlign: "left",
            }}
          >
            <MacToolIcon id={qa.iconId} size={34} />
            <div style={{ minWidth: 0 }}>
              <div style={{ fontSize: 13, fontWeight: 600, color: "var(--mac-text)" }}>{qa.label}</div>
              <div style={{ fontSize: 11, color: "var(--mac-text-secondary)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                {qa.sub}
              </div>
            </div>
          </button>
        ))}
      </div>

      <div className="mac-row-header" style={{ marginTop: 6 }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          Modular Toolkit — Full 30-Tool Catalogue ({enabledCount}/{modules.length} Enabled · Persisted in config.toml)
        </div>
        <MacSegmented
          value={statusFilter}
          onChange={setStatusFilter}
          options={[
            { value: "all", label: `All (${modules.length})` },
            { value: "enabled", label: `On (${enabledCount})` },
            { value: "disabled", label: `Off (${modules.length - enabledCount})` },
          ]}
        />
      </div>

      <div className="mac-pills">
        {CATEGORIES.map((cat) => (
          <button
            key={cat}
            type="button"
            className={`mac-pill ${category === cat ? "active" : ""}`}
            onClick={() => setCategory(cat)}
          >
            {cat}
          </button>
        ))}
      </div>

      <div className="mac-grid-3">
        {visibleModules.map((m) => (
          <div key={m.id} className="tool-tile">
            <div className="tool-tile-head">
              <div
                className="tool-tile-title-wrap"
                onClick={() => {
                  if (m.id === "command_bar") onOpenCommandBar();
                  else if (m.id === "keyboard_clean_mode") onOpenCleanMode();
                  else onNavigate(routeForModule(m));
                }}
              >
                <MacToolIcon id={m.id} size={38} />
                <div style={{ minWidth: 0 }}>
                  <div
                    style={{
                      fontSize: 13,
                      fontWeight: 620,
                      color: "var(--mac-text)",
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                    }}
                  >
                    {m.name}
                  </div>
                  <div style={{ fontSize: 10.5, color: "var(--mac-text-tertiary)" }}>{m.category}</div>
                </div>
              </div>
              <MacSwitch
                checked={m.enabled}
                onChange={(v) => onToggleModule(m.id, v)}
                ariaLabel={`Toggle ${m.name}`}
              />
            </div>

            <div className="tool-tile-desc">{m.summary}</div>

            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginTop: "auto" }}>
              <span className={`mac-badge ${m.enabled ? "green" : ""}`}>
                {m.enabled ? "Active" : "Dormant"}
              </span>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={() => {
                  if (m.id === "command_bar") onOpenCommandBar();
                  else if (m.id === "keyboard_clean_mode") onOpenCleanMode();
                  else onNavigate(routeForModule(m));
                }}
              >
                Configure
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
