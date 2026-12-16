use anyhow::Result;
use chrono::Utc;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: String,
    pub content: String,
    pub content_type: String, // "text" | "url" | "code" | "color"
    pub source_app: Option<String>,
    pub pinned: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextSnippet {
    pub id: String,
    pub keyword: String,
    pub title: String,
    pub body: String,
    pub folder: String,
    pub use_count: i64,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelfItem {
    pub id: String,
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub is_managed_copy: bool,
    pub added_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorEntry {
    pub id: String,
    pub hex: String,
    pub rgb: String,
    pub hsl: String,
    pub oklch: String,
    pub label: Option<String>,
    pub picked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickNote {
    pub id: String,
    pub content: String,
    pub completed: bool,
    pub updated_at: String,
}

pub struct Storage {
    conn: Mutex<Connection>,
}

impl Storage {
    pub fn default_db_path() -> PathBuf {
        sm_config::SuperiorMacConfig::data_dir().join("superiormac.db")
    }

    pub fn open_default() -> Result<Self> {
        let path = Self::default_db_path();
        Self::open(&path)
    }

    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        let storage = Self {
            conn: Mutex::new(conn),
        };
        storage.migrate()?;
        Ok(storage)
    }

    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let storage = Self {
            conn: Mutex::new(conn),
        };
        storage.migrate()?;
        Ok(storage)
    }

    fn migrate(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS clipboard_history (
                id TEXT PRIMARY KEY,
                content TEXT NOT NULL,
                content_type TEXT NOT NULL DEFAULT 'text',
                source_app TEXT,
                pinned INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_clipboard_created ON clipboard_history(created_at DESC);

            CREATE TABLE IF NOT EXISTS text_snippets (
                id TEXT PRIMARY KEY,
                keyword TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                folder TEXT NOT NULL DEFAULT 'General',
                use_count INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS file_shelf (
                id TEXT PRIMARY KEY,
                path TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                size_bytes INTEGER NOT NULL DEFAULT 0,
                is_managed_copy INTEGER NOT NULL DEFAULT 0,
                added_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS color_history (
                id TEXT PRIMARY KEY,
                hex TEXT NOT NULL,
                rgb TEXT NOT NULL,
                hsl TEXT NOT NULL,
                oklch TEXT NOT NULL,
                label TEXT,
                picked_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS quick_notes (
                id TEXT PRIMARY KEY,
                content TEXT NOT NULL,
                completed INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT NOT NULL
            );
            "#,
        )?;
        Ok(())
    }

    // --- Clipboard ---

    pub fn add_clipboard(
        &self,
        content: &str,
        content_type: &str,
        source_app: Option<&str>,
        max_items: usize,
    ) -> Result<ClipboardEntry> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();

        // Deduplicate: if exact content already exists, bump timestamp instead of duplicating
        if let Ok(existing_id) = conn.query_row(
            "SELECT id FROM clipboard_history WHERE content = ?1 LIMIT 1",
            params![content],
            |row| row.get::<_, String>(0),
        ) {
            conn.execute(
                "UPDATE clipboard_history SET created_at = ?1, source_app = COALESCE(?2, source_app) WHERE id = ?3",
                params![now, source_app, existing_id],
            )?;
            let pinned: bool = conn
                .query_row(
                    "SELECT pinned FROM clipboard_history WHERE id = ?1",
                    params![existing_id],
                    |row| Ok(row.get::<_, i64>(0)? != 0),
                )
                .unwrap_or(false);
            return Ok(ClipboardEntry {
                id: existing_id,
                content: content.to_string(),
                content_type: content_type.to_string(),
                source_app: source_app.map(str::to_string),
                pinned,
                created_at: now,
            });
        }

        let entry = ClipboardEntry {
            id: Uuid::new_v4().to_string(),
            content: content.to_string(),
            content_type: content_type.to_string(),
            source_app: source_app.map(str::to_string),
            pinned: false,
            created_at: now,
        };
        conn.execute(
            "INSERT INTO clipboard_history (id, content, content_type, source_app, pinned, created_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5)",
            params![
                entry.id,
                entry.content,
                entry.content_type,
                entry.source_app,
                entry.created_at
            ],
        )?;

        // Prune unpinned entries beyond max_items
        conn.execute(
            "DELETE FROM clipboard_history WHERE pinned = 0 AND id NOT IN (
                SELECT id FROM clipboard_history WHERE pinned = 0 ORDER BY created_at DESC LIMIT ?1
            )",
            params![max_items as i64],
        )?;

        Ok(entry)
    }

    pub fn list_clipboard(&self, query: Option<&str>, limit: usize) -> Result<Vec<ClipboardEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut out = Vec::new();
        if let Some(q) = query.filter(|s| !s.trim().is_empty()) {
            let pattern = format!("%{}%", q.trim());
            let mut stmt = conn.prepare(
                "SELECT id, content, content_type, source_app, pinned, created_at
                 FROM clipboard_history
                 WHERE content LIKE ?1 OR COALESCE(source_app, '') LIKE ?1
                 ORDER BY pinned DESC, created_at DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![pattern, limit as i64], |r| {
                Ok(ClipboardEntry {
                    id: r.get(0)?,
                    content: r.get(1)?,
                    content_type: r.get(2)?,
                    source_app: r.get(3)?,
                    pinned: r.get::<_, i64>(4)? != 0,
                    created_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, content, content_type, source_app, pinned, created_at
                 FROM clipboard_history
                 ORDER BY pinned DESC, created_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit as i64], |r| {
                Ok(ClipboardEntry {
                    id: r.get(0)?,
                    content: r.get(1)?,
                    content_type: r.get(2)?,
                    source_app: r.get(3)?,
                    pinned: r.get::<_, i64>(4)? != 0,
                    created_at: r.get(5)?,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn toggle_clipboard_pin(&self, id: &str) -> Result<bool> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE clipboard_history SET pinned = CASE WHEN pinned = 0 THEN 1 ELSE 0 END WHERE id = ?1",
            params![id],
        )?;
        let pinned: i64 = conn.query_row(
            "SELECT pinned FROM clipboard_history WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )?;
        Ok(pinned != 0)
    }

    pub fn delete_clipboard(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM clipboard_history WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_clipboard(&self, keep_pinned: bool) -> Result<usize> {
        let conn = self.conn.lock().unwrap();
        let n = if keep_pinned {
            conn.execute("DELETE FROM clipboard_history WHERE pinned = 0", [])?
        } else {
            conn.execute("DELETE FROM clipboard_history", [])?
        };
        Ok(n)
    }

    // --- Text Snippets ---

    pub fn upsert_snippet(
        &self,
        id: Option<&str>,
        keyword: &str,
        title: &str,
        body: &str,
        folder: &str,
    ) -> Result<TextSnippet> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        let final_id = id
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        conn.execute(
            "INSERT INTO text_snippets (id, keyword, title, body, folder, use_count, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)
             ON CONFLICT(id) DO UPDATE SET keyword=excluded.keyword, title=excluded.title, body=excluded.body, folder=excluded.folder, updated_at=excluded.updated_at",
            params![final_id, keyword, title, body, folder, now],
        )?;
        Ok(TextSnippet {
            id: final_id,
            keyword: keyword.to_string(),
            title: title.to_string(),
            body: body.to_string(),
            folder: folder.to_string(),
            use_count: 0,
            updated_at: now,
        })
    }

    pub fn list_snippets(&self) -> Result<Vec<TextSnippet>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, keyword, title, body, folder, use_count, updated_at
             FROM text_snippets ORDER BY use_count DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(TextSnippet {
                id: r.get(0)?,
                keyword: r.get(1)?,
                title: r.get(2)?,
                body: r.get(3)?,
                folder: r.get(4)?,
                use_count: r.get(5)?,
                updated_at: r.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn increment_snippet_use(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE text_snippets SET use_count = use_count + 1 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    pub fn delete_snippet(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM text_snippets WHERE id = ?1", params![id])?;
        Ok(())
    }

    // --- File Shelf ---

    pub fn add_shelf_item(
        &self,
        path: &str,
        name: &str,
        size_bytes: u64,
        is_managed_copy: bool,
    ) -> Result<ShelfItem> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO file_shelf (id, path, name, size_bytes, is_managed_copy, added_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(path) DO UPDATE SET name=excluded.name, size_bytes=excluded.size_bytes, added_at=excluded.added_at",
            params![id, path, name, size_bytes as i64, is_managed_copy as i64, now],
        )?;
        Ok(ShelfItem {
            id,
            path: path.to_string(),
            name: name.to_string(),
            size_bytes,
            is_managed_copy,
            added_at: now,
        })
    }

    pub fn list_shelf_items(&self) -> Result<Vec<ShelfItem>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, path, name, size_bytes, is_managed_copy, added_at
             FROM file_shelf ORDER BY added_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(ShelfItem {
                id: r.get(0)?,
                path: r.get(1)?,
                name: r.get(2)?,
                size_bytes: r.get::<_, i64>(3)? as u64,
                is_managed_copy: r.get::<_, i64>(4)? != 0,
                added_at: r.get(5)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn remove_shelf_item(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM file_shelf WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn clear_shelf(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM file_shelf", [])?;
        Ok(())
    }

    // --- Color History ---

    pub fn add_color(&self, hex: &str, rgb: &str, hsl: &str, oklch: &str, label: Option<&str>) -> Result<ColorEntry> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        let entry = ColorEntry {
            id: Uuid::new_v4().to_string(),
            hex: hex.to_string(),
            rgb: rgb.to_string(),
            hsl: hsl.to_string(),
            oklch: oklch.to_string(),
            label: label.map(str::to_string),
            picked_at: now,
        };
        conn.execute(
            "INSERT INTO color_history (id, hex, rgb, hsl, oklch, label, picked_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![entry.id, entry.hex, entry.rgb, entry.hsl, entry.oklch, entry.label, entry.picked_at],
        )?;
        Ok(entry)
    }

    pub fn list_colors(&self, limit: usize) -> Result<Vec<ColorEntry>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, hex, rgb, hsl, oklch, label, picked_at
             FROM color_history ORDER BY picked_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(ColorEntry {
                id: r.get(0)?,
                hex: r.get(1)?,
                rgb: r.get(2)?,
                hsl: r.get(3)?,
                oklch: r.get(4)?,
                label: r.get(5)?,
                picked_at: r.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // --- Quick Notes (Notch Hub / Widget Dock) ---

    pub fn add_note(&self, content: &str) -> Result<QuickNote> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();
        let note = QuickNote {
            id: Uuid::new_v4().to_string(),
            content: content.to_string(),
            completed: false,
            updated_at: now,
        };
        conn.execute(
            "INSERT INTO quick_notes (id, content, completed, updated_at) VALUES (?1, ?2, 0, ?3)",
            params![note.id, note.content, note.updated_at],
        )?;
        Ok(note)
    }

    pub fn list_notes(&self) -> Result<Vec<QuickNote>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, content, completed, updated_at FROM quick_notes ORDER BY completed ASC, updated_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(QuickNote {
                id: r.get(0)?,
                content: r.get(1)?,
                completed: r.get::<_, i64>(2)? != 0,
                updated_at: r.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn toggle_note(&self, id: &str) -> Result<bool> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE quick_notes SET completed = CASE WHEN completed = 0 THEN 1 ELSE 0 END WHERE id = ?1",
            params![id],
        )?;
        let done: i64 = conn.query_row(
            "SELECT completed FROM quick_notes WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )?;
        Ok(done != 0)
    }

    pub fn delete_note(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM quick_notes WHERE id = ?1", params![id])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_dedup_pin_and_clear() {
        let db = Storage::open_in_memory().unwrap();
        let a = db.add_clipboard("hello world", "text", Some("Terminal"), 10).unwrap();
        let _b = db.add_clipboard("https://rust-lang.org", "url", Some("Safari"), 10).unwrap();
        let _a2 = db.add_clipboard("hello world", "text", Some("Terminal"), 10).unwrap();
        assert_eq!(db.list_clipboard(None, 50).unwrap().len(), 2);

        assert!(db.toggle_clipboard_pin(&a.id).unwrap());
        let removed = db.clear_clipboard(true).unwrap();
        assert_eq!(removed, 1);
        assert_eq!(db.list_clipboard(None, 50).unwrap().len(), 1);
    }

    #[test]
    fn snippets_and_notes_work() {
        let db = Storage::open_in_memory().unwrap();
        let s = db.upsert_snippet(None, ";date", "Today", "{{date}}", "General").unwrap();
        assert_eq!(db.list_snippets().unwrap().len(), 1);
        db.increment_snippet_use(&s.id).unwrap();
        assert_eq!(db.list_snippets().unwrap()[0].use_count, 1);

        let n = db.add_note("Ship SuperiorMac").unwrap();
        assert!(db.toggle_note(&n.id).unwrap());
        db.delete_note(&n.id).unwrap();
        assert!(db.list_notes().unwrap().is_empty());
    }
}
