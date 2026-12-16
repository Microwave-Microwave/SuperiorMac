import React, { useCallback, useEffect, useState } from "react";
import {
  Camera,
  Clipboard,
  Command,
  Cpu,
  FileCode2,
  LayoutGrid,
  Moon,
  PanelLeft,
  Search,
  Sun,
} from "lucide-react";
import { api, isTauriRuntime } from "./api";
import { CleanModeOverlay, CommandBarModal } from "./components/MacControls";
import { CaptureFilesPage } from "./pages/CaptureFilesPage";
import { ConfigMcpPage } from "./pages/ConfigMcpPage";
import { OverviewPage } from "./pages/OverviewPage";
import { ProductivityPage } from "./pages/ProductivityPage";
import { SystemPowerAiPage } from "./pages/SystemPowerAiPage";
import { WindowsInputPage } from "./pages/WindowsInputPage";
import type { BatteryStatus, ModuleStatus, NotchHubSnapshot, SystemSnapshot } from "./types";

type PageId = "overview" | "productivity" | "windows" | "capture" | "system" | "config";

const NAV_ITEMS: {
  id: PageId;
  label: string;
  section: string;
  color: string;
  icon: React.ReactNode;
}[] = [
  { id: "overview", label: "Overview", section: "General", color: "linear-gradient(180deg,#0A84FF,#0055D4)", icon: <LayoutGrid size={13} /> },
  { id: "productivity", label: "Notch, Clipboard & Shelf", section: "Tools", color: "linear-gradient(180deg,#FF9F0A,#D97706)", icon: <Clipboard size={13} /> },
  { id: "windows", label: "Windows & Keyboard", section: "Tools", color: "linear-gradient(180deg,#5E5CE6,#3F3CC9)", icon: <PanelLeft size={13} /> },
  { id: "capture", label: "Capture, Color & Files", section: "Tools", color: "linear-gradient(180deg,#30B0C7,#178299)", icon: <Camera size={13} /> },
  { id: "system", label: "System, Battery & AI", section: "Tools", color: "linear-gradient(180deg,#30D158,#1FA340)", icon: <Cpu size={13} /> },
  { id: "config", label: "Config & MCP Server", section: "Developer", color: "linear-gradient(180deg,#8E8E93,#636366)", icon: <FileCode2 size={13} /> },
];

export default function App() {
  const [page, setPage] = useState<PageId>("overview");
  const [theme, setTheme] = useState<"light" | "dark">(() =>
    window.matchMedia?.("(prefers-color-scheme: dark)").matches ? "dark" : "light"
  );
  const [sidebarFilter, setSidebarFilter] = useState("");
  const [modules, setModules] = useState<ModuleStatus[]>([]);
  const [system, setSystem] = useState<SystemSnapshot | null>(null);
  const [battery, setBattery] = useState<BatteryStatus | null>(null);
  const [notchHub, setNotchHub] = useState<NotchHubSnapshot | null>(null);
  const [cmdOpen, setCmdOpen] = useState(false);
  const [cleanMode, setCleanMode] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 2800);
  }, []);

  const refreshCore = useCallback(async () => {
    const [m, s, b, hub] = await Promise.all([
      api.listModules(),
      api.getSystemSnapshot(),
      api.getBatteryStatus(),
      api.getNotchHub(),
    ]);
    setModules(m);
    setSystem(s);
    setBattery(b);
    setNotchHub(hub);
  }, []);

  useEffect(() => {
    refreshCore();
    const id = setInterval(refreshCore, 4000);
    return () => clearInterval(id);
  }, [refreshCore]);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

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

  const handleToggleModule = async (id: string, enabled: boolean) => {
    const updated = await api.setModuleEnabled(id, enabled);
    setModules((prev) => prev.map((m) => (m.id === id ? updated : m)));
    showToast(`${updated.name} ${enabled ? "enabled" : "disabled"}`);
  };

  const activeNav = NAV_ITEMS.find((n) => n.id === page) ?? NAV_ITEMS[0];
  const enabledCount = modules.filter((m) => m.enabled).length;
  const filteredNav = NAV_ITEMS.filter(
    (n) => !sidebarFilter || n.label.toLowerCase().includes(sidebarFilter.toLowerCase())
  );

  return (
    <div className="mac-shell">
      <aside className="mac-sidebar">
        <div className="mac-sidebar-drag" data-tauri-drag-region>
          <span className="mac-badge" style={{ fontSize: 10 }}>
            {isTauriRuntime() ? "Native Rust" : "Preview"}
          </span>
        </div>

        <div className="mac-brand">
          <div className="mac-brand-mark">⌘</div>
          <div>
            <div className="mac-brand-title">SuperiorMac</div>
            <div className="mac-brand-sub">v0.1.0 · Open Source</div>
          </div>
        </div>

        <div className="mac-sidebar-search">
          <Search size={13} className="search-icon" />
          <input
            placeholder="Filter tools..."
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
                    <span className="mac-icon-squircle" style={{ background: item.color }}>
                      {item.icon}
                    </span>
                    <span style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                      {item.label}
                    </span>
                    {item.id === "overview" && (
                      <span className="mac-nav-count tabular">{enabledCount}/24</span>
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
        <header className="mac-toolbar" data-tauri-drag-region>
          <div className="mac-toolbar-title" data-tauri-drag-region>
            <span>{activeNav.label}</span>
          </div>

          <div className="mac-toolbar-actions">
            <button type="button" className="mac-btn" onClick={() => setCmdOpen(true)}>
              <Command size={12} /> Command Bar <kbd className="mac-kbd">⌘K</kbd>
            </button>
            <button
              type="button"
              className="mac-btn subtle"
              aria-label="Toggle theme"
              onClick={() => setTheme((t) => (t === "dark" ? "light" : "dark"))}
            >
              {theme === "dark" ? <Sun size={14} /> : <Moon size={14} />}
            </button>
          </div>
        </header>

        <div className="mac-content">
          {page === "overview" && (
            <OverviewPage
              modules={modules}
              system={system}
              battery={battery}
              notchHub={notchHub}
              onToggleModule={handleToggleModule}
              onOpenCommandBar={() => setCmdOpen(true)}
              onRefresh={refreshCore}
              onToast={showToast}
              onNavigate={(p) => setPage(p as PageId)}
            />
          )}
          {page === "productivity" && (
            <ProductivityPage onToast={showToast} onRefreshHub={refreshCore} />
          )}
          {page === "windows" && <WindowsInputPage onToast={showToast} />}
          {page === "capture" && <CaptureFilesPage onToast={showToast} />}
          {page === "system" && (
            <SystemPowerAiPage
              system={system}
              battery={battery}
              onRefresh={refreshCore}
              onOpenCleanMode={() => setCleanMode(true)}
              onToast={showToast}
            />
          )}
          {page === "config" && (
            <ConfigMcpPage onToast={showToast} onConfigSaved={refreshCore} />
          )}
        </div>
      </main>

      <CommandBarModal
        open={cmdOpen}
        onClose={() => setCmdOpen(false)}
        onToast={showToast}
        onRefresh={refreshCore}
      />
      <CleanModeOverlay open={cleanMode} onClose={() => setCleanMode(false)} />

      {toast && <div className="mac-toast">{toast}</div>}
    </div>
  );
}
