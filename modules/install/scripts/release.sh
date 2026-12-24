#!/usr/bin/env bash
# What a user installs, for the system KITOKEY_TARGET names — as the programs were built for it
# (D27): `fedora-*`, an rpm made with rpmbuild; `ubuntu-*`, a .deb made with dpkg; `macos-arm64`,
# Kitokey.app zipped, made on a Mac (D38); unset, the package of the system it runs on. One
# package of the seven programs and kitokey-llm, made in a container of that system — a Mac's on the Mac — so that
# the libraries each program links are read there and required by their packages.
# Reads what the assembled modules' releases left beside this one's folder ($NSTACK_DIST/..).
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
dist=${NSTACK_DIST:?run through nstack release, which names this module\'s artefacts folder}
artefacts=$(cd "$dist/.." && pwd)
# Without the carriage return Python writes on Windows, which no file name holds.
version=$(tr -d '\r' < "$artefacts/shell/VERSION")
# Unset, the system this runs on, as it names itself (fedora-44, ubuntu-24.04); a Mac, by its
# processor (macos-arm64); Windows, windows-x64.
if [ "$(uname -s)" = Darwin ]; then
  target=${KITOKEY_TARGET:-macos-$(uname -m)}
elif [ "${OS:-}" = Windows_NT ]; then
  target=${KITOKEY_TARGET:-windows-x64}
else
  target=${KITOKEY_TARGET:-$(. /etc/os-release && echo "$ID-$VERSION_ID")}
fi
# kitokey-llm (ADR-0020): no module's release leaves it. Built here from llama.cpp's source (llm/PIN),
# in a container of the system the package is for, unless built-for says it was for this system — one
# dist sees several systems' releases — or is the e2e's stand-in. Without built-for, built again.
llm=$artefacts/llm
# What is downloaded to make it, apart: never in what a package takes.
downloads=$artefacts/llm-downloads
build_llm() { # <image> <what installs the build's tools there>
  if [ -x "$llm/kitokey-llm" ] && [ -f "$llm/THIRD-PARTY-NOTICES-kitokey-llm.txt" ] &&
    [ -f "$llm/built-for" ] && { [ "$(cat "$llm/built-for")" = "$target" ] || [ "$(cat "$llm/built-for")" = stand-in ]; }; then
    return
  fi
  local tarball
  tarball=$(bash "$here/llm/fetch.sh" "$llm")
  podman run --rm --security-opt label=disable -v "$llm:/llm" -v "$here/llm:/recipe:ro" "$1" bash -euo pipefail -c "
$2 >/dev/null
bash /recipe/build.sh /llm/${tarball##*/} /llm
"
  echo "$target" > "$llm/built-for"
}
# On a Mac, built on the Mac itself, with Metal (llm/build.sh).
build_llm_here() {
  [ -x "$llm/kitokey-llm" ] && [ -f "$llm/THIRD-PARTY-NOTICES-kitokey-llm.txt" ] && return
  bash "$here/llm/build.sh" "$(bash "$here/llm/fetch.sh" "$downloads")" "$llm"
}
# On Windows, llama.cpp's own build of the tag (windows/llm.py); its notices read in the tag's source,
# of which only the licences are unpacked.
build_llm_windows() {
  [ -f "$llm/kitokey-llm.exe" ] && [ -f "$llm/THIRD-PARTY-NOTICES-kitokey-llm.txt" ] && return
  local tarball source
  tarball=$(bash "$here/llm/fetch.sh" "$downloads")
  source=$(mktemp -d)
  tar -xzf "$tarball" -C "$source" --strip-components=1 --wildcards --no-wildcards-match-slash '*/LICENSE' '*/licenses/*' \
    '*/vendor/cpp-httplib/LICENSE' '*/vendor/hash/*/LICENSE*' '*/vendor/stb/stb_image.h' '*/vendor/miniaudio/miniaudio.h'
  bash "$here/llm/notices.sh" "$source" "$llm"
  rm -rf "$source"
  python "$here/windows/llm.py" "$llm" "$downloads"
}
# No relabelling of what is mounted (`:Z` would relabel the files in place): labels left alone.
case $target in
  fedora-[0-9]*)
    build_llm "registry.fedoraproject.org/fedora:${target#fedora-}" \
      'dnf install -y -q cmake gcc-c++ make vulkan-headers vulkan-loader-devel glslc spirv-headers-devel'
    podman run --rm --security-opt label=disable \
      -v "$artefacts:/artefacts:ro" -v "$here/kitokey.spec:/kitokey.spec:ro" -v "$dist:/out" \
      -v "$here/../../LICENSE:/LICENSE:ro" -v "$here/notices:/notices:ro" -v "$here/scripts/programs.py:/programs.py:ro" \
      "registry.fedoraproject.org/fedora:${target#fedora-}" bash -euo pipefail -c "
dnf install -y -q rpm-build python3 >/dev/null
rpmbuild -bb /kitokey.spec --define 'artefacts /artefacts' --define 'kitokey_version $version' \
  --define 'licence /LICENSE' --define 'owed /notices' --define 'llm /artefacts/llm' --define 'programs /programs.py' \
  --define '_rpmdir /out' --define '_build_name_fmt %%{NAME}-%%{VERSION}-%%{RELEASE}.%%{ARCH}.rpm' --quiet
"
    ls "$dist"/*.rpm
    ;;
  ubuntu-[0-9]*)
    build_llm "docker.io/library/ubuntu:${target#ubuntu-}" \
      'apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends cmake g++ make libvulkan-dev glslc spirv-headers'
    podman run --rm --security-opt label=disable -e version="$version" \
      -v "$artefacts:/artefacts:ro" -v "$here/deb:/deb:ro" -v "$dist:/out" \
      -v "$here/../../LICENSE:/LICENSE:ro" -v "$here/notices:/notices:ro" -v "$here/scripts/programs.py:/programs.py:ro" \
      "docker.io/library/ubuntu:${target#ubuntu-}" bash -euo pipefail /deb/build.sh
    ls "$dist"/*.deb
    ;;
  macos-arm64)
    # No container: a Mac's app is made on a Mac, GitHub's runner (D38).
    [ "$(uname -s)" = Darwin ] || { echo "release: Kitokey.app is made on a Mac" >&2; exit 2; }
    build_llm_here
    bash "$here/mac/build.sh" "$artefacts" "$version" "$dist"
    ls "$dist"/*.zip
    ;;
  windows-x64)
    # No container: Windows' zip and package are made on Windows, GitHub's runner (D53, D54).
    [ "${OS:-}" = Windows_NT ] || { echo "release: Windows' zip and package are made on Windows" >&2; exit 2; }
    build_llm_windows
    python "$here/windows/build.py" "$artefacts" "$version" "$dist"
    python "$here/windows/msix.py" "$artefacts" "$version" "$dist"
    ;;
  *)
    echo "release: no package is made for '$target' here (fedora-<n>, ubuntu-<n>.<n>, macos-arm64, windows-x64)" >&2
    exit 2
    ;;
esac
