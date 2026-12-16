# SuperiorMac Architecture

## Design Goals
1. **Straight-out-of-macOS UX:** Authentic macOS Sequoia/Tahoe aesthetic — native translucent window materials (`NSVisualEffectView` / vibrancy), SF Pro typography, crisp 0.5px/1px hairline borders, grouped inset settings cards, native toggle switches, segmented controls, keyboard-first navigation, and spring animations.
2. **Rust-First Core:** All 24 feature engines, storage, configuration, system APIs, CLI, MCP server, and optional privileged SMC helper are written in safe, modular Rust.
3. **Lazy Module Registry:** Every tool implements a unified lifecycle (`enabled` flag in TOML config). Disabled tools stay completely dormant (no polling, no hooks, no memory bloat).
4. **Clean-Room & Privacy-First:** Zero network telemetry, zero license activation calls, password-manager-aware clipboard filtering, and strictly opt-in external API polling in AI Usage Center.

## Workspace Layout

```
SuperMac/
├── Cargo.toml                     # Cargo workspace root
├── docs/
│   ├── ARCHITECTURE.md            # This document
│   └── BUILD_VS_BUY.md            # Build vs. Reuse/Wrap audit for all 24 tools
├── crates/
│   ├── sm-config/                 # TOML config-as-code (~/.config/superiormac/config.toml)
│   ├── sm-storage/                # SQLite store (~/.local/share/superiormac/superiormac.db)
│   ├── sm-macos/                  # Native macOS wrappers (IOKit, AX, CoreAudio, Vision, screencapture, etc.)
│   ├── sm-modules/                # All 24 modular engines + unified Action Registry
│   ├── sm-charge-helper/          # Minimal, zero-network root SMC helper (AppleSMC charge limits)
│   ├── sm-mcp/                    # Stdio JSON-RPC 2.0 MCP server for AI coding agents
│   └── sm-cli/                    # `superiormac` CLI binary
└── apps/
    └── desktop/                   # Tauri v2 + React + TypeScript + Tailwind CSS app
        ├── src-tauri/             # Tauri v2 host, IPC commands, native menu bar tray, floating overlays
        └── src/                   # Authentic macOS-native desktop UI + floating Notch/CommandBar/Shelf panels
```

## Data Flow & IPC
- **Desktop UI ↔ Rust Core:** Strictly typed Tauri v2 `invoke` commands backed by `Arc<SuperiorMacEngine>` (shared state across `sm-config`, `sm-storage`, and all 24 modules).
- **CLI ↔ Rust Core:** `sm-cli` links directly against `sm-modules`, `sm-config`, and `sm-storage` so every CLI command works even when the GUI isn't running.
- **AI Agents ↔ Rust Core:** `superiormac mcp` exposes read-only introspection tools (`status`, `system_stats`, `battery_status`, `ai_usage`, `clipboard_search`, `disk_scan`, `list_windows`, `list_actions`) plus gated action tools (`run_action`, `keep_awake`, `convert_file`, `ocr_image`, `toggle_shield`).
- **Privileged Battery Helper (`sm-charge-helper`):** Isolated binary with zero network dependencies; only interacts with `AppleSMC` keys (`CH0B`/`CH0C`/`CH0I`/`BCLM`) and `/usr/bin/pmset` when explicitly installed by the user.
