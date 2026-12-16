use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=swift/superiormac-helper.swift");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "macos" {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let swift_src = manifest_dir.join("swift/superiormac-helper.swift");
    let out_bin = out_dir.join("superiormac-helper");

    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x86_64",
        _ => "arm64",
    };
    let target_triple = format!("{}-apple-macos14.0", arch);

    let status = Command::new("/usr/bin/swiftc")
        .args([
            "-O",
            "-parse-as-library",
            "-target",
            &target_triple,
            "-file-prefix-map",
            &format!("{}=/src", manifest_dir.display()),
            "-o",
        ])
        .arg(&out_bin)
        .arg(&swift_src)
        .status()
        .expect("Failed to execute /usr/bin/swiftc to build superiormac-helper");

    assert!(
        status.success(),
        "swiftc failed while compiling superiormac-helper.swift"
    );

    // Strip local debug symbols so binary stays tiny and clean
    let _ = Command::new("/usr/bin/strip").args(["-x"]).arg(&out_bin).status();

    // Copy alongside target/{debug,release}/superiormac-helper for dev, tests, and release bundling.
    // Walk up past Cargo's `build/` directory (works across both legacy and new Cargo target layouts).
    if let Some(build_dir) = out_dir
        .ancestors()
        .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
    {
        if let Some(profile_dir) = build_dir.parent() {
            let dest = profile_dir.join("superiormac-helper");
            fs::copy(&out_bin, &dest)
                .expect("Failed to copy superiormac-helper into Cargo profile directory");
        }
    }
}
