#!/usr/bin/env bash
# D140: the Mac App Store's step says its own cause. mac/identities.sh and mac/store.sh played with throwaway
# certificates and Apple's tools stood in — each stand-in prints all it is given, as a talkative tool would —:
# every failure leaves one `::error::` naming the check and the secret by its NAME, and no secret's value is
# printed. openssl alone, no network.
set -euo pipefail
# No pipe here ends in a reader that may leave early (`head`, `grep -q`): its writer would die of SIGPIPE, and the test
# with it, exit 141 and not a word. Ubuntu 26.04's `head -c` writes once more when all is said.
mac=$(cd "$(dirname "$0")/.." && pwd)/mac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin" "$work/tmp" "$work/left"
export TMPDIR=$work/left # what the two scripts leave behind is looked for at the end
# Apple's `security`: an import opens the p12 with openssl, and refuses a SHA-256 MAC as the Mac's does.
cat > "$work/bin/security" <<'STUB'
#!/usr/bin/env bash
echo "security $*" | tee -a "$CALLS"
case $1 in
  import)
    [ -z "${IMPORT_WAITS:-}" ] || exec sleep 20
    info=$(openssl pkcs12 -in "$2" -passin "pass:$6" -noout -info 2>&1) || true
    if grep -qi "invalid password" <<<"$info" || grep -qi "MAC: *sha256" <<<"$info"; then
      echo "security: SecKeychainItemImport: MAC verification failed during PKCS12 import (wrong password?)"; exit 1
    fi
    grep -qi "^MAC:" <<<"$info" || { echo "security: SecKeychainItemImport: Unknown format in import."; exit 1; }
    # An identity is a certificate with its private key: a certificate alone is held, and listed by no find-identity.
    openssl pkcs12 -in "$2" -passin "pass:$6" -nocerts -nodes 2>/dev/null | grep "PRIVATE KEY" >/dev/null || exit 0
    openssl pkcs12 -in "$2" -passin "pass:$6" -nokeys 2>/dev/null | openssl x509 -noout -fingerprint -sha1 -subject -nameopt multiline |
      sed -n -e '/ingerprint=/{s/.*=//;s/://g;h;}' -e '/^ *commonName *= /{s///;G;s/\(.*\)\n\(.*\)/  1) \2 "\1"/p;}' >>"$4" ;;
  find-identity) cat "$2" ;;
  cms) [ -z "${CMS_FAILS:-}" ] || exit 1; echo profile ;;
esac
STUB
cat > "$work/bin/codesign" <<'STUB'
#!/usr/bin/env bash
echo "codesign $*" | tee -a "$CALLS"
case ${CODESIGN_FAILS:-}$1 in
  sign--force) echo "$4: no identity found"; exit 1 ;;
  crash--force) kill -SEGV $$ ;;
  verify--verify) exit 1 ;;
esac
STUB
cat > "$work/bin/productbuild" <<'STUB'
#!/usr/bin/env bash
echo "productbuild $*" | tee -a "$CALLS"
[ -z "${PRODUCTBUILD_WAITS:-}" ] || exec sleep 20
[ -z "${PRODUCTBUILD_FAILS:-}" ] || { echo "productbuild: error: Cannot write product to $5"; exit 1; }
STUB
# macOS's `sample <pid> 1 -file <out>`: a call graph as it writes one, the process's path above it.
cat > "$work/bin/sample" <<'STUB'
#!/usr/bin/env bash
[ -z "${SAMPLE_FAILS:-}" ] || exit 1
[ -z "${SAMPLE_WAITS:-}" ] || exec sleep 20
cat >"$4" <<'STACK'
Path:            /a/path/productbuild

Call graph:
    800 Thread_1201   DispatchQueue_1: com.apple.main-thread  (serial)
    + 800 start  (in dyld) + 6076  [0x18a]
    +   800 main  (in productbuild) + 120  [0x104]
    +     800 SecKeyCreateSignature  (in Security) + 44  [0x18c]
    +       800 mach_msg2_trap  (in libsystem_kernel.dylib) + 8  [0x18d]
    800 Thread_1202
      800 other_thread  (in libsystem_pthread.dylib) + 8  [0x18e]

Total number in stack (recursive counted multiple, when >=5):
STACK
STUB
cat > "$work/bin/ditto" <<'STUB'
#!/usr/bin/env bash
mkdir -p "$4/Kitokey.app/Contents/MacOS" && touch "$4/Kitokey.app/Contents/MacOS/kitokey-capture"
STUB
printf '#!/usr/bin/env bash\n' > "$work/bin/plutil"
printf '#!/usr/bin/env bash\n[ -z "${AGENT:-}" ] || echo 4242\n' > "$work/bin/pgrep"
# store.py's own refusals are test.sh's: here the profile it is given is no property list. Any other Python is real.
printf '#!/usr/bin/env bash\ncase $1 in */store.py) [ -z "${STORE_PY_FAILS:-}" ] ;; *) exec "%s" "$@" ;; esac\n' "$(command -v python3)" > "$work/bin/python3"
printf '#!/usr/bin/env bash\necho "pkgbuild $*" | tee -a "$CALLS"\n' > "$work/bin/pkgbuild"
printf '#!/usr/bin/env bash\necho "sudo $*" | tee -a "$CALLS"\n' > "$work/bin/sudo"
chmod +x "$work"/bin/*
made() { # made <file> <common name>: a throwaway key and its certificate
  openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=$2" -keyout "$work/$1.key" -out "$work/$1.pem" 2>/dev/null
}
made app "Apple Distribution: Fake One" && made pkg "Installer: Fake Two" && made again "Apple Distribution: Fake One"
made other "Developer ID Application: Fake Three"
# The profile: a property list in a CMS envelope, naming the one certificate it takes.
{ printf 'envelope<?xml version="1.0"?><plist version="1.0"><dict><key>DeveloperCertificates</key><array><data>'
  openssl x509 -in "$work/app.pem" -outform DER | base64; printf '</data></array></dict></plist>envelope'; } >"$work/profile"
p12() { # p12 <file> <password> [<option>…]
  local file=$1 password=$2; shift 2
  openssl pkcs12 -export -inkey "$work/$file.key" -in "$work/$file.pem" -passout "pass:$password" "$@" | base64
}
old=(-keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -macalg sha1)
failed=0
values=()
said() { # said <what> <exit wanted: 0 or 1> <each text the annotation holds…>; the run's output in $work/out, its exit in $got
  local what=$1 wanted=$2 held=yes value text count; shift 2
  [ "$got" = "$wanted" ] || held="exit $got"
  count=$(grep -c '^::error::' "$work/out") || true
  [ "$count" = "$wanted" ] || held="annotations: $count"
  for text in "$@"; do grep '^::error::' "$work/out" | grep -F -- "$text" >/dev/null || held="not said: $text"; done
  for value in "${values[@]}"; do if grep -qF -- "$value" "$work/out"; then held="a secret's value is printed"; fi; done
  if [ "$held" = yes ]; then echo "  ok    $what"; else echo "  FAIL  $what ($held)"; sed 's/^/        /' "$work/out" | cut -c1-200; failed=1; fi
}
called() { # called <what> <a call's start> <its end>
  if grep -q -- "^$2.*$3\$" "$work/calls"; then echo "  ok    $1"; else echo "  FAIL  $1"; sed 's/^/        /' "$work/calls"; failed=1; fi
}
identities() { # identities <VAR=value…>: the step's secrets, all good, but for those given
  local set=("APP_CERT=$app" "APP_CERT_PASSWORD=app-pass-7Q" "APP_IDENTITY=Apple Distribution: Fake One" "PKG_CERT=$pkg"
    "PKG_CERT_PASSWORD=pkg-pass-9Z" "PKG_IDENTITY=Installer: Fake Two" "$@") one
  values=()
  for one in "${set[@]}"; do one=${one#*=} one=${one%%$'\n'*}; values+=("${one:0:60}"); done
  got=0
  : >"$work/keychain"
  : >"$work/calls"
  env "${set[@]}" CALLS="$work/calls" RUNNER_TEMP="$work/tmp" PATH="$work/bin:$PATH" bash "$mac/identities.sh" "$work/keychain" "$work/profile" >"$work/out" 2>&1 || got=$?
}
app=$(p12 app app-pass-7Q "${old[@]}") pkg=$(p12 pkg pkg-pass-9Z "${old[@]}")
identities
said "both certificates imported, their identities held: nothing said" 0
# Both certificates may share one private key: macOS keeps the first import's, with the programs that one was opened to.
tools=" -T /usr/bin/codesign -T /usr/bin/productbuild -T /usr/bin/productsign"
called "the app's key is opened to the three tools that sign" "security import .*/APP.p12 " "$tools"
called "the installer's to the same three" "security import .*/PKG.p12 " "$tools"
IMPORT_WAITS=1 TRIED_WITHIN=1 identities # in the environment: no secrets, whose values are looked for in the output
said "an import that never answers is stopped, and said" 1 MACOS_APP_CERT_P12_BASE64 "no answer within 1 s"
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
identities "APP_CERT=$(p12 app app-pass-7Q -keypbe AES-256-CBC -certpbe AES-256-CBC -macalg sha256)"
said "the password right, a format macOS does not read: said, the password not blamed" 1 MACOS_APP_CERT_P12_BASE64 "the password opens it" "-legacy"
identities "APP_IDENTITY=Apple Distribution"
said "a part of the name, which codesign takes: nothing said" 0
identities "APP_IDENTITY=Apple Distribution: Fake 0ne"
said "a name one letter off: no identity has it, the certificate being the profile's" 1 MACOS_APP_SIGNING_IDENTITY "is not the name of the certificate in MACOS_APP_CERT_P12_BASE64" "which is the provisioning profile's"
identities "APP_CERT=$(p12 other app-pass-7Q "${old[@]}")"
said "another certificate: no identity has the name, the certificate not being the profile's" 1 MACOS_APP_SIGNING_IDENTITY "is not the name of the certificate in MACOS_APP_CERT_P12_BASE64" "which is not the provisioning profile's"
identities "PKG_IDENTITY=Installer: Fake Tw0"
said "the installer's name one letter off" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY "is not the name of the certificate in MACOS_PKG_INSTALLER_CERT_P12_BASE64"
identities "APP_IDENTITY=Installer: Fake Two"
said "the installer's name given for the app, though the keychain has it" 1 MACOS_APP_SIGNING_IDENTITY "is not the name of the certificate in MACOS_APP_CERT_P12_BASE64"
identities "PKG_IDENTITY=Apple Distribution: Fake One"
said "the app's name given for the installer" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY "is not the name of the certificate in MACOS_PKG_INSTALLER_CERT_P12_BASE64"
identities "APP_IDENTITY=Installer: Fake Two" "PKG_IDENTITY=Apple Distribution: Fake One"
said "the two names swapped: the certificates not blamed" 1 "MACOS_APP_SIGNING_IDENTITY and MACOS_PKG_INSTALLER_SIGNING_IDENTITY are swapped"
identities "APP_IDENTITY=Fake" "PKG_IDENTITY=Fake"
said "a part both names share is no swap" 0
identities "APP_IDENTITY=$(openssl x509 -in "$work/app.pem" -noout -fingerprint -sha1 | sed 's/.*=//;s/://g')"
said "the certificate's SHA-1, which codesign takes: nothing said" 0
identities "APP_IDENTITY=Apple Distribution: Fake One "
said "a name that matches but for a space at its end" 1 MACOS_APP_SIGNING_IDENTITY "spaces or line breaks around"
identities "PKG_IDENTITY=Installer: Fake Two"$'\n'
said "the installer's, but for a line break" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY "spaces or line breaks around"
identities "APP_CERT=$(p12 again app-pass-7Q "${old[@]}")"
said "the right name on another certificate than the profile's" 1 MACOS_APP_CERT_P12_BASE64 "is not the provisioning profile's"
identities "APP_CERT=$pkg" "APP_CERT_PASSWORD=pkg-pass-9Z" "PKG_CERT=$app" "PKG_CERT_PASSWORD=app-pass-7Q"
said "the two p12 swapped" 1 MACOS_APP_CERT_P12_BASE64 "MACOS_APP_CERT_P12_BASE64 and MACOS_PKG_INSTALLER_CERT_P12_BASE64 are swapped"
identities "APP_CERT=$(openssl pkcs12 -export -nokeys -in "$work/app.pem" -passout pass:app-pass-7Q "${old[@]}" | base64)"
said "a certificate without its private key" 1 MACOS_APP_CERT_P12_BASE64 "without its private key"
store() { # store <VAR=value…>
  values=("Apple Distribution: Fake One" "Installer: Fake Two") got=0
  : >"$work/calls"
  env "$@" CALLS="$work/calls" PATH="$work/bin:$PATH" bash "$mac/store.sh" app.zip 7 "Apple Distribution: Fake One" "$work/out.pkg" "Installer: Fake Two" >"$work/out" 2>&1 || got=$?
}
store A=
said "signed and packaged: nothing said" 0
called "the helper is signed with the app's identity" "codesign --force --sign Apple Distribution: Fake One " "/kitokey-capture"
called "the bundle too" "codesign --force --sign Apple Distribution: Fake One " "/Kitokey.app"
called "the package is signed with the installer's" "productbuild --sign Installer: Fake Two " "/out.pkg"
store CMS_FAILS=1
said "a profile that does not read is said" 1 "provisioning profile"
store STORE_PY_FAILS=1
said "a profile of another app is said" 1 "is not Kitokey's"
store CODESIGN_FAILS=verify
said "a bundle that does not verify once signed is said" 1 "the signed Kitokey.app does not verify"
store CODESIGN_FAILS=sign
said "a signature refused names the program and the identity's secret" 1 kitokey-capture MACOS_APP_SIGNING_IDENTITY "not valid"
store CODESIGN_FAILS=crash
said "a tool killed by a signal is no success: its exit code is said (#1799)" 1 kitokey-capture MACOS_APP_SIGNING_IDENTITY "exit 139"
store PRODUCTBUILD_WAITS=1 TRIED_WITHIN=1
said "a tool that never answers is stopped, and where it waited is said, its first thread alone" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY \
  "no answer within 1 s, stopped while in: mach_msg2_trap (libsystem_kernel.dylib) < SecKeyCreateSignature (Security) < main (productbuild) < start (dyld); SecurityAgent (the keychain's prompt) not running"
if grep -q "^    800 Thread_1202" "$work/out" && ! grep -q "/a/path" "$work/out"; then
  echo "  ok    its whole call graph is in the log, the process's path is not"
else echo "  FAIL  its whole call graph in the log, without the process's path"; failed=1; fi
store PRODUCTBUILD_WAITS=1 TRIED_WITHIN=1 AGENT=1
said "the keychain's prompt open meanwhile is said" 1 "SecurityAgent (the keychain's prompt) running"
store PRODUCTBUILD_WAITS=1 TRIED_WITHIN=1 SAMPLE_FAILS=1
said "a stack that cannot be read is said, no cause guessed" 1 "stopped while in: no stack read; SecurityAgent"
SECONDS=0
store PRODUCTBUILD_WAITS=1 TRIED_WITHIN=1 SAMPLE_WAITS=1
said "a stack whose reading never answers: the tool is still stopped, and said (#1799)" 1 "stopped while in: no stack read; SecurityAgent"
if [ "$SECONDS" -lt 15 ]; then echo "  ok    and in time: \`sample\` has its own limit"; else echo "  FAIL  \`sample\` was waited for: $SECONDS s"; failed=1; fi
store PRODUCTBUILD_FAILS=1
said "a package refused names the installer's secret" 1 MACOS_PKG_INSTALLER_SIGNING_IDENTITY
signs() { # signs <VAR=value…>: the check before the build, with the step's secrets, or with none: the run's own certificates
  got=0
  : >"$work/calls"
  env "$@" CALLS="$work/calls" PATH="$work/bin:$PATH" bash "$mac/signs.sh" "$work/profile" >"$work/out" 2>&1 || got=$?
}
team=("APP_CERT=$app" "APP_CERT_PASSWORD=app-pass-7Q" "APP_IDENTITY=Apple Distribution: Fake One" "PKG_CERT=$pkg"
  "PKG_CERT_PASSWORD=pkg-pass-9Z" "PKG_IDENTITY=Installer: Fake Two")
values=("app-pass-7Q" "pkg-pass-9Z" "Apple Distribution: Fake One" "Installer: Fake Two")
signs "${team[@]}"
said "before the build, the team's two identities each sign: nothing said" 0
called "a small program with the app's" "codesign --force --sign Apple Distribution: Fake One " ""
called "a small package with the installer's" "productbuild --sign Installer: Fake Two --package " ""
called "the keys opened to Apple's tools, no \`-s\`" "security set-key-partition-list -S apple-tool:,apple: -k " ""
called "its keychain deleted" "security delete-keychain " ""
signs "${team[@]}" CODESIGN_FAILS=sign
said "the app's identity that does not sign is named before the build" 1 "before the build" MACOS_APP_SIGNING_IDENTITY
signs "${team[@]}" PRODUCTBUILD_WAITS=1 SIGNS_WITHIN=1
said "the installer's too, stopped at its limit" 1 "before the build" MACOS_PKG_INSTALLER_SIGNING_IDENTITY "no answer within 1 s"
called "its keychain deleted all the same" "security delete-keychain " ""
signs "${team[@]}" "APP_CERT_PASSWORD=wrong-pass-3K"
said "a certificate that does not open is said before the build" 1 MACOS_APP_CERT_PASSWORD "the password does not open it"
signs A=
said "no secret, as on a pull request: two certificates the run makes on one key, both sign" 0
called "the run's own installer signs" "productbuild --sign Kitokey run installer" ""
if [ -z "$(ls -A "$work/left")" ]; then echo "  ok    nothing is left in the temporary folder (#1799)"
else echo "  FAIL  left in the temporary folder: $(find "$work/left" -mindepth 1 | wc -l) entries"; failed=1; fi
if [ "$failed" = 0 ]; then echo "store-says: passed"; else echo "store-says: FAILED"; exit 1; fi
