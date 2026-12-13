#!/usr/bin/env bash
# What kitokey-llm owes (D102), read in llama.cpp's unpacked source: its licence, then each library it
# builds in under its own. Written by llm/build.sh, and on Windows by scripts/release.sh, whose program
# is llama.cpp's own build of the same tag. Usage: llm/notices.sh <unpacked source> <out>.
set -euo pipefail
work=${1:?usage: llm/notices.sh <unpacked source> <out>}
out=${2:?usage: llm/notices.sh <unpacked source> <out>}
. "$(cd "$(dirname "$0")" && pwd)/PIN"
mkdir -p "$out"
# The licence files it carries, and the statements stb_image, miniaudio and subprocess.h keep in their header.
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
