#!/usr/bin/env bash
# D140: the Mac App Store's step says its own cause. mac/identities.sh and mac/store.sh played with throwaway
# certificates and Apple's tools stood in — each stand-in prints all it is given, as a talkative tool would —:
# every failure leaves one `::error::` naming the check and the secret by its NAME, and no secret's value is
# printed. openssl alone, no network.
set -euo pipefail
mac=$(cd "$(dirname "$0")/.." && pwd)/mac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin" "$work/tmp"
# Apple's `security`: an import opens the p12 with openssl, and refuses a SHA-256 MAC as the Mac's does.
cat > "$work/bin/security" <<'STUB'
#!/usr/bin/env bash
echo "security $*"
case $1 in
  import)
    info=$(openssl pkcs12 -in "$2" -passin "pass:$6" -noout -info 2>&1) || true
    if grep -qi "invalid password" <<<"$info" || grep -qi "MAC: *sha256" <<<"$info"; then
      echo "security: SecKeychainItemImport: MAC verification failed during PKCS12 import (wrong password?)"; exit 1
    fi
    grep -qi "^MAC:" <<<"$info" || { echo "security: SecKeychainItemImport: Unknown format in import."; exit 1; } ;;
  find-identity) printf '  1) 0A "%s"\n' "$HELD_APP" "$HELD_PKG" ;;
  cms) [ -z "${CMS_FAILS:-}" ] || exit 1; echo profile ;;
esac
STUB
cat > "$work/bin/codesign" <<'STUB'
#!/usr/bin/env bash
echo "codesign $*"
[ -z "${CODESIGN_FAILS:-}" ] || { echo "$4: no identity found"; exit 1; }
STUB
cat > "$work/bin/productbuild" <<'STUB'
#!/usr/bin/env bash
echo "productbuild $*"
[ -z "${PRODUCTBUILD_FAILS:-}" ] || { echo "productbuild: error: Cannot write product to $5"; exit 1; }
STUB
cat > "$work/bin/ditto" <<'STUB'
#!/usr/bin/env bash
mkdir -p "$4/Kitokey.app/Contents/MacOS" && touch "$4/Kitokey.app/Contents/MacOS/kitokey-capture"
STUB
printf '#!/usr/bin/env bash\n' > "$work/bin/plutil"
# store.py's own refusals are test.sh's: here the profile it is given is no property list.
printf '#!/usr/bin/env bash\n' > "$work/bin/python3"
chmod +x "$work"/bin/*
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=throwaway" -keyout "$work/key" -out "$work/pem" 2>/dev/null
p12() { # p12 <password> [<option>…]
  local password=$1; shift
  openssl pkcs12 -export -inkey "$work/key" -in "$work/pem" -passout "pass:$password" "$@" | base64
}
old=(-keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -macalg sha1)
failed=0
values=()
said() { # said <what> <exit wanted: 0 or 1> <each text the annotation holds…>; the run's output in $work/out, its exit in $got
  local what=$1 wanted=$2 held=yes value text count; shift 2
  [ "$got" = "$wanted" ] || held="exit $got"
  count=$(grep -c '^::error::' "$work/out") || true
  [ "$count" = "$wanted" ] || held="annotations: $count"
  for text in "$@"; do grep '^::error::' "$work/out" | grep -qF -- "$text" || held="not said: $text"; done
  for value in "${values[@]}"; do if grep -qF -- "$value" "$work/out"; then held="a secret's value is printed"; fi; done
  if [ "$held" = yes ]; then echo "  ok    $what"; else echo "  FAIL  $what ($held)"; sed 's/^/        /' "$work/out" | cut -c1-200; failed=1; fi
}
identities() { # identities <VAR=value…>: the step's secrets, all good, but for those given
  local set=("APP_CERT=$app" "APP_CERT_PASSWORD=app-pass-7Q" "APP_IDENTITY=Apple Distribution: Fake One" "PKG_CERT=$pkg"
    "PKG_CERT_PASSWORD=pkg-pass-9Z" "PKG_IDENTITY=Installer: Fake Two" "HELD_APP=Apple Distribution: Fake One" "HELD_PKG=Installer: Fake Two" "$@") one
  values=()
  for one in "${set[@]}"; do case $one in HELD_*) ;; *) values+=("$(head -c 60 <<<"${one#*=}" | head -1)") ;; esac; done
  got=0
  env "${set[@]}" RUNNER_TEMP="$work/tmp" PATH="$work/bin:$PATH" bash "$mac/identities.sh" "$work/keychain" >"$work/out" 2>&1 || got=$?
}
app=$(p12 app-pass-7Q "${old[@]}") pkg=$(p12 pkg-pass-9Z "${old[@]}")
identities
said "both certificates imported, their identities held: nothing said" 0
identities "APP_CERT=%%not-base64-at-all%%"
said "a base64 that does not decode names its secret" 1 MACOS_APP_CERT_P12_BASE64 base64
identities "PKG_CERT=%%not-base64-at-all%%"
said "the installer's too" 1 MACOS_PKG_INSTALLER_CERT_P12_BASE64 base64
identities "APP_CERT=$(echo "no certificate in here" | base64)"
said "a base64 of something else is no p12" 1 MACOS_APP_CERT_P12_BASE64 "not a p12"
identities "APP_CERT_PASSWORD=wrong-pass-3K"
said "a wrong password names both secrets" 1 MACOS_APP_CERT_P12_BASE64 MACOS_APP_CERT_PASSWORD "the password does not open it"
identities "PKG_CERT_PASSWORD=wrong-pass-3K"
said "the installer's too" 1 MACOS_PKG_INSTALLER_CERT_P12_BASE64 MACOS_PKG_INSTALLER_CERT_PASSWORD "the password does not open it"
identities "APP_CERT_PASSWORD=app-pass-7Q "
said "a password stored with a space or a line break at its end is said so" 1 MACOS_APP_CERT_PASSWORD "ends with a space or a line break"
identities "APP_CERT=$(p12 app-pass-7Q -keypbe AES-256-CBC -certpbe AES-256-CBC -macalg sha256)"
said "the password right, a format macOS does not read: said, the password not blamed" 1 MACOS_APP_CERT_P12_BASE64 "the password opens it" "-legacy"
identities "HELD_APP=Developer ID Application: Fake Three"
said "an identity the keychain does not hold names its secret" 1 MACOS_APP_SIGNING_IDENTITY "not in the keychain"
identities "HELD_PKG=Developer ID Application: Fake Three"
said "the installer's too" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY "not in the keychain"
store() { # store <VAR=value…>
  values=("Apple Distribution: Fake One" "Installer: Fake Two") got=0
  env "$@" PATH="$work/bin:$PATH" bash "$mac/store.sh" app.zip 7 "Apple Distribution: Fake One" "$work/out.pkg" "Installer: Fake Two" >"$work/out" 2>&1 || got=$?
}
store A=
said "signed and packaged: nothing said" 0
store CMS_FAILS=1
said "a profile that does not read is said" 1 "provisioning profile"
store CODESIGN_FAILS=1
said "a signature refused names the program and the identity's secret" 1 kitokey-capture MACOS_APP_SIGNING_IDENTITY "no such identity"
store PRODUCTBUILD_FAILS=1
said "a package refused names the installer's secret" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY
if [ "$failed" = 0 ]; then echo "store-says: passed"; else echo "store-says: FAILED"; exit 1; fi
