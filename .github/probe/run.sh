#!/usr/bin/env bash
# Temporary (D282): each thing Kitokey opens on the Mac with `open`, in the sandbox of its own entitlements. The Finder
# itself says which window it shows, and the browser whether it runs.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mac=$here/../../modules/install/mac
place=$1 # the folder the person saves under
work=$(mktemp -d)
rustc --edition 2021 -O --crate-type staticlib "$here/opener.rs" -o "$work/libopener.a"
swiftc -O "$here/app.swift" "$work/libopener.a" -o "$work/probe"
for arm in boxed free; do
  app=$work/Probe-$arm.app
  mkdir -p "$app/Contents/MacOS"
  cp "$work/probe" "$app/Contents/MacOS/probe-$arm"
  python3 - "$app/Contents/Info.plist" "$arm" <<'PY'
import plistlib, sys
path, arm = sys.argv[1:]
with open(path, "wb") as out:
    plistlib.dump({"CFBundleIdentifier": f"com.napkinstack.Probe.{arm}", "CFBundleExecutable": f"probe-{arm}",
                   "CFBundleName": f"probe-{arm}", "CFBundlePackageType": "APPL", "CFBundleVersion": "1",
                   "CFBundleShortVersionString": "1.0"}, out)
PY
done
mkdir "$work/Probe-boxed.app/Contents/Resources"
echo "<title>licences</title>" > "$work/Probe-boxed.app/Contents/Resources/licences.html"
codesign --force --sign - --entitlements "$mac/Kitokey.entitlements" "$work/Probe-boxed.app"
codesign --force --sign - "$work/Probe-free.app"

finder() { osascript -e "tell application \"Finder\" to $1" 2>&1 || true; }
report="macOS $(sw_vers -productVersion), under $place"
browsers='Safari|Google Chrome|Microsoft Edge|firefox'
chosen=$place/d282-chosen
mkdir -p "$chosen"
said=$HOME/Library/Containers/com.napkinstack.Probe.boxed/Data
played() { # played <mode>
  local mode=$1 limit
  finder 'close every window' >/dev/null
  pkill -x "$browsers" || true
  open -n "$work/Probe-boxed.app" --args "$mode" "$chosen"
  if [ "$mode" = chosen ]; then
    sleep 4
    osascript -e 'tell application "System Events" to key code 36' || true
  fi
  for limit in 1 2 3 4 5 6 7 8 9 10; do sleep 1; pgrep -x probe-boxed >/dev/null || break; done
  pkill -x probe-boxed && report+=$'\n'"stopped after $limit s" || true
  report+=$'\n'"== $mode: $(tr '\n' ';' < "$said/said-$mode.txt" 2>&1 || true)"
  report+=$'\n'"   Finder: $(finder 'get POSIX path of (target of window 1 as alias)' | tail -c 90); browser: $(pgrep -lx "$browsers" | cut -d' ' -f2- | sort -u | tr '\n' ' ' || true)"
}
start=$(date '+%Y-%m-%d %H:%M:%S')
for mode in own logs chosen refused again againR bundle link; do played "$mode"; done
report+=$'\n'"== refused by the sandbox"$'\n'
report+=$(log show --start "$start" --style compact --predicate 'eventMessage CONTAINS "deny" AND (eventMessage CONTAINS "probe-boxed" OR eventMessage CONTAINS "open(")' 2>/dev/null | command grep -o 'Sandbox: .*' | command grep -i 'open\|launch\|appleevent\|d282' | sort | uniq -c | head -20 || true)
echo "$report"
report=${report//'%'/'%25'}
echo "::notice title=$place::${report//$'\n'/'%0A'}"
