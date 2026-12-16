import React, { useEffect, useState } from "react";
import { ArrowDownToLine, Check, Copy, ExternalLink, FileCode2, RefreshCw, Save, ShieldCheck, Terminal } from "lucide-react";
import { api } from "../api";
import type { UpdateInfo } from "../types";

export function ConfigMcpPage({
  appVersion,
  updateInfo,
  checkingUpdates,
  onCheckUpdates,
  onOpenUpdateModal,
  onToast,
  onConfigSaved,
}: {
  appVersion: string;
  updateInfo: UpdateInfo | null;
  checkingUpdates: boolean;
  onCheckUpdates: () => void;
  onOpenUpdateModal: () => void;
  onToast: (msg: string) => void;
  onConfigSaved: () => void;
}) {
  const [configPath, setConfigPath] = useState("");
  const [tomlText, setTomlText] = useState("");
  const [mcpSnippet, setMcpSnippet] = useState("");
  const [copiedMcp, setCopiedMcp] = useState(false);

  useEffect(() => {
    api.getConfigPath().then(setConfigPath);
    api.getConfigToml().then(setTomlText);
    api.getMcpSnippet().then(setMcpSnippet);
  }, []);

  return (
    <div className="mac-page-max">
      <div className="mac-section-header">Software Updates & Open-Source License</div>
      <div className="mac-card">
        <div className="mac-row">
          <div>
            <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
              <span className="mac-row-label">SuperiorMac v{appVersion}</span>
              <span className="mac-badge green">
                <ShieldCheck size={11} /> GNU GPLv3
              </span>
              {updateInfo?.update_available ? (
                <span className="mac-badge blue">v{updateInfo.latest_version} Available</span>
              ) : (
                <span className="mac-badge">Up to Date</span>
              )}
            </div>
            <div className="mac-row-sub">
              One-click updates from GitHub Releases (<span className="mono">Microwave-Microwave/SuperiorMac</span>) with SHA-256 verification and automatic relaunch.
            </div>
          </div>
          <div style={{ display: "flex", gap: 6 }}>
            <button
              type="button"
              className="mac-btn subtle"
              onClick={() =>
                api.openExternalUrl(
                  updateInfo?.html_url ?? "https://github.com/Microwave-Microwave/SuperiorMac/releases"
                )
              }
            >
              <ExternalLink size={12} /> GitHub
            </button>
            <button type="button" className="mac-btn" disabled={checkingUpdates} onClick={onCheckUpdates}>
              <RefreshCw size={12} /> {checkingUpdates ? "Checking..." : "Check Updates"}
            </button>
            {updateInfo?.update_available && (
              <button type="button" className="mac-btn primary" onClick={onOpenUpdateModal}>
                <ArrowDownToLine size={12} /> Update v{updateInfo.latest_version}
              </button>
            )}
          </div>
        </div>
      </div>

      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          Config-as-Code ({configPath || "~/.config/superiormac/config.toml"})
        </div>
        <button
          type="button"
          className="mac-btn primary"
          onClick={async () => {
            try {
              await api.updateConfigToml(tomlText);
              onToast("Validated & saved config.toml");
              onConfigSaved();
            } catch (e) {
              onToast(`Invalid TOML: ${String(e)}`);
            }
          }}
        >
          <Save size={13} /> Validate & Save TOML
        </button>
      </div>

      <div className="mac-card mac-card-pad" data-module-anchor="config_mcp">
        <div style={{ display: "flex", alignItems: "center", gap: 6, marginBottom: 8, fontSize: 12, color: "var(--mac-text-secondary)" }}>
          <FileCode2 size={14} /> Dotfiles-friendly TOML configuration shared by the Desktop UI, CLI, and MCP server.
        </div>
        <textarea
          id="config-toml-editor"
          name="config-toml-editor"
          className="mac-textarea mono"
          rows={15}
          spellCheck={false}
          value={tomlText}
          onChange={(e) => setTomlText(e.target.value)}
          style={{ fontSize: 12, lineHeight: 1.55 }}
        />
      </div>

      <div className="mac-section-header">CLI & Model Context Protocol (MCP) Server for AI Agents</div>
      <div className="mac-card">
        <div className="mac-row">
          <div>
            <div className="mac-row-label">
              <Terminal size={13} style={{ verticalAlign: "-2px", marginRight: 6 }} />
              Claude Code, Codex & Cursor MCP Configuration
            </div>
            <div className="mac-row-sub">
              Exposes 11 structured JSON-RPC 2.0 tools over stdio (<code className="mono">superiormac mcp serve</code>) with destructive-action gating.
            </div>
          </div>
          <button
            type="button"
            className="mac-btn"
            onClick={async () => {
              await api.copyText(mcpSnippet);
              setCopiedMcp(true);
              onToast("Copied MCP JSON snippet");
              setTimeout(() => setCopiedMcp(false), 1800);
            }}
          >
            {copiedMcp ? <Check size={12} /> : <Copy size={12} />} {copiedMcp ? "Copied" : "Copy JSON"}
          </button>
        </div>
        <div className="mac-card-pad">
          <pre
            className="mono"
            style={{
              margin: 0,
              padding: 12,
              borderRadius: 8,
              background: "var(--mac-recessed)",
              fontSize: 11.5,
              overflowX: "auto",
            }}
          >
            {mcpSnippet}
          </pre>
          <div style={{ marginTop: 12, display: "grid", gridTemplateColumns: "repeat(2, minmax(0, 1fr))", gap: 8 }}>
            {[
              "superiormac status --json",
              "superiormac battery status",
              "superiormac disk scan",
              "superiormac convert photo.png --to webp",
              "superiormac ocr screenshot.png",
              "superiormac ai --json",
            ].map((cmd) => (
              <div
                key={cmd}
                className="mono"
                style={{
                  fontSize: 11.5,
                  padding: "6px 10px",
                  borderRadius: 7,
                  background: "var(--mac-recessed)",
                  color: "var(--mac-text-secondary)",
                }}
              >
                $ {cmd}
              </div>
            ))}
          </div>
        </div>
      </div>
    </div>
  );
}
