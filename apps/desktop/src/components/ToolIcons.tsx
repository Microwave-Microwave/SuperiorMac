/// <reference types="vite/client" />
import { Monitor } from "lucide-react";

const iconModules = import.meta.glob<string>("../assets/tool-icons/*.webp", {
  eager: true,
  import: "default",
});

export const TOOL_ICON_URLS: Record<string, string> = Object.fromEntries(
  Object.entries(iconModules).map(([path, url]) => {
    const filename = path.split("/").pop() ?? "";
    const id = filename.replace(/\.webp$/, "");
    return [id, url];
  })
);

/** Cohesive macOS Sequoia 3D squircle app icon with soft depth shadow. */
export function MacToolIcon({
  id,
  size = 34,
}: {
  id: string;
  size?: number;
}) {
  const src = TOOL_ICON_URLS[id];

  if (src) {
    return (
      <span
        className="mac-app-icon mac-app-icon-3d"
        style={{
          width: size,
          height: size,
        }}
      >
        <img
          src={src}
          alt=""
          width={size}
          height={size}
          draggable={false}
          decoding="async"
        />
      </span>
    );
  }

  const radius = Math.round(size * 0.245);
  const glyphSize = Math.round(size * 0.54);

  return (
    <div
      className="mac-app-icon"
      style={{
        width: size,
        height: size,
        borderRadius: radius,
        background: "linear-gradient(160deg, #60A5FA 0%, #007AFF 100%)",
        boxShadow:
          "0 3px 10px rgba(0,0,0,0.18), inset 0 1px 0.5px rgba(255,255,255,0.42), inset 0 -1px 1px rgba(0,0,0,0.16)",
      }}
    >
      <div className="mac-app-icon-sheen" style={{ borderRadius: radius }} />
      <span
        style={{
          position: "relative",
          zIndex: 1,
          display: "flex",
          filter: "drop-shadow(0 1px 1.5px rgba(0,0,0,0.28))",
        }}
      >
        <Monitor size={glyphSize} strokeWidth={2.1} />
      </span>
    </div>
  );
}
