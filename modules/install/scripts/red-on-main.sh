#!/usr/bin/env bash
# Nobody looks at a run started by the clock: its red is an issue, one alone, completed while it is open. Run by
# dependencies.yml and packages.yml on main, in a job of its own: the right to write issues is never beside a pull
# request's code. GH_TOKEN and GH_REPO given; RUN, the run's address. The title is the same each time: it finds the issue.
# Usage: scripts/red-on-main.sh <title> <what the red means, and where it is corrected>
set -euo pipefail
usage='usage: scripts/red-on-main.sh <title> <what the red means, and where it is corrected>'
export TITLE=${1:?$usage}
body="Red: ${RUN:?the address of the run}
${2:?$usage}"
open=$(gh issue list --state open --limit 100 --search "in:title \"$TITLE\"" --json number,title \
  --jq 'map(select(.title == env.TITLE)) | .[0].number // empty')
if [ -n "$open" ]; then
  gh issue comment "$open" --body "$body"
else
  gh issue create --title "$TITLE" --body "$body"
fi
