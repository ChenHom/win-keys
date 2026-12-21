#!/bin/sh
set -eu
cd "$(dirname "$0")"
out="$(pwd)/../../../target/monitor-poc"
mkdir -p "$out"
app="$(cd "$out" && pwd)/WinKeysMonitor.app"
mkdir -p "$app/Contents/MacOS"
rustc --cfg hotkeys --crate-type staticlib -O ../space-poc/native.rs -o "${app%/*}/libwk.a"
clang -O2 -Wall -Werror -fobjc-arc main.m "${app%/*}/libwk.a" -framework Cocoa -o "$app/Contents/MacOS/WinKeysMonitor"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>WinKeysMonitor</string>
<key>CFBundleName</key><string>WinKeysMonitor</string>
<key>CFBundleIdentifier</key><string>local.win-keys.monitor-poc</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$app"
codesign --verify --strict "$app"
printf '%s\n' "$app"
