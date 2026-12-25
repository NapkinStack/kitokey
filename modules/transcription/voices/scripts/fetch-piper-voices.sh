#!/usr/bin/env bash
# Puts the bench's Piper voices in the folder given, each kept only if its SHA-256 is the one piper-voices.sha256
# records. From one revision of the publisher's: its current one lost fr_FR-gilles-low on 2026-12-24.
set -euo pipefail
[ $# -eq 1 ] || { echo "usage: $0 <folder>" >&2; exit 2; }
pins=$(cd "$(dirname "$0")" && pwd)/piper-voices.sha256
from=https://huggingface.co/rhasspy/piper-voices/resolve/97f2183611472245675bc257b5849a85ad0e853e/fr/fr_FR
mkdir -p "$1"
cd "$1"
while read -r _ name; do
  voice=${name%%.*} # fr_FR-siwis-medium, at siwis/medium.
  voice=${voice#fr_FR-}
  curl --fail --silent --show-error --location --retry 4 --retry-delay 15 --retry-all-errors -o "$name" "$from/${voice/-//}/$name"
done <"$pins"
shasum -a 256 -c "$pins"
