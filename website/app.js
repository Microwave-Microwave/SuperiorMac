(() => {
  /* ─────────────────────────── 1. Pinned Scroll-Scrubbed Icon Convergence ─────────────────────────── */
  // 23 cohesive macOS Sequoia 3D tool icons + the $17 crossed-out SuprMac badge positioned around
  // the hero (zero text overlap) that fly along staggered curved arcs directly INTO the central card.
  const ICONS = [
    // Left column & arc
    { x: 0.06, y: 0.14, rot: -6, id: "window_manager", label: "Window Manager" },
    { x: 0.14, y: 0.21, rot: 4, id: "notch_hub", label: "Notch Hub" },
    { x: 0.06, y: 0.36, rot: -4, id: "menu_bar", label: "Menu Bar Stats" },
    { x: 0.15, y: 0.45, rot: 7, id: "clipboard_history", label: "Clipboard History" },
    { x: 0.07, y: 0.58, rot: -5, id: "battery_care", label: "Battery Care" },
    { x: 0.19, y: 0.61, rot: 5, id: "app_shortcuts", label: "App Shortcuts" },
    { x: 0.06, y: 0.76, rot: 4, id: "display_control", label: "Display Control" },
    { x: 0.15, y: 0.77, rot: -4, id: "keyboard_clean_mode", label: "Keyboard Clean Mode" },
    { x: 0.07, y: 0.89, rot: -7, id: "keep_awake", label: "Keep Awake" },
    { x: 0.19, y: 0.89, rot: 4, id: "window_switcher", label: "Window Switcher" },

    // Bottom arc
    { x: 0.28, y: 0.79, rot: -5, id: "command_bar", label: "Command Bar" },
    { x: 0.36, y: 0.87, rot: 6, id: "ai_usage", label: "AI Usage Center" },
    { x: 0.45, y: 0.84, rot: -3, id: "widget_dock", label: "Widget Dock" },
    { x: 0.55, y: 0.84, rot: 4, bg: "linear-gradient(155deg,#ef4444,#991b1b)", isSupr: true, svg: '<rect x="10" y="15" width="42" height="32" rx="7" fill="rgba(0,0,0,.28)"/><text x="31" y="37" text-anchor="middle" fill="#fff" font-family="-apple-system,sans-serif" font-size="18" font-weight="800">$17</text><line x1="12" y1="48" x2="50" y2="14" stroke="#fef08a" stroke-width="3.5" stroke-linecap="round"/>' },
    { x: 0.64, y: 0.87, rot: -5, id: "mouse_cursor", label: "Mouse & Cursor" },
    { x: 0.72, y: 0.79, rot: 5, id: "file_shelf", label: "File Shelf" },

    // Right arc & column
    { x: 0.80, y: 0.61, rot: -6, id: "disk_cleanup", label: "Disk Cleanup" },
    { x: 0.83, y: 0.76, rot: 4, id: "audio_control", label: "Audio Control" },
    { x: 0.79, y: 0.89, rot: -4, id: "keyboard_sounds", label: "Keyboard Sounds" },
    { x: 0.85, y: 0.21, rot: -5, id: "config_mcp", label: "CLI, TOML & MCP" },
    { x: 0.93, y: 0.14, rot: 6, id: "screen_recorder", label: "Screen Recorder" },
    { x: 0.90, y: 0.36, rot: -4, id: "screenshots_ocr", label: "Screenshots & OCR" },
    { x: 0.93, y: 0.54, rot: 5, id: "screen_tools", label: "Color Picker & WCAG" },
    { x: 0.92, y: 0.74, rot: -5, id: "screen_shield", label: "Screen Share Shield" },
  ];

  const pinEl = document.getElementById("hero-pin");
  const stageEl = document.getElementById("hero-stage");
  const iconsEl = document.getElementById("hero-icons");
  const heroContentEl = document.getElementById("hero-content");
  const scrollCueEl = document.getElementById("scroll-cue");
  const absorbCardEl = document.getElementById("absorb-card");
  const absorbIconEl = document.getElementById("absorb-icon");
  const absorbGlowEl = document.getElementById("absorb-glow");
  const absorbFillEl = document.getElementById("absorb-meter-fill");
  const absorbCountEl = document.getElementById("absorb-count");
  const absorbSavedEl = document.getElementById("absorb-saved");

  if (pinEl && stageEl && iconsEl) {
    const iconNodes = ICONS.map((ic, i) => {
      const div = document.createElement("div");
      if (ic.id) {
        div.className = "float-icon is-3d";
        div.innerHTML = `<img src="assets/tool-icons/${ic.id}.webp" alt="" width="62" height="62" decoding="async">`;
      } else {
        div.className = `float-icon${ic.isSupr ? " is-supr" : ""}`;
        div.style.background = ic.bg;
        div.innerHTML = `<svg viewBox="0 0 62 62" aria-hidden="true">${ic.svg}</svg>`;
      }
      iconsEl.appendChild(div);
      // Stagger each icon's flight window across scroll progress [0.16 .. 0.84]
      const order = ((i * 7) % ICONS.length) / ICONS.length;
      const start = 0.14 + order * 0.34;
      const end = start + 0.34;
      // Curved Bezier control point offset so icons swoop in an arc rather than a rigid straight line
      const arcSign = i % 2 === 0 ? -1 : 1;
      return { el: div, ic, start, end, arcSign, phase: i * 0.65 };
    });

    const easeInOutCubic = (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2);
    const easeOutBack = (t) => {
      const c1 = 1.70158;
      const c3 = c1 + 1;
      return 1 + c3 * Math.pow(t - 1, 3) + c1 * Math.pow(t - 1, 2);
    };
    const clamp01 = (v) => Math.max(0, Math.min(1, v));

    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let currentProgress = 0;

    const absorbRingEl = document.querySelector(".absorb-ring");

    function layoutAt(progress, idleTime) {
      const w = stageEl.clientWidth;
      const h = stageEl.clientHeight;
      if (w < 900) return;

      // 1. Hero copy smoothly fades & lifts out (progress 0.0 -> 0.26)
      const heroFade = 1 - clamp01(progress / 0.24);
      if (heroContentEl) {
        heroContentEl.style.opacity = heroFade.toFixed(3);
        heroContentEl.style.transform = `translate3d(0, ${(-progress * 110).toFixed(1)}px, 0) scale(${(1 - progress * 0.08).toFixed(3)})`;
        heroContentEl.style.pointerEvents = heroFade > 0.25 ? "auto" : "none";
      }
      if (scrollCueEl) {
        scrollCueEl.style.opacity = (1 - clamp01(progress / 0.12)).toFixed(3);
      }

      // 2. Central Absorber Card rises smoothly into focus (progress 0.12 -> 0.36)
      const cardIn = clamp01((progress - 0.12) / 0.24);
      const cardEase = easeInOutCubic(cardIn);
      const yOff = (1 - cardEase) * 48;
      const baseCardScale = 0.88 + cardEase * 0.12;

      // Exact subpixel center of .absorb-icon inside #hero-stage at this exact frame
      const targetX = w * 0.5;
      let targetY = h * 0.34;
      if (absorbCardEl && absorbRingEl && absorbIconEl) {
        const cardH = absorbCardEl.offsetHeight;
        const iconCenterFromCardTop = absorbRingEl.offsetTop + absorbIconEl.offsetTop + absorbIconEl.offsetHeight * 0.5;
        const iconOffsetFromCardCenter = iconCenterFromCardTop - cardH * 0.5;
        targetY = h * 0.5 + yOff + iconOffsetFromCardCenter * baseCardScale;
      }

      let landed = 0;
      let impactPulse = 0;

      // 3. Each floating icon swoops on a smooth curved path directly INTO the dead center of .absorb-icon
      for (const n of iconNodes) {
        const startX = n.ic.x * w;
        const startY = n.ic.y * h;
        const tRaw = clamp01((progress - n.start) / (n.end - n.start));
        const t = easeInOutCubic(tRaw);

        if (tRaw >= 0.96) landed++;
        if (tRaw > 0.84 && tRaw < 1.0) {
          impactPulse = Math.max(impactPulse, Math.sin(((tRaw - 0.84) / 0.16) * Math.PI));
        }

        // Gentle idle float when near top of page
        const idleAmp = (1 - t) * (reducedMotion ? 0 : 1);
        const bobY = Math.sin(idleTime * 1.4 + n.phase) * 5.0 * idleAmp;
        const bobX = Math.cos(idleTime * 1.0 + n.phase) * 2.5 * idleAmp;

        // Smooth arc sweeping cleanly toward the SuperiorMac icon center
        const midX = (startX + targetX) * 0.5 + (startX < targetX ? -40 : 40);
        const midY = (startY + targetY) * 0.5 - 35;
        const inv = 1 - t;
        const x = inv * inv * startX + 2 * inv * t * midX + t * t * targetX + bobX;
        const y = inv * inv * startY + 2 * inv * t * midY + t * t * targetY + bobY;

        const scale = 1 - t * 0.82;
        const rot = n.ic.rot * (1 - t) + n.arcSign * t * 18;
        // Stay visible all the way into the SuperiorMac icon, vanishing only inside its center
        const opacity = tRaw > 0.90 ? Math.max(0, 1 - (tRaw - 0.90) / 0.10) : 1;

        n.el.style.transform = `translate3d(${(x - 31).toFixed(1)}px, ${(y - 31).toFixed(1)}px, 0) scale(${scale.toFixed(3)}) rotate(${rot.toFixed(1)}deg)`;
        n.el.style.opacity = opacity.toFixed(3);
      }

      const ratio = landed / ICONS.length;
      const toolsAbsorbed = Math.round(ratio * 30);
      const savedDollars = Math.round(ratio * 104);

      if (absorbCardEl) {
        const cardScale = baseCardScale + impactPulse * 0.014;
        absorbCardEl.style.opacity = cardEase.toFixed(3);
        absorbCardEl.style.transform = `translate3d(0, ${yOff.toFixed(1)}px, 0) scale(${cardScale.toFixed(4)})`;
        absorbCardEl.classList.toggle("is-interactive", cardEase > 0.7);
      }
      if (absorbIconEl) {
        const iconPop = 1 + impactPulse * 0.11 + (ratio === 1 ? 0.03 * easeOutBack(clamp01((progress - 0.84) / 0.14)) : 0);
        absorbIconEl.style.transform = `scale(${iconPop.toFixed(4)})`;
      }
      if (absorbGlowEl) {
        const glowOp = Math.min(1, ratio * 0.75 + impactPulse * 0.45);
        absorbGlowEl.style.opacity = glowOp.toFixed(3);
        absorbGlowEl.style.transform = `scale(${(0.85 + impactPulse * 0.25 + ratio * 0.15).toFixed(3)})`;
      }
      if (absorbFillEl) {
        absorbFillEl.style.width = `${(ratio * 100).toFixed(1)}%`;
      }
      if (absorbCountEl) {
        absorbCountEl.textContent = `${toolsAbsorbed} / 30 tools absorbed`;
      }
      if (absorbSavedEl) {
        absorbSavedEl.textContent = toolsAbsorbed === 30 ? "$104+ saved · $0 paid" : `$${savedDollars} saved so far`;
      }
    }

    function computeProgress() {
      const rect = pinEl.getBoundingClientRect();
      const scrubDistance = Math.max(1, pinEl.offsetHeight - stageEl.offsetHeight);
      return clamp01(-rect.top / scrubDistance);
    }

    let rafId = null;
    function tick(now) {
      currentProgress = computeProgress();
      layoutAt(currentProgress, now * 0.001);
      // Keep light idle animation running only while hero is visible
      if (!reducedMotion && pinEl.getBoundingClientRect().bottom > 0) {
        rafId = requestAnimationFrame(tick);
      } else {
        rafId = null;
      }
    }

    function kick() {
      if (!rafId) rafId = requestAnimationFrame(tick);
    }

    window.addEventListener("scroll", kick, { passive: true });
    window.addEventListener("resize", kick, { passive: true });
    kick();
  }

  /* ─────────────────────────── 2. All 30 Real Tools (Clean macOS Icon Grid) ─────────────────────────── */
  const TOOLS = [
    { id: "disk_cleanup", name: "Disk Cleanup", cat: "Storage", desc: "Clear safe caches and catch exact duplicates with BLAKE3." },
    { id: "file_converter", name: "File Converter", cat: "Storage", desc: "Convert images, media, and archives locally offline." },

    { id: "notch_hub", name: "Notch Hub", cat: "Notch & Widgets", desc: "Now Playing, Pomodoro, Notes, File Shelf, and Media Auto Pause." },
    { id: "widget_dock", name: "Widget Dock", cat: "Notch & Widgets", desc: "Edge-triggered live widgets above your macOS Dock." },

    { id: "window_manager", name: "Window Manager", cat: "Windows", desc: "Snap halves, thirds, quarters, and scrolling strips via hotkey." },
    { id: "window_switcher", name: "Window Switcher", cat: "Windows", desc: "Instant keyboard switcher across every window and Space." },

    { id: "command_bar", name: "Command Bar", cat: "Productivity", desc: "⌥Space / ⌘K launcher for apps, tools, and system actions." },
    { id: "clipboard_history", name: "Clipboard History", cat: "Productivity", desc: "⌘⇧V searchable clipboard stored locally in SQLite." },
    { id: "file_shelf", name: "File Shelf", cat: "Productivity", desc: "Park files in a floating drop shelf while switching apps." },
    { id: "text_snippets", name: "Text Snippets", cat: "Productivity", desc: "Expand abbreviations into templates anywhere on macOS." },
    { id: "app_shortcuts", name: "App Shortcuts", cat: "Productivity", desc: "Global hotkeys to focus or launch your core apps." },

    { id: "shortcut_cheatsheet", name: "Shortcut Cheat Sheet", cat: "Keyboard & Trackpad", desc: "Live overlay showing the active app's keyboard shortcuts." },
    { id: "keyboard_sounds", name: "Keyboard Sounds", cat: "Keyboard & Trackpad", desc: "8 built-in mechanical switch packs plus custom audio uploads." },
    { id: "keyboard_clean_mode", name: "Keyboard Clean Mode", cat: "Keyboard & Trackpad", desc: "Lock keyboard and trackpad while you wipe down your Mac." },
    { id: "mouse_cursor", name: "Mouse & Cursor", cat: "Keyboard & Trackpad", desc: "Smooth scroll direction plus cursor spotlight for demos." },
    { id: "middle_click", name: "Middle Click", cat: "Keyboard & Trackpad", desc: "Three-finger tap middle-click for macOS trackpads." },
    { id: "trackpad_gestures", name: "Trackpad Gestures", cat: "Keyboard & Trackpad", desc: "Custom multi-touch trackpad swipes and actions." },
    { id: "keyboard_remapping", name: "Keyboard Remapping", cat: "Keyboard & Trackpad", desc: "Turn Caps Lock into Hyper Key (⌃⌥⇧⌘) or remap keys." },

    { id: "display_control", name: "Display Control", cat: "Display & Sound", desc: "Brightness and resolution presets for built-in and external displays." },
    { id: "audio_control", name: "Audio Control", cat: "Display & Sound", desc: "Instant output switching, per-app volume, and focus soundscapes." },

    { id: "screen_shield", name: "Screen Share Shield", cat: "Privacy & Power", desc: "Hide private windows and notifications during screen shares." },
    { id: "keep_awake", name: "Keep Awake", cat: "Privacy & Power", desc: "Prevent display and system sleep on demand." },
    { id: "battery_care", name: "Battery Care", cat: "Privacy & Power", desc: "Custom battery charge limits via open-source sm-charge-helper." },
    { id: "auto_quit", name: "Auto Quit", cat: "Privacy & Power", desc: "Quit idle apps automatically to keep RAM clear." },

    { id: "screenshots_ocr", name: "Screenshots & OCR", cat: "Not in SuprMac", extra: true, desc: "Capture regions and copy text locally via Apple Vision OCR." },
    { id: "screen_recorder", name: "Screen Recorder", cat: "Not in SuprMac", extra: true, desc: "Record windows or regions straight to MP4 or GIF." },
    { id: "screen_tools", name: "Color Picker & WCAG", cat: "Not in SuprMac", extra: true, desc: "Sample HEX, RGB, HSL, and OKLCH with WCAG contrast ratios." },
    { id: "menu_bar", name: "Menu Bar Stats", cat: "Not in SuprMac", extra: true, desc: "Live CPU and memory telemetry right in your menu bar." },
    { id: "ai_usage", name: "AI Usage Center", cat: "Not in SuprMac", extra: true, desc: "Track Claude Code, Codex, Gemini, and Cursor usage in one place." },
    { id: "config_mcp", name: "CLI, TOML & MCP", cat: "Not in SuprMac", extra: true, desc: "Plain TOML settings, sm CLI, and local sm-mcp server for AI agents." },
  ];

  const CATEGORIES = ["All", "Storage", "Notch & Widgets", "Windows", "Productivity", "Keyboard & Trackpad", "Display & Sound", "Privacy & Power", "Not in SuprMac"];
  const filterBar = document.getElementById("tool-filters");
  const toolsGrid = document.getElementById("tools-grid");
  let activeCat = "All";

  function renderTools() {
    if (!toolsGrid) return;
    const list = activeCat === "All" ? TOOLS : TOOLS.filter((t) => t.cat === activeCat);
    toolsGrid.innerHTML = list
      .map(
        (t) => `
      <div class="tool-item${t.extra ? " is-extra" : ""}" title="${t.desc}">
        <div class="tool-icon-wrap">
          <img src="assets/tool-icons/${t.id}.webp" alt="${t.name}" width="78" height="78" loading="lazy" decoding="async">
          ${t.extra ? '<span class="tool-extra-dot" aria-label="Not in SuprMac">+</span>' : ""}
        </div>
        <span class="tool-label">${t.name}</span>
      </div>`
      )
      .join("");
  }

  if (filterBar) {
    filterBar.innerHTML = CATEGORIES.map((c) => {
      return `<button type="button" class="filter-pill ${c === "All" ? "is-active" : ""}" data-cat="${c}">${c}</button>`;
    }).join("");

    filterBar.addEventListener("click", (e) => {
      const btn = e.target.closest(".filter-pill");
      if (!btn) return;
      activeCat = btn.dataset.cat;
      filterBar.querySelectorAll(".filter-pill").forEach((b) => b.classList.toggle("is-active", b === btn));
      renderTools();
    });
    renderTools();
  }

  /* ─────────────────────────── 3. Interactive Savings Calculator ─────────────────────────── */
  const PAID_APPS = [
    { name: "SuprMac", role: "Closed-source Twitter bundle", price: 17.0, selected: true },
    { name: "Magnet", role: "Window Manager", price: 4.99, selected: true },
    { name: "Alcove", role: "Notch Hub", price: 12.99, selected: true },
    { name: "Dropover", role: "File Shelf", price: 7.99, selected: true },
    { name: "Maccy", role: "Clipboard History", price: 9.99, selected: true },
    { name: "BetterDisplay", role: "Display Control", price: 21.99, selected: true },
    { name: "CleanShot X", role: "Screenshots & OCR", price: 29.0, selected: true },
    { name: "SoundSource", role: "Per-App Volume", price: 49.0, selected: false },
    { name: "Alfred Powerpack", role: "Command Bar", price: 51.8, selected: false },
    { name: "AlDente Pro", role: "Battery Care", price: 25.91, selected: false },
    { name: "Permute", role: "File Converter", price: 14.99, selected: false },
    { name: "BetterTouchTool", role: "Gestures & Keys", price: 15.0, selected: false },
    { name: "DaisyDisk", role: "Disk Cleanup", price: 9.99, selected: false },
    { name: "Klack", role: "Keyboard Sounds", price: 4.99, selected: false },
  ];

  const pickerEl = document.getElementById("app-picker");
  const countEl = document.getElementById("calc-count");
  const totalEl = document.getElementById("calc-total");
  const saveEl = document.getElementById("calc-save");

  function renderCalculator() {
    if (!pickerEl) return;
    pickerEl.innerHTML = PAID_APPS.map(
      (app, i) => `
      <button type="button" class="app-item ${app.selected ? "is-selected" : ""}" data-idx="${i}" aria-pressed="${app.selected}">
        <span class="app-item-left">
          <span class="app-check" aria-hidden="true">${app.selected ? "✓" : ""}</span>
          <span>
            <span class="app-title">${app.name}</span>
            <span class="app-sub">${app.role}</span>
          </span>
        </span>
        <span class="app-price">$${app.price.toFixed(2)}</span>
      </button>`
    ).join("");

    const picked = PAID_APPS.filter((a) => a.selected);
    const sum = picked.reduce((acc, a) => acc + a.price, 0);
    if (countEl) countEl.textContent = `${picked.length} selected ${picked.length === 1 ? "app" : "apps"}`;
    if (totalEl) totalEl.textContent = `$${sum.toFixed(2)}`;
    if (saveEl) {
      saveEl.textContent = sum > 0 ? `You save $${sum.toFixed(2)} (100%)` : "Pick any app to do the math.";
    }
  }

  if (pickerEl) {
    pickerEl.addEventListener("click", (e) => {
      const btn = e.target.closest(".app-item");
      if (!btn) return;
      const idx = Number(btn.dataset.idx);
      PAID_APPS[idx].selected = !PAID_APPS[idx].selected;
      renderCalculator();
    });
    renderCalculator();
  }

  /* ─────────────────────────── 4. Copy Buttons & Split-Screen Download Modal ─────────────────────────── */
  async function copyToClipboard(text, btn, defaultLabel, copiedLabel = "Copied ✓") {
    try {
      await navigator.clipboard.writeText(text);
      btn.textContent = copiedLabel;
      btn.classList.add("copied");
      setTimeout(() => {
        btn.textContent = defaultLabel;
        btn.classList.remove("copied");
      }, 1800);
    } catch {
      window.prompt("Copy command:", text);
    }
  }

  const copyBtn = document.getElementById("copy-xattr");
  const cmdText = document.getElementById("xattr-cmd");
  if (copyBtn && cmdText) {
    copyBtn.addEventListener("click", () => copyToClipboard(cmdText.textContent.trim(), copyBtn, "Copy"));
  }

  const modal = document.getElementById("download-modal");
  const splitView = document.getElementById("dl-view-split");
  const helpView = document.getElementById("dl-view-help");
  const helpToggle = document.getElementById("dl-help-toggle");
  const helpLabel = document.getElementById("dl-help-label");
  const copyInstallBtn = document.getElementById("copy-install-sh");
  const installCmdEl = document.getElementById("install-sh-cmd");
  const inlineHelpBtn = document.getElementById("dl-open-help-inline");

  function setModalMode(mode) {
    const isHelp = mode === "help";
    if (splitView) splitView.hidden = isHelp;
    if (helpView) helpView.hidden = !isHelp;
    if (helpToggle) helpToggle.setAttribute("aria-expanded", String(isHelp));
    if (helpLabel) helpLabel.textContent = isHelp ? "← Back to install" : "Install help";
  }

  function openModal(mode = "split") {
    if (!modal) return;
    setModalMode(mode);
    modal.hidden = false;
    document.body.style.overflow = "hidden";
  }

  function closeModal() {
    if (!modal) return;
    modal.hidden = true;
    document.body.style.overflow = "";
  }

  document.addEventListener("click", (e) => {
    const opener = e.target.closest("[data-open-download]");
    if (opener) {
      e.preventDefault();
      openModal(opener.getAttribute("data-open-download") || "split");
      return;
    }
    if (e.target.closest("[data-close-download]")) {
      closeModal();
      return;
    }
    const copyAttr = e.target.closest("[data-copy-text]");
    if (copyAttr) {
      copyToClipboard(copyAttr.getAttribute("data-copy-text"), copyAttr, "Copy");
    }
  });

  if (helpToggle) {
    helpToggle.addEventListener("click", () => {
      const showingHelp = helpToggle.getAttribute("aria-expanded") === "true";
      setModalMode(showingHelp ? "split" : "help");
    });
  }

  if (inlineHelpBtn) {
    inlineHelpBtn.addEventListener("click", () => setModalMode("help"));
  }

  if (copyInstallBtn && installCmdEl) {
    copyInstallBtn.addEventListener("click", () =>
      copyToClipboard(installCmdEl.textContent.trim(), copyInstallBtn, "Copy Terminal command", "Copied command ✓")
    );
  }

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && modal && !modal.hidden) {
      closeModal();
    }
  });
})();
