import React, { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  Archive,
  BatteryCharging,
  BatteryFull,
  Check,
  ExternalLink,
  FolderOpen,
  Music2,
  Pause,
  Play,
  Plus,
  Shield,
  SkipBack,
  SkipForward,
  Square,
  Timer,
  Trash2,
  Zap,
} from "lucide-react";
import { api, formatBytes, formatDuration, isTauriRuntime } from "../api";
import type { NotchHubSnapshot, ShelfItem } from "../types";

export function NotchOverlayApp() {
  const [expanded, setExpanded] = useState(false);
  const [tab, setTab] = useState<"media" | "shelf">("media");
  const [hub, setHub] = useState<NotchHubSnapshot | null>(null);
  const [shelf, setShelf] = useState<ShelfItem[]>([]);
  const [quickNote, setQuickNote] = useState("");
  const [dropActive, setDropActive] = useState(false);
  const [clock, setClock] = useState(() =>
    new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })
  );
  const [remainingSecs, setRemainingSecs] = useState(0);
  const [mediaPos, setMediaPos] = useState(0);
  const previewLeaveTimer = useRef<number | null>(null);

  const refresh = useCallback(async () => {
    try {
      const [nextHub, nextShelf] = await Promise.all([
        api.getNotchHub(),
        api.listShelfItems().catch(() => [] as ShelfItem[]),
      ]);
      setHub(nextHub);
      setShelf(nextShelf);
      setRemainingSecs(nextHub.timer.active ? nextHub.timer.remaining_secs : 0);
      setMediaPos(nextHub.now_playing ? nextHub.now_playing.position_secs : 0);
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

  // Native macOS Drag-and-Drop straight onto the Notch Hub!
  useEffect(() => {
    if (!isTauriRuntime()) return;
    let cancelled = false;
    const unlistenPromise = getCurrentWebview().onDragDropEvent(async (event) => {
      if (cancelled) return;
      if (event.payload.type === "over" || event.payload.type === "enter") {
        setDropActive(true);
        setExpanded(true);
        setTab("shelf");
      } else if (event.payload.type === "drop") {
        setDropActive(false);
        for (const p of event.payload.paths) {
          await api.addShelfFile(p).catch(() => {});
        }
        refresh();
      } else {
        setDropActive(false);
      }
    });
    return () => {
      cancelled = true;
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, [refresh]);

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

  const openNotes = (hub?.notes ?? []).filter((n) => !n.completed).slice(0, 4);
  const isNative = isTauriRuntime();
  const np = hub?.now_playing ?? null;
  const mediaPct =
    np && np.duration_secs > 1 ? Math.min(100, Math.max(0, (mediaPos / np.duration_secs) * 100)) : 0;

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
      {/* Concave bezel shoulders + GPU-animated Dynamic Island body */}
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
            width: expanded ? 556 : 336,
            height: expanded ? 236 : 33,
            background: "#000000",
            color: "#f5f5f7",
            borderRadius: expanded ? "0 0 24px 24px" : "0 0 15px 15px",
            padding: expanded ? "0 18px 14px" : "0 12px",
            borderBottom: dropActive
              ? "1.5px solid #0a84ff"
              : expanded
                ? "0.5px solid rgba(255,255,255,0.14)"
                : "0.5px solid rgba(255,255,255,0.05)",
            borderLeft: dropActive
              ? "1.5px solid #0a84ff"
              : expanded
                ? "0.5px solid rgba(255,255,255,0.11)"
                : "0.5px solid rgba(255,255,255,0.04)",
            borderRight: dropActive
              ? "1.5px solid #0a84ff"
              : expanded
                ? "0.5px solid rgba(255,255,255,0.11)"
                : "0.5px solid rgba(255,255,255,0.04)",
            boxShadow: expanded
              ? "0 20px 48px rgba(0,0,0,0.58), 0 2px 8px rgba(0,0,0,0.35)"
              : "0 2px 8px rgba(0,0,0,0.22)",
            display: "flex",
            flexDirection: "column",
            justifyContent: "flex-start",
            transition:
              "width 320ms cubic-bezier(0.32, 0.72, 0, 1), height 320ms cubic-bezier(0.32, 0.72, 0, 1), border-radius 300ms cubic-bezier(0.32, 0.72, 0, 1), padding 260ms cubic-bezier(0.32, 0.72, 0, 1), box-shadow 280ms ease",
            cursor: "default",
            overflow: "hidden",
            willChange: "width, height",
          }}
        >
          {/* Physical MacBook Camera-Safe 3-Zone Top Bar: Left Wing | 192px Camera Dead-Zone | Right Wing */}
          <div
            style={{
              display: "grid",
              gridTemplateColumns: "1fr 192px 1fr",
              alignItems: "center",
              height: 33,
              minHeight: 33,
              flexShrink: 0,
            }}
          >
            {/* Left wing (ALWAYS visible to the left of the physical MacBook camera notch) */}
            <div style={{ display: "flex", alignItems: "center", gap: 7, minWidth: 0, overflow: "hidden" }}>
              {np?.artwork_data_url ? (
                <img
                  src={np.artwork_data_url}
                  alt=""
                  style={{
                    width: 19,
                    height: 19,
                    borderRadius: 5,
                    objectFit: "cover",
                    flexShrink: 0,
                    boxShadow: "0 0 0 0.5px rgba(255,255,255,0.22)",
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
                  }}
                />
              )}
              {np?.is_playing ? (
                <span className="notch-eq" aria-hidden="true">
                  <span />
                  <span />
                  <span />
                </span>
              ) : expanded ? (
                <div style={{ display: "flex", gap: 4 }}>
                  <button
                    type="button"
                    onClick={() => setTab("media")}
                    style={{
                      border: "none",
                      borderRadius: 6,
                      padding: "2px 7px",
                      fontSize: 10.5,
                      fontWeight: 600,
                      cursor: "pointer",
                      background: tab === "media" ? "rgba(255,255,255,0.18)" : "transparent",
                      color: tab === "media" ? "#ffffff" : "#8e8e93",
                    }}
                  >
                    Hub
                  </button>
                  <button
                    type="button"
                    onClick={() => setTab("shelf")}
                    style={{
                      border: "none",
                      borderRadius: 6,
                      padding: "2px 7px",
                      fontSize: 10.5,
                      fontWeight: 600,
                      cursor: "pointer",
                      background: tab === "shelf" ? "rgba(255,255,255,0.18)" : "transparent",
                      color: tab === "shelf" ? "#ffffff" : "#8e8e93",
                    }}
                  >
                    Shelf {shelf.length > 0 ? `(${shelf.length})` : ""}
                  </button>
                </div>
              ) : (
                <span style={{ fontSize: 10.5, fontWeight: 600, color: "#a1a1a6" }}>
                  {np ? "Paused" : "Ready"}
                </span>
              )}
              {expanded && np?.is_playing && (
                <div style={{ display: "flex", gap: 4, marginLeft: 4 }}>
                  <button
                    type="button"
                    onClick={() => setTab("media")}
                    style={{
                      border: "none",
                      borderRadius: 6,
                      padding: "2px 7px",
                      fontSize: 10.5,
                      fontWeight: 600,
                      cursor: "pointer",
                      background: tab === "media" ? "rgba(255,255,255,0.18)" : "transparent",
                      color: tab === "media" ? "#ffffff" : "#8e8e93",
                    }}
                  >
                    Hub
                  </button>
                  <button
                    type="button"
                    onClick={() => setTab("shelf")}
                    style={{
                      border: "none",
                      borderRadius: 6,
                      padding: "2px 7px",
                      fontSize: 10.5,
                      fontWeight: 600,
                      cursor: "pointer",
                      background: tab === "shelf" ? "rgba(255,255,255,0.18)" : "transparent",
                      color: tab === "shelf" ? "#ffffff" : "#8e8e93",
                    }}
                  >
                    Shelf {shelf.length > 0 ? `(${shelf.length})` : ""}
                  </button>
                </div>
              )}
            </div>

            {/* Center 192px Physical Camera Dead-Zone (NEVER obstructed!) */}
            <div aria-hidden="true" />

            {/* Right wing (ALWAYS visible to the right of the physical MacBook camera notch) */}
            <div
              className="tabular"
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "flex-end",
                gap: 7,
                fontSize: 11,
                color: "#c7c7cc",
              }}
            >
              {hub?.timer.active ? (
                <span style={{ color: "#ffb340", fontWeight: 650 }}>
                  {formatDuration(remainingSecs)}
                </span>
              ) : (
                expanded && <span style={{ color: "#8e8e93" }}>{clock}</span>
              )}
              <span style={{ display: "inline-flex", alignItems: "center", gap: 3 }}>
                {hub?.battery.is_charging ? (
                  <BatteryCharging size={12} color="#30d158" />
                ) : (
                  <BatteryFull size={12} />
                )}
                {hub?.battery.percent ?? 100}%
              </span>
            </div>
          </div>

          {/* Smoothly faded expanded tray */}
          <div
            style={{
              flex: 1,
              paddingTop: 10,
              marginTop: 4,
              borderTop: "0.5px solid rgba(255,255,255,0.12)",
              opacity: expanded ? 1 : 0,
              transform: expanded ? "translateY(0px)" : "translateY(-8px)",
              pointerEvents: expanded ? "auto" : "none",
              transition:
                "opacity 200ms cubic-bezier(0.32, 0.72, 0, 1) 40ms, transform 260ms cubic-bezier(0.32, 0.72, 0, 1)",
              display: "flex",
              flexDirection: "column",
              minHeight: 0,
            }}
          >
            {tab === "media" ? (
              <div style={{ display: "grid", gridTemplateColumns: "1.28fr 1fr", gap: 14, flex: 1, minHeight: 0 }}>
                {/* Left: Now Playing + MediaRemote Controls + Timer Presets + Quick Actions */}
                <div style={{ display: "flex", flexDirection: "column", justifyContent: "space-between", gap: 8, minWidth: 0 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 10, minWidth: 0 }}>
                    {np?.artwork_data_url ? (
                      <img
                        src={np.artwork_data_url}
                        alt=""
                        style={{
                          width: 46,
                          height: 46,
                          borderRadius: 10,
                          objectFit: "cover",
                          flexShrink: 0,
                          boxShadow: "0 4px 14px rgba(0,0,0,0.45), 0 0 0 0.5px rgba(255,255,255,0.2)",
                        }}
                      />
                    ) : (
                      <div
                        style={{
                          width: 46,
                          height: 46,
                          borderRadius: 10,
                          background: "linear-gradient(145deg, #2c2c2e, #1c1c1e)",
                          border: "0.5px solid rgba(255,255,255,0.15)",
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "center",
                          flexShrink: 0,
                          color: "#8e8e93",
                        }}
                      >
                        <Music2 size={20} />
                      </div>
                    )}

                    <div style={{ minWidth: 0, flex: 1 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: 6, fontSize: 9.5, color: "#8e8e93", letterSpacing: "0.05em" }}>
                        <span>{np ? np.app.toUpperCase() : "NOW PLAYING"}</span>
                        {np && (
                          <span style={{ color: np.is_playing ? "#65e883" : "#8e8e93" }}>
                            • {np.is_playing ? "PLAYING" : "PAUSED"}
                          </span>
                        )}
                      </div>
                      <div
                        style={{
                          fontSize: 13,
                          fontWeight: 620,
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
                    {hub?.timer.active ? (
                      <button
                        type="button"
                        className="notch-btn"
                        style={{ color: "#ffc15e" }}
                        onClick={async () => {
                          await api.stopTimer();
                          refresh();
                        }}
                      >
                        <Square size={10} /> Stop
                      </button>
                    ) : (
                      <>
                        <button
                          type="button"
                          className="notch-btn"
                          style={{ color: "#ffc15e" }}
                          onClick={async () => {
                            await api.startTimer("Focus", 25);
                            refresh();
                          }}
                        >
                          <Timer size={11} /> 25m
                        </button>
                        <button
                          type="button"
                          className="notch-btn"
                          style={{ color: "#ffc15e" }}
                          onClick={async () => {
                            await api.startTimer("Break", 5);
                            refresh();
                          }}
                        >
                          5m
                        </button>
                      </>
                    )}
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

                {/* Right: Quick Notes + Inline Add */}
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
                  <div style={{ fontSize: 10, color: "#8e8e93", letterSpacing: "0.05em" }}>QUICK NOTES</div>
                  <div style={{ flex: 1, display: "flex", flexDirection: "column", gap: 4, overflowY: "auto" }}>
                    {openNotes.length === 0 ? (
                      <div style={{ fontSize: 11, color: "#6e6e73", marginTop: 4 }}>All caught up.</div>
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
                  <div style={{ display: "flex", gap: 4 }}>
                    <input
                      id="notch-quick-note"
                      name="notch-quick-note"
                      placeholder="Add note..."
                      value={quickNote}
                      onChange={(e) => setQuickNote(e.target.value)}
                      onKeyDown={async (e) => {
                        if (e.key === "Enter" && quickNote.trim()) {
                          await api.addNote(quickNote.trim());
                          setQuickNote("");
                          refresh();
                        }
                      }}
                      style={{
                        flex: 1,
                        height: 24,
                        borderRadius: 6,
                        border: "0.5px solid rgba(255,255,255,0.16)",
                        background: "rgba(255,255,255,0.08)",
                        color: "#f5f5f7",
                        padding: "0 8px",
                        fontSize: 11,
                        outline: "none",
                      }}
                    />
                    <button
                      type="button"
                      className="notch-btn"
                      style={{ height: 24, padding: "0 7px" }}
                      aria-label="Add quick note"
                      onClick={async () => {
                        if (!quickNote.trim()) return;
                        await api.addNote(quickNote.trim());
                        setQuickNote("");
                        refresh();
                      }}
                    >
                      <Plus size={11} />
                    </button>
                  </div>
                </div>
              </div>
            ) : (
              /* Tab 2: Live Drop File Shelf right inside the Notch */
              <div style={{ display: "flex", flexDirection: "column", gap: 8, flex: 1, minHeight: 0 }}>
                <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
                  <span style={{ fontSize: 10.5, color: "#a1a1a6", letterSpacing: "0.04em" }}>
                    DROP FILES ONTO NOTCH ({shelf.length} PARKED)
                  </span>
                  <div style={{ display: "flex", gap: 5 }}>
                    {shelf.length > 0 && (
                      <button
                        type="button"
                        className="notch-btn active-blue"
                        onClick={async () => {
                          const zipPath = await api.zipShelfItems().catch(() => null);
                          if (zipPath) api.revealFile(zipPath).catch(() => {});
                        }}
                      >
                        <Archive size={11} /> Zip All
                      </button>
                    )}
                    <button
                      type="button"
                      className="notch-btn"
                      onClick={async () => {
                        const picked = await api.pickFileDialog("Park file on Notch Shelf", [], false);
                        if (picked) {
                          await api.addShelfFile(picked).catch(() => {});
                          refresh();
                        }
                      }}
                    >
                      <Plus size={11} /> Add File
                    </button>
                  </div>
                </div>
                <div style={{ flex: 1, overflowY: "auto", display: "grid", gridTemplateColumns: "1fr 1fr", gap: 6 }}>
                  {shelf.length === 0 ? (
                    <div
                      style={{
                        gridColumn: "1 / -1",
                        border: "1px dashed rgba(255,255,255,0.2)",
                        borderRadius: 10,
                        display: "flex",
                        alignItems: "center",
                        justifyContent: "center",
                        fontSize: 11.5,
                        color: "#8e8e93",
                        padding: 18,
                      }}
                    >
                      Drag & drop files from Finder directly onto your MacBook notch to park them here.
                    </div>
                  ) : (
                    shelf.map((item) => (
                      <div
                        key={item.id}
                        style={{
                          display: "flex",
                          alignItems: "center",
                          justifyContent: "space-between",
                          gap: 6,
                          padding: "6px 8px",
                          borderRadius: 8,
                          background: "rgba(255,255,255,0.08)",
                          minWidth: 0,
                        }}
                      >
                        <div style={{ minWidth: 0, flex: 1 }}>
                          <div style={{ fontSize: 11, fontWeight: 550, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                            {item.name}
                          </div>
                          <div style={{ fontSize: 9.5, color: "#8e8e93" }} className="tabular">
                            {formatBytes(item.size_bytes)}
                          </div>
                        </div>
                        <button type="button" className="notch-btn" style={{ height: 22, padding: "0 6px" }} onClick={() => api.revealFile(item.path)}>
                          <FolderOpen size={10} />
                        </button>
                        <button
                          type="button"
                          className="notch-btn"
                          style={{ height: 22, padding: "0 6px" }}
                          onClick={async () => {
                            await api.removeShelfItem(item.id);
                            refresh();
                          }}
                        >
                          <Trash2 size={10} />
                        </button>
                      </div>
                    ))
                  )}
                </div>
              </div>
            )}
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
