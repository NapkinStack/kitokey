#!/usr/bin/env bash
# The module's e2e cut in shards played side by side (#862), each in a GNOME session of its own
# made by scripts/headless.sh: the tray's part; main()'s own scenarios, H to R; and the scenarios
# main() calls, in KITOKEY_E2E_SHARDS lists balanced by their measured times (scripts/e2e_times.txt).
# Their text put back in one, in the order a whole run says it; every shard's logs judged together,
# once, as a whole run's are (D29); one verdict. Run by headless.sh for a full run.
#
#     scripts/e2e_sharded.sh                 every shard here, side by side, then judged
#     scripts/e2e_sharded.sh play <number>   one shard alone, left in .evidence/shards/<number>
#     scripts/e2e_sharded.sh judge           the shards left there, wherever they were played, judged
#
# The last two are one run spread over several machines (.github/workflows/e2e.yml): the same shards,
# the same text, the same verdict. Each says the commit it played: shards of two commits are no run.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/.."
what=${1:-all}
out=.evidence
evidence=${NSTACK_EVIDENCE:-$PWD/$out/e2e}
mapfile -t lists < <(python3 -I scripts/e2e_shards.py lists "${KITOKEY_E2E_SHARDS:-5}" scripts/e2e_window.py scripts/e2e_times.txt)
top=$((${#lists[@]} + 1))
began=$SECONDS
commit() { git -c safe.directory='*' rev-parse HEAD; }

# One shard, its text, its evidence and its exit status in its own folder: 0 the tray's part, 1 main()'s
# own scenarios, then the lists.
play() { # number
  local number=$1 part="" only="" status=0
  case "$number" in
    0) part=tray ;;
    1) part=main ;;
    *) only=${lists[$((number - 2))]} ;;
  esac
  mkdir -p "$shards/$number"
  env KITOKEY_E2E_PART="$part" KITOKEY_E2E_ONLY="$only" KITOKEY_E2E_SHARDS=1 \
    KITOKEY_E2E_OUT="$shards/$number" NSTACK_EVIDENCE="$shards/$number/e2e" \
    bash scripts/headless.sh > "$shards/$number/output.txt" 2>&1 || status=$?
  echo "$status" > "$shards/$number/status"
}

if [ "$what" = play ]; then
  number=${2:-}
  [[ "$number" =~ ^[0-9]+$ ]] && [ "$number" -le "$top" ] || { echo "e2e: no shard « $number »: 0 to $top" >&2; exit 2; }
  shards=$PWD/$out/shards
  rm -rf "${shards:?}/$number"
  mkdir -p "$shards/$number"
  commit > "$shards/$number/commit"
  play "$number"
  cat "$shards/$number/e2e.txt" || tail -n 40 "$shards/$number/output.txt"
  echo "    (shard $number: $((SECONDS - began)) s)"
  # Its checks are judged with the others': here, only whether it was played.
  case "$(cat "$shards/$number/status")" in 0|3) exit 0 ;; *) exit 1 ;; esac
fi

mkdir -p "$out" "$evidence"
: > "$out/e2e.txt"
say() { echo "$*" | tee -a "$out/e2e.txt"; }
if [ "$what" = judge ]; then
  shards=$PWD/$out/shards
  for shard in "$shards"/*/; do
    [ -d "$shard" ] || continue
    played=$(cat "$shard/commit" 2>/dev/null) || played="a commit it does not say"
    [ "$played" = "$(commit)" ] ||
      { say "e2e: FAILED — shard $(basename "$shard") was played at $played, judged at $(commit)"; exit 1; }
  done
else
  # Built once, before the shards share it: each one's own build then finds it done.
  cargo build --locked 2>&1 | tail -1 >> "$out/e2e.txt"
  # Beside the sessions headless.sh makes, never under /tmp: the shards' screenshots and logs.
  shards=$(mktemp -d "${XDG_CACHE_HOME:-$HOME/.cache}/kitokey-shards-XXXXXX")
  trap 'rm -rf "$shards"' EXIT
fi
say "e2e: in $((top + 1)) shards side by side (#862): the tray's part, main()'s own scenarios, and the others in ${#lists[@]}"
if [ "$what" = all ]; then
  for number in $(seq 0 "$top"); do play "$number" & done
  wait
fi
statuses=()
for number in $(seq 0 "$top"); do
  # A shard that left nothing was not played: a failure, named.
  mkdir -p "$shards/$number"
  [ -e "$shards/$number/e2e.txt" ] || echo "e2e: FAILED — this shard left no text" > "$shards/$number/e2e.txt"
  statuses+=("$(cat "$shards/$number/status" 2>/dev/null || echo none)")
done

# The shards' text, in a whole run's order.
texts=()
for number in "${!statuses[@]}"; do texts+=("$shards/$number/e2e.txt"); done
python3 -I scripts/e2e_shards.py merge scripts/e2e_window.py "${texts[@]}" | tee -a "$out/e2e.txt"

# Each shard's verdict: a shard ran whole when its last line says its checks passed. Not run on one
# — no GNOME, no WebDriver — is not run on all; any other end fails the run.
failed=0
not_run=0
for number in "${!statuses[@]}"; do
  last=$(tail -n 1 "$shards/$number/e2e.txt" 2>/dev/null || true)
  case "${statuses[$number]}:$last" in
    3:*"its checks passed"*) say "  ok    shard $number: $last" ;;
    77:*) say "  NOT RUN  shard $number: $last"; not_run=1 ;;
    *) say "  FAIL  shard $number (exit ${statuses[$number]}): $last"; failed=1 ;;
  esac
done

# Their evidence together: every shard's logs judged at once, a whole run's (nothing « not owed »),
# their screenshots in one folder, each session's own log beside the evidence.
mkdir -p "$evidence/shots"
for number in "${!statuses[@]}"; do
  cp -r "$shards/$number/e2e/shots/." "$evidence/shots/" 2>/dev/null || true
  cp "$shards/$number/headless-shell.log" "$out/headless-shell-$number.log" 2>/dev/null || true
  cp "$shards/$number/headless-a11y.log" "$out/headless-a11y-$number.log" 2>/dev/null || true
done
logs=0
env -u KITOKEY_E2E_ONLY -u KITOKEY_E2E_PART uv run --quiet --with pyyaml==6.0.3 python scripts/e2e_logs.py "$shards" "$evidence" MANIFEST.yaml \
  > "$shards/logs.txt" 2>&1 || logs=$?
tee -a "$out/e2e.txt" < "$shards/logs.txt"
if [ "$logs" = 0 ]; then say "  ok    logs_read (every shard's logs)"; else say "  FAIL  logs_read (every shard's logs)"; failed=1; fi
say "    (the run, its shards side by side: $((SECONDS - began)) s)"
if [ "$not_run" = 1 ] && [ "$failed" = 0 ]; then
  say "e2e: NOT RUN — a shard could not run here"
  exit 77
fi
[ "$failed" = 0 ] && say "e2e: passed" || say "e2e: FAILED"
exit "$failed"
