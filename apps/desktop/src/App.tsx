import React, { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ArrowDownToLine, Command, Moon, RefreshCw, Search, Sun } from "lucide-react";
import { api, isTauriRuntime } from "./api";
import { CleanModeOverlay, CommandBarModal, MacSwitch } from "./components/MacControls";
import { MacToolIcon } from "./components/ToolIcons";
import { UpdateModal } from "./components/UpdateModal";
import { CaptureFilesPage } from "./pages/CaptureFilesPage";
import { ConfigMcpPage } from "./pages/ConfigMcpPage";
import { OverviewPage } from "./pages/OverviewPage";
import { ProductivityPage } from "./pages/ProductivityPage";
import { SystemPowerAiPage } from "./pages/SystemPowerAiPage";
import { WindowsInputPage } from "./pages/WindowsInputPage";
import type {
  BatteryStatus,
  ModuleStatus,
  NotchHubSnapshot,
  SuperiorMacConfig,
  SystemSnapshot,
  UpdateInfo,
} from "./types";

type PageId = "overview" | "productivity" | "windows" | "capture" | "system" | "config";

const NAV_ITEMS: {
  id: PageId;
  label: string;
  section: string;
  iconId: string;
}[] = [
  { id: "overview", label: "Explore All 30 Tools", section: "General", iconId: "widget_dock" },
  { id: "productivity", label: "Notch, Clipboard & Shelf", section: "Tools", iconId: "clipboard_history" },
  { id: "windows", label: "Windows, Input & Trackpad", section: "Tools", iconId: "window_manager" },
  { id: "capture", label: "Storage, Capture & Color", section: "Tools", iconId: "file_converter" },
  { id: "system", label: "Display, Sound, Battery & AI", section: "Tools", iconId: "battery_care" },
  { id: "config", label: "Config & MCP Server", section: "Developer", iconId: "config_mcp" },
];

const THEME_CACHE_KEY = "superiormac_theme_v1";

function resolveTheme(mode: "system" | "light" | "dark"): "light" | "dark" {
  if (mode === "dark" || mode === "light") return mode;
  return window.matchMedia?.("(prefers-color-scheme: dark)").matches ? "dark" : "light";
}

function applyThemeToDom(resolved: "light" | "dark") {
  document.documentElement.setAttribute("data-theme", resolved);
  document.documentElement.style.colorScheme = resolved;
}

export default function App() {
  const [page, setPage] = useState<PageId>("overview");
  const [theme, setTheme] = useState<"light" | "dark">(() => {
    try {
      const cached = localStorage.getItem(THEME_CACHE_KEY);
      if (cached === "dark" || cached === "light") return cached;
    } catch {
      // ignore
    }
    return resolveTheme("system");
  });
  const [sidebarFilter, setSidebarFilter] = useState("");
  const [config, setConfig] = useState<SuperiorMacConfig | null>(null);
  const [modules, setModules] = useState<ModuleStatus[]>([]);
  const [system, setSystem] = useState<SystemSnapshot | null>(null);
  const [battery, setBattery] = useState<BatteryStatus | null>(null);
  const [notchHub, setNotchHub] = useState<NotchHubSnapshot | null>(null);
  const [cmdOpen, setCmdOpen] = useState(false);
  const [cleanMode, setCleanMode] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [appVersion, setAppVersion] = useState("0.1.0");
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updateModalOpen, setUpdateModalOpen] = useState(false);
  const lastUpdateCheckRef = useRef<number>(0);
  const [highlightedModule, setHighlightedModule] = useState<{ id: string; nonce: number } | null>(
    null
  );

  const navigateToModule = useCallback((targetPage: string, moduleId?: string) => {
    setPage(targetPage as PageId);
    if (moduleId) {
      setHighlightedModule({ id: moduleId, nonce: Date.now() });
    } else {
      setHighlightedModule(null);
    }
  }, []);

  // Scroll smoothly to the relevant settings section and highlight it; dismiss on ANY click anywhere
  useEffect(() => {
    const clearHighlights = () => {
      document
        .querySelectorAll(".mac-focus-highlight")
        .forEach((el) => el.classList.remove("mac-focus-highlight"));
    };

    clearHighlights();
    if (!highlightedModule) return;

    let dismissListenerAttached = false;
    const dismiss = () => {
      clearHighlights();
      setHighlightedModule(null);
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") dismiss();
    };

    const scrollTimer = window.setTimeout(() => {
      const target = document.querySelector<HTMLElement>(
        `[data-module-anchor~="${CSS.escape(highlightedModule.id)}"]`
      );
      if (target) {
        target.scrollIntoView({ behavior: "smooth", block: "center" });
        target.classList.add("mac-focus-highlight");
      }
    }, 55);

    // Attach global click-to-dismiss after originating click settles
    const attachTimer = window.setTimeout(() => {
      dismissListenerAttached = true;
      window.addEventListener("pointerdown", dismiss, { capture: true });
      window.addEventListener("keydown", onKeyDown);
    }, 180);

    return () => {
      window.clearTimeout(scrollTimer);
      window.clearTimeout(attachTimer);
      if (dismissListenerAttached) {
        window.removeEventListener("pointerdown", dismiss, { capture: true });
        window.removeEventListener("keydown", onKeyDown);
      }
      clearHighlights();
    };
  }, [highlightedModule, page]);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 2800);
  }, []);

  // Load persisted config + modules once on mount (never overwritten by telemetry timer!)
  const loadConfigAndModules = useCallback(async () => {
    try {
      const [cfg, mods] = await Promise.all([api.getConfig(), api.listModules()]);
      setConfig(cfg);
      setModules(mods);
      const resolved = resolveTheme(cfg.general.theme);
      setTheme(resolved);
      applyThemeToDom(resolved);
      try {
        localStorage.setItem(THEME_CACHE_KEY, resolved);
      } catch {
        // ignore
      }
      await api.setWindowTheme(cfg.general.theme).catch(() => {});
    } catch (e) {
      showToast(`Failed to load settings: ${String(e)}`);
    }
  }, [showToast]);

  // Separate lightweight telemetry poller (runs async on Rust worker pool, never blocks UI or clobbers switches)
  const refreshTelemetry = useCallback(async () => {
    try {
      const [s, b, hub] = await Promise.all([
        api.getSystemSnapshot(),
        api.getBatteryStatus(),
        api.getNotchHub(),
      ]);
      setSystem(s);
      setBattery(b);
      setNotchHub(hub);
    } catch {
      // ignore transient telemetry errors
    }
  }, []);

  useEffect(() => {
    applyThemeToDom(theme);
  }, [theme]);

  const checkForUpdates = useCallback(
    async (silent: boolean) => {
      lastUpdateCheckRef.current = Date.now();
      setCheckingUpdates(true);
      try {
        const info = await api.checkForUpdates();
        setUpdateInfo(info);
        if (!silent) {
          if (info.update_available) {
            setUpdateModalOpen(true);
          } else {
            showToast(`SuperiorMac v${info.current_version} is up to date`);
          }
        }
      } catch (e) {
        if (!silent) showToast(`Update check failed: ${String(e)}`);
      } finally {
        setCheckingUpdates(false);
      }
    },
    [showToast]
  );

  useEffect(() => {
    api.getAppVersion().then(setAppVersion).catch(() => {});
    loadConfigAndModules();
    refreshTelemetry();
    const id = setInterval(refreshTelemetry, 5000);
    // Silent GitHub Releases check shortly after launch, then every 10 minutes
    const updTimer = window.setTimeout(() => {
      checkForUpdates(true);
    }, 2500);
    const updInterval = window.setInterval(() => {
      checkForUpdates(true);
    }, 10 * 60 * 1000);
    const onFocus = () => {
      if (Date.now() - lastUpdateCheckRef.current > 60_000) {
        checkForUpdates(true);
      }
    };
    window.addEventListener("focus", onFocus);
    return () => {
      clearInterval(id);
      window.clearTimeout(updTimer);
      window.clearInterval(updInterval);
      window.removeEventListener("focus", onFocus);
    };
  }, [loadConfigAndModules, refreshTelemetry, checkForUpdates]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCmdOpen((o) => !o);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Listen for global hotkey & menu bar events (e.g. ⌘⇧V -> Clipboard History, Tray -> Check Updates)
  useEffect(() => {
    if (!isTauriRuntime()) return;
    const unlistenNav = listen<[string, string]>("app:navigate", (ev) => {
      if (Array.isArray(ev.payload) && ev.payload.length === 2) {
        navigateToModule(ev.payload[0], ev.payload[1]);
      }
    });
    const unlistenUpd = listen("app:check-updates", () => {
      setUpdateModalOpen(true);
      checkForUpdates(true);
    });
    const unlistenMaster = listen<boolean>("app:master-changed", (ev) => {
      const enabled = Boolean(ev.payload);
      setConfig((prev) =>
        prev ? { ...prev, general: { ...prev.general, master_enabled: enabled } } : prev
      );
      showToast(enabled ? "SuperiorMac services resumed" : "SuperiorMac services paused");
    });
    return () => {
      unlistenNav.then((fn) => fn()).catch(() => {});
      unlistenUpd.then((fn) => fn()).catch(() => {});
      unlistenMaster.then((fn) => fn()).catch(() => {});
    };
  }, [navigateToModule, checkForUpdates, showToast]);

  const persistConfig = useCallback(
    async (updater: (prev: SuperiorMacConfig) => SuperiorMacConfig, toastMsg?: string) => {
      setConfig((prev) => {
        if (!prev) return prev;
        const next = updater(prev);
        api
          .updateConfig(next)
          .then((saved) => {
            setConfig(saved);
            if (toastMsg) showToast(toastMsg);
          })
          .catch((e) => showToast(`Save failed: ${String(e)}`));
        return next;
      });
    },
    [showToast]
  );

  const handleToggleTheme = useCallback(async () => {
    const next: "light" | "dark" = theme === "dark" ? "light" : "dark";
    setTheme(next);
    applyThemeToDom(next);
    try {
      localStorage.setItem(THEME_CACHE_KEY, next);
    } catch {
      // ignore
    }
    await api.setWindowTheme(next).catch(() => {});
    if (config) {
      const updated: SuperiorMacConfig = {
        ...config,
        general: { ...config.general, theme: next },
      };
      setConfig(updated);
      await api.updateConfig(updated).catch(() => {});
    }
    showToast(`Switched to ${next === "dark" ? "Dark" : "Light"} Mode (saved)`);
  }, [theme, config, showToast]);

  const masterEnabled = config?.general.master_enabled ?? true;

  const handleToggleMaster = useCallback(
    async (enabled: boolean) => {
      setConfig((prev) =>
        prev ? { ...prev, general: { ...prev.general, master_enabled: enabled } } : prev
      );
      try {
        const saved = await api.setMasterEnabled(enabled);
        setConfig(saved);
        showToast(
          enabled
            ? "SuperiorMac services active"
            : "SuperiorMac paused — overlays & hotkeys suspended"
        );
      } catch (e) {
        setConfig((prev) =>
          prev ? { ...prev, general: { ...prev.general, master_enabled: !enabled } } : prev
        );
        showToast(`Failed to toggle SuperiorMac: ${String(e)}`);
      }
    },
    [showToast]
  );

  const handleToggleModule = useCallback(
    async (id: string, enabled: boolean) => {
      // Optimistic immediate UI response
      setModules((prev) => prev.map((m) => (m.id === id ? { ...m, enabled } : m)));
      setConfig((prev) =>
        prev ? { ...prev, modules: { ...prev.modules, [id]: enabled } } : prev
      );
      try {
        const updated = await api.setModuleEnabled(id, enabled);
        setModules((prev) => prev.map((m) => (m.id === id ? updated : m)));
        showToast(`${updated.name} ${enabled ? "enabled" : "disabled"}`);
      } catch (e) {
        // Revert on error
        setModules((prev) => prev.map((m) => (m.id === id ? { ...m, enabled: !enabled } : m)));
        showToast(`Could not toggle module: ${String(e)}`);
      }
    },
    [showToast]
  );

  const handleEnterCleanMode = useCallback(() => {
    if (isTauriRuntime()) {
      api.setCleanModeFullscreen(true).catch(() => setCleanMode(true));
    } else {
      setCleanMode(true);
    }
  }, []);

  const activeNav = NAV_ITEMS.find((n) => n.id === page) ?? NAV_ITEMS[0];
  const enabledCount = modules.filter((m) => m.enabled).length;
  const filteredNav = NAV_ITEMS.filter(
    (n) => !sidebarFilter || n.label.toLowerCase().includes(sidebarFilter.toLowerCase())
  );

  return (
    <div className="mac-shell">
      <aside className="mac-sidebar">
        <div className="mac-sidebar-drag" data-tauri-drag-region />

        <div
          className="mac-brand"
          style={{ cursor: "pointer" }}
          title="Check for SuperiorMac updates"
          onClick={() => {
            setUpdateModalOpen(true);
            checkForUpdates(true);
          }}
        >
          <div className="mac-brand-mark">⌘</div>
          <div>
            <div className="mac-brand-title">SuperiorMac</div>
            <div className="mac-brand-sub">
              v{appVersion} · GPLv3
            </div>
          </div>
        </div>

        <div className={`mac-master-pill ${masterEnabled ? "active" : "paused"}`}>
          <div style={{ display: "flex", alignItems: "center", gap: 7, minWidth: 0 }}>
            <span
              className="mac-master-dot"
              style={{ background: masterEnabled ? "var(--mac-green)" : "var(--mac-orange)" }}
            />
            <div style={{ minWidth: 0 }}>
              <div style={{ fontSize: 12, fontWeight: 600, lineHeight: 1.2 }}>
                {masterEnabled ? "Service Active" : "Service Paused"}
              </div>
              <div
                style={{
                  fontSize: 10.5,
                  color: "var(--mac-text-secondary)",
                  lineHeight: 1.2,
                  marginTop: 1,
                }}
              >
                {masterEnabled ? "All enabled tools on" : "All tools suspended"}
              </div>
            </div>
          </div>
          <MacSwitch
            checked={masterEnabled}
            onChange={handleToggleMaster}
            ariaLabel="Toggle all SuperiorMac services"
          />
        </div>

        <div className="mac-sidebar-search">
          <Search size={13} className="search-icon" />
          <input
            id="sidebar-tool-filter"
            name="sidebar-tool-filter"
            placeholder="Filter pages..."
            value={sidebarFilter}
            onChange={(e) => setSidebarFilter(e.target.value)}
          />
        </div>

        <nav className="mac-sidebar-nav">
          {["General", "Tools", "Developer"].map((section) => {
            const items = filteredNav.filter((i) => i.section === section);
            if (items.length === 0) return null;
            return (
              <div key={section}>
                <div className="mac-nav-section">{section}</div>
                {items.map((item) => (
                  <button
                    key={item.id}
                    type="button"
                    className={`mac-nav-item ${page === item.id ? "active" : ""}`}
                    onClick={() => setPage(item.id)}
                  >
                    <MacToolIcon id={item.iconId} size={22} />
                    <span style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                      {item.label}
                    </span>
                    {item.id === "overview" && (
                      <span className="mac-nav-count tabular">
                        {enabledCount}/{modules.length || 30}
                      </span>
                    )}
                  </button>
                ))}
              </div>
            );
          })}
        </nav>

        <div
          style={{
            padding: "10px 8px 2px",
            borderTop: "1px solid var(--mac-border)",
            display: "flex",
            alignItems: "center",
            justifyContent: "space-between",
            fontSize: 11,
            color: "var(--mac-text-secondary)",
          }}
        >
          <span className="tabular">
            CPU {system?.cpu_usage_pct.toFixed(0) ?? 0}% · RAM {system?.memory_pct.toFixed(0) ?? 0}%
          </span>
          <span className="tabular">{battery?.percent ?? 100}%</span>
        </div>
      </aside>

      <main className="mac-main">
        {/* IMPORTANT: data-tauri-drag-region is ONLY on .mac-toolbar-drag so buttons ALWAYS receive clicks! */}
        <header className="mac-toolbar">
          <div className="mac-toolbar-drag" data-tauri-drag-region>
            <MacToolIcon id={activeNav.iconId} size={24} />
            <span className="mac-toolbar-title" data-tauri-drag-region>
              {activeNav.label}
            </span>
          </div>

          <div className="mac-toolbar-actions">
            {updateInfo?.update_available ? (
              <button
                type="button"
                className="mac-btn primary"
                onClick={() => setUpdateModalOpen(true)}
              >
                <ArrowDownToLine size={12} /> Update v{updateInfo.latest_version}
              </button>
            ) : (
              <button
                type="button"
                className="mac-btn"
                disabled={checkingUpdates}
                title="Check GitHub Releases for a new version (also checks automatically every 10 min)"
                onClick={() => checkForUpdates(false)}
              >
                <RefreshCw size={12} className={checkingUpdates ? "mac-spin" : undefined} />
                {checkingUpdates ? "Checking…" : "Check Updates"}
              </button>
            )}
            <button type="button" className="mac-btn" onClick={() => setCmdOpen(true)}>
              <Command size={12} /> Command Bar <kbd className="mac-kbd">⌘K</kbd>
            </button>
            <button
              type="button"
              className="mac-btn"
              aria-label="Toggle theme"
              onClick={handleToggleTheme}
            >
              {theme === "dark" ? <Sun size={13} /> : <Moon size={13} />}
              {theme === "dark" ? "Light" : "Dark"}
            </button>
          </div>
        </header>

        <div className="mac-content">
          {!masterEnabled && (
            <div className="mac-paused-banner">
              <div>
                <strong>SuperiorMac is paused.</strong> Overlays, hotkeys, sounds, and background
                watchers are suspended; your individual tool toggles are preserved.
              </div>
              <button
                type="button"
                className="mac-btn primary"
                onClick={() => handleToggleMaster(true)}
              >
                Resume
              </button>
            </div>
          )}
          {page === "overview" && (
            <OverviewPage
              modules={modules}
              system={system}
              battery={battery}
              notchHub={notchHub}
              theme={theme}
              onToggleTheme={handleToggleTheme}
              onToggleModule={handleToggleModule}
              onOpenCommandBar={() => setCmdOpen(true)}
              onOpenCleanMode={handleEnterCleanMode}
              onRefresh={refreshTelemetry}
              onToast={showToast}
              onNavigate={navigateToModule}
            />
          )}
          {page === "productivity" && (
            <ProductivityPage
              config={config}
              onUpdateConfig={persistConfig}
              onOpenCommandBar={() => setCmdOpen(true)}
              onToast={showToast}
              onRefreshHub={refreshTelemetry}
            />
          )}
          {page === "windows" && (
            <WindowsInputPage
              config={config}
              onUpdateConfig={persistConfig}
              onOpenCleanMode={handleEnterCleanMode}
              onToast={showToast}
            />
          )}
          {page === "capture" && <CaptureFilesPage onToast={showToast} />}
          {page === "system" && (
            <SystemPowerAiPage
              config={config}
              onUpdateConfig={persistConfig}
              theme={theme}
              onToggleTheme={handleToggleTheme}
              system={system}
              battery={battery}
              onRefresh={refreshTelemetry}
              onOpenCleanMode={handleEnterCleanMode}
              onToast={showToast}
            />
          )}
          {page === "config" && (
            <ConfigMcpPage
              appVersion={appVersion}
              updateInfo={updateInfo}
              checkingUpdates={checkingUpdates}
              onCheckUpdates={() => checkForUpdates(false)}
              onOpenUpdateModal={() => setUpdateModalOpen(true)}
              onToast={showToast}
              onConfigSaved={loadConfigAndModules}
            />
          )}
        </div>
      </main>

      <CommandBarModal
        open={cmdOpen}
        onClose={() => setCmdOpen(false)}
        onToast={showToast}
        onRefresh={refreshTelemetry}
      />
      <UpdateModal
        open={updateModalOpen}
        info={updateInfo}
        checking={checkingUpdates}
        onClose={() => setUpdateModalOpen(false)}
        onRecheck={() => checkForUpdates(false)}
        onToast={showToast}
      />
      <CleanModeOverlay open={cleanMode} onClose={() => setCleanMode(false)} />

      {toast && <div className="mac-toast">{toast}</div>}
    </div>
  );
}
