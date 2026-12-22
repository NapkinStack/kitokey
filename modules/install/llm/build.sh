#!/usr/bin/env bash
# kitokey-llm: llama.cpp's llama-server at the tag llm/PIN names, from its source tarball — its sum
# checked first, nothing built otherwise —, into <out>: the program and the notices it owes (D102).
# Static, so nothing of llama.cpp's is installed beside it; Vulkan, the graphics card's, as
# transcription's whisper.cpp; no HTTPS, since it listens on 127.0.0.1 alone; its tag said by
# `--version`, which a tarball cannot tell it. On a Mac, Metal in place of Vulkan, its shaders built
# in, and no OpenMP, whose library a Mac does not have. Run where the package is made: the spec's
# %build, scripts/release.sh's container, the Mac itself. Usage: llm/build.sh <tarball> <out>.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
usage='usage: llm/build.sh <llama.cpp tarball> <out>'
tarball=${1:?$usage}
out=${2:?$usage}
. "$here/PIN"
# sha256sum, or a Mac's shasum, which reads the same lines.
sums() { if command -v sha256sum >/dev/null; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
if ! echo "$source_sha256  $tarball" | sums -c - >/dev/null 2>&1; then
  echo "llm: $tarball is not llama.cpp $tag's source: its sum is not llm/PIN's" >&2
  exit 2
fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tar -xzf "$tarball" -C "$work" --strip-components=1
backend=(-DGGML_VULKAN=ON)
[ "$(uname -s)" != Darwin ] || backend=(-DGGML_METAL=ON -DGGML_METAL_EMBED_LIBRARY=ON -DGGML_VULKAN=OFF -DGGML_OPENMP=OFF)
# For the least macOS the app runs on: without it, CMake compiles for the macOS of the Mac that builds it.
[ "$(uname -s)" != Darwin ] || export MACOSX_DEPLOYMENT_TARGET=$(<"$here/../mac/minimum")
cmake -S "$work" -B "$work/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF "${backend[@]}" \
  -DLLAMA_CURL=OFF -DLLAMA_OPENSSL=OFF -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=ON \
  -DLLAMA_BUILD_NUMBER="${tag#b}" -DLLAMA_BUILD_COMMIT="$tag" >/dev/null
cmake --build "$work/build" --target llama-server -j"${KITOKEY_JOBS:-$(getconf _NPROCESSORS_ONLN)}" >/dev/null
mkdir -p "$out"
install -m755 "$work/build/bin/llama-server" "$out/kitokey-llm"
bash "$here/notices.sh" "$work" "$out"
