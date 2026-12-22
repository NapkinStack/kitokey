#!/usr/bin/env bash
# Run on a Mac by keychain.sh (D140): the team's Apple Distribution and installer certificates, from the step's
# secrets, into <keychain>; the identities store.sh signs with are then in it. A failure names the secret, never a value.
# Usage: APP_CERT=… APP_CERT_PASSWORD=… APP_IDENTITY=… PKG_CERT=… PKG_CERT_PASSWORD=… PKG_IDENTITY=… identities.sh <keychain> [<profile>]
set -euo pipefail
source "$(dirname "$0")/tried.sh"
keychain=$1 profile=${2:-$(dirname "$0")/embedded.provisionprofile}
# Both imports open their key to every tool that signs: two certificates asked for with one key share it, and macOS then
# keeps the first import's key and programs alone (pkcs12Utils.cpp, « dup private key »): productbuild waited (#1807).
tools=(-T /usr/bin/codesign -T /usr/bin/productbuild -T /usr/bin/productsign)
brought() { # brought <APP|PKG> <its secrets' prefix>
  local cert=$1_CERT password=$1_CERT_PASSWORD p12=$RUNNER_TEMP/$1.p12 out code=0 opened reason
  base64 -d <<<"${!cert}" >"$p12" 2>/dev/null || failed "$2_CERT_P12_BASE64 is not base64: store what \`base64 -i <the p12>\` prints"
  out=$(within "${TRIED_WITHIN:-300}" security import "$p12" -k "$keychain" -P "${!password}" "${tools[@]}" 2>&1) || code=$?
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
  # Its certificate, for what follows: OpenSSL 3 reads an old p12 with -legacy alone, which the Mac's LibreSSL has not.
  { openssl pkcs12 -in "$p12" -passin "env:$password" -nokeys ||
    openssl pkcs12 -legacy -in "$p12" -passin "env:$password" -nokeys; } 2>/dev/null | openssl x509 >"$p12.pem" 2>/dev/null || true
}
trimmed() { # trimmed <text>: without the spaces and line breaks around it
  local text=${1#"${1%%[![:space:]]*}"}
  printf %s "${text%"${text##*[![:space:]]}"}"
}
name() { # name <APP|PKG>: the common name of the certificate its p12 holds
  openssl x509 -in "$RUNNER_TEMP/$1.p12.pem" -noout -subject -nameopt multiline,utf8,-esc_msb 2>/dev/null |
    sed -n 's/^ *commonName *= //p'
}
profiled() { # whether the app's certificate is one the provisioning profile takes
  openssl x509 -in "$RUNNER_TEMP/APP.p12.pem" -outform DER 2>/dev/null | python3 -c '
import plistlib, sys
raw = open(sys.argv[1], "rb").read()
held = plistlib.loads(raw[raw.index(b"<?xml"):raw.index(b"</plist>") + 8])["DeveloperCertificates"]
sys.exit(sys.stdin.buffer.read() not in held)' "$profile" 2>/dev/null
}
held() { # held <APP|PKG> <name, or a part of it, or SHA-1>: whether its p12's own identity, not the other's, is in the keychain by it
  local sha1
  sha1=$(openssl x509 -in "$RUNNER_TEMP/$1.p12.pem" -noout -fingerprint -sha1 2>/dev/null | sed 's/.*=//;s/://g') || true
  grep -F -- "$sha1" <<<"$identities" | grep -qF -- "$2"
}
named() { # named <APP|PKG> <its secrets' prefix>: its identity is in the keychain, by the name codesign is given
  local identity=$1_IDENTITY wanted also=""
  wanted=$(trimmed "${!identity}")
  if [ "$1" = APP ]; then
    also=", which is not the provisioning profile's"
    if profiled; then also=", which is the provisioning profile's"; fi
  fi
  if held "$1" "$wanted"; then
    [ "$wanted" = "${!identity}" ] ||
      failed "$2_SIGNING_IDENTITY matches an identity but for spaces or line breaks around it: store it without them"
  elif [[ $(name "$1") == *"$wanted"* ]]; then
    failed "$2_CERT_P12_BASE64 holds the certificate $2_SIGNING_IDENTITY names, without its private key"
  else
    failed "$2_SIGNING_IDENTITY is not the name of the certificate in $2_CERT_P12_BASE64$also"
  fi
}
brought APP MACOS_APP
brought PKG MACOS_PKG_INSTALLER
identities=$(security find-identity "$keychain" 2>&1) || true
app=$(trimmed "$APP_IDENTITY") installer=$(trimmed "$PKG_IDENTITY")
if ! held APP "$app" && ! held PKG "$installer" && held APP "$installer" && held PKG "$app"; then
  # The names or the p12: the app's certificate being the profile's, its p12 is in its place.
  if profiled; then failed "MACOS_APP_SIGNING_IDENTITY and MACOS_PKG_INSTALLER_SIGNING_IDENTITY are swapped: each names the other's certificate"; fi
  failed "MACOS_APP_CERT_P12_BASE64 and MACOS_PKG_INSTALLER_CERT_P12_BASE64 are swapped: each holds the other's certificate"
fi
named APP MACOS_APP
named PKG MACOS_PKG_INSTALLER
profiled || failed "the certificate in MACOS_APP_CERT_P12_BASE64 is not the provisioning profile's (mac/embedded.provisionprofile)"
