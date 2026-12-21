#!/usr/bin/env bash
# Run on a Mac by macos-app.yml (D134, criterion 3): build.sh's Kitokey.app made the Mac App Store's — its build
# number, the distribution profile inside, each program then the bundle signed with <identity> (Apple
# Distribution on main, one the run made elsewhere), then an installer package as App Review 2.4.5 (ii) asks,
# signed with <installer> when one is given (Apple, « Packaging Mac software for distribution »).
# Usage: store.sh <zip> <build number> <identity> <out.pkg> [<installer>]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
zip=$1 build=$2 identity=$3 pkg=$4 installer=${5:-}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
ditto -x -k "$zip" "$work"
app=$work/Kitokey.app
plutil -replace CFBundleVersion -string "$build" "$app/Contents/Info.plist"
cp "$here/embedded.provisionprofile" "$app/Contents/embedded.provisionprofile"
# The app's entitlements, plus the two identifiers the profile grants it: what App Store Connect reads.
security cms -D -i "$here/embedded.provisionprofile" >"$work/profile.plist"
python3 "$here/store.py" "$here/Kitokey.entitlements" "$work/profile.plist" com.napkinstack.Kitokey \
  >"$work/Kitokey.entitlements"
# Each helper under an identifier of the app's (Apple, « Embedding a helper tool in a sandboxed app »).
for program in "$app"/Contents/MacOS/kitokey-*; do
  codesign --force --sign "$identity" -i "com.napkinstack.Kitokey.${program##*/}" --entitlements "$here/helpers.entitlements" "$program"
done
codesign --force --sign "$identity" --entitlements "$work/Kitokey.entitlements" "$app"
codesign --verify --deep --strict --verbose=2 "$app"
productbuild ${installer:+--sign "$installer"} --component "$app" /Applications "$pkg"
