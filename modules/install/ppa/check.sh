#!/usr/bin/env bash
# D180's acceptance, against the PPA itself, in Ubuntu 24.04 containers (.github/workflows/ppa.yml):
#   install  a clean container: the PPA added, `apt install kitokey`, its desktop entry there and
#            each program saying KITOKEY_VERSION;
#   before   the version the PPA holds now, installed in a container that stays and used as a
#            user does (scripts/as-user.sh); the PPA holding none yet, said, and not run;
#   after    once the PPA published KITOKEY_VERSION, `apt upgrade`: that version installed, the
#            user's meetings and settings as they were, Kitokey reading them again;
#   over     before any tag, on a pull request (.github/workflows/ubuntu-app.yml, D298): `before`, then
#            the .deb given laid over it, held as `after` holds it.
# Usage: ppa/check.sh install|before|after <owner/ppa>, or over <owner/ppa> <the .deb>
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
usage='usage: ppa/check.sh install|before|after <owner/ppa>, or over <owner/ppa> <the .deb>'
phase=${1:?$usage}
ppa=${2:?$usage}
version=${KITOKEY_VERSION:?KITOKEY_VERSION names the version the PPA builds}
name=kitokey-ppa-$phase
[ "$phase" = after ] && name=kitokey-ppa-before
tools='DEBIAN_FRONTEND=noninteractive apt-get install -y -qq xvfb xauth webkit2gtk-driver dbus python3 procps findutils'
inside() { podman exec -e tools="$tools" -e driver=/usr/bin/WebKitWebDriver -e version="$version" "$name" "$@"; }
# The PPA added as its page says, then what it holds of kitokey, asked of apt alone.
added() {
  podman rm -f "$name" >/dev/null 2>&1 || true
  # An init as the first process, to reap what ends (copr/upgrade.sh); no relabelling of what is mounted.
  podman run -d --init --name "$name" --security-opt label=disable -v "$here/scripts/as-user.sh:/as-user.sh:ro" \
    -v "$here/scripts/start-as-user.py:/start-as-user.py:ro" -v "$here/ppa/check-inside.sh:/check-inside.sh:ro" \
    docker.io/library/ubuntu:24.04 sleep infinity >/dev/null
  inside bash -c "export DEBIAN_FRONTEND=noninteractive; apt-get update -qq && apt-get install -y -qq software-properties-common >/dev/null \
    && add-apt-repository -y 'ppa:$ppa' >/tmp/add-ppa.log 2>&1 || { tail -5 /tmp/add-ppa.log; exit 1; }"
}
held() { inside bash -c "apt-cache policy kitokey | sed -n 's/^  Candidate: //p' | grep -v '(none)' || true"; }
case $phase in
  install)
    added || { echo "  FAIL  the PPA added"; exit 1; }
    status=0
    inside bash /check-inside.sh install || status=$?
    podman rm -f "$name" >/dev/null
    exit $status ;;
  over)
    deb=$(realpath "${3:?$usage}")
    bash "$0" before "$ppa"
    # A PPA that holds none is said by `before`, which leaves no container: nothing was held then, so it fails here.
    podman cp "$deb" kitokey-ppa-before:/tmp/kitokey.deb
    exec bash "$0" after "$ppa" ;;
  before)
    added || { echo "  FAIL  the PPA added"; exit 1; }
    if [ -z "$(held)" ]; then
      echo "ppa: NOT RUN — the PPA holds no kitokey yet: the first version has none to upgrade from"
      podman rm -f "$name" >/dev/null
      exit 0
    fi
    inside bash /check-inside.sh before ;;
  after)
    podman container exists "$name" || { echo "ppa: NOT RUN — nothing was installed before the upload"; exit 0; }
    status=0
    inside bash /check-inside.sh after || status=$?
    podman rm -f "$name" >/dev/null
    exit $status ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
