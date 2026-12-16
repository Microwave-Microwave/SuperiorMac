# SuperiorMac

**The open-source, Rust-powered all-in-one macOS utility suite.**

SuperiorMac combines 24 essential macOS power-user tools into a single modular, privacy-first application built with **Rust** and **Tauri v2**, featuring native macOS vibrancy, a first-class CLI, a built-in MCP server for AI coding agents, and TOML config-as-code.

## Why SuperiorMac?
- **100% Open Source & Clean-Room (`MIT OR Apache-2.0`)** — zero DRM, zero telemetry, zero license servers, fully auditable.
- **Modular & Lightweight** — disabled tools register zero hooks, zero background timers, and zero memory overhead.
- **Developer-First** — `~/.config/superiormac/config.toml` config-as-code, `superiormac` CLI with `--json` output, and `superiormac mcp` server for Claude Code, Codex, and Cursor.
- **Authentic macOS Feel** — native vibrancy, SF Pro typography, hairline inset surfaces, native menu bar tray, and floating HUD overlays.

## Included Tools (24 Modules)
- **Notch & Widgets:** Notch Hub (media, Pomodoro/timers, calendar, camera mirror, quick drop), Widget Dock
- **Window Management:** Window Snapping, Scrolling Windows (horizontal strip), Window Switcher
- **Productivity & Workflow:** Command Bar, Clipboard History (password-manager aware), Text Snippets, File Shelf
- **Keyboard & Input:** Mechanical Keyboard Sounds (Rust DSP synthesizer), Hyper Key & App Hotkeys (`hidutil`), Shortcut Cheat Sheet
- **Capture & Screen Tools:** Screenshots & On-Device Vision OCR, Screen Recorder, Color Picker (HEX/RGB/HSL/OKLCH + WCAG contrast), Screen Ruler & Cursor Spotlight
- **Storage & Files:** Parallel Disk Cleanup & BLAKE3 Duplicate Finder, File Converter & Compressor (`image`, `zstd`, `zip`, `ffmpeg`)
- **System, Audio & Display:** Battery Care & Device Batteries (+ auditable `sm-charge-helper` SMC daemon), Display Control (brightness/DDC/dimming), Per-App Audio & Focus Sounds, Menu Bar Stats/Calendar/Organizer
- **Power, Privacy & AI:** Keep Awake (`caffeinate`/PID/timer), Break Reminder, Auto Quit, Clean Mode, Screen Share Shield, AI Usage Center (Claude Code, Codex, Gemini CLI, Cursor)

## Documentation
- [Build vs. Reuse/Wrap Evaluation Matrix](docs/BUILD_VS_BUY.md)
- [Architecture Overview](docs/ARCHITECTURE.md)

## Quick Start

```bash
# Build all Rust crates & CLI
cargo build --workspace

# Run the CLI
cargo run -p sm-cli -- status
cargo run -p sm-cli -- battery status --json
cargo run -p sm-cli -- ai usage
cargo run -p sm-cli -- mcp

# Run the Desktop App (Tauri v2)
cd apps/desktop
npm install
npm run tauri dev
```
