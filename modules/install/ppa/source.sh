#!/usr/bin/env bash
# The source package Launchpad builds Kitokey for Ubuntu from (D180), at a git ref, as copr/srpm.sh
# makes Copr's: the sources of the modules this one assembles, every crate their lock files name
# vendored — Launchpad builds without the network —, assemble.sh, llama.cpp's source (llm/PIN), and
# ppa/debian, its changelog naming the version for the Ubuntu release given. Made in that release's
# container, unsigned: ppa/upload.sh signs it. Usage: ppa/source.sh <ref> <version> <out-folder> [<series>]
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: ppa/source.sh <ref> <version> <out-folder> [<series>]'
ref=${1:?$usage}
version=${2:?$usage}
out=${3:?$usage}
series=${4:-noble}
case $series in noble) release=24.04 ;; *) echo "ppa: Kitokey is not packaged for '$series'" >&2; exit 2 ;; esac
mkdir -p "$out" && out=$(cd "$out" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
at() { git -C "$root" show "$ref:$1"; }
assembled=$(at modules/install/MANIFEST.yaml | sed -n 's/^assembles: *\[\(.*\)\]/\1/p' | tr -d ' ' | tr ',' ' ')
[ -n "$assembled" ] || { echo "ppa: install's manifest names no module it assembles" >&2; exit 2; }
work=$(mktemp -d)
trap 'podman unshare rm -rf "$work"' EXIT
top=$work/kitokey-$version
mkdir -p "$top"
git -C "$root" archive --format=tar "$ref" LICENSE docs/privacy.md modules/install/notices modules/install/llm modules/install/scripts/programs.py $(printf 'modules/%s ' $assembled) | tar -x -C "$top"
{
  echo '# Each module this package assembles, released as its manifest says (ppa/source.sh).'
  echo 'set -euo pipefail'
  echo 'top=$PWD'
  for module in $assembled; do
    command=$(sed -n 's/^  release: *//p' "$top/modules/$module/MANIFEST.yaml")
    [ -n "$command" ] || { echo "ppa: $module declares no release command" >&2; exit 2; }
    echo "mkdir -p dist/$module && (cd modules/$module && NSTACK_DIST=\"\$top/dist/$module\" $command)"
  done
} > "$top/assemble.sh"
# llama.cpp's source at that ref's llm/PIN, its sum checked, in the tree: debian/rules builds kitokey-llm from it.
bash "$top/modules/install/llm/fetch.sh" "$top" >/dev/null
# What a module's build takes from the network beyond its crates (its scripts/fetch.sh), each file's sum checked:
# inside too, so that the build needs none (D245).
for fetch in "$top"/modules/*/scripts/fetch.sh; do bash "$fetch"; done
# The package's recipe of that ref, and the Ubuntu revision: below Debian's own -1, above a bare .deb's version.
mkdir -p "$work/debian"
git -C "$root" archive --format=tar "$ref" modules/install/ppa/debian modules/install/deb/copyright modules/install/deb/lintian-overrides | tar -x -C "$work/debian"
podman run --rm --security-opt label=disable -v "$work:/work" -v "$out:/out" -w /work \
  -e version="$version" -e series="$series" \
  "docker.io/library/ubuntu:$release" bash -euo pipefail -c '
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends cargo-1.97 dpkg-dev xz-utils ca-certificates >/dev/null
export PATH=/usr/lib/rust-1.97/bin:$PATH
revision=1~${series}1
cd kitokey-$version && mkdir .cargo
# Of every program: a module may hold two, as transcription does.
manifests=$(find modules -name Cargo.lock | sort | sed "s/lock$/toml/")
first=$(head -1 <<<"$manifests")
cargo vendor --locked --versioned-dirs --manifest-path $first $(tail -n +2 <<<"$manifests" | sed "s/^/-s /") \
  vendor 2>/dev/null > .cargo/config.toml
grep -q vendored-sources .cargo/config.toml
cd .. && XZ_OPT=-T0 tar -cJf kitokey_$version.orig.tar.xz kitokey-$version
cp -r debian/modules/install/ppa/debian kitokey-$version/debian
cp debian/modules/install/deb/copyright kitokey-$version/debian/copyright
cp debian/modules/install/deb/lintian-overrides kitokey-$version/debian/kitokey.lintian-overrides
printf "kitokey (%s-%s) %s; urgency=medium\n\n  * Kitokey %s.\n\n -- Kitokey <Hello@c12c.com>  %s\n" \
  "$version" "$revision" "$series" "$version" "$(date -R)" > kitokey-$version/debian/changelog
dpkg-source -b kitokey-$version >/dev/null
cd kitokey-$version && dpkg-genchanges -S -sa > ../kitokey_$version-${revision}_source.changes
cd .. && cp kitokey_$version.orig.tar.xz kitokey_$version-$revision.debian.tar.xz kitokey_$version-$revision.dsc kitokey_$version-${revision}_source.changes /out/
'
ls "$out"/kitokey_"$version"-1~"$series"1.dsc
# Each file's size, in bytes: what an upload takes from the PPA's quota.
stat -c '%s %n' "$out"/kitokey_"$version"*
