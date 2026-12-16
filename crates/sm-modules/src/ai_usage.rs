use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiToolUsage {
    pub tool: String,
    pub installed: bool,
    pub session_count: usize,
    pub message_count: usize,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub estimated_cost_usd: f64,
    pub status_note: String,
    pub dashboard_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiUsageReport {
    pub tools: Vec<AiToolUsage>,
    pub total_tokens: u64,
    pub total_estimated_cost_usd: f64,
    pub live_polling_enabled: bool,
    pub generated_at: String,
}

fn scan_claude_code(home: &std::path::Path) -> AiToolUsage {
    let projects_dir = home.join(".claude/projects");
    if !projects_dir.exists() {
        return AiToolUsage {
            tool: "Claude Code".into(),
            installed: home.join(".claude").exists(),
            session_count: 0,
            message_count: 0,
            input_tokens: 0,
            output_tokens: 0,
            cache_read_tokens: 0,
            estimated_cost_usd: 0.0,
            status_note: "No local Claude Code sessions found yet.".into(),
            dashboard_url: "https://claude.ai/settings/usage".into(),
        };
    }

    let mut sessions = 0usize;
    let mut messages = 0usize;
    let mut in_tok = 0u64;
    let mut out_tok = 0u64;
    let mut cache_tok = 0u64;

    for entry in WalkDir::new(&projects_dir).max_depth(3).into_iter().flatten() {
        if entry.path().extension().and_then(|e| e.to_str()) != Some("jsonl") {
            continue;
        }
        sessions += 1;
        if let Ok(file) = File::open(entry.path()) {
            let reader = BufReader::new(file);
            for line in reader.lines().take(2000).flatten() {
                if !line.contains("\"usage\"") {
                    continue;
                }
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                    let usage = val
                        .get("message")
                        .and_then(|m| m.get("usage"))
                        .or_else(|| val.get("usage"));
                    if let Some(u) = usage {
                        messages += 1;
                        in_tok += u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                        out_tok += u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                        cache_tok += u
                            .get("cache_read_input_tokens")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0);
                    }
                }
            }
        }
    }

    // Approximate Sonnet-tier blended cost estimation for local awareness
    let est_cost = (in_tok as f64 * 3.0 + out_tok as f64 * 15.0 + cache_tok as f64 * 0.30)
        / 1_000_000.0;

    AiToolUsage {
        tool: "Claude Code".into(),
        installed: true,
        session_count: sessions,
        message_count: messages,
        input_tokens: in_tok,
        output_tokens: out_tok,
        cache_read_tokens: cache_tok,
        estimated_cost_usd: (est_cost * 100.0).round() / 100.0,
        status_note: "Counted locally from ~/.claude/projects (offline).".into(),
        dashboard_url: "https://claude.ai/settings/usage".into(),
    }
}

fn scan_codex(home: &std::path::Path) -> AiToolUsage {
    let codex_dir = home.join(".codex");
    let installed = codex_dir.exists();
    let mut messages = 0usize;

    let history = codex_dir.join("history.jsonl");
    if let Ok(file) = File::open(&history) {
        messages = BufReader::new(file).lines().count();
    }
    let sessions_dir = codex_dir.join("sessions");
    let session_files: Vec<PathBuf> = if sessions_dir.exists() {
        WalkDir::new(&sessions_dir)
            .max_depth(5)
            .into_iter()
            .flatten()
            .filter(|e| {
                e.file_type().is_file()
                    && e.path().extension().and_then(|x| x.to_str()) == Some("jsonl")
            })
            .map(|e| e.into_path())
            .collect()
    } else {
        Vec::new()
    };

    let sessions = session_files.len();
    let (in_tok, out_tok, cache_tok, tok_msgs): (u64, u64, u64, usize) = session_files
        .par_iter()
        .map(|path| {
            let mut i = 0u64;
            let mut o = 0u64;
            let mut c = 0u64;
            let mut m = 0usize;
            if let Ok(file) = File::open(path) {
                let reader = BufReader::new(file);
                for line in reader.lines().take(2500).flatten() {
                    if !line.contains("\"input_tokens\"") {
                        continue;
                    }
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
                        let usage = val
                            .get("payload")
                            .and_then(|p| p.get("usage"))
                            .or_else(|| val.get("usage"));
                        if let Some(u) = usage {
                            m += 1;
                            i += u.get("input_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                            o += u.get("output_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
                            c += u
                                .get("cached_input_tokens")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0);
                        }
                    }
                }
            }
            (i, o, c, m)
        })
        .reduce(
            || (0, 0, 0, 0),
            |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3),
        );

    let uncached_in = in_tok.saturating_sub(cache_tok);
    let est_cost = (uncached_in as f64 * 2.0 + cache_tok as f64 * 0.50 + out_tok as f64 * 8.0)
        / 1_000_000.0;

    AiToolUsage {
        tool: "OpenAI Codex".into(),
        installed,
        session_count: sessions,
        message_count: messages.max(tok_msgs),
        input_tokens: uncached_in,
        output_tokens: out_tok,
        cache_read_tokens: cache_tok,
        estimated_cost_usd: (est_cost * 100.0).round() / 100.0,
        status_note: if installed {
            "Counted locally from ~/.codex/sessions (offline).".into()
        } else {
            "Not detected on this Mac.".into()
        },
        dashboard_url: "https://chatgpt.com/codex/settings/usage".into(),
    }
}

fn scan_gemini(home: &std::path::Path) -> AiToolUsage {
    let gemini_dir = home.join(".gemini");
    let installed = gemini_dir.exists();
    let mut sessions = 0usize;
    let brain_dir = gemini_dir.join("antigravity/brain");
    if brain_dir.exists() {
        if let Ok(rd) = fs::read_dir(&brain_dir) {
            sessions = rd.flatten().filter(|e| e.path().is_dir()).count();
        }
    }
    AiToolUsage {
        tool: "Gemini / Antigravity".into(),
        installed,
        session_count: sessions,
        message_count: 0,
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        estimated_cost_usd: 0.0,
        status_note: if installed {
            "Counted locally from ~/.gemini (offline).".into()
        } else {
            "Not detected on this Mac.".into()
        },
        dashboard_url: "https://aistudio.google.com".into(),
    }
}

fn scan_cursor(home: &std::path::Path) -> AiToolUsage {
    let cursor_dir = home.join("Library/Application Support/Cursor");
    let installed = cursor_dir.exists();
    let workspaces = cursor_dir.join("User/workspaceStorage");
    let sessions = if workspaces.exists() {
        fs::read_dir(&workspaces)
            .map(|r| r.flatten().count())
            .unwrap_or(0)
    } else {
        0
    };

    AiToolUsage {
        tool: "Cursor".into(),
        installed,
        session_count: sessions,
        message_count: 0,
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: 0,
        estimated_cost_usd: 0.0,
        status_note: if installed {
            "Workspace activity detected locally; cloud limits stay on cursor.com.".into()
        } else {
            "Not detected on this Mac.".into()
        },
        dashboard_url: "https://cursor.com/dashboard".into(),
    }
}

/// Scans local AI coding tool logs with zero network traffic by default.
pub fn build_local_ai_usage_report(live_polling_enabled: bool) -> AiUsageReport {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
    let tools = vec![
        scan_claude_code(&home),
        scan_codex(&home),
        scan_gemini(&home),
        scan_cursor(&home),
    ];
    let total_tokens: u64 = tools
        .iter()
        .map(|t| t.input_tokens + t.output_tokens + t.cache_read_tokens)
        .sum();
    let total_estimated_cost_usd: f64 =
        (tools.iter().map(|t| t.estimated_cost_usd).sum::<f64>() * 100.0).round() / 100.0;

    AiUsageReport {
        tools,
        total_tokens,
        total_estimated_cost_usd,
        live_polling_enabled,
        generated_at: chrono::Utc::now().to_rfc3339(),
    }
}
