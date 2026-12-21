#!/usr/bin/env bash
# D229: windows/release-tag.sh played on a throwaway repository: a release's tag is built only when it
# exists, names the shell's version at that tag, and sits on main's history; any other is refused before
# the build reads the signing worker's secret. Git alone, no network.
set -euo pipefail
guard=$(cd "$(dirname "$0")/.." && pwd)/windows/release-tag.sh
repo=$(mktemp -d)
trap 'rm -rf "$repo"' EXIT
g() { git -C "$repo" -c user.name=test -c user.email=test@example.invalid "$@"; }
commit() { echo "$1" > "$repo/file" && g add file && g commit -qm "$1"; }
g init -q -b main
commit one && g tag v1.0.0
g switch -q -c elsewhere && commit two && g tag v1.1.0
g switch -q main && g update-ref refs/remotes/origin/main main
failed=0
expect() {
  local what=$1 code=$2 tag=$3 version=$4 got=0
  (cd "$repo" && bash "$guard" "$tag" "$version" >/dev/null 2>&1) || got=$?
  if { [ "$code" = 0 ] && [ "$got" = 0 ]; } || { [ "$code" != 0 ] && [ "$got" != 0 ]; }; then
    echo "  ok    $what"
  else
    echo "  FAIL  $what (exit $got)"
    failed=1
  fi
}
expect "a tag on main naming the shell's version is built" 0 v1.0.0 1.0.0
expect "a tag that does not exist is refused" 1 v2.0.0 2.0.0
expect "a tag naming another version than the shell's is refused" 1 v1.0.0 1.0.1
expect "a tag off main's history is refused" 1 v1.1.0 1.1.0
expect "no tag at all is refused" 1 "" 1.0.0
[ "$failed" = 0 ] && echo "release-tag: passed" || { echo "release-tag: FAILED"; exit 1; }
