#!/usr/bin/env bash
# kitokey-llm: llama.cpp's llama-server at the tag llm/PIN names, from its source tarball — its sum
# checked first, nothing built otherwise —, into <out>: the program and the notices it owes (D102).
# Static, so nothing of llama.cpp's is installed beside it; Vulkan, the graphics card's, as
# transcription's whisper.cpp; no HTTPS, since it listens on 127.0.0.1 alone; its tag said by
# `--version`, which a tarball cannot tell it. Run where the package is made: the spec's %build,
# scripts/release.sh's container. Usage: llm/build.sh <tarball> <out>.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
usage='usage: llm/build.sh <llama.cpp tarball> <out>'
tarball=${1:?$usage}
out=${2:?$usage}
. "$here/PIN"
if ! echo "$source_sha256  $tarball" | sha256sum -c --quiet - >/dev/null 2>&1; then
  echo "llm: $tarball is not llama.cpp $tag's source: its sum is not llm/PIN's" >&2
  exit 2
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xzf "$tarball" -C "$work" --strip-components=1
cmake -S "$work" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_VULKAN=ON \
  -DLLAMA_CURL=OFF -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=ON \
  -DLLAMA_BUILD_NUMBER="${tag#b}" -DLLAMA_BUILD_COMMIT="$tag" >/dev/null
cmake --build "$work/build" --target llama-server -j"${KITOKEY_JOBS:-$(nproc)}" >/dev/null
mkdir -p "$out"
install -m755 "$work/build/bin/llama-server" "$out/kitokey-llm"
# llama.cpp's licence, then each library it builds in under its own: the licence files it carries,
# and the statements stb_image, miniaudio and subprocess.h keep in their header.
{
  echo "kitokey-llm is llama.cpp's llama-server, $tag (https://github.com/ggml-org/llama.cpp), under the MIT licence;"
  echo "the libraries it builds in follow, each under its own."
  for file in "$work"/LICENSE "$work"/licenses/* "$work"/vendor/cpp-httplib/LICENSE "$work"/vendor/hash/*/LICENSE*; do
    printf '\n==== %s\n\n' "${file#"$work"/}"
    cat "$file"
  done
  printf '\n==== vendor/stb/stb_image.h\n\n'
  sed -n '/^This software is available under 2 licenses/,$p' "$work/vendor/stb/stb_image.h"
  printf '\n==== vendor/miniaudio/miniaudio.h\n\n'
  sed -n '/^ALTERNATIVE 1 - Public Domain/,$p' "$work/vendor/miniaudio/miniaudio.h"
  printf '\n==== vendor/sheredom/subprocess.h, vendor/hash/sha1\n\n'
  echo "Released into the public domain by their authors: subprocess.h under the Unlicense (http://unlicense.org/), SHA-1 « 100% Public Domain »."
} > "$out/THIRD-PARTY-NOTICES-kitokey-llm.txt"
