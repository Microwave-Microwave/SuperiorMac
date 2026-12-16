import React, { useEffect, useState } from "react";
import {
  BatteryCharging,
  Brain,
  Cpu,
  Headphones,
  MicOff,
  Monitor,
  Moon,
  Plus,
  PowerOff,
  RefreshCw,
  Shield,
  Sparkles,
  Sun,
  Trash2,
  Volume2,
  VolumeX,
  Zap,
} from "lucide-react";
import { api } from "../api";
import { MacSwitch } from "../components/MacControls";
import type {
  AccessoryBattery,
  AiUsageReport,
  AppAudioEntry,
  AudioDevice,
  BatteryStatus,
  DisplayInfo,
  KeepAwakeState,
  SuperiorMacConfig,
  SystemSnapshot,
  VolumeState,
} from "../types";

export function SystemPowerAiPage({
  config,
  onUpdateConfig,
  theme,
  onToggleTheme,
  system,
  battery,
  onRefresh,
  onOpenCleanMode,
  onToast,
}: {
  config: SuperiorMacConfig | null;
  onUpdateConfig: (updater: (prev: SuperiorMacConfig) => SuperiorMacConfig, toastMsg?: string) => void;
  theme: "light" | "dark";
  onToggleTheme: () => void;
  system: SystemSnapshot | null;
  battery: BatteryStatus | null;
  onRefresh: () => void;
  onOpenCleanMode: () => void;
  onToast: (msg: string) => void;
}) {
  const [accessories, setAccessories] = useState<AccessoryBattery[]>([]);
  const [displays, setDisplays] = useState<DisplayInfo[]>([]);
  const [audioDevices, setAudioDevices] = useState<AudioDevice[]>([]);
  const [appAudio, setAppAudio] = useState<AppAudioEntry[]>([]);
  const [volume, setVolume] = useState<VolumeState | null>(null);
  const [keepAwake, setKeepAwake] = useState<KeepAwakeState | null>(null);
  const [activeAgents, setActiveAgents] = useState<string[]>([]);
  const [aiReport, setAiReport] = useState<AiUsageReport | null>(null);
  const [brightness, setBrightness] = useState<number | null>(null);
  const [dimming, setDimming] = useState(0);
  const [autoQuitInput, setAutoQuitInput] = useState("");
  const [activeSound, setActiveSound] = useState<string | null>(null);
  const [perms, setPerms] = useState<{
    accessibility: boolean;
    input_monitoring: boolean;
    screen_recording: boolean;
  } | null>(null);

  const chargeLimit = config?.battery.charge_limit_percent ?? 80;
  const chargeLimitEnabled = config?.battery.charge_limit_enabled ?? false;

  const load = async () => {
    const [acc, disp, aud, appsAud, vol, ka, agents, ai, sound, p, bright] = await Promise.all([
      api.getAccessoryBatteries(),
      api.listDisplays(),
      api.listAudioDevices(),
      api.listAppAudioLevels().catch(() => []),
      api.getVolumeState(),
      api.getKeepAwake(),
      api.detectActiveAiAgents(),
      api.getAiUsage(),
      api.getFocusSound(),
      api.getPermissions(),
      api.getDisplayBrightness().catch(() => null),
    ]);
    setAccessories(acc);
    setDisplays(disp);
    setAudioDevices(aud);
    setAppAudio(appsAud);
    setVolume(vol);
    setKeepAwake(ka);
    setActiveAgents(agents);
    setAiReport(ai);
    setActiveSound(sound);
    setPerms(p);
    setBrightness(bright);
  };

  useEffect(() => {
    load();
  }, []);

  return (
    <div className="mac-page-max">
      <div className="mac-section-header">Battery Care & Connected Accessory Batteries</div>
      <div className="mac-card" data-module-anchor="battery_care">
        <div className="mac-card-pad" style={{ borderBottom: "1px solid var(--mac-border)" }}>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10, flexWrap: "wrap", marginBottom: 10 }}>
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
            <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
              <span className="mac-badge green tabular">{battery?.power_watts.toFixed(2) ?? "0.00"} W</span>
              <span className="mac-badge tabular">{battery?.voltage_v.toFixed(2) ?? "0.00"} V</span>
              {battery && battery.temperature_c > 0 && (
                <span className="mac-badge tabular">{battery.temperature_c.toFixed(1)} °C</span>
              )}
              {battery?.time_remaining_min !== null && battery?.time_remaining_min !== undefined && battery.time_remaining_min > 0 && (
                <span className="mac-badge tabular">
                  {Math.floor(battery.time_remaining_min / 60)}h {battery.time_remaining_min % 60}m{" "}
                  {battery.is_charging ? "to full" : "left"}
                </span>
              )}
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
            <div className="mac-row-label">Enable Charge Limit Policy ({chargeLimit}%)</div>
            <div className="mac-row-sub">
              Persisted in config.toml · Enforced by zero-network <code className="mono">superiormac-charge-helper</code> (CH0B/CH0C/BCLM).
            </div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <input
              id="battery-charge-limit"
              name="battery-charge-limit"
              type="range"
              className="mac-slider"
              style={{ width: 140 }}
              min={50}
              max={100}
              step={5}
              value={chargeLimit}
              onChange={(e) => {
                const v = Number(e.target.value);
                onUpdateConfig((c) => ({ ...c, battery: { ...c.battery, charge_limit_percent: v } }));
              }}
            />
            <span className="tabular" style={{ fontWeight: 600, width: 38 }}>{chargeLimit}%</span>
            <MacSwitch
              green
              checked={chargeLimitEnabled}
              onChange={(v) =>
                onUpdateConfig(
                  (c) => ({ ...c, battery: { ...c.battery, charge_limit_enabled: v } }),
                  `Charge limit ${v ? `set to ${chargeLimit}%` : "disabled"}`
                )
              }
            />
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
          <div className="mac-card" data-module-anchor="display_control">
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
              <div>
                <div className="mac-row-label">SuperiorMac Theme (Persisted)</div>
                <div className="mac-row-sub">Saved to config.toml across launches.</div>
              </div>
              <button type="button" className="mac-btn" onClick={onToggleTheme}>
                {theme === "dark" ? <Sun size={13} /> : <Moon size={13} />}
                {theme === "dark" ? "Light Mode" : "Dark Mode"}
              </button>
            </div>
            <div className="mac-row">
              <div className="mac-row-label">macOS System Appearance</div>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={async () => {
                  try {
                    const dark = await api.toggleDarkMode();
                    onToast(dark ? "macOS switched to Dark" : "macOS switched to Light");
                    onRefresh();
                  } catch {
                    onToast("Grant Automation permission in System Settings to toggle macOS System Appearance");
                  }
                }}
              >
                Toggle macOS
              </button>
            </div>
            <div className="mac-row">
              <div>
                <div className="mac-row-label">
                  Hardware Brightness ({brightness !== null ? `${Math.round(brightness * 100)}%` : "—"})
                </div>
                <div className="mac-row-sub">Direct macOS DisplayServices backlight control.</div>
              </div>
              <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{ padding: "4px 8px" }}
                  onClick={async () => {
                    await api.nudgeBrightness(false).catch((e) => onToast(String(e)));
                    setBrightness(await api.getDisplayBrightness().catch(() => brightness));
                  }}
                >
                  −
                </button>
                <input
                  id="display-hardware-brightness"
                  name="display-hardware-brightness"
                  type="range"
                  className="mac-slider"
                  style={{ width: 112 }}
                  min={5}
                  max={100}
                  value={Math.round((brightness ?? 0.5) * 100)}
                  onChange={async (e) => {
                    const lvl = Number(e.target.value) / 100;
                    setBrightness(lvl);
                    await api.setDisplayBrightness(lvl).catch(() => {});
                  }}
                />
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{ padding: "4px 8px" }}
                  onClick={async () => {
                    await api.nudgeBrightness(true).catch((e) => onToast(String(e)));
                    setBrightness(await api.getDisplayBrightness().catch(() => brightness));
                  }}
                >
                  +
                </button>
              </div>
            </div>
            <div className="mac-row">
              <div className="mac-row-label">Extra Shade ({dimming}%)</div>
              <input
                id="display-extra-shade"
                name="display-extra-shade"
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
          <div className="mac-card" data-module-anchor="audio_control">
            <div className="mac-row">
              <div className="mac-row-label">Output Volume ({volume?.output_volume ?? 50}%)</div>
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <input
                  id="audio-output-volume"
                  name="audio-output-volume"
                  type="range"
                  className="mac-slider"
                  min={0}
                  max={100}
                  value={volume?.output_volume ?? 50}
                  onChange={async (e) => {
                    const p = Number(e.target.value);
                    await api.setOutputVolume(p).catch(() => {});
                    setVolume((v) => (v ? { ...v, output_volume: p } : v));
                  }}
                />
                <button
                  type="button"
                  className="mac-btn subtle"
                  onClick={async () => {
                    const next = !(volume?.output_muted ?? false);
                    await api.setOutputMuted(next).catch(() => {});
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
                  await api.setInputVolume(0).catch(() => {});
                  setVolume((v) => (v ? { ...v, input_volume: 0 } : v));
                  onToast("Microphone muted");
                }}
              >
                <MicOff size={12} /> Mute Mic
              </button>
            </div>
            <div className="mac-row" style={{ flexDirection: "column", alignItems: "stretch", gap: 9 }}>
              <div>
                <div className="mac-row-label">Focus Soundscapes (Stereo Rust DSP)</div>
                <div className="mac-row-sub">
                  {activeSound ? `Playing ${activeSound.replace("_", " ")} continuously` : "Select an ambient soundscape for deep focus."}
                </div>
              </div>
              <div style={{ display: "grid", gridTemplateColumns: "repeat(4, minmax(0, 1fr))", gap: 6 }}>
                {[
                  ["brown_noise", "Brown"],
                  ["pink_noise", "Pink"],
                  ["rain", "Rain"],
                  ["fireplace", "Fireplace"],
                ].map(([id, label]) => {
                  const playing = activeSound === id;
                  return (
                    <button
                      key={id}
                      type="button"
                      className={playing ? "mac-btn primary" : "mac-btn subtle"}
                      onClick={async () => {
                        const next = playing
                          ? await api.setFocusSound("none", 0)
                          : await api.setFocusSound(id, 0.35);
                        setActiveSound(next);
                        onToast(next ? `Playing stereo ${label} soundscape` : "Stopped focus sound");
                      }}
                    >
                      {playing ? `Stop` : label}
                    </button>
                  );
                })}
              </div>
            </div>
            <div className="mac-card-pad" style={{ borderTop: "1px solid var(--mac-border)", display: "flex", flexDirection: "column", gap: 8 }}>
              <div style={{ fontSize: 10.5, fontWeight: 600, color: "var(--mac-text-tertiary)", letterSpacing: "0.03em" }}>
                COREAUDIO OUTPUT & INPUT SWITCHER
              </div>
              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                {audioDevices
                  .filter((d) => d.is_output)
                  .map((d) => (
                    <button
                      key={`out-${d.name}`}
                      type="button"
                      className={d.is_default_output ? "mac-btn primary" : "mac-btn subtle"}
                      onClick={async () => {
                        try {
                          await api.setDefaultAudioDevice(d.name, false);
                          onToast(`Output switched → ${d.name}`);
                          load();
                        } catch (e) {
                          onToast(String(e));
                        }
                      }}
                    >
                      {d.is_default_output ? "★ " : ""}
                      {d.name}
                    </button>
                  ))}
                {audioDevices
                  .filter((d) => d.is_input)
                  .map((d) => (
                    <button
                      key={`in-${d.name}`}
                      type="button"
                      className={d.is_default_input ? "mac-btn" : "mac-btn subtle"}
                      onClick={async () => {
                        try {
                          await api.setDefaultAudioDevice(d.name, true);
                          onToast(`Input switched → ${d.name}`);
                          load();
                        } catch (e) {
                          onToast(String(e));
                        }
                      }}
                    >
                      Mic: {d.name}
                      {d.is_default_input ? " ★" : ""}
                    </button>
                  ))}
              </div>
              {appAudio.length > 0 && (
                <div style={{ display: "flex", flexDirection: "column", gap: 6, paddingTop: 6, borderTop: "1px solid var(--mac-border)" }}>
                  <div style={{ fontSize: 10.5, fontWeight: 600, color: "var(--mac-text-tertiary)" }}>
                    PER-APP VOLUME
                  </div>
                  {appAudio.map((app) => (
                    <div key={app.app_name} style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 10 }}>
                      <span style={{ fontSize: 12, fontWeight: 550 }}>
                        {app.app_name} {app.is_playing ? "• Playing" : ""}
                      </span>
                      <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                        <input
                          id={`app-vol-${app.app_name}`}
                          name={`app-vol-${app.app_name}`}
                          type="range"
                          className="mac-slider"
                          style={{ width: 110 }}
                          min={0}
                          max={100}
                          value={app.volume}
                          onChange={async (e) => {
                            const p = Number(e.target.value);
                            setAppAudio((prev) =>
                              prev.map((x) => (x.app_name === app.app_name ? { ...x, volume: p } : x))
                            );
                            await api.setAppVolume(app.app_name, p).catch(() => {});
                          }}
                        />
                        <span className="tabular" style={{ fontSize: 11, width: 32 }}>{app.volume}%</span>
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        </div>
      </div>

      <div className="mac-section-header">Keep Awake (AI-Aware), Screen Share Shield & Auto Quit</div>
      <div className="mac-card">
        <div className="mac-row" data-module-anchor="keep_awake">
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
          <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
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
            <div className="mac-row-label">Stay Awake While AI Agents Work (Persisted)</div>
            <div className="mac-row-sub">
              Detected now:{" "}
              {activeAgents.length > 0 ? activeAgents.join(", ") : "No active Claude/Codex/Gemini processes"}
            </div>
          </div>
          <MacSwitch
            checked={Boolean(config?.power.keep_awake_while_ai_works)}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, power: { ...c.power, keep_awake_while_ai_works: v } }),
                `AI-aware Keep Awake ${v ? "enabled" : "disabled"}`
              )
            }
          />
        </div>

        <div className="mac-row" data-module-anchor="screen_shield">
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
              try {
                const s = await api.toggleScreenShield();
                onToast(s.active ? "Desktop icons hidden" : "Desktop icons restored");
                onRefresh();
              } catch (e) {
                onToast(String(e));
              }
            }}
          />
        </div>

        <div className="mac-row" data-module-anchor="auto_quit">
          <div>
            <div className="mac-row-label">
              <PowerOff size={13} style={{ verticalAlign: "-2px", marginRight: 6, color: "var(--mac-red)" }} />
              Auto Quit Idle Apps ({config?.power.auto_quit_idle_minutes ?? 30} min)
            </div>
            <div className="mac-row-sub">
              Managed apps: {(config?.power.auto_quit_apps ?? []).join(", ") || "None"}
            </div>
          </div>
          <div style={{ display: "flex", gap: 6, alignItems: "center" }}>
            <input
              id="auto-quit-app-name"
              name="auto-quit-app-name"
              className="mac-input"
              style={{ width: 150 }}
              placeholder="Add app (e.g. Preview)"
              value={autoQuitInput}
              onChange={(e) => setAutoQuitInput(e.target.value)}
            />
            <button
              type="button"
              className="mac-btn"
              onClick={() => {
                if (!autoQuitInput.trim()) return;
                const app = autoQuitInput.trim();
                onUpdateConfig(
                  (c) => ({
                    ...c,
                    power: {
                      ...c.power,
                      auto_quit_apps: Array.from(new Set([...c.power.auto_quit_apps, app])),
                    },
                  }),
                  `Added ${app} to Auto Quit`
                );
                setAutoQuitInput("");
              }}
            >
              <Plus size={12} /> Add
            </button>
          </div>
        </div>

        {(config?.power.auto_quit_apps ?? []).length > 0 && (
          <div className="mac-card-pad" style={{ display: "flex", gap: 6, flexWrap: "wrap", borderTop: "1px solid var(--mac-border)" }}>
            {(config?.power.auto_quit_apps ?? []).map((app) => (
              <span key={app} className="mac-badge" style={{ gap: 6 }}>
                {app}
                <button
                  type="button"
                  style={{ border: "none", background: "transparent", cursor: "pointer", padding: 0, display: "inline-flex", color: "inherit" }}
                  onClick={() =>
                    onUpdateConfig(
                      (c) => ({
                        ...c,
                        power: {
                          ...c.power,
                          auto_quit_apps: c.power.auto_quit_apps.filter((x) => x !== app),
                        },
                      }),
                      `Removed ${app} from Auto Quit`
                    )
                  }
                >
                  <Trash2 size={10} />
                </button>
              </span>
            ))}
          </div>
        )}

        <div className="mac-row">
          <div>
            <div className="mac-row-label">
              <Sparkles size={13} style={{ verticalAlign: "-2px", marginRight: 6, color: "var(--mac-blue)" }} />
              Keyboard Clean Mode
            </div>
            <div className="mac-row-sub">Opens a dark fullscreen wipe lock; press Esc anytime to exit.</div>
          </div>
          <button type="button" className="mac-btn" onClick={onOpenCleanMode}>
            Enter Clean Mode
          </button>
        </div>
      </div>

      <div className="mac-section-header">Menu Bar & Live Stats (Persisted in config.toml)</div>
      <div className="mac-card" data-module-anchor="menu_bar">
        <div className="mac-row">
          <div>
            <div className="mac-row-label">Show CPU % in macOS Menu Bar</div>
            <div className="mac-row-sub">Live CPU load displayed next to ⌘ in the top menu bar.</div>
          </div>
          <MacSwitch
            checked={Boolean(config?.menu_bar.show_cpu)}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, menu_bar: { ...c.menu_bar, show_cpu: v } }),
                `Menu bar CPU ${v ? "shown" : "hidden"}`
              )
            }
          />
        </div>
        <div className="mac-row">
          <div>
            <div className="mac-row-label">Show Memory (GB) in macOS Menu Bar</div>
            <div className="mac-row-sub">Live unified memory footprint updated every 3 seconds.</div>
          </div>
          <MacSwitch
            checked={Boolean(config?.menu_bar.show_memory)}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, menu_bar: { ...c.menu_bar, show_memory: v } }),
                `Menu bar RAM ${v ? "shown" : "hidden"}`
              )
            }
          />
        </div>
        <div className="mac-row">
          <div>
            <div className="mac-row-label">Show Battery % in macOS Menu Bar</div>
            <div className="mac-row-sub">AppleSmartBattery charge percentage in the SuperiorMac tray item.</div>
          </div>
          <MacSwitch
            checked={Boolean(config?.menu_bar.show_battery)}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, menu_bar: { ...c.menu_bar, show_battery: v } }),
                `Menu bar battery ${v ? "shown" : "hidden"}`
              )
            }
          />
        </div>
      </div>

      <div className="mac-row-header">
        <div className="mac-section-header" style={{ margin: 0 }}>
          AI Usage Center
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

      <div className="mac-card" data-module-anchor="ai_usage">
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

      {perms && (
        <>
          <div className="mac-section-header">macOS System Permissions (Live Preflight)</div>
          <div className="mac-card">
            {[
              ["accessibility", "Accessibility (Window Snapping & Global Shortcuts)", perms.accessibility],
              ["input_monitoring", "Input Monitoring (Global Keyboard Sounds CGEventTap)", perms.input_monitoring],
              ["screen_recording", "Screen Recording (Screenshots & Hardware Capture)", perms.screen_recording],
            ].map(([pane, label, granted]) => (
              <div key={String(pane)} className="mac-row">
                <div className="mac-row-label">{String(label)}</div>
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  <span className={`mac-badge ${granted ? "green" : "orange"}`}>
                    {granted ? "Granted" : "Needs Permission"}
                  </span>
                  {!granted && (
                    <button
                      type="button"
                      className="mac-btn subtle"
                      onClick={() => api.openPrivacyPane(String(pane))}
                    >
                      Open Settings
                    </button>
                  )}
                </div>
              </div>
            ))}
          </div>
        </>
      )}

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
