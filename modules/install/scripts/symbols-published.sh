#!/usr/bin/env bash
# The symbols of a version Copr or Launchpad built (D262), taken from the package each made beside Kitokey's:
# kitokey-debuginfo, kitokey-dbgsym. Kept in <out>/Kitokey-<version>-<system>-symbols.zip by scripts/symbols.py, which
# refuses those of another build. <from>: the Copr project (@group/name), the PPA (owner/name), or a folder that holds
# both packages. Usage: symbols-published.sh <fedora-<n>|ubuntu-<n>.<n>> <version> <from> <out>
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
usage='usage: symbols-published.sh <system> <version> <from> <out>'
system=${1:?$usage} version=${2:?$usage} from=${3:?$usage} out=${4:?$usage}
mkdir -p "$out" && out=$(cd "$out" && pwd)
mount=()
[ ! -d "$from" ] || mount=(-v "$(cd "$from" && pwd):/given:ro")
case $system in
  fedora-*)
    image=registry.fedoraproject.org/fedora:${system#fedora-}
    fetch='dnf install -y -q cpio python3 dnf-plugins-core >/dev/null
if [ -d /given ]; then cp /given/*.rpm .; else
  dnf copr enable -y "$from" >/dev/null
  dnf download -q --arch x86_64 "kitokey-$version" "kitokey-debuginfo-$version"
fi
(cd package && rpm2cpio ../kitokey-"$version"-*.rpm | cpio -idm --quiet)
(cd symbols && rpm2cpio ../kitokey-debuginfo-"$version"-*.rpm | cpio -idm --quiet)' ;;
  ubuntu-*)
    image=docker.io/library/ubuntu:${system#ubuntu-}
    fetch='export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends python3-minimal software-properties-common >/dev/null
if [ -d /given ]; then cp /given/kitokey*deb .; else
  add-apt-repository -y -c main -c main/debug "ppa:$from" >/dev/null
  apt-get download -qq "kitokey=$version-*" "kitokey-dbgsym=$version-*"
fi
dpkg-deb -x kitokey_"$version"-*deb package
dpkg-deb -x kitokey-dbgsym_"$version"-*deb symbols' ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
podman run --rm --security-opt label=disable -e from="$from" -e version="$version" -e system="$system" "${mount[@]}" \
  -v "$here/symbols.py:/symbols.py:ro" -v "$out:/out" "$image" bash -euo pipefail -c "mkdir -p /work/package /work/symbols && cd /work
$fetch
python3 /symbols.py keep package/usr/bin \"/out/Kitokey-\$version-\$system-symbols.zip\" symbols/usr/lib/debug"
