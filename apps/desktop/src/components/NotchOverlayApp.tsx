import React, { useCallback, useEffect, useRef, useState } from "react";
import {
  BatteryCharging,
  BatteryFull,
  Check,
  ExternalLink,
  Pause,
  Play,
  Shield,
  SkipForward,
  Square,
  Timer,
  Zap,
} from "lucide-react";
import { api, formatDuration } from "../api";
import type { NotchHubSnapshot } from "../types";

export function NotchOverlayApp() {
  const [expanded, setExpanded] = useState(false);
  const [hub, setHub] = useState<NotchHubSnapshot | null>(null);
  const [clock, setClock] = useState(() =>
    new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
  );
  const collapseTimer = useRef<number | null>(null);

  const refresh = useCallback(async () => {
    try {
      setHub(await api.getNotchHub());
    } catch {
      // ignore transient error
    }
  }, []);

  useEffect(() => {
    refresh();
    const id = window.setInterval(() => {
      refresh();
      setClock(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
    }, 1000);
    return () => window.clearInterval(id);
  }, [refresh]);

  const openNotch = useCallback(() => {
    if (collapseTimer.current) {
      window.clearTimeout(collapseTimer.current);
      collapseTimer.current = null;
    }
    setExpanded(true);
    api.setNotchExpanded(true).catch(() => {});
  }, []);

  const scheduleClose = useCallback(() => {
    if (collapseTimer.current) window.clearTimeout(collapseTimer.current);
    collapseTimer.current = window.setTimeout(() => {
      setExpanded(false);
      api.setNotchExpanded(false).catch(() => {});
    }, 260);
  }, []);

  const openNotes = (hub?.notes ?? []).filter((n) => !n.completed).slice(0, 3);

  return (
    <div
      style={{
        width: "100vw",
        height: "100vh",
        display: "flex",
        justifyContent: "center",
        alignItems: "flex-start",
        background: "transparent",
        overflow: "hidden",
      }}
    >
      <div
        onMouseEnter={openNotch}
        onMouseLeave={scheduleClose}
        onClick={() => (expanded ? scheduleClose() : openNotch())}
        style={{
          width: expanded ? 528 : 308,
          height: expanded ? 208 : 34,
          background: "#000000",
          color: "#f5f5f7",
          borderRadius: expanded ? "0 0 22px 22px" : "0 0 16px 16px",
          padding: expanded ? "12px 18px 16px" : "0 14px",
          borderLeft: "0.5px solid rgba(255,255,255,0.12)",
          borderRight: "0.5px solid rgba(255,255,255,0.12)",
          borderBottom: "0.5px solid rgba(255,255,255,0.14)",
          boxShadow: expanded ? "0 16px 40px rgba(0,0,0,0.55)" : "0 4px 12px rgba(0,0,0,0.35)",
          display: "flex",
          flexDirection: "column",
          justifyContent: expanded ? "space-between" : "center",
          transition: "all 200ms cubic-bezier(0.22, 1, 0.36, 1)",
          cursor: "default",
          overflow: "hidden",
        }}
      >
        {/* Top bar (always visible hugging the physical MacBook notch) */}
        <div
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            height: 30,
            gap: 12,
          }}
        >
          <div style={{ display: "flex", alignItems: "center", gap: 7, minWidth: 0 }}>
            <span
              style={{
                width: 7,
                height: 7,
                borderRadius: "50%",
                background: hub?.timer.active ? "#ff9f0a" : "#30d158",
                boxShadow: hub?.timer.active ? "0 0 8px #ff9f0a" : "0 0 8px #30d158",
                flexShrink: 0,
              }}
            />
            <span
              style={{
                fontSize: 11.5,
                fontWeight: 600,
                whiteSpace: "nowrap",
                overflow: "hidden",
                textOverflow: "ellipsis",
                maxWidth: expanded ? 280 : 145,
              }}
            >
              {hub?.now_playing
                ? `${hub.now_playing.title}`
                : hub?.timer.active
                  ? hub.timer.label
                  : "SuperiorMac"}
            </span>
          </div>

          <div
            className="tabular"
            style={{ display: "flex", alignItems: "center", gap: 9, fontSize: 11.5, color: "#a1a1a6", flexShrink: 0 }}
          >
            {hub?.timer.active ? (
              <span style={{ color: "#ff9f0a", fontWeight: 600 }}>
                {formatDuration(hub.timer.remaining_secs)}
              </span>
            ) : (
              <span>{clock}</span>
            )}
            <span style={{ display: "inline-flex", alignItems: "center", gap: 3 }}>
              {hub?.battery.is_charging ? (
                <BatteryCharging size={13} color="#30d158" />
              ) : (
                <BatteryFull size={13} />
              )}
              {hub?.battery.percent ?? 100}%
            </span>
          </div>
        </div>

        {/* Expanded Dynamic Notch Tray */}
        {expanded && (
          <div
            onClick={(e) => e.stopPropagation()}
            style={{
              display: "grid",
              gridTemplateColumns: "1.15fr 1fr",
              gap: 14,
              paddingTop: 10,
              borderTop: "0.5px solid rgba(255,255,255,0.12)",
              flex: 1,
            }}
          >
            {/* Left: Media + Timers + Power */}
            <div style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 8 }}>
              <div>
                <div style={{ fontSize: 10, color: "#75757a", letterSpacing: "0.04em", marginBottom: 4 }}>
                  NOW PLAYING
                </div>
                <div style={{ fontSize: 12.5, fontWeight: 600, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                  {hub?.now_playing ? `${hub.now_playing.title} — ${hub.now_playing.artist}` : "Nothing playing"}
                </div>
              </div>

              <div style={{ display: "flex", gap: 6, flexWrap: "wrap" }}>
                <button
                  type="button"
                  className="notch-btn"
                  onClick={async () => {
                    await api.mediaControl("play_pause");
                    refresh();
                  }}
                >
                  {hub?.now_playing?.is_playing ? <Pause size={12} /> : <Play size={12} />}
                  {hub?.now_playing?.is_playing ? "Pause" : "Play"}
                </button>
                <button
                  type="button"
                  className="notch-btn"
                  onClick={async () => {
                    await api.mediaControl("next");
                    refresh();
                  }}
                >
                  <SkipForward size={12} /> Next
                </button>
                <button
                  type="button"
                  className="notch-btn"
                  style={{ color: "#ff9f0a" }}
                  onClick={async () => {
                    if (hub?.timer.active) await api.stopTimer();
                    else await api.startTimer("Pomodoro", 25);
                    refresh();
                  }}
                >
                  {hub?.timer.active ? <Square size={11} /> : <Timer size={12} />}
                  {hub?.timer.active ? "Stop" : "25m"}
                </button>
              </div>

              <div style={{ display: "flex", gap: 6 }}>
                <button
                  type="button"
                  className={`notch-btn ${hub?.keep_awake_active ? "active-green" : ""}`}
                  onClick={async () => {
                    if (hub?.keep_awake_active) await api.stopKeepAwake();
                    else await api.startKeepAwake(60, "Notch Hub");
                    refresh();
                  }}
                >
                  <Zap size={12} /> Awake
                </button>
                <button
                  type="button"
                  className={`notch-btn ${hub?.shield_active ? "active-blue" : ""}`}
                  onClick={async () => {
                    await api.toggleScreenShield();
                    refresh();
                  }}
                >
                  <Shield size={12} /> Shield
                </button>
                <button
                  type="button"
                  className="notch-btn"
                  onClick={() => api.showMainWindow()}
                >
                  <ExternalLink size={11} /> App
                </button>
              </div>
            </div>

            {/* Right: Quick To-Dos */}
            <div style={{ display: "flex", flexDirection: "column", gap: 6, borderLeft: "0.5px solid rgba(255,255,255,0.1)", paddingLeft: 12 }}>
              <div style={{ fontSize: 10, color: "#75757a", letterSpacing: "0.04em" }}>QUICK NOTES</div>
              {openNotes.length === 0 ? (
                <div style={{ fontSize: 11.5, color: "#6e6e73", marginTop: 4 }}>All caught up.</div>
              ) : (
                openNotes.map((n) => (
                  <button
                    key={n.id}
                    type="button"
                    onClick={async () => {
                      await api.toggleNote(n.id);
                      refresh();
                    }}
                    style={{
                      display: "flex",
                      alignItems: "center",
                      gap: 7,
                      border: "none",
                      background: "transparent",
                      color: "#e5e5ea",
                      fontSize: 11.5,
                      padding: "2px 0",
                      cursor: "pointer",
                      textAlign: "left",
                    }}
                  >
                    <span
                      style={{
                        width: 13,
                        height: 13,
                        borderRadius: "50%",
                        border: "1px solid rgba(255,255,255,0.35)",
                        display: "inline-flex",
                        alignItems: "center",
                        justifyContent: "center",
                        flexShrink: 0,
                      }}
                    >
                      {n.completed && <Check size={9} />}
                    </span>
                    <span style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                      {n.content}
                    </span>
                  </button>
                ))
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
