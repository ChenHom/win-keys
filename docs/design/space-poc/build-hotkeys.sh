#!/bin/sh
set -eu
cd "$(dirname "$0")"
app="$(mktemp -d /private/tmp/win-keys.XXXXXX)/WinKeysHotkeyTest.app"
mkdir -p "$app/Contents/MacOS"
rustc --cfg hotkeys --crate-type staticlib -O native.rs -o "${app%/*}/libwk.a"
clang -O2 -Wall -Werror -fobjc-arc hotkeys.m "${app%/*}/libwk.a" -framework Cocoa -o "$app/Contents/MacOS/WinKeysHotkeyTest"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>WinKeysHotkeyTest</string>
<key>CFBundleName</key><string>WinKeysHotkeyTest</string>
<key>CFBundleIdentifier</key><string>local.win-keys.hotkey-test</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$app"
codesign --verify --strict "$app"
printf '%s\n' "$app"
