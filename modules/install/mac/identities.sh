#!/usr/bin/env bash
# Run on main's Mac by macos-app.yml (D140): the team's Apple Distribution and installer certificates, from the step's
# secrets, into <keychain>; the identities store.sh signs with are then in it. A failure names the secret, never a value.
# Usage: APP_CERT=… APP_CERT_PASSWORD=… APP_IDENTITY=… PKG_CERT=… PKG_CERT_PASSWORD=… PKG_IDENTITY=… identities.sh <keychain>
set -euo pipefail
source "$(dirname "$0")/tried.sh"
keychain=$1
brought() { # brought <APP|PKG> <its secrets' prefix> <the program that signs with it>
  local cert=$1_CERT password=$1_CERT_PASSWORD identity=$1_IDENTITY p12=$RUNNER_TEMP/$1.p12 out code=0 opened reason
  base64 -d <<<"${!cert}" >"$p12" 2>/dev/null || failed "$2_CERT_P12_BASE64 is not base64: store what \`base64 -i <the p12>\` prints"
  out=$(security import "$p12" -k "$keychain" -P "${!password}" -T "$3" 2>&1) || code=$?
  if [ "$code" != 0 ]; then
    reason=$(why "$out" "$code")
    # macOS says « wrong password? » of a format it does not read as well: openssl tells the two apart.
    if [[ $out == *"MAC verification failed"* ]]; then
      opened=$(openssl pkcs12 -in "$p12" -passin "env:$password" -noout 2>&1) || true
      if ! grep -qi "invalid password" <<<"$opened"; then
        reason="the password opens it, macOS does not read its format: export it from Keychain Access, or by openssl pkcs12 -export -legacy"
      elif [[ ${!password} =~ [[:space:]]$ ]]; then
        reason="the password does not open it: it ends with a space or a line break"
      else
        reason="the password does not open it"
      fi
    fi
    failed "importing $2_CERT_P12_BASE64 with $2_CERT_PASSWORD: $reason"
  fi
  out=$(security find-identity "$keychain" 2>&1) || true
  grep -qF -- "${!identity}" <<<"$out" || failed "$2_SIGNING_IDENTITY is not in the keychain: $2_CERT_P12_BASE64 holds another identity, or no private key"
}
brought APP MACOS_APP /usr/bin/codesign
brought PKG MACOS_PKG_INSTALLER /usr/bin/productbuild
