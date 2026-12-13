#!/usr/bin/env bash
# llama.cpp's source at the tag llm/PIN names, fetched once into <folder> and checked against the sum
# PIN names: a file of another sum is removed and said. Needs the network — Copr's build has none, so
# copr/srpm.sh fetches it for it. Prints the tarball's path. Usage: llm/fetch.sh <folder>.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
folder=${1:?usage: llm/fetch.sh <folder>}
. "$here/PIN"
mkdir -p "$folder"
tarball=$(cd "$folder" && pwd)/llama.cpp-$tag.tar.gz
if [ ! -f "$tarball" ]; then
  # Bounded: a stalled server fails the release, said, instead of holding it.
  curl -sSfL --connect-timeout 20 --max-time 600 --retry 3 -o "$tarball.part" \
    "https://github.com/ggml-org/llama.cpp/archive/refs/tags/$tag.tar.gz"
  mv "$tarball.part" "$tarball"
fi
sums() { if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
if ! echo "$source_sha256  $tarball" | sums -c - >/dev/null 2>&1; then
  rm -f "$tarball"
  echo "llm: what was fetched is not llama.cpp $tag's source: its sum is not llm/PIN's" >&2
  exit 2
fi
echo "$tarball"
