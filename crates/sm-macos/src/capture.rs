use crate::run_cmd;
use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

#[derive(Debug, Clone, Copy)]
pub enum ScreenshotMode {
    Region,
    FullScreen,
    Window,
}

/// Captures a screenshot via Apple's native `/usr/sbin/screencapture`.
pub fn capture_screenshot(mode: ScreenshotMode, output_path: &Path) -> Result<PathBuf> {
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let out_str = output_path.to_string_lossy().to_string();
    let mut args = vec!["-x"]; // silent
    match mode {
        ScreenshotMode::Region => args.push("-i"),
        ScreenshotMode::Window => {
            args.push("-i");
            args.push("-W");
        }
        ScreenshotMode::FullScreen => {}
    }
    args.push(&out_str);
    run_cmd("/usr/sbin/screencapture", &args)?;
    if !output_path.exists() {
        return Err(anyhow!("Screenshot cancelled or output not created"));
    }
    Ok(output_path.to_path_buf())
}

/// Runs 100% on-device OCR using Apple's native Vision framework (`VNRecognizeTextRequest`).
/// Works completely offline on macOS 14+ with zero external model downloads.
pub fn recognize_text_vision(image_path: &Path, languages: &[String]) -> Result<String> {
    if !image_path.exists() {
        return Err(anyhow!("Image file not found: {}", image_path.display()));
    }
    let lang_arg = languages.join(",");
    let swift_script = r#"
import Foundation
import Vision
import AppKit

let args = CommandLine.arguments
guard args.count >= 2 else { exit(1) }
let url = URL(fileURLWithPath: args[1])
guard let image = NSImage(contentsOf: url),
      let cgImage = image.cgImage(forProposedRect: nil, context: nil, hints: nil) else {
    fputs("Failed to load image\n", stderr)
    exit(2)
}
let request = VNRecognizeTextRequest()
request.recognitionLevel = .accurate
request.usesLanguageCorrection = true
if args.count >= 3 && !args[2].isEmpty {
    request.recognitionLanguages = args[2].split(separator: ",").map(String.init)
}
let handler = VNImageRequestHandler(cgImage: cgImage, options: [:])
do {
    try handler.perform([request])
    let lines = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }
    print(lines.joined(separator: "\n"))
} catch {
    fputs("\(error)\n", stderr)
    exit(3)
}
"#;

    let mut child = Command::new("/usr/bin/swift")
        .arg("-")
        .arg(image_path.to_string_lossy().as_ref())
        .arg(&lang_arg)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        stdin.write_all(swift_script.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(anyhow!(
            "Apple Vision OCR failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Starts a hardware-accelerated screen recording via `/usr/sbin/screencapture -v`.
pub fn start_screen_recording(output_path: &Path, include_audio: bool) -> Result<Child> {
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut cmd = Command::new("/usr/sbin/screencapture");
    cmd.arg("-v");
    if include_audio {
        cmd.arg("-g");
    }
    cmd.arg(output_path);
    cmd.stdout(Stdio::null()).stderr(Stdio::null());
    Ok(cmd.spawn()?)
}

/// Opens Apple's native magnifying-glass screen eyedropper (`NSColorSampler`) and returns `#RRGGBB`.
pub fn pick_screen_color_native() -> Result<String> {
    let swift_script = r##"
import AppKit
let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let sampler = NSColorSampler()
sampler.show { selected in
    if let c = selected?.usingColorSpace(.sRGB) {
        let r = Int(round(c.redComponent * 255))
        let g = Int(round(c.greenComponent * 255))
        let b = Int(round(c.blueComponent * 255))
        print(String(format: "#%02X%02X%02X", r, g, b))
        exit(0)
    } else {
        exit(1)
    }
}
RunLoop.main.run()
"##;
    let mut child = Command::new("/usr/bin/swift")
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        stdin.write_all(swift_script.as_bytes())?;
    }
    let output = child.wait_with_output()?;
    if output.status.success() {
        let hex = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if hex.starts_with('#') && hex.len() == 7 {
            return Ok(hex);
        }
    }
    Err(anyhow!("Color picking cancelled"))
}
