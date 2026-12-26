#!/bin/sh
# Opens a verifier's session: one argument, the verifier's name (docs/project/rules/coordination.md, rule 1).
# The model, the effort and the first words are fixed here, where only a person approves a change. Run main's copy,
# from a file:
#   git fetch origin && S=$(mktemp) && git show origin/main:docs/project/tools/open-verifier.sh > "$S" && sh "$S" ines
set -eu
case "$#:${1:-}" in
  1:ines | 1:lina) ;;
  *) echo "usage: open-verifier.sh ines|lina — the name alone, nothing else" >&2; exit 2 ;;
esac
exec nstack agent run "$1" -- claude --model opus --effort medium \
  "Find what to verify yourself, as .nstack/playbooks/verification.md says under « Your posture »."
