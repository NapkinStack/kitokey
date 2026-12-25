#!/usr/bin/env bash
# In the e2e's container, the package installed: the context Kitokey starts kitokey-llm for holds the request the
# package's kitokey-summary sends it, with its answer (#1805) — minutes-fit.py measures, this judges. Run as root by
# e2e.sh after removal.sh, which compares the home with what it was: this one writes meetings there. Needs what as-user.sh needs.
set -uo pipefail
source /as-user.sh
fit=$(start /minutes-fit.py)
made=0
while IFS=$'\t' read -r what context needs; do
  [ -n "$what" ] || continue
  made=$((made + 1))
  check "$what: the request and its answer, $needs tokens at most, fit the context asked, $context" "[ $needs -gt 0 ] && [ $needs -le $context ]"
done < <(python3 -c 'import json, sys
for one in json.loads(sys.argv[1])["made"]: print(one["what"], one["context"], one["needs"], sep="\t")' "$fit" 2>/dev/null)
check "the minutes asked of four meetings, in the general format and in a person's own" "test $made = 8 || { tail -3 /tmp/start.out; grep -v -E \"dbus-daemon|portal|fuse|^\$\" /tmp/start.log | tail -8; false; }"
exit $failed
