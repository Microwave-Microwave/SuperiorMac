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

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <RootView />
  </React.StrictMode>
);
