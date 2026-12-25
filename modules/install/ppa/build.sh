#!/usr/bin/env bash
# The source package ppa/source.sh made, built as Launchpad builds it (D180): its Build-Depends from
# Ubuntu's archive alone, then the build without the network; the .deb installed in a clean
# container of that release, its desktop entry there and each program saying the version.
# Usage: ppa/build.sh <folder holding the .dsc> <out-folder>
set -euo pipefail
usage='usage: ppa/build.sh <folder holding the .dsc> <out-folder>'
src=$(cd "${1:?$usage}" && pwd)
out=${2:?$usage}
mkdir -p "$out" && out=$(cd "$out" && pwd)
dsc=$(ls "$src"/kitokey_*.dsc)
version=$(sed -n 's/^Version: //p' "$dsc")
series=$(sed -n 's/^Distribution: //p' "$src"/kitokey_*_source.changes)
case $series in noble) release=24.04 ;; *) echo "ppa: no Ubuntu release for '$series'" >&2; exit 2 ;; esac
image=docker.io/library/ubuntu:$release
# Where Launchpad builds: a folder drawn at random, whose name the programs keep in their paths. This one was 1.1.0's (#1880).
drawn=/build/kitokey-kUG904
tree=$drawn/kitokey-${version%-*}
name=kitokey-ppa-build
podman rm -f "$name" >/dev/null 2>&1 || true
trap 'podman rm -f "$name" >/dev/null 2>&1 || true; podman rmi -f kitokey-ppa-build-deps >/dev/null 2>&1 || true' EXIT
# The build's dependencies, from the archive (updates and security included, as a PPA builds).
podman run --name "$name" --security-opt label=disable -v "$src:/src:ro" "$image" bash -euo pipefail -c '
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends dpkg-dev >/dev/null
mkdir -p '"$drawn"' && dpkg-source -x /src/'"$(basename "$dsc")"' '"$tree"' >/dev/null
apt-get build-dep -y -qq --no-install-recommends '"$tree"' >/dev/null'
podman commit -q "$name" kitokey-ppa-build-deps >/dev/null
podman rm -f "$name" >/dev/null
# The build itself, without the network.
start=$SECONDS
podman run --rm --network=none --security-opt label=disable -v "$out:/out" -w "$tree" kitokey-ppa-build-deps \
  bash -euo pipefail -c 'dpkg-buildpackage -b -us -uc -j"$(nproc)" > /out/build.log 2>&1 || { tail -40 /out/build.log; exit 1; }
cp ../kitokey_*.deb ../kitokey-dbgsym_*deb /out/'
echo "ppa: built offline in $((SECONDS - start)) s"
deb=$(ls "$out"/kitokey_"${version#*:}"_*.deb)
# Installed as a user would, in a clean container: what the acceptance reads.
podman run --rm --security-opt label=disable -v "$deb:/tmp/kitokey.deb:ro" -e version="${version%-*}" "$image" bash -uo pipefail -c '
failed=0
check() { if eval "$2"; then echo "  ok    $1"; else echo "  FAIL  $1"; failed=1; fi; }
export DEBIAN_FRONTEND=noninteractive
check "installed with apt" "apt-get update -qq && apt-get install -y -qq /tmp/kitokey.deb >/tmp/add.log 2>&1 || { tail -5 /tmp/add.log; false; }"
check "the desktop entry is there" "test -f /usr/share/applications/com.napkinstack.Kitokey.desktop"
for program in kitokey kitokey-capture kitokey-transcription kitokey-voices kitokey-summary kitokey-export kitokey-send; do
  check "$program says $version" "test \"\$($program --version)\" = \"$program $version\""
done
check "kitokey-llm runs" "kitokey-llm --version >/dev/null 2>&1"
exit $failed'
