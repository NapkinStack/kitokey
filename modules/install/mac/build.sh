#!/usr/bin/env bash
# Run on a Mac by scripts/release.sh: Kitokey.app from the artefacts each module's release
# left — the six programs side by side in Contents/MacOS, where the shell looks for them,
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
for program in shell/kitokey capture/kitokey-capture transcription/kitokey-transcription transcription/kitokey-speech \
  summary/kitokey-summary export/kitokey-export send/kitokey-send llm/kitokey-llm; do
  install -m755 "$artefacts/$program" "$app/Contents/MacOS/${program#*/}"
done
python3 "$here/info.py" "$app" "$version"
icons=$work/Kitokey.iconset
mkdir "$icons"
for size in 16 32 128 256 512; do
  sips -z $size $size "$artefacts/shell/com.napkinstack.Kitokey.png" --out "$icons/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  [ $double -le 512 ] && sips -z $double $double "$artefacts/shell/com.napkinstack.Kitokey.png" --out "$icons/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/Kitokey.icns"
# What the programs owe the authors of what they ship (D102), as windows/notices.py names it.
install -m644 "$here/../../../LICENSE" "$app/Contents/Resources/LICENSE.txt"
install -m644 "$here/../notices/MPL-SOURCES.txt" "$app/Contents/Resources/MPL-SOURCES.txt"
install -m644 "$artefacts/shell/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey.html"
install -m644 "$artefacts/capture/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-capture.html"
install -m644 "$artefacts/transcription/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-transcription.html"
install -m644 "$artefacts/summary/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-summary.html"
install -m644 "$artefacts/export/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-export.html"
install -m644 "$artefacts/send/THIRD-PARTY-NOTICES.html" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-send.html"
install -m644 "$artefacts/llm/THIRD-PARTY-NOTICES-kitokey-llm.txt" "$app/Contents/Resources/THIRD-PARTY-NOTICES-kitokey-llm.txt"
# Each program, then the bundle: its seal covers the Info.plist and the resources added above. Sandboxed for the
# Mac App Store (D134): the helpers inherit the shell's sandbox, the shell holds the app's entitlements.
for program in "$app"/Contents/MacOS/kitokey-*; do
  codesign --force --sign - --entitlements "$here/helpers.entitlements" "$program"
done
codesign --force --sign - --entitlements "$here/Kitokey.entitlements" "$app"
ditto -c -k --keepParent "$app" "$out/Kitokey-$version-macos-$(uname -m).zip"
