#!/bin/sh
set -eu
cd "$(dirname "$0")"
out="$(pwd)/../../../target/apple-menu-poc"
mkdir -p "$out"
app="$(cd "$out" && pwd)/WinKeysAppleMenu.app"
mkdir -p "$app/Contents/MacOS"
clang -O2 -Wall -Werror -fobjc-arc main.m -framework Carbon -framework Cocoa -o "$app/Contents/MacOS/WinKeysAppleMenu"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>WinKeysAppleMenu</string>
<key>CFBundleName</key><string>WinKeysAppleMenu</string>
<key>CFBundleIdentifier</key><string>local.win-keys.apple-menu-poc</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$app"
codesign --verify --strict "$app"
printf '%s\n' "$app"
