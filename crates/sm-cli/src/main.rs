use anyhow::Result;
use clap::{Parser, Subcommand};
use sm_modules::SuperiorMacEngine;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "superiormac",
    version,
    about = "SuperiorMac — open-source, Rust-powered all-in-one macOS utility suite"
)]
struct Cli {
    /// Emit machine-readable JSON output
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show status of all 24 SuperiorMac modules and Mac system health
    Status,
    /// Enable, disable, or list modules
    Modules {
        #[command(subcommand)]
        action: Option<ModuleAction>,
    },
    /// List runnable actions (for Command Bar, CLI & MCP)
    Actions {
        query: Option<String>,
    },
    /// Run a SuperiorMac action by ID (e.g. timer.pomodoro, window.left, shield.toggle)
    Run {
        action_id: String,
    },
    /// Battery Care telemetry & Bluetooth accessory batteries
    Battery {
        #[command(subcommand)]
        action: Option<BatteryAction>,
    },
    /// Live CPU, memory, disk & macOS system snapshot
    System,
    /// Window Snapping, Scrolling Windows & Window Switcher
    Windows {
        #[command(subcommand)]
        action: WindowAction,
    },
    /// Local SQLite Clipboard History (password-manager aware)
    Clipboard {
        #[command(subcommand)]
        action: ClipboardAction,
    },
    /// Text Snippets & template expansion
    Snippets {
        #[command(subcommand)]
        action: SnippetAction,
    },
    /// Convert & compress images, archives, video, and audio
    Convert {
        #[command(subcommand)]
        action: ConvertAction,
    },
    /// Parallel Disk Cleanup & BLAKE3 Duplicate Finder
    Disk {
        #[command(subcommand)]
        action: DiskAction,
    },
    /// Offline Apple Vision OCR on an image
    Ocr {
        image_path: PathBuf,
    },
    /// Color converter (HEX/RGB/HSL/OKLCH) & WCAG 2.1 contrast checker
    Color {
        fg: String,
        #[arg(long, default_value = "#FFFFFF")]
        bg: String,
    },
    /// Keep Awake, notifications & Screen Share Shield
    Power {
        #[command(subcommand)]
        action: PowerAction,
    },
    /// Offline AI Usage Center (Claude Code, Codex, Gemini, Cursor)
    Ai,
    /// TOML config-as-code management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Model Context Protocol (MCP) server for Claude Code, Codex & Cursor
    Mcp {
        #[command(subcommand)]
        action: Option<McpAction>,
    },
}

#[derive(Subcommand)]
enum ModuleAction {
    List,
    Enable { id: String },
    Disable { id: String },
}

#[derive(Subcommand)]
enum BatteryAction {
    Status,
    Accessories,
}

#[derive(Subcommand)]
enum WindowAction {
    List,
    Snap {
        layout: String,
        #[arg(long)]
        app: Option<String>,
    },
    Scroll {
        cmd: String,
        arg: Option<String>,
    },
    Undo,
}

#[derive(Subcommand)]
enum ClipboardAction {
    List { query: Option<String> },
    Copy { text: String },
    Clear {
        #[arg(long)]
        all: bool,
    },
}

#[derive(Subcommand)]
enum SnippetAction {
    List,
    Expand { keyword: String },
}

#[derive(Subcommand)]
enum ConvertAction {
    Presets,
    File {
        input: PathBuf,
        #[arg(long)]
        to: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum DiskAction {
    Scan,
    Duplicates {
        path: PathBuf,
        #[arg(long, default_value_t = 1024)]
        min_bytes: u64,
    },
}

#[derive(Subcommand)]
enum PowerAction {
    KeepAwake {
        #[arg(long)]
        minutes: Option<u64>,
        #[arg(long)]
        while_pid: Option<u32>,
    },
    Notify {
        title: String,
        body: String,
    },
    ShieldToggle,
}

#[derive(Subcommand)]
enum ConfigAction {
    Path,
    Show,
    Reset,
}

#[derive(Subcommand)]
enum McpAction {
    Serve,
    Snippet,
}

fn format_bytes(b: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut size = b as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < UNITS.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    format!("{:.1} {}", size, UNITS[idx])
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let engine = SuperiorMacEngine::init()?;

    match cli.command {
        Commands::Status => {
            let snap = engine.system_snapshot();
            let mods = engine.list_modules();
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "system": snap,
                        "modules": mods
                    }))?
                );
            } else {
                let enabled_cnt = mods.iter().filter(|m| m.enabled).count();
                println!(
                    "SuperiorMac — {} ({}, {})",
                    snap.hostname, snap.os_version, snap.arch
                );
                println!(
                    "CPU: {:.1}% ({} cores) | RAM: {:.1}/{:.1} GB ({:.0}%) | Disk: {:.1}/{:.1} GB",
                    snap.cpu_usage_pct,
                    snap.cpu_cores,
                    snap.memory_used_gb,
                    snap.memory_total_gb,
                    snap.memory_pct,
                    snap.disk_used_gb,
                    snap.disk_total_gb
                );
                println!("Modules: {}/{} enabled\n", enabled_cnt, mods.len());
                for m in mods {
                    let dot = if m.enabled { "●" } else { "○" };
                    println!("  {} {:<22} [{}]", dot, m.name, m.id);
                }
            }
        }
        Commands::Modules { action } => match action.unwrap_or(ModuleAction::List) {
            ModuleAction::List => {
                let mods = engine.list_modules();
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&mods)?);
                } else {
                    for m in mods {
                        println!(
                            "{:<22} {:<8} {:<20} {}",
                            m.id,
                            if m.enabled { "ON" } else { "OFF" },
                            m.category,
                            m.summary
                        );
                    }
                }
            }
            ModuleAction::Enable { id } => {
                let st = engine.set_module_enabled(&id, true)?;
                println!("{}", serde_json::to_string_pretty(&st)?);
            }
            ModuleAction::Disable { id } => {
                let st = engine.set_module_enabled(&id, false)?;
                println!("{}", serde_json::to_string_pretty(&st)?);
            }
        },
        Commands::Actions { query } => {
            let acts = engine.list_actions(query.as_deref());
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&acts)?);
            } else {
                for a in acts {
                    println!("  {:<26} {}", a.id, a.title);
                }
            }
        }
        Commands::Run { action_id } => {
            let msg = engine.run_action(&action_id)?;
            if cli.json {
                println!("{}", serde_json::json!({ "ok": true, "message": msg }));
            } else {
                println!("{}", msg);
            }
        }
        Commands::Battery { action } => match action.unwrap_or(BatteryAction::Status) {
            BatteryAction::Status => {
                let b = engine.battery_status()?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&b)?);
                } else {
                    println!(
                        "Battery: {}% ({}) | Health: {:.1}% | Cycles: {} | Temp: {:.1}°C | Power: {:.2}W",
                        b.percent,
                        if b.is_charging {
                            "Charging"
                        } else if b.external_connected {
                            "Plugged In"
                        } else {
                            "On Battery"
                        },
                        b.health_percent,
                        b.cycle_count,
                        b.temperature_c,
                        b.power_watts
                    );
                }
            }
            BatteryAction::Accessories => {
                let acc = engine.accessory_batteries();
                println!("{}", serde_json::to_string_pretty(&acc)?);
            }
        },
        Commands::System => {
            let snap = engine.system_snapshot();
            println!("{}", serde_json::to_string_pretty(&snap)?);
        }
        Commands::Windows { action } => match action {
            WindowAction::List => {
                let wins = engine.list_windows();
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&wins)?);
                } else {
                    for w in wins {
                        println!(
                            "{} {:<20} {}x{} @ {},{} — {}",
                            if w.is_frontmost { "▸" } else { " " },
                            w.app_name,
                            w.width,
                            w.height,
                            w.x,
                            w.y,
                            w.title
                        );
                    }
                }
            }
            WindowAction::Snap { layout, app } => {
                let rect = engine.snap_window(&layout, app.as_deref())?;
                println!("{}", serde_json::to_string_pretty(&rect)?);
            }
            WindowAction::Scroll { cmd, arg } => {
                let strip = engine.scrolling_windows_command(&cmd, arg.as_deref())?;
                println!("{}", serde_json::to_string_pretty(&strip)?);
            }
            WindowAction::Undo => {
                let ok = engine.undo_window_snap()?;
                println!("{}", serde_json::json!({ "restored": ok }));
            }
        },
        Commands::Clipboard { action } => match action {
            ClipboardAction::List { query } => {
                let items = engine.storage.list_clipboard(query.as_deref(), 30)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&items)?);
                } else {
                    for i in items {
                        let pin = if i.pinned { "★" } else { " " };
                        let preview: String = i.content.chars().take(72).collect();
                        println!("{} [{}] {}", pin, i.content_type, preview.replace('\n', " "));
                    }
                }
            }
            ClipboardAction::Copy { text } => {
                sm_macos::clipboard::set_clipboard_text(&text)?;
                let kind = sm_macos::clipboard::classify_clipboard_text(&text);
                engine.storage.add_clipboard(&text, kind, Some("superiormac-cli"), 500)?;
                println!("Copied to clipboard.");
            }
            ClipboardAction::Clear { all } => {
                let n = engine.storage.clear_clipboard(!all)?;
                println!("Cleared {} clipboard items.", n);
            }
        },
        Commands::Snippets { action } => match action {
            SnippetAction::List => {
                let snips = engine.list_snippets()?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&snips)?);
                } else {
                    for s in snips {
                        println!("  {:<12} {:<24} {}", s.keyword, s.title, s.folder);
                    }
                }
            }
            SnippetAction::Expand { keyword } => {
                let snips = engine.list_snippets()?;
                if let Some(s) = snips.into_iter().find(|s| s.keyword == keyword) {
                    let expanded = sm_modules::snippets::expand_snippet_template(&s.body, None);
                    let _ = engine.storage.increment_snippet_use(&s.id);
                    println!("{}", expanded);
                } else {
                    anyhow::bail!("Snippet '{}' not found", keyword);
                }
            }
        },
        Commands::Convert { action } => match action {
            ConvertAction::Presets => {
                let p = sm_modules::file_converter::built_in_presets();
                println!("{}", serde_json::to_string_pretty(&p)?);
            }
            ConvertAction::File { input, to, out } => {
                let res = sm_modules::file_converter::convert_file(&input, &to, out.as_deref())?;
                println!("{}", serde_json::to_string_pretty(&res)?);
            }
        },
        Commands::Disk { action } => match action {
            DiskAction::Scan => {
                let report = sm_modules::disk_cleanup::scan_cleanup_categories();
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    println!(
                        "Reclaimable safe caches: {}\n",
                        format_bytes(report.total_reclaimable_bytes)
                    );
                    for c in report.categories {
                        println!(
                            "  {:<24} {:>10} ({} files)",
                            c.name,
                            format_bytes(c.size_bytes),
                            c.file_count
                        );
                    }
                }
            }
            DiskAction::Duplicates { path, min_bytes } => {
                let dups = sm_modules::disk_cleanup::find_duplicates(&path, min_bytes, 50)?;
                println!("{}", serde_json::to_string_pretty(&dups)?);
            }
        },
        Commands::Ocr { image_path } => {
            let text = engine.ocr_file(&image_path, &[])?;
            if cli.json {
                println!("{}", serde_json::json!({ "text": text }));
            } else {
                println!("{}", text);
            }
        }
        Commands::Color { fg, bg } => {
            let parsed = sm_modules::screen_tools::parse_hex_color(&fg)?;
            let contrast = sm_modules::screen_tools::wcag_contrast(&fg, &bg)?;
            if cli.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "color": parsed,
                        "contrast": contrast
                    }))?
                );
            } else {
                println!(
                    "{} | {} | {} | {}",
                    parsed.hex, parsed.rgb, parsed.hsl, parsed.oklch
                );
                println!(
                    "WCAG vs {}: {:.2}:1 (AA: {}, AAA: {})",
                    contrast.bg_hex,
                    contrast.ratio,
                    if contrast.aa_normal { "PASS" } else { "FAIL" },
                    if contrast.aaa_normal { "PASS" } else { "FAIL" }
                );
            }
        }
        Commands::Power { action } => match action {
            PowerAction::KeepAwake { minutes, while_pid } => {
                println!("Keeping Mac awake (Ctrl+C to release)...");
                let mut child = sm_macos::system::spawn_caffeinate(minutes, while_pid)?;
                let _ = child.wait();
            }
            PowerAction::Notify { title, body } => {
                sm_macos::system::send_notification(&title, &body)?;
                println!("Notification sent.");
            }
            PowerAction::ShieldToggle => {
                let s = engine.toggle_screen_shield()?;
                println!("{}", serde_json::to_string_pretty(&s)?);
            }
        },
        Commands::Ai => {
            let report = engine.ai_usage_report();
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "AI Usage Center (offline local scan) — Est. Cost: ${:.2}\n",
                    report.total_estimated_cost_usd
                );
                for t in report.tools {
                    println!(
                        "  {:<22} sessions={:<4} tokens={:<10} {}",
                        t.tool,
                        t.session_count,
                        t.input_tokens + t.output_tokens + t.cache_read_tokens,
                        t.status_note
                    );
                }
            }
        }
        Commands::Config { action } => match action {
            ConfigAction::Path => {
                println!("{}", sm_config::SuperiorMacConfig::default_config_path().display());
            }
            ConfigAction::Show => {
                println!("{}", engine.get_config_toml()?);
            }
            ConfigAction::Reset => {
                let def = sm_config::SuperiorMacConfig::default();
                engine.update_config(def)?;
                println!("Reset config.toml to defaults.");
            }
        },
        Commands::Mcp { action } => match action.unwrap_or(McpAction::Serve) {
            McpAction::Serve => {
                sm_mcp::serve_stdio(&engine)?;
            }
            McpAction::Snippet => {
                let exe = std::env::current_exe()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| "superiormac".to_string());
                println!(
                    "{}",
                    serde_json::to_string_pretty(&sm_mcp::client_config_snippet(&exe))?
                );
            }
        },
    }

    Ok(())
}
