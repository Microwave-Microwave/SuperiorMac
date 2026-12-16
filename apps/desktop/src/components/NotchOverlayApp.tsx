import React, { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  BatteryCharging,
  BatteryFull,
  Check,
  ExternalLink,
  Music2,
  Pause,
  Play,
  Shield,
  SkipBack,
  SkipForward,
  Square,
  Timer,
  Zap,
} from "lucide-react";
import { api, formatDuration, isTauriRuntime } from "../api";
import type { NotchHubSnapshot } from "../types";

export function NotchOverlayApp() {
  const [expanded, setExpanded] = useState(false);
  const [hub, setHub] = useState<NotchHubSnapshot | null>(null);
  const [clock, setClock] = useState(() =>
    new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
  );
  const [remainingSecs, setRemainingSecs] = useState(0);
  const [mediaPos, setMediaPos] = useState(0);
  const previewLeaveTimer = useRef<number | null>(null);

  const refresh = useCallback(async () => {
    try {
      const next = await api.getNotchHub();
      setHub(next);
      setRemainingSecs(next.timer.active ? next.timer.remaining_secs : 0);
      setMediaPos(next.now_playing ? next.now_playing.position_secs : 0);
    } catch {
      // ignore transient error
    }
  }, []);

  // Listen to 60Hz native Rust cursor hit-testing (zero window resize = 120fps silky smooth!)
  useEffect(() => {
    if (!isTauriRuntime()) return;
    const unlistenPromise = listen<boolean>("notch:expanded", (ev) => {
      setExpanded(Boolean(ev.payload));
    });
    return () => {
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, []);

  // Lightweight polling: hub state every 1.5s, local clock/timer/media-progress tick every 1s
  useEffect(() => {
    refresh();
    const hubId = window.setInterval(refresh, 1500);
    const tickId = window.setInterval(() => {
      setClock(new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }));
      setRemainingSecs((s) => (s > 0 ? s - 1 : 0));
      setMediaPos((p) => {
        if (hub?.now_playing?.is_playing) {
          const dur = hub.now_playing.duration_secs || 0;
          return dur > 0 ? Math.min(dur, p + 1) : p + 1;
        }
        return p;
      });
    }, 1000);
    return () => {
      window.clearInterval(hubId);
      window.clearInterval(tickId);
    };
  }, [refresh, hub?.now_playing?.is_playing, hub?.now_playing?.duration_secs]);

  const openNotes = (hub?.notes ?? []).filter((n) => !n.completed).slice(0, 3);
  const isNative = isTauriRuntime();
  const np = hub?.now_playing ?? null;
  const mediaPct =
    np && np.duration_secs > 1 ? Math.min(100, Math.max(0, (mediaPos / np.duration_secs) * 100)) : 0;

  // Browser preview fallback hover (in native macOS, Rust cursor tracker drives notch:expanded)
  const onPreviewEnter = () => {
    if (isNative) return;
    if (previewLeaveTimer.current) {
      window.clearTimeout(previewLeaveTimer.current);
      previewLeaveTimer.current = null;
    }
    setExpanded(true);
  };
  const onPreviewLeave = () => {
    if (isNative) return;
    previewLeaveTimer.current = window.setTimeout(() => setExpanded(false), 260);
  };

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
        pointerEvents: "none",
      }}
    >
      {/* Concave notch shoulders + GPU-animated Dynamic Island body */}
      <div
        onMouseEnter={onPreviewEnter}
        onMouseLeave={onPreviewLeave}
        style={{
          display: "flex",
          alignItems: "flex-start",
          pointerEvents: "auto",
          willChange: "transform",
        }}
      >
        {/* Left concave bezel flare */}
        <svg
          width="12"
          height="12"
          viewBox="0 0 12 12"
          style={{ flexShrink: 0, display: "block", marginRight: -0.5 }}
          aria-hidden="true"
        >
          <path d="M0 0 H12 V12 A12 12 0 0 0 0 0 Z" fill="#000000" />
        </svg>

        <div
          style={{
            width: expanded ? 536 : 308,
            height: expanded ? 216 : 33,
            background: "#000000",
            color: "#f5f5f7",
            borderRadius: expanded ? "0 0 24px 24px" : "0 0 15px 15px",
            padding: expanded ? "10px 18px 16px" : "0 12px",
            borderBottom: expanded
              ? "0.5px solid rgba(255,255,255,0.14)"
              : "0.5px solid rgba(255,255,255,0.06)",
            borderLeft: expanded
              ? "0.5px solid rgba(255,255,255,0.11)"
              : "0.5px solid rgba(255,255,255,0.04)",
            borderRight: expanded
              ? "0.5px solid rgba(255,255,255,0.11)"
              : "0.5px solid rgba(255,255,255,0.04)",
            boxShadow: expanded
              ? "0 18px 44px rgba(0,0,0,0.55), 0 2px 8px rgba(0,0,0,0.35)"
              : "0 2px 8px rgba(0,0,0,0.22)",
            display: "flex",
            flexDirection: "column",
            justifyContent: "flex-start",
            transition:
              "width 300ms cubic-bezier(0.22, 1, 0.36, 1), height 300ms cubic-bezier(0.22, 1, 0.36, 1), border-radius 280ms cubic-bezier(0.22, 1, 0.36, 1), padding 260ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 280ms ease",
            cursor: "default",
            overflow: "hidden",
            willChange: "width, height",
          }}
        >
          {/* Compact top bar hugging physical MacBook notch */}
          <div
            style={{
              display: "flex",
              alignItems: "center",
              justifyContent: "space-between",
              height: 32,
              minHeight: 32,
              gap: 10,
              flexShrink: 0,
            }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: 7, minWidth: 0 }}>
              {np?.artwork_data_url ? (
                <img
                  src={np.artwork_data_url}
                  alt=""
                  style={{
                    width: 18,
                    height: 18,
                    borderRadius: 4.5,
                    objectFit: "cover",
                    flexShrink: 0,
                    boxShadow: "0 0 0 0.5px rgba(255,255,255,0.2)",
                  }}
                />
              ) : (
                <span
                  style={{
                    width: 7,
                    height: 7,
                    borderRadius: "50%",
                    background: hub?.timer.active
                      ? "#ff9f0a"
                      : np?.is_playing
                        ? "#30d158"
                        : "#0a84ff",
                    boxShadow: hub?.timer.active
                      ? "0 0 8px #ff9f0a"
                      : np?.is_playing
                        ? "0 0 8px #30d158"
                        : "0 0 8px #0a84ff",
                    flexShrink: 0,
                    transition: "background 200ms ease",
                  }}
                />
              )}
              <span
                style={{
                  fontSize: 11.5,
                  fontWeight: 600,
                  letterSpacing: "-0.01em",
                  whiteSpace: "nowrap",
                  overflow: "hidden",
                  textOverflow: "ellipsis",
                  maxWidth: expanded ? 290 : 148,
                  transition: "max-width 280ms ease",
                }}
              >
                {np ? np.title : hub?.timer.active ? hub.timer.label : "SuperiorMac"}
              </span>
            </div>

            <div
              className="tabular"
              style={{
                display: "flex",
                alignItems: "center",
                gap: 9,
                fontSize: 11.5,
                color: "#a1a1a6",
                flexShrink: 0,
              }}
            >
              {hub?.timer.active ? (
                <span style={{ color: "#ff9f0a", fontWeight: 600 }}>
                  {formatDuration(remainingSecs)}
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

          {/* Smoothly faded & translated expanded tray (never snaps or closes on click!) */}
          <div
            style={{
              display: "grid",
              gridTemplateColumns: "1.25fr 1fr",
              gap: 14,
              paddingTop: 10,
              marginTop: 4,
              borderTop: "0.5px solid rgba(255,255,255,0.12)",
              flex: 1,
              opacity: expanded ? 1 : 0,
              transform: expanded ? "translateY(0px) scale(1)" : "translateY(-8px) scale(0.98)",
              pointerEvents: expanded ? "auto" : "none",
              transition:
                "opacity 200ms cubic-bezier(0.22, 1, 0.36, 1) 40ms, transform 260ms cubic-bezier(0.22, 1, 0.36, 1)",
            }}
          >
            {/* Left: Universal MediaRemote Now Playing + Timers + Power */}
            <div style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 8, minWidth: 0 }}>
              <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
                {np?.artwork_data_url ? (
                  <img
                    src={np.artwork_data_url}
                    alt=""
                    style={{
                      width: 42,
                      height: 42,
                      borderRadius: 9,
                      objectFit: "cover",
                      flexShrink: 0,
                      boxShadow: "0 4px 12px rgba(0,0,0,0.45), 0 0 0 0.5px rgba(255,255,255,0.18)",
                    }}
                  />
                ) : (
                  <div
                    style={{
                      width: 42,
                      height: 42,
                      borderRadius: 9,
                      background: "linear-gradient(145deg, #2c2c2e, #1c1c1e)",
                      border: "0.5px solid rgba(255,255,255,0.14)",
                      display: "flex",
                      alignItems: "center",
                      justifyContent: "center",
                      flexShrink: 0,
                      color: "#8e8e93",
                    }}
                  >
                    <Music2 size={18} />
                  </div>
                )}

                <div style={{ minWidth: 0, flex: 1 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 10, color: "#8e8e93", letterSpacing: "0.04em" }}>
                    <span>{np ? np.app.toUpperCase() : "NOW PLAYING"}</span>
                    {np && (
                      <span style={{ color: np.is_playing ? "#30d158" : "#8e8e93" }}>
                        • {np.is_playing ? "PLAYING" : "PAUSED"}
                      </span>
                    )}
                  </div>
                  <div
                    style={{
                      fontSize: 12.5,
                      fontWeight: 600,
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                      marginTop: 1,
                    }}
                  >
                    {np ? np.title : "Nothing playing"}
                  </div>
                  <div
                    style={{
                      fontSize: 11,
                      color: "#a1a1a6",
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                    }}
                  >
                    {np?.artist || "Play audio in any browser or app"}
                  </div>
                </div>
              </div>

              {np && np.duration_secs > 1 && (
                <div style={{ display: "flex", alignItems: "center", gap: 7 }} className="tabular">
                  <span style={{ fontSize: 9.5, color: "#8e8e93" }}>{formatDuration(Math.floor(mediaPos))}</span>
                  <div style={{ flex: 1, height: 3, borderRadius: 99, background: "rgba(255,255,255,0.16)", overflow: "hidden" }}>
                    <div
                      style={{
                        width: `${mediaPct}%`,
                        height: "100%",
                        background: np.is_playing ? "#30d158" : "#8e8e93",
                        borderRadius: 99,
                        transition: "width 400ms linear",
                      }}
                    />
                  </div>
                  <span style={{ fontSize: 9.5, color: "#8e8e93" }}>{formatDuration(Math.floor(np.duration_secs))}</span>
                </div>
              )}

              <div style={{ display: "flex", gap: 5, flexWrap: "wrap" }}>
                <button
                  type="button"
                  className="notch-btn"
                  aria-label="Previous track"
                  onClick={async () => {
                    await api.mediaControl("previous");
                    setTimeout(refresh, 220);
                  }}
                >
                  <SkipBack size={11} />
                </button>
                <button
                  type="button"
                  className="notch-btn"
                  onClick={async () => {
                    await api.mediaControl("play_pause");
                    setTimeout(refresh, 220);
                  }}
                >
                  {np?.is_playing ? <Pause size={12} /> : <Play size={12} />}
                  {np?.is_playing ? "Pause" : "Play"}
                </button>
                <button
                  type="button"
                  className="notch-btn"
                  aria-label="Next track"
                  onClick={async () => {
                    await api.mediaControl("next");
                    setTimeout(refresh, 220);
                  }}
                >
                  <SkipForward size={11} />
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
                  {hub?.timer.active ? <Square size={10} /> : <Timer size={12} />}
                  {hub?.timer.active ? "Stop" : "25m"}
                </button>
              </div>

              <div style={{ display: "flex", gap: 5 }}>
                <button
                  type="button"
                  className={`notch-btn ${hub?.keep_awake_active ? "active-green" : ""}`}
                  onClick={async () => {
                    if (hub?.keep_awake_active) await api.stopKeepAwake();
                    else await api.startKeepAwake(60, "Notch Hub");
                    refresh();
                  }}
                >
                  <Zap size={11} /> Awake
                </button>
                <button
                  type="button"
                  className={`notch-btn ${hub?.shield_active ? "active-blue" : ""}`}
                  onClick={async () => {
                    await api.toggleScreenShield();
                    refresh();
                  }}
                >
                  <Shield size={11} /> Shield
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

            {/* Right: Quick Notes */}
            <div
              style={{
                display: "flex",
                flexDirection: "column",
                gap: 6,
                borderLeft: "0.5px solid rgba(255,255,255,0.1)",
                paddingLeft: 12,
                minWidth: 0,
              }}
            >
              <div style={{ fontSize: 10, color: "#75757a", letterSpacing: "0.05em" }}>QUICK NOTES</div>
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
                      minWidth: 0,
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
        </div>

        {/* Right concave bezel flare */}
        <svg
          width="12"
          height="12"
          viewBox="0 0 12 12"
          style={{ flexShrink: 0, display: "block", marginLeft: -0.5 }}
          aria-hidden="true"
        >
          <path d="M12 0 H0 V12 A12 12 0 0 1 12 0 Z" fill="#000000" />
        </svg>
      </div>
    </div>
  );
}
