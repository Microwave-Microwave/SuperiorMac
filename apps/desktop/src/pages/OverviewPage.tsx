import React, { useState } from "react";
import {
  Camera,
  Command,
  Moon,
  Shield,
  Timer,
  Zap,
} from "lucide-react";
import { api } from "../api";
import { MacMeterRing, MacSegmented, MacSwitch, NotchHubPill } from "../components/MacControls";
import type { BatteryStatus, ModuleStatus, NotchHubSnapshot, SystemSnapshot } from "../types";

export function OverviewPage({
  modules,
  system,
  battery,
  notchHub,
  onToggleModule,
  onOpenCommandBar,
  onRefresh,
  onToast,
  onNavigate,
}: {
  modules: ModuleStatus[];
  system: SystemSnapshot | null;
  battery: BatteryStatus | null;
  notchHub: NotchHubSnapshot | null;
  onToggleModule: (id: string, enabled: boolean) => void;
  onOpenCommandBar: () => void;
  onRefresh: () => void;
  onToast: (msg: string) => void;
  onNavigate: (page: string) => void;
}) {
  const [filter, setFilter] = useState<"all" | "enabled" | "disabled">("all");
  const enabledCount = modules.filter((m) => m.enabled).length;

  const visibleModules = modules.filter((m) => {
    if (filter === "enabled") return m.enabled;
    if (filter === "disabled") return !m.enabled;
    return true;
  });

  const quickActions = [
    {
      label: "Command Bar",
      sub: "⌘K / ⌥Space",
      icon: <Command size={15} />,
      color: "var(--mac-blue)",
      run: () => onOpenCommandBar(),
    },
    {
      label: notchHub?.keep_awake_active ? "Allow Sleep" : "Keep Awake",
      sub: notchHub?.keep_awake_active ? "Active" : "60 min",
      icon: <Zap size={15} />,
      color: "var(--mac-green)",
      run: async () => {
        if (notchHub?.keep_awake_active) {
          await api.stopKeepAwake();
          onToast("Released Keep Awake");
        } else {
          await api.startKeepAwake(60, "Overview quick action");
          onToast("Keeping Mac awake for 60 minutes");
        }
        onRefresh();
      },
    },
    {
      label: "Share Shield",
      sub: system?.desktop_icons_hidden ? "Icons hidden" : "Hide desktop",
      icon: <Shield size={15} />,
      color: "var(--mac-purple)",
      run: async () => {
        const s = await api.toggleScreenShield();
        onToast(s.active ? "Desktop icons hidden" : "Desktop icons restored");
        onRefresh();
      },
    },
    {
      label: "25m Focus",
      sub: notchHub?.timer.active ? "Running" : "Pomodoro",
      icon: <Timer size={15} />,
      color: "var(--mac-orange)",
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
      label: "Dark Mode",
      sub: system?.dark_mode ? "Dark" : "Light",
      icon: <Moon size={15} />,
      color: "var(--mac-indigo)",
      run: async () => {
        const dark = await api.toggleDarkMode();
        onToast(dark ? "Switched to Dark Mode" : "Switched to Light Mode");
        onRefresh();
      },
    },
    {
      label: "Screenshot",
      sub: "Region PNG",
      icon: <Camera size={15} />,
      color: "var(--mac-teal)",
      run: async () => {
        try {
          const p = await api.captureScreenshot("region");
          onToast(`Saved ${p}`);
        } catch (e) {
          onToast(String(e));
        }
      },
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
            <div
              className="mac-icon-squircle"
              style={{ width: 32, height: 32, borderRadius: 8, background: qa.color }}
            >
              {qa.icon}
            </div>
            <div>
              <div style={{ fontSize: 13, fontWeight: 600, color: "var(--mac-text)" }}>{qa.label}</div>
              <div style={{ fontSize: 11, color: "var(--mac-text-secondary)" }}>{qa.sub}</div>
            </div>
          </button>
        ))}
      </div>

      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginTop: 4 }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          Modular Toolkit ({enabledCount}/{modules.length} Active · Disabled tools use zero hooks)
        </div>
        <MacSegmented
          value={filter}
          onChange={setFilter}
          options={[
            { value: "all", label: `All (${modules.length})` },
            { value: "enabled", label: `On (${enabledCount})` },
            { value: "disabled", label: `Off (${modules.length - enabledCount})` },
          ]}
        />
      </div>

      <div className="mac-card">
        {visibleModules.map((m) => (
          <div key={m.id} className="mac-row">
            <div style={{ minWidth: 0, flex: 1 }}>
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <span className="mac-row-label">{m.name}</span>
                <span className="mac-badge">{m.category}</span>
              </div>
              <div className="mac-row-sub">{m.summary}</div>
            </div>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={() => {
                  if (m.category === "Windows" || m.category === "Keyboard & Input") onNavigate("windows");
                  else if (m.category === "Productivity" || m.category === "Notch & Widgets") onNavigate("productivity");
                  else if (m.category === "Capture & Screen" || m.category === "Storage & Files") onNavigate("capture");
                  else onNavigate("system");
                }}
              >
                Open
              </button>
              <MacSwitch
                checked={m.enabled}
                onChange={(v) => onToggleModule(m.id, v)}
                ariaLabel={`Toggle ${m.name}`}
              />
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
