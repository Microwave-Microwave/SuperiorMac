# SuperiorMac — Build vs. Reuse/Wrap Evaluation Matrix

SuperiorMac is a clean-room, open-source (MIT OR Apache-2.0) macOS utility suite built in Rust + Tauri v2. Rather than reinventing solved problems, every one of the 24 modules below was evaluated on **Build vs. Reuse/Wrap** criteria: maturity, license compatibility, Apple Silicon performance, memory footprint, and macOS HIG fidelity.

## Summary Philosophy
- **Reuse** battle-tested Rust crates (`sysinfo`, `rusqlite`, `jwalk`/`walkdir`, `blake3`, `image`, `zstd`, `zip`, `rodio`, `arboard`, `clap`, `serde`, `toml`, `tokio`, `objc2`, `xcap`).
- **Wrap** native macOS system frameworks & CLIs where Apple provides zero-overhead OS primitives (`screencapture`, `Vision` OCR, `IOPMAssertion`/`caffeinate`, `AppleSmartBattery`/`ioreg`, `AppleScript`/`CoreAudio`, `Finder` desktop toggle, `ffmpeg` for rich A/V codecs).
- **Build** only the cohesive glue, lazy module registry, unified TOML config-as-code, privacy filters, MCP server, DSP switch synthesizer, and maximally native macOS UI.

---

## Module-by-Module Matrix (24 Tools)

| # | Module | Strategy | Chosen Stack / Libraries | Why This Wins Over Building From Scratch |
|:-:|:---|:---|:---|:---|
| 1 | **Notch Hub** | **Wrap + Build** | Tauri v2 floating panel (`tauri-nspanel` / macOS vibrancy) + AppleScript/MediaRemote + EventKit/Reminders + Pomodoro state machine | Native floating `NSPanel` anchored to top-center notch geometry with media, timers, quick calendar, camera mirror & drop shelf. |
| 2 | **Widget Dock** | **Build on Core** | Tauri floating translucent panel + `sysinfo` + `sm-storage` notes + battery/calendar feeds | Reuses data providers from Battery, Stats, and Calendar modules; zero duplicate polling. |
| 3 | **Window Snapping** | **Wrap + Build** | macOS Accessibility (`AXUIElement` via `objc2` / `osascript` fallback) + screen geometry calculator | Lightweight Rust geometry engine (halves, thirds, quarters, center, maximize, undo history) without heavy daemon overhead. |
| 4 | **Scrolling Windows** | **Build** | PaperWM/niri-inspired horizontal strip layout engine on top of `window_manager` | Unique clean-room strip viewport (`focus left/right`, cycle widths 33%/50%/66%/100%) reusing the same AX bridge. |
| 5 | **Window Switcher** | **Reuse + Wrap** | `CGWindowListCopyWindowInfo` / `active-win-pos-rs` + `xcap` thumbnails + fuzzy matcher | Fast Rust fuzzy search across all open windows & apps with instant activation. |
| 6 | **Command Bar** | **Build + Reuse** | `tauri-plugin-global-shortcut` + fuzzy search across `/Applications`, 24 module actions, math evaluator, snippets, files | Single unified Spotlight-grade launcher wired directly to SuperiorMac's action registry. |
| 7 | **Clipboard History** | **Reuse + Build** | `arboard` + native `NSPasteboard` concealed-type check (`objc2-app-kit`) + `rusqlite` FTS | Automatically skips `ConcealedType`/`TransientType` and password managers (1Password, Bitwarden, KeePassXC, Apple Passwords, etc.). |
| 8 | **Text Snippets** | **Build + Reuse** | `rusqlite` store + template engine (`{{date}}`, `{{time}}`, `{{uuid}}`, `{{clipboard}}`) + `arboard` paste expansion | Portable TOML/JSON import-export, zero cloud lock-in, works via Command Bar, CLI, and MCP. |
| 9 | **File Shelf** | **Build + Reuse** | `sm-storage` persistent tray + drag-and-drop Tauri surface + direct hooks to File Converter & `zip`/`zstd` | Parks files without copying originals; tracks managed copies safely and moves to Trash rather than hard-deleting. |
| 10 | **Keyboard Sounds** | **Reuse + Build** | `rodio` (CPAL low-latency audio) + clean-room Rust DSP mechanical switch synthesizer (MX Red/Blue/Brown/Black, Topre, Model F, MacBook) + custom WAV/CAF import | Zero licensing/copyright baggage, instant startup, tiny binary footprint, realistic tactile thock/click synthesis. |
| 11 | **Input Remapper (Hyper Key, Hotkeys & Gestures)** | **Reuse + Wrap** | `tauri-plugin-global-shortcut` + macOS `hidutil` (native zero-overhead Caps Lock → Hyper remapping!) + `CGEventTap` profiles | Using Apple's built-in `hidutil` for modifier remapping means zero latency and zero stuck keys. |
| 12 | **Shortcut Cheat Sheet** | **Wrap + Build** | Frontmost app menu-bar scraper (Accessibility/AppleScript) + curated macOS/app shortcut database | Dynamically inspects the active app's menu items + key equivalents on demand. |
| 13 | **Disk Cleanup & Duplicates** | **Reuse** | `walkdir` / parallel Rayon + `blake3` partial-then-full hashing + macOS Trash (`trash` / Finder) | `blake3` + Rust parallel walking is orders of magnitude faster than single-threaded Swift/Python scanners; never touches Keychains/Photos/Mail. |
| 14 | **File Converter & Compression** | **Reuse + Wrap** | `image` (PNG/JPEG/WebP/GIF/BMP/TIFF/ICO), `zstd`, `zip`, + system `ffmpeg`/`ffprobe` (video/audio/GIF/loudnorm) | Covers images & archives natively in-process in Rust, and delegates heavy video/audio codecs to `ffmpeg` with presets & folder watch. |
| 15 | **Screenshots, OCR & Webpage Capture** | **Wrap + Reuse** | macOS `screencapture` + `xcap` + Apple `Vision` (`VNRecognizeTextRequest` via native Swift/ObjC one-liner or `objc2`) | Native on-device Apple Vision OCR supports all macOS languages with zero model downloads and 100% offline privacy. |
| 16 | **Screen Recorder** | **Wrap + Reuse** | macOS `screencapture -v` / `ffmpeg` AVFoundation capture + recording library manager + keystroke/cursor HUD state | Reliable Apple Silicon hardware-encoded H.264/HEVC capture without fragile custom muxers. |
| 17 | **Screen Tools (Color Picker, Ruler, Spotlight)** | **Build + Reuse** | Native macOS `NSColorSampler` / pixel sampling + pure Rust color math (HEX/RGB/HSL/OKLCH + WCAG 2.1 AA/AAA contrast) + floating ruler/spotlight overlays | Exact WCAG contrast auditing and OKLCH support built cleanly in Rust + reactive UI. |
| 18 | **Display Control** | **Wrap + Reuse** | `system_profiler SPDisplaysDataType` + CoreDisplay/IOKit brightness + `ddc-hi` for external DDC/CI + software dimming overlay | Works on both built-in MacBook displays (Apple Silicon) and external DDC monitors. |
| 19 | **Audio Control & Focus Sounds** | **Reuse + Wrap** | CoreAudio device enumeration (`system_profiler`/CoreAudio) + priority auto-switcher + mic mute toggle + `rodio` ambient focus sound generator (brown/pink/white noise, rain) | Zero kernel extensions; clean native audio device routing plus built-in procedural focus soundscapes. |
| 20 | **Battery Care & Device Batteries** | **Wrap + Build** | `ioreg -rn AppleSmartBattery` + `pmset` + `system_profiler SPBluetoothDataType` + minimal zero-network `sm-charge-helper` Rust SMC daemon | Real-time wattage, cycle count, health %, temperature, Bluetooth accessory batteries, and auditable SMC charge limit helper. |
| 21 | **Menu Bar (Stats, Calendar & Organizer)** | **Reuse + Wrap** | `sysinfo` (CPU, RAM, disk, net, temps) + Tauri v2 native `TrayIcon` live title + native calendar popover | Real-time menu bar telemetry with configurable polling interval and zero idle overhead when disabled. |
| 22 | **Power & Focus (Keep Awake, Breaks, Auto Quit, Clean Mode)** | **Wrap + Build** | macOS `caffeinate` / `IOPMAssertion` (duration, PID watch, AC wait) + Pomodoro/20-20-20 timer + idle app watcher + fullscreen Clean Mode overlay | Rock-solid OS sleep assertions that auto-release cleanly if the process exits. |
| 23 | **Screen Share Shield** | **Wrap + Build** | `defaults write com.apple.finder CreateDesktop` (hide/restore desktop icons) + Focus/DND trigger + private window dimmer | Instant one-click "presentation safe" mode with clean one-click restore. |
| 24 | **AI Usage Center** | **Build + Reuse** | Pure Rust local log parsers (`serde_json`, `rusqlite`) for `~/.claude`, `~/.codex`, `~/.gemini`, Cursor + strictly opt-in live limit checks (`reqwest`) | 100% local/offline by default; never reads Keychain or calls Anthropic/OpenAI unless explicitly toggled on by the user. |

---

## Cross-Cutting Platform Advantages ("Better Than Proprietary")
1. **True Lazy Modularity:** Disabled modules allocate zero timers, zero watchers, and zero macOS event taps.
2. **Config-as-Code (`~/.config/superiormac/config.toml`):** Human-readable, git/dotfiles-friendly TOML with live editing in the UI and CLI.
3. **First-Class CLI (`superiormac`):** Every module is scriptable from terminal (`--json` output for pipelines & shell prompts).
4. **Native MCP Server (`superiormac mcp`):** Standards-compliant JSON-RPC 2.0 Model Context Protocol server over stdio for Claude Code, Codex, and Cursor, with read-only vs. destructive permission gating.
5. **100% Open-Source & Auditable:** Dual-licensed `MIT OR Apache-2.0`, zero telemetry, zero DRM, zero proprietary binaries.
