#!/usr/bin/env bash
# Run on a Mac by signs.sh, then by macos-app.yml's Store step (D140): a new <keychain>, unlocked and searched first,
# with the two identities in it (identities.sh, from its environment), their keys opened to Apple's tools.
# Usage: APP_CERT=… … PKG_IDENTITY=… keychain.sh <keychain> [<profile>]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/tried.sh"
keychain=$1 password=$(uuidgen)
security create-keychain -p "$password" "$keychain"
security set-keychain-settings -lut 3600 "$keychain"
security unlock-keychain -p "$password" "$keychain"
security list-keychains -d user -s "$keychain" login.keychain-db
bash "$here/identities.sh" "$@"
# No `-s`: the setting seen signing on a GitHub Mac (runs 50942061827 and 50970975037).
tried "opening the keychain's keys to codesign and productbuild" \
  security set-key-partition-list -S apple-tool:,apple: -k "$password" "$keychain"
