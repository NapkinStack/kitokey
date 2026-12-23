#!/usr/bin/env bash
# What this module ships: kitokey-transcription and kitokey-voices, into $NSTACK_DIST. Built for the system KITOKEY_TARGET
# names — in a container of that system (containers/<target>.Containerfile), so that it links the
# libraries that system has, never this machine's (D27); unset, for this machine.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dist=${NSTACK_DIST:?run through nstack release, which names this module\'s artefacts folder}
target=${KITOKEY_TARGET:-}
# Windows names a program with its .exe (D53).
exe=; [ "${OS:-}" = Windows_NT ] && exe=.exe
# On Windows, ggml's Vulkan shader tool is a CMake project nested deep in the build: under
# modules/transcription/target its paths reach 278 characters, past cl.exe's 260, and it fails
# with C1083 « Cannot open compiler generated file: '' » (#1634). A short build folder, then.
[ -n "$exe" ] && export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-C:/kt}
# What the program owes its crates' authors goes beside it, for the package to ship (D102).
cp "$here/THIRD-PARTY-NOTICES.html" "$dist/"
cp "$here/voices/THIRD-PARTY-NOTICES.html" "$dist/THIRD-PARTY-NOTICES-kitokey-voices.html"
# Before any build: what is fetched already is only checked.
bash "$here/scripts/fetch.sh"
# The processors it is built for: .cargo/config.toml, read by every build of the module.
# On the graphics card — a tenth of the meeting's length on the decider's laptop —, on the
# processor where no card answers (ADR-0003): Vulkan on Linux and on Windows, where windows-app.yml
# installs its SDK (D183) and the program finds Vulkan's loader only when it asks for it
# (src/loader.rs); Metal on a Mac, Apple's own engine beside it (D42, D182).
features=(--features vulkan)
[ "$(uname -s)" = Darwin ] && features=(--features metal)
if [ -z "$target" ]; then
  (cd "$here" && cargo build --locked --release ${features[@]+"${features[@]}"})
  # whisper-rs-sys does not build again when the flags change: a whisper.cpp built before them,
  # tuned to this processor, would be shipped as it is — built again, then.
  out=${CARGO_TARGET_DIR:-$here/target}/release
  if grep -qs '^GGML_NATIVE:BOOL=ON' "$out"/build/whisper-rs-sys-*/out/build/CMakeCache.txt; then
    (cd "$here" && cargo clean --release -p whisper-rs-sys && cargo build --locked --release ${features[@]+"${features[@]}"})
  fi
  cp "${CARGO_TARGET_DIR:-$here/target}/release/kitokey-transcription$exe" "$dist/"
  # The voices program (D199), a crate of its own; the one left is tried on this system (D244).
  voices=${CARGO_TARGET_DIR:-$here/voices/target}/voices
  (cd "$here/voices" && CARGO_TARGET_DIR=$voices cargo build --locked --release)
  cp "$voices/release/kitokey-voices$exe" "$dist/"
  (cd "$here/voices" && KITOKEY_VOICES_PROGRAM=$dist/kitokey-voices$exe CARGO_TARGET_DIR=$voices \
    cargo test --locked --release --test binding)
  # On a Mac, Apple's SpeechAnalyzer through a Swift program of its own, beside it (D42, ADR-0012).
  if [ "$(uname -s)" = Darwin ]; then
    swift build -c release --package-path "$here/speech"
    cp "$here/speech/.build/release/kitokey-speech" "$dist/"
  fi
  exit 0
fi
recipe=$here/containers/$target.Containerfile
[ -f "$recipe" ] || { echo "release: transcription is not built for '$target' (containers/*.Containerfile)" >&2; exit 2; }
image=kitokey-build-transcription:$target
podman build -q -t "$image" -f "$recipe" "$here/containers" >/dev/null
# Kept between releases, outside the repository: the build — one per image, so that another
# recipe (headers, compilers) builds again from nothing — and the crates fetched.
cache=${XDG_CACHE_HOME:-$HOME/.cache}/kitokey-build/$target
built=$cache/transcription-$(podman image inspect -f '{{.Id}}' "$image" | cut -c1-12)
mkdir -p "$built" "$cache/registry"
# No relabelling of what is mounted (`:Z` would relabel the files in place): labels left alone;
# the source seen through a throwaway layer (`:O`): what a build writes there never reaches it.
# In the container, this script again, for the machine it then is: one way to build, on every system.
podman run --rm --security-opt label=disable -v "$here:/src:O" -v "$built:/target" -v "$dist:/dist" \
  -v "$cache/registry:/opt/cargo/registry" -e CARGO_TARGET_DIR=/target -e NSTACK_DIST=/dist -e KITOKEY_VERSION \
  -w /src "$image" bash scripts/release.sh
