#!/usr/bin/env bash
# The .deb's changelog (#1128): Kitokey's .deb is native — its version carries no Debian revision —, so
# Debian Policy 12.7 names it /usr/share/doc/kitokey/changelog.gz, compressed with gzip -9n, one entry in
# 4.4's form, the maintainer deb/control.in names. Usage: deb/changelog.sh <version> <distribution> <out>.
set -euo pipefail
version=${1:?usage: deb/changelog.sh <version> <distribution> <out>}
distribution=${2:?usage: deb/changelog.sh <version> <distribution> <out>}
out=${3:?usage: deb/changelog.sh <version> <distribution> <out>}
maintainer=$(sed -n 's/^Maintainer: //p' "$(dirname "$0")/control.in")
mkdir -p "$(dirname "$out")"
printf 'kitokey (%s) %s; urgency=medium\n\n  * Kitokey %s.\n\n -- %s  %s\n' \
  "$version" "$distribution" "$version" "$maintainer" "$(LC_ALL=C date -R)" | gzip -9n > "$out"
chmod 644 "$out"
