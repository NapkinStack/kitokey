#!/usr/bin/env bash
# The source package copr/srpm.sh made, built as Copr builds it (D78), without Copr nor its token: what it asks to be
# built with from Fedora's archive alone, then the build without the network. Its packages in <out-folder>,
# kitokey-debuginfo among them, with build.log. scripts/e2e.sh, given the rpm, installs it in a clean container.
# Usage: copr/offline.sh <the source package> <out-folder>
set -euo pipefail
usage='usage: copr/offline.sh <the source package> <out-folder>'
srpm=$(realpath "${1:?$usage}")
out=${2:?$usage}
mkdir -p "$out" && out=$(cd "$out" && pwd)
name=kitokey-copr-build
podman rm -f "$name" >/dev/null 2>&1 || true
trap 'podman rm -f "$name" >/dev/null 2>&1 || true; podman rmi -f kitokey-copr-build-deps >/dev/null 2>&1 || true' EXIT
# No relabelling of what is mounted: labels left alone. No recommended package, as Copr's: one the build lacks is seen.
podman run --name "$name" --security-opt label=disable -v "$srpm:/kitokey.src.rpm:ro" registry.fedoraproject.org/fedora:44 \
  bash -euo pipefail -c '{ dnf install -y -q --setopt=install_weak_deps=False rpm-build dnf-plugins-core
dnf builddep -y -q --setopt=install_weak_deps=False /kitokey.src.rpm; } >/tmp/deps.log 2>&1 || { tail -20 /tmp/deps.log; exit 1; }'
podman commit -q "$name" kitokey-copr-build-deps >/dev/null
podman rm -f "$name" >/dev/null
start=$SECONDS
podman run --rm --network=none --security-opt label=disable -v "$srpm:/kitokey.src.rpm:ro" -v "$out:/out" kitokey-copr-build-deps \
  bash -euo pipefail -c 'rpmbuild --rebuild --define "_rpmdir /built" /kitokey.src.rpm > /out/build.log 2>&1 || { tail -40 /out/build.log; exit 1; }
cp /built/x86_64/*.rpm /out/'
echo "copr: built offline in $((SECONDS - start)) s"
stat -c 'copr: %n, %s bytes' "$out"/*.rpm
