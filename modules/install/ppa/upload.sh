#!/usr/bin/env bash
# The source package ppa/source.sh made, signed and sent to the PPA (D180): the key is the one the
# PPA's account registered, its private part without passphrase in LAUNCHPAD_GPG_KEY, a secret of
# the organisation shared between its projects (cycle 15, *What needs a person*). Launchpad builds it and signs the
# result. Made in an Ubuntu container. Usage: ppa/upload.sh <folder holding the source package> <owner/ppa>
set -euo pipefail
usage='usage: ppa/upload.sh <folder holding the source package> <owner/ppa>'
src=$(cd "${1:?$usage}" && pwd)
ppa=${2:?$usage}
: "${LAUNCHPAD_GPG_KEY:?the private part of the key the PPA account registered, a secret the forge holds}"
podman run --rm --security-opt label=disable -e LAUNCHPAD_GPG_KEY -e ppa="$ppa" -v "$src:/src" -w /src \
  docker.io/library/ubuntu:24.04 bash -euo pipefail -c '
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends devscripts dput gnupg >/dev/null
printf "%s\n" "$LAUNCHPAD_GPG_KEY" | gpg --batch --quiet --import
key=$(gpg --batch --with-colons --list-secret-keys | sed -n "s/^fpr:*\([0-9A-F]*\):$/\1/p" | head -1)
[ -n "$key" ] || { echo "ppa: LAUNCHPAD_GPG_KEY holds no private key" >&2; exit 2; }
changes=$(ls kitokey_*_source.changes)
debsign --re-sign -k"$key" "$changes" >/dev/null
dput "ppa:$ppa" "$changes"
'
