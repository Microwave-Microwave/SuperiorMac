use anyhow::{anyhow, Result};
use std::path::PathBuf;

/// Resolves the pre-compiled native `superiormac-helper` Mach-O binary bundled alongside the app
/// (`SuperiorMac.app/Contents/MacOS/superiormac-helper`), avoiding any runtime `/usr/bin/swift`
/// invocation (which would trigger an Xcode Command Line Tools prompt on a brand-new Mac).
pub fn helper_binary_path() -> Result<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        for dir in exe.ancestors().skip(1).take(5) {
            let candidate = dir.join("superiormac-helper");
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err(anyhow!(
        "Bundled superiormac-helper binary not found next to executable"
    ))
}
