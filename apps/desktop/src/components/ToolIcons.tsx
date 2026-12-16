import React from "react";
import {
  AppWindow,
  BatteryCharging,
  Brain,
  Camera,
  ClipboardList,
  Command,
  Cpu,
  FileCode2,
  FileOutput,
  FolderKanban,
  Hand,
  HardDrive,
  Keyboard,
  Layers,
  LayoutGrid,
  Monitor,
  MousePointerClick,
  Pipette,
  PowerOff,
  Quote,
  Replace,
  Shield,
  Sparkles,
  SquareMousePointer,
  SunMedium,
  TerminalSquare,
  Video,
  Volume2,
  Zap,
} from "lucide-react";

export interface ToolIconMeta {
  bg: string;
  ring?: string;
  render: (size: number) => React.ReactNode;
}

const TOOL_ICONS: Record<string, ToolIconMeta> = {
  disk_cleanup: {
    bg: "linear-gradient(160deg, #38BDF8 0%, #0284C7 55%, #0369A1 100%)",
    render: (s) => <HardDrive size={s} strokeWidth={2.1} />,
  },
  file_converter: {
    bg: "linear-gradient(160deg, #C084FC 0%, #7C3AED 55%, #5B21B6 100%)",
    render: (s) => <FileOutput size={s} strokeWidth={2.1} />,
  },
  notch_hub: {
    bg: "linear-gradient(160deg, #3A3A3C 0%, #1C1C1E 60%, #0A0A0C 100%)",
    ring: "rgba(48, 209, 88, 0.45)",
    render: (s) => (
      <svg width={s} height={s} viewBox="0 0 24 24" fill="none">
        <rect x="2.5" y="7" width="19" height="10" rx="5" fill="rgba(255,255,255,0.14)" stroke="white" strokeWidth="1.8" />
        <circle cx="8" cy="12" r="2.2" fill="#30D158" />
        <rect x="12.5" y="10.8" width="5.5" height="2.4" rx="1.2" fill="white" />
      </svg>
    ),
  },
  widget_dock: {
    bg: "linear-gradient(160deg, #FB923C 0%, #F97316 55%, #C2410C 100%)",
    render: (s) => <LayoutGrid size={s} strokeWidth={2.1} />,
  },
  window_manager: {
    bg: "linear-gradient(160deg, #38BDF8 0%, #007AFF 55%, #0051D5 100%)",
    render: (s) => <AppWindow size={s} strokeWidth={2.1} />,
  },
  window_switcher: {
    bg: "linear-gradient(160deg, #818CF8 0%, #5856D6 55%, #3730A3 100%)",
    render: (s) => <Layers size={s} strokeWidth={2.1} />,
  },
  command_bar: {
    bg: "linear-gradient(160deg, #60A5FA 0%, #2563EB 55%, #1D4ED8 100%)",
    render: (s) => <Command size={s} strokeWidth={2.2} />,
  },
  clipboard_history: {
    bg: "linear-gradient(160deg, #FBBF24 0%, #F59E0B 55%, #B45309 100%)",
    render: (s) => <ClipboardList size={s} strokeWidth={2.1} />,
  },
  file_shelf: {
    bg: "linear-gradient(160deg, #2DD4BF 0%, #0D9488 55%, #115E59 100%)",
    render: (s) => <FolderKanban size={s} strokeWidth={2.1} />,
  },
  text_snippets: {
    bg: "linear-gradient(160deg, #F472B6 0%, #EC4899 55%, #BE185D 100%)",
    render: (s) => <Quote size={s} strokeWidth={2.1} />,
  },
  app_shortcuts: {
    bg: "linear-gradient(160deg, #FB7185 0%, #FF3B30 55%, #B91C1C 100%)",
    render: (s) => <TerminalSquare size={s} strokeWidth={2.1} />,
  },
  shortcut_cheatsheet: {
    bg: "linear-gradient(160deg, #94A3B8 0%, #64748B 55%, #334155 100%)",
    render: (s) => <Keyboard size={s} strokeWidth={2.1} />,
  },
  keyboard_sounds: {
    bg: "linear-gradient(160deg, #D8B4FE 0%, #AF52DE 55%, #7E22CE 100%)",
    render: (s) => (
      <svg width={s} height={s} viewBox="0 0 24 24" fill="none">
        <rect x="4" y="5" width="16" height="14" rx="3.5" stroke="white" strokeWidth="1.9" />
        <path d="M9 12.5V11.5M12 14V10M15 12.5V11.5" stroke="white" strokeWidth="2.1" strokeLinecap="round" />
      </svg>
    ),
  },
  keyboard_clean_mode: {
    bg: "linear-gradient(160deg, #34D399 0%, #10B981 55%, #047857 100%)",
    render: (s) => <Sparkles size={s} strokeWidth={2.1} />,
  },
  mouse_cursor: {
    bg: "linear-gradient(160deg, #38BDF8 0%, #0EA5E9 55%, #0369A1 100%)",
    render: (s) => <SquareMousePointer size={s} strokeWidth={2.1} />,
  },
  middle_click: {
    bg: "linear-gradient(160deg, #2DD4BF 0%, #14B8A6 55%, #0F766E 100%)",
    render: (s) => <MousePointerClick size={s} strokeWidth={2.1} />,
  },
  trackpad_gestures: {
    bg: "linear-gradient(160deg, #818CF8 0%, #6366F1 55%, #4338CA 100%)",
    render: (s) => <Hand size={s} strokeWidth={2.1} />,
  },
  keyboard_remapping: {
    bg: "linear-gradient(160deg, #FB923C 0%, #EA580C 55%, #9A3412 100%)",
    render: (s) => <Replace size={s} strokeWidth={2.1} />,
  },
  display_control: {
    bg: "linear-gradient(160deg, #FCD34D 0%, #FF9500 55%, #D97706 100%)",
    render: (s) => <SunMedium size={s} strokeWidth={2.2} />,
  },
  audio_control: {
    bg: "linear-gradient(160deg, #FB7185 0%, #FF2D55 55%, #BE123C 100%)",
    render: (s) => <Volume2 size={s} strokeWidth={2.1} />,
  },
  screen_shield: {
    bg: "linear-gradient(160deg, #A78BFA 0%, #7C3AED 55%, #4C1D95 100%)",
    render: (s) => <Shield size={s} strokeWidth={2.1} />,
  },
  keep_awake: {
    bg: "linear-gradient(160deg, #4ADE80 0%, #30D158 55%, #15803D 100%)",
    render: (s) => <Zap size={s} strokeWidth={2.1} />,
  },
  battery_care: {
    bg: "linear-gradient(160deg, #34D399 0%, #28CD41 55%, #166534 100%)",
    render: (s) => <BatteryCharging size={s} strokeWidth={2.1} />,
  },
  auto_quit: {
    bg: "linear-gradient(160deg, #F87171 0%, #EF4444 55%, #991B1B 100%)",
    render: (s) => <PowerOff size={s} strokeWidth={2.1} />,
  },
  screenshots_ocr: {
    bg: "linear-gradient(160deg, #22D3EE 0%, #06B6D4 55%, #0E7490 100%)",
    render: (s) => <Camera size={s} strokeWidth={2.1} />,
  },
  screen_recorder: {
    bg: "linear-gradient(160deg, #FB7185 0%, #FF3B30 55%, #991B1B 100%)",
    render: (s) => <Video size={s} strokeWidth={2.1} />,
  },
  screen_tools: {
    bg: "conic-gradient(from 140deg, #FF3B30, #FF9500, #FFCC00, #34C759, #007AFF, #AF52DE, #FF3B30)",
    render: (s) => <Pipette size={s} strokeWidth={2.2} />,
  },
  menu_bar: {
    bg: "linear-gradient(160deg, #64748B 0%, #475569 55%, #1E293B 100%)",
    render: (s) => <Cpu size={s} strokeWidth={2.1} />,
  },
  ai_usage: {
    bg: "linear-gradient(160deg, #C084FC 0%, #6366F1 55%, #3730A3 100%)",
    render: (s) => <Brain size={s} strokeWidth={2.1} />,
  },
  config_mcp: {
    bg: "linear-gradient(160deg, #475569 0%, #334155 55%, #0F172A 100%)",
    render: (s) => <FileCode2 size={s} strokeWidth={2.1} />,
  },
};

/** Authentic macOS squircle app icon with specular top rim and soft depth shadow. */
export function MacToolIcon({
  id,
  size = 34,
}: {
  id: string;
  size?: number;
}) {
  const meta = TOOL_ICONS[id] ?? {
    bg: "linear-gradient(160deg, #60A5FA 0%, #007AFF 100%)",
    render: (s: number) => <Monitor size={s} strokeWidth={2.1} />,
  };
  const radius = Math.round(size * 0.245);
  const glyphSize = Math.round(size * 0.54);

  return (
    <div
      className="mac-app-icon"
      style={{
        width: size,
        height: size,
        borderRadius: radius,
        background: meta.bg,
        boxShadow: meta.ring
          ? `0 3px 10px rgba(0,0,0,0.22), inset 0 1px 0 rgba(255,255,255,0.35), 0 0 0 1px ${meta.ring}`
          : "0 3px 10px rgba(0,0,0,0.18), inset 0 1px 0.5px rgba(255,255,255,0.42), inset 0 -1px 1px rgba(0,0,0,0.16)",
      }}
    >
      <div className="mac-app-icon-sheen" style={{ borderRadius: radius }} />
      <span style={{ position: "relative", zIndex: 1, display: "flex", filter: "drop-shadow(0 1px 1.5px rgba(0,0,0,0.28))" }}>
        {meta.render(glyphSize)}
      </span>
    </div>
  );
}
