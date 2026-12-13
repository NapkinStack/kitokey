#!/usr/bin/env bash
# Waits until the PPA built the version sent and published its package (D180), asking Launchpad's
# API, which reads without an account. Fails when a build fails, naming its log, or after
# KITOKEY_PPA_WAIT seconds (default five hours: Launchpad queues, then builds for an hour or more).
# Usage: ppa/wait.sh <owner/ppa> <the package's version, with its revision>
set -euo pipefail
usage='usage: ppa/wait.sh <owner/ppa> <version-revision>'
python3 - "${1:?$usage}" "${2:?$usage}" "${KITOKEY_PPA_WAIT:-18000}" <<'PY'
import json, sys, time, urllib.parse, urllib.request
ppa, version, limit = sys.argv[1], sys.argv[2], int(sys.argv[3])
owner, name = ppa.split("/")
archive = f"https://api.launchpad.net/devel/~{owner}/+archive/ubuntu/{name}"
def get(url, **query):
    url += ("?" + urllib.parse.urlencode(query)) if query else ""
    for attempt in range(5):
        try:
            with urllib.request.urlopen(url, timeout=60) as answer:
                return json.load(answer)
        except OSError as error:
            print(f"ppa: Launchpad did not answer ({error}), again", file=sys.stderr)
            time.sleep(30)
    sys.exit("ppa: FAIL — Launchpad did not answer five times")
began = time.time()
while time.time() - began < limit:
    sources = get(archive, **{"ws.op": "getPublishedSources", "source_name": "kitokey", "exact_match": "true", "version": version})["entries"]
    for source in sources:
        for build in get(source["self_link"], **{"ws.op": "getBuilds"})["entries"]:
            print(f"ppa: {build['arch_tag']}: {build['buildstate']}", file=sys.stderr)
            if build["buildstate"] in ("Failed to build", "Dependency wait", "Chroot problem", "Failed to upload", "Cancelled build"):
                sys.exit(f"ppa: FAIL — the build of {version}: {build['buildstate']}, {build.get('build_log_url')}")
    binaries = get(archive, **{"ws.op": "getPublishedBinaries", "binary_name": "kitokey", "exact_match": "true",
                               "version": version, "status": "Published"})["entries"]
    if binaries:
        print(f"ppa: kitokey {version} published, after {int(time.time() - began)} s")
        sys.exit(0)
    time.sleep(120)
sys.exit(f"ppa: FAIL — kitokey {version} not published after {limit} s")
PY
