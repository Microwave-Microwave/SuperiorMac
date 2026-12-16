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

/// Runs 100% on-device OCR using Apple's native Vision framework (`VNRecognizeTextRequest`)
/// via the pre-compiled bundled `superiormac-helper` binary (zero runtime Xcode CLT needed).
pub fn recognize_text_vision(image_path: &Path, languages: &[String]) -> Result<String> {
    if !image_path.exists() {
        return Err(anyhow!("Image file not found: {}", image_path.display()));
    }
    let helper_bin = crate::helper::helper_binary_path()?;
    let lang_arg = languages.join(",");
    let output = Command::new(helper_bin)
        .arg("ocr")
        .arg(image_path.to_string_lossy().as_ref())
        .arg(&lang_arg)
        .output()?;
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

/// Opens Apple's native magnifying-glass screen eyedropper (`NSColorSampler`) via the pre-compiled
/// bundled `superiormac-helper` binary and returns `#RRGGBB`.
pub fn pick_screen_color_native() -> Result<String> {
    let helper_bin = crate::helper::helper_binary_path()?;
    let output = Command::new(helper_bin).arg("color-picker").output()?;
    if output.status.success() {
        let hex = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if hex.starts_with('#') && hex.len() == 7 {
            return Ok(hex);
        }
    }
    Err(anyhow!("Color picking cancelled"))
}
