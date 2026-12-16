import React, { useEffect, useRef, useState } from "react";
import {
  BatteryCharging,
  BatteryFull,
  Calculator,
  ChevronDown,
  ChevronUp,
  Clipboard,
  Command,
  FileText,
  Pause,
  Play,
  Search,
  Shield,
  SkipForward,
  Sparkles,
  Square,
  Timer,
  Zap,
} from "lucide-react";
import { api, formatDuration } from "../api";
import type { CommandBarResult, NotchHubSnapshot } from "../types";

export function MacSwitch({
  checked,
  onChange,
  green = false,
  ariaLabel,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  green?: boolean;
  ariaLabel?: string;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={ariaLabel}
      className={`mac-switch ${checked ? "on" : ""} ${green ? "green" : ""}`}
      onClick={() => onChange(!checked)}
    >
      <div className="mac-switch-thumb" />
    </button>
  );
}

export function MacSegmented<T extends string>({
  options,
  value,
  onChange,
}: {
  options: { value: T; label: string }[];
  value: T;
  onChange: (v: T) => void;
}) {
  return (
    <div className="mac-segmented">
      {options.map((opt) => (
        <button
          key={opt.value}
          type="button"
          className={`mac-seg-btn ${value === opt.value ? "active" : ""}`}
          onClick={() => onChange(opt.value)}
        >
          {opt.label}
        </button>
      ))}
    </div>
  );
}

export function MacMeterRing({
  label,
  valueText,
  subtext,
  percent,
  color,
}: {
  label: string;
  valueText: string;
  subtext: string;
  percent: number;
  color: string;
}) {
  const clamped = Math.max(0, Math.min(100, percent));
  const r = 24;
  const circ = 2 * Math.PI * r;
  const dash = circ - (clamped / 100) * circ;
  return (
    <div className="mac-card mac-card-pad" style={{ display: "flex", alignItems: "center", gap: 12 }}>
      <svg width="58" height="58" viewBox="0 0 60 60" style={{ flexShrink: 0 }}>
        <circle
          cx="30"
          cy="30"
          r={r}
          fill="none"
          stroke="var(--mac-recessed-strong)"
          strokeWidth="5.5"
        />
        <circle
          cx="30"
          cy="30"
          r={r}
          fill="none"
          stroke={color}
          strokeWidth="5.5"
          strokeLinecap="round"
          strokeDasharray={circ}
          strokeDashoffset={dash}
          transform="rotate(-90 30 30)"
          style={{ transition: "stroke-dashoffset 320ms cubic-bezier(0.22, 1, 0.36, 1)" }}
        />
        <text
          x="30"
          y="33.5"
          textAnchor="middle"
          fontSize="11.5"
          fontWeight="600"
          fill="var(--mac-text)"
          className="tabular"
        >
          {Math.round(clamped)}%
        </text>
      </svg>
      <div style={{ minWidth: 0 }}>
        <div style={{ fontSize: 11, fontWeight: 600, color: "var(--mac-text-tertiary)" }}>{label}</div>
        <div className="tabular" style={{ fontSize: 16, fontWeight: 650, letterSpacing: "-0.02em" }}>
          {valueText}
        </div>
        <div style={{ fontSize: 11, color: "var(--mac-text-secondary)", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
          {subtext}
        </div>
      </div>
    </div>
  );
}

export function NotchHubPill({
  hub,
  onRefresh,
  onToast,
}: {
  hub: NotchHubSnapshot | null;
  onRefresh: () => void;
  onToast: (msg: string) => void;
}) {
  const [expanded, setExpanded] = useState(false);

  if (!hub) return null;

  return (
    <div style={{ display: "flex", justifyContent: "center" }}>
      <div
        className="notch-shell"
        style={{
          width: expanded ? 620 : 390,
          maxWidth: "100%",
          cursor: "pointer",
        }}
        onClick={() => setExpanded((e) => !e)}
      >
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 14 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 8, minWidth: 0 }}>
            {hub.now_playing?.artwork_data_url ? (
              <img
                src={hub.now_playing.artwork_data_url}
                alt=""
                style={{ width: 18, height: 18, borderRadius: 4, objectFit: "cover", flexShrink: 0 }}
              />
            ) : (
              <span
                style={{
                  width: 8,
                  height: 8,
                  borderRadius: "50%",
                  background: hub.timer.active ? "#ff9f0a" : "#30d158",
                  boxShadow: hub.timer.active ? "0 0 8px #ff9f0a" : "0 0 8px #30d158",
                  flexShrink: 0,
                }}
              />
            )}
            <span style={{ fontSize: 12, fontWeight: 600, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
              {hub.now_playing
                ? `${hub.now_playing.title}${hub.now_playing.artist ? ` — ${hub.now_playing.artist}` : ""}`
                : "Notch Hub · Ready"}
            </span>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 10, flexShrink: 0 }} className="tabular">
            {hub.timer.active && (
              <span style={{ fontSize: 11.5, color: "#ff9f0a", fontWeight: 600, display: "inline-flex", alignItems: "center", gap: 4 }}>
                <Timer size={12} /> {formatDuration(hub.timer.remaining_secs)}
              </span>
            )}
            <span style={{ fontSize: 11.5, color: "#a1a1a6", display: "inline-flex", alignItems: "center", gap: 4 }}>
              {hub.battery.is_charging ? <BatteryCharging size={13} color="#30d158" /> : <BatteryFull size={13} />}
              {hub.battery.percent}%
            </span>
            {expanded ? <ChevronUp size={13} color="#8e8e93" /> : <ChevronDown size={13} color="#8e8e93" />}
          </div>
        </div>

        {expanded && (
          <div
            onClick={(e) => e.stopPropagation()}
            style={{
              marginTop: 12,
              paddingTop: 12,
              borderTop: "0.5px solid rgba(255,255,255,0.12)",
              display: "grid",
              gridTemplateColumns: "1fr 1fr",
              gap: 12,
            }}
          >
            <div>
              <div style={{ fontSize: 10.5, color: "#8e8e93", marginBottom: 6 }}>NOW PLAYING & TIMERS</div>
              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{ color: "#fff", background: "rgba(255,255,255,0.12)" }}
                  onClick={async () => {
                    await api.mediaControl("play_pause");
                    onRefresh();
                    onToast("Toggled media playback");
                  }}
                >
                  {hub.now_playing?.is_playing ? <Pause size={12} /> : <Play size={12} />} Play/Pause
                </button>
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{ color: "#fff", background: "rgba(255,255,255,0.12)" }}
                  onClick={async () => {
                    await api.mediaControl("next");
                    onRefresh();
                  }}
                >
                  <SkipForward size={12} /> Next
                </button>
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{ color: "#ff9f0a", background: "rgba(255,159,10,0.16)" }}
                  onClick={async () => {
                    if (hub.timer.active) {
                      await api.stopTimer();
                      onToast("Stopped Pomodoro timer");
                    } else {
                      await api.startTimer("Pomodoro", 25);
                      onToast("Started 25m Pomodoro");
                    }
                    onRefresh();
                  }}
                >
                  {hub.timer.active ? <Square size={11} /> : <Timer size={12} />}
                  {hub.timer.active ? "Stop" : "25m Focus"}
                </button>
              </div>
            </div>

            <div>
              <div style={{ fontSize: 10.5, color: "#8e8e93", marginBottom: 6 }}>QUICK STATUS</div>
              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{
                    color: hub.keep_awake_active ? "#30d158" : "#fff",
                    background: hub.keep_awake_active ? "rgba(48,209,88,0.18)" : "rgba(255,255,255,0.12)",
                  }}
                  onClick={async () => {
                    if (hub.keep_awake_active) {
                      await api.stopKeepAwake();
                      onToast("Mac sleep allowed");
                    } else {
                      await api.startKeepAwake(60, "Notch Hub");
                      onToast("Keep Awake enabled (60m)");
                    }
                    onRefresh();
                  }}
                >
                  <Zap size={12} /> {hub.keep_awake_active ? "Awake ON" : "Keep Awake"}
                </button>
                <button
                  type="button"
                  className="mac-btn subtle"
                  style={{
                    color: hub.shield_active ? "#0a84ff" : "#fff",
                    background: hub.shield_active ? "rgba(10,132,255,0.22)" : "rgba(255,255,255,0.12)",
                  }}
                  onClick={async () => {
                    const s = await api.toggleScreenShield();
                    onToast(s.active ? "Screen Share Shield active" : "Desktop icons restored");
                    onRefresh();
                  }}
                >
                  <Shield size={12} /> {hub.shield_active ? "Shield ON" : "Share Shield"}
                </button>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

export function CommandBarModal({
  open,
  onClose,
  onToast,
  onRefresh,
}: {
  open: boolean;
  onClose: () => void;
  onToast: (msg: string) => void;
  onRefresh: () => void;
}) {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<CommandBarResult[]>([]);
  const [selected, setSelected] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (open) {
      setQuery("");
      setSelected(0);
      setTimeout(() => inputRef.current?.focus(), 20);
    }
  }, [open]);

  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    api.commandBarSearch(query).then((res) => {
      if (!cancelled) {
        setResults(res);
        setSelected(0);
      }
    });
    return () => {
      cancelled = true;
    };
  }, [query, open]);

  if (!open) return null;

  const execute = async (item: CommandBarResult) => {
    try {
      if (item.kind === "calc" || item.kind === "clipboard" || item.kind === "snippet") {
        await api.copyText(item.payload);
        onToast(`Copied: ${item.payload.slice(0, 48)}`);
      } else if (item.kind === "app") {
        await api.launchApp(item.payload);
        onToast(`Launched ${item.title}`);
      } else if (item.kind === "action") {
        const msg = await api.runAction(item.payload);
        onToast(msg);
        onRefresh();
      }
    } catch (e) {
      onToast(`Error: ${String(e)}`);
    }
    onClose();
  };

  const kindIcon = (kind: string) => {
    switch (kind) {
      case "calc":
        return <Calculator size={14} />;
      case "clipboard":
        return <Clipboard size={14} />;
      case "snippet":
        return <FileText size={14} />;
      case "app":
        return <Command size={14} />;
      default:
        return <Sparkles size={14} />;
    }
  };

  return (
    <div className="mac-modal-backdrop" onClick={onClose}>
      <div className="mac-command-bar" onClick={(e) => e.stopPropagation()}>
        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: 10,
            padding: "13px 16px",
            borderBottom: "1px solid var(--mac-border)",
          }}
        >
          <Search size={17} color="var(--mac-text-tertiary)" />
          <input
            id="modal-command-bar-input"
            name="modal-command-bar-input"
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Escape") onClose();
              if (e.key === "ArrowDown") {
                e.preventDefault();
                setSelected((s) => Math.min(s + 1, Math.max(0, results.length - 1)));
              }
              if (e.key === "ArrowUp") {
                e.preventDefault();
                setSelected((s) => Math.max(s - 1, 0));
              }
              if (e.key === "Enter" && results[selected]) {
                execute(results[selected]);
              }
            }}
            placeholder="Search apps, SuperiorMac actions, snippets, clipboard, or math (e.g. 1920 / 2)..."
            style={{
              flex: 1,
              border: "none",
              background: "transparent",
              color: "var(--mac-text)",
              fontSize: 15,
              outline: "none",
              fontFamily: "inherit",
            }}
          />
          <kbd className="mac-kbd">ESC</kbd>
        </div>

        <div style={{ maxHeight: 360, overflowY: "auto", padding: 6 }}>
          {results.length === 0 ? (
            <div style={{ padding: 24, textAlign: "center", color: "var(--mac-text-tertiary)" }}>
              No matching apps, actions, or snippets.
            </div>
          ) : (
            results.map((item, idx) => (
              <button
                key={`${item.kind}-${item.id}`}
                type="button"
                onClick={() => execute(item)}
                onMouseEnter={() => setSelected(idx)}
                style={{
                  width: "100%",
                  display: "flex",
                  alignItems: "center",
                  gap: 10,
                  padding: "8px 10px",
                  borderRadius: 8,
                  border: "none",
                  cursor: "pointer",
                  textAlign: "left",
                  background: idx === selected ? "var(--mac-blue)" : "transparent",
                  color: idx === selected ? "#ffffff" : "var(--mac-text)",
                }}
              >
                <span style={{ opacity: 0.9 }}>{kindIcon(item.kind)}</span>
                <div style={{ flex: 1, minWidth: 0 }}>
                  <div style={{ fontSize: 13, fontWeight: 500, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                    {item.title}
                  </div>
                  <div
                    style={{
                      fontSize: 11,
                      opacity: idx === selected ? 0.82 : 0.65,
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                    }}
                  >
                    {item.subtitle}
                  </div>
                </div>
                <span
                  style={{
                    fontSize: 10.5,
                    textTransform: "uppercase",
                    letterSpacing: "0.04em",
                    opacity: idx === selected ? 0.85 : 0.5,
                  }}
                >
                  {item.kind}
                </span>
              </button>
            ))
          )}
        </div>
      </div>
    </div>
  );
}

export function CleanModeOverlay({ open, onClose }: { open: boolean; onClose: () => void }) {
  useEffect(() => {
    if (!open) return;
    const handler = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      style={{
        position: "fixed",
        inset: 0,
        zIndex: 2000,
        background: "#000000",
        color: "#f5f5f7",
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        gap: 14,
      }}
    >
      <Sparkles size={32} color="#0a84ff" />
      <div style={{ fontSize: 22, fontWeight: 600, letterSpacing: "-0.02em" }}>Clean Mode Active</div>
      <div style={{ fontSize: 13, color: "#8e8e93", maxWidth: 380, textAlign: "center" }}>
        Safe dark screen for wiping your MacBook display and keyboard cleanly without accidental clicks.
      </div>
      <button type="button" className="mac-btn primary" style={{ marginTop: 8 }} onClick={onClose}>
        Exit Clean Mode (Esc)
      </button>
    </div>
  );
}
