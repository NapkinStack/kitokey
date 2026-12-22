#!/usr/bin/env bash
# Run on a Mac by macos-app.yml before anything is built (D140): the two identities the Store's step will sign with each
# sign something small, 30 s at most, so that a key macOS keeps closed is said in a minute, not after the build. Main's
# identities, from the step's secrets; without them, the run's own. Its keychain and its files go with it.
# Usage: [APP_CERT=… APP_CERT_PASSWORD=… APP_IDENTITY=… PKG_CERT=… PKG_CERT_PASSWORD=… PKG_IDENTITY=…] signs.sh [<profile>]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/tried.sh"
export TRIED_WITHIN=${SIGNS_WITHIN:-30}
work=$(mktemp -d) keychain="" own="" whose="the team's" profile=${1:-$here/embedded.provisionprofile}
trap '[ -z "$keychain" ] || security delete-keychain "$keychain" >/dev/null 2>&1 || true; rm -rf "$work" "$own"' EXIT
for secret in APP_CERT APP_CERT_PASSWORD APP_IDENTITY PKG_CERT PKG_CERT_PASSWORD PKG_IDENTITY; do
  if [ -z "${!secret:-}" ]; then source "$here/run-certificates.sh"; own=$profile whose="the run's own"; break; fi
done
keychain=$work/signs.keychain-db
RUNNER_TEMP=$work bash "$here/keychain.sh" "$keychain" "$profile"
cp "$(type -P true)" "$work/program"
tried "before the build, a small program signed with MACOS_APP_SIGNING_IDENTITY" \
  codesign --force --sign "$APP_IDENTITY" "$work/program"
tried "before the build, making a small package" \
  pkgbuild --nopayload --identifier com.napkinstack.Kitokey.signs --version 1 "$work/part.pkg"
tried "before the build, a small package signed with MACOS_PKG_INSTALLER_SIGNING_IDENTITY" \
  productbuild --sign "$PKG_IDENTITY" --package "$work/part.pkg" "$work/signed.pkg"
echo "$whose two identities sign"
