#!/usr/bin/env bash
# Puts sherpa-onnx's prebuilt archive for this system (or, with --all, for the three) in .archives/,
# from k2-fsa's release, and keeps it only if its SHA-256 is the one sherpa-onnx.sha256 records (D199).
set -euo pipefail
cd "$(dirname "$0")/.."
case "${1:-}" in
  --all) systems="linux-x64-static-lib osx-arm64-static-lib win-x64-static-MT-Release-lib" ;;
  "")
    case "$(uname -s)-$(uname -m)" in
      Linux-x86_64) systems=linux-x64-static-lib ;;
      Darwin-arm64) systems=osx-arm64-static-lib ;;
      MINGW*-x86_64 | MSYS*-x86_64 | CYGWIN*-x86_64) systems=win-x64-static-MT-Release-lib ;;
      *) echo "no sherpa-onnx archive is pinned for $(uname -s) $(uname -m)" >&2; exit 1 ;;
    esac ;;
  *) echo "usage: $0 [--all]" >&2; exit 2 ;;
esac
mkdir -p .archives
for system in $systems; do
  name="sherpa-onnx-v2.0.4-$system.tar.bz2"
  pinned=$(grep -F "  $name" sherpa-onnx.sha256 | cut -d' ' -f1) || true # None: said below.
  [ -n "$pinned" ] || { echo "sherpa-onnx.sha256 has no line for $name" >&2; exit 1; }
  if [ ! -f ".archives/$name" ]; then
    curl --fail --silent --show-error --location --retry 3 -o ".archives/$name.part" \
      "https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.4/$name" ||
      { echo "FAIL $name: not in $PWD/.archives, and not downloaded" >&2; exit 1; }
    mv ".archives/$name.part" ".archives/$name"
  fi
  sum=$( (sha256sum ".archives/$name" 2>/dev/null || shasum -a 256 ".archives/$name") | cut -d' ' -f1)
  if [ "$sum" != "$pinned" ]; then
    rm -f ".archives/$name"
    echo "FAIL $name: SHA-256 $sum, but sherpa-onnx.sha256 records $pinned; removed" >&2
    exit 1
  fi
  echo "$name: SHA-256 matches"
done
