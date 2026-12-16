use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub const DEFAULT_GITHUB_REPO: &str = "Microwave-Microwave/SuperiorMac";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: Option<String>,
    pub html_url: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size_bytes: u64,
    pub checksum_url: Option<String>,
    pub repo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateProgressEvent {
    pub stage: String,
    pub percent: u8,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub message: String,
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    name: Option<String>,
    body: Option<String>,
    published_at: Option<String>,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

pub fn parse_semver(raw: &str) -> (u64, u64, u64) {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or(trimmed);
    let mut parts = core.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    (major, minor, patch)
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    parse_semver(latest) > parse_semver(current)
}

fn select_macos_asset(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
    let arch = std::env::consts::ARCH; // "aarch64" or "x86_64"
    let arch_hints: &[&str] = if arch == "aarch64" {
        &["arm64", "aarch64", "apple-silicon"]
    } else {
        &["x86_64", "x64", "intel"]
    };

    let is_archive = |name: &str| {
        let lower = name.to_ascii_lowercase();
        lower.ends_with(".zip") || lower.ends_with(".tar.gz") || lower.ends_with(".tgz")
    };

    // 1. Exact architecture-matched macOS archive
    if let Some(a) = assets.iter().find(|a| {
        let l = a.name.to_ascii_lowercase();
        is_archive(&l) && arch_hints.iter().any(|h| l.contains(h))
    }) {
        return Some(a);
    }
    // 2. Universal macOS archive
    if let Some(a) = assets.iter().find(|a| {
        let l = a.name.to_ascii_lowercase();
        is_archive(&l) && (l.contains("universal") || l.contains("macos") || l.contains("darwin"))
    }) {
        return Some(a);
    }
    // 3. Any SuperiorMac archive
    assets
        .iter()
        .find(|a| is_archive(&a.name) && a.name.to_ascii_lowercase().contains("superiormac"))
}

pub fn check_for_updates() -> Result<UpdateInfo> {
    let repo = std::env::var("SUPERIORMAC_UPDATE_REPO")
        .unwrap_or_else(|_| DEFAULT_GITHUB_REPO.to_string());
    let api_base = std::env::var("SUPERIORMAC_UPDATE_API_BASE")
        .unwrap_or_else(|_| "https://api.github.com".to_string());
    let url = format!(
        "{}/repos/{}/releases/latest",
        api_base.trim_end_matches('/'),
        repo
    );

    let ua = format!("SuperiorMac/{}", CURRENT_VERSION);
    let output = Command::new("/usr/bin/curl")
        .args([
            "-fsSL",
            "--max-time",
            "12",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {}", ua),
            &url,
        ])
        .output()
        .context("Failed to execute curl to check GitHub Releases")?;

    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if err.contains("404") {
            return Ok(UpdateInfo {
                current_version: CURRENT_VERSION.to_string(),
                latest_version: CURRENT_VERSION.to_string(),
                update_available: false,
                release_name: format!("SuperiorMac v{}", CURRENT_VERSION),
                release_notes: "No published GitHub releases found yet.".to_string(),
                published_at: None,
                html_url: format!("https://github.com/{}/releases", repo),
                download_url: None,
                asset_name: None,
                asset_size_bytes: 0,
                checksum_url: None,
                repo,
            });
        }
        return Err(anyhow!("Update check failed: {}", err));
    }

    let release: GitHubRelease =
        serde_json::from_slice(&output.stdout).context("Invalid GitHub Releases JSON")?;

    if release.draft || release.prerelease {
        return Ok(UpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            update_available: false,
            release_name: format!("SuperiorMac v{}", CURRENT_VERSION),
            release_notes: "You are on the latest stable release.".to_string(),
            published_at: release.published_at,
            html_url: release.html_url,
            download_url: None,
            asset_name: None,
            asset_size_bytes: 0,
            checksum_url: None,
            repo,
        });
    }

    let latest_clean = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    let asset = select_macos_asset(&release.assets);
    let checksum_asset = release.assets.iter().find(|a| {
        let l = a.name.to_ascii_lowercase();
        l.contains("sha256") || l.contains("checksum")
    });

    let update_available = is_newer_version(CURRENT_VERSION, &latest_clean) && asset.is_some();

    Ok(UpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: latest_clean,
        update_available,
        release_name: release
            .name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| release.tag_name.clone()),
        release_notes: release.body.unwrap_or_default(),
        published_at: release.published_at,
        html_url: release.html_url,
        download_url: asset.map(|a| a.browser_download_url.clone()),
        asset_name: asset.map(|a| a.name.clone()),
        asset_size_bytes: asset.map(|a| a.size).unwrap_or(0),
        checksum_url: checksum_asset.map(|a| a.browser_download_url.clone()),
        repo,
    })
}

fn emit_progress(
    app: &AppHandle,
    stage: &str,
    percent: u8,
    downloaded_bytes: u64,
    total_bytes: u64,
    message: impl Into<String>,
) {
    let _ = app.emit(
        "updater:progress",
        UpdateProgressEvent {
            stage: stage.to_string(),
            percent,
            downloaded_bytes,
            total_bytes,
            message: message.into(),
        },
    );
}

fn verify_sha256_file(file_path: &Path, checksum_url: &str, asset_name: &str) -> Result<()> {
    let ua = format!("SuperiorMac/{}", CURRENT_VERSION);
    let sums_out = Command::new("/usr/bin/curl")
        .args([
            "-fsSL",
            "--max-time",
            "15",
            "-H",
            &format!("User-Agent: {}", ua),
            checksum_url,
        ])
        .output()
        .context("Failed to fetch SHA256SUMS.txt")?;
    if !sums_out.status.success() {
        return Err(anyhow!("Could not download checksum manifest"));
    }
    let sums_txt = String::from_utf8_lossy(&sums_out.stdout);
    let expected = parse_expected_sha256(&sums_txt, asset_name)
        .ok_or_else(|| anyhow!("No SHA-256 entry found for '{}' in checksum file", asset_name))?;

    let actual_out = Command::new("/usr/bin/shasum")
        .args(["-a", "256", &file_path.to_string_lossy()])
        .output()
        .context("Failed to run shasum")?;
    if !actual_out.status.success() {
        return Err(anyhow!("shasum failed"));
    }
    let actual = String::from_utf8_lossy(&actual_out.stdout)
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    if actual != expected {
        return Err(anyhow!(
            "SHA-256 checksum mismatch! Expected {}, got {}",
            expected,
            actual
        ));
    }
    Ok(())
}

pub fn parse_expected_sha256(manifest: &str, asset_name: &str) -> Option<String> {
    for line in manifest.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if (name == asset_name || name.ends_with(&format!("/{}", asset_name))) && hash.len() == 64 {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn find_extracted_app(dir: &Path) -> Option<PathBuf> {
    let direct = dir.join("SuperiorMac.app");
    if direct.is_dir() {
        return Some(direct);
    }
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && p.extension().and_then(|e| e.to_str()) == Some("app") {
                return Some(p);
            }
            if p.is_dir() {
                if let Some(found) = find_extracted_app(&p) {
                    return Some(found);
                }
            }
        }
    }
    None
}

/// Resolves the macOS `.app` bundle path to replace. Falls back to `/Applications/SuperiorMac.app`
/// if running from a read-only DMG mount or dev binary outside a `.app`.
fn resolve_target_app_bundle() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors() {
            if anc.extension().and_then(|e| e.to_str()) == Some("app") {
                let s = anc.to_string_lossy();
                if !s.starts_with("/Volumes/") {
                    return anc.to_path_buf();
                }
            }
        }
    }
    PathBuf::from("/Applications/SuperiorMac.app")
}

/// Downloads the GitHub Release asset, verifies SHA-256 checksum, extracts the macOS `.app` bundle,
/// clears Gatekeeper quarantine, atomically replaces the current bundle, and relaunches SuperiorMac.
pub fn download_and_install_update(app: &AppHandle, info: &UpdateInfo) -> Result<()> {
    let download_url = info
        .download_url
        .as_deref()
        .ok_or_else(|| anyhow!("No downloadable macOS asset found on this release"))?;
    let asset_name = info
        .asset_name
        .as_deref()
        .unwrap_or("SuperiorMac-macos-arm64.zip");

    let stage_dir = std::env::temp_dir().join(format!("superiormac-update-{}", uuid::Uuid::new_v4()));
    let extract_dir = stage_dir.join("extracted");
    fs::create_dir_all(&extract_dir)?;
    let archive_path = stage_dir.join(asset_name);

    emit_progress(
        app,
        "downloading",
        2,
        0,
        info.asset_size_bytes,
        format!("Downloading {}...", asset_name),
    );

    // Stream progress by polling downloaded file size while curl writes
    let done_flag = Arc::new(AtomicBool::new(false));
    let done_clone = Arc::clone(&done_flag);
    let app_prog = app.clone();
    let archive_watch = archive_path.clone();
    let total = info.asset_size_bytes;
    let progress_thread = std::thread::spawn(move || {
        while !done_clone.load(Ordering::Relaxed) {
            if let Ok(meta) = fs::metadata(&archive_watch) {
                let dl = meta.len();
                let pct = if total > 0 {
                    ((dl as f64 / total as f64) * 78.0).clamp(2.0, 78.0) as u8
                } else {
                    35
                };
                emit_progress(
                    &app_prog,
                    "downloading",
                    pct,
                    dl,
                    total,
                    format!("Downloading update ({:.1} MB)...", dl as f64 / 1_048_576.0),
                );
            }
            std::thread::sleep(Duration::from_millis(140));
        }
    });

    let ua = format!("SuperiorMac/{}", CURRENT_VERSION);
    let dl_status = Command::new("/usr/bin/curl")
        .args([
            "-fL",
            "--silent",
            "--show-error",
            "--max-time",
            "300",
            "-H",
            &format!("User-Agent: {}", ua),
            "-o",
            &archive_path.to_string_lossy(),
            download_url,
        ])
        .output();

    done_flag.store(true, Ordering::Relaxed);
    let _ = progress_thread.join();

    let dl_out = dl_status.context("Failed to execute curl download")?;
    if !dl_out.status.success() {
        let _ = fs::remove_dir_all(&stage_dir);
        let err = String::from_utf8_lossy(&dl_out.stderr).trim().to_string();
        emit_progress(app, "error", 0, 0, total, format!("Download failed: {}", err));
        return Err(anyhow!("Download failed: {}", err));
    }

    // Verify SHA-256 checksum if published
    if let Some(checksum_url) = info.checksum_url.as_deref() {
        emit_progress(app, "verifying", 82, total, total, "Verifying SHA-256 checksum...");
        if let Err(e) = verify_sha256_file(&archive_path, checksum_url, asset_name) {
            let _ = fs::remove_dir_all(&stage_dir);
            emit_progress(app, "error", 0, 0, total, e.to_string());
            return Err(e);
        }
    }

    // Extract with Apple's ditto (preserves macOS bundle structure, symlinks & permissions)
    emit_progress(app, "extracting", 88, total, total, "Extracting macOS application bundle...");
    let lower_name = asset_name.to_ascii_lowercase();
    let extract_status = if lower_name.ends_with(".zip") {
        Command::new("/usr/bin/ditto")
            .args([
                "-x",
                "-k",
                &archive_path.to_string_lossy(),
                &extract_dir.to_string_lossy(),
            ])
            .status()
    } else {
        Command::new("/usr/bin/tar")
            .args([
                "-xzf",
                &archive_path.to_string_lossy(),
                "-C",
                &extract_dir.to_string_lossy(),
            ])
            .status()
    }
    .context("Failed to extract release archive")?;

    if !extract_status.success() {
        let _ = fs::remove_dir_all(&stage_dir);
        return Err(anyhow!("Failed to unpack release archive"));
    }

    let new_app = find_extracted_app(&extract_dir)
        .ok_or_else(|| anyhow!("Release archive did not contain SuperiorMac.app"))?;

    // Validate the macOS bundle executable exists
    let macos_dir = new_app.join("Contents/MacOS");
    if !macos_dir.is_dir() || fs::read_dir(&macos_dir)?.next().is_none() {
        let _ = fs::remove_dir_all(&stage_dir);
        return Err(anyhow!("Extracted SuperiorMac.app is missing Contents/MacOS binary"));
    }

    // Strip macOS quarantine attribute so Gatekeeper does not block relaunch
    let _ = Command::new("/usr/bin/xattr")
        .args(["-dr", "com.apple.quarantine", &new_app.to_string_lossy()])
        .status();

    let target_app = resolve_target_app_bundle();
    emit_progress(
        app,
        "installing",
        95,
        total,
        total,
        format!("Installing to {}...", target_app.display()),
    );

    // Write clean atomic swap + relaunch script
    let script_path = stage_dir.join("apply_update.sh");
    let script_body = r#"#!/bin/sh
set -e
OLD_PID="$1"
NEW_APP="$2"
TARGET_APP="$3"
STAGE_DIR="$4"

i=0
while kill -0 "$OLD_PID" 2>/dev/null && [ $i -lt 75 ]; do
  sleep 0.2
  i=$((i + 1))
done

TARGET_DIR="$(dirname "$TARGET_APP")"
mkdir -p "$TARGET_DIR" 2>/dev/null || true

if [ -w "$TARGET_DIR" ] && { [ ! -e "$TARGET_APP" ] || [ -w "$TARGET_APP" ]; }; then
  BAK="${TARGET_APP}.old.$$"
  if [ -e "$TARGET_APP" ]; then
    mv "$TARGET_APP" "$BAK"
  fi
  if mv "$NEW_APP" "$TARGET_APP"; then
    rm -rf "$BAK"
  else
    if [ -e "$BAK" ]; then
      mv "$BAK" "$TARGET_APP"
    fi
    exit 1
  fi
else
  /usr/bin/osascript -e "do shell script \"rm -rf '\" & \"$TARGET_APP\" & \"' && mv '\" & \"$NEW_APP\" & \"' '\" & \"$TARGET_APP\" & \"'\" with administrator privileges"
fi

/usr/bin/xattr -dr com.apple.quarantine "$TARGET_APP" 2>/dev/null || true
rm -rf "$STAGE_DIR"
/usr/bin/open -n "$TARGET_APP"
"#;
    fs::write(&script_path, script_body)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&script_path, fs::Permissions::from_mode(0o755));
    }

    let pid = std::process::id().to_string();
    Command::new("/bin/sh")
        .args([
            &script_path.to_string_lossy().to_string(),
            &pid,
            &new_app.to_string_lossy().to_string(),
            &target_app.to_string_lossy().to_string(),
            &stage_dir.to_string_lossy().to_string(),
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to spawn macOS atomic swap helper")?;

    emit_progress(
        app,
        "relaunching",
        100,
        total,
        total,
        format!("Relaunching SuperiorMac v{}...", info.latest_version),
    );

    let app_exit = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(350));
        app_exit.exit(0);
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_works() {
        assert!(is_newer_version("0.1.0", "0.1.1"));
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.9.9", "1.0.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));
    }

    #[test]
    fn checksum_manifest_parser_matches_asset() {
        let manifest = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  SuperiorMac-macos-arm64.zip\n";
        assert_eq!(
            parse_expected_sha256(manifest, "SuperiorMac-macos-arm64.zip").as_deref(),
            Some("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")
        );
        assert!(parse_expected_sha256(manifest, "other.zip").is_none());
    }
}
