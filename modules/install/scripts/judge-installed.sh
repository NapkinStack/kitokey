#!/usr/bin/env bash
# Run in the e2e's container once the package is installed: what it installed, as the system lists
# it ($1, a command), is the spec's files ($expected, each a regular file) and the directories
# above them — nothing else, no link, no directory of its own —; and the package carries no script
# run as it is installed or removed ($2, a command that prints them). A file in $optional may be
# there too, a regular file. So may rpm's own link to each program, one at most, by its build's number, in a package whose
# symbols are kept apart (D262, Copr's). $root: where all of it is, nothing but in test.sh.
set -uo pipefail
listed=$1 scripts=$2
declare -A allowed=()
for file in $expected ${optional:-}; do
  allowed[$file]=file
  parent=$file
  while parent=${parent%/*}; [ -n "$parent" ]; do allowed[$parent]=directory; done
done
mapfile -t paths < <(eval "$listed")
links=${root:-}/usr/lib/.build-id
declare -A linked=()
for path in "${paths[@]}"; do
  [[ $path =~ ^"$links"/[0-9a-f]{2}/[0-9a-f]+$ ]] || continue
  program=$(readlink -f "$path")
  [[ $program == "${root:-}"/usr/bin/* && ${allowed[$program]:-} == file && -z ${linked[$program]:-} ]] || continue
  linked[$program]=$path allowed[$path]=link allowed[${path%/*}]=directory allowed[$links]=directory
done
wrong=()
for path in "${paths[@]}"; do
  case $path in "" | "/.") continue ;; esac
  case ${allowed[$path]:-} in
    file) [ -f "$path" ] && [ ! -L "$path" ] && continue ;;
    directory) [ -d "$path" ] && [ ! -L "$path" ] && continue ;;
    link) continue ;;
  esac
  wrong+=("$path")
done
for file in $expected; do
  [ -f "$file" ] || wrong+=("missing: $file")
done
run=$(eval "$scripts" 2>/dev/null)
[ -z "$run" ] || wrong+=("scripts: $run")
[ ${#wrong[@]} -eq 0 ] && exit 0
printf '        got: %s\n' "${wrong[@]}"
exit 1
