# SuperiorMac

**The open-source, Rust-powered all-in-one macOS utility suite.**

SuperiorMac combines **30 native macOS power-user tools** into a single modular, privacy-first application built with **Rust** and **Tauri v2**, featuring a physical-camera-safe floating MacBook Notch Hub, native macOS vibrancy, studio mechanical keyboard sound packs + custom audio upload, one-click GitHub Releases auto-updates, a first-class CLI, a 11-tool MCP server for AI coding agents, and TOML config-as-code.

## License (Strong Copyleft — GNU GPLv3)

SuperiorMac is free software licensed under the **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** — see [LICENSE](LICENSE).

Anyone who modifies, redistributes, or builds derivative works upon SuperiorMac **must also release their source code under GPLv3**.

## Why SuperiorMac?
- **Strong Copyleft Open Source (`GPL-3.0-or-later`)** — zero DRM, zero telemetry, zero license servers, fully auditable.
- **One-Click Auto-Updates** — checks [GitHub Releases](https://github.com/Microwave-Microwave/SuperiorMac/releases), verifies SHA-256 checksums, atomically swaps the `.app` bundle, clears quarantine, and relaunches automatically.
- **Modular & Lightweight** — disabled tools register zero hooks, zero background timers, and zero overhead.
- **Developer-First** — persisted `config.toml` config-as-code, `superiormac` CLI with `--json` output, and `superiormac mcp serve` for Claude Code, Codex, and Cursor.
- **Authentic macOS Craft** — WCAG AA/AAA verified Light & Dark modes, SF Pro typography, bespoke macOS squircle icons, native vibrancy, and real floating overlays.

## Included Tools (30 Modules)
- **Notch & Widgets:** Floating MacBook Notch Hub (camera-safe 3-zone wings, universal `MediaRemote.framework` Now Playing + artwork, Pomodoro timers, inline Quick Notes, Drag-and-Drop File Shelf, Media Auto Pause), Floating Widget Dock
- **Window Management:** Window Manager (halves/thirds/quarters/center/maximize + configurable gaps + global `⌃⌥` hotkeys + undo), Scrolling Windows (horizontal strip), Window Switcher
- **Productivity & Workflow:** Global Command Bar (`⌥Space` / `⌘K` with live math), Clipboard History (`⌘⇧V`, password-manager aware, filters & color swatches), Global Auto-Expanding Text Snippets, Drag-and-Drop File Shelf (with 1-click Zip All), Dynamic App Shortcuts (keystroke recorder)
- **Keyboard, Mouse & Trackpad:** 8 Studio MIT-Licensed Mechanical Keyboard Sound Packs (NovelKeys Cream, Holy Panda, Alpaca, Ink Black, Topre, Tealios, Box Navy, Model F) + Custom `.wav/.mp3/.ogg/.flac` Upload + Key-Up & Mouse Click Sounds, Hyper Key (`hidutil`), Keyboard Clean Mode, Smooth & Reverse External Mouse Scroll, Click-Through Cursor Spotlight, Three-Finger Middle Click & Trackpad Edge/Corner Gestures (`MultitouchSupport.framework`), Shortcut Cheat Sheet
- **Capture & Screen Tools:** Native Screenshots with Live Preview & On-Device Apple Vision OCR, Hardware Screen Recorder (live `REC` timer + MP4/GIF handoff), Color Picker (HEX/RGB/HSL/OKLCH + Eyedropper + WCAG 2.1 Auditor + Saved Palette)
- **Storage & Files:** Parallel Disk Cleanup (with safe Move to Trash) & BLAKE3 Duplicate Finder, File Converter & Compressor (`image`, `zstd`, `zip`, VideoToolbox `ffmpeg`)
- **System, Audio & Display:** Battery Care & Bluetooth Accessory Batteries (+ auditable IOKit `superiormac-charge-helper`), Display Control (native `DisplayServices` Hardware Brightness Slider, Dark Mode, software Extra Shade), CoreAudio Device Switcher + Per-App Volume + Stereo Focus Soundscapes (Brown, Pink, Rain, Fireplace), Live Menu Bar Stats
- **Power, Privacy & AI:** Keep Awake (`caffeinate` timer + automatic AI agent detection), Auto Quit Idle Apps, Screen Share Shield, AI Usage Center (offline local token & cost tracking for Claude Code, OpenAI Codex, Gemini/Antigravity, Cursor), Config-as-Code & MCP Server

## Building & Publishing Releases

```bash
# Run all tests & clippy
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

# Build the macOS .app bundle
cd apps/desktop
npm install
npx tauri build --bundles app

# Package release .zip + SHA256SUMS.txt locally
./scripts/package-release.sh
```

Pushing a semantic version tag (`git tag v0.2.0 && git push origin v0.2.0`) triggers `.github/workflows/release.yml` to build `SuperiorMac.app` on macOS Apple Silicon, generate `SHA256SUMS.txt`, and publish the GitHub Release — automatically surfacing the **Update** button inside existing installations.
