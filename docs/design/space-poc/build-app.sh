#!/bin/sh
set -eu
cd "$(dirname "$0")"
app="$(mktemp -d /private/tmp/win-keys.XXXXXX)/WinKeysArrowTest.app"
mkdir -p "$app/Contents/MacOS"
rustc -O native.rs -o "$app/Contents/MacOS/WinKeysArrowTest"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>WinKeysArrowTest</string>
<key>CFBundleName</key><string>WinKeysArrowTest</string>
<key>CFBundleIdentifier</key><string>local.win-keys.arrow-test</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSUIElement</key><true/>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null
codesign --force --sign - "$app"
codesign --verify --strict "$app"
printf '%s\n' "$app"
