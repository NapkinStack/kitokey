#!/usr/bin/env bash
# bundle.sh <program> <folder> <minimum> [entitlements]: Probe.app, signed ad hoc.
set -euo pipefail
app="$2/Probe.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$1" "$app/Contents/MacOS/probe"
cp "$(dirname "$0")/Probe.storekit" "$app/Contents/Resources/"
cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>com.napkinstack.kitokey.probe</string>
<key>CFBundleExecutable</key><string>probe</string>
<key>CFBundleName</key><string>Probe</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>1.0</string>
<key>CFBundleVersion</key><string>1</string>
<key>LSMinimumSystemVersion</key><string>$3</string>
</dict></plist>
PLIST
codesign --force --sign - ${4:+--entitlements "$4"} "$app"
