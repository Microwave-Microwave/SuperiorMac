# SuperiorMac

Open-source macOS utility suite built with Rust and Tauri.

## Install

**Recommended (1 command, opens immediately with no Gatekeeper prompt):**

```bash
curl -fsSL https://raw.githubusercontent.com/Microwave-Microwave/SuperiorMac/main/install.sh | bash
```

Downloads the latest release, verifies `SHA256SUMS.txt`, installs to `/Applications/SuperiorMac.app`, and launches it. Subsequent updates happen inside the app via GitHub Releases.

<details>
<summary>Or install manually via .dmg (requires approving unsigned build)</summary>

Download `SuperiorMac-macos-arm64.dmg` from [Releases](https://github.com/Microwave-Microwave/SuperiorMac/releases/latest):

<p align="center">
  <img src="docs/install.png" alt="1. Download SuperiorMac-macos-arm64.dmg, 2. Drag to Applications, 3. Run xattr command" width="840" />
</p>

On macOS Sequoia+, approve the unsigned build in **System Settings → Privacy & Security → Open Anyway**, or run:

```bash
xattr -dr com.apple.quarantine /Applications/SuperiorMac.app
```

</details>

**Uninstall:** Drag `SuperiorMac.app` to Trash, or run:

```bash
curl -fsSL https://raw.githubusercontent.com/Microwave-Microwave/SuperiorMac/main/install.sh | bash -s -- --uninstall
```

*(Pass `--purge` instead of `--uninstall` to also remove local settings and caches.)*

## Tools (30)

- **Notch & Widgets:** Notch Hub (Now Playing, Pomodoro, Quick Notes, File Shelf, Media Auto Pause), Floating Widget Dock
- **Windows:** Window Manager, Scrolling Windows, Window Switcher
- **Productivity:** Command Bar (`⌥Space` / `⌘K`), Clipboard History (`⌘⇧V`), Text Snippets, File Shelf, App Shortcuts
- **Input:** Mechanical Keyboard Sounds (8 packs + custom audio upload), Hyper Key, Keyboard Clean Mode, Smooth/Reverse Mouse Scroll, Cursor Spotlight, 3-Finger Middle Click & Trackpad Gestures, Shortcut Cheat Sheet
- **Screen:** Screenshots + Vision OCR, Screen Recorder (MP4/GIF), Color Picker (HEX/RGB/HSL/OKLCH + WCAG contrast)
- **Files:** Disk Cleanup & Duplicate Finder, File Converter
- **System & Audio:** Battery Care, Display Control, Audio Device Switcher, Per-App Volume, Focus Soundscapes, Menu Bar Stats
- **Power & Dev:** Keep Awake, Auto Quit Idle Apps, Screen Share Shield, AI Usage Center (Claude Code, Codex, Gemini, Cursor), TOML Config, CLI, MCP Server

## Build

```bash
cargo test --workspace
cd apps/desktop && npm install && npx tauri build --bundles app
cd ../.. && ./scripts/package-release.sh
```

## License

[GNU GPLv3](LICENSE) (`GPL-3.0-or-later`). Derivative works and redistributions must also be licensed under GPLv3.
