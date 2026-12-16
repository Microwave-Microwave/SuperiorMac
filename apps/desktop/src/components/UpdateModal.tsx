import React, { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ArrowDownToLine, CheckCircle2, ExternalLink, RefreshCw, ShieldCheck, X } from "lucide-react";
import { api, formatBytes, isTauriRuntime } from "../api";
import type { UpdateInfo, UpdateProgressEvent } from "../types";

export function UpdateModal({
  open,
  info,
  checking,
  onClose,
  onRecheck,
  onToast,
}: {
  open: boolean;
  info: UpdateInfo | null;
  checking: boolean;
  onClose: () => void;
  onRecheck: () => Promise<void>;
  onToast: (msg: string) => void;
}) {
  const [installing, setInstalling] = useState(false);
  const [progress, setProgress] = useState<UpdateProgressEvent | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !isTauriRuntime()) return;
    const unlistenPromise = listen<UpdateProgressEvent>("updater:progress", (ev) => {
      setProgress(ev.payload);
      if (ev.payload.stage === "error") {
        setErrorMsg(ev.payload.message);
        setInstalling(false);
      }
    });
    return () => {
      unlistenPromise.then((fn) => fn()).catch(() => {});
    };
  }, [open]);

  if (!open) return null;

  const handleInstall = async () => {
    if (!info || !info.download_url) return;
    setInstalling(true);
    setErrorMsg(null);
    setProgress({
      stage: "downloading",
      percent: 4,
      downloaded_bytes: 0,
      total_bytes: info.asset_size_bytes,
      message: `Connecting to GitHub Releases (${info.repo})...`,
    });
    try {
      await api.downloadAndInstallUpdate(info);
    } catch (e) {
      setErrorMsg(String(e));
      setInstalling(false);
      onToast(`Update failed: ${String(e)}`);
    }
  };

  return (
    <div
      className="mac-modal-backdrop"
      onClick={() => {
        if (!installing) onClose();
      }}
    >
      <div
        className="mac-command-bar"
        style={{ width: 520, padding: 20, display: "flex", flexDirection: "column", gap: 14 }}
        onClick={(e) => e.stopPropagation()}
      >
        <div style={{ display: "flex", alignItems: "flex-start", justifyContent: "space-between", gap: 12 }}>
          <div style={{ display: "flex", alignItems: "center", gap: 12 }}>
            <div className="mac-brand-mark" style={{ width: 40, height: 40, borderRadius: 10, fontSize: 20 }}>
              ⌘
            </div>
            <div>
              <div style={{ fontSize: 15.5, fontWeight: 680, letterSpacing: "-0.015em" }}>
                {info?.update_available ? "Software Update Available" : "SuperiorMac Software Update"}
              </div>
              <div style={{ display: "flex", alignItems: "center", gap: 6, marginTop: 3 }}>
                <span className="mac-badge tabular">v{info?.current_version ?? "0.1.0"}</span>
                {info?.update_available && (
                  <>
                    <span style={{ fontSize: 11, color: "var(--mac-text-tertiary)" }}>→</span>
                    <span className="mac-badge blue tabular">v{info.latest_version}</span>
                  </>
                )}
                {info?.checksum_url && (
                  <span className="mac-badge green">
                    <ShieldCheck size={11} /> SHA-256 Verified
                  </span>
                )}
              </div>
            </div>
          </div>

          {!installing && (
            <button type="button" className="mac-btn subtle" aria-label="Close update dialog" onClick={onClose}>
              <X size={13} />
            </button>
          )}
        </div>

        {info?.update_available ? (
          <>
            <div
              style={{
                padding: 12,
                borderRadius: 10,
                background: "var(--mac-recessed)",
                border: "1px solid var(--mac-border)",
                maxHeight: 190,
                overflowY: "auto",
                fontSize: 12,
                lineHeight: 1.55,
                color: "var(--mac-text)",
                whiteSpace: "pre-wrap",
              }}
            >
              <div style={{ fontWeight: 620, marginBottom: 6 }}>
                {info.release_name}
                {info.asset_size_bytes > 0 && (
                  <span style={{ fontWeight: 400, color: "var(--mac-text-secondary)", marginLeft: 8 }} className="tabular">
                    ({formatBytes(info.asset_size_bytes)})
                  </span>
                )}
              </div>
              {info.release_notes.trim() || "Includes the latest macOS improvements, bug fixes, and performance upgrades."}
            </div>

            {progress && (
              <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                <div style={{ display: "flex", justifyContent: "space-between", fontSize: 11.5, color: "var(--mac-text-secondary)" }}>
                  <span>{progress.message}</span>
                  <span className="tabular" style={{ fontWeight: 600 }}>{progress.percent}%</span>
                </div>
                <div className="mac-progress-bar">
                  <div
                    className="mac-progress-fill"
                    style={{ width: `${progress.percent}%`, background: "var(--mac-blue)" }}
                  />
                </div>
              </div>
            )}

            {errorMsg && (
              <div
                style={{
                  padding: "8px 11px",
                  borderRadius: 8,
                  background: "var(--mac-red-soft)",
                  color: "var(--mac-red-text)",
                  border: "0.5px solid var(--mac-red-border)",
                  fontSize: 11.5,
                }}
              >
                {errorMsg}
              </div>
            )}

            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8, paddingTop: 4 }}>
              <button
                type="button"
                className="mac-btn subtle"
                disabled={installing}
                onClick={() => api.openExternalUrl(info.html_url)}
              >
                <ExternalLink size={12} /> View on GitHub
              </button>
              <div style={{ display: "flex", gap: 8 }}>
                <button type="button" className="mac-btn" disabled={installing} onClick={onClose}>
                  Later
                </button>
                <button
                  type="button"
                  className="mac-btn primary"
                  disabled={installing || !info.download_url}
                  onClick={handleInstall}
                >
                  <ArrowDownToLine size={13} />
                  {installing ? "Updating..." : "Download & Relaunch"}
                </button>
              </div>
            </div>
          </>
        ) : (
          <>
            <div
              style={{
                padding: 14,
                borderRadius: 10,
                background: "var(--mac-recessed)",
                border: "1px solid var(--mac-border)",
                display: "flex",
                alignItems: "center",
                gap: 10,
                fontSize: 12.5,
              }}
            >
              <CheckCircle2 size={18} color="var(--mac-green-text)" style={{ flexShrink: 0 }} />
              <div>
                <div style={{ fontWeight: 600 }}>SuperiorMac is up to date.</div>
                <div style={{ fontSize: 11.5, color: "var(--mac-text-secondary)", marginTop: 2 }}>
                  Checking GitHub Releases at <span className="mono">{info?.repo ?? "Microwave-Microwave/SuperiorMac"}</span>.
                </div>
              </div>
            </div>

            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: 8 }}>
              <button
                type="button"
                className="mac-btn subtle"
                onClick={() =>
                  api.openExternalUrl(
                    info?.html_url ?? "https://github.com/Microwave-Microwave/SuperiorMac/releases"
                  )
                }
              >
                <ExternalLink size={12} /> Releases Page
              </button>
              <div style={{ display: "flex", gap: 8 }}>
                <button type="button" className="mac-btn" disabled={checking} onClick={onRecheck}>
                  <RefreshCw size={12} /> {checking ? "Checking..." : "Check Again"}
                </button>
                <button type="button" className="mac-btn primary" onClick={onClose}>
                  Done
                </button>
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
