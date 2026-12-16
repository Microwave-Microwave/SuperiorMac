import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { NotchOverlayApp } from "./components/NotchOverlayApp";
import "./styles/macos.css";

const params = new URLSearchParams(window.location.search);
const isNotchView = params.get("view") === "notch";

if (isNotchView) {
  document.documentElement.classList.add("notch-window");
  document.body.classList.add("notch-window");
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>{isNotchView ? <NotchOverlayApp /> : <App />}</React.StrictMode>
);
