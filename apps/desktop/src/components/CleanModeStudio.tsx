import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Eye,
  EyeOff,
  FastForward,
  Globe,
  LayoutGrid,
  Lock,
  Mic,
  Moon,
  Play,
  Rewind,
  RotateCcw,
  Search,
  ShieldCheck,
  Sparkles,
  Sun,
  SunDim,
  Unlock,
  Volume1,
  Volume2,
  VolumeX,
} from "lucide-react";
import { api, isTauriRuntime } from "../api";
import "../styles/clean-mode.css";

interface CleanKeyDef {
  id: string;
  label: string;
  sub?: string;
  cornerTop?: string;
  cornerAlign?: "bl" | "br";
  width: number;
  keycode: number; // macOS CGKeyCode (-2 = cosmetic Touch ID sensor)
  code?: string; // Browser KeyboardEvent.code fallback
  touchId?: boolean;
  col?: number; // normalized X center (0..1) computed below
  row?: number; // normalized Y center (0..1) computed below
}

interface CleanModeKeyPayload {
  keycode: number;
  is_up: boolean;
  unlock_triggered: boolean;
}

interface CleanTouchContact {
  id: number;
  x: number;
  y: number;
  size: number;
  major_axis: number;
  minor_axis: number;
  angle: number;
}

interface SparkParticle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  life: number;
  maxLife: number;
  size: number;
  hue: "emerald" | "cyan" | "mint" | "gold";
}

interface RippleRing {
  x: number;
  y: number;
  r: number;
  maxR: number;
  alpha: number;
  color: string;
}

// Crisp monochrome Apple-style laser-etched glyphs for function row & fn key
function FnGlyph({ id }: { id: string }) {
  const props = { size: 10.5, strokeWidth: 1.85 };
  switch (id) {
    case "f1":
      return <SunDim {...props} />;
    case "f2":
      return <Sun {...props} />;
    case "f3":
      return <LayoutGrid {...props} />;
    case "f4":
      return <Search {...props} />;
    case "f5":
      return <Mic {...props} />;
    case "f6":
      return <Moon {...props} />;
    case "f7":
      return <Rewind {...props} />;
    case "f8":
      return <Play {...props} />;
    case "f9":
      return <FastForward {...props} />;
    case "f10":
      return <VolumeX {...props} />;
    case "f11":
      return <Volume1 {...props} />;
    case "f12":
      return <Volume2 {...props} />;
    case "fn":
      return <Globe size={11} strokeWidth={1.7} />;
    default:
      return null;
  }
}

// True MacBook Pro ANSI layout — every row sums to exactly 14.5 units.
const RAW_ROWS: CleanKeyDef[][] = [
  // Row 0: Function row + Touch ID
  [
    { id: "esc", label: "esc", width: 1.45, keycode: 53, code: "Escape", cornerAlign: "bl" },
    { id: "f1", label: "F1", sub: "icon", width: 1, keycode: 122, code: "F1" },
    { id: "f2", label: "F2", sub: "icon", width: 1, keycode: 120, code: "F2" },
    { id: "f3", label: "F3", sub: "icon", width: 1, keycode: 99, code: "F3" },
    { id: "f4", label: "F4", sub: "icon", width: 1, keycode: 118, code: "F4" },
    { id: "f5", label: "F5", sub: "icon", width: 1, keycode: 96, code: "F5" },
    { id: "f6", label: "F6", sub: "icon", width: 1, keycode: 97, code: "F6" },
    { id: "f7", label: "F7", sub: "icon", width: 1, keycode: 98, code: "F7" },
    { id: "f8", label: "F8", sub: "icon", width: 1, keycode: 100, code: "F8" },
    { id: "f9", label: "F9", sub: "icon", width: 1, keycode: 101, code: "F9" },
    { id: "f10", label: "F10", sub: "icon", width: 1, keycode: 109, code: "F10" },
    { id: "f11", label: "F11", sub: "icon", width: 1, keycode: 103, code: "F11" },
    { id: "f12", label: "F12", sub: "icon", width: 1, keycode: 111, code: "F12" },
    { id: "touchid", label: "", width: 1.05, keycode: -2, touchId: true },
  ],
  // Row 1: Number row
  [
    { id: "grave", label: "`", cornerTop: "~", width: 1, keycode: 50, code: "Backquote" },
    { id: "d1", label: "1", cornerTop: "!", width: 1, keycode: 18, code: "Digit1" },
    { id: "d2", label: "2", cornerTop: "@", width: 1, keycode: 19, code: "Digit2" },
    { id: "d3", label: "3", cornerTop: "#", width: 1, keycode: 20, code: "Digit3" },
    { id: "d4", label: "4", cornerTop: "$", width: 1, keycode: 21, code: "Digit4" },
    { id: "d5", label: "5", cornerTop: "%", width: 1, keycode: 23, code: "Digit5" },
    { id: "d6", label: "6", cornerTop: "^", width: 1, keycode: 22, code: "Digit6" },
    { id: "d7", label: "7", cornerTop: "&", width: 1, keycode: 26, code: "Digit7" },
    { id: "d8", label: "8", cornerTop: "*", width: 1, keycode: 28, code: "Digit8" },
    { id: "d9", label: "9", cornerTop: "(", width: 1, keycode: 25, code: "Digit9" },
    { id: "d0", label: "0", cornerTop: ")", width: 1, keycode: 29, code: "Digit0" },
    { id: "minus", label: "-", cornerTop: "_", width: 1, keycode: 27, code: "Minus" },
    { id: "equal", label: "=", cornerTop: "+", width: 1, keycode: 24, code: "Equal" },
    { id: "delete", label: "delete", width: 1.5, keycode: 51, code: "Backspace", cornerAlign: "br" },
  ],
  // Row 2: QWERTY
  [
    { id: "tab", label: "tab", width: 1.5, keycode: 48, code: "Tab", cornerAlign: "bl" },
    { id: "q", label: "Q", width: 1, keycode: 12, code: "KeyQ" },
    { id: "w", label: "W", width: 1, keycode: 13, code: "KeyW" },
    { id: "e", label: "E", width: 1, keycode: 14, code: "KeyE" },
    { id: "r", label: "R", width: 1, keycode: 15, code: "KeyR" },
    { id: "t", label: "T", width: 1, keycode: 17, code: "KeyT" },
    { id: "y", label: "Y", width: 1, keycode: 16, code: "KeyY" },
    { id: "u", label: "U", width: 1, keycode: 32, code: "KeyU" },
    { id: "i", label: "I", width: 1, keycode: 34, code: "KeyI" },
    { id: "o", label: "O", width: 1, keycode: 31, code: "KeyO" },
    { id: "p", label: "P", width: 1, keycode: 35, code: "KeyP" },
    { id: "lbracket", label: "[", cornerTop: "{", width: 1, keycode: 33, code: "BracketLeft" },
    { id: "rbracket", label: "]", cornerTop: "}", width: 1, keycode: 30, code: "BracketRight" },
    { id: "bslash", label: "\\", cornerTop: "|", width: 1, keycode: 42, code: "Backslash" },
  ],
  // Row 3: Home row
  [
    { id: "caps", label: "caps lock", width: 1.75, keycode: 57, code: "CapsLock", cornerAlign: "bl" },
    { id: "a", label: "A", width: 1, keycode: 0, code: "KeyA" },
    { id: "s", label: "S", width: 1, keycode: 1, code: "KeyS" },
    { id: "d", label: "D", width: 1, keycode: 2, code: "KeyD" },
    { id: "f", label: "F", width: 1, keycode: 3, code: "KeyF" },
    { id: "g", label: "G", width: 1, keycode: 5, code: "KeyG" },
    { id: "h", label: "H", width: 1, keycode: 4, code: "KeyH" },
    { id: "j", label: "J", width: 1, keycode: 38, code: "KeyJ" },
    { id: "k", label: "K", width: 1, keycode: 40, code: "KeyK" },
    { id: "l", label: "L", width: 1, keycode: 37, code: "KeyL" },
    { id: "semi", label: ";", cornerTop: ":", width: 1, keycode: 41, code: "Semicolon" },
    { id: "quote", label: "'", cornerTop: "\"", width: 1, keycode: 39, code: "Quote" },
    { id: "return", label: "return", width: 1.75, keycode: 36, code: "Enter", cornerAlign: "br" },
  ],
  // Row 4: Shift row
  [
    { id: "lshift", label: "shift", width: 2.25, keycode: 56, code: "ShiftLeft", cornerAlign: "bl" },
    { id: "z", label: "Z", width: 1, keycode: 6, code: "KeyZ" },
    { id: "x", label: "X", width: 1, keycode: 7, code: "KeyX" },
    { id: "c", label: "C", width: 1, keycode: 8, code: "KeyC" },
    { id: "v", label: "V", width: 1, keycode: 9, code: "KeyV" },
    { id: "b", label: "B", width: 1, keycode: 11, code: "KeyB" },
    { id: "n", label: "N", width: 1, keycode: 45, code: "KeyN" },
    { id: "m", label: "M", width: 1, keycode: 46, code: "KeyM" },
    { id: "comma", label: ",", cornerTop: "<", width: 1, keycode: 43, code: "Comma" },
    { id: "period", label: ".", cornerTop: ">", width: 1, keycode: 47, code: "Period" },
    { id: "slash", label: "/", cornerTop: "?", width: 1, keycode: 44, code: "Slash" },
    { id: "rshift", label: "shift", width: 2.25, keycode: 60, code: "ShiftRight", cornerAlign: "br" },
  ],
  // Row 5: Bottom row (inverted-T arrows rendered separately at right)
  [
    { id: "fn", label: "fn", sub: "icon", width: 1, keycode: 63, code: "Fn" },
    { id: "lctrl", label: "control", sub: "⌃", width: 1, keycode: 59, code: "ControlLeft" },
    { id: "lopt", label: "option", sub: "⌥", width: 1, keycode: 58, code: "AltLeft" },
    { id: "lcmd", label: "command", sub: "⌘", width: 1.25, keycode: 55, code: "MetaLeft" },
    { id: "space", label: "", width: 5.0, keycode: 49, code: "Space" },
    { id: "rcmd", label: "command", sub: "⌘", width: 1.25, keycode: 54, code: "MetaRight" },
    { id: "ropt", label: "option", sub: "⌥", width: 1, keycode: 61, code: "AltRight" },
  ],
];

const ARROW_KEYS: CleanKeyDef[] = [
  { id: "left", label: "◀", width: 1, keycode: 123, code: "ArrowLeft", col: 12.0 / 14.5, row: 5.65 / 6 },
  { id: "up", label: "▲", width: 1, keycode: 126, code: "ArrowUp", col: 13.0 / 14.5, row: 5.25 / 6 },
  { id: "down", label: "▼", width: 1, keycode: 125, code: "ArrowDown", col: 13.0 / 14.5, row: 5.75 / 6 },
  { id: "right", label: "▶", width: 1, keycode: 124, code: "ArrowRight", col: 14.0 / 14.5, row: 5.65 / 6 },
];

// Annotate normalized (col, row) coordinates for wave animations & demo sweeps
const ALL_KEYS: CleanKeyDef[] = (() => {
  const out: CleanKeyDef[] = [];
  RAW_ROWS.forEach((row, rIdx) => {
    let x = 0;
    for (const k of row) {
      k.col = (x + k.width * 0.5) / 14.5;
      k.row = (rIdx + 0.5) / 6;
      x += k.width;
      out.push(k);
    }
  });
  for (const a of ARROW_KEYS) out.push(a);
  return out;
})();

const CLEANABLE_KEYS = ALL_KEYS.filter((k) => !k.touchId);
const TOTAL_KEYS = CLEANABLE_KEYS.length; // 77 real keys

const KEYCODE_TO_ID = new Map<number, string>();
const CODE_TO_ID = new Map<string, string>();
const ID_TO_KEY = new Map<string, CleanKeyDef>();
for (const k of ALL_KEYS) {
  ID_TO_KEY.set(k.id, k);
  if (k.keycode >= 0) KEYCODE_TO_ID.set(k.keycode, k.id);
  if (k.code) CODE_TO_ID.set(k.code, k.id);
}

const TP_COLS = 24;
const TP_ROWS = 15;
const TP_CELLS = TP_COLS * TP_ROWS;
const TP_COMPLETE_THRESHOLD = 0.92;
const HOLD_UNLOCK_MS = 1000;

// Soft pentatonic crystalline chime (Web Audio — zero external assets)
const PENTATONIC_HZ = [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5, 1174.66, 1318.51];

function useCleanAudio(enabled: boolean) {
  const ctxRef = useRef<AudioContext | null>(null);
  const lastToneAt = useRef(0);

  const ensureCtx = useCallback(() => {
    if (!enabled) return null;
    if (!ctxRef.current) {
      const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      if (AudioCtx) ctxRef.current = new AudioCtx();
    }
    if (ctxRef.current?.state === "suspended") {
      ctxRef.current.resume().catch(() => {});
    }
    return ctxRef.current;
  }, [enabled]);

  const playTick = useCallback(
    (progressRatio: number) => {
      const now = performance.now();
      if (now - lastToneAt.current < 42) return;
      lastToneAt.current = now;
      const ctx = ensureCtx();
      if (!ctx) return;

      const idx = Math.min(
        PENTATONIC_HZ.length - 1,
        Math.floor(progressRatio * PENTATONIC_HZ.length)
      );
      const freq = PENTATONIC_HZ[idx] * (0.985 + Math.random() * 0.03);
      const t = ctx.currentTime;
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sine";
      osc.frequency.setValueAtTime(freq, t);
      osc.frequency.exponentialRampToValueAtTime(freq * 1.03, t + 0.08);
      gain.gain.setValueAtTime(0.0001, t);
      gain.gain.linearRampToValueAtTime(0.042, t + 0.01);
      gain.gain.exponentialRampToValueAtTime(0.0001, t + 0.14);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(t);
      osc.stop(t + 0.15);
    },
    [ensureCtx]
  );

  const playComplete = useCallback(() => {
    const ctx = ensureCtx();
    if (!ctx) return;
    const notes = [523.25, 659.25, 783.99, 987.77, 1174.66]; // Cmaj9 shimmer
    notes.forEach((freq, i) => {
      const t = ctx.currentTime + i * 0.055;
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(freq, t);
      gain.gain.setValueAtTime(0.0001, t);
      gain.gain.linearRampToValueAtTime(0.05, t + 0.025);
      gain.gain.exponentialRampToValueAtTime(0.0001, t + 0.72);
      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(t);
      osc.stop(t + 0.75);
    });
  }, [ensureCtx]);

  return { playTick, playComplete };
}

export interface CleanModeStudioProps {
  onExit: () => void;
  demo?: boolean;
  initialTheme?: "light" | "dark";
}

declare global {
  interface Window {
    __cleanModeDemoSetTime?: (tSec: number) => void;
  }
}

export function CleanModeStudio({ onExit, demo = false, initialTheme = "light" }: CleanModeStudioProps) {
  const [theme, setTheme] = useState<"light" | "dark">(initialTheme);
  const isLight = theme === "light";
  const isLightRef = useRef(isLight);
  isLightRef.current = isLight;

  const [keyWipes, setKeyWipes] = useState<Record<string, number>>({});
  const [pressedKeys, setPressedKeys] = useState<Record<string, boolean>>({});
  const [trackpadPct, setTrackpadPct] = useState(0);
  const [soundEnabled, setSoundEnabled] = useState(!demo);
  const [screenInspect, setScreenInspect] = useState(false);
  const [escHoldPct, setEscHoldPct] = useState(0);
  const [tapHint, setTapHint] = useState(false);
  const [osLockActive, setOsLockActive] = useState(true);
  const [streak, setStreak] = useState(0);
  const [elapsedSec, setElapsedSec] = useState(0);
  const [wavePhase, setWavePhase] = useState(-1); // >= 0 during 100% aurora wave
  const [celebrated, setCelebrated] = useState(false);

  const chassisRef = useRef<HTMLDivElement>(null);
  const fxCanvasRef = useRef<HTMLCanvasElement>(null);
  const tpCanvasRef = useRef<HTMLCanvasElement>(null);
  const keyElemRefs = useRef<Record<string, HTMLDivElement | null>>({});

  // Mutable animation & coverage state for 60fps canvas rendering without React re-render stalls
  const tpGridRef = useRef<Float32Array>(new Float32Array(TP_CELLS));
  const tpContactsRef = useRef<CleanTouchContact[]>([]);
  const particlesRef = useRef<SparkParticle[]>([]);
  const ripplesRef = useRef<RippleRing[]>([]);
  const clothPosRef = useRef<{ x: number; y: number; active: boolean; radius: number } | null>(null);
  const startedAtRef = useRef<number | null>(null);
  const completedAtRef = useRef<number | null>(null);
  const streakTimerRef = useRef<number | null>(null);
  const escDownAtRef = useRef<number | null>(null);
  const escTapTimesRef = useRef<number[]>([]);
  const pointerWipingKbRef = useRef(false);
  const pointerWipingTpRef = useRef(false);
  const demoPrevTimeRef = useRef<number>(-1);
  const keyWipesRef = useRef<Record<string, number>>({});
  const trackpadPctRef = useRef(0);

  const { playTick, playComplete } = useCleanAudio(soundEnabled && !demo);

  const cleanedKeyCount = useMemo(
    () => CLEANABLE_KEYS.reduce((acc, k) => acc + ((keyWipes[k.id] || 0) > 0 ? 1 : 0), 0),
    [keyWipes]
  );

  const kbPct = Math.round((cleanedKeyCount / TOTAL_KEYS) * 100);
  const totalPct =
    cleanedKeyCount >= TOTAL_KEYS && trackpadPct >= 100
      ? 100
      : Math.min(99, Math.round(kbPct * 0.65 + trackpadPct * 0.35));
  const isComplete = totalPct === 100;

  // Keep refs mirrored for callbacks
  keyWipesRef.current = keyWipes;
  trackpadPctRef.current = trackpadPct;

  const spawnKeyFX = useCallback((keyId: string, boost = false) => {
    const chassis = chassisRef.current;
    const el = keyElemRefs.current[keyId];
    if (!chassis || !el) return;
    const cr = chassis.getBoundingClientRect();
    const kr = el.getBoundingClientRect();
    const cx = kr.left - cr.left + kr.width / 2;
    const cy = kr.top - cr.top + kr.height / 2;

    ripplesRef.current.push({
      x: cx,
      y: cy,
      r: 8,
      maxR: boost ? 62 : 44,
      alpha: boost ? 0.8 : 0.55,
      color: boost ? "rgba(110, 231, 183, " : "rgba(56, 189, 248, ",
    });

    const count = boost ? 9 : 5;
    for (let i = 0; i < count; i++) {
      const ang = (Math.PI * 2 * i) / count + (Math.random() - 0.5) * 0.5;
      const spd = 0.9 + Math.random() * (boost ? 2.4 : 1.7);
      const hues: SparkParticle["hue"][] = ["emerald", "cyan", "mint", "gold"];
      particlesRef.current.push({
        x: cx + (Math.random() - 0.5) * kr.width * 0.5,
        y: cy + (Math.random() - 0.5) * kr.height * 0.4,
        vx: Math.cos(ang) * spd,
        vy: Math.sin(ang) * spd - 0.4,
        life: 0,
        maxLife: 24 + Math.random() * 18,
        size: 1.5 + Math.random() * 2.1,
        hue: hues[i % (boost ? 4 : 3)],
      });
    }
  }, []);

  const spawnTrackpadFX = useCallback((nx: number, ny: number) => {
    const chassis = chassisRef.current;
    const tp = tpCanvasRef.current;
    if (!chassis || !tp) return;
    const cr = chassis.getBoundingClientRect();
    const tr = tp.getBoundingClientRect();
    const cx = tr.left - cr.left + nx * tr.width;
    const cy = tr.top - cr.top + ny * tr.height;

    if (particlesRef.current.length < 180) {
      for (let i = 0; i < 2; i++) {
        const ang = Math.random() * Math.PI * 2;
        const spd = 0.5 + Math.random() * 1.3;
        particlesRef.current.push({
          x: cx + (Math.random() - 0.5) * 18,
          y: cy + (Math.random() - 0.5) * 14,
          vx: Math.cos(ang) * spd,
          vy: Math.sin(ang) * spd - 0.35,
          life: 0,
          maxLife: 20 + Math.random() * 16,
          size: 1.3 + Math.random() * 1.9,
          hue: i % 2 === 0 ? "cyan" : "emerald",
        });
      }
    }
  }, []);

  const markKeyWiped = useCallback(
    (keyId: string, withPressPulse = true) => {
      if (!ID_TO_KEY.has(keyId) || keyId === "touchid") return;
      if (startedAtRef.current === null) startedAtRef.current = performance.now();

      const prevCount = keyWipesRef.current[keyId] || 0;
      const nextCount = Math.min(3, prevCount + 1);
      setKeyWipes((prev) => {
        if ((prev[keyId] || 0) >= 3) return prev;
        return { ...prev, [keyId]: nextCount };
      });

      if (withPressPulse) {
        setPressedKeys((prev) => ({ ...prev, [keyId]: true }));
        window.setTimeout(() => {
          setPressedKeys((prev) => {
            if (!prev[keyId]) return prev;
            const copy = { ...prev };
            delete copy[keyId];
            return copy;
          });
        }, 125);
      }

      if (prevCount === 0) {
        spawnKeyFX(keyId, true);
        setStreak((s) => s + 1);
        if (streakTimerRef.current) window.clearTimeout(streakTimerRef.current);
        streakTimerRef.current = window.setTimeout(() => setStreak(0), 1600);
        const approxRatio = Math.min(1, (Object.keys(keyWipesRef.current).length + 1) / TOTAL_KEYS);
        playTick(approxRatio);
      } else {
        spawnKeyFX(keyId, false);
      }
    },
    [playTick, spawnKeyFX]
  );

  const wipeTrackpadAt = useCallback(
    (nx: number, ny: number, radiusNorm = 0.145) => {
      if (startedAtRef.current === null) startedAtRef.current = performance.now();
      const grid = tpGridRef.current;
      const gxCenter = nx * TP_COLS;
      const gyCenter = ny * TP_ROWS;
      const rx = radiusNorm * TP_COLS;
      const ry = radiusNorm * TP_ROWS * 1.45;
      const minX = Math.max(0, Math.floor(gxCenter - rx - 1));
      const maxX = Math.min(TP_COLS - 1, Math.ceil(gxCenter + rx + 1));
      const minY = Math.max(0, Math.floor(gyCenter - ry - 1));
      const maxY = Math.min(TP_ROWS - 1, Math.ceil(gyCenter + ry + 1));

      let gained = false;
      for (let y = minY; y <= maxY; y++) {
        for (let x = minX; x <= maxX; x++) {
          const dx = (x + 0.5 - gxCenter) / rx;
          const dy = (y + 0.5 - gyCenter) / ry;
          const dist2 = dx * dx + dy * dy;
          if (dist2 <= 1.0) {
            const idx = y * TP_COLS + x;
            const falloff = 1 - Math.sqrt(dist2);
            const next = Math.min(1, grid[idx] + 0.55 + falloff * 0.65);
            if (next > grid[idx] + 0.05) gained = true;
            grid[idx] = next;
          }
        }
      }

      if (gained) {
        let sum = 0;
        for (let i = 0; i < TP_CELLS; i++) {
          sum += grid[i] >= 0.45 ? 1 : grid[i];
        }
        const ratio = sum / TP_CELLS;
        const pct = ratio >= TP_COMPLETE_THRESHOLD ? 100 : Math.min(99, Math.round((ratio / TP_COMPLETE_THRESHOLD) * 100));
        if (pct === 100) {
          grid.fill(1);
        }
        if (pct !== trackpadPctRef.current) {
          setTrackpadPct(pct);
          if (pct % 6 === 0 || pct === 100) {
            playTick(0.65 + (pct / 100) * 0.35);
          }
        }
        spawnTrackpadFX(nx, ny);
      }
    },
    [playTick, spawnTrackpadFX]
  );

  const resetSession = useCallback(() => {
    setKeyWipes({});
    setPressedKeys({});
    setTrackpadPct(0);
    setStreak(0);
    setElapsedSec(0);
    setCelebrated(false);
    setWavePhase(-1);
    tpGridRef.current.fill(0);
    tpContactsRef.current = [];
    particlesRef.current = [];
    ripplesRef.current = [];
    startedAtRef.current = null;
    completedAtRef.current = null;
  }, []);

  // Trigger 100% SPOTLESS finale celebration
  useEffect(() => {
    if (isComplete && !celebrated) {
      setCelebrated(true);
      completedAtRef.current = performance.now();
      playComplete();

      // Burst starlight sparkles across the chassis
      const chassis = chassisRef.current;
      if (chassis) {
        const cr = chassis.getBoundingClientRect();
        const hues: SparkParticle["hue"][] = ["emerald", "cyan", "mint", "gold"];
        for (let i = 0; i < 64; i++) {
          particlesRef.current.push({
            x: cr.width * (0.08 + Math.random() * 0.84),
            y: cr.height * (0.14 + Math.random() * 0.72),
            vx: (Math.random() - 0.5) * 2.6,
            vy: -0.8 - Math.random() * 2.4,
            life: 0,
            maxLife: 42 + Math.random() * 34,
            size: 1.8 + Math.random() * 2.8,
            hue: hues[i % hues.length],
          });
        }
      }

      if (!demo) {
        let step = 0;
        const id = window.setInterval(() => {
          step += 0.045;
          if (step > 1.35) {
            setWavePhase(-1);
            window.clearInterval(id);
          } else {
            setWavePhase(step);
          }
        }, 28);
        return () => window.clearInterval(id);
      }
    }
  }, [celebrated, demo, isComplete, playComplete]);

  // Elapsed timer while cleaning (real mode)
  useEffect(() => {
    if (demo) return;
    const id = window.setInterval(() => {
      if (startedAtRef.current !== null && completedAtRef.current === null) {
        setElapsedSec((performance.now() - startedAtRef.current) / 1000);
      }
    }, 100);
    return () => window.clearInterval(id);
  }, [demo]);

  // Keep latest callbacks in a stable ref so Tauri + DOM listeners mount ONCE and NEVER drop events.
  const callbacksRef = useRef({
    onExit,
    markKeyWiped,
    wipeTrackpadAt,
    resetSession,
  });
  callbacksRef.current = { onExit, markKeyWiped, wipeTrackpadAt, resetSession };

  // Poll OS-level CGEventTap status so we clearly show if Accessibility permission is needed
  useEffect(() => {
    if (demo || !isTauriRuntime()) return;
    let disposed = false;
    const poll = () => {
      api
        .isKeyboardTapActive()
        .then((active) => {
          if (!disposed) setOsLockActive(active);
        })
        .catch(() => {});
    };
    poll();
    const id = window.setInterval(poll, 1800);
    return () => {
      disposed = true;
      window.clearInterval(id);
    };
  }, [demo]);

  // Esc hold progress loop (real mode)
  useEffect(() => {
    if (demo) return;
    let raf = 0;
    const tick = () => {
      const now = performance.now();
      if (escDownAtRef.current !== null) {
        const p = Math.min(1, (now - escDownAtRef.current) / HOLD_UNLOCK_MS);
        setEscHoldPct(p);
        if (p >= 1) {
          escDownAtRef.current = null;
          escTapTimesRef.current = [];
          setEscHoldPct(0);
          callbacksRef.current.onExit();
          return;
        }
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [demo]);

  // Native Tauri CGEventTap + MultitouchSupport hardware listeners (registered ONCE on mount)
  useEffect(() => {
    if (demo || !isTauriRuntime()) return;
    let disposed = false;
    const unlisteners: Array<() => void> = [];

    const register = (p: Promise<() => void>) => {
      p.then((u) => {
        if (disposed) u();
        else unlisteners.push(u);
      }).catch(() => {});
    };

    register(
      listen<CleanModeKeyPayload>("clean_mode:key", (event) => {
        const { keycode, is_up, unlock_triggered } = event.payload;
        if (unlock_triggered) {
          escDownAtRef.current = null;
          escTapTimesRef.current = [];
          setEscHoldPct(0);
          callbacksRef.current.onExit();
          return;
        }
        const keyId = KEYCODE_TO_ID.get(keycode);
        if (keycode === 53) {
          if (!is_up) {
            const now = performance.now();
            if (escDownAtRef.current === null) escDownAtRef.current = now;
            escTapTimesRef.current = escTapTimesRef.current.filter((t) => now - t <= 1200);
            escTapTimesRef.current.push(now);
            if (escTapTimesRef.current.length >= 3) {
              escDownAtRef.current = null;
              escTapTimesRef.current = [];
              setEscHoldPct(0);
              callbacksRef.current.onExit();
              return;
            }
            callbacksRef.current.markKeyWiped("esc", false);
            setPressedKeys((prev) => ({ ...prev, esc: true }));
          } else {
            if (escDownAtRef.current !== null && performance.now() - escDownAtRef.current < 750) {
              setTapHint(true);
              window.setTimeout(() => setTapHint(false), 1800);
            }
            escDownAtRef.current = null;
            setEscHoldPct(0);
            setPressedKeys((prev) => {
              const copy = { ...prev };
              delete copy.esc;
              return copy;
            });
          }
          return;
        }

        if (keyId) {
          if (!is_up) {
            callbacksRef.current.markKeyWiped(keyId, false);
            setPressedKeys((prev) => ({ ...prev, [keyId]: true }));
          } else {
            setPressedKeys((prev) => {
              const copy = { ...prev };
              delete copy[keyId];
              return copy;
            });
          }
        }
      })
    );

    register(
      listen<CleanTouchContact[]>("clean_mode:touch", (event) => {
        const contacts = event.payload || [];
        tpContactsRef.current = contacts;
        for (const c of contacts) {
          const radius = Math.min(0.24, Math.max(0.11, (c.size || 1.2) * 0.085));
          callbacksRef.current.wipeTrackpadAt(c.x, c.y, radius);
        }
      })
    );

    register(
      listen<boolean>("clean_mode:session_start", () => {
        callbacksRef.current.resetSession();
      })
    );

    return () => {
      disposed = true;
      unlisteners.forEach((u) => u());
    };
  }, [demo]);

  // Browser / fallback keyboard listener (registered ONCE on mount)
  useEffect(() => {
    if (demo) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      const keyId = CODE_TO_ID.get(e.code);
      if (e.code === "Escape") {
        if (!e.repeat) {
          const now = performance.now();
          if (escDownAtRef.current === null) escDownAtRef.current = now;
          escTapTimesRef.current = escTapTimesRef.current.filter((t) => now - t <= 1200);
          escTapTimesRef.current.push(now);
          if (escTapTimesRef.current.length >= 3) {
            escDownAtRef.current = null;
            escTapTimesRef.current = [];
            setEscHoldPct(0);
            callbacksRef.current.onExit();
            return;
          }
          callbacksRef.current.markKeyWiped("esc", false);
          setPressedKeys((prev) => ({ ...prev, esc: true }));
        }
        return;
      }
      if (keyId && !e.repeat) {
        callbacksRef.current.markKeyWiped(keyId, false);
        setPressedKeys((prev) => ({ ...prev, [keyId]: true }));
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.code === "Escape") {
        if (escDownAtRef.current !== null && performance.now() - escDownAtRef.current < 750) {
          setTapHint(true);
          window.setTimeout(() => setTapHint(false), 1800);
        }
        escDownAtRef.current = null;
        setEscHoldPct(0);
        setPressedKeys((prev) => {
          const copy = { ...prev };
          delete copy.esc;
          return copy;
        });
        return;
      }
      const keyId = CODE_TO_ID.get(e.code);
      if (keyId) {
        setPressedKeys((prev) => {
          const copy = { ...prev };
          delete copy[keyId];
          return copy;
        });
      }
    };
    window.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("keyup", onKeyUp, true);
    return () => {
      window.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("keyup", onKeyUp, true);
    };
  }, [demo]);

  // Render function for both Trackpad Wipe Canvas & FX Particle/Cloth Canvas
  const renderCanvases = useCallback((dtFactor = 1) => {
    // --- 1. Force Touch Trackpad Canvas ---
    const tpCanvas = tpCanvasRef.current;
    if (tpCanvas) {
      const rect = tpCanvas.getBoundingClientRect();
      const dpr = Math.min(2, window.devicePixelRatio || 2);
      const targetW = Math.max(1, Math.round(rect.width * dpr));
      const targetH = Math.max(1, Math.round(rect.height * dpr));
      if (tpCanvas.width !== targetW || tpCanvas.height !== targetH) {
        tpCanvas.width = targetW;
        tpCanvas.height = targetH;
      }
      const ctx = tpCanvas.getContext("2d");
      if (ctx) {
        ctx.save();
        ctx.scale(dpr, dpr);
        const w = rect.width;
        const h = rect.height;
        const light = isLightRef.current;

        // Clean glass base underneath (mint-emerald studio mirror in light mode, obsidian-emerald in dark mode)
        const baseGrad = ctx.createLinearGradient(0, 0, w, h);
        if (light) {
          baseGrad.addColorStop(0, "#d1fae5");
          baseGrad.addColorStop(0.52, "#ecfdf5");
          baseGrad.addColorStop(1, "#e0f2fe");
        } else {
          baseGrad.addColorStop(0, "#102824");
          baseGrad.addColorStop(0.5, "#0b1a1c");
          baseGrad.addColorStop(1, "#0d2226");
        }
        ctx.fillStyle = baseGrad;
        ctx.fillRect(0, 0, w, h);

        // Subtle diagonal mirror sheen on clean glass
        const sheen = ctx.createLinearGradient(0, 0, w, h);
        if (light) {
          sheen.addColorStop(0, "rgba(255, 255, 255, 0.55)");
          sheen.addColorStop(0.45, "rgba(16, 185, 129, 0.14)");
          sheen.addColorStop(1, "rgba(14, 165, 233, 0.16)");
        } else {
          sheen.addColorStop(0, "rgba(167, 243, 208, 0.12)");
          sheen.addColorStop(0.45, "rgba(56, 189, 248, 0.05)");
          sheen.addColorStop(1, "rgba(52, 211, 153, 0.14)");
        }
        ctx.fillStyle = sheen;
        ctx.fillRect(0, 0, w, h);

        // Draw frosted dust cells smoothly (erased wherever grid[i] -> 1)
        const grid = tpGridRef.current;
        const cw = w / TP_COLS;
        const ch = h / TP_ROWS;

        for (let y = 0; y < TP_ROWS; y++) {
          for (let x = 0; x < TP_COLS; x++) {
            const cleaned = grid[y * TP_COLS + x];
            const dust = 1 - cleaned;
            const px = x * cw;
            const py = y * ch;

            if (dust > 0.02) {
              // Matte frosted dust film
              ctx.fillStyle = light
                ? `rgba(205, 213, 224, ${dust * 0.96})`
                : `rgba(34, 38, 48, ${dust * 0.92})`;
              ctx.fillRect(px - 0.5, py - 0.5, cw + 1, ch + 1);

              // Subtle dust micro-dot indicator showing missed spots
              ctx.fillStyle = light
                ? `rgba(71, 85, 105, ${dust * 0.36})`
                : `rgba(203, 213, 225, ${dust * 0.28})`;
              ctx.beginPath();
              ctx.arc(px + cw * 0.5, py + ch * 0.5, 1.35, 0, Math.PI * 2);
              ctx.fill();
            } else {
              // Tiny gleaming emerald precision glint on spotless cells
              ctx.fillStyle = light ? "rgba(5, 150, 105, 0.28)" : "rgba(110, 231, 183, 0.16)";
              ctx.beginPath();
              ctx.arc(px + cw * 0.5, py + ch * 0.5, 1.05, 0, Math.PI * 2);
              ctx.fill();
            }
          }
        }

        // Render live hardware Multitouch / cloth contact halos
        for (const c of tpContactsRef.current) {
          const cx = c.x * w;
          const cy = c.y * h;
          const rad = Math.max(18, Math.min(44, (c.size || 1.2) * 20));
          const halo = ctx.createRadialGradient(cx, cy, 2, cx, cy, rad);
          if (light) {
            halo.addColorStop(0, "rgba(16, 185, 129, 0.52)");
            halo.addColorStop(0.45, "rgba(14, 165, 233, 0.28)");
            halo.addColorStop(1, "rgba(14, 165, 233, 0)");
          } else {
            halo.addColorStop(0, "rgba(167, 243, 208, 0.55)");
            halo.addColorStop(0.45, "rgba(56, 189, 248, 0.28)");
            halo.addColorStop(1, "rgba(56, 189, 248, 0)");
          }
          ctx.fillStyle = halo;
          ctx.beginPath();
          ctx.arc(cx, cy, rad, 0, Math.PI * 2);
          ctx.fill();

          ctx.strokeStyle = light ? "rgba(2, 132, 199, 0.78)" : "rgba(125, 211, 252, 0.72)";
          ctx.lineWidth = 1.5;
          ctx.beginPath();
          ctx.arc(cx, cy, rad * 0.52, 0, Math.PI * 2);
          ctx.stroke();
        }

        ctx.restore();
      }
    }

    // --- 2. Chassis FX Canvas (Particles, Ripples & Demo Microfiber Cloth Aura) ---
    const fxCanvas = fxCanvasRef.current;
    if (fxCanvas) {
      const rect = fxCanvas.getBoundingClientRect();
      const dpr = Math.min(2, window.devicePixelRatio || 2);
      const targetW = Math.max(1, Math.round(rect.width * dpr));
      const targetH = Math.max(1, Math.round(rect.height * dpr));
      if (fxCanvas.width !== targetW || fxCanvas.height !== targetH) {
        fxCanvas.width = targetW;
        fxCanvas.height = targetH;
      }
      const ctx = fxCanvas.getContext("2d");
      if (ctx) {
        ctx.save();
        ctx.scale(dpr, dpr);
        ctx.clearRect(0, 0, rect.width, rect.height);

        // Update & draw ripples
        const nextRipples: RippleRing[] = [];
        for (const rp of ripplesRef.current) {
          rp.r += 2.6 * dtFactor;
          rp.alpha -= 0.032 * dtFactor;
          if (rp.alpha > 0.02 && rp.r < rp.maxR) {
            ctx.strokeStyle = `${rp.color}${rp.alpha.toFixed(3)})`;
            ctx.lineWidth = 1.6;
            ctx.beginPath();
            ctx.arc(rp.x, rp.y, rp.r, 0, Math.PI * 2);
            ctx.stroke();
            nextRipples.push(rp);
          }
        }
        ripplesRef.current = nextRipples;

        // Update & draw sparkle particles
        const light = isLightRef.current;
        const nextParticles: SparkParticle[] = [];
        for (const p of particlesRef.current) {
          p.life += dtFactor;
          p.x += p.vx * dtFactor;
          p.y += p.vy * dtFactor;
          p.vx *= 0.96;
          p.vy = p.vy * 0.96 + 0.015 * dtFactor;
          if (p.life < p.maxLife) {
            const t = 1 - p.life / p.maxLife;
            const colorMap: Record<SparkParticle["hue"], string> = light
              ? {
                  emerald: `rgba(5, 150, 105, ${t})`,
                  cyan: `rgba(2, 132, 199, ${t})`,
                  mint: `rgba(16, 185, 129, ${t})`,
                  gold: `rgba(217, 119, 6, ${t})`,
                }
              : {
                  emerald: `rgba(52, 211, 153, ${t})`,
                  cyan: `rgba(56, 189, 248, ${t})`,
                  mint: `rgba(167, 243, 208, ${t})`,
                  gold: `rgba(253, 230, 138, ${t})`,
                };
            ctx.fillStyle = colorMap[p.hue];
            // 4-point diamond star sparkle
            const s = p.size * (0.45 + 0.55 * t);
            ctx.beginPath();
            ctx.moveTo(p.x, p.y - s * 1.4);
            ctx.lineTo(p.x + s * 0.45, p.y - s * 0.45);
            ctx.lineTo(p.x + s * 1.4, p.y);
            ctx.lineTo(p.x + s * 0.45, p.y + s * 0.45);
            ctx.lineTo(p.x, p.y + s * 1.4);
            ctx.lineTo(p.x - s * 0.45, p.y + s * 0.45);
            ctx.lineTo(p.x - s * 1.4, p.y);
            ctx.lineTo(p.x - s * 0.45, p.y - s * 0.45);
            ctx.closePath();
            ctx.fill();
            nextParticles.push(p);
          }
        }
        particlesRef.current = nextParticles;

        // Subtle luminous microfiber wipe glow aura (demo showcase mode)
        const cloth = clothPosRef.current;
        if (cloth && cloth.active) {
          const g = ctx.createRadialGradient(cloth.x, cloth.y, 4, cloth.x, cloth.y, cloth.radius);
          if (light) {
            g.addColorStop(0, "rgba(255, 255, 255, 0.56)");
            g.addColorStop(0.32, "rgba(14, 165, 233, 0.28)");
            g.addColorStop(0.68, "rgba(16, 185, 129, 0.14)");
            g.addColorStop(1, "rgba(16, 185, 129, 0)");
          } else {
            g.addColorStop(0, "rgba(236, 253, 245, 0.42)");
            g.addColorStop(0.32, "rgba(56, 189, 248, 0.24)");
            g.addColorStop(0.68, "rgba(52, 211, 153, 0.11)");
            g.addColorStop(1, "rgba(52, 211, 153, 0)");
          }
          ctx.fillStyle = g;
          ctx.beginPath();
          ctx.arc(cloth.x, cloth.y, cloth.radius, 0, Math.PI * 2);
          ctx.fill();

          ctx.strokeStyle = light ? "rgba(2, 132, 199, 0.55)" : "rgba(186, 230, 253, 0.45)";
          ctx.lineWidth = 1.35;
          ctx.beginPath();
          ctx.arc(cloth.x, cloth.y, cloth.radius * 0.42, 0, Math.PI * 2);
          ctx.stroke();
        }

        ctx.restore();
      }
    }
  }, []);

  // 60fps canvas animation loop (real interactive mode)
  useEffect(() => {
    if (demo) return;
    let raf = 0;
    const loop = () => {
      renderCanvases(1);
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [demo, renderCanvases]);

  // Deterministic Showcase Demo Controller (?view=clean_mode&demo=1)
  // Drives a choreographed 7.4s wipe across the real MacBook keyboard + Force Touch trackpad
  // with zero dropped frames when stepped via window.__cleanModeDemoSetTime(tSec).
  useEffect(() => {
    if (!demo) return;

    // Choreographed S-curve path over the 6 keyboard rows (t = 0.45..4.15s)
    // followed by figure-8 wipe over the Force Touch trackpad (t = 4.20..5.75s)
    // followed by 100% SPOTLESS aurora celebration finale (t = 5.75..7.40s)
    const stepTo = (t: number) => {
      const prevT = demoPrevTimeRef.current;
      const dt = prevT < 0 ? 1 / 30 : Math.max(0.001, t - prevT);
      demoPrevTimeRef.current = t;

      if (t <= 0.02) {
        resetSession();
        clothPosRef.current = null;
        tpContactsRef.current = [];
        setWavePhase(-1);
        renderCanvases(1);
        return;
      }

      setElapsedSec(Math.min(t, 5.75));
      const chassis = chassisRef.current;
      const tp = tpCanvasRef.current;
      if (!chassis || !tp) return;
      const cr = chassis.getBoundingClientRect();

      if (t >= 0.4 && t <= 4.15) {
        // 3 wide horizontal S-passes covering all 6 rows cleanly
        const u = (t - 0.4) / (4.15 - 0.4); // 0..1
        const pass = u * 3;
        const passIdx = Math.min(2, Math.floor(pass));
        const local = pass - passIdx;
        const dir = passIdx % 2 === 0 ? 1 : -1;
        const nx = dir === 1 ? 0.03 + local * 0.94 : 0.97 - local * 0.94;
        const ny = (passIdx * 2 + 1) / 6 + Math.sin(local * Math.PI * 2) * 0.055;

        // Map normalized keyboard coordinates to chassis pixels
        const kbWell = chassis.querySelector(".cm-kb-well") as HTMLElement | null;
        if (kbWell) {
          const kr = kbWell.getBoundingClientRect();
          const cx = kr.left - cr.left + nx * kr.width;
          const cy = kr.top - cr.top + ny * kr.height;
          clothPosRef.current = { x: cx, y: cy, active: true, radius: 74 };

          // Wipe any keycap within microfiber cloth footprint
          const newlyPressed: Record<string, boolean> = {};
          const newlyWiped: string[] = [];
          for (const k of CLEANABLE_KEYS) {
            const el = keyElemRefs.current[k.id];
            if (!el) continue;
            const r = el.getBoundingClientRect();
            const kx = r.left - cr.left + r.width / 2;
            const ky = r.top - cr.top + r.height / 2;
            const d = Math.hypot(kx - cx, ky - cy);
            if (d < 66) {
              newlyPressed[k.id] = true;
              if ((keyWipesRef.current[k.id] || 0) < 2) {
                newlyWiped.push(k.id);
              }
            }
          }
          // Guarantee 100% of keyboard keys get cleaned by end of pass
          if (u > 0.94) {
            for (const k of CLEANABLE_KEYS) {
              if ((keyWipesRef.current[k.id] || 0) === 0) newlyWiped.push(k.id);
            }
          }
          setPressedKeys(newlyPressed);
          if (newlyWiped.length > 0) {
            const nextMap = { ...keyWipesRef.current };
            for (const id of newlyWiped) {
              const prevC = nextMap[id] || 0;
              nextMap[id] = Math.min(2, prevC + 1);
              if (prevC === 0) {
                spawnKeyFX(id, true);
              }
            }
            keyWipesRef.current = nextMap;
            setKeyWipes(nextMap);
            setStreak(Math.min(77, Object.keys(nextMap).length));
          }
        }
        tpContactsRef.current = [];
      } else if (t > 4.15 && t <= 5.75) {
        // Ensure all 77 keys are cleaned & unpressed
        setPressedKeys({});
        const u = (t - 4.15) / (5.75 - 4.15); // 0..1
        // Smooth progressive 3-pass S-sweep across the Force Touch trackpad (hits 100% right at u ~ 0.96)
        const pass = u * 3;
        const pIdx = Math.min(2, Math.floor(pass));
        const loc = pass - pIdx;
        const dir = pIdx % 2 === 0 ? 1 : -1;
        const c1x = dir === 1 ? 0.08 + loc * 0.84 : 0.92 - loc * 0.84;
        const c1y = 0.16 + (pIdx + loc * 0.35) * 0.29 + Math.sin(loc * Math.PI * 2) * 0.04;
        const c2x = Math.max(0.06, Math.min(0.94, c1x - dir * 0.11));
        const c2y = Math.max(0.08, Math.min(0.92, c1y + 0.11));

        tpContactsRef.current = [
          { id: 1, x: c1x, y: Math.min(0.92, c1y), size: 1.45, major_axis: 14, minor_axis: 11, angle: 0 },
          { id: 2, x: c2x, y: c2y, size: 1.25, major_axis: 12, minor_axis: 10, angle: 0 },
        ];
        wipeTrackpadAt(c1x, Math.min(0.92, c1y), 0.155);
        wipeTrackpadAt(c2x, c2y, 0.145);

        if (u > 0.95) {
          tpGridRef.current.fill(1);
          setTrackpadPct(100);
        }

        const tr = tp.getBoundingClientRect();
        clothPosRef.current = {
          x: tr.left - cr.left + c1x * tr.width,
          y: tr.top - cr.top + Math.min(0.92, c1y) * tr.height,
          active: true,
          radius: 62,
        };
      } else if (t > 5.75) {
        // 100% SPOTLESS celebration wave!
        clothPosRef.current = null;
        tpContactsRef.current = [];
        setPressedKeys({});
        setStreak(0);
        const wProg = (t - 5.75) / 1.1;
        setWavePhase(wProg <= 1.3 ? wProg : -1);
      }

      renderCanvases(Math.min(2, dt * 60));
    };

    window.__cleanModeDemoSetTime = stepTo;
    // Initial render at t=0
    stepTo(0);

    return () => {
      delete window.__cleanModeDemoSetTime;
    };
  }, [demo, renderCanvases, resetSession, spawnKeyFX, wipeTrackpadAt]);

  // Pointer helpers for Trackpad & Keyboard fallback wiping
  const handleTrackpadPointer = (e: React.PointerEvent<HTMLDivElement>, active: boolean) => {
    if (demo) return;
    const rect = e.currentTarget.getBoundingClientRect();
    const nx = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const ny = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
    if (active) {
      tpContactsRef.current = [
        { id: 99, x: nx, y: ny, size: 1.35, major_axis: 12, minor_axis: 12, angle: 0 },
      ];
      wipeTrackpadAt(nx, ny, 0.16);
    } else {
      tpContactsRef.current = [];
    }
  };

  // Touch ID automatically lights up once adjacent top-right keys (F12 or delete) are cleaned
  const touchIdClean = (keyWipes["f12"] || 0) > 0 || (keyWipes["delete"] || 0) > 0 || isComplete;

  const formatTimer = (sec: number) => {
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  };

  const renderKeyCap = (k: CleanKeyDef, rowIndex: number, extraStyle?: React.CSSProperties) => {
    const wipes = k.touchId ? (touchIdClean ? 2 : 0) : keyWipes[k.id] || 0;
    const isPressed = !!pressedKeys[k.id];
    const inWave =
      wavePhase >= 0 &&
      k.col !== undefined &&
      k.row !== undefined &&
      Math.abs(k.col * 0.8 + k.row * 0.25 - wavePhase) < 0.14;

    const cls = [
      "cm-key",
      rowIndex === 0 ? "cm-key-fn" : "cm-key-std",
      wipes >= 2 ? "is-buffed" : wipes === 1 ? "is-clean" : "",
      isPressed ? "is-pressed" : "",
      inWave ? "is-wave" : "",
    ]
      .filter(Boolean)
      .join(" ");

    return (
      <div
        key={k.id}
        ref={(el) => {
          keyElemRefs.current[k.id] = el;
        }}
        className={cls}
        style={{
          flex: k.width,
          ...extraStyle,
        }}
        onPointerDown={() => {
          if (demo) return;
          pointerWipingKbRef.current = true;
          markKeyWiped(k.id);
        }}
        onPointerEnter={(e) => {
          if (demo) return;
          if (pointerWipingKbRef.current || e.buttons === 1) {
            markKeyWiped(k.id);
          }
        }}
      >
        {/* Esc key radial unlock progress highlight */}
        {k.id === "esc" && escHoldPct > 0 && (
          <div
            style={{
              position: "absolute",
              inset: 0,
              background: `linear-gradient(90deg, rgba(56,189,248,0.45) ${escHoldPct * 100}%, transparent ${escHoldPct * 100}%)`,
              pointerEvents: "none",
            }}
          />
        )}

        {k.touchId ? (
          <div className="cm-touchid-ring" />
        ) : k.cornerAlign ? (
          <span className={`cm-key-corner ${k.cornerAlign}`}>{k.label}</span>
        ) : k.cornerTop ? (
          <>
            <span className="cm-key-corner top">{k.cornerTop}</span>
            <span className="cm-key-label" style={{ marginTop: 10 }}>
              {k.label}
            </span>
          </>
        ) : k.sub === "icon" ? (
          <>
            <span className="cm-key-label small" style={{ display: "inline-flex", alignItems: "center" }}>
              <FnGlyph id={k.id} />
            </span>
            <span className="cm-key-sub">{k.label}</span>
          </>
        ) : k.sub ? (
          <>
            <span className="cm-key-label small">{k.sub}</span>
            <span className="cm-key-sub">{k.label}</span>
          </>
        ) : (
          <span className={`cm-key-label ${k.label.length > 2 ? "small" : ""}`}>{k.label}</span>
        )}
      </div>
    );
  };

  // Ambient aura shifts smoothly from cool sky (0%) -> vibrant teal (50%) -> lush emerald (100%)
  const glowRatio = totalPct / 100;
  const ambientBg = isLight
    ? isComplete
      ? "radial-gradient(ellipse 68% 58% at 50% 48%, rgba(16, 185, 129, 0.16) 0%, rgba(14, 165, 233, 0.09) 45%, rgba(247, 249, 252, 0) 76%)"
      : `radial-gradient(ellipse 66% 56% at 50% 48%, rgba(${Math.round(14 + glowRatio * 2)}, ${Math.round(
          145 + glowRatio * 40
        )}, ${Math.round(233 - glowRatio * 104)}, ${(0.08 + glowRatio * 0.07).toFixed(3)}) 0%, rgba(247, 249, 252, 0) 74%)`
    : isComplete
      ? "radial-gradient(ellipse 68% 58% at 50% 48%, rgba(16, 185, 129, 0.24) 0%, rgba(56, 189, 248, 0.11) 42%, rgba(6, 7, 10, 0) 76%)"
      : `radial-gradient(ellipse 66% 56% at 50% 48%, rgba(${Math.round(14 + glowRatio * 8)}, ${Math.round(
          116 + glowRatio * 75
        )}, ${Math.round(218 - glowRatio * 78)}, ${(0.11 + glowRatio * 0.09).toFixed(3)}) 0%, rgba(6, 7, 10, 0) 74%)`;

  return (
    <div
      className={`cm-stage ${isLight ? "cm-light" : ""} ${demo ? "cm-demo" : ""}`}
      onPointerUp={() => {
        pointerWipingKbRef.current = false;
        pointerWipingTpRef.current = false;
      }}
    >
      <div
        className="cm-ambient"
        style={{ background: ambientBg, opacity: screenInspect ? 0 : 1 }}
      />
      <div className="cm-ambient-grid" style={{ opacity: screenInspect ? 0 : 0.85 }} />

      {/* Minimal Keynote Header (Showcase Demo Mode only) */}
      {demo && (
        <div className="cm-demo-header">
          <div className="cm-demo-brand">
            <div
              style={{
                width: 30,
                height: 30,
                borderRadius: 9,
                background: "linear-gradient(135deg, #0ea5e9 0%, #10b981 100%)",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                boxShadow: "0 6px 18px rgba(16, 185, 129, 0.35)",
              }}
            >
              <Sparkles size={16} color="#ffffff" />
            </div>
            <div>
              <div className="cm-demo-title">SuperiorMac · Keyboard & Trackpad Clean Mode</div>
              <div className="cm-demo-sub">
                OS-level input lock · Live Force Touch multitouch wipe · 0 accidental clicks
              </div>
            </div>
          </div>
          <div className="cm-demo-badge">
            <ShieldCheck size={13} />
            Open Source · $0 Forever
          </div>
        </div>
      )}

      {/* Floating Glass Telemetry HUD */}
      <div className={`cm-hud ${isComplete ? "is-complete" : ""}`}>
        {!demo && !osLockActive && !isComplete ? (
          <button
            type="button"
            className="cm-lock-pill is-warn"
            title="macOS requires Accessibility permission to block system shortcuts during Clean Mode. Click to open System Settings."
            onClick={() => {
              api.openPrivacyPane("accessibility").catch(() => {});
              callbacksRef.current.onExit();
            }}
          >
            <Lock size={12.5} />
            <span>Grant Accessibility</span>
          </button>
        ) : (
          <div className={`cm-lock-pill ${isComplete ? "is-complete" : ""}`}>
            <span className="cm-lock-dot" />
            {isComplete ? (
              <>
                <Sparkles size={13} />
                <span>100% SPOTLESS</span>
              </>
            ) : (
              <>
                <Lock size={12.5} />
                <span>INPUT LOCKED</span>
              </>
            )}
          </div>
        )}

        <div className="cm-progress-cluster">
          <div className="cm-progress-meta">
            <div className="cm-progress-left">
              <span className="cm-metric-chip">
                <span className={`cm-metric-dot ${cleanedKeyCount >= TOTAL_KEYS ? "done" : ""}`} />
                Keys{" "}
                <strong>
                  {cleanedKeyCount}/{TOTAL_KEYS}
                </strong>
              </span>
              <span className="cm-metric-chip">
                <span className={`cm-metric-dot ${trackpadPct >= 100 ? "done" : ""}`} />
                Trackpad <strong>{trackpadPct}%</strong>
              </span>
              <span className="cm-metric-chip">{formatTimer(elapsedSec)}</span>
              {streak >= 6 && !isComplete && (
                <span className="cm-streak-chip">✦ {streak}x Streak</span>
              )}
            </div>
            <div className={`cm-pct ${isComplete ? "is-complete" : ""}`}>{totalPct}%</div>
          </div>

          <div className="cm-bar-track">
            <div className="cm-bar-fill" style={{ width: `${totalPct}%` }} />
          </div>
        </div>

        <div className="cm-hud-actions">
          {!demo && (
            <>
              <button
                type="button"
                className="cm-icon-btn"
                title={isLight ? "Switch to Space Black dark mode" : "Switch to Silver light mode"}
                onClick={() => setTheme((t) => (t === "light" ? "dark" : "light"))}
              >
                {isLight ? <Moon size={14.5} /> : <Sun size={14.5} />}
              </button>
              <button
                type="button"
                className={`cm-icon-btn ${soundEnabled ? "active" : ""}`}
                title={soundEnabled ? "Mute clean chimes" : "Enable clean chimes"}
                onClick={() => setSoundEnabled((v) => !v)}
              >
                {soundEnabled ? <Volume2 size={15} /> : <VolumeX size={15} />}
              </button>
              <button
                type="button"
                className={`cm-icon-btn ${screenInspect ? "active" : ""}`}
                title="OLED Screen-Wipe Blackout (inspect screen dust)"
                onClick={() => setScreenInspect((v) => !v)}
              >
                {screenInspect ? <Eye size={15} /> : <EyeOff size={15} />}
              </button>
              <button
                type="button"
                className="cm-icon-btn"
                title="Reset cleaning progress"
                onClick={resetSession}
              >
                <RotateCcw size={14} />
              </button>
            </>
          )}

          <button
            type="button"
            className="cm-unlock-btn"
            title="Click to exit Clean Mode immediately, or hold Esc (1s) / triple-tap Esc"
            onClick={() => {
              if (demo) return;
              callbacksRef.current.onExit();
            }}
          >
            <div
              className="cm-unlock-fill"
              style={{ width: `${escHoldPct * 100}%` }}
            />
            <span className="cm-unlock-label">
              <Unlock size={13} />
              {escHoldPct > 0 ? "Unlocking…" : demo ? "Hold Esc" : "Exit"}
            </span>
          </button>
        </div>
      </div>

      {/* Space Black MacBook Pro Unibody Deck */}
      <div className={`cm-deck-wrap ${screenInspect ? "is-screen-wipe" : ""}`}>
        <div ref={chassisRef} className={`cm-chassis ${isComplete ? "is-complete" : ""}`}>
          {isComplete && (
            <div
              className="cm-celebration-beam"
              style={
                demo
                  ? {
                      animation: "none",
                      transform: `translateX(${(-130 + Math.max(0, wavePhase) * 280).toFixed(1)}%) skewX(-22deg)`,
                      opacity: wavePhase >= 0 && wavePhase <= 1.25 ? Math.sin((wavePhase / 1.25) * Math.PI) * 0.95 : 0,
                    }
                  : undefined
              }
            />
          )}

          <div className="cm-upper-deck">
            <div className="cm-speaker" aria-hidden="true" />

            <div className="cm-kb-well">
              {RAW_ROWS.map((row, rIdx) => (
                <div key={rIdx} className="cm-kb-row">
                  {row.map((k) => renderKeyCap(k, rIdx))}
                  {rIdx === 5 && (
                    <div className="cm-arrows">
                      {renderKeyCap(ARROW_KEYS[0], 5, {
                        gridColumn: 1,
                        gridRow: 2,
                      })}
                      {renderKeyCap(ARROW_KEYS[1], 5, {
                        gridColumn: 2,
                        gridRow: 1,
                      })}
                      {renderKeyCap(ARROW_KEYS[2], 5, {
                        gridColumn: 2,
                        gridRow: 2,
                      })}
                      {renderKeyCap(ARROW_KEYS[3], 5, {
                        gridColumn: 3,
                        gridRow: 2,
                      })}
                    </div>
                  )}
                </div>
              ))}
            </div>

            <div className="cm-speaker" aria-hidden="true" />
          </div>

          {/* Force Touch Glass Trackpad */}
          <div className="cm-trackpad-row">
            <div className={`cm-trackpad-bezel ${trackpadPct >= 100 ? "is-clean" : ""}`}>
              <div
                className="cm-trackpad-inner"
                onPointerDown={(e) => {
                  pointerWipingTpRef.current = true;
                  handleTrackpadPointer(e, true);
                }}
                onPointerMove={(e) => {
                  if (pointerWipingTpRef.current || e.buttons === 1) {
                    handleTrackpadPointer(e, true);
                  }
                }}
                onPointerUp={(e) => {
                  pointerWipingTpRef.current = false;
                  handleTrackpadPointer(e, false);
                }}
                onPointerLeave={(e) => {
                  if (pointerWipingTpRef.current) {
                    pointerWipingTpRef.current = false;
                    handleTrackpadPointer(e, false);
                  }
                }}
              >
                <canvas ref={tpCanvasRef} className="cm-trackpad-canvas" />
                <div className={`cm-trackpad-tag ${trackpadPct >= 100 ? "is-clean" : ""}`}>
                  {trackpadPct >= 100 ? "✦ Trackpad Mirror-Clean" : `Force Touch · ${trackpadPct}%`}
                </div>
              </div>
            </div>
          </div>

          <canvas ref={fxCanvasRef} className="cm-fx-canvas" />
        </div>
      </div>

      {/* Footer Hint / Demo Signature */}
      <div className="cm-footer">
        {demo ? (
          <div className="cm-footer-pill">
            <Sparkles size={12.5} color="#34d399" />
            <span>
              <strong>superiormac.app</strong> · 30 Native Mac Tools · Rust + Swift · Free & Open Source (GPLv3)
            </span>
          </div>
        ) : tapHint ? (
          <div className="cm-footer-pill" style={{ borderColor: "rgba(56,189,248,0.45)", color: isLight ? "#0369a1" : "#bae6fd" }}>
            Hold <strong>Esc (1s)</strong>, triple-tap <strong>Esc</strong>, or click <strong>Exit</strong> to unlock
          </div>
        ) : (
          <span>
            Wipe freely — keyboard shortcuts &amp; trackpad gestures are locked · Hold{" "}
            <strong>Esc (1s)</strong>, triple-tap <strong>Esc</strong>, or click <strong>Exit</strong>
          </span>
        )}
      </div>
    </div>
  );
}
