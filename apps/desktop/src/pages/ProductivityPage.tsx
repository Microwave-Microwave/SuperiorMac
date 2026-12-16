import React, { useEffect, useState } from "react";
import {
  Archive,
  Check,
  Clipboard,
  Copy,
  FolderOpen,
  Pin,
  Play,
  Plus,
  Search,
  ShieldCheck,
  Trash2,
} from "lucide-react";
import { api, formatBytes } from "../api";
import { MacSegmented, MacSwitch } from "../components/MacControls";
import { MacToolIcon } from "../components/ToolIcons";
import type { ClipboardEntry, QuickNote, ShelfItem, SuperiorMacConfig, TextSnippet } from "../types";

function formatRelativeTime(iso: string): string {
  const diff = Math.max(0, Math.floor((Date.now() - new Date(iso).getTime()) / 1000));
  if (diff < 60) return "just now";
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
  return `${Math.floor(diff / 86400)}d ago`;
}

function recordShortcutFromKeyEvent(e: React.KeyboardEvent<HTMLInputElement>): string | null {
  if (["Meta", "Control", "Alt", "Shift"].includes(e.key)) return null;
  let out = "";
  if (e.ctrlKey) out += "⌃";
  if (e.altKey) out += "⌥";
  if (e.shiftKey) out += "⇧";
  if (e.metaKey) out += "⌘";
  if (!out) return null; // Require at least one modifier for a global app shortcut
  const code = e.code;
  let keyLabel = "";
  if (code.startsWith("Key")) keyLabel = code.slice(3).toUpperCase();
  else if (code.startsWith("Digit")) keyLabel = code.slice(5);
  else if (code === "Space") keyLabel = "Space";
  else if (code === "Enter") keyLabel = "Enter";
  else if (e.key.length === 1) keyLabel = e.key.toUpperCase();
  else return null;
  return `${out}${keyLabel}`;
}

export function ProductivityPage({
  config,
  onUpdateConfig,
  onOpenCommandBar,
  onToast,
  onRefreshHub,
}: {
  config: SuperiorMacConfig | null;
  onUpdateConfig: (updater: (prev: SuperiorMacConfig) => SuperiorMacConfig, toastMsg?: string) => void;
  onOpenCommandBar: () => void;
  onToast: (msg: string) => void;
  onRefreshHub: () => void;
}) {
  const [clips, setClips] = useState<ClipboardEntry[]>([]);
  const [clipQuery, setClipQuery] = useState("");
  const [clipFilter, setClipFilter] = useState<"all" | "pinned" | "code" | "url" | "color">("all");
  const [recordingKey, setRecordingKey] = useState(false);
  const [snippets, setSnippets] = useState<TextSnippet[]>([]);
  const [kw, setKw] = useState("");
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [shelf, setShelf] = useState<ShelfItem[]>([]);
  const [shelfPath, setShelfPath] = useState("");
  const [notes, setNotes] = useState<QuickNote[]>([]);
  const [noteInput, setNoteInput] = useState("");
  const [newAppName, setNewAppName] = useState("");
  const [newAppKey, setNewAppKey] = useState("");
  const [notchVisible, setNotchVisible] = useState(true);

  const loadAll = async () => {
    setClips(await api.listClipboard(clipQuery || undefined));
    setSnippets(await api.listSnippets());
    setShelf(await api.listShelfItems());
    setNotes(await api.listNotes());
    setNotchVisible(await api.isNotchVisible());
  };

  useEffect(() => {
    loadAll();
  }, [clipQuery]);

  return (
    <div className="mac-page-max">
      <div className="mac-section-header">Notch Hub, Widget Dock & Command Bar</div>
      <div className="mac-card" data-module-anchor="notch_hub">
        <div className="mac-row">
          <div style={{ display: "flex", alignItems: "center", gap: 11 }}>
            <MacToolIcon id="notch_hub" size={32} />
            <div>
              <div className="mac-row-label">Show Floating Notch Hub at Top of Screen</div>
              <div className="mac-row-sub">
                Anchors to your MacBook’s physical notch & stays visible across Alt-Tab / Spaces. Hover the top-center notch to smoothly expand Music, Timers, Quick Notes, Keep Awake & Shield.
              </div>
            </div>
          </div>
          <MacSwitch
            green
            checked={notchVisible}
            onChange={async (v) => {
              const next = await api.setNotchVisible(v);
              setNotchVisible(next);
              onToast(next ? "Floating Notch Hub shown at top-center of screen" : "Floating Notch Hub hidden");
            }}
          />
        </div>
        <div className="mac-row">
          <div>
            <div className="mac-row-label">Media Auto Pause</div>
            <div className="mac-row-sub">
              Automatically pauses Music or Spotify when a browser video starts, and resumes when it pauses.
            </div>
          </div>
          <MacSwitch
            checked={Boolean(config?.notch_hub.media_auto_pause)}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, notch_hub: { ...c.notch_hub, media_auto_pause: v } }),
                `Media Auto Pause ${v ? "enabled" : "disabled"}`
              )
            }
          />
        </div>
        <div className="mac-row">
          <div>
            <div className="mac-row-label">AI Agent Status & Done Cards in Notch</div>
            <div className="mac-row-sub">Surface Claude Code, Codex & Gemini session states in Notch Hub.</div>
          </div>
          <MacSwitch
            checked={Boolean(config?.notch_hub.show_ai_agent_alerts)}
            onChange={(v) =>
              onUpdateConfig(
                (c) => ({ ...c, notch_hub: { ...c.notch_hub, show_ai_agent_alerts: v } }),
                "Saved Notch Hub preference"
              )
            }
          />
        </div>
        <div className="mac-row" data-module-anchor="widget_dock">
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <MacToolIcon id="widget_dock" size={28} />
            <div>
              <div className="mac-row-label">Floating Widget Dock Overlay</div>
              <div className="mac-row-sub">Translucent live CPU, RAM & battery strip floating above the macOS Dock.</div>
            </div>
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <button
              type="button"
              className="mac-btn subtle"
              onClick={async () => {
                await api.setWidgetDockVisible(true);
                onToast("Shown Floating Widget Dock");
              }}
            >
              Show Dock
            </button>
            <MacSwitch
              checked={Boolean(config?.notch_hub.show_drop_shelf)}
              onChange={(v) => {
                api.setWidgetDockVisible(v).catch(() => {});
                onUpdateConfig(
                  (c) => ({ ...c, notch_hub: { ...c.notch_hub, show_drop_shelf: v } }),
                  `Widget Dock ${v ? "shown" : "hidden"}`
                );
              }}
            />
          </div>
        </div>
        <div className="mac-row" data-module-anchor="command_bar">
          <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
            <MacToolIcon id="command_bar" size={28} />
            <div>
              <div className="mac-row-label">Global Command Bar</div>
              <div className="mac-row-sub">
                Summon over any app with <kbd className="mac-kbd">⌥ Space</kbd> (or <kbd className="mac-kbd">⌘ K</kbd> inside SuperiorMac) to launch apps, run actions, evaluate math & search clipboard.
              </div>
            </div>
          </div>
          <button
            type="button"
            className="mac-btn primary"
            onClick={() => {
              api.toggleFloatingCommandBar().catch(() => onOpenCommandBar());
            }}
          >
            Open Command Bar
          </button>
        </div>
      </div>

      <div className="mac-row-header">
        <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
          <div className="mac-section-header" style={{ margin: 0 }}>Clipboard History</div>
          <kbd className="mac-kbd">⌘⇧V</kbd>
        </div>
        <MacSegmented
          value={clipFilter}
          onChange={setClipFilter}
          options={[
            { value: "all", label: "All" },
            { value: "pinned", label: "Pinned" },
            { value: "code", label: "Code" },
            { value: "url", label: "URLs" },
            { value: "color", label: "Colors" },
          ]}
        />
      </div>
      <div className="mac-card" data-module-anchor="clipboard_history">
        <div className="mac-row">
          <div style={{ position: "relative", flex: 1 }}>
            <Search
              size={14}
              color="var(--mac-text-tertiary)"
              style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)" }}
            />
            <input
              id="clipboard-search"
              name="clipboard-search"
              className="mac-input"
              style={{ paddingLeft: 30 }}
              placeholder="Search clipboard history..."
              value={clipQuery}
              onChange={(e) => setClipQuery(e.target.value)}
            />
          </div>
          <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
            <button type="button" className="mac-btn" onClick={loadAll}>
              Sync
            </button>
            <button
              type="button"
              className="mac-btn danger"
              onClick={async () => {
                const n = await api.clearClipboard(true);
                onToast(`Cleared ${n} unpinned items`);
                loadAll();
              }}
            >
              Clear Unpinned
            </button>
          </div>
        </div>
        <div
          style={{
            display: "flex",
            alignItems: "center",
            gap: 6,
            padding: "7px 16px",
            fontSize: 11.5,
            color: "var(--mac-text-secondary)",
            background: "var(--mac-recessed)",
            borderBottom: "1px solid var(--mac-border)",
          }}
        >
          <ShieldCheck size={13} color="var(--mac-green)" style={{ flexShrink: 0 }} />
          <span>Password managers (1Password, Bitwarden, KeePassXC, Apple Passwords) and concealed items are never recorded.</span>
        </div>

        <div style={{ maxHeight: 260, overflowY: "auto" }}>
          {(() => {
            const visibleClips = clips.filter((c) => {
              if (clipFilter === "pinned") return c.pinned;
              if (clipFilter === "code") return c.content_type === "code";
              if (clipFilter === "url") return c.content_type === "url";
              if (clipFilter === "color") return c.content_type === "color";
              return true;
            });
            if (visibleClips.length === 0) {
              return (
                <div style={{ padding: 20, textAlign: "center", color: "var(--mac-text-tertiary)" }}>
                  <Clipboard size={18} style={{ marginBottom: 4 }} />
                  <div>
                    {clips.length === 0
                      ? "Copy text anywhere on your Mac and it will appear here automatically."
                      : "No clipboard items match this filter."}
                  </div>
                </div>
              );
            }
            return visibleClips.map((c) => (
              <div key={c.id} className="mac-row" style={{ padding: "9px 16px" }}>
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 7 }}>
                    {c.content_type === "color" && (
                      <span
                        style={{
                          width: 13,
                          height: 13,
                          borderRadius: 4,
                          background: c.content.trim(),
                          border: "0.5px solid var(--mac-border-strong)",
                          flexShrink: 0,
                        }}
                      />
                    )}
                    <div
                      className={c.content_type === "code" || c.content_type === "color" ? "mono" : ""}
                      style={{
                        fontSize: 12.5,
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                      }}
                    >
                      {c.content}
                    </div>
                  </div>
                  <div style={{ display: "flex", alignItems: "center", gap: 6, marginTop: 3 }}>
                    <span className="mac-badge blue">{c.content_type}</span>
                    {c.source_app && (
                      <span style={{ fontSize: 11, color: "var(--mac-text-tertiary)" }}>{c.source_app}</span>
                    )}
                    <span style={{ fontSize: 10.5, color: "var(--mac-text-tertiary)" }}>
                      · {formatRelativeTime(c.created_at)}
                    </span>
                  </div>
                </div>
                <div style={{ display: "flex", gap: 5 }}>
                  <button
                    type="button"
                    className="mac-btn subtle"
                    onClick={async () => {
                      await api.copyText(c.content);
                      onToast("Copied back to clipboard");
                    }}
                  >
                    <Copy size={12} /> Copy
                  </button>
                  <button
                    type="button"
                    className={c.pinned ? "mac-btn primary" : "mac-btn subtle"}
                    onClick={async () => {
                      await api.toggleClipboardPin(c.id);
                      loadAll();
                    }}
                  >
                    <Pin size={12} />
                  </button>
                  <button
                    type="button"
                    className="mac-btn subtle"
                    onClick={async () => {
                      await api.deleteClipboard(c.id);
                      loadAll();
                    }}
                  >
                    <Trash2 size={12} />
                  </button>
                </div>
              </div>
            ));
          })()}
        </div>
      </div>

      <div className="mac-section-header">App Shortcuts (Live System-Wide App Launcher Bindings)</div>
      <div className="mac-card" data-module-anchor="app_shortcuts">
        <div className="mac-row">
          <div style={{ display: "flex", gap: 8, flex: 1 }}>
            <input
              id="app-shortcut-name"
              name="app-shortcut-name"
              className="mac-input"
              placeholder="App name (e.g. Safari, Slack, Xcode)"
              value={newAppName}
              onChange={(e) => setNewAppName(e.target.value)}
            />
            <input
              id="app-shortcut-key"
              name="app-shortcut-key"
              className="mac-input mono"
              style={{
                width: 175,
                borderColor: recordingKey ? "var(--mac-blue)" : undefined,
                boxShadow: recordingKey ? "0 0 0 3px var(--mac-blue-soft)" : undefined,
                textAlign: "center",
              }}
              placeholder={recordingKey ? "Press shortcut..." : "Click & press keys"}
              value={newAppKey}
              readOnly
              onFocus={() => setRecordingKey(true)}
              onBlur={() => setRecordingKey(false)}
              onKeyDown={(e) => {
                e.preventDefault();
                if (e.key === "Escape") {
                  setRecordingKey(false);
                  (e.target as HTMLInputElement).blur();
                  return;
                }
                if (e.key === "Backspace") {
                  setNewAppKey("");
                  return;
                }
                const rec = recordShortcutFromKeyEvent(e);
                if (rec) {
                  setNewAppKey(rec);
                  setRecordingKey(false);
                  (e.target as HTMLInputElement).blur();
                }
              }}
            />
          </div>
          <button
            type="button"
            className="mac-btn primary"
            onClick={() => {
              if (!newAppName.trim() || !newAppKey.trim()) return;
              const appName = newAppName.trim();
              const shortcut = newAppKey.trim();
              onUpdateConfig(
                (c) => ({
                  ...c,
                  app_shortcuts: [...c.app_shortcuts, { app_name: appName, shortcut }],
                }),
                `Bound ${shortcut} → ${appName}`
              );
              setNewAppName("");
              setNewAppKey("");
            }}
          >
            <Plus size={13} /> Add Shortcut
          </button>
        </div>

        {(config?.app_shortcuts ?? []).map((b, idx) => (
          <div key={`${b.app_name}-${idx}`} className="mac-row">
            <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
              <MacToolIcon id="app_shortcuts" size={26} />
              <span className="mac-row-label">{b.app_name}</span>
              <kbd className="mac-kbd">{b.shortcut}</kbd>
            </div>
            <div style={{ display: "flex", gap: 6 }}>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={async () => {
                  try {
                    await api.launchApp(b.app_name);
                    onToast(`Switched to ${b.app_name}`);
                  } catch (e) {
                    onToast(String(e));
                  }
                }}
              >
                <Play size={11} /> Launch
              </button>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={() =>
                  onUpdateConfig(
                    (c) => ({
                      ...c,
                      app_shortcuts: c.app_shortcuts.filter((_, i) => i !== idx),
                    }),
                    `Removed ${b.app_name} shortcut`
                  )
                }
              >
                <Trash2 size={12} />
              </button>
            </div>
          </div>
        ))}
      </div>

      <div className="mac-section-header">
        Text Snippets (Auto-Expands Globally as You Type · {"{{date}}"}, {"{{time}}"}, {"{{uuid}}"}, {"{{clipboard}}"})
      </div>
      <div className="mac-card" data-module-anchor="text_snippets">
        <div className="mac-card-pad" style={{ borderBottom: "1px solid var(--mac-border)" }}>
          <div style={{ display: "grid", gridTemplateColumns: "120px 160px 1fr auto", gap: 8 }}>
            <input id="snippet-keyword" name="snippet-keyword" className="mac-input mono" placeholder=";keyword" value={kw} onChange={(e) => setKw(e.target.value)} />
            <input id="snippet-title" name="snippet-title" className="mac-input" placeholder="Title" value={title} onChange={(e) => setTitle(e.target.value)} />
            <input
              id="snippet-body"
              name="snippet-body"
              className="mac-input"
              placeholder="Body e.g. Shipped on {{date}} ({{uuid}})"
              value={body}
              onChange={(e) => setBody(e.target.value)}
            />
            <button
              type="button"
              className="mac-btn primary"
              onClick={async () => {
                if (!kw.trim() || !body.trim()) return;
                await api.upsertSnippet(null, kw.trim(), title.trim() || kw.trim(), body, "General");
                setKw("");
                setTitle("");
                setBody("");
                onToast("Saved snippet");
                loadAll();
              }}
            >
              <Plus size={13} /> Save
            </button>
          </div>
        </div>

        {snippets.map((s) => (
          <div key={s.id} className="mac-row">
            <div style={{ minWidth: 0, flex: 1 }}>
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <kbd className="mac-kbd mono">{s.keyword}</kbd>
                <span className="mac-row-label">{s.title}</span>
                <span className="mac-badge">{s.folder}</span>
              </div>
              <div className="mac-row-sub mono" style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                {s.body}
              </div>
            </div>
            <div style={{ display: "flex", gap: 6 }}>
              <button
                type="button"
                className="mac-btn"
                onClick={async () => {
                  const expanded = await api.expandSnippet(s.id, s.body);
                  onToast(`Expanded & copied: ${expanded.slice(0, 46)}`);
                  loadAll();
                }}
              >
                <Copy size={12} /> Expand & Copy
              </button>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={async () => {
                  await api.deleteSnippet(s.id);
                  loadAll();
                }}
              >
                <Trash2 size={12} />
              </button>
            </div>
          </div>
        ))}
      </div>

      <div className="mac-grid-2">
        <div>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", marginBottom: 8 }}>
            <div className="mac-section-header" style={{ margin: 0 }}>File Shelf (Temporary Parking Tray)</div>
            <div style={{ display: "flex", gap: 6 }}>
              {shelf.length > 0 && (
                <button
                  type="button"
                  className="mac-btn subtle"
                  onClick={async () => {
                    try {
                      const zipPath = await api.zipShelfItems();
                      onToast(`Zipped ${shelf.length} files → Desktop`);
                      api.revealFile(zipPath).catch(() => {});
                    } catch (e) {
                      onToast(String(e));
                    }
                  }}
                >
                  <Archive size={12} /> Zip All
                </button>
              )}
              <button
                type="button"
                className="mac-btn subtle"
                onClick={async () => {
                  await api.setFileShelfVisible(true);
                  onToast("Shown Floating File Shelf overlay");
                }}
              >
                Float Shelf
              </button>
            </div>
          </div>
          <div className="mac-card" data-module-anchor="file_shelf">
            <div className="mac-row">
              <input
                id="file-shelf-path"
                name="file-shelf-path"
                className="mac-input"
                placeholder="Paste path or click Browse..."
                value={shelfPath}
                onChange={(e) => setShelfPath(e.target.value)}
              />
              <button
                type="button"
                className="mac-btn"
                onClick={async () => {
                  const picked = await api.pickFileDialog("Choose file to park on File Shelf", [], false);
                  if (picked) {
                    setShelfPath(picked);
                  }
                }}
              >
                <FolderOpen size={12} /> Browse
              </button>
              <button
                type="button"
                className="mac-btn primary"
                onClick={async () => {
                  if (!shelfPath.trim()) return;
                  try {
                    await api.addShelfFile(shelfPath.trim());
                    setShelfPath("");
                    onToast("Parked file on Shelf");
                    loadAll();
                    onRefreshHub();
                  } catch (e) {
                    onToast(String(e));
                  }
                }}
              >
                Park
              </button>
            </div>
            {shelf.length === 0 ? (
              <div style={{ padding: 18, textAlign: "center", color: "var(--mac-text-tertiary)", fontSize: 12 }}>
                No parked files yet. Originals are never modified or deleted.
              </div>
            ) : (
              shelf.map((item) => (
                <div key={item.id} className="mac-row">
                  <div style={{ minWidth: 0, flex: 1 }}>
                    <div className="mac-row-label">{item.name}</div>
                    <div className="mac-row-sub tabular">{formatBytes(item.size_bytes)}</div>
                  </div>
                  <div style={{ display: "flex", gap: 5 }}>
                    <button type="button" className="mac-btn subtle" onClick={() => api.revealFile(item.path)}>
                      <FolderOpen size={12} />
                    </button>
                    <button
                      type="button"
                      className="mac-btn subtle"
                      onClick={async () => {
                        await api.removeShelfItem(item.id);
                        loadAll();
                        onRefreshHub();
                      }}
                    >
                      <Trash2 size={12} />
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>
        </div>

        <div>
          <div className="mac-section-header" style={{ marginBottom: 8 }}>Notch Hub & Widget Dock Notes</div>
          <div className="mac-card">
            <div className="mac-row">
              <input
                id="quick-note-input"
                name="quick-note-input"
                className="mac-input"
                placeholder="Add a quick note or to-do..."
                value={noteInput}
                onChange={(e) => setNoteInput(e.target.value)}
                onKeyDown={async (e) => {
                  if (e.key === "Enter" && noteInput.trim()) {
                    await api.addNote(noteInput.trim());
                    setNoteInput("");
                    loadAll();
                    onRefreshHub();
                  }
                }}
              />
              <button
                type="button"
                className="mac-btn primary"
                onClick={async () => {
                  if (!noteInput.trim()) return;
                  await api.addNote(noteInput.trim());
                  setNoteInput("");
                  loadAll();
                  onRefreshHub();
                }}
              >
                Add
              </button>
            </div>
            {notes.map((n) => (
              <div key={n.id} className="mac-row">
                <button
                  type="button"
                  onClick={async () => {
                    await api.toggleNote(n.id);
                    loadAll();
                    onRefreshHub();
                  }}
                  style={{
                    display: "flex",
                    alignItems: "center",
                    gap: 8,
                    border: "none",
                    background: "transparent",
                    color: "var(--mac-text)",
                    cursor: "pointer",
                    textAlign: "left",
                    flex: 1,
                  }}
                >
                  <span
                    style={{
                      width: 16,
                      height: 16,
                      borderRadius: "50%",
                      border: `1.5px solid ${n.completed ? "var(--mac-green)" : "var(--mac-border-strong)"}`,
                      background: n.completed ? "var(--mac-green)" : "transparent",
                      display: "inline-flex",
                      alignItems: "center",
                      justifyContent: "center",
                      color: "#fff",
                      flexShrink: 0,
                    }}
                  >
                    {n.completed && <Check size={10} />}
                  </span>
                  <span style={{ textDecoration: n.completed ? "line-through" : "none", opacity: n.completed ? 0.55 : 1 }}>
                    {n.content}
                  </span>
                </button>
                <button
                  type="button"
                  className="mac-btn subtle"
                  onClick={async () => {
                    await api.deleteNote(n.id);
                    loadAll();
                    onRefreshHub();
                  }}
                >
                  <Trash2 size={12} />
                </button>
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
