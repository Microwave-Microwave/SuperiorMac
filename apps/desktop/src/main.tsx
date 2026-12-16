import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { NotchOverlayApp } from "./components/NotchOverlayApp";
import {
  CursorSpotlightOverlayApp,
  DimmingShadeOverlayApp,
  FileShelfOverlayApp,
  FloatingCommandBarApp,
  FullscreenCleanModeApp,
  WidgetDockOverlayApp,
} from "./components/OverlayApps";
import "./styles/macos.css";

const params = new URLSearchParams(window.location.search);
const view = params.get("view");

if (view && view !== "clean_mode") {
  document.documentElement.classList.add("notch-window");
  document.body.classList.add("notch-window");
}

function RootView() {
  switch (view) {
    case "notch":
      return <NotchOverlayApp />;
    case "command_bar":
      return <FloatingCommandBarApp />;
    case "widget_dock":
      return <WidgetDockOverlayApp />;
    case "file_shelf":
      return <FileShelfOverlayApp />;
    case "dimming":
      return <DimmingShadeOverlayApp initialPct={Number(params.get("pct") || "0")} />;
    case "cursor_spotlight":
      return <CursorSpotlightOverlayApp initialRadius={Number(params.get("r") || "140")} />;
    case "clean_mode":
      return <FullscreenCleanModeApp />;
    default:
      return <App />;
  }
}

class AppErrorBoundary extends React.Component<
  { children: React.ReactNode },
  { error: Error | null }
> {
  constructor(props: { children: React.ReactNode }) {
    super(props);
    this.state = { error: null };
  }

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  render() {
    if (this.state.error) {
      return (
        <div
          style={{
            display: "flex",
            flexDirection: "column",
            alignItems: "center",
            justifyContent: "center",
            height: "100vh",
            padding: 32,
            textAlign: "center",
            fontFamily: "-apple-system, BlinkMacSystemFont, sans-serif",
            background: "var(--bg-window, #f5f6f8)",
            color: "var(--text-primary, #1d1d1f)",
          }}
        >
          <h2 style={{ margin: "0 0 8px", fontSize: 18 }}>SuperiorMac encountered a UI error</h2>
          <p style={{ margin: "0 0 18px", fontSize: 13, opacity: 0.75, maxWidth: 420 }}>
            {this.state.error.message}
          </p>
          <button
            type="button"
            onClick={() => window.location.reload()}
            style={{
              padding: "8px 16px",
              borderRadius: 8,
              border: "none",
              background: "#007aff",
              color: "#fff",
              fontWeight: 600,
              cursor: "pointer",
            }}
          >
            Reload SuperiorMac
          </button>
        </div>
      );
    }
    return this.props.children;
  }
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <AppErrorBoundary>
      <RootView />
    </AppErrorBoundary>
  </React.StrictMode>
);
