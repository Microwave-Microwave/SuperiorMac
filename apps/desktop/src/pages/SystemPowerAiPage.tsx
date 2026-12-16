import React, { useEffect, useState } from "react";
import {
  BatteryCharging,
  Brain,
  Cpu,
  Headphones,
  MicOff,
  Monitor,
  Moon,
  RefreshCw,
  Shield,
  Sparkles,
  Sun,
  Volume2,
  VolumeX,
  Zap,
} from "lucide-react";
import { api } from "../api";
import { MacSwitch } from "../components/MacControls";
import type {
  AccessoryBattery,
  AiUsageReport,
  AudioDevice,
  BatteryStatus,
  DisplayInfo,
  KeepAwakeState,
  SystemSnapshot,
  VolumeState,
} from "../types";

export function SystemPowerAiPage({
  system,
  battery,
  onRefresh,
  onOpenCleanMode,
  onToast,
}: {
  system: SystemSnapshot | null;
  battery: BatteryStatus | null;
  onRefresh: () => void;
  onOpenCleanMode: () => void;
  onToast: (msg: string) => void;
}) {
  const [accessories, setAccessories] = useState<AccessoryBattery[]>([]);
  const [displays, setDisplays] = useState<DisplayInfo[]>([]);
  const [audioDevices, setAudioDevices] = useState<AudioDevice[]>([]);
  const [volume, setVolume] = useState<VolumeState | null>(null);
  const [keepAwake, setKeepAwake] = useState<KeepAwakeState | null>(null);
  const [aiReport, setAiReport] = useState<AiUsageReport | null>(null);
  const [chargeLimit, setChargeLimit] = useState(80);
  const [dimming, setDimming] = useState(0);

  const load = async () => {
    setAccessories(await api.getAccessoryBatteries());
    setDisplays(await api.listDisplays());
    setAudioDevices(await api.listAudioDevices());
    setVolume(await api.getVolumeState());
    setKeepAwake(await api.getKeepAwake());
    setAiReport(await api.getAiUsage());
  };

  useEffect(() => {
    load();
  }, []);

  return (
    <div className="mac-page-max">
      <div className="mac-section-header">Battery Care & Connected Accessory Batteries</div>
      <div className="mac-card">
        <div className="mac-card-pad" style={{ borderBottom: "1px solid var(--mac-border)" }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: 10 }}>
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <BatteryCharging size={20} color="var(--mac-green)" />
              <div>
                <div style={{ fontSize: 15, fontWeight: 650 }} className="tabular">
                  {battery?.percent ?? 100}% · {battery?.is_charging ? "Charging" : battery?.external_connected ? "Plugged In" : "On Battery"}
                </div>
                <div style={{ fontSize: 11.5, color: "var(--mac-text-secondary)" }} className="tabular">
                  {battery?.max_capacity_mah ?? 0} / {battery?.design_capacity_mah ?? 0} mAh · Health {battery?.health_percent.toFixed(1) ?? "100"}% · {battery?.cycle_count ?? 0} cycles
                </div>
              </div>
            </div>
            <div style={{ display: "flex", gap: 8 }}>
              <span className="mac-badge green tabular">{battery?.power_watts.toFixed(2) ?? "0.00"} W</span>
              <span className="mac-badge tabular">{battery?.voltage_v.toFixed(2) ?? "0.00"} V</span>
              {battery?.adapter_watts && <span className="mac-badge blue tabular">{battery.adapter_watts}W USB-C PD</span>}
            </div>
          </div>
          <div className="mac-progress-bar">
            <div
              className="mac-progress-fill"
              style={{
                width: `${battery?.percent ?? 0}%`,
                background: "linear-gradient(90deg, var(--mac-green), #5ce674)",
              }}
            />
          </div>
        </div>

        <div className="mac-row">
          <div>
            <div className="mac-row-label">Charge Limit Policy ({chargeLimit}%)</div>
            <div className="mac-row-sub">
              Backed by the auditable, zero-network <span className="mono">superiormac-charge-helper</span> SMC daemon (CH0B/CH0C/BCLM).
            </div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 10, width: 220 }}>
            <input
              type="range"
              className="mac-slider"
              style={{ flex: 1 }}
              min={50}
              max={100}
              step={5}
              value={chargeLimit}
              onChange={(e) => setChargeLimit(Number(e.target.value))}
            />
            <span className="tabular" style={{ fontWeight: 600, width: 38 }}>{chargeLimit}%</span>
          </div>
        </div>

        {accessories.length > 0 && (
          <div className="mac-card-pad" style={{ borderTop: "1px solid var(--mac-border)" }}>
            <div style={{ fontSize: 11, fontWeight: 600, color: "var(--mac-text-tertiary)", marginBottom: 8 }}>
              BLUETOOTH ACCESSORIES
            </div>
            <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
              {accessories.map((a) => (
                <span key={a.name} className="mac-badge">
                  <Headphones size={12} /> {a.name}
                  {a.battery_percent !== null && ` ${a.battery_percent}%`}
                  {a.left_percent !== null && ` L:${a.left_percent}% R:${a.right_percent ?? "—"}%`}
                </span>
              ))}
            </div>
          </div>
        )}
      </div>

      <div className="mac-grid-2">
        <div>
          <div className="mac-section-header" style={{ marginBottom: 8 }}>Display Control</div>
          <div className="mac-card">
            {displays.map((d) => (
              <div key={d.id} className="mac-row">
                <div>
                  <div className="mac-row-label">
                    <Monitor size={13} style={{ verticalAlign: "-2px", marginRight: 6 }} />
                    {d.name}
                  </div>
                  <div className="mac-row-sub">{d.resolution}</div>
                </div>
                {d.is_retina && <span className="mac-badge blue">Retina</span>}
              </div>
            ))}
            <div className="mac-row">
              <div className="mac-row-label">macOS Appearance</div>
              <button
                type="button"
                className="mac-btn"
                onClick={async () => {
                  const dark = await api.toggleDarkMode();
                  onToast(dark ? "Switched to Dark Mode" : "Switched to Light Mode");
                  onRefresh();
                }}
              >
                {system?.dark_mode ? <Sun size={13} /> : <Moon size={13} />}
                {system?.dark_mode ? "Switch to Light" : "Switch to Dark"}
              </button>
            </div>
            <div className="mac-row">
              <div className="mac-row-label">Brightness Nudge</div>
              <div style={{ display: "flex", gap: 6 }}>
                <button type="button" className="mac-btn" onClick={() => api.nudgeBrightness(false)}>
                  Dim −
                </button>
                <button type="button" className="mac-btn" onClick={() => api.nudgeBrightness(true)}>
                  Bright +
                </button>
              </div>
            </div>
            <div className="mac-row">
              <div className="mac-row-label">Extra Shade ({dimming}%)</div>
              <input
                type="range"
                className="mac-slider"
                min={0}
                max={75}
                value={dimming}
                onChange={async (e) => {
                  const v = Number(e.target.value);
                  setDimming(await api.setDisplayDimming(v));
                }}
              />
            </div>
          </div>
        </div>

        <div>
          <div className="mac-section-header" style={{ marginBottom: 8 }}>Audio Control & Focus Soundscapes</div>
          <div className="mac-card">
            <div className="mac-row">
              <div className="mac-row-label">Output Volume ({volume?.output_volume ?? 50}%)</div>
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <input
                  type="range"
                  className="mac-slider"
                  min={0}
                  max={100}
                  value={volume?.output_volume ?? 50}
                  onChange={async (e) => {
                    const p = Number(e.target.value);
                    await api.setOutputVolume(p);
                    setVolume((v) => (v ? { ...v, output_volume: p } : v));
                  }}
                />
                <button
                  type="button"
                  className="mac-btn subtle"
                  onClick={async () => {
                    const next = !(volume?.output_muted ?? false);
                    await api.setOutputMuted(next);
                    setVolume((v) => (v ? { ...v, output_muted: next } : v));
                  }}
                >
                  {volume?.output_muted ? <VolumeX size={13} /> : <Volume2 size={13} />}
                </button>
              </div>
            </div>
            <div className="mac-row">
              <div className="mac-row-label">Microphone Input ({volume?.input_volume ?? 50}%)</div>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={async () => {
                  await api.setInputVolume(0);
                  setVolume((v) => (v ? { ...v, input_volume: 0 } : v));
                  onToast("Microphone muted");
                }}
              >
                <MicOff size={12} /> Mute Mic
              </button>
            </div>
            <div className="mac-row">
              <div>
                <div className="mac-row-label">Focus Soundscapes (Rust DSP)</div>
                <div className="mac-row-sub">Procedural ambient noise — zero audio files.</div>
              </div>
              <div style={{ display: "flex", gap: 5 }}>
                {[
                  ["brown_noise", "Brown"],
                  ["pink_noise", "Pink"],
                  ["rain", "Rain"],
                ].map(([id, label]) => (
                  <button
                    key={id}
                    type="button"
                    className="mac-btn subtle"
                    onClick={() => {
                      api.previewFocusSound(id, 0.35);
                      onToast(`Playing ${label} focus sample`);
                    }}
                  >
                    {label}
                  </button>
                ))}
              </div>
            </div>
            <div className="mac-card-pad" style={{ fontSize: 11.5, color: "var(--mac-text-secondary)" }}>
              Devices: {audioDevices.map((d) => `${d.name}${d.is_default_output ? " ★" : ""}`).join(" · ") || "Built-in"}
            </div>
          </div>
        </div>
      </div>

      <div className="mac-section-header">Keep Awake, Clean Mode & Screen Share Shield</div>
      <div className="mac-card">
        <div className="mac-row">
          <div>
            <div className="mac-row-label">
              <Zap size={13} style={{ verticalAlign: "-2px", marginRight: 6, color: "var(--mac-green)" }} />
              Keep Mac Awake (Native caffeinate assertion)
            </div>
            <div className="mac-row-sub">
              {keepAwake?.active
                ? `Active (PID ${keepAwake.pid}) — preventing display & system sleep.`
                : "Auto-releases cleanly if SuperiorMac quits."}
            </div>
          </div>
          <div style={{ display: "flex", gap: 6 }}>
            {[30, 60, 180].map((m) => (
              <button
                key={m}
                type="button"
                className="mac-btn subtle"
                onClick={async () => {
                  const st = await api.startKeepAwake(m, `${m}m timer`);
                  setKeepAwake(st);
                  onToast(`Keeping Mac awake for ${m} minutes`);
                  onRefresh();
                }}
              >
                {m}m
              </button>
            ))}
            <MacSwitch
              green
              checked={Boolean(keepAwake?.active)}
              onChange={async (v) => {
                const st = v
                  ? await api.startKeepAwake(undefined, "Indefinite")
                  : await api.stopKeepAwake();
                setKeepAwake(st);
                onToast(v ? "Keep Awake enabled" : "Sleep allowed");
                onRefresh();
              }}
            />
          </div>
        </div>

        <div className="mac-row">
          <div>
            <div className="mac-row-label">
              <Shield size={13} style={{ verticalAlign: "-2px", marginRight: 6, color: "var(--mac-purple)" }} />
              Screen Share Shield
            </div>
            <div className="mac-row-sub">One-click hide/restore of Finder Desktop icons before screen sharing.</div>
          </div>
          <MacSwitch
            checked={Boolean(system?.desktop_icons_hidden)}
            onChange={async () => {
              const s = await api.toggleScreenShield();
              onToast(s.active ? "Desktop icons hidden" : "Desktop icons restored");
              onRefresh();
            }}
          />
        </div>

        <div className="mac-row">
          <div>
            <div className="mac-row-label">
              <Sparkles size={13} style={{ verticalAlign: "-2px", marginRight: 6, color: "var(--mac-blue)" }} />
              Clean Mode (Display & Keyboard Wipe Lock)
            </div>
            <div className="mac-row-sub">Opens a dark fullscreen wipe screen; press Esc anytime to exit.</div>
          </div>
          <button type="button" className="mac-btn" onClick={onOpenCleanMode}>
            Enter Clean Mode
          </button>
        </div>
      </div>

      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          AI Usage Center (100% Local Offline Scan · Zero Credentials Touched by Default)
        </div>
        <button
          type="button"
          className="mac-btn subtle"
          onClick={async () => {
            setAiReport(await api.getAiUsage());
            onToast("Refreshed local AI logs");
          }}
        >
          <RefreshCw size={12} /> Rescan Logs
        </button>
      </div>

      <div className="mac-card">
        <div className="mac-row" style={{ background: "var(--mac-recessed)" }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <Brain size={15} color="var(--mac-purple)" />
            <span className="mac-row-label">Local AI Coding Activity</span>
            <span className="mac-badge green">Offline Only</span>
          </div>
          <div className="tabular" style={{ fontWeight: 650 }}>
            {(aiReport?.total_tokens ?? 0).toLocaleString()} tokens · Est. ${(aiReport?.total_estimated_cost_usd ?? 0).toFixed(2)}
          </div>
        </div>
        {(aiReport?.tools ?? []).map((t) => (
          <div key={t.tool} className="mac-row">
            <div>
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <span className="mac-row-label">{t.tool}</span>
                <span className={`mac-badge ${t.installed ? "blue" : ""}`}>
                  {t.installed ? `${t.session_count} sessions` : "Not installed"}
                </span>
              </div>
              <div className="mac-row-sub">{t.status_note}</div>
            </div>
            <div className="tabular" style={{ textAlign: "right" }}>
              <div style={{ fontWeight: 600 }}>
                {(t.input_tokens + t.output_tokens + t.cache_read_tokens).toLocaleString()} tok
              </div>
              <div style={{ fontSize: 11, color: "var(--mac-text-tertiary)" }}>
                ${t.estimated_cost_usd.toFixed(2)}
              </div>
            </div>
          </div>
        ))}
      </div>

      <div className="mac-card mac-card-pad" style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div style={{ display: "flex", alignItems: "center", gap: 8, fontSize: 12, color: "var(--mac-text-secondary)" }}>
          <Cpu size={14} />
          <span>
            {system?.hostname} · {system?.os_version} ({system?.arch}) · Uptime {Math.floor((system?.uptime_secs ?? 0) / 3600)}h
          </span>
        </div>
        <span className="mac-badge green">Zero Telemetry</span>
      </div>
    </div>
  );
}
