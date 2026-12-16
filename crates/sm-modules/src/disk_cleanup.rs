use anyhow::{anyhow, Result};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupCategory {
    pub id: String,
    pub name: String,
    pub description: String,
    pub path: String,
    pub size_bytes: u64,
    pub file_count: usize,
    pub safe_to_clear: bool,
    pub exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateGroup {
    pub hash: String,
    pub size_bytes: u64,
    pub wasted_bytes: u64,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskScanReport {
    pub categories: Vec<CleanupCategory>,
    pub total_reclaimable_bytes: u64,
    pub scanned_at: String,
}

const PROTECTED_SEGMENTS: &[&str] = &[
    "Library/Keychains",
    "Library/Messages",
    "Library/Mail",
    "Library/Mobile Documents",
    "Photos Library.photoslibrary",
    ".ssh",
    ".gnupg",
];

pub fn is_protected_path(path: &Path) -> bool {
    let s = path.to_string_lossy();
    PROTECTED_SEGMENTS.iter().any(|seg| s.contains(seg))
}

fn dir_stats(root: &Path, max_depth: usize) -> (u64, usize) {
    if !root.exists() {
        return (0, 0);
    }
    let mut size = 0u64;
    let mut count = 0usize;
    for entry in WalkDir::new(root).max_depth(max_depth).into_iter().flatten() {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                size += meta.len();
                count += 1;
            }
        }
    }
    (size, count)
}

/// Scans well-known safe macOS & developer cache locations in parallel.
pub fn scan_cleanup_categories() -> DiskScanReport {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
    let specs: Vec<(&str, &str, &str, PathBuf, bool, usize)> = vec![
        (
            "user_caches",
            "App Caches",
            "Temporary cached files recreated automatically by macOS apps.",
            home.join("Library/Caches"),
            true,
            3,
        ),
        (
            "user_logs",
            "Application Logs",
            "Diagnostic and app log files.",
            home.join("Library/Logs"),
            true,
            3,
        ),
        (
            "xcode_derived",
            "Xcode DerivedData",
            "Intermediate Xcode build artifacts; safe to rebuild.",
            home.join("Library/Developer/Xcode/DerivedData"),
            true,
            4,
        ),
        (
            "homebrew_cache",
            "Homebrew Cache",
            "Downloaded Homebrew bottle archives.",
            home.join("Library/Caches/Homebrew"),
            true,
            3,
        ),
        (
            "npm_cache",
            "npm Cache",
            "Cached Node.js package tarballs.",
            home.join(".npm/_cacache"),
            true,
            3,
        ),
        (
            "cargo_cache",
            "Cargo Registry Cache",
            "Downloaded Rust crate archives in ~/.cargo/registry/cache.",
            home.join(".cargo/registry/cache"),
            true,
            3,
        ),
        (
            "pip_cache",
            "Python pip Cache",
            "Cached Python wheel packages.",
            home.join("Library/Caches/pip"),
            true,
            3,
        ),
        (
            "trash",
            "macOS Trash",
            "Items already moved to Trash awaiting permanent deletion.",
            home.join(".Trash"),
            false,
            2,
        ),
    ];

    let categories: Vec<CleanupCategory> = specs
        .into_par_iter()
        .map(|(id, name, desc, path, safe, depth)| {
            let exists = path.exists();
            let (size_bytes, file_count) = if exists {
                dir_stats(&path, depth)
            } else {
                (0, 0)
            };
            CleanupCategory {
                id: id.to_string(),
                name: name.to_string(),
                description: desc.to_string(),
                path: path.to_string_lossy().to_string(),
                size_bytes,
                file_count,
                safe_to_clear: safe,
                exists,
            }
        })
        .collect();

    let total_reclaimable_bytes = categories
        .iter()
        .filter(|c| c.safe_to_clear)
        .map(|c| c.size_bytes)
        .sum();

    DiskScanReport {
        categories,
        total_reclaimable_bytes,
        scanned_at: chrono::Utc::now().to_rfc3339(),
    }
}

fn partial_hash(path: &Path) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut buf = [0u8; 8192];
    let n = file.read(&mut buf).ok()?;
    Some(*blake3::hash(&buf[..n]).as_bytes())
}

fn full_hash(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hasher.finalize().to_hex().to_string())
}

/// Blazing-fast 3-stage parallel duplicate finder (size -> 8KB BLAKE3 -> full BLAKE3).
pub fn find_duplicates(root: &Path, min_size_bytes: u64, max_groups: usize) -> Result<Vec<DuplicateGroup>> {
    if !root.exists() {
        return Err(anyhow!("Folder does not exist: {}", root.display()));
    }
    if is_protected_path(root) {
        return Err(anyhow!("Refusing to scan protected macOS folder"));
    }

    // Stage 1: Group by exact file size
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for entry in WalkDir::new(root).max_depth(6).into_iter().flatten() {
        if !entry.file_type().is_file() || is_protected_path(entry.path()) {
            continue;
        }
        if let Ok(meta) = entry.metadata() {
            let sz = meta.len();
            if sz >= min_size_bytes {
                by_size.entry(sz).or_default().push(entry.into_path());
            }
        }
    }

    // Stage 2: Partial 8KB BLAKE3 in parallel for same-size candidates
    let size_candidates: Vec<(u64, Vec<PathBuf>)> = by_size
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .collect();

    let mut groups: Vec<DuplicateGroup> = size_candidates
        .into_par_iter()
        .flat_map(|(size, paths)| {
            let mut by_partial: HashMap<[u8; 32], Vec<PathBuf>> = HashMap::new();
            for p in paths {
                if let Some(h) = partial_hash(&p) {
                    by_partial.entry(h).or_default().push(p);
                }
            }
            // Stage 3: Full BLAKE3 hash for partial collisions
            let mut local_groups = Vec::new();
            for (_, p_paths) in by_partial.into_iter().filter(|(_, v)| v.len() > 1) {
                let mut by_full: HashMap<String, Vec<String>> = HashMap::new();
                for p in p_paths {
                    if let Some(fh) = full_hash(&p) {
                        by_full
                            .entry(fh)
                            .or_default()
                            .push(p.to_string_lossy().to_string());
                    }
                }
                for (hash, files) in by_full.into_iter().filter(|(_, v)| v.len() > 1) {
                    let wasted = size * (files.len() as u64 - 1);
                    local_groups.push(DuplicateGroup {
                        hash,
                        size_bytes: size,
                        wasted_bytes: wasted,
                        files,
                    });
                }
            }
            local_groups
        })
        .collect();

    groups.sort_by_key(|a| std::cmp::Reverse(a.wasted_bytes));
    groups.truncate(max_groups);
    Ok(groups)
}

/// Safely moves a non-protected path to macOS Trash.
pub fn safe_trash_path(path: &Path) -> Result<()> {
    if is_protected_path(path) {
        return Err(anyhow!(
            "SuperiorMac refuses to remove protected macOS path: {}",
            path.display()
        ));
    }
    sm_macos::system::move_to_trash(path)
}

/// Safely moves top-level entries inside an approved cache category to macOS Trash.
pub fn clear_safe_category_to_trash(category_id: &str) -> Result<usize> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
    let dir = match category_id {
        "user_caches" => home.join("Library/Caches"),
        "user_logs" => home.join("Library/Logs"),
        "xcode_derived" => home.join("Library/Developer/Xcode/DerivedData"),
        "homebrew_cache" => home.join("Library/Caches/Homebrew"),
        "npm_cache" => home.join(".npm/_cacache"),
        "cargo_cache" => home.join(".cargo/registry/cache"),
        "pip_cache" => home.join("Library/Caches/pip"),
        _ => return Err(anyhow!("Category '{}' is not eligible for one-click clearing", category_id)),
    };
    if !dir.exists() {
        return Ok(0);
    }
    let mut moved = 0usize;
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            // Never touch SuperiorMac's own files or Apple protected paths
            if is_protected_path(&p)
                || p.file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| s.to_lowercase().contains("superiormac"))
                    .unwrap_or(false)
            {
                continue;
            }
            if sm_macos::system::move_to_trash(&p).is_ok() {
                moved += 1;
            }
        }
    }
    Ok(moved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_finder_detects_identical_files() {
        let dir = std::env::temp_dir().join(format!("sm_dup_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let payload = vec![42u8; 2048];
        std::fs::write(dir.join("a.bin"), &payload).unwrap();
        std::fs::write(dir.join("b.bin"), &payload).unwrap();
        std::fs::write(dir.join("c.bin"), vec![7u8; 2048]).unwrap();

        let dups = find_duplicates(&dir, 1024, 20).unwrap();
        assert_eq!(dups.len(), 1);
        assert_eq!(dups[0].files.len(), 2);
        assert_eq!(dups[0].wasted_bytes, 2048);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn protected_paths_blocked() {
        assert!(is_protected_path(Path::new("/Users/test/Library/Keychains/login.keychain")));
        assert!(!is_protected_path(Path::new("/Users/test/Downloads/archive.zip")));
    }
}
