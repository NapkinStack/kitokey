#!/usr/bin/env bash
# D229: a release's tag, checked before its build reads anything secret — run by windows-app.yml from the
# checkout, for a published release and for a dispatch naming a tag alike. Refused unless the tag exists,
# names the version given (the shell's at that tag, read by the workflow: the package's, msix.py's x.y.z.0),
# and its commit is on main's history (D192: a tag pushed off main never receives the signing worker's secret).
# Usage: release-tag.sh <tag> <version> [<main ref>, default origin/main]
set -euo pipefail
tag=${1:-}
version=${2:-}
main=${3:-origin/main}
[ -n "$tag" ] || { echo "::error::no release tag given"; exit 1; }
commit=$(git rev-parse -q --verify "refs/tags/$tag^{commit}") \
  || { echo "::error::no tag $tag in this repository"; exit 1; }
[ "$tag" = "v$version" ] || { echo "::error::tag $tag does not name the shell's version, v$version"; exit 1; }
git merge-base --is-ancestor "$commit" "$main" || { echo "::error::tag $tag is not on $main's history"; exit 1; }
echo "release tag $tag: v$version, on $main"
