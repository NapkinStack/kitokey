#!/usr/bin/env bash
# The shell's e2e in the container GitHub's runners play it in (containers/e2e.Containerfile): the same
# command there and on a workstation, so that a red there is played again here.
#
#     scripts/e2e_in_container.sh                                        a whole run
#     KITOKEY_E2E_ONLY=<scenario>[,…] scripts/e2e_in_container.sh        these scenarios alone
#     scripts/e2e_in_container.sh bash scripts/e2e_sharded.sh play 3     one shard, as one runner plays it
#
# Its text and evidence are in .evidence, as without a container. Docker or podman, the first found
# (KITOKEY_E2E_ENGINE names one). What it builds is kept in KITOKEY_E2E_CACHE, outside the repository.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
repository=$(cd "$here/../.." && pwd)
engine=${KITOKEY_E2E_ENGINE:-$(command -v podman || command -v docker)} || { echo "e2e: NOT RUN — neither podman nor docker here" >&2; exit 77; }
cache=${KITOKEY_E2E_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/kitokey-e2e-container}
mkdir -p "$cache" "$here/.evidence"
# Not -q: the log says how long each step of the image took.
"$engine" build --build-arg WHO="$(id -u)" -t kitokey-e2e -f "$here/containers/e2e.Containerfile" "$here/containers" >&2
[ $# -gt 0 ] || set -- bash scripts/headless.sh
# --init: a process 1 that buries the orphans, as a system's does: the scenarios ask whether a program
# ended. --privileged: WebKitGTK's own sandbox and the portal's FUSE, as on a system. Podman gives the
# files to the user inside; Docker does already.
own=()
case "$(basename "$engine")" in podman*) own=(--userns=keep-id) ;; esac
exec "$engine" run --rm --init --privileged --shm-size=2g --security-opt label=disable "${own[@]}" \
  -v "$repository:/kitokey" -v "$cache:/cache" \
  -e KITOKEY_E2E_ONLY="${KITOKEY_E2E_ONLY:-}" kitokey-e2e "$@"
