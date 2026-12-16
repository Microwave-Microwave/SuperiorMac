use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionPreset {
    pub id: String,
    pub name: String,
    pub category: String,
    pub target_format: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionResult {
    pub input_path: String,
    pub output_path: String,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub savings_pct: f32,
    pub engine: String,
}

pub fn built_in_presets() -> Vec<ConversionPreset> {
    vec![
        ConversionPreset {
            id: "web-webp".into(),
            name: "Web-Ready WebP".into(),
            category: "Image".into(),
            target_format: "webp".into(),
            description: "Fast Rust-native conversion to compact WebP.".into(),
        },
        ConversionPreset {
            id: "share-jpg".into(),
            name: "Compact JPEG".into(),
            category: "Image".into(),
            target_format: "jpg".into(),
            description: "High-compatibility JPEG for sharing and email.".into(),
        },
        ConversionPreset {
            id: "lossless-png".into(),
            name: "Lossless PNG".into(),
            category: "Image".into(),
            target_format: "png".into(),
            description: "Crisp lossless PNG for screenshots and UI.".into(),
        },
        ConversionPreset {
            id: "archive-zstd".into(),
            name: "Zstandard (.zst)".into(),
            category: "Archive".into(),
            target_format: "zst".into(),
            description: "Ultra-fast Zstd compression in pure Rust.".into(),
        },
        ConversionPreset {
            id: "archive-zip".into(),
            name: "Universal ZIP".into(),
            category: "Archive".into(),
            target_format: "zip".into(),
            description: "Standard deflated ZIP archive.".into(),
        },
        ConversionPreset {
            id: "video-mp4".into(),
            name: "H.264 MP4 (VideoToolbox)".into(),
            category: "Video".into(),
            target_format: "mp4".into(),
            description: "Apple Silicon hardware-encoded MP4 via ffmpeg.".into(),
        },
        ConversionPreset {
            id: "video-gif".into(),
            name: "High-Quality Palette GIF".into(),
            category: "Video".into(),
            target_format: "gif".into(),
            description: "2-pass palettegen GIF optimized for docs & Slack.".into(),
        },
        ConversionPreset {
            id: "audio-mp3".into(),
            name: "MP3 Audio (192 kbps)".into(),
            category: "Audio".into(),
            target_format: "mp3".into(),
            description: "Extract or transcode audio to MP3 via ffmpeg.".into(),
        },
        ConversionPreset {
            id: "audio-flac".into(),
            name: "Lossless FLAC".into(),
            category: "Audio".into(),
            target_format: "flac".into(),
            description: "Archival lossless audio via ffmpeg.".into(),
        },
    ]
}

pub fn supported_formats_for_file(path: &Path) -> Vec<String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "tiff" | "tif" | "ico" => {
            vec!["png", "jpg", "webp", "gif", "bmp", "tiff", "ico", "zst", "zip"]
                .into_iter()
                .map(String::from)
                .collect()
        }
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" => {
            vec!["mp4", "mov", "webm", "gif", "mp3", "wav", "flac", "zst", "zip"]
                .into_iter()
                .map(String::from)
                .collect()
        }
        "mp3" | "wav" | "flac" | "m4a" | "aac" | "ogg" | "aiff" => {
            vec!["mp3", "wav", "flac", "m4a", "ogg", "zst", "zip"]
                .into_iter()
                .map(String::from)
                .collect()
        }
        _ => vec!["zst".to_string(), "zip".to_string()],
    }
}

fn resolve_output_path(input: &Path, target_format: &str, out_dir: Option<&Path>) -> PathBuf {
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("converted");
    let parent = out_dir.unwrap_or_else(|| input.parent().unwrap_or(Path::new(".")));
    let ext = target_format.trim_start_matches('.').to_lowercase();
    let candidate = if ext == "zst" {
        let fname = input
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("file");
        parent.join(format!("{}.zst", fname))
    } else {
        parent.join(format!("{}.{}", stem, ext))
    };
    if candidate == input {
        parent.join(format!("{}_converted.{}", stem, ext))
    } else {
        candidate
    }
}

fn find_ffmpeg() -> Option<PathBuf> {
    for p in ["/opt/homebrew/bin/ffmpeg", "/usr/local/bin/ffmpeg", "/usr/bin/ffmpeg"] {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    None
}

/// Converts an image, archive, video, or audio file using pure Rust crates where possible
/// and hardware-accelerated `ffmpeg` for video/audio codecs.
pub fn convert_file(
    input: &Path,
    target_format: &str,
    out_dir: Option<&Path>,
) -> Result<ConversionResult> {
    if !input.exists() {
        return Err(anyhow!("Input file not found: {}", input.display()));
    }
    let fmt = target_format.trim_start_matches('.').to_lowercase();
    let output = resolve_output_path(input, &fmt, out_dir);
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let input_bytes = std::fs::metadata(input)?.len();

    let engine = match fmt.as_str() {
        "zst" => {
            let mut src = File::open(input)?;
            let dst = File::create(&output)?;
            let mut encoder = zstd::stream::write::Encoder::new(dst, 6)?;
            std::io::copy(&mut src, &mut encoder)?;
            encoder.finish()?;
            "rust-zstd"
        }
        "zip" => {
            let dst = File::create(&output)?;
            let mut zip_writer = zip::ZipWriter::new(dst);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            let name = input
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file");
            zip_writer.start_file(name, options)?;
            let mut src = File::open(input)?;
            let mut buf = Vec::new();
            src.read_to_end(&mut buf)?;
            zip_writer.write_all(&buf)?;
            zip_writer.finish()?;
            "rust-zip"
        }
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tiff" | "ico" => {
            let img = image::open(input)?;
            let target_img = if fmt == "jpg" || fmt == "jpeg" {
                image::DynamicImage::ImageRgb8(img.to_rgb8())
            } else {
                img
            };
            target_img.save(&output)?;
            "rust-image"
        }
        "mp4" | "mov" | "webm" | "gif" | "mp3" | "wav" | "flac" | "m4a" | "ogg" => {
            let ffmpeg = find_ffmpeg().ok_or_else(|| {
                anyhow!("ffmpeg not found (install via `brew install ffmpeg`)")
            })?;
            let mut cmd = Command::new(ffmpeg);
            cmd.args(["-y", "-i"]).arg(input);
            match fmt.as_str() {
                "mp4" => {
                    cmd.args(["-c:v", "h264_videotoolbox", "-b:v", "6M", "-c:a", "aac"]);
                }
                "gif" => {
                    cmd.args([
                        "-vf",
                        "fps=15,scale=960:-1:flags=lanczos,split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse",
                    ]);
                }
                "mp3" => {
                    cmd.args(["-vn", "-b:a", "192k"]);
                }
                _ => {}
            }
            cmd.arg(&output);
            let status = cmd.output()?;
            if !status.status.success() {
                return Err(anyhow!(
                    "ffmpeg failed: {}",
                    String::from_utf8_lossy(&status.stderr)
                ));
            }
            "ffmpeg"
        }
        _ => return Err(anyhow!("Unsupported target format: {}", fmt)),
    };

    let output_bytes = std::fs::metadata(&output)?.len();
    let savings_pct = if input_bytes > 0 {
        (((input_bytes as f64 - output_bytes as f64) / input_bytes as f64) * 1000.0).round() as f32
            / 10.0
    } else {
        0.0
    };

    Ok(ConversionResult {
        input_path: input.to_string_lossy().to_string(),
        output_path: output.to_string_lossy().to_string(),
        input_bytes,
        output_bytes,
        savings_pct,
        engine: engine.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_png_to_webp_and_zstd() {
        let dir = std::env::temp_dir().join(format!("sm_conv_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("sample.png");
        let img = image::RgbaImage::from_pixel(32, 32, image::Rgba([30, 120, 255, 255]));
        img.save(&src).unwrap();

        let webp = convert_file(&src, "webp", Some(&dir)).unwrap();
        assert!(Path::new(&webp.output_path).exists());
        assert_eq!(webp.engine, "rust-image");

        let zst = convert_file(&src, "zst", Some(&dir)).unwrap();
        assert!(Path::new(&zst.output_path).exists());
        assert_eq!(zst.engine, "rust-zstd");

        let zip_res = convert_file(&src, "zip", Some(&dir)).unwrap();
        assert!(Path::new(&zip_res.output_path).exists());
        assert_eq!(zip_res.engine, "rust-zip");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
