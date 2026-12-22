#!/usr/bin/env bash
# TEMPORARY (D140), removed before this pull request is ready: why productbuild waits on main for the installer's key.
# On a Mac: certificates the run makes, imported by mac/identities.sh as main does, then each identity signs, 30 s
# at most. Three cases: a key per certificate; one key for both; one key for both, its imports opened to all three tools.
set -euo pipefail
mac=$(cd "$(dirname "$0")/../mac" && pwd)
source "$mac/tried.sh"
export TRIED_WITHIN=30
work=$(mktemp -d)
cp "$mac/tried.sh" "$work/tried.sh"
sed 's|^\(brought [A-Z]* [A-Z_]*\) .*|\1 /usr/bin/codesign /usr/bin/productbuild /usr/bin/productsign|' "$mac/identities.sh" >"$work/identities.sh"
[ "$(grep -c '^brought .* /usr/bin/codesign /usr/bin/productbuild /usr/bin/productsign$' "$work/identities.sh")" = 2 ] || failed "the trial's own import is not the one meant"
certificate() { # certificate <file> <key> <common name> <extended key usage>
  openssl req -x509 -new -key "$2" -days 1 -subj "/CN=$3" -addext "keyUsage=critical,digitalSignature" \
    -addext "extendedKeyUsage=critical,$4" -out "$1.pem"
  openssl pkcs12 -export -inkey "$2" -in "$1.pem" -passout pass:trial-pass \
    -keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -macalg sha1 -out "$1.p12"
}
played() { # played <what> <identities.sh> <the installer's key: its own, or the app's>
  local what=$1 script=$2 case out code keychain password=trial-keychain file
  case=$(mktemp -d) && cd "$case"
  openssl genrsa -out app.key 2048 2>/dev/null
  openssl genrsa -out own.key 2048 2>/dev/null
  # 1.2.840.113635.100.4.9: the extended key usage of Apple's Mac App Store installer certificates.
  certificate app app.key "Kitokey app ${case##*/}" codeSigning
  certificate pkg "$3.key" "Kitokey installer ${case##*/}" 1.2.840.113635.100.4.9
  { printf '<?xml version="1.0"?><plist version="1.0"><dict><key>DeveloperCertificates</key><array><data>'
    openssl x509 -in app.pem -outform DER | base64; printf '</data></array></dict></plist>'; } >profile
  for file in app pkg; do
    within 30 sudo security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain "$file.pem" ||
      echo "::notice::$what: the $file certificate could not be trusted"
  done
  keychain=$case/trial.keychain-db
  security create-keychain -p "$password" "$keychain"
  security unlock-keychain -p "$password" "$keychain"
  security list-keychains -d user -s "$keychain" login.keychain-db
  mkdir tmp
  APP_CERT=$(base64 <app.p12) APP_CERT_PASSWORD=trial-pass APP_IDENTITY="Kitokey app ${case##*/}" \
    PKG_CERT=$(base64 <pkg.p12) PKG_CERT_PASSWORD=trial-pass PKG_IDENTITY="Kitokey installer ${case##*/}" \
    RUNNER_TEMP=$case/tmp bash "$script" "$keychain" "$case/profile"
  security set-key-partition-list -S apple-tool:,apple: -k "$password" "$keychain" >/dev/null
  echo "::notice::$what: $(security dump-keychain "$keychain" | grep -c 'class: 0x00000010') private key(s) in the keychain"
  cp /usr/bin/true signed
  code=0; out=$(within 30 codesign --force --sign "Kitokey app ${case##*/}" signed 2>&1) || code=$?
  if [ "$code" = 0 ]; then out=signed; else out=$(why "$out" "$code"); fi
  echo "::notice::$what: codesign: $out"
  pkgbuild --nopayload --identifier com.napkinstack.Kitokey.trial --version 1 part.pkg >/dev/null
  code=0; out=$(within 30 productbuild --sign "Kitokey installer ${case##*/}" --package part.pkg out.pkg 2>&1) || code=$?
  if [ "$code" = 0 ]; then out=signed; else out=$(why "$out" "$code"); fi
  echo "::notice::$what: productbuild: $out"
  security delete-keychain "$keychain"
}
played "1. a key each, today's import" "$mac/identities.sh" own
played "2. one key, today's import" "$mac/identities.sh" app
played "3. one key, both imports opened to the three tools" "$work/identities.sh" app
