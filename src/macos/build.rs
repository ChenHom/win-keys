//! Compile the small AppKit bridge into the CLI with the installed Apple tools.
use std::{env, path::PathBuf, process::Command};

fn main() {
    const SOURCE: &str = "src/macos/finder.m";
    println!("cargo::rerun-if-changed={SOURCE}");
    println!("cargo::rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    let object = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("finder.o");
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64",
        "x86_64" => "x86_64",
        _ => panic!("unsupported macOS architecture"),
    };
    let status = Command::new("/usr/bin/clang")
        .args([
            "-arch",
            arch,
            "-fobjc-arc",
            "-Os",
            "-Wall",
            "-c",
            SOURCE,
            "-o",
        ])
        .arg(&object)
        .env(
            "MACOSX_DEPLOYMENT_TARGET",
            env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| "11.0".into()),
        )
        .status()
        .expect("install Xcode Command Line Tools to compile the Finder bridge");
    assert!(status.success(), "could not compile {SOURCE}");
    println!("cargo::rustc-link-arg-bin=win-keys={}", object.display());
}
