# Kitokey's package for Fedora. Two ways, one header: given `artefacts`, it packs what each module's
# release left in dist/ (scripts/release.sh); not given, it builds the seven programs and kitokey-llm from the source
# package copr/srpm.sh makes — the crates vendored in it, no network —, as Copr does (D78).
# rpmbuild finds the libraries every program links and requires their packages itself.
%if %{undefined artefacts}
%global artefacts dist
%global from_source 1
# Kitokey's LICENSE, install's notices (D102) and its programs.py (D245): in the source package; else mounted by
# scripts/release.sh, which defines the three.
%global licence LICENSE
%global owed modules/install/notices
%global programs modules/install/scripts/programs.py
# kitokey-llm, built here from Source1 (ADR-0020); else built by scripts/release.sh, which defines it.
%global llm dist/llm
# Its symbols, which rpmbuild takes off each program into kitokey-debuginfo (D262), with the sources beside them, which it
# always copies: a crate's « #![no_std] » is no shebang to correct. Each program's are whole, none shared by dwz in a file
# of their own; no short table of them nor an index is left in the package.
%global __brp_mangle_shebangs_exclude_from ^/usr/src/debug/
%undefine _find_debuginfo_dwz_opts
%undefine _debugsource_packages
%undefine _include_minidebuginfo
%undefine _include_gdb_index
# The lines of the code alone (D262), not all rustc can say of it: rustc takes the last word, and the flags Fedora exports
# come after cargo's (#2067).
%global rustflags_debuginfo line-tables-only
%endif
Name:           kitokey
Version:        %{kitokey_version}
Release:        1%{?dist}
# Wholeheard became Kitokey (D86), as Summit became Wholeheard (D28): installing Kitokey takes the
# place of either; the user's settings, meetings and keys are carried over by Kitokey itself at its
# first start. Every Wholeheard ever made is below 0.3.0.
Obsoletes:      wholeheard < 0.3.0
Provides:       wholeheard = %{version}-%{release}
Obsoletes:      summit < 0.2.0
Provides:       summit = %{version}-%{release}
Summary:        Records a meeting, transcribes it and writes its minutes, on your machine
License:        GPL-3.0-only
ExclusiveArch:  x86_64
%if 0%{?from_source}
Source0:        kitokey-%{version}.tar.xz
# llama.cpp's source at llm/PIN's tag, its sum checked by copr/srpm.sh and again by llm/build.sh.
Source1:        llama.cpp-%{llm_tag}.tar.gz
# What each module's containers/fedora-*.Containerfile builds it with, Rust from Fedora's.
BuildRequires:  python3 cargo rust gcc gcc-c++ make cmake clang clang-devel pkgconf-pkg-config
BuildRequires:  webkit2gtk4.1-devel gtk3-devel libayatana-appindicator-gtk3-devel librsvg2-devel
BuildRequires:  pipewire-devel alsa-lib-devel vulkan-headers vulkan-loader-devel glslc spirv-headers-devel
%endif
# Run, not linked: capture asks PipeWire which device the default stands for.
Requires:       pipewire-utils
# Opened at run time, never linked: the shell's tray icon (ayatana's first, the older one else).
Requires:       (libayatana-appindicator-gtk3 or libappindicator-gtk3)
# GNOME shows a tray icon only with this extension.
Recommends:     gnome-shell-extension-appindicator
# The graphics card's Vulkan driver: the transcript made there, a tenth of the meeting's length;
# without it, on the processor. Installed on a desktop already.
Recommends:     mesa-vulkan-drivers

%description
Kitokey records both sides of a call from the system tray, transcribes it on the machine with
Whisper, and writes its minutes with the model you choose. Your meetings stay in your folder.

%if 0%{?from_source}
%prep
%autosetup

%build
# Each program as its module releases it (`commands.release`, as `nstack release` runs it), into
# dist/<module>: assemble.sh, written by copr/srpm.sh. Each says the package's version (`--version`).
# With the lines of their code, for the symbols kept (D262): the programs are the same without them. Rust's are asked for
# above; cargo's word is for the C a crate builds.
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only CARGO_PROFILE_RELEASE_STRIP=none
# whisper.cpp's too: cmake-rs drops cargo's word and a plain -g, and keeps this one.
export HOST_CFLAGS=-g1 HOST_CXXFLAGS=-g1
KITOKEY_VERSION=%{version} CARGO_NET_OFFLINE=true bash assemble.sh
# llama.cpp's server, as kitokey-llm (ADR-0020): no module's, built here.
bash modules/install/llm/build.sh %{SOURCE1} %{llm}
%endif

%install
install -Dm755 %{artefacts}/shell/kitokey %{buildroot}%{_bindir}/kitokey
install -Dm755 %{artefacts}/capture/kitokey-capture %{buildroot}%{_bindir}/kitokey-capture
install -Dm755 %{artefacts}/transcription/kitokey-transcription %{buildroot}%{_bindir}/kitokey-transcription
install -Dm755 %{artefacts}/transcription/kitokey-voices %{buildroot}%{_bindir}/kitokey-voices
install -Dm755 %{artefacts}/summary/kitokey-summary %{buildroot}%{_bindir}/kitokey-summary
install -Dm755 %{artefacts}/export/kitokey-export %{buildroot}%{_bindir}/kitokey-export
install -Dm755 %{artefacts}/send/kitokey-send %{buildroot}%{_bindir}/kitokey-send
install -Dm755 %{llm}/kitokey-llm %{buildroot}%{_bindir}/kitokey-llm
# No program the shell starts is missing (D245).
python3 %{programs} linux %{buildroot}%{_bindir}
%if !0%{?from_source}
# Lighter without their symbols; a program that is no binary is left as it is. Built from source, rpmbuild does it (D262).
for program in %{buildroot}%{_bindir}/*; do strip "$program" 2>/dev/null || :; done
%endif
install -Dm644 %{artefacts}/shell/com.napkinstack.Kitokey.desktop %{buildroot}%{_datadir}/applications/com.napkinstack.Kitokey.desktop
install -Dm644 %{artefacts}/shell/com.napkinstack.Kitokey.png %{buildroot}%{_datadir}/icons/hicolor/512x512/apps/com.napkinstack.Kitokey.png
# What the programs owe the authors of what they ship (D102), as windows/notices.py names it.
install -Dm644 %{licence} %{buildroot}%{_datadir}/licenses/kitokey/LICENSE.txt
install -Dm644 %{owed}/MPL-SOURCES.txt %{buildroot}%{_datadir}/licenses/kitokey/MPL-SOURCES.txt
install -Dm644 %{artefacts}/shell/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey.html
install -Dm644 %{artefacts}/capture/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-capture.html
install -Dm644 %{artefacts}/transcription/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-transcription.html
install -Dm644 %{artefacts}/transcription/THIRD-PARTY-NOTICES-kitokey-voices.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-voices.html
install -Dm644 %{artefacts}/summary/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-summary.html
install -Dm644 %{artefacts}/export/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-export.html
install -Dm644 %{artefacts}/send/THIRD-PARTY-NOTICES.html %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-send.html
install -Dm644 %{llm}/THIRD-PARTY-NOTICES-kitokey-llm.txt %{buildroot}%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-llm.txt

%files
%{_datadir}/licenses/kitokey/LICENSE.txt
%{_datadir}/licenses/kitokey/MPL-SOURCES.txt
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-capture.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-transcription.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-voices.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-summary.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-export.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-send.html
%{_datadir}/licenses/kitokey/THIRD-PARTY-NOTICES-kitokey-llm.txt
%{_bindir}/kitokey
%{_bindir}/kitokey-capture
%{_bindir}/kitokey-transcription
%{_bindir}/kitokey-voices
%{_bindir}/kitokey-summary
%{_bindir}/kitokey-export
%{_bindir}/kitokey-send
%{_bindir}/kitokey-llm
%{_datadir}/applications/com.napkinstack.Kitokey.desktop
%{_datadir}/icons/hicolor/512x512/apps/com.napkinstack.Kitokey.png
