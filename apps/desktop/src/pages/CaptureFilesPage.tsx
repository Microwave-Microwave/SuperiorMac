import React, { useEffect, useState } from "react";
import {
  Camera,
  Copy,
  FileOutput,
  HardDrive,
  Pipette,
  RefreshCw,
  ScanText,
  Square,
  Trash2,
  Video,
} from "lucide-react";
import { api, formatBytes } from "../api";
import { MacSwitch } from "../components/MacControls";
import type {
  ColorEntry,
  ContrastReport,
  ConversionPreset,
  ConversionResult,
  DiskScanReport,
  DuplicateGroup,
  ParsedColor,
  RecordingState,
} from "../types";

export function CaptureFilesPage({ onToast }: { onToast: (msg: string) => void }) {
  const [ocrPath, setOcrPath] = useState("");
  const [ocrOutput, setOcrOutput] = useState("");
  const [ocrBusy, setOcrBusy] = useState(false);

  const [recording, setRecording] = useState<RecordingState>({
    active: false,
    output_path: null,
    started_at: null,
  });
  const [recAudio, setRecAudio] = useState(true);

  const [fgColor, setFgColor] = useState("#007AFF");
  const [bgColor, setBgColor] = useState("#FFFFFF");
  const [parsedColor, setParsedColor] = useState<ParsedColor | null>(null);
  const [contrast, setContrast] = useState<ContrastReport | null>(null);
  const [savedColors, setSavedColors] = useState<ColorEntry[]>([]);

  const [diskReport, setDiskReport] = useState<DiskScanReport | null>(null);
  const [scanningDisk, setScanningDisk] = useState(false);
  const [dupFolder, setDupFolder] = useState("");
  const [dups, setDups] = useState<DuplicateGroup[]>([]);

  const [presets, setPresets] = useState<ConversionPreset[]>([]);
  const [convInput, setConvInput] = useState("");
  const [convFormat, setConvFormat] = useState("webp");
  const [convResult, setConvResult] = useState<ConversionResult | null>(null);

  useEffect(() => {
    api.getRecordingState().then(setRecording);
    api.listColors().then(setSavedColors);
    api.listConversionPresets().then(setPresets);
  }, []);

  useEffect(() => {
    api
      .analyzeColor(fgColor, bgColor)
      .then(([p, c]) => {
        setParsedColor(p);
        setContrast(c);
      })
      .catch(() => {});
  }, [fgColor, bgColor]);

  const runDiskScan = async () => {
    setScanningDisk(true);
    try {
      setDiskReport(await api.scanDiskCleanup());
    } finally {
      setScanningDisk(false);
    }
  };

  return (
    <div className="mac-page-max">
      <div className="mac-section-header">Screenshots, Offline Apple Vision OCR & Screen Recorder</div>
      <div className="mac-grid-2">
        <div className="mac-card" data-module-anchor="screenshots_ocr">
          <div className="mac-row">
            <div>
              <div className="mac-row-label">Native macOS Capture</div>
              <div className="mac-row-sub">Saved to ~/Pictures/SuperiorMac</div>
            </div>
            <div style={{ display: "flex", gap: 6 }}>
              <button
                type="button"
                className="mac-btn primary"
                onClick={async () => {
                  try {
                    const p = await api.captureScreenshot("region");
                    setOcrPath(p);
                    onToast(`Captured ${p}`);
                  } catch (e) {
                    onToast(String(e));
                  }
                }}
              >
                <Camera size={12} /> Region
              </button>
              <button
                type="button"
                className="mac-btn"
                onClick={async () => {
                  try {
                    const p = await api.captureScreenshot("full");
                    setOcrPath(p);
                    onToast(`Captured full screen`);
                  } catch (e) {
                    onToast(String(e));
                  }
                }}
              >
                Full
              </button>
            </div>
          </div>

          <div className="mac-card-pad" style={{ display: "flex", flexDirection: "column", gap: 8 }}>
            <div style={{ fontSize: 12, fontWeight: 600 }}>On-Device Apple Vision OCR (100% Offline)</div>
            <div style={{ display: "flex", gap: 6 }}>
              <input
                className="mac-input"
                placeholder="Path to PNG/JPG image..."
                value={ocrPath}
                onChange={(e) => setOcrPath(e.target.value)}
              />
              <button
                type="button"
                className="mac-btn primary"
                disabled={ocrBusy}
                onClick={async () => {
                  if (!ocrPath.trim()) return;
                  setOcrBusy(true);
                  try {
                    const txt = await api.runOcr(ocrPath.trim());
                    setOcrOutput(txt || "(No text detected)");
                    if (txt) await api.copyText(txt);
                    onToast("Extracted text & copied to clipboard");
                  } catch (e) {
                    onToast(String(e));
                  } finally {
                    setOcrBusy(false);
                  }
                }}
              >
                <ScanText size={13} /> {ocrBusy ? "Reading..." : "OCR"}
              </button>
            </div>
            {ocrOutput && (
              <textarea
                className="mac-textarea mono"
                rows={3}
                value={ocrOutput}
                onChange={(e) => setOcrOutput(e.target.value)}
              />
            )}
          </div>
        </div>

        <div className="mac-card" data-module-anchor="screen_recorder">
          <div className="mac-row">
            <div>
              <div className="mac-row-label">Hardware Screen Recorder</div>
              <div className="mac-row-sub">
                {recording.active
                  ? `Recording → ${recording.output_path}`
                  : "Captures hardware-encoded .mov to ~/Movies/SuperiorMac Recordings"}
              </div>
            </div>
            {recording.active ? (
              <button
                type="button"
                className="mac-btn danger"
                onClick={async () => {
                  const st = await api.stopRecording();
                  setRecording(st);
                  onToast("Finalized screen recording");
                }}
              >
                <Square size={12} /> Stop
              </button>
            ) : (
              <button
                type="button"
                className="mac-btn primary"
                onClick={async () => {
                  try {
                    const st = await api.startRecording(recAudio);
                    setRecording(st);
                    onToast("Screen recording started");
                  } catch (e) {
                    onToast(String(e));
                  }
                }}
              >
                <Video size={12} /> Record
              </button>
            )}
          </div>
          <div className="mac-row">
            <div className="mac-row-label">Include System / Mic Audio</div>
            <MacSwitch checked={recAudio} onChange={setRecAudio} ariaLabel="Include audio in recording" />
          </div>
          <div className="mac-card-pad" style={{ fontSize: 11.5, color: "var(--mac-text-secondary)", lineHeight: 1.5 }}>
            Uses Apple’s native hardware encoder (<code className="mono">screencapture -v</code>) with clean SIGINT finalization so the <code className="mono">.mov</code> output is immediately playable and ready for File Converter → MP4 or Palette GIF.
          </div>
        </div>
      </div>

      <div className="mac-section-header">Color Picker (HEX / RGB / HSL / OKLCH) & WCAG 2.1 Contrast Auditor</div>
      <div className="mac-card mac-card-pad" data-module-anchor="screen_tools">
        <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 16 }}>
          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <div style={{ display: "flex", gap: 10, alignItems: "center" }}>
              <input
                type="color"
                value={fgColor.length === 7 ? fgColor : "#007aff"}
                onChange={(e) => setFgColor(e.target.value.toUpperCase())}
                style={{ width: 42, height: 34, border: "none", borderRadius: 8, cursor: "pointer", background: "transparent" }}
              />
              <input className="mac-input mono" value={fgColor} onChange={(e) => setFgColor(e.target.value)} style={{ width: 110 }} />
              <span style={{ fontSize: 12, color: "var(--mac-text-tertiary)" }}>on</span>
              <input
                type="color"
                value={bgColor.length === 7 ? bgColor : "#ffffff"}
                onChange={(e) => setBgColor(e.target.value.toUpperCase())}
                style={{ width: 42, height: 34, border: "none", borderRadius: 8, cursor: "pointer", background: "transparent" }}
              />
              <input className="mac-input mono" value={bgColor} onChange={(e) => setBgColor(e.target.value)} style={{ width: 110 }} />
              <button
                type="button"
                className="mac-btn primary"
                onClick={async () => {
                  try {
                    const hex = await api.pickScreenColorNative();
                    setFgColor(hex);
                    await api.copyText(hex);
                    onToast(`Sampled ${hex} & copied`);
                  } catch (e) {
                    onToast(String(e));
                  }
                }}
              >
                <Pipette size={12} /> Eyedropper
              </button>
              <button
                type="button"
                className="mac-btn"
                onClick={async () => {
                  const saved = await api.saveColor(fgColor);
                  setSavedColors([saved, ...savedColors]);
                  onToast(`Saved ${saved.hex}`);
                }}
              >
                Save
              </button>
            </div>

            {parsedColor && (
              <div className="mac-grid-2">
                {[
                  ["HEX", parsedColor.hex],
                  ["RGB", parsedColor.rgb],
                  ["HSL", parsedColor.hsl],
                  ["OKLCH", parsedColor.oklch],
                ].map(([label, val]) => (
                  <button
                    key={label}
                    type="button"
                    className="mac-btn subtle"
                    style={{ justifyContent: "space-between", height: 32, padding: "0 9px", gap: 6, minWidth: 0 }}
                    onClick={async () => {
                      await api.copyText(val);
                      onToast(`Copied ${val}`);
                    }}
                  >
                    <span style={{ fontSize: 10, opacity: 0.6, flexShrink: 0 }}>{label}</span>
                    <span
                      className="mono"
                      style={{
                        fontSize: 10.5,
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                      }}
                    >
                      {val}
                    </span>
                    <Copy size={11} style={{ opacity: 0.55, flexShrink: 0 }} />
                  </button>
                ))}
              </div>
            )}
          </div>

          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <div
              style={{
                borderRadius: 10,
                padding: 16,
                background: bgColor,
                color: fgColor,
                border: "1px solid var(--mac-border)",
              }}
            >
              <div style={{ fontSize: 18, fontWeight: 700 }}>Aa — Crisp macOS Typography</div>
              <div style={{ fontSize: 12.5, marginTop: 4 }}>
                The quick brown fox jumps over the lazy dog. Contrast ratio{" "}
                <strong className="tabular">{contrast?.ratio.toFixed(2) ?? "—"}:1</strong>
              </div>
            </div>
            {contrast && (
              <div style={{ display: "flex", gap: 8, flexWrap: "wrap" }}>
                <span className={`mac-badge ${contrast.aa_normal ? "green" : "red"}`}>
                  AA Normal (4.5:1): {contrast.aa_normal ? "PASS" : "FAIL"}
                </span>
                <span className={`mac-badge ${contrast.aa_large ? "green" : "red"}`}>
                  AA Large (3:1): {contrast.aa_large ? "PASS" : "FAIL"}
                </span>
                <span className={`mac-badge ${contrast.aaa_normal ? "green" : "orange"}`}>
                  AAA Normal (7:1): {contrast.aaa_normal ? "PASS" : "FAIL"}
                </span>
              </div>
            )}
          </div>
        </div>
      </div>

      <div className="mac-section-header">File Converter & Compression (Rust image / zstd / zip + VideoToolbox ffmpeg)</div>
      <div className="mac-card" data-module-anchor="file_converter">
        <div className="mac-row">
          <input
            className="mac-input"
            placeholder="Input file path (e.g. ~/Desktop/photo.png or clip.mov)"
            value={convInput}
            onChange={(e) => setConvInput(e.target.value)}
            style={{ flex: 1 }}
          />
          <select
            className="mac-input"
            style={{ width: 120 }}
            value={convFormat}
            onChange={(e) => setConvFormat(e.target.value)}
          >
            {["webp", "png", "jpg", "zst", "zip", "mp4", "gif", "mp3", "flac"].map((f) => (
              <option key={f} value={f}>
                .{f}
              </option>
            ))}
          </select>
          <button
            type="button"
            className="mac-btn primary"
            onClick={async () => {
              if (!convInput.trim()) return;
              try {
                const res = await api.convertFile(convInput.trim(), convFormat);
                setConvResult(res);
                onToast(`Converted via ${res.engine} (${res.savings_pct}% diff)`);
              } catch (e) {
                onToast(String(e));
              }
            }}
          >
            <FileOutput size={13} /> Convert
          </button>
        </div>

        {convResult && (
          <div className="mac-row" style={{ background: "var(--mac-green-soft)" }}>
            <div>
              <div className="mac-row-label">Saved → {convResult.output_path}</div>
              <div className="mac-row-sub tabular">
                {formatBytes(convResult.input_bytes)} → {formatBytes(convResult.output_bytes)} ({convResult.savings_pct}% saved via {convResult.engine})
              </div>
            </div>
            <button type="button" className="mac-btn" onClick={() => api.revealFile(convResult.output_path)}>
              Reveal in Finder
            </button>
          </div>
        )}

        <div className="mac-card-pad">
          <div className="mac-grid-3">
            {presets.slice(0, 6).map((p) => (
              <button
                key={p.id}
                type="button"
                onClick={() => setConvFormat(p.target_format)}
                style={{
                  textAlign: "left",
                  padding: 10,
                  borderRadius: 8,
                  border: `1px solid ${convFormat === p.target_format ? "var(--mac-blue)" : "var(--mac-border)"}`,
                  background: convFormat === p.target_format ? "var(--mac-blue-soft)" : "var(--mac-recessed)",
                  cursor: "pointer",
                  color: "var(--mac-text)",
                }}
              >
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                  <span style={{ fontWeight: 600, fontSize: 12 }}>{p.name}</span>
                  <span className="mac-badge">{p.category}</span>
                </div>
                <div style={{ fontSize: 11, color: "var(--mac-text-secondary)", marginTop: 3 }}>{p.description}</div>
              </button>
            ))}
          </div>
        </div>
      </div>

      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
        <div className="mac-section-header" style={{ margin: 0 }}>
          Parallel Disk Cleanup & BLAKE3 Duplicate Finder
        </div>
        <button type="button" className="mac-btn primary" disabled={scanningDisk} onClick={runDiskScan}>
          <RefreshCw size={12} /> {scanningDisk ? "Scanning in Parallel..." : "Scan Safe Caches"}
        </button>
      </div>

      <div className="mac-card" data-module-anchor="disk_cleanup">
        {diskReport ? (
          <>
            <div className="mac-row" style={{ background: "var(--mac-recessed)" }}>
              <div className="mac-row-label">
                <HardDrive size={14} style={{ verticalAlign: "-2px", marginRight: 6 }} />
                Total Safe Reclaimable Space
              </div>
              <span className="mac-badge blue tabular" style={{ fontSize: 12.5 }}>
                {formatBytes(diskReport.total_reclaimable_bytes)}
              </span>
            </div>
            {diskReport.categories.map((c) => (
              <div key={c.id} className="mac-row">
                <div style={{ flex: 1 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                    <span className="mac-row-label">{c.name}</span>
                    {c.safe_to_clear && <span className="mac-badge green">Safe</span>}
                  </div>
                  <div className="mac-row-sub">
                    {c.description} · <span className="mono">{c.path}</span>
                  </div>
                </div>
                <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                  <span className="tabular" style={{ fontWeight: 600 }}>
                    {formatBytes(c.size_bytes)}
                  </span>
                  <button type="button" className="mac-btn subtle" onClick={() => api.revealFile(c.path)}>
                    Reveal
                  </button>
                </div>
              </div>
            ))}
          </>
        ) : (
          <div style={{ padding: 20, textAlign: "center", color: "var(--mac-text-secondary)" }}>
            Click <strong>Scan Safe Caches</strong> to run a parallel Rust scan across Xcode, Homebrew, Cargo, npm, pip, and app caches. Keychains, Photos, Mail & iCloud are strictly protected.
          </div>
        )}

        <div className="mac-row" style={{ borderTop: "1px solid var(--mac-border)" }}>
          <input
            className="mac-input"
            placeholder="Scan any folder for exact BLAKE3 duplicates (e.g. ~/Downloads)"
            value={dupFolder}
            onChange={(e) => setDupFolder(e.target.value)}
            style={{ flex: 1 }}
          />
          <button
            type="button"
            className="mac-btn"
            onClick={async () => {
              if (!dupFolder.trim()) return;
              try {
                const found = await api.findDiskDuplicates(dupFolder.trim(), 1024);
                setDups(found);
                onToast(`Found ${found.length} duplicate groups`);
              } catch (e) {
                onToast(String(e));
              }
            }}
          >
            Find Duplicates
          </button>
        </div>

        {dups.map((g) => (
          <div key={g.hash} className="mac-row">
            <div style={{ minWidth: 0, flex: 1 }}>
              <div className="mac-row-label tabular">
                {g.files.length} identical copies · {formatBytes(g.wasted_bytes)} wasted
              </div>
              <div className="mac-row-sub mono" style={{ whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis" }}>
                {g.files.join("  |  ")}
              </div>
            </div>
            <button
              type="button"
              className="mac-btn danger"
              onClick={async () => {
                if (g.files[1]) {
                  await api.trashPath(g.files[1]);
                  onToast("Moved duplicate copy to Trash");
                }
              }}
            >
              <Trash2 size={12} /> Trash Extra
            </button>
          </div>
        ))}
      </div>
    </div>
  );
}
