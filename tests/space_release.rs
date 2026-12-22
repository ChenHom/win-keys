// Run the native focus guard regression without a live event tap or TCC access.
use std::process::Command;

#[test]
fn release_never_raises_a_sibling_on_the_switched_display() {
    let binary =
        std::path::Path::new(env!("CARGO_BIN_EXE_win-keys")).with_file_name("space-release-test");
    let compiled = Command::new("/usr/bin/clang")
        .args([
            "-Wall",
            "-Werror",
            "-fobjc-arc",
            "-framework",
            "AppKit",
            "-framework",
            "ApplicationServices",
            "tests/space-release.m",
            "-o",
        ])
        .arg(&binary)
        .status()
        .unwrap();
    assert!(compiled.success());
    assert!(Command::new(binary).status().unwrap().success());
}
