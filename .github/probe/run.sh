#!/usr/bin/env bash
# Temporary (#1758, #642): the probe under main's entitlements, then under them plus the app-scope bookmarks'.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
mac=$here/../../modules/install/mac
work=$(mktemp -d)
(cd "$here/real" && MACOSX_DEPLOYMENT_TARGET=14.6 cargo build --release --target-dir "$work/target")
swiftc -O "$here/app.swift" -L "$work/target/release" -lreal -framework ServiceManagement -framework AppKit -o "$work/probe" &
swiftc -O "$here/child.swift" -o "$work/probe-child" &
wait %1
wait %2
for arm in main bookmarks; do
  id=com.napkinstack.Probe.$arm
  app=$work/$arm/Probe-$arm.app
  mkdir -p "$app/Contents/MacOS"
  cp "$work/probe" "$app/Contents/MacOS/probe-$arm"
  cp "$work/probe-child" "$app/Contents/MacOS/"
  cp "$mac/Kitokey.entitlements" "$work/$arm.entitlements"
  if [ "$arm" = bookmarks ]; then
    /usr/libexec/PlistBuddy -c 'Add :com.apple.security.files.bookmarks.app-scope bool true' "$work/$arm.entitlements"
  fi
  python3 - "$app/Contents/Info.plist" "$id" "probe-$arm" <<'PY'
import plistlib, sys
path, name, program = sys.argv[1:]
plistlib.dump({"CFBundleIdentifier": name, "CFBundleExecutable": program, "CFBundleName": program,
               "CFBundlePackageType": "APPL", "CFBundleVersion": "1", "CFBundleShortVersionString": "1.0",
               "CFBundleDocumentTypes": [{"CFBundleTypeRole": "Editor", "LSItemContentTypes": ["public.folder"]}]},
              open(path, "wb"))
PY
  codesign --force --sign - -i "$id.child" --entitlements "$mac/helpers.entitlements" "$app/Contents/MacOS/probe-child"
  codesign --force --sign - --entitlements "$work/$arm.entitlements" "$app"
  chosen=$HOME/chosen-$arm
  dialog=$HOME/dialog-$arm
  mkdir -p "$chosen" "$dialog"
  played() { # played <seconds> <open's arguments…>: the app ended within them, or stopped
    local limit=$1
    shift
    open -n "$@" || echo "open refused: $*"
    for _ in $(seq "$limit"); do sleep 1; pgrep -x "probe-$arm" >/dev/null || return 0; done
    echo "stopped after $limit s: $*"
    pkill -x "probe-$arm" || true
  }
  played 15 "$app" --args again "$chosen" # nothing given yet: the sandbox refuses the folder
  played 15 -a "$app" "$chosen" --args given
  played 15 "$app" --args again "$chosen"
  (sleep 5; osascript -e 'tell application "System Events" to key code 36' 2>&1 || true) &
  played 20 "$app" --args panel "$dialog"
  played 15 "$app" --args again "$dialog"
  played 15 "$app" --args login
  said=$(cat "$HOME/Library/Containers/$id/Data/said.txt" 2>&1 || true)
  echo "== $arm"
  echo "$said"
  text="macOS $(sw_vers -productVersion), entitlements: $arm"$'\n'"$said"
  text=${text//'%'/'%25'}
  echo "::notice title=$arm::${text//$'\n'/'%0A'}"
done
