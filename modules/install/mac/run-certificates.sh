# Sourced where main's certificates are not given, a pull request's run (D140): an app's and an installer's, trusted by
# this runner alone, in the variables identities.sh reads, and a <profile> that takes the app's. One private key for both,
# as the team's two may share theirs: macOS then keeps the first import's key alone, and productbuild once waited for it.
# For a runner thrown away: run by hand, it leaves the installer's certificate trusted on that Mac, its key gone.
certificates=$(mktemp -d)
openssl genrsa -out "$certificates/key" 2048 2>/dev/null
run_certificate() { # run_certificate <APP|PKG> <common name> <its extended key usage>
  local file=$certificates/$1
  openssl req -x509 -new -key "$certificates/key" -days 1 -subj "/CN=$2" -addext "keyUsage=critical,digitalSignature" \
    -addext "extendedKeyUsage=critical,$3" -out "$file.pem"
  export "$1_IDENTITY=$2" "$1_CERT_PASSWORD=run" "$1_CERT=$(openssl pkcs12 -export -inkey "$certificates/key" \
    -in "$file.pem" -passout pass:run -keypbe PBE-SHA1-3DES -certpbe PBE-SHA1-3DES -macalg sha1 | base64)"
}
run_certificate APP "Kitokey run app" codeSigning
# The extended key usage of Apple's Mac App Store installer certificates. productbuild signs with a trusted one.
run_certificate PKG "Kitokey run installer" 1.2.840.113635.100.4.9
within 30 sudo security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain "$certificates/PKG.pem" >/dev/null ||
  failed "the run's own installer certificate could not be trusted"
profile=$(mktemp)
{ printf '<?xml version="1.0"?><plist version="1.0"><dict><key>DeveloperCertificates</key><array><data>'
  openssl x509 -in "$certificates/APP.pem" -outform DER | base64
  printf '</data></array></dict></plist>'; } >"$profile"
rm -rf "$certificates"
