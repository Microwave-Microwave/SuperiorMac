import React, { useEffect, useState } from "react";
import {
  Check,
  Clipboard,
  Copy,
  FolderOpen,
  Pin,
  Plus,
  Search,
  ShieldCheck,
  Trash2,
} from "lucide-react";
import { api, formatBytes } from "../api";
import type { ClipboardEntry, QuickNote, ShelfItem, TextSnippet } from "../types";

export function ProductivityPage({
  onToast,
  onRefreshHub,
}: {
  onToast: (msg: string) => void;
  onRefreshHub: () => void;
}) {
  const [clips, setClips] = useState<ClipboardEntry[]>([]);
  const [clipQuery, setClipQuery] = useState("");
  const [snippets, setSnippets] = useState<TextSnippet[]>([]);
  const [kw, setKw] = useState("");
  const [title, setTitle] = useState("");
  const [body, setBody] = useState("");
  const [shelf, setShelf] = useState<ShelfItem[]>([]);
  const [shelfPath, setShelfPath] = useState("");
  const [notes, setNotes] = useState<QuickNote[]>([]);
  const [noteInput, setNoteInput] = useState("");

  const loadAll = async () => {
    setClips(await api.listClipboard(clipQuery || undefined));
    setSnippets(await api.listSnippets());
    setShelf(await api.listShelfItems());
    setNotes(await api.listNotes());
  };

  useEffect(() => {
    loadAll();
  }, [clipQuery]);

  return (
    <div className="mac-page-max">
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          Clipboard History (SQLite · Auto-Skips Password Managers & Concealed Types)
        </div>
        <div style={{ display: "flex", gap: 6 }}>
          <span className="mac-badge green">
            <ShieldCheck size={12} /> 1Password / Bitwarden / Keychain Excluded
          </span>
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

      <div className="mac-card">
        <div className="mac-row">
          <div style={{ position: "relative", flex: 1 }}>
            <Search
              size={14}
              color="var(--mac-text-tertiary)"
              style={{ position: "absolute", left: 10, top: "50%", transform: "translateY(-50%)" }}
            />
            <input
              className="mac-input"
              style={{ paddingLeft: 30 }}
              placeholder="Search clipboard history..."
              value={clipQuery}
              onChange={(e) => setClipQuery(e.target.value)}
            />
          </div>
          <button type="button" className="mac-btn" onClick={loadAll}>
            Sync Now
          </button>
        </div>

        <div style={{ maxHeight: 250, overflowY: "auto" }}>
          {clips.length === 0 ? (
            <div style={{ padding: 20, textAlign: "center", color: "var(--mac-text-tertiary)" }}>
              <Clipboard size={18} style={{ marginBottom: 4 }} />
              <div>Copy text anywhere on your Mac and it will appear here automatically.</div>
            </div>
          ) : (
            clips.map((c) => (
              <div key={c.id} className="mac-row" style={{ padding: "9px 16px" }}>
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div
                    className={c.content_type === "code" ? "mono" : ""}
                    style={{
                      fontSize: 12.5,
                      whiteSpace: "nowrap",
                      overflow: "hidden",
                      textOverflow: "ellipsis",
                    }}
                  >
                    {c.content}
                  </div>
                  <div style={{ display: "flex", alignItems: "center", gap: 6, marginTop: 3 }}>
                    <span className="mac-badge blue">{c.content_type}</span>
                    {c.source_app && (
                      <span style={{ fontSize: 11, color: "var(--mac-text-tertiary)" }}>{c.source_app}</span>
                    )}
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
                    className={`mac-btn subtle ${c.pinned ? "primary" : ""}`}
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
            ))
          )}
        </div>
      </div>

      <div className="mac-section-header">
        Text Snippets (Supports {"{{date}}"}, {"{{time}}"}, {"{{uuid}}"}, {"{{clipboard}}"})
      </div>
      <div className="mac-card">
        <div className="mac-card-pad" style={{ borderBottom: "1px solid var(--mac-border)" }}>
          <div style={{ display: "grid", gridTemplateColumns: "130px 180px 1fr auto", gap: 8 }}>
            <input className="mac-input mono" placeholder=";keyword" value={kw} onChange={(e) => setKw(e.target.value)} />
            <input className="mac-input" placeholder="Title" value={title} onChange={(e) => setTitle(e.target.value)} />
            <input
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
          <div className="mac-section-header" style={{ marginBottom: 8 }}>File Shelf (Temporary Parking Tray)</div>
          <div className="mac-card">
            <div className="mac-row">
              <input
                className="mac-input"
                placeholder="Paste file path to park (e.g. ~/Desktop/photo.png)"
                value={shelfPath}
                onChange={(e) => setShelfPath(e.target.value)}
              />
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
