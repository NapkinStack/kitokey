#!/usr/bin/env bash
# Run on a Mac by macos-app.yml (D134, criterion 3): build.sh's Kitokey.app made the Mac App Store's — its build
# number, the distribution profile inside, each program then the bundle signed with <identity> (Apple
# Distribution on main, one the run made elsewhere), then an installer package as App Review 2.4.5 (ii) asks,
# signed with <installer> when one is given (Apple, « Packaging Mac software for distribution »).
# A step that fails names itself in an annotation (tried.sh); off main, the identity is the run's, not the secret's.
# Usage: store.sh <zip> <build number> <identity> <out.pkg> [<installer>]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/tried.sh"
zip=$1 build=$2 identity=$3 pkg=$4 installer=${5:-}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
ditto -x -k "$zip" "$work"
app=$work/Kitokey.app
plutil -replace CFBundleVersion -string "$build" "$app/Contents/Info.plist"
cp "$here/embedded.provisionprofile" "$app/Contents/embedded.provisionprofile"
# The app's entitlements, plus the two identifiers the profile grants it: what App Store Connect reads.
security cms -D -i "$here/embedded.provisionprofile" >"$work/profile.plist" ||
  failed "the provisioning profile, mac/embedded.provisionprofile, does not read"
python3 "$here/store.py" "$here/Kitokey.entitlements" "$work/profile.plist" com.napkinstack.Kitokey \
  >"$work/Kitokey.entitlements" || failed "the provisioning profile, mac/embedded.provisionprofile, is not Kitokey's"
# Each helper under an identifier of the app's (Apple, « Embedding a helper tool in a sandboxed app »).
for program in "$app"/Contents/MacOS/kitokey-*; do
  tried "signing ${program##*/} with MACOS_APP_SIGNING_IDENTITY" \
    codesign --force --sign "$identity" -i "com.napkinstack.Kitokey.${program##*/}" --entitlements "$here/helpers.entitlements" "$program"
done
tried "signing Kitokey.app with MACOS_APP_SIGNING_IDENTITY" \
  codesign --force --sign "$identity" --entitlements "$work/Kitokey.entitlements" "$app"
codesign --verify --deep --strict --verbose=2 "$app" || failed "the signed Kitokey.app does not verify"
tried "packaging with MACOS_PKG_INSTALLER_SIGNING_IDENTITY" \
  productbuild ${installer:+--sign "$installer"} --component "$app" /Applications "$pkg"
