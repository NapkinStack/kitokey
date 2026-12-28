#!/usr/bin/env bash
# The package as a user meets it, for the system KITOKEY_TARGET names (unset: the system it runs on): installed
# with dnf or apt in a container of that system that never saw Kitokey, each program run, removed —
# meetings and settings stay. With no argument, made from stand-in programs (no other module
# built); given a package, that one; given `copr:<project>`, the one Copr built, installed with
# `dnf copr enable` (D78) — on Fedora alone, KITOKEY_VERSION naming its version. Needs podman and the network.
set -euo pipefail
shopt -s nullglob
here=$(cd "$(dirname "$0")/.." && pwd)
# As the other modules' e2e where their system is missing: said, and exit 77 — not run here, never a failure.
command -v podman >/dev/null || { echo "e2e: NOT RUN — podman is missing here"; exit 77; }
# Unset, the system this runs on, as it names itself (fedora-44, ubuntu-24.04).
target=${KITOKEY_TARGET:-$(. /etc/os-release && echo "$ID-$VERSION_ID")}
copr=
case ${1:-} in
  copr:*/*) copr=${1#copr:}; package= ;;
  *) package=${1:+$(realpath "$1")} ;;
esac
# Given a package, Kitokey itself is started in the container, as its user (D80): stand-ins cannot be.
real=${package:+1}${copr:+1}
# Each program of a real package says the version KITOKEY_VERSION names, if it does; Copr's, the release tag's (D78).
version=${KITOKEY_VERSION:-}
[ -z "$copr" ] || [ -n "$version" ] || { echo "e2e: given Copr, KITOKEY_VERSION names the version it built" >&2; exit 2; }
if [ -z "$package$copr" ]; then
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  for program in shell/kitokey capture/kitokey-capture transcription/kitokey-transcription transcription/kitokey-voices summary/kitokey-summary export/kitokey-export send/kitokey-send; do
    mkdir -p "$work/$(dirname "$program")"
    printf '#!/bin/sh\necho "%s: usage: …" >&2\nexit 2\n' "$(basename "$program")" > "$work/$program"
    chmod +x "$work/$program"
    # The page each module's release leaves beside its program (D102), which every package lays.
    printf '<p>%s: stand-in notices</p>\n' "$(basename "$program")" > "$work/$(dirname "$program")/THIRD-PARTY-NOTICES.html"
  done
  # The shell's names what it starts, as the built one does: each package reads them there (D245).
  echo '# kitokey-capture kitokey-transcription kitokey-voices kitokey-summary kitokey-export kitokey-send kitokey-llm' >> "$work/shell/kitokey"
  mv "$work/transcription/THIRD-PARTY-NOTICES.html" "$work/transcription/THIRD-PARTY-NOTICES-kitokey-voices.html"
  echo '<p>kitokey-transcription: stand-in notices</p>' > "$work/transcription/THIRD-PARTY-NOTICES.html"
  # kitokey-llm's stand-in (ADR-0020): saying llm/PIN's tag, as the program built from it does.
  mkdir -p "$work/llm"
  printf '#!/bin/sh\necho "version: 0 (build %s, commit %s)"\n' "$(sed -n 's/^tag=b//p' "$here/llm/PIN")" "$(sed -n 's/^tag=//p' "$here/llm/PIN")" > "$work/llm/kitokey-llm"
  chmod +x "$work/llm/kitokey-llm"
  echo 'kitokey-llm: stand-in notices' > "$work/llm/THIRD-PARTY-NOTICES-kitokey-llm.txt"
  echo stand-in > "$work/llm/built-for"
  printf '[Desktop Entry]\nType=Application\nName=Kitokey\nComment[fr]=x\nExec=kitokey\nIcon=com.napkinstack.Kitokey\n' > "$work/shell/com.napkinstack.Kitokey.desktop"
  printf 'png' > "$work/shell/com.napkinstack.Kitokey.png"
  echo 0.0.0 > "$work/shell/VERSION"
  mkdir -p "$work/install"
  KITOKEY_TARGET=$target NSTACK_DIST="$work/install" bash "$here/scripts/release.sh" >/dev/null
  made=("$work"/install/*.rpm "$work"/install/*.deb)
  package=${made[0]}
fi
# What any package must install, and nothing else: the spec's %files, its macros expanded — the
# notices it owes among them (D102), which a .deb lays in its documentation's folder instead.
files=$(sed -n '/^%files/,$p' "$here/kitokey.spec" \
  | sed '1d; /^$/d; /^%if/d; /^%endif/d; s|%{_bindir}|/usr/bin|; s|%{_datadir}|/usr/share|' | sort)
# A .deb also lays its copyright file there (Debian Policy 12.5, #1118), its changelog (12.7, D209)
# and its lintian overrides.
case $target in ubuntu-[0-9]*) files=$(sed 's|^/usr/share/licenses/kitokey/|/usr/share/doc/kitokey/|' <<< "$files"; echo /usr/share/doc/kitokey/copyright; echo /usr/share/doc/kitokey/changelog.gz; echo /usr/share/lintian/overrides/kitokey) ;; esac
optional=
expected=$(tr '\n' ' ' <<< "$files")
# What Kitokey may leave in a user's home on Linux, as docs/privacy.md says it: its Linux paths,
# in English, then in French — the same, or one of the two pages is wrong.
privacy=$here/../../docs/privacy.md
# The bullet that starts with its words, and the lines that carry it on; the paths it names.
linux() { awk -v line="$1" 'index($0, line) == 1 {on = 1; print; next} on && /^    / {print; next} {on = 0}' "$privacy" | grep -o '`~[^`]*`' | tr -d '`' | sort -u; }
kept=$(linux '  - Linux:')
kept_fr=$(linux '  - Linux :')
case $target in
  fedora-[0-9]*)
    image="registry.fedoraproject.org/fedora:${target#fedora-}"
    add='dnf install -y -q /tmp/kitokey.rpm'; remove='dnf remove -y -q kitokey'; file=/tmp/kitokey.rpm
    [ -z "$copr" ] || add="dnf install -y -q dnf-plugins-core && dnf copr enable -y $copr && dnf install -y -q kitokey"
    listed='rpm -ql kitokey'; scripts='rpm -q --scripts kitokey'
    # The stand-in Wholeheard is made here, so signed by nobody: Fedora 45's rpm refuses that unless told.
    old='dnf install -y -q rpm-build && mkdir -p /tmp/old && printf "%s\n" "Name: wholeheard" "Version: 0.2.0" "Release: 2" "Summary: x" "License: x" "BuildArch: noarch" "%description" "x" "%install" "install -Dm755 /dev/null %{buildroot}/usr/bin/wholeheard" "%files" "/usr/bin/wholeheard" > /tmp/old/w.spec && rpmbuild -bb --quiet --define "_rpmdir /tmp/old" /tmp/old/w.spec && rpm -i --nosignature /tmp/old/noarch/wholeheard-0.2.0-2.noarch.rpm'
    gone='! rpm -q wholeheard >/dev/null'
    # What drives the window: a display, a session bus, WebKit's driver (GTK 4's drives 4.1's, as on the workstation).
    tools='dnf install -y -q xorg-x11-server-Xvfb xorg-x11-xauth webkitgtk6.0 dbus-daemon python3 procps-ng findutils'
    driver=/usr/bin/WebKitWebDriver ;;
  ubuntu-[0-9]*)
    [ -z "$copr" ] || { echo "e2e: Copr builds for Fedora only" >&2; exit 2; }
    image="docker.io/library/ubuntu:${target#ubuntu-}"
    # Ubuntu's container image is minimised: its /etc/dpkg/dpkg.cfg.d/excludes has dpkg drop
    # « /usr/share/doc/* » but copyright files, where the .deb lays its notices (D102); a desktop install,
    # assumed — none was read —, has no such file. First installed so, its copyright file must stay
    # (#1118), then purged; the file removed, so the package is judged as a user's system installs it.
    minimised='apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq /tmp/kitokey.deb && test -f /etc/dpkg/dpkg.cfg.d/excludes && test -f /usr/share/doc/kitokey/copyright && ! test -L /usr/share/doc/kitokey/copyright && ! test -e /usr/share/doc/kitokey/LICENSE.txt && dpkg --purge kitokey'
    add='rm -f /etc/dpkg/dpkg.cfg.d/excludes && apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq /tmp/kitokey.deb'
    remove='apt-get remove -y -qq kitokey'; file=/tmp/kitokey.deb
    listed='dpkg -L kitokey'
    scripts='ls /var/lib/dpkg/info/kitokey.preinst /var/lib/dpkg/info/kitokey.postinst /var/lib/dpkg/info/kitokey.prerm /var/lib/dpkg/info/kitokey.postrm'
    old='mkdir -p /tmp/old/DEBIAN /tmp/old/usr/bin && install -m755 /dev/null /tmp/old/usr/bin/wholeheard && printf "%s\n" "Package: wholeheard" "Version: 0.2.0" "Architecture: all" "Maintainer: x <x@example.invalid>" "Description: x" > /tmp/old/DEBIAN/control && dpkg-deb --build --root-owner-group /tmp/old /tmp/wholeheard.deb >/dev/null && dpkg -i /tmp/wholeheard.deb'
    gone='! dpkg-query -W -f "\${db:Status-Status}" wholeheard 2>/dev/null | grep -x installed >/dev/null'
    tools='DEBIAN_FRONTEND=noninteractive apt-get install -y -qq xvfb xauth webkit2gtk-driver dbus python3 procps findutils'
    driver=/usr/bin/WebKitWebDriver ;;
  *) echo "e2e: no package is made for '$target'" >&2; exit 2 ;;
esac
given=(); [ -z "$package" ] || given=(-v "$package:$file:ro")
podman run --rm --security-opt label=disable ${given[@]+"${given[@]}"} -v "$here/scripts/judge-installed.sh:/judge.sh:ro" -v "$here/scripts/voices-tried.sh:/voices-tried.sh:ro" \
  -v "$here/scripts/removal.sh:/removal.sh:ro" -v "$here/scripts/as-user.sh:/as-user.sh:ro" -v "$here/scripts/start-as-user.py:/start-as-user.py:ro" \
  -v "$here/scripts/minutes-fit.sh:/minutes-fit.sh:ro" -v "$here/scripts/minutes-fit.py:/minutes-fit.py:ro" \
  -e minimised="${minimised:-}" -e add="$add" -e remove="$remove" -e listed="$listed" -e scripts="$scripts" -e expected="$expected" -e optional="$optional" -e old="$old" -e gone="$gone" \
  -e llm_tag="$(sed -n 's/^tag=//p' "$here/llm/PIN")" -e real="$real" -e copr="$copr" -e version="$version" -e kept="$kept" -e kept_fr="$kept_fr" -e tools="$tools" -e driver="$driver" "$image" bash -euo pipefail -c '
failed=0
# Under pipefail, a pipe read by `grep -q` may fail of its writer cut short, and « not found » be missed: grep … >/dev/null reads all.
check() { if eval "$2"; then echo "  ok    $1"; else echo "  FAIL  $1"; failed=1; fi; }
mkdir -p $HOME/.config/kitokey $HOME/Kitokey/2026-10-18_10-00
echo "sessions = \"$HOME/Kitokey\"" > $HOME/.config/kitokey/settings.toml
echo "{}" > $HOME/Kitokey/2026-10-18_10-00/session.json
# On a minimised Ubuntu, dpkg keeps only copyright files of /usr/share/doc: the .deb copyright stays (#1118).
[ -z "$minimised" ] || check "on a minimised image, dpkg keeps the copyright file alone of its documentation (Debian Policy 12.5)" "eval \"\$minimised\" >/tmp/minimised.log 2>&1 || { tail -5 /tmp/minimised.log; false; }"
# Wholeheard there first, as a user of it has it (D86): a stand-in of its last version.
check "a Wholeheard 0.2.0 is there before" "eval \"\$old\" >/tmp/old.log 2>&1 || { tail -5 /tmp/old.log; false; }"
check "installed, every dependency found" "eval \"\$add\" >/tmp/add.log 2>&1 || { tail -5 /tmp/add.log; false; }"
check "it takes Wholeheard'"'"'s place: Wholeheard removed, its program gone" "eval \"\$gone\" && ! test -e /usr/bin/wholeheard"
for program in kitokey kitokey-capture kitokey-transcription kitokey-voices kitokey-summary kitokey-export kitokey-send; do
  check "$program on the path, every library found" "command -v $program >/dev/null && ! ldd \$(command -v $program) 2>/dev/null | grep \"not found\" >/dev/null"
  # A program says its usage; the shell, a window with no display here, goes as far as GTK.
  check "$program answers as itself" "{ timeout 10 $program 2>&1 || true; } | grep -qE \"^$program: usage|initialize GTK\""
  [ -z "$real" ] || [ -z "$version" ] || check "$program says the version, $version" "test \"\$($program --version)\" = \"$program $version\""
done
# Its own answer: sherpa-onnx refuses models that do not exist, so it is inside and runs (D245).
[ -z "$real" ] || check "kitokey-voices answers with sherpa-onnx'"'"'s own refusal" "bash /voices-tried.sh /usr/bin/kitokey-voices"
# kitokey-llm (ADR-0020, D142): llama.cpp'"'"'s server at llm/PIN'"'"'s tag, every library found; packed, 25 MB or
# less — what the package grows by. gzip -9, in every image, packs less tightly than the rpm'"'"'s zstd -19.
check "kitokey-llm on the path, every library found" "command -v kitokey-llm >/dev/null && ! ldd \$(command -v kitokey-llm) 2>/dev/null | grep \"not found\" >/dev/null"
check "kitokey-llm says llama.cpp'"'"'s tag, $llm_tag" "kitokey-llm --version 2>&1 | grep -F \"(build ${llm_tag#b}, commit $llm_tag)\" >/dev/null"
packed=$( { gzip -9 -c /usr/bin/kitokey-llm 2>/dev/null || true; } | wc -c)
[ -z "$real" ] || check "kitokey-llm packed weighs 25 MB or less: $packed bytes with gzip -9" "[ $packed -gt 0 ] && [ $packed -le 25000000 ]"
check "the tray'"'"'s library is installed with it — the shell opens it at run time" "ldconfig -p | grep -E \"lib(ayatana-)?appindicator3\.so\.1\" >/dev/null"
check "pw-metadata is installed with it — capture runs it" "command -v pw-metadata >/dev/null"
check "it installs the spec'"'"'s files and the directories above them, nothing else, and runs no script" "bash /judge.sh \"\$listed\" \"\$scripts\""
check "the menu sees Kitokey, under its id" "grep -q ^Exec=kitokey /usr/share/applications/com.napkinstack.Kitokey.desktop"
if [ -n "$real" ]; then
  # Kitokey started as its user, removed, installed again (D80).
  bash /removal.sh || failed=1
  # Then the context it starts kitokey-llm for, against what kitokey-summary sends (#1805).
  bash /minutes-fit.sh || failed=1
else
  check "removed" "eval \"\$remove\" >/dev/null 2>&1 && ! command -v kitokey >/dev/null"
  check "the meetings and the settings stay" "test -f $HOME/.config/kitokey/settings.toml && test -f $HOME/Kitokey/2026-10-18_10-00/session.json"
fi
[ "$failed" = 0 ] && echo "e2e: passed" || { echo "e2e: FAILED"; exit 1; }
'
