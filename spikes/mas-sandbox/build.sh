#!/usr/bin/env bash
# Builds « Kitokey Test » (sandboxed) and « Kitokey Tone » (not), universal, signed ad hoc, into
# kitokey-sandbox-test.zip. On a Mac with Xcode's command-line tools:
#   bash spikes/mas-sandbox/build.sh [out-folder]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=${1:-$here/build}
rm -rf "$out" && mkdir -p "$out/zip"
build() { # folder, executable, app name, entitlements or empty
  local app="$out/zip/$3.app"
  mkdir -p "$app/Contents/MacOS"
  for arch in arm64 x86_64; do
    xcrun swiftc -O -target "$arch-apple-macos13.0" -o "$out/$2-$arch" "$here/$1/main.swift"
  done
  lipo -create -output "$app/Contents/MacOS/$2" "$out/$2-arm64" "$out/$2-x86_64"
  cp "$here/$1/Info.plist" "$app/Contents/Info.plist"
  plutil -lint "$app/Contents/Info.plist"
  # Ad hoc: the sandbox comes from the entitlement, whoever signs; the run says whether it is on.
  codesign --force --sign - --options runtime ${4:+--entitlements "$here/$1/$4"} "$app"
  codesign --verify --strict --verbose=2 "$app"
}
build test KitokeyTest "Kitokey Test" test.entitlements
build tone KitokeyTone "Kitokey Tone" ""
codesign -d --entitlements - "$out/zip/Kitokey Test.app" 2>/dev/null | grep -q app-sandbox
(cd "$out/zip" && zip -qry "$out/kitokey-sandbox-test.zip" "Kitokey Test.app" "Kitokey Tone.app")
echo "$out/kitokey-sandbox-test.zip"
