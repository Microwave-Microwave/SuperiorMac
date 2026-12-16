import React, { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  Archive,
  BatteryCharging,
  BatteryFull,
  Calculator,
  Clipboard,
  Command,
  Cpu,
  FileText,
  FolderOpen,
  Pause,
  Play,
  Plus,
  Search,
  Sparkles,
  Trash2,
  X,
} from "lucide-react";
import { api, formatBytes, isTauriRuntime } from "../api";
import type {
  BatteryStatus,
  CommandBarResult,
  NotchHubSnapshot,
  ShelfItem,
  SystemSnapshot,
} from "../types";

export function FloatingCommandBarApp() {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<CommandBarResult[]>([]);
  const [selected, setSelected] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    inputRef.current?.focus();
    api.getConfig().then((cfg) => {
      const mode = cfg.general.theme;
      const resolved =
        mode === "dark" || mode === "light"
          ? mode
          : window.matchMedia?.("(prefers-color-scheme: dark)").matches
            ? "dark"
            : "light";
      document.documentElement.setAttribute("data-theme", resolved);
    }).catch(() => {});
    const unlistenPromise = listen("command_bar:focus", () => {
      setQuery("");
      setSelected(0);
      setTimeout(() => inputRef.current?.focus(), 20);
    });
    return () => {
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, []);

  useEffect(() => {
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
  }, [query]);

  const close = () => {
    api.hideFloatingCommandBar().catch(() => {});
  };

  const execute = async (item: CommandBarResult) => {
    try {
      if (item.kind === "calc" || item.kind === "clipboard" || item.kind === "snippet") {
        await api.copyText(item.payload);
      } else if (item.kind === "app") {
        await api.launchApp(item.payload);
      } else if (item.kind === "action") {
        await api.runAction(item.payload);
      }
    } catch {
      // ignore
    }
    close();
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
    <div style={{ width: "100vw", height: "100vh", padding: 10, background: "transparent" }}>
      <div className="mac-command-bar" style={{ width: "100%", maxWidth: "100%" }}>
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
            id="floating-command-bar-input"
            name="floating-command-bar-input"
            ref={inputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Escape") close();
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
            placeholder="Search apps, actions, math, snippets, clipboard..."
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
        <div style={{ maxHeight: 340, overflowY: "auto", padding: 6 }}>
          {results.map((item, idx) => (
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
              <span>{kindIcon(item.kind)}</span>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ fontSize: 13, fontWeight: 500, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                  {item.title}
                </div>
                <div style={{ fontSize: 11, opacity: 0.78, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                  {item.subtitle}
                </div>
              </div>
              <span style={{ fontSize: 10, textTransform: "uppercase", opacity: 0.7 }}>{item.kind}</span>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}

export function WidgetDockOverlayApp() {
  const [sys, setSys] = useState<SystemSnapshot | null>(null);
  const [batt, setBatt] = useState<BatteryStatus | null>(null);
  const [hub, setHub] = useState<NotchHubSnapshot | null>(null);

  useEffect(() => {
    const load = async () => {
      setSys(await api.getSystemSnapshot().catch(() => null));
      setBatt(await api.getBatteryStatus().catch(() => null));
      setHub(await api.getNotchHub().catch(() => null));
    };
    load();
    const id = window.setInterval(load, 2500);
    return () => window.clearInterval(id);
  }, []);

  const np = hub?.now_playing ?? null;

  return (
    <div style={{ width: "100vw", height: "100vh", padding: 6, background: "transparent" }}>
      <div
        data-tauri-drag-region
        style={{
          height: "100%",
          borderRadius: 18,
          background: "rgba(24, 24, 28, 0.88)",
          backdropFilter: "blur(26px) saturate(180%)",
          color: "#f5f5f7",
          border: "0.5px solid rgba(255,255,255,0.16)",
          boxShadow: "0 14px 36px rgba(0,0,0,0.44), inset 0 0.5px 0 rgba(255,255,255,0.12)",
          padding: "0 14px",
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          gap: 12,
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 12, minWidth: 0 }} className="tabular">
          <div style={{ display: "flex", flexDirection: "column", gap: 3 }}>
            <div style={{ display: "flex", alignItems: "center", gap: 5, fontSize: 11.5, fontWeight: 600 }}>
              <Cpu size={13} color="#6ec1ff" />
              <span>CPU {sys?.cpu_usage_pct.toFixed(0) ?? 0}%</span>
            </div>
            <div style={{ width: 62, height: 3, borderRadius: 99, background: "rgba(255,255,255,0.15)", overflow: "hidden" }}>
              <div style={{ width: `${Math.min(100, sys?.cpu_usage_pct ?? 0)}%`, height: "100%", background: "#0a84ff" }} />
            </div>
          </div>

          <div style={{ display: "flex", flexDirection: "column", gap: 3 }}>
            <div style={{ fontSize: 11.5, color: "#d1d1d6", fontWeight: 550 }}>
              RAM {sys?.memory_used_gb.toFixed(1) ?? 0}G
            </div>
            <div style={{ width: 62, height: 3, borderRadius: 99, background: "rgba(255,255,255,0.15)", overflow: "hidden" }}>
              <div style={{ width: `${Math.min(100, sys?.memory_pct ?? 0)}%`, height: "100%", background: "#bf5af2" }} />
            </div>
          </div>

          <div style={{ display: "flex", alignItems: "center", gap: 4, fontSize: 11.5 }}>
            {batt?.is_charging ? <BatteryCharging size={13} color="#65e883" /> : <BatteryFull size={13} />}
            <span>{batt?.percent ?? 100}%</span>
          </div>

          {np && (
            <button
              type="button"
              className="notch-btn"
              style={{ maxWidth: 155, overflow: "hidden" }}
              onClick={() => api.mediaControl("play_pause")}
            >
              {np.is_playing ? <Pause size={11} /> : <Play size={11} />}
              <span style={{ overflow: "hidden", textOverflow: "ellipsis" }}>{np.title}</span>
            </button>
          )}
        </div>

        <div style={{ display: "flex", gap: 5, flexShrink: 0 }}>
          <button type="button" className="notch-btn" onClick={() => api.toggleFloatingCommandBar()}>
            ⌥Space
          </button>
          <button type="button" className="notch-btn" onClick={() => api.showMainWindow()}>
            App
          </button>
          <button
            type="button"
            className="notch-btn"
            aria-label="Hide Widget Dock"
            onClick={() => api.setWidgetDockVisible(false)}
          >
            <X size={12} />
          </button>
        </div>
      </div>
    </div>
  );
}

export function FileShelfOverlayApp() {
  const [items, setItems] = useState<ShelfItem[]>([]);
  const [dropActive, setDropActive] = useState(false);

  const load = async () => {
    setItems(await api.listShelfItems().catch(() => []));
  };

  useEffect(() => {
    load();
    const id = window.setInterval(load, 2500);
    return () => window.clearInterval(id);
  }, []);

  useEffect(() => {
    if (!isTauriRuntime()) return;
    let cancelled = false;
    const unlistenPromise = getCurrentWebview().onDragDropEvent(async (event) => {
      if (cancelled) return;
      if (event.payload.type === "over" || event.payload.type === "enter") {
        setDropActive(true);
      } else if (event.payload.type === "drop") {
        setDropActive(false);
        for (const p of event.payload.paths) {
          await api.addShelfFile(p).catch(() => {});
        }
        load();
      } else {
        setDropActive(false);
      }
    });
    return () => {
      cancelled = true;
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, []);

  return (
    <div style={{ width: "100vw", height: "100vh", padding: 6, background: "transparent" }}>
      <div
        style={{
          height: "100%",
          borderRadius: 16,
          background: "rgba(24, 24, 28, 0.92)",
          color: "#f5f5f7",
          border: dropActive ? "1.5px solid #0a84ff" : "0.5px solid rgba(255,255,255,0.16)",
          boxShadow: "0 14px 36px rgba(0,0,0,0.44)",
          display: "flex",
          flexDirection: "column",
          overflow: "hidden",
        }}
      >
        <div
          data-tauri-drag-region
          style={{
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            padding: "10px 12px",
            borderBottom: "0.5px solid rgba(255,255,255,0.12)",
          }}
        >
          <span style={{ fontSize: 12, fontWeight: 650 }}>File Shelf ({items.length})</span>
          <div style={{ display: "flex", gap: 4 }}>
            {items.length > 0 && (
              <button
                type="button"
                className="notch-btn active-blue"
                title="Zip all parked files to Desktop"
                onClick={async () => {
                  const zipPath = await api.zipShelfItems().catch(() => null);
                  if (zipPath) api.revealFile(zipPath).catch(() => {});
                }}
              >
                <Archive size={11} />
              </button>
            )}
            <button
              type="button"
              className="notch-btn"
              title="Add file"
              onClick={async () => {
                const picked = await api.pickFileDialog("Park file on File Shelf", [], false);
                if (picked) {
                  await api.addShelfFile(picked).catch(() => {});
                  load();
                }
              }}
            >
              <Plus size={11} />
            </button>
            <button type="button" className="notch-btn" onClick={() => api.setFileShelfVisible(false)}>
              <X size={11} />
            </button>
          </div>
        </div>
        <div style={{ flex: 1, overflowY: "auto", padding: 8, display: "flex", flexDirection: "column", gap: 6 }}>
          {items.length === 0 ? (
            <div style={{ padding: 20, textAlign: "center", fontSize: 11.5, color: "#a1a1a6", lineHeight: 1.5 }}>
              Drag & drop files from Finder right here, or click <strong>+</strong> to park files above your workspace.
            </div>
          ) : (
            items.map((item) => (
              <div
                key={item.id}
                style={{
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "space-between",
                  gap: 6,
                  padding: "7px 8px",
                  borderRadius: 8,
                  background: "rgba(255,255,255,0.08)",
                }}
              >
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div style={{ fontSize: 11.5, fontWeight: 550, whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                    {item.name}
                  </div>
                  <div style={{ fontSize: 10, color: "#a1a1a6" }} className="tabular">
                    {formatBytes(item.size_bytes)}
                  </div>
                </div>
                <button type="button" className="notch-btn" onClick={() => api.revealFile(item.path)}>
                  <FolderOpen size={11} />
                </button>
                <button
                  type="button"
                  className="notch-btn"
                  onClick={async () => {
                    await api.removeShelfItem(item.id);
                    load();
                  }}
                >
                  <Trash2 size={11} />
                </button>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}

export function DimmingShadeOverlayApp({ initialPct }: { initialPct: number }) {
  const [pct, setPct] = useState(initialPct);

  useEffect(() => {
    const unlistenPromise = listen<number>("dimming:update", (ev) => {
      setPct(ev.payload);
    });
    return () => {
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, []);

  return (
    <div
      style={{
        width: "100vw",
        height: "100vh",
        background: `rgba(0, 0, 0, ${(Math.min(80, Math.max(0, pct)) / 100).toFixed(2)})`,
        pointerEvents: "none",
      }}
    />
  );
}

export function CursorSpotlightOverlayApp({ initialRadius }: { initialRadius: number }) {
  const [pos, setPos] = useState<[number, number]>([735, 478]);
  const [radius, setRadius] = useState(initialRadius || 140);

  useEffect(() => {
    const u1 = listen<[number, number]>("spotlight:pos", (ev) => {
      if (Array.isArray(ev.payload) && ev.payload.length === 2) {
        setPos(ev.payload);
      }
    });
    const u2 = listen<number>("spotlight:radius", (ev) => {
      if (typeof ev.payload === "number" && ev.payload > 20) {
        setRadius(ev.payload);
      }
    });
    return () => {
      u1.then((fn) => fn()).catch(() => {});
      u2.then((fn) => fn()).catch(() => {});
    };
  }, []);

  const [x, y] = pos;
  const inner = Math.max(40, radius);

  return (
    <div
      style={{
        width: "100vw",
        height: "100vh",
        pointerEvents: "none",
        position: "relative",
        background: `radial-gradient(circle ${inner}px at ${x}px ${y}px, rgba(0,0,0,0) 0%, rgba(0,0,0,0) 76%, rgba(0,0,0,0.62) 100%)`,
      }}
    >
      <div
        style={{
          position: "absolute",
          left: x - inner,
          top: y - inner,
          width: inner * 2,
          height: inner * 2,
          borderRadius: "50%",
          border: "1.5px solid rgba(255, 255, 255, 0.32)",
          boxShadow: "0 0 24px rgba(10, 132, 255, 0.35)",
          pointerEvents: "none",
        }}
      />
    </div>
  );
}

export function FullscreenCleanModeApp() {
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        api.setCleanModeFullscreen(false).catch(() => {});
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <div
      style={{
        width: "100vw",
        height: "100vh",
        background: "#000000",
        color: "#f5f5f7",
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        gap: 14,
      }}
    >
      <Sparkles size={36} color="#0a84ff" />
      <div style={{ fontSize: 24, fontWeight: 650, letterSpacing: "-0.02em" }}>
        Keyboard & Display Clean Mode
      </div>
      <div style={{ fontSize: 13.5, color: "#8e8e93", maxWidth: 420, textAlign: "center" }}>
        Safe dark fullscreen wipe surface. Press Esc or click below when you’re done cleaning.
      </div>
      <button
        type="button"
        className="mac-btn primary"
        style={{ marginTop: 10 }}
        onClick={() => api.setCleanModeFullscreen(false)}
      >
        Exit Clean Mode (Esc)
      </button>
    </div>
  );
}
