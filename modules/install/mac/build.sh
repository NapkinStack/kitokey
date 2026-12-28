#!/usr/bin/env bash
# Run on a Mac by scripts/release.sh: Kitokey.app from the artefacts each module's release
# left — the seven programs side by side in Contents/MacOS, where the shell looks for them,
# transcription's kitokey-speech beside its own (D42), and kitokey-llm, which release.sh built (ADR-0020) —, its
# Info.plist and icon, signed ad hoc (an Apple chip runs nothing unsigned), zipped as macOS keeps a
# bundle whole. Usage: build.sh <artefacts> <version> <out>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
artefacts=$1 version=$2 out=$3
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app=$work/Kitokey.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
for program in shell/kitokey capture/kitokey-capture transcription/kitokey-transcription transcription/kitokey-voices \
  transcription/kitokey-speech summary/kitokey-summary export/kitokey-export send/kitokey-send llm/kitokey-llm; do
  install -m755 "$artefacts/$program" "$app/Contents/MacOS/${program#*/}"
done
# The symbols of each, gathered where the build left them, then taken off the programs (D262): before programs.py, which
# would read a program's name in theirs, and before the signature.
for program in "$app"/Contents/MacOS/*; do
  case ${program##*/} in kitokey-llm) continue ;; esac
  dsymutil "$program" -o "$work/symbols/${program##*/}.dSYM"
  strip -S -x "$program"
done
# No program the shell starts is missing (D245).
python3 "$here/../scripts/programs.py" macos "$app/Contents/MacOS"
python3 "$here/info.py" "$app" "$version"
# From Kitokey.png: the Store asks for 512 pt @2x, 1024 px, and the shell's release leaves 512. Where it comes from
# and how to draw it again: the README, « On a Mac ».
icons=$work/Kitokey.iconset
mkdir "$icons"
for size in 16 32 128 256 512; do
  sips -z $size $size "$here/Kitokey.png" --out "$icons/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z $double $double "$here/Kitokey.png" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/Kitokey.icns"
# What the programs owe the authors of what they ship (D102), as windows/notices.py names it.
install -m644 "$here/../../../LICENSE" "$app/Contents/Resources/LICENSE.txt"
install -m644 "$here/../notices/MPL-SOURCES.txt" "$app/Contents/Resources/MPL-SOURCES.txt"
install -m644 "$artefacts/shell/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey.html"
install -m644 "$artefacts/capture/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-capture.html"
install -m644 "$artefacts/transcription/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-transcription.html"
install -m644 "$artefacts/transcription/THIRD-PARTY-NOTICES-kitokey-voices.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-voices.html"
install -m644 "$artefacts/summary/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-summary.html"
install -m644 "$artefacts/export/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-export.html"
install -m644 "$artefacts/send/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-send.html"
install -m644 "$artefacts/llm/THIRD-PARTY-NOTICES-kitokey-llm.txt" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-llm.txt"
# What the App Store's privacy answers say (docs/store/mac-listing.md), where Apple reads it in a Mac's app. Apple asks the
# reasons for its « required reasons APIs » on its other systems, not on macOS: none is given.
# https://developer.apple.com/documentation/bundleresources/privacy-manifest-files (read 2026-12-28)
install -m644 "$here/PrivacyInfo.xcprivacy" "$app/Contents/Resources/PrivacyInfo.xcprivacy"
# Each program, then the bundle: its seal covers the Info.plist and the resources added above. Sandboxed for the
# Mac App Store (D134): the helpers inherit the shell's sandbox, the shell holds the app's entitlements.
for program in "$app"/Contents/MacOS/kitokey-*; do
  codesign --force --sign - --entitlements "$here/helpers.entitlements" "$program"
done
codesign --force --sign - --entitlements "$here/Kitokey.entitlements" "$app"
# What App Store Connect would refuse it for, said here, on a pull request too (D140).
python3 "$here/accepted.py" "$app"
python3 "$here/../scripts/symbols.py" keep "$app/Contents/MacOS" "$out/Kitokey-$version-macos-$(uname -m)-symbols.zip" "$work/symbols"
ditto -c -k --keepParent "$app" "$out/Kitokey-$version-macos-$(uname -m).zip"
