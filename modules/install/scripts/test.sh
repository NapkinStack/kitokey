#!/usr/bin/env bash
# The spec, the .deb's recipe and the Mac's app, read: every file it installs is in %files and the other way round, the desktop entry
# carries the application's id (GNOME's shortcut portal finds Kitokey by it), and nothing is
# installed outside /usr — so removing the package never touches a user's meetings or settings.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
# D229: a release's tag, checked before its build reads the signing worker's secret.
bash "$here/scripts/release-tag-test.sh"
# D140: the Mac App Store's step says its own cause, and never a secret's value.
bash "$here/scripts/store-says-test.sh"
# D262: a published version's symbols are kept beside its programs, which hold none, and name a report's offset.
python3 "$here/scripts/symbols-test.py"
# D259: every secret that signs, uploads or publishes is an environment's, read in the workflows.
uv run --quiet --no-project --with pyyaml==6.0.3 python "$here/scripts/secrets-by-environment.py" "$here/../../.github/workflows"
# #2064: when each system's package is built, one rule for the four.
uv run --quiet --no-project --with pyyaml==6.0.3 python "$here/scripts/packages-started.py" "$here/../../.github/workflows"
python3 - "$here/kitokey.spec" "$here/deb/build.sh" "$here/deb/control.in" "$here/mac" <<'PY'
import gzip, json, os, plistlib, re, runpy, shlex, struct, subprocess, sys, tempfile, zipfile
spec = open(sys.argv[1], encoding="utf-8").read()
macros = {"%{_bindir}": "/usr/bin", "%{_datadir}": "/usr/share", "%{buildroot}": ""}
def expand(path):
    for macro, value in macros.items():
        path = path.replace(macro, value)
    return path
installed = {expand(m) for m in re.findall(r"^install -D\S* \S+ (\S+)$", spec, re.M)}
# Its conditions and the licence, shipped when built from source (D78), are not files it installs.
files = {expand(line.strip()) for line in spec.split("%files", 1)[1].splitlines()
         if line.strip() and not line.startswith(("%if", "%endif", "%license"))}
failed = 0
# What every package owes the authors of what it ships, by its name there (D102): windows/notices.py.
OWED = ["LICENSE.txt", "MPL-SOURCES.txt"] + [f"THIRD-PARTY-NOTICES-{program}.html" for program in
        ("kitokey", "kitokey-capture", "kitokey-transcription", "kitokey-summary", "kitokey-export", "kitokey-send")]
# kitokey-llm's (ADR-0020, D142): llama.cpp's licence and those of what it builds in, in every package.
OWED.append("THIRD-PARTY-NOTICES-kitokey-llm.txt")
# kitokey-voices' (D245), the crates and sherpa-onnx's libraries, which transcription's release leaves beside its own.
OWED.append("THIRD-PARTY-NOTICES-kitokey-voices.html")
# Windows' kitokey-llm, as windows/llm.py lays it in the artefacts: the server and the libraries it loads.
LLM_LAID = ("kitokey-llm.exe", "llama.dll", "vcruntime140.dll")
def pages(artefacts):
    """A fixture's pages, as each module's release leaves its own."""
    for module in ("shell", "capture", "transcription", "summary", "export", "send"):
        os.makedirs(os.path.join(artefacts, module), exist_ok=True)
        open(os.path.join(artefacts, module, "THIRD-PARTY-NOTICES.html"), "w").write(f"<p>{module}'s crates</p>")
    open(os.path.join(artefacts, "transcription", "THIRD-PARTY-NOTICES-kitokey-voices.html"), "w").write("<p>sherpa-onnx's libraries</p>")
    os.makedirs(os.path.join(artefacts, "llm"), exist_ok=True)
    open(os.path.join(artefacts, "llm", "THIRD-PARTY-NOTICES-kitokey-llm.txt"), "w").write("llama.cpp's licences")
    for name in LLM_LAID:
        open(os.path.join(artefacts, "llm", name), "wb").write(name.encode())
def check(what, held, got=""):
    global failed
    print(f"  {'ok  ' if held else 'FAIL'}  {what}" + ("" if held else f"\n        got: {got}"))
    failed |= not held
# No package misses a program the shell starts (D245): scripts/programs.py reads the names in the shell's built
# program, where the compiler lays one text against the next, and each package's own making calls it on what it lays.
PROGRAMS = os.path.join(os.path.dirname(sys.argv[1]), "scripts", "programs.py")
BESIDE = ("kitokey-capture", "kitokey-transcription", "kitokey-voices", "kitokey-summary", "kitokey-export", "kitokey-send", "kitokey-llm")
SHELL = b"\x7fELF\0" + b"\0".join(name.encode() for name in BESIDE) + b"listening\0kitokey-speech\0kitokey-llm-said\0kitokey-transcriCertificateEntry\0"
def named(system, shell, held, exe=""):
    """programs.py on a package's folder: whether it is refused, and what it says."""
    with tempfile.TemporaryDirectory() as folder:
        for name in held:
            open(os.path.join(folder, name + exe), "wb").write(b"")
        open(os.path.join(folder, "kitokey" + exe), "wb").write(shell)
        ran = subprocess.run([sys.executable, PROGRAMS, system, folder], capture_output=True, text=True)
        return ran.returncode, ran.stderr
for system, exe in (("linux", ""), ("windows", ".exe")):
    check(f"{system}: a package that holds each program its shell names is made, the Mac's kitokey-speech missing (D245)",
          named(system, SHELL, BESIDE, exe) == (0, ""), named(system, SHELL, BESIDE, exe))
    for absent in BESIDE:
        got = named(system, SHELL, [name for name in BESIDE if name != absent], exe)
        check(f"{system}: one without {absent} is refused, and it alone is named", got[0] == 1 and f"names {absent}" in got[1] and got[1].count("kitokey-") == 1, got)
got = named("macos", SHELL, BESIDE)
check("macos: kitokey-speech is asked for there", got[0] == 1 and "kitokey-speech" in got[1], got)
got = named("linux", SHELL + b"kitokey-absent\0", BESIDE)
check("a program no list names is refused, and it is named", got[0] == 1 and "kitokey-absent" in got[1] and "kitokey-voices" not in got[1], got)
got = named("linux", SHELL + b"kitokey-llm-tool\0", BESIDE)
check("one that only starts as another does is refused too", got[0] == 1 and "kitokey-llm-tool" in got[1], got)
# An option's text laid after a name begins with « -- », which no program's name holds: Fedora 45's build had this one (#1992).
GLUED = SHELL.replace(b"kitokey-summary\0", b"kitokey-summary--languagefault\0")
got = named("linux", GLUED, BESIDE)
check("a program's name with an option laid after it is that program (#1992)", got == (0, ""), got)
got = named("linux", GLUED, [name for name in BESIDE if name != "kitokey-summary"])
check("the package without that program is refused all the same (#1992)", got[0] == 1 and "names kitokey-summary" in got[1] and got[1].count("kitokey-") == 1, got)
for unknown in ("kitokey-absent", "kitokey-llm-tool"):
    got = named("linux", SHELL + unknown.encode() + b"--languagefault\0", BESIDE)
    check(f"{unknown}, no program of the package, is refused with an option laid after it too (#1992)", got[0] == 1 and f"names {unknown}" in got[1], got)
got = named("linux", SHELL + b"/build/kitokey-wt/src/main.rs\0C:\\a\\kitokey-wt\\src\\main.rs\0", BESIDE)
check("a folder in a path is no program", got == (0, ""), got)
# Launchpad builds in a folder it draws at random, /build/kitokey-<6 letters and digits>: 1.1.0's was this one (#1880).
DRAWN = b"/build/kitokey-kUG904/kitokey-1.1.0/vendor/tao-0.35.3/src/lib.rs\0"
got = named("linux", SHELL + DRAWN, BESIDE)
check("nor is the folder Launchpad draws at random to build in (#1880)", got == (0, ""), got)
got = named("linux", SHELL + DRAWN + b"kitokey-absent\0", BESIDE)
check("a program the package does not hold is still refused there, and it alone is named (#1880)",
      got[0] == 1 and "names kitokey-absent, " in got[1], got)
got = named("linux", SHELL + b"/build/kitokey-k.2_G/src/main.rs\0", BESIDE)
check("a folder's name may hold a dot or an underscore (#1880)", got == (0, ""), got)
got = named("linux", SHELL + b"//127.0.0.1/kitokey-absent\0", BESIDE)
check("a name after a slash, with none behind it, is no folder: refused (#1880)", got[0] == 1 and "names kitokey-absent, " in got[1], got)
got = named("linux", SHELL + b"kitokey-absent/said\0", BESIDE)
check("nor is a name before a slash, with none in front of it: refused (#1880)", got[0] == 1 and "names kitokey-absent, " in got[1], got)
# What main's builds alone hold: the address of the worker that signs downloads (KITOKEY_SIGNER_URL), here invented.
got = named("linux", SHELL + b"https://kitokey-signer.invented.workers.devlistening\0", BESIDE)
check("the signing worker's address, which main's builds alone hold, is no program", got == (0, ""), got)
got = named("linux", b"\x7fELF\0", BESIDE)
check("a shell that names none is refused: nothing was read", got[0] == 1, got)
check("what is installed is what %files lists", installed == files, installed ^ files)
for program in ("kitokey", "kitokey-capture", "kitokey-transcription", "kitokey-voices", "kitokey-summary", "kitokey-export", "kitokey-send"):
    check(f"{program} in /usr/bin, beside the others", f"/usr/bin/{program}" in files)
check("the desktop entry is named as the application's id", "/usr/share/applications/com.napkinstack.Kitokey.desktop" in files)
check("its icon, under the same name", "/usr/share/icons/hicolor/512x512/apps/com.napkinstack.Kitokey.png" in files)
check("nothing outside /usr: the user's meetings and settings are never the package's", all(f.startswith("/usr/") for f in files), files)
check("it is made for x86_64 alone: no sherpa-onnx is pinned for another processor of Linux (D245)", re.findall(r"^ExclusiveArch:\s+(.*)$", spec, re.M) == ["x86_64"])
check("its licence is the repository's, GPL-3.0", re.search(r"^License:\s+GPL-3\.0-only$", spec, re.M) is not None)
check("what it owes its third parties is in its licences' folder, from source or not (D102)",
      all(f"/usr/share/licenses/kitokey/{name}" in files for name in OWED), sorted(files))
check("pw-metadata required: capture runs it, no library names it", re.search(r"^Requires:\s+pipewire-utils$", spec, re.M) is not None)
check("the tray's library required: the shell opens it at run time, no link names it",
      re.search(r"^Requires:.*\blib(ayatana-)?appindicator-gtk3\b", spec, re.M) is not None)
pairs = re.findall(r"^install -D\S* %\{artefacts\}/\S+/(\S+) %\{buildroot\}%\{_bindir\}/(\S+)$", spec, re.M)
check("each program installs its own artefact", len(pairs) == 7 and all(a == b for a, b in pairs), pairs)
scriptlets = re.findall(r"^%(pre|post|preun|postun|pretrans|posttrans|trigger\w*)\b", spec, re.M)
check("no scriptlet: installing and removing touch nothing but the package's files", not scriptlets, scriptlets)
# The .deb (D27): made by deb/build.sh from the same artefacts — what it installs is judged on the
# package installed, by the e2e, against the spec's %files.
build = open(sys.argv[2], encoding="utf-8").read()
control = open(sys.argv[3], encoding="utf-8").read()
check("pw-metadata and the tray's library named in its dependencies: run and opened, never linked",
      re.search(r"pipewire-bin, libayatana-appindicator3-1 \| libappindicator3-1", build) is not None)
check("its control names the package, its version and its dependencies as computed",
      all(f"{field}: @" in control for field in ("Version", "Architecture", "Depends")) and "Package: kitokey" in control)
check("the .deb lays the same notices in its documentation's folder (D102)",
      all(re.search(rf'^install -Dm644 \S+ "\$root/usr/share/doc/kitokey/{re.escape(name)}"$', build, re.M) for name in OWED), build)
# Its copyright file (#1118): Debian Policy 12.5 — /usr/share/doc/kitokey/copyright, a plain file in UTF-8,
# saying where the sources are, the GPL referred to /usr/share/common-licenses —, in DEP-5 1.0's form.
# A minimised Ubuntu keeps it alone of that folder: it points to the notices beside it.
check("the .deb lays its copyright file, a plain file, in its documentation's folder (Debian Policy 12.5)",
      re.search(r'^install -Dm644 /deb/copyright "\$root/usr/share/doc/kitokey/copyright"$', build, re.M) is not None, build)
copyright_path = os.path.join(os.path.dirname(sys.argv[3]), "copyright")
try:
    copyright = open(copyright_path, encoding="utf-8").read()
except (OSError, UnicodeDecodeError) as error:
    copyright = ""
    print(f"        {copyright_path}: {error}")
stanzas = [dict(re.findall(r"^([A-Za-z-]+):[ \t]*(.*)$", stanza, re.M)) for stanza in copyright.strip().split("\n\n")] if copyright else [{}]
check("it is DEP-5 1.0: its Format line first, then a Files stanza with Copyright and License",
      copyright.startswith("Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/\n")
      and any(s.get("Files") == "*" and s.get("Copyright") and s.get("License") for s in stanzas[1:]), stanzas)
check("it says where the sources are: the repository",
      stanzas[0].get("Source") == "https://github.com/NapkinStack/kitokey", stanzas[0])
check("Kitokey's licence, the GPL-3.0 only, referred to /usr/share/common-licenses/GPL-3",
      any(s.get("Files") == "*" and s.get("License") == "GPL-3" for s in stanzas)
      and "/usr/share/common-licenses/GPL-3" in copyright, stanzas)
check("it names each notice laid beside it, which carries its third parties' licences",
      all(f"/usr/share/doc/kitokey/{name}" in copyright for name in OWED if name != "LICENSE.txt"), copyright)
# Its changelog (#1128): a native package's — its version carries no Debian revision —, so
# /usr/share/doc/kitokey/changelog.gz (Debian Policy 12.7), compressed with gzip -9n, an entry in 4.4's form.
check("the .deb lays its changelog, written by deb/changelog.sh, in its documentation's folder (Debian Policy 12.7)",
      re.search(r'^bash /deb/changelog\.sh "\$version" "\$\(\. /etc/os-release && echo "\$VERSION_CODENAME"\)" "\$root/usr/share/doc/kitokey/changelog\.gz"$', build, re.M) is not None, build)
maintainer = (re.search(r"^Maintainer: (.+)$", control, re.M) or [None, ""])[1]
with tempfile.TemporaryDirectory() as work:
    laid = os.path.join(work, "changelog.gz")
    # Under a strict umask, as a builder's may be: dpkg-deb keeps the mode it finds (Debian Policy 10.9: 0644).
    ran = subprocess.run(["bash", os.path.join(os.path.dirname(sys.argv[3]), "changelog.sh"), "1.2.3", "noble", laid],
                         capture_output=True, text=True, preexec_fn=lambda: os.umask(0o077))
    raw = open(laid, "rb").read() if os.path.exists(laid) else b""
    mode = oct(os.stat(laid).st_mode & 0o7777) if os.path.exists(laid) else None
    check("its changelog readable by all, written by its owner alone, whatever the builder's umask (Debian Policy 10.9)", mode == "0o644", mode)
    gzipped = len(raw) > 10 and raw[:2] == b"\x1f\x8b"
    check("compressed with gzip -9n: no name nor time in its header, the best compression",
          ran.returncode == 0 and gzipped and raw[3] & 0x08 == 0 and raw[4:8] == bytes(4) and raw[8] == 2, (ran.returncode, ran.stderr[-300:], raw[:10]))
    entry = gzip.decompress(raw).decode("utf-8") if gzipped else ""
    check("one entry in Debian Policy 4.4's form: package, version, distribution; a change; the control's maintainer, two spaces, an RFC 5322 date",
          maintainer != "" and re.fullmatch(r"kitokey \(1\.2\.3\) noble; urgency=medium\n\n  \* Kitokey 1\.2\.3\.\n\n -- " + re.escape(maintainer)
                   + r"  (Mon|Tue|Wed|Thu|Fri|Sat|Sun), \d\d (Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) \d{4} \d\d:\d\d:\d\d [+-]\d{4}\n", entry) is not None,
          (maintainer, entry))
# Its lintian overrides: kitokey-export's static crates, read by lintian as copies of freetype and libyaml,
# and nothing else — an override wider than this would hide a real copy tomorrow. The .deb and the PPA's lay them.
overrides_path = os.path.join(os.path.dirname(sys.argv[3]), "lintian-overrides")
overrides = open(overrides_path, encoding="utf-8").read() if os.path.exists(overrides_path) else ""
check("its lintian overrides name kitokey-export's two embedded-library alone, each with its reason",
      [l for l in overrides.splitlines() if l and not l.startswith("#")]
      == ["kitokey: embedded-library freetype [usr/bin/kitokey-export]", "kitokey: embedded-library libyaml [usr/bin/kitokey-export]"]
      and "skrifa" in overrides and "unsafe-libyaml" in overrides, overrides)
source_sh = open(os.path.join(os.path.dirname(sys.argv[1]), "ppa", "source.sh"), encoding="utf-8").read()
check("the .deb and the PPA's package lay them where lintian looks",
      re.search(r'^install -Dm644 /deb/lintian-overrides "\$root/usr/share/lintian/overrides/kitokey"$', build, re.M) is not None
      and "cp debian/modules/install/deb/lintian-overrides kitokey-$version/debian/kitokey.lintian-overrides" in source_sh
      and re.search(r"git -C \"\$root\" archive [^\n]* modules/install/deb/lintian-overrides ", source_sh) is not None, (build[-600:], source_sh[-600:]))
scripts = [f for f in os.listdir(os.path.dirname(sys.argv[3])) if f in ("preinst", "postinst", "prerm", "postrm", "triggers")]
check("no maintainer script: installing and removing touch nothing but the package's files", not scripts, scripts)
check("the graphics card's Vulkan driver recommended by both: the transcript is made there",
      re.search(r"^Recommends:\s+mesa-vulkan-drivers$", spec, re.M) is not None and "mesa-vulkan-drivers" in control)
check("Kitokey takes Wholeheard's place, and Summit's still: the rpm obsoletes and provides both, the .deb breaks and replaces both (D86, D28)",
      re.search(r"^Obsoletes:\s+wholeheard < 0\.3\.0$", spec, re.M) is not None
      and re.search(r"^Provides:\s+wholeheard = %\{version\}-%\{release\}$", spec, re.M) is not None
      and re.search(r"^Obsoletes:\s+summit < 0\.2\.0$", spec, re.M) is not None
      and re.search(r"^Breaks: summit \(<< 0\.2\.0\), wholeheard \(<< 0\.3\.0\)$", control, re.M) is not None
      and re.search(r"^Replaces: summit \(<< 0\.2\.0\), wholeheard \(<< 0\.3\.0\)$", control, re.M) is not None)
# kitokey-llm (ADR-0020, D142): llama.cpp's llama-server at the tag llm/PIN names, built from its
# source — its sum checked first — in each package, its notices beside the others'.
llm = os.path.join(os.path.dirname(sys.argv[1]), "llm")
def text(path):
    try:
        return open(path, encoding="utf-8").read()
    except OSError as error:
        print(f"        {path}: {error}")
        return ""
pin = dict(re.findall(r"^(\w+)=(\S+)$", text(os.path.join(llm, "PIN")), re.M))
check("llm/PIN names llama.cpp's tag and the sum of its source",
      re.fullmatch(r"b\d+", pin.get("tag", "")) is not None and re.fullmatch(r"[0-9a-f]{64}", pin.get("source_sha256", "")) is not None, pin)
LLM_OWED = "THIRD-PARTY-NOTICES-kitokey-llm.txt"
check("kitokey-llm in /usr/bin, its notices in the licences' folder (D102)",
      {"/usr/bin/kitokey-llm", f"/usr/share/licenses/kitokey/{LLM_OWED}"} <= files, sorted(files))
check("built from llama.cpp's source in the source package: Source1, the tag srpm.sh writes, through llm/build.sh",
      re.search(r"^Source1:\s+llama\.cpp-%\{llm_tag\}\.tar\.gz$", spec, re.M) is not None
      and re.search(r"^bash modules/install/llm/build\.sh %\{SOURCE1\} %\{llm\}$", spec, re.M) is not None
      and re.search(r"^BuildRequires:.*\bspirv-headers-devel\b", spec, re.M) is not None, spec)
srpm = text(os.path.join(os.path.dirname(sys.argv[1]), "copr", "srpm.sh"))
check("srpm.sh fetches that source through llm/fetch.sh and writes its tag in the spec",
      "llm/fetch.sh" in srpm and "%global llm_tag" in srpm and "modules/install/llm" in srpm, srpm)
check("the .deb lays kitokey-llm and its notices",
      re.search(r'^install -Dm755 /artefacts/llm/kitokey-llm "\$root/usr/bin/kitokey-llm"$', build, re.M) is not None
      and re.search(rf'^install -Dm644 /artefacts/llm/{re.escape(LLM_OWED)} "\$root/usr/share/doc/kitokey/{re.escape(LLM_OWED)}"$', build, re.M) is not None, build)
recipe = text(os.path.join(llm, "build.sh"))
flags = ("-DGGML_VULKAN=ON", "-DBUILD_SHARED_LIBS=OFF", "-DGGML_NATIVE=OFF", "-DLLAMA_CURL=OFF", "-DLLAMA_OPENSSL=OFF", '-DLLAMA_BUILD_NUMBER="${tag#b}"')
check("llm/build.sh builds llama-server alone, static, Vulkan, no HTTPS (127.0.0.1 only), saying its tag",
      all(flag in recipe for flag in flags) and "--target llama-server" in recipe, recipe)
with tempfile.TemporaryDirectory() as work:
    forged = os.path.join(work, "llama.cpp.tar.gz")
    open(forged, "wb").write(b"not llama.cpp")
    ran = subprocess.run(["bash", os.path.join(llm, "build.sh"), forged, os.path.join(work, "out")], capture_output=True, text=True)
    check("a source whose sum is not llm/PIN's is refused before anything is built, and said",
          ran.returncode == 2 and "sum" in ran.stderr and not os.path.exists(os.path.join(work, "out")), (ran.returncode, ran.stderr[-300:]))
# What kitokey-llm owes opens with llama.cpp under MIT, then its own LICENSE, before any library's
# (#1451: A7 on #1445 removed that lead and this file stayed green). llm/notices.sh, run on a stand-in source.
with tempfile.TemporaryDirectory() as work:
    source = os.path.join(work, "source")
    for path, body in {"LICENSE": "MIT License\n\nCopyright (c) 2023-2026 The ggml authors\n", "licenses/LICENSE-linenoise": "linenoise\n",
                       "vendor/cpp-httplib/LICENSE": "httplib\n", "vendor/hash/sha256/LICENSE": "sha256\n",
                       "vendor/stb/stb_image.h": "This software is available under 2 licenses\n",
                       "vendor/miniaudio/miniaudio.h": "ALTERNATIVE 1 - Public Domain\n"}.items():
        os.makedirs(os.path.dirname(os.path.join(source, path)), exist_ok=True)
        open(os.path.join(source, path), "w", encoding="utf-8").write(body)
    ran = subprocess.run(["bash", os.path.join(llm, "notices.sh"), source, os.path.join(work, "out")], capture_output=True, text=True)
    owed = text(os.path.join(work, "out", LLM_OWED)) if ran.returncode == 0 else ""
    parts = owed.split("\n==== ")
    check("kitokey-llm's notices open with llama.cpp under the MIT licence, then its LICENSE, before any library's (#1451)",
          "llama.cpp" in parts[0].split("\n", 1)[0] and "under the MIT licence" in parts[0].split("\n", 1)[0]
          and len(parts) > 1 and parts[1].startswith("LICENSE\n\nMIT License\n"), (ran.returncode, ran.stderr[-300:], owed[:400]))
# One dist, several releases: a kitokey-llm built for another system is built again, never packed
# (#1445: Fedora's, glibc 2.43, in Ubuntu's .deb), as one that does not say its system; one built
# for this system, or the e2e's stand-in, is kept. podman and curl are stand-ins: a fetch is the build starting, refused on its sum.
def release(built_for):
    with tempfile.TemporaryDirectory() as work:
        bin_ = os.path.join(work, "bin")
        os.makedirs(bin_)
        log = os.path.join(work, "podman.log")
        open(os.path.join(bin_, "podman"), "w").write(f'#!/bin/sh\necho "$*" >> {log}\n')
        open(os.path.join(bin_, "curl"), "w").write('#!/bin/sh\nfor a; do [ "$o" = -o ] && echo junk > "$a"; o=$a; done\n')
        for stub in ("podman", "curl"):
            os.chmod(os.path.join(bin_, stub), 0o755)
        artefacts = os.path.join(work, "artefacts")
        os.makedirs(os.path.join(artefacts, "shell"))
        os.makedirs(os.path.join(artefacts, "install"))
        open(os.path.join(artefacts, "shell", "VERSION"), "w").write("1.0.0\n")
        os.makedirs(os.path.join(artefacts, "llm"))
        open(os.path.join(artefacts, "llm", "kitokey-llm"), "w").write("#!/bin/sh\n")
        os.chmod(os.path.join(artefacts, "llm", "kitokey-llm"), 0o755)
        open(os.path.join(artefacts, "llm", LLM_OWED), "w").write("notices\n")
        if built_for:
            open(os.path.join(artefacts, "llm", "built-for"), "w").write(built_for + "\n")
        env = dict(os.environ, PATH=bin_ + os.pathsep + os.environ["PATH"], KITOKEY_TARGET="ubuntu-24.04",
                   NSTACK_DIST=os.path.join(artefacts, "install"))
        ran = subprocess.run(["bash", os.path.join(os.path.dirname(sys.argv[1]), "scripts", "release.sh")],
                             capture_output=True, text=True, env=env)
        return "llm/PIN" in ran.stderr, (open(log).read() if os.path.exists(log) else ""), ran.stderr[-300:]
for built_for, what in (("fedora-44", "a kitokey-llm built for fedora-44"), ("", "a kitokey-llm that does not say its system")):
    fetched, ran_podman, said = release(built_for)
    check(f"{what} is built again for ubuntu-24.04, never packed in its .deb",
          fetched and "/deb/build.sh" not in ran_podman, (ran_podman, said))
for built_for, what in (("ubuntu-24.04", "one built for ubuntu-24.04"), ("stand-in", "the e2e's stand-in")):
    fetched, ran_podman, said = release(built_for)
    check(f"{what} is packed as it is, nothing built",
          not fetched and "/deb/build.sh" in ran_podman and "/recipe" not in ran_podman, (ran_podman, said))
# The Mac's app (D38): made on a Mac by mac/build.sh; its Info.plist and French strings written
# here by the same mac/info.py, and read.
mac = sys.argv[4]
macbuild = open(os.path.join(mac, "build.sh"), encoding="utf-8").read()
for program in ("shell/kitokey", "capture/kitokey-capture", "transcription/kitokey-transcription", "transcription/kitokey-voices", "summary/kitokey-summary",
                "export/kitokey-export",
                "send/kitokey-send",
                # Apple's SpeechAnalyzer, through transcription's Swift program (D42, ADR-0012).
                "transcription/kitokey-speech",
                # llama.cpp's server, built on the Mac by scripts/release.sh (ADR-0020, D142).
                "llm/kitokey-llm"):
    check(f"{program.split('/')[1]} in Contents/MacOS, beside the others", program in macbuild)
# kitokey-llm on the Mac (D142): built from the same source on the Mac, with Metal, the Apple chip's
# graphics; no OpenMP, whose library a Mac does not have; the shaders built into the program.
release = open(os.path.join(os.path.dirname(mac), "scripts", "release.sh"), encoding="utf-8").read()
on_mac = release.split("  macos-arm64)", 1)[-1].split(";;", 1)[0]
check("on the Mac, release.sh builds kitokey-llm from llm/PIN's source before the app, unless it is there",
      "build_llm_here" in on_mac and on_mac.index("build_llm_here") < on_mac.index("mac/build.sh"), on_mac)
recipe = open(os.path.join(os.path.dirname(mac), "llm", "build.sh"), encoding="utf-8").read()
check("llm/build.sh on a Mac: Metal, its shaders embedded, no Vulkan, no OpenMP",
      all(flag in recipe for flag in ("-DGGML_METAL=ON", "-DGGML_METAL_EMBED_LIBRARY=ON", "-DGGML_VULKAN=OFF", "-DGGML_OPENMP=OFF"))
      and "Darwin" in recipe and "nproc" not in recipe, recipe)
check("the Mac's app lays the same notices in its resources, before its seal (D102)",
      all(re.search(rf'^install -m644 \S+ "\$app/Contents/Resources/{re.escape(name)}"$', macbuild, re.M) for name in OWED)
      and all(macbuild.index(f'"$app/Contents/Resources/{name}"') < macbuild.find('codesign --force --sign - --entitlements "$here/Kitokey.entitlements" "$app"') for name in OWED))
each = 'codesign --force --sign - --entitlements "$here/helpers.entitlements" "$program"'
bundle = 'codesign --force --sign - --entitlements "$here/Kitokey.entitlements" "$app"'
check("signed ad hoc, each program then the bundle, last of all: its seal covers what is in it",
      each in macbuild and bundle in macbuild and macbuild.index(each) < macbuild.index(bundle)
      and all(macbuild.index(step) < macbuild.index(bundle) for step in ("info.py", "iconutil")), macbuild)
# The Mac App Store's sandbox (D134, App Review 2.4.5 i): the app's entitlements and its helpers', each key
# with its reason in an XML comment just before it, nothing true that is not named here.
def entitled(name):
    path = os.path.join(mac, name)
    try:
        text = open(path, encoding="utf-8").read()
        held = plistlib.loads(text.encode())
    except (OSError, ValueError) as error:
        return {}, [f"{name}: {error}"]
    unsaid = [key for key in held if not re.search(r"<!--[^>]*\w[^>]*-->\s*<key>" + re.escape(key) + "</key>", text)]
    return held, unsaid
SANDBOX = "com.apple.security.app-sandbox"
app_held, app_unsaid = entitled("Kitokey.entitlements")
check("the app is sandboxed with the microphone, the network as a client, the folders chosen and their bookmarks, and each key's reason beside it (D134 c1)",
      app_held == {SANDBOX: True, "com.apple.security.device.audio-input": True, "com.apple.security.network.client": True,
                   "com.apple.security.network.server": True, "com.apple.security.files.user-selected.read-write": True,
                   "com.apple.security.files.bookmarks.app-scope": True}
      and not app_unsaid, [app_held, app_unsaid])
helpers_held, helpers_unsaid = entitled("helpers.entitlements")
check("its helper programs inherit the app's sandbox and ask for nothing more, with their reasons (D134 c1)",
      helpers_held == {SANDBOX: True, "com.apple.security.inherit": True} and not helpers_unsaid, [helpers_held, helpers_unsaid])
# The Mac App Store's build (D134 c3): the distribution profile in the repository, the app's entitlements plus the
# two it authorises, written by store.py; store.sh signs each program, then the bundle, then packages it.
def profiled(path):
    """A provisioning profile's property list: CMS-signed, its content carried whole inside."""
    raw = open(path, "rb").read()
    return plistlib.loads(raw[raw.index(b"<?xml"):raw.index(b"</plist>") + len(b"</plist>")])
try:
    profile = profiled(os.path.join(mac, "embedded.provisionprofile"))
except (OSError, ValueError) as error:
    profile = {"error": str(error)}
team = (profile.get("TeamIdentifier") or [""])[0]
check("the Mac App Store's provisioning profile is the repository's, for Kitokey's id, on macOS, for no device (D134 c3)",
      profile.get("Entitlements", {}).get("com.apple.application-identifier") == f"{team}.com.napkinstack.Kitokey"
      and profile.get("Platform") == ["OSX"] and "ProvisionedDevices" not in profile and len(team) == 10,
      {key: profile.get(key) for key in ("Entitlements", "Platform", "TeamIdentifier", "error")})
with tempfile.TemporaryDirectory() as work:
    def stored(fixture):
        with open(os.path.join(work, "profile.plist"), "wb") as out:
            plistlib.dump(fixture, out)
        return subprocess.run([sys.executable, os.path.join(mac, "store.py"), os.path.join(mac, "Kitokey.entitlements"),
                               os.path.join(work, "profile.plist"), "com.napkinstack.Kitokey"], capture_output=True)
    granted = {"com.apple.application-identifier": "ABCDE12345.com.napkinstack.Kitokey",
               "com.apple.developer.team-identifier": "ABCDE12345", "keychain-access-groups": ["ABCDE12345.*"]}
    done = stored({"Entitlements": granted})
    written = plistlib.loads(done.stdout) if done.returncode == 0 else done.stderr
    check("store.py: the app's entitlements, plus its application and team identifiers as the profile grants them",
          written == {**app_held, "com.apple.application-identifier": "ABCDE12345.com.napkinstack.Kitokey",
                      "com.apple.developer.team-identifier": "ABCDE12345"}, written)
    other = stored({"Entitlements": {**granted, "com.apple.application-identifier": "ABCDE12345.com.example.Other"}})
    check("store.py refuses a profile made for another app", other.returncode != 0 and other.stdout == b"", other)
try:
    apple_id = open(os.path.join(mac, "apple-id"), encoding="utf-8").read().strip()
except OSError as error:
    apple_id = str(error)
check("the app's Apple ID, which the upload names, is the repository's: digits, or empty until it is known",
      apple_id == "" or apple_id.isdigit(), apple_id)
try:
    store = open(os.path.join(mac, "store.sh"), encoding="utf-8").read()
except OSError:
    store = ""
steps = ('plutil -replace CFBundleVersion -string "$build"', 'cp "$here/embedded.provisionprofile" "$app/Contents/embedded.provisionprofile"',
         'codesign --force --sign "$identity" -i "com.napkinstack.Kitokey.${program##*/}" --entitlements "$here/helpers.entitlements" "$program"',
         'codesign --force --sign "$identity" --entitlements "$work/Kitokey.entitlements" "$app"', "productbuild ")
check("store.sh: the build number, the profile inside, each program signed then the bundle, then the package (D134 c3)",
      all(step in store for step in steps) and [store.index(step) for step in steps] == sorted(store.index(step) for step in steps)
      and '--component "$app" /Applications' in store and '${installer:+--sign "$installer"}' in store, store)
# TestFlight (D140 c1): testflight.py, against an App Store Connect played here — the build processed, then offered to
# the internal groups that do not already take every build; never to an external one, never a build Apple refused.
import base64, http.server, threading, time
def testflight(states, encryption=False, errors=(), backoff="0"):
    seen = {"posted": [], "tokens": [], "asked": 0, "calls": 0}
    class Connect(http.server.BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass
        def answer(self, code, body=None):
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            if code == 429:
                self.send_header("Retry-After", "1")
            self.end_headers()
            if body is not None:
                self.wfile.write(json.dumps(body).encode())
        def do_GET(self):
            seen["tokens"].append(self.headers.get("Authorization", ""))
            seen["calls"] += 1
            if seen["calls"] <= len(errors):
                self.answer(errors[seen["calls"] - 1], {"errors": [{"status": str(errors[seen["calls"] - 1])}]})
            elif self.path.startswith("/v1/builds?") and "filter%5Bapp%5D=6848149285" in self.path and "filter%5Bversion%5D=659" in self.path:
                state = states[min(seen["asked"], len(states) - 1)]
                seen["asked"] += 1
                self.answer(200, {"data": [{"type": "builds", "id": "b-659", "attributes": {
                    "version": "659", "processingState": state, "usesNonExemptEncryption": encryption}}]})
            elif self.path.startswith("/v1/apps/6848149285/betaGroups"):
                self.answer(200, {"data": [
                    {"type": "betaGroups", "id": "g-team", "attributes": {"name": "Team", "isInternalGroup": True, "hasAccessToAllBuilds": False}},
                    {"type": "betaGroups", "id": "g-all", "attributes": {"name": "All", "isInternalGroup": True, "hasAccessToAllBuilds": True}},
                    {"type": "betaGroups", "id": "g-out", "attributes": {"name": "Public", "isInternalGroup": False, "hasAccessToAllBuilds": False}}]})
            else:
                self.answer(404, {"errors": [{"status": "404"}]})
        def do_POST(self):
            seen["tokens"].append(self.headers.get("Authorization", ""))
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            seen["posted"].append((self.path, body))
            self.answer(204)
    server = http.server.HTTPServer(("127.0.0.1", 0), Connect)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory() as keys:
        key = os.path.join(keys, "AuthKey.p8")
        subprocess.run(f"openssl ecparam -name prime256v1 -genkey -noout | openssl pkcs8 -topk8 -nocrypt -out {key}",
                       shell=True, check=True)
        env = {**os.environ, "ASC_API": f"http://127.0.0.1:{server.server_port}", "ASC_EVERY": "0", "ASC_ISSUER": "issuer-1",
               "ASC_KEY_ID": "KEY1234567", "ASC_KEY": open(key).read(), "ASC_BACKOFF": backoff}
        took = time.monotonic()
        done = subprocess.run([sys.executable, os.path.join(mac, "testflight.py"), "6848149285", "659"],
                              capture_output=True, text=True, env=env, timeout=60)
        seen["took"] = time.monotonic() - took
        subprocess.run(f"openssl pkey -in {key} -pubout -out {key}.pub", shell=True, check=True)
        signed = False
        if seen["tokens"] and seen["tokens"][0].startswith("Bearer "):
            head, claims, signature = seen["tokens"][0][7:].split(".")
            raw = base64.urlsafe_b64decode(signature + "==")
            def integer(half):
                half = half.lstrip(b"\0")
                half = b"\0" + half if half[0] & 0x80 else half
                return b"\x02" + bytes([len(half)]) + half
            body = integer(raw[:32]) + integer(raw[32:])
            with open(os.path.join(keys, "sig"), "wb") as out:
                out.write(b"\x30" + bytes([len(body)]) + body)
            with open(os.path.join(keys, "signed"), "w") as out:
                out.write(f"{head}.{claims}")
            verified = subprocess.run(["openssl", "dgst", "-sha256", "-verify", f"{key}.pub", "-signature",
                                       os.path.join(keys, "sig"), os.path.join(keys, "signed")], capture_output=True)
            decoded = [json.loads(base64.urlsafe_b64decode(part + "==")) for part in (head, claims)]
            signed = (verified.returncode == 0 and decoded[0] == {"alg": "ES256", "kid": "KEY1234567", "typ": "JWT"}
                      and decoded[1]["iss"] == "issuer-1" and decoded[1]["aud"] == "appstoreconnect-v1"
                      and 0 < decoded[1]["exp"] - decoded[1]["iat"] <= 1200)
    server.shutdown()
    return done, seen, signed
done, seen, signed = testflight(["PROCESSING", "PROCESSING", "VALID"])
check("testflight.py: a token App Store Connect takes — ES256, the key's id, the issuer, 20 minutes at most (D140 c1)",
      signed, seen["tokens"][:1])
check("it waits for the build's processing, then offers it to the internal group that does not take every build, only",
      done.returncode == 0 and seen["asked"] == 3
      and seen["posted"] == [("/v1/betaGroups/g-team/relationships/builds", {"data": [{"type": "builds", "id": "b-659"}]})]
      and done.stdout.strip().splitlines()[-1] == "offered to: Team, All", [done, seen])
done, seen, _ = testflight(["PROCESSING", "INVALID"])
check("a build App Store Connect refused is offered to no one, and the run says so",
      done.returncode != 0 and not seen["posted"] and "INVALID" in done.stderr, [done, seen])
done, seen, _ = testflight(["VALID"], errors=(503, 503), backoff="0.01")
check("App Store Connect answering 503 twice: asked again, three times at most, each wait twice the last, then the build offered",
      done.returncode == 0 and seen["calls"] == 4 and len(seen["posted"]) == 1
      and "503, asked again in 0.01 s" in done.stdout and "503, asked again in 0.02 s" in done.stdout, [done, seen])
done, seen, _ = testflight(["VALID"], errors=(429,), backoff="0.01")
check("App Store Connect answering 429: asked again after its Retry-After, then the build offered",
      done.returncode == 0 and seen["calls"] == 3 and len(seen["posted"]) == 1
      and "429, asked again in 1 s" in done.stdout and seen["took"] >= 1, [done, seen])
done, seen, _ = testflight(["VALID"], errors=(503, 503, 503))
check("a third 503 fails the run, asked no more", done.returncode != 0 and seen["calls"] == 3 and not seen["posted"] and "503" in done.stderr,
      [done, seen])
done, seen, _ = testflight(["VALID"], errors=(401,))
check("a 401 is not asked again: the run fails at once", done.returncode != 0 and seen["calls"] == 1 and not seen["posted"],
      [done, seen])
# A build uploaded, then failed by a check after it, is offered to no one: the run's summary says which (D140 c1).
workflow_path = os.path.join(os.path.dirname(os.path.dirname(mac)), "..", ".github", "workflows", "macos-app.yml")
workflow = open(workflow_path, encoding="utf-8").read()
outcomes = {"store": "success", "whisper": "success", "changed": "success", "metal": "failure", "kept": "skipped"}
said = subprocess.run([sys.executable, os.path.join(mac, "skipped.py"), workflow_path], capture_output=True, text=True,
                      env={**os.environ, "STEPS": json.dumps({step: {"outcome": o} for step, o in outcomes.items()})})
check("a check failed after the upload: « TestFlight skipped: <its name> failed » (D140 c1)",
      said.returncode == 0 and said.stdout.strip()
      == "TestFlight skipped: Whisper on Metal against the processor, words wrong and their times failed.", said)
app = workflow.split("\n  app:\n", 1)[-1].split("\n  testflight:\n", 1)[0]
after = app.split("        id: store\n", 1)[-1].split("\n      - name: ")[1:]
check("every step after the upload has its id, and the last says, on a failure after an upload, why TestFlight is skipped",
      after and all("\n        id: " in step for step in after[:-1])
      and "if: failure() && steps.store.outputs.uploaded == 'true'" in after[-1] and "STEPS: ${{ toJSON(steps) }}" in after[-1]
      and "mac/skipped.py .github/workflows/macos-app.yml >>\"$GITHUB_STEP_SUMMARY\"" in after[-1], after[-1:])
held = app.split("        id: store\n", 1)[-1].split("\n      - name: ")[0]
signed = next((step for step in app.split("\n      - name: ") if "bash modules/install/mac/signs.sh" in step), "")
check("both identities sign before anything is built, their secrets read on main alone (D140)",
      signed and app.index(signed) < app.index(" nstack release\n")
      and all(re.search(rf"{name}: >-\n +\${{{{ github.ref == 'refs/heads/main' && github.event_name != 'schedule'\n +&& secrets\.", signed) for name in
              ("APP_CERT", "APP_CERT_PASSWORD", "APP_IDENTITY", "PKG_CERT", "PKG_CERT_PASSWORD", "PKG_IDENTITY")), signed)
check("the Store's step takes its keychain as that check does, through mac/keychain.sh (D140)",
      'bash modules/install/mac/keychain.sh "$keychain" "$profile"' in held and "security " not in held, held)
# The Mac App Store's listing (D140 c2): docs/store/mac-listing.md, its fields within App Store Connect's limits in
# English and in French, its notes for App Review on 2.4.5 (iv) and 4.2.3 (i), D137's four views at a Mac's size.
docs = os.path.join(os.path.dirname(os.path.dirname(mac)), "..", "docs", "store")
try:
    listing = open(os.path.join(docs, "mac-listing.md"), encoding="utf-8").read()
except OSError:
    listing = ""
LIMITS = {"Name": 30, "Subtitle": 30, "Promotional text": 170, "Description": 4000, "Keywords": 100}
def fields(language):
    part = listing.split(f"\n## {language}\n", 1)[-1].split("\n## ", 1)[0] if f"\n## {language}\n" in listing else ""
    found = dict(re.findall(r"^\*\*([^*]+)\.\*\* ?(.*?)(?=^\*\*[^*]+\.\*\*|\Z)", part, re.M | re.S))
    return {name: text.strip() for name, text in found.items()}
for language in ("English", "Français"):
    said = fields(language)
    check(f"the Mac listing in {language}: its name, subtitle, promotional text, description and keywords, within App Store Connect's limits",
          set(said) >= set(LIMITS) and all(0 < len(said[name].encode()) <= most for name, most in LIMITS.items()),
          {name: len(text.encode()) for name, text in said.items()})
notes = listing.split("\n## Notes for App Review\n", 1)[-1].split("\n## ", 1)[0] if "\n## Notes for App Review\n" in listing else ""
check("its notes for App Review say why the models come after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i)",
      0 < len(notes.encode()) <= 4000 and all(word in notes for word in ("2.4.5 (iv)", "4.2.3 (i)", "Ollama", "model")), notes[:300])
def size(path):
    with open(path, "rb") as image:
        head = image.read(24)
    return int.from_bytes(head[16:20], "big"), int.from_bytes(head[20:24], "big")
VIEWS = ["1-meeting.png", "2-recording.png", "3-list.png", "4-settings.png"]
named = re.findall(r"`shots/mac/(en|fr)/([\w-]+\.png)`", listing)
shots = {(language, name): os.path.join(docs, "shots", "mac", language, name) for language, name in named}
check("its screenshots: D137's four views in each language, in their order, 2880 × 1800 as App Store Connect asks for the Mac",
      named == [(language, view) for language in ("en", "fr") for view in VIEWS]
      and all(os.path.exists(path) and size(path) == (2880, 1800) for path in shots.values()),
      {key: size(path) if os.path.exists(path) else "missing" for key, path in shots.items()} or named)
# D258 c2: every shot the listings name is there at its store's size, in both languages, its words beside it, and none
# the listings do not name is left there.
try:
    microsoft = open(os.path.join(docs, "listing.md"), encoding="utf-8").read()
except OSError:
    microsoft = ""
told = re.findall(r"^\| \d \| `([\w-]+\.png)` \|", microsoft, re.M)
SIZES = {"": (1920, 1080), "mac": (2880, 1800)}
wanted = {os.path.join(store, language, name): most for store, most in SIZES.items() for language in ("en", "fr") for name in VIEWS}
def laid(path):
    whole = os.path.join(docs, "shots", path)
    return size(whole) if os.path.exists(whole) else "missing"
found = {path: laid(path) for path in wanted}
check("the Microsoft Store's listing names D137's four views in their order, and each listing's shots are at its store's size, in both languages (D258 c2)",
      told == VIEWS and found == wanted, [told, {path: got for path, got in found.items() if got != wanted[path]}])
folder = os.path.join(docs, "shots")
held = {os.path.relpath(os.path.join(at, name), folder) for at, _, names in os.walk(folder) for name in names}
expected = set(wanted) | {path[:-4] + ".txt" for path in wanted}
check("each shot has its words beside it, and docs/store/shots holds nothing else (D258 c2)", held == expected, sorted(held ^ expected))
# D258 c3: the old sentences of D247's table (docs/project/drawings/D247-a-meeting-read-again/sentences.md), as the shots
# and the Mac's requests would say them: false once a technical report is sent. Read whatever the case, the spaces and the apostrophe.
OLD = ["rien ne quitte cet ordinateur", "rien ne quitte votre", "nothing leaves this computer", "nothing leaves your", "it stays on your mac",
       "tout reste sur cet ordinateur", "everything stays on this computer", "rien n'est envoyé", "nothing is sent",
       "sur cet ordinateur, rien ne part", "on this computer, nothing leaves", "rien ne part jamais tout seul", "nothing ever leaves on its own"]
def old(text):
    flat = " ".join(text.replace("\u2019", "'").lower().split())
    return [sentence for sentence in OLD if sentence in flat]
said = {}
for path in sorted(held):
    if path.endswith(".txt"):
        with open(os.path.join(folder, path), encoding="utf-8") as words:
            said[path] = old(words.read())
check("the shots, read in both languages, say none of the old sentences of D247's table (D258 c3)",
      len(said) == len(wanted) and not any(said.values()), {path: sentences for path, sentences in said.items() if sentences})
with open(os.path.join(mac, "words.json"), encoding="utf-8") as words:
    asked = json.load(words)
STAYS = {"en": "The sound stays on your Mac unless you choose an online service.",
         "fr": "Le son reste sur votre Mac, sauf si vous choisissez un service en ligne."}
check("the Mac's requests for the microphone and the sound end on D247's new sentence, in both languages, and say none of the old ones (D258 c3)",
      set(asked) == set(STAYS) and all(len(requests) == 2 and all(one.endswith(" " + STAYS[language]) and not old(one) for one in requests.values())
                                       for language, requests in asked.items()), asked)
# D293 c2: a confidential meeting's summary and dates do leave, once confirmed again (PDR-0007, amended): no page says never.
NEVER = ["confidential never leaves", "confidential meeting stays on", "never for a confidential meeting",
         "confidentielle ne part jamais", "confidentielle reste sur", "jamais pour une réunion confidentielle"]
promised = {}
for page_told in ("listing.md", "mac-listing.md", "../privacy.md"):
    with open(os.path.join(docs, page_told), encoding="utf-8") as words:
        page_flat = " ".join(words.read().lower().split())
    promised[page_told] = [sentence for sentence in NEVER if sentence in page_flat]
check("neither the listings nor privacy.md say that a confidential meeting never leaves: it does, once confirmed again (D293 c2)",
      not any(promised.values()), promised)
# D293 c1: every field a store asks before a first sale has its value in docs/store/, or who owes it and where it is typed.
ASKED = {
    "listing.md": ("Partner Center — the submission's other fields", {
        "Listing languages", "Category", "Privacy policy", "Website", "Support contact", "System requirements", "Copyright",
        "Licence terms", "Age rating (IARC)", "Free trial", "Price", "Countries", "Release date", "Visibility", "Release notes",
        "Seller details", "Payout and tax profiles"}),
    "mac-listing.md": ("App Store Connect — the submission's other fields", {
        "Listing languages", "Category", "Privacy policy", "Privacy answers", "Support address", "Marketing address", "Age rating",
        "Copyright", "Licence terms", "Content rights", "Purchase: the trial", "Purchase: the unlock", "Purchases' review picture",
        "Price", "Countries", "Release date", "Release notes", "App Review contact", "Seller details", "Agreement, tax and bank"}),
}
DEBT = re.compile(r"Owed by [^,|]+, typed in [^,|]+")
def unanswered(text, section, asked):
    part = text.split(f"\n## {section}\n", 1)[-1].split("\n## ", 1)[0] if f"\n## {section}\n" in text else ""
    rows = [[cell.strip() for cell in line.strip("|").split("|")] for line in part.splitlines() if line.startswith("|")]
    values = {row[0]: row[1] for row in rows if len(row) == 3 and row[0] != "Field" and not re.fullmatch(r":?-+:?", row[0])}
    return sorted({f"no row: {name}" for name in asked - set(values)}
                  | {f"neither a value nor who owes it and where it is typed: {name}" for name, value in values.items()
                     if not value or re.match(r"(owed|none|tbd|to do|to be|unknown|\?|-|—)", value, re.I) and not DEBT.match(value)})
for name, (section, required) in ASKED.items():
    missing = unanswered({"listing.md": microsoft, "mac-listing.md": listing}[name], section, required)
    check(f"docs/store/{name}: each field its store asks before a first sale has a value, or who owes it and where it is typed (D293 c1)",
          not missing, missing)
# PDR-0014, decision 6: what each store receives says that the error reports leave by default, from the version that sends them,
# who handles them and for how long: in the notes themselves, not in the table above them.
with open(os.path.join(os.path.dirname(mac), "windows", "certification.md"), encoding="utf-8") as words:
    certified = words.read()
received = {"listing.md": "\n".join(line[1:] for line in microsoft.splitlines() if line.startswith(">")),
            "mac-listing.md": listing.partition("\n## Notes for App Review\n")[2], "certification.md": certified}
SENT = ("from 1.3.0, kitokey sends a short technical report by default when something goes wrong",
        "it goes through our server to bugsink, in europe, which deletes it after 60 days", "it is turned off in settings, « privacy »")
unsaid = {name: [one for one in SENT if one not in " ".join(text.lower().split())] for name, text in received.items()}
check("each store is told that Kitokey sends technical error reports by default from 1.3.0, who handles them, for how long, and how to turn them off (PDR-0014)",
      not any(unsaid.values()), unsaid)
KIND = r"(?:(?:any|an|us|technical|error) )*reports?\b"
denied = {name: re.findall(rf"(?:never sends?|sends? no|(?:does|do|will) not send|sends? us no) {KIND}", " ".join(text.lower().split()))
          for name, text in {"listing.md": microsoft, "mac-listing.md": listing, "certification.md": certified}.items()}
check("no page of the stores says that Kitokey sends no error report (PDR-0014)", not any(denied.values()), denied)
answers = next((line for line in listing.splitlines() if line.startswith("| Privacy answers |")), "")
wanted = ("Crash Data", "Other Diagnostic Data", "App Functionality", "Not linked to the user", "Not used for tracking")
check("the Mac's privacy answers declare the diagnostics, not linked to the person and without tracking (PDR-0014)",
      all(word in answers for word in wanted) and "not collected" not in answers, answers[:300])
# The same said in the app, where Apple reads it: only these keys and values, for it refuses a manifest that holds another.
try:
    with open(os.path.join(mac, "PrivacyInfo.xcprivacy"), "rb") as manifest:
        declared = plistlib.load(manifest)
except (OSError, ValueError) as error:
    declared = error
check("the Mac's privacy manifest declares those two diagnostics and nothing else (PDR-0014)",
      declared == {"NSPrivacyTracking": False, "NSPrivacyCollectedDataTypes": [
          {"NSPrivacyCollectedDataType": f"NSPrivacyCollectedDataType{kind}", "NSPrivacyCollectedDataTypeLinked": False,
           "NSPrivacyCollectedDataTypeTracking": False,
           "NSPrivacyCollectedDataTypePurposes": ["NSPrivacyCollectedDataTypePurposeAppFunctionality"]}
          for kind in ("CrashData", "OtherDiagnosticData")]}, declared)
laid = 'install -m644 "$here/PrivacyInfo.xcprivacy" "$app/Contents/Resources/PrivacyInfo.xcprivacy"'
check("mac/build.sh lays it in the app's resources, before the seal", 0 <= macbuild.find(laid) < macbuild.index(bundle), macbuild[-900:])
told = re.findall(r"^\| `(com\.napkinstack\.kitokey\.\w+)` \| (English|Français) \| ([^|]+) \| ([^|]+) \|$", listing, re.M)
check("the Mac's two purchases are named and described in both languages, within App Store Connect's limits (D293 c1)",
      [row[:2] for row in told] == [(f"com.napkinstack.kitokey.{one}", language) for one in ("trial14", "unlock") for language in ("English", "Français")]
      and all(2 <= len(name) <= 30 and 0 < len(words) <= 45 for *_, name, words in told), told)
sample = "\n## S\n\n| Field | Value | Why |\n|---|---|---|\n| A | {} | w |\n"
check("that reading refuses an empty value, « Owed by the decider » alone and a row that is not there, and takes a value or a whole debt (D293 c1)",
      all(unanswered(sample.format(value), "S", {"A"}) for value in ("", "Owed by the decider", "None declared yet"))
      and unanswered(sample.format("x"), "S", {"A", "B"}) == ["no row: B"]
      and not any(unanswered(sample.format(value), "S", {"A"}) for value in ("x", "Owed by the decider, typed in Partner Center")))
# D299 c1: the two testers' pages, in French between « Le test » and the next heading: what they quote in « » is the app's own,
# their answer goes to one place, their issue, and no path in them is dead.
spoken = os.path.join(os.path.dirname(os.path.dirname(mac)), "shell", "src", "words")
def flat(text):
    return " ".join(re.sub(r"\\u\{(?:a0|202f)\}", " ", text).replace("\u00a0", " ").replace("\u202f", " ").replace("\u2019", "'").split())
app_says = set()
for at, _, names in os.walk(spoken):
    for name in names:
        with open(os.path.join(at, name), encoding="utf-8") as one:
            app_says |= {flat(text) for text in re.findall(r'"((?:[^"\\]|\\.)*)"', "\n".join(line for line in one if not line.lstrip().startswith("//")))}
def unread(page):
    quoted = [flat(text) for text in re.findall(r"«([^»]+)»", page.split("\n## Le test", 1)[-1].split("\n## ", 1)[0])]
    return ["nothing quoted"] if not quoted else sorted({text for text in quoted if text not in app_says})
TESTED = {"private-audience-test.md": "482", "testflight-test.md": "426"}
for name, issue in TESTED.items():
    whole = os.path.join(docs, name)
    page = open(whole, encoding="utf-8").read() if os.path.exists(whole) else ""
    check(f"docs/store/{name}: every word it quotes as Kitokey's is the app's own (D299 c1)", page and not unread(page), unread(page))
    places = set(re.findall(r"github\.com/NapkinStack/\w+/issues/(\d+)", page)) | set(re.findall(r"[\w.]+@[\w.]+", page))
    check(f"docs/store/{name}: its answer goes to #{issue} and nowhere else (D299 c1)", places == {issue}, sorted(places))
    paths = [path for path in re.findall(r"\]\(([^)#:]+)(?:#[^)]*)?\)", page) if not os.path.exists(os.path.join(docs, path))]
    check(f"docs/store/{name}: no path in it is dead (D299 c1)", page and not paths, paths)
# D299 c1: the screens the app opens on, in its own order (ui/window/draw.js, ui/first-run.js): the Mac's trial, then the first
# start's two. Each page quotes its screens' titles in that order; Windows' trial is the Store's, with no screen.
OPENS = ["Essayez Kitokey gratuitement pendant 14 jours.", "Vos réunions restent sur cet ordinateur.", "Vérifions le son."]
for name, titles in {"testflight-test.md": OPENS, "private-audience-test.md": OPENS[1:]}.items():
    whole = os.path.join(docs, name)
    page = open(whole, encoding="utf-8").read() if os.path.exists(whole) else ""
    quoted = [text for text in map(flat, re.findall(r"«([^»]+)»", page.split("\n## Le test", 1)[-1])) if text in OPENS]
    check(f"docs/store/{name}: the screens at the first opening are in the app's order (D299 c1)", quoted == titles, quoted)
window = os.path.join(os.path.dirname(os.path.dirname(mac)), "shell", "ui")
drawn = [open(os.path.join(window, *path), encoding="utf-8").read() for path in (("window", "draw.js"), ("first-run.js",))]
turns = [drawn[0].find("return showOffer(words)"), drawn[0].find("return showFirstRun(words)")]
check("the app still opens on the trial, then the first start, whose first screen leads to the sound's (D299 c1)",
      -1 < turns[0] < turns[1] and "showFirstSound(words" in drawn[1].split("function showFirstRun", 1)[-1].split("\n}\n", 1)[0], turns)
check("that reading refuses a word the app does not say, and takes one it says (D299 c1)",
      unread("\n## Le test\n« Tout reste sur cet ordinateur. »") and not unread("\n## Le test\n« Plus d'actions »"))
done, seen, _ = testflight(["VALID"], encryption=None)
check("a build whose export compliance is not answered is offered to no one, and the run says why",
      done.returncode == 0 and not seen["posted"]
      and done.stdout.strip().splitlines()[-1] == "not offered: export compliance not answered", [done, seen])
with tempfile.TemporaryDirectory() as work:
    app = os.path.join(work, "Kitokey.app")
    subprocess.run([sys.executable, os.path.join(mac, "info.py"), app, "1.2.3"], check=True)
    info = plistlib.load(open(os.path.join(app, "Contents", "Info.plist"), "rb"))
    check("the Info.plist names the application, its id and its version",
          info.get("CFBundleName") == "Kitokey" and info.get("CFBundleIdentifier") == "com.napkinstack.Kitokey"
          and info.get("CFBundleShortVersionString") == "1.2.3", info)
    check("it opens the shell, the program that finds the others beside it", info.get("CFBundleExecutable") == "kitokey", info)
    check("export compliance answered in the bundle: no encryption but the system's and authentication (D140)",
          info.get("ITSAppUsesNonExemptEncryption") is False, info)
    words = json.load(open(os.path.join(mac, "words.json"), encoding="utf-8"))
    asked = ("NSMicrophoneUsageDescription", "NSAudioCaptureUsageDescription")
    check("macOS asks for the microphone and the sound the Mac plays with Kitokey's sentences",
          all(words["en"].get(key) and info.get(key) == words["en"][key] for key in asked), info)
    strings = open(os.path.join(app, "Contents", "Resources", "fr.lproj", "InfoPlist.strings"), encoding="utf-8").read()
    check("and in French, from the same file", all(words["fr"].get(key) and f'{key} = "{words["fr"][key]}";' in strings for key in asked) and
          info.get("CFBundleLocalizations") == ["en", "fr"], strings)
# What App Store Connect refuses the app for (D140), read on the built app by mac/accepted.py: an app info.py wrote,
# programs that are a Mach-O header alone, an icon that is its list of images; then each of them wrong, one at a time.
def mach_o(least, embedded=None):
    major, minor = map(int, least.split("."))
    build = struct.pack("<6I", 0x32, 24, 1, major << 16 | minor << 8, 26 << 16, 0)
    if embedded is None:
        return struct.pack("<8I", 0xFEEDFACF, 0x0100000C, 0, 2, 1, len(build), 0, 0) + build
    # A segment __TEXT of two sections, the second an Info.plist laid after the header.
    at = 32 + 72 + 2 * 80 + len(build)
    section = lambda name, size: struct.pack("<16s16s2Q8I", name, b"__TEXT", 0, size, at, 0, 0, 0, 0, 0, 0, 0)
    segment = struct.pack("<2I16s4Q4I", 0x19, 72 + 2 * 80, b"__TEXT", 0, 0, 0, 0, 5, 5, 2, 0) + section(b"__text", 0) + section(b"__info_plist", len(embedded))
    return struct.pack("<8I", 0xFEEDFACF, 0x0100000C, 0, 2, 2, len(segment + build), 0, 0) + segment + build + embedded
def refused(plist=None, icon=(b"ic09", b"ic10"), embedded=None, **programs):
    with tempfile.TemporaryDirectory() as work:
        app = os.path.join(work, "Kitokey.app")
        subprocess.run([sys.executable, os.path.join(mac, "info.py"), app, "1.2.3"], check=True)
        contents = os.path.join(app, "Contents")
        path = os.path.join(contents, "Info.plist")
        info = {**plistlib.load(open(path, "rb")), **(plist or {})}
        plistlib.dump({key: value for key, value in info.items() if value}, open(path, "wb"))
        os.makedirs(os.path.join(contents, "MacOS"))
        for name, least in {"kitokey": "14.6", "kitokey-llm": "14.6", "kitokey-speech": "26.0", **{k.replace("_", "-"): v for k, v in programs.items()}}.items():
            open(os.path.join(contents, "MacOS", name), "wb").write(mach_o(least, embedded if name == "kitokey" else None))
        held = b"".join(kind + struct.pack(">I", 9) + b"." for kind in icon)
        open(os.path.join(contents, "Resources", "Kitokey.icns"), "wb").write(b"icns" + struct.pack(">I", 8 + len(held)) + held)
        done = subprocess.run([sys.executable, os.path.join(mac, "accepted.py"), app], capture_output=True, text=True)
        said = re.findall(r"refuse the app\. (\d{5})", done.stdout)
        return said if done.returncode == bool(said) else [done.returncode, done.stdout, done.stderr]
check("the app as it is made is refused for nothing, kitokey-speech macOS 26's alone (D140)", refused() == [], refused())
for what, given, wanted in (
    ("no least macOS", {"plist": {"LSMinimumSystemVersion": None}}, ["90983", "90869"]),
    ("a least macOS before 12.0", {"plist": {"LSMinimumSystemVersion": "11.0"}}, ["90983", "90869"]),
    ("another least macOS than mac/minimum's", {"plist": {"LSMinimumSystemVersion": "15.0"}}, ["90983"]),
    ("a program compiled for an older macOS", {"kitokey": "11.0"}, ["90869"]),
    ("kitokey-llm compiled for the builder's macOS", {"kitokey_llm": "26.0"}, ["90869"]),
    ("no image of 1024 px in the icon", {"icon": (b"ic09",)}, ["90236"]),
    ("no category", {"plist": {"LSApplicationCategoryType": None}}, ["90242"]),
    ("a program that embeds an Info.plist with no identifier, as build 737's (#1849)", {"embedded": plistlib.dumps({"CFBundleName": "Kitokey"})}, ["90049"]),
    ("one with an identifier Apple does not take", {"embedded": plistlib.dumps({"CFBundleIdentifier": "com.napkinstack.Kito key"})}, ["90049"]),
    ("one that does not read", {"embedded": b"<plist>"}, ["90049"]),
):
    check(f"refused as App Store Connect does: {what} (D140)", refused(**given) == wanted, refused(**given))
named = refused(embedded=plistlib.dumps({"CFBundleIdentifier": "com.napkinstack.Kitokey"}))
check("a program that embeds an Info.plist with its identifier is refused for nothing (#1849)", named == [], named)
check("mac/build.sh ends its app with that check, before the zip, from a mark of 1024 px (D140)",
      0 < macbuild.find('python3 "$here/accepted.py" "$app"') < macbuild.find("ditto -c -k")
      and struct.unpack(">2I", open(os.path.join(mac, "Kitokey.png"), "rb").read()[16:24]) == (1024, 1024), macbuild)
check("every program of the Mac's app is compiled for mac/minimum (D140)",
      'MACOSX_DEPLOYMENT_TARGET=$(<"$here/../mac/minimum")' in recipe
      and "run: MACOSX_DEPLOYMENT_TARGET=$(<modules/install/mac/minimum) nstack release\n" in workflow, recipe)
# Windows' zip (D53): made on Windows by windows/build.py, run here on artefacts of its names.
windows = os.path.join(os.path.dirname(mac), "windows", "build.py")
with tempfile.TemporaryDirectory() as work:
    artefacts, out = os.path.join(work, "artefacts"), os.path.join(work, "out")
    names = ("shell/kitokey.exe", "capture/kitokey-capture.exe",
             "transcription/kitokey-transcription.exe", "transcription/kitokey-voices.exe", "summary/kitokey-summary.exe", "export/kitokey-export.exe", "send/kitokey-send.exe")
    for name in names:
        os.makedirs(os.path.join(artefacts, os.path.dirname(name)), exist_ok=True)
        open(os.path.join(artefacts, name), "wb").write(SHELL if name == "shell/kitokey.exe" else name.encode())
    pages(artefacts)
    os.makedirs(out)
    subprocess.run([sys.executable, windows, artefacts, "1.2.3", out], check=True, stdout=subprocess.DEVNULL)
    made = os.listdir(out)
    check("Windows' zip is named by its version and processor", made == ["Kitokey-1.2.3-windows-x64.zip"], made)
    inside = sorted(zipfile.ZipFile(os.path.join(out, made[0])).namelist()) if made else []
    check("the seven programs side by side in one folder, where the shell looks for them, and what they owe beside them",
          inside == sorted([f"Kitokey/{name.split('/')[1]}" for name in names] + [f"Kitokey/{owed}" for owed in OWED]
                           + [f"Kitokey/{laid}" for laid in LLM_LAID]), inside)
    shell_page = zipfile.ZipFile(os.path.join(out, made[0])).read("Kitokey/THIRD-PARTY-NOTICES-kitokey.html") if made else b""
    voices_page = zipfile.ZipFile(os.path.join(out, made[0])).read("Kitokey/THIRD-PARTY-NOTICES-kitokey-voices.html") if made else b""
    check("each program's page is its module's, as its release left it",
          (shell_page, voices_page) == (b"<p>shell's crates</p>", b"<p>sherpa-onnx's libraries</p>"), (shell_page, voices_page))
    open(os.path.join(artefacts, "shell/kitokey.exe"), "ab").write(b"kitokey-absent\0")
    os.remove(os.path.join(out, made[0]))
    ran = subprocess.run([sys.executable, windows, artefacts, "1.2.3", out], capture_output=True, text=True)
    check("the shell naming a program it does not hold, no zip is made and it is named (D245)",
          ran.returncode == 1 and "kitokey-absent" in ran.stderr and not os.listdir(out), (ran.returncode, ran.stderr, os.listdir(out)))
# Windows' package (D54): made on Windows by windows/msix.py; its manifest and what it holds, read here.
sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(mac), "windows"))
import msix
from xml.etree import ElementTree
ns = {"m": "http://schemas.microsoft.com/appx/manifest/foundation/windows10",
      "uap": "http://schemas.microsoft.com/appx/manifest/uap/windows10",
      "rescap": "http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"}
uap10 = "{http://schemas.microsoft.com/appx/manifest/uap/windows10/10}"
identity = msix.identity()
written = ElementTree.fromstring(msix.manifest("1.2.3", identity))
said = written.find("m:Identity", ns).attrib
check("the package's version in four parts, the last 0: the Store keeps it", said.get("Version") == "1.2.3.0", said)
for wrong in ("1.2", "1.2.3.4", "1.2.3-rc1", "70000.0.0"):
    try:
        msix.four_parts(wrong)
        check(f"a version not of three numbers under 65536 is refused: {wrong}", False)
    except ValueError:
        check(f"a version not of three numbers under 65536 is refused: {wrong}", True)
check("the identity named is the one identity.json holds, for x64",
      said.get("Name") == identity["name"] and said.get("Publisher") == identity["publisher"]
      and said.get("ProcessorArchitecture") == "x64", said)
check("Kitokey is its name", written.findtext("m:Properties/m:DisplayName", namespaces=ns) == "Kitokey")
# D84: the session can start Kitokey from its package, a startup task — off until the user turns it on in
# Settings (#1085): starting with Windows is asked, never assumed.
uap5 = "{http://schemas.microsoft.com/appx/manifest/uap/windows10/5}"
tasks = [(extension.attrib, extension.find(f"{uap5}StartupTask"))
         for extension in written.iterfind(f"m:Applications/m:Application/m:Extensions/{uap5}Extension", ns)
         if extension.get("Category") == "windows.startupTask"]
check("one startup task, for kitokey.exe, off until the user turns it on, named Kitokey",
      len(tasks) == 1 and tasks[0][0].get("Executable") == "kitokey.exe"
      and tasks[0][0].get("EntryPoint") == "Windows.FullTrustApplication" and tasks[0][1] is not None
      and tasks[0][1].get("TaskId") == "KitokeyStartupTask" and tasks[0][1].get("Enabled") == "false"
      and tasks[0][1].get("DisplayName") == "Kitokey", tasks)
placeholder = {**identity, "placeholder": True}
# D102: no package is made from a placeholder; the refusal names where the three values come from.
refused = msix.refusal(placeholder)
check("a placeholder identity is refused, Partner Center named as where its values come from",
      refused is not None and "placeholder" in refused and "Partner Center" in refused, refused)
check("a reserved identity is not refused", msix.refusal({**identity, "placeholder": False}) is None)
for missing in ("name", "publisher", "publisher_display_name"):
    check(f"an identity with no {missing} is refused",
          msix.refusal({**identity, "placeholder": False, missing: ""}) is not None)
check("a first part 0 is said: the Store refuses it", any("first part" in line for line in msix.notices("0.2.0", identity))
      and not any("first part" in line for line in msix.notices("1.2.0", identity)))
caps = written.find("m:Capabilities", ns)
check("runFullTrust and the microphone, and nothing else",
      [(c.tag.split("}")[1], c.get("Name")) for c in caps] == [("Capability", "runFullTrust"), ("DeviceCapability", "microphone")]
      and caps.find("rescap:Capability", ns) is not None, ElementTree.tostring(caps))
application = written.find("m:Applications/m:Application", ns).attrib
check("the shell started with its window, full trust",
      application.get("Executable") == "kitokey.exe" and application.get(uap10 + "Parameters") == "--window"
      and application.get(uap10 + "RuntimeBehavior") == "packagedClassicApp" and application.get(uap10 + "TrustLevel") == "mediumIL", application)
family = written.find("m:Dependencies/m:TargetDeviceFamily", ns).attrib
check("for desktops from the build that reads uap10", family.get("Name") == "Windows.Desktop" and family.get("MinVersion") == "10.0.19041.0", family)
visual = written.find("m:Applications/m:Application/uap:VisualElements", ns).attrib
check("the manifest names the three images Windows looks for by scale and by size",
      [written.findtext("m:Properties/m:Logo", namespaces=ns), visual.get("Square150x150Logo"), visual.get("Square44x44Logo")]
      == ["Assets\\StoreLogo.png", "Assets\\Square150x150Logo.png", "Assets\\Square44x44Logo.png"], visual)
# Each image by its pixels: Microsoft's table of scales, and its list of sizes for the taskbar, Start and the search,
# each with no plate behind it, on a dark taskbar and on a light one (learn.microsoft.com, app-icon-construction, 2026-08-05).
sizes = {f"Assets/StoreLogo.scale-{scale}.png": side for scale, side in ((100, 50), (125, 63), (150, 75), (200, 100), (400, 200))}
sizes |= {f"Assets/Square150x150Logo.scale-{scale}.png": side for scale, side in ((100, 150), (200, 300), (400, 600))}
sizes |= {"Assets/Square44x44Logo.scale-100.png": 44}
sizes |= {f"Assets/Square44x44Logo.targetsize-{side}{form}.png": side for side in (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256)
          for form in ("", "_altform-unplated", "_altform-lightunplated")}
# resources.pri is one, in the one package: a config that splits it by scale leaves the other scales out of what Windows reads.
config = ElementTree.parse(os.path.join(os.path.dirname(msix.__file__), "priconfig.xml")).getroot()
check("the images' index is not split into packages of their own", config.find("packaging") is None and config.find("index") is not None)
dumped = "<PriInfo><Candidate><Value>Assets\\a.scale-100.png</Value></Candidate></PriInfo>"
check("an image the index does not name is said, one it names is not",
      msix.unindexed(dumped.encode("utf-8-sig"), ["Assets/a.scale-100.png", "Assets/a.scale-200.png"]) == ["Assets/a.scale-200.png"])
with tempfile.TemporaryDirectory() as work:
    artefacts, stage = os.path.join(work, "artefacts"), os.path.join(work, "stage")
    for name in names:
        os.makedirs(os.path.join(artefacts, os.path.dirname(name)), exist_ok=True)
        open(os.path.join(artefacts, name), "wb").write(SHELL if name == "shell/kitokey.exe" else name.encode())
    pages(artefacts)
    msix.stage(artefacts, "1.2.3", stage)
    held = {os.path.relpath(os.path.join(folder, file), stage).replace(os.sep, "/") for folder, _, files in os.walk(stage) for file in files}
    check("the seven programs, the manifest, its logos and what they owe are what it holds, and no more",
          held == {name.split("/")[1] for name in names} | {"AppxManifest.xml"} | set(sizes) | set(OWED)
          | set(LLM_LAID), held)
    licence = open(os.path.join(stage, "LICENSE.txt"), encoding="utf-8").read()
    check("Kitokey's own licence among them, the GPL-3.0", "GNU GENERAL PUBLIC LICENSE" in licence and "Version 3" in licence)
    mpl = open(os.path.join(stage, "MPL-SOURCES.txt"), encoding="utf-8").read()
    check("where the MPL crates' sources are, and that their licence governs them (MPL-2.0 §3.2)",
          "https://crates.io/crates/" in mpl and "Mozilla Public License 2.0" in mpl and "3.2" in mpl, mpl)
    check("where Eigen's are, which kitokey-voices links through sherpa-onnx and ONNX Runtime (D245)",
          "https://gitlab.com/libeigen/eigen/-/tree/5.0.1" in mpl and "1d8b82b0740839c0de7f1242a3585e3390ff5f33" in mpl, mpl)
    shell = os.path.join(artefacts, "shell/kitokey.exe")
    open(shell, "ab").write(b"kitokey-absent\0")
    try:
        msix.stage(artefacts, "1.2.3", os.path.join(work, "absent"))
        check("the shell naming a program it does not hold, no package is made and it is named (D245)", False)
    except SystemExit as refused:
        check("the shell naming a program it does not hold, no package is made and it is named (D245)", "kitokey-absent" in str(refused), refused)
    open(shell, "wb").write(SHELL)
    os.remove(os.path.join(artefacts, "capture", "THIRD-PARTY-NOTICES.html"))
    try:
        msix.stage(artefacts, "1.2.3", os.path.join(work, "again"))
        check("a module's page missing, no package is made", False)
    except (FileNotFoundError, SystemExit) as refused:
        check("a module's page missing, no package is made", "capture" in str(refused), refused)
    for logo, side in sizes.items():
        path = os.path.join(stage, logo)
        head = open(path, "rb").read(24) if os.path.exists(path) else b""
        check(f"{logo} is a PNG of {side}x{side}", head[:8] == b"\x89PNG\r\n\x1a\n"
              and head[16:24] == side.to_bytes(4, "big") * 2, head)
# kitokey-llm on Windows (D142): llama.cpp's own build of b12774 for Vulkan, its zip's sum in llm/PIN; the
# server renamed, the libraries it loads beside it, and the C++ runtime it links laid with them (app-local).
import hashlib
import llm as windows_llm
pin = dict(re.findall(r"^(\w+)=(\S+)$", open(os.path.join(os.path.dirname(mac), "llm", "PIN"), encoding="utf-8").read(), re.M))
check("llm/PIN names llama.cpp's zip for Windows at its tag, Vulkan, x64, and its sum",
      pin.get("windows_zip") == f"llama-{pin.get('tag')}-bin-win-vulkan-x64.zip" and re.fullmatch(r"[0-9a-f]{64}", pin.get("windows_sha256", "")) is not None, pin)
with tempfile.TemporaryDirectory() as work:
    built = os.path.join(work, "z.zip")
    with zipfile.ZipFile(built, "w") as archive:
        for name in ("llama-server.exe", "llama-server-impl.dll", "llama.dll", "llama-common.dll", "mtmd.dll", "ggml.dll", "ggml-base.dll",
                     "ggml-vulkan.dll", "ggml-cpu-haswell.dll", "ggml-cpu-x64.dll", "libomp.dll", "LICENSE-LLVM-OpenMP",
                     "ggml-rpc.dll", "llama-cli.exe", "llama-quantize.exe", "rpc-server.exe"):
            archive.writestr(name, name)
    runtime = os.path.join(work, "crt")
    os.makedirs(runtime)
    for name in ("msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "concrt140.dll"):
        open(os.path.join(runtime, name), "w").write(name)
    out = os.path.join(work, "llm")
    os.makedirs(out)
    open(os.path.join(out, "THIRD-PARTY-NOTICES-kitokey-llm.txt"), "w").write("llama.cpp's licences\n")
    try:
        windows_llm.lay(built, out, runtime)
        check("a zip whose sum is not llm/PIN's is refused, nothing laid", False)
    except SystemExit as refused:
        check("a zip whose sum is not llm/PIN's is refused, nothing laid", "sum" in str(refused) and sorted(os.listdir(out)) == ["THIRD-PARTY-NOTICES-kitokey-llm.txt"], refused)
    windows_llm.lay(built, out, runtime, hashlib.sha256(open(built, "rb").read()).hexdigest())
    check("its server as kitokey-llm.exe, the libraries it loads, the C++ runtime it links; no other program, no RPC",
          sorted(os.listdir(out)) == sorted(["kitokey-llm.exe", "llama-server-impl.dll", "llama.dll", "llama-common.dll", "mtmd.dll", "ggml.dll",
                                             "ggml-base.dll", "ggml-vulkan.dll", "ggml-cpu-haswell.dll", "ggml-cpu-x64.dll", "libomp.dll",
                                             "msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "THIRD-PARTY-NOTICES-kitokey-llm.txt"]), sorted(os.listdir(out)))
    told = open(os.path.join(out, "THIRD-PARTY-NOTICES-kitokey-llm.txt"), encoding="utf-8").read()
    check("its notices add OpenMP's licence (libomp.dll) and name Microsoft's runtime",
          told.startswith("llama.cpp's licences") and "LICENSE-LLVM-OpenMP" in told and "Visual C++" in told, told)
    # What else may sit in the folder — a download left there — is never packed: only what is named.
    for stray in ("llama.cpp-b12774.tar.gz", "llama-b12774-bin-win-vulkan-x64.zip", "llama-cli.exe"):
        open(os.path.join(out, stray), "w").write(stray)
    check("what build.py and msix.py lay of it: the server, the libraries named, the runtime — no download, no other file",
          sorted(name for _, name in windows_llm.laid(os.path.dirname(out))) == sorted(
              ["kitokey-llm.exe", "llama-server-impl.dll", "llama.dll", "llama-common.dll", "mtmd.dll", "ggml.dll", "ggml-base.dll",
               "ggml-vulkan.dll", "ggml-cpu-haswell.dll", "ggml-cpu-x64.dll", "libomp.dll", "msvcp140.dll", "vcruntime140.dll",
               "vcruntime140_1.dll"]), sorted(name for _, name in windows_llm.laid(os.path.dirname(out))))
certification = open(os.path.join(os.path.dirname(mac), "windows", "certification.md"), encoding="utf-8").read()
check("the notes for certification say why runFullTrust and the microphone, and what removal keeps",
      all(word in certification for word in ("runFullTrust", "microphone", "both sides", "Documents", "removes")))
# What stays on Windows after the package goes, for who had used the zip (D286): the two pages, their two languages.
import stays
pages = {page: open(os.path.join(os.path.dirname(mac), "..", "..", "docs", page), encoding="utf-8").read() for page in ("privacy.md", "support.md")}
try:
    folders = stays.agreed(pages)
except ValueError as error:
    folders = str(error)
check("privacy.md and support.md name the same Windows folders, in English and in French, and the notes for certification too",
      isinstance(folders, list) and all(f"`{folder}`" in certification for folder in folders), folders)
for page in pages:
    try:
        stays.agreed({**pages, page: "".join(pages[page].rsplit("`%APPDATA%\\kitokey`", 1))})
        refused = False
    except ValueError:
        refused = True
    check(f"a folder missing from {page}'s French half is refused", refused)
# How to delete each: the steps under support.md's own heading, which privacy.md sends to.
for heading, steps, link in (
        ("### How do I remove Kitokey from Windows?", ("**Windows + R**", "go up one folder and delete it"), "(support.md#how-do-i-remove-kitokey-from-windows)"),
        ("### Comment retirer Kitokey de Windows ?", ("**Windows + R**", "remontez d'un dossier et supprimez-le"), "(support.md#comment-retirer-kitokey-de-windows-)")):
    told = " ".join(pages["support.md"].partition(heading)[2].partition("\n### ")[0].split())
    check(f"« {heading[4:]} » says how to delete each folder, and privacy.md sends there",
          isinstance(folders, list) and all(f"`{folder}`" in told for folder in folders) and all(step in told for step in steps)
          and link in pages["privacy.md"], told)
# The certification kit's report (D77): written on Windows by appcert.exe, read here from a report it wrote.
import appcert
said = appcert.said(os.path.join(os.path.dirname(mac), "tests", "appcert-report.xml"))
check("the kit's verdict first: its version, the overall result, how many tests and how many failed",
      said[0] == "certification kit 10.0.26100.9457: PASS overall, 2 tests, 1 failed", said)
check("each failed test named, its number, whether the Store requires it, and what the kit saw first",
      any(line.startswith("  FAIL  Blocked executables (test 88, optional): 3 messages, the first:")
          and "CreateProcessW" in line for line in said), said)
check("a test that passed is not named", not any("App manifest" in line for line in said), said)
with tempfile.TemporaryDirectory() as work:
    broken = os.path.join(work, "report.xml")
    open(broken, "w").write("<html>not the kit's</html>")
    for path, why in ((broken, "a file that is not the kit's report"), (os.path.join(work, "none.xml"), "no file")):
        got = appcert.said(path)
        check(f"{why}: one line, saying no report was read", len(got) == 1 and got[0].startswith("certification kit: no report read"), got)
        check(f"{why}: the run fails, no report read (D102)", appcert.verdict(path) == 2)
# D102: the run fails on a required test failed, or on no report at all; an optional test failed is named, never blocking.
check("the kit's report with only an optional test failed passes the run",
      appcert.verdict(os.path.join(os.path.dirname(mac), "tests", "appcert-report.xml")) == 0)
with tempfile.TemporaryDirectory() as work:
    report = open(os.path.join(os.path.dirname(mac), "tests", "appcert-report.xml"), encoding="utf-8").read()
    required = os.path.join(work, "required.xml")
    open(required, "w", encoding="utf-8").write(report.replace("<RESULT><![CDATA[PASS]]></RESULT>", "<RESULT><![CDATA[FAIL]]></RESULT>", 1))
    check("a required test failed fails the run", appcert.verdict(required) == 1)
    unrun = os.path.join(work, "unrun.xml")
    open(unrun, "w", encoding="utf-8").write(report.replace("<RESULT><![CDATA[PASS]]></RESULT>", "<RESULT><![CDATA[NOT RUN]]></RESULT>", 1))
    check("a required test not run fails the run, never skipped silently", appcert.verdict(unrun) == 1)
    check("no report read fails the run: a kit that did not run is never a pass", appcert.verdict(os.path.join(work, "none.xml")) == 2)
    empty = os.path.join(work, "empty.xml")
    open(empty, "w", encoding="utf-8").write(re.sub(r"<REQUIREMENTS>.*</REQUIREMENTS>", "<REQUIREMENTS />", report, flags=re.S))
    check("a report without a test fails the run: a kit that tested nothing is never a pass", appcert.verdict(empty) == 2)
check("the notes for certification say what stands between the package and a submission, the kit's failure in it",
      "## What stands between the package and a submission" in certification and "Blocked executables" in certification)
# D102, criterion 3: the MSIX's size, recorded with the commit it was built from, the baseline later thresholds read.
try:
    size = json.load(open(os.path.join(os.path.dirname(mac), "windows", "msix-size.json"), encoding="utf-8"))
except (OSError, ValueError) as error:
    size = {"error": str(error)}
check("the MSIX's size is recorded with its version, the commit and the run that built it (windows/msix-size.json)",
      isinstance(size.get("bytes"), int) and size["bytes"] > 0 and re.fullmatch(r"[0-9a-f]{40}", str(size.get("commit")))
      and re.fullmatch(r"\d+\.\d+\.\d+", str(size.get("version"))) and isinstance(size.get("run"), int), size)
# The PPA's package (D180): Launchpad builds it from ppa/debian, and it lays what the rpm lists, its
# notices in the documentation's folder as the .deb; its rules' install run here on stand-in artefacts.
ppa = os.path.join(os.path.dirname(sys.argv[1]), "ppa")
rules_path = os.path.join(ppa, "debian", "rules")
with tempfile.TemporaryDirectory() as tree:
    for name in ("LICENSE", "modules/install/notices/MPL-SOURCES.txt", "modules/install/llm/PIN", "modules/install/scripts/programs.py",
                 "dist/transcription/THIRD-PARTY-NOTICES-kitokey-voices.html", "dist/transcription/kitokey-speech",
                 "dist/shell/com.napkinstack.Kitokey.desktop", "dist/shell/com.napkinstack.Kitokey.png",
                 "dist/llm/kitokey-llm", "dist/llm/THIRD-PARTY-NOTICES-kitokey-llm.txt") + tuple(
                 f"dist/{m}/{p}" for m, p in (("shell", "kitokey"), ("capture", "kitokey-capture"),
                 ("transcription", "kitokey-transcription"), ("transcription", "kitokey-voices"), ("summary", "kitokey-summary"),
                 ("export", "kitokey-export"), ("send", "kitokey-send"))) + tuple(
                 f"dist/{m}/THIRD-PARTY-NOTICES.html" for m in ("shell", "capture", "transcription", "summary", "export", "send")):
        os.makedirs(os.path.dirname(os.path.join(tree, name)) or tree, exist_ok=True)
        given = SHELL if name == "dist/shell/kitokey" else open(PROGRAMS, "rb").read() if name.endswith("programs.py") else name.encode()
        open(os.path.join(tree, name), "wb").write(given)
    ran = subprocess.run(["make", "-s", "-f", rules_path, "override_dh_auto_install"], cwd=tree,
                         capture_output=True, text=True) if os.path.exists(rules_path) else None
    laid = {os.path.join("/", os.path.relpath(os.path.join(d, f), os.path.join(tree, "debian/kitokey")))
            for d, _, fs in os.walk(os.path.join(tree, "debian/kitokey")) for f in fs}
    # Every maker but Windows' two, run above: the spec's %install as rpmbuild runs it, the .deb's recipe on this tree's
    # paths, the Mac's with its own tools stood in, the app kept once signed. Those two then go no further.
    install = re.sub(r"^%(?:if|endif).*$", "", spec.split("\n%install\n", 1)[1].split("\n%files", 1)[0], flags=re.M)
    for macro, value in {"%{artefacts}": "dist", "%{llm}": "dist/llm", "%{licence}": "LICENSE", "%{owed}": "modules/install/notices",
                         "%{programs}": PROGRAMS, "%{buildroot}": "rpm", "%{_bindir}": "/usr/bin", "%{_datadir}": "/usr/share"}.items():
        install = install.replace(macro, value)
    deb = text(sys.argv[2]).replace("/artefacts/", "dist/").replace("/programs.py", PROGRAMS).replace("root=/tmp/package", "root=deb").replace(" /LICENSE ", " LICENSE ").replace(" /notices/", " modules/install/notices/")
    signed = '#!/bin/sh\nfor last; do :; done\ncase $last in *.app) cp -R "$last" mac.app ;; esac\n'
    for file, script in (("spec.sh", install), ("deb.sh", deb), ("bin/codesign", signed), ("bin/apt-get", "#!/bin/sh\n"),
                         ("bin/dsymutil", "#!/bin/sh\n"), ("bin/strip", "#!/bin/sh\n"), ("bin/sips", "#!/bin/sh\necho >> called\n"), ("bin/iconutil", "#!/bin/sh\n")):
        os.makedirs(os.path.dirname(os.path.join(tree, file)), exist_ok=True)
        open(os.path.join(tree, file), "w", encoding="utf-8").write(script)
        os.chmod(os.path.join(tree, file), 0o755)
    def run(command):
        return subprocess.run(command, cwd=tree, capture_output=True, text=True, env={**os.environ, "PATH": f"{tree}/bin:{os.environ['PATH']}"})
    makers = {"kitokey.spec": (["bash", "-e", "spec.sh"], "rpm/usr/share/licenses/kitokey"),
              "deb/build.sh": (["bash", "-euo", "pipefail", "deb.sh"], "deb/usr/share/doc/kitokey"),
              "mac/build.sh": (["bash", os.path.join(mac, "build.sh"), "dist", "1.2.3", tree], "mac.app/Contents/Resources"),
              "ppa/debian/rules": (["make", "-s", "-f", rules_path, "override_dh_auto_install"], "debian/kitokey/usr/share/doc/kitokey")}
    # Each file of this tree holds its own path: a page says whose it is.
    owed = {f"THIRD-PARTY-NOTICES-kitokey{'' if module == 'shell' else '-' + module}.html": f"dist/{module}/THIRD-PARTY-NOTICES.html"
            for module in ("shell", "capture", "transcription", "summary", "export", "send")}
    owed["THIRD-PARTY-NOTICES-kitokey-voices.html"] = "dist/transcription/THIRD-PARTY-NOTICES-kitokey-voices.html"
    owed["THIRD-PARTY-NOTICES-kitokey-llm.txt"] = "dist/llm/THIRD-PARTY-NOTICES-kitokey-llm.txt"
    for maker, (command, folder) in makers.items():
        ran_once, at = run(command), os.path.join(tree, folder)
        held = {name: open(os.path.join(at, name)).read() for name in (os.listdir(at) if os.path.isdir(at) else ()) if name.startswith("THIRD-PARTY-NOTICES")}
        check(f"{maker}: each program's page is its own, the voices' too (D245)", held == owed, (held.items() ^ owed.items(), ran_once.stderr[-600:]))
    open(os.path.join(tree, "dist/shell/kitokey"), "ab").write(b"kitokey-absent\0")
    os.remove(os.path.join(tree, "called"))
    for maker, (command, _) in makers.items():
        stopped = run(command)
        last = [line for line in stopped.stderr.splitlines() if not line.startswith("make:")][-1:]
        check(f"{maker}: the shell naming a program it does not hold, no package is made and it is named (D245)",
              stopped.returncode != 0 and last and last[0].startswith("programs: the shell names kitokey-absent, ")
              and not os.path.exists(os.path.join(tree, "called")), (stopped.returncode, stopped.stderr[-600:]))
expected = {f.replace("/usr/share/licenses/kitokey/", "/usr/share/doc/kitokey/") for f in files}
check("the PPA's package lays what the rpm lists, its notices in its documentation's folder (D180, D102)",
      ran is not None and ran.returncode == 0 and laid == expected, ran and (ran.stderr, laid ^ expected))
ppa_control = text(os.path.join(ppa, "debian", "control"))
same = ("Breaks", "Replaces", "Recommends", "Description")
check("its control says what the .deb's says: what it takes the place of, recommends and is",
      all(re.search(rf"^{f}: .*$", control, re.M) and re.search(rf"^{f}: .*$", control, re.M).group(0) in ppa_control for f in same)
      and "Package: kitokey" in ppa_control, ppa_control)
check("pw-metadata and the tray's library named in its dependencies, beside what dh_shlibdeps reads",
      re.search(r"^Depends: \$\{shlibs:Depends\}, \$\{misc:Depends\}, pipewire-bin, libayatana-appindicator3-1 \| libappindicator3-1$", ppa_control, re.M) is not None, ppa_control)
rust = r"\b(?:rustc|cargo)-(1\.\d+)\b|/usr/lib/rust-(1\.\d+)/bin"
rusts = [v for source in (ppa_control, text(rules_path), text(os.path.join(ppa, "source.sh")))
         for pair in re.findall(rust, source) for v in pair if v]
check("one Rust of Ubuntu's archive builds it, vendors its crates and is asked for: the same version everywhere",
      len(rusts) >= 5 and len(set(rusts)) == 1, rusts)
check("kitokey-llm built from llama.cpp's source in the source package, fetched through llm/fetch.sh",
      "llm/fetch.sh" in text(os.path.join(ppa, "source.sh")) and "modules/install/llm/build.sh llama.cpp-$(llm_tag).tar.gz dist/llm" in text(rules_path))
# What the container runs, as the shell hands it over: a quote inside, an apostrophe in a comment even, ends it early, and
# the rest runs on the machine (#1858).
for recipe, last in (("ppa/source.sh", "_source.changes /out/"), ("copr/srpm.sh", "rpmbuild -bs"), ("scripts/e2e.sh", "e2e: FAILED")):
    said = text(os.path.join(os.path.dirname(sys.argv[1]), recipe))
    try:
        words = shlex.split(said[said.index("\npodman run"):])
        inside = words[words.index("-c") + 1]
    except ValueError as never_closed:
        inside = str(never_closed)
    check(f"{recipe} hands its container the whole script, to its last line", last in inside, inside[-300:])
for recipe in ("ppa/source.sh", "copr/srpm.sh"):
    said = text(os.path.join(os.path.dirname(sys.argv[1]), recipe))
    check(f"{recipe}: what each module fetches is inside, and the crates of every lock file, a module's second program among them (D245)",
          'for fetch in "$top"/modules/*/scripts/fetch.sh' in said and "find modules -name Cargo.lock" in said
          and "modules/install/scripts/programs.py" in said, said[-1500:])
offline = re.findall(r"^podman run (?:.*\\\n)*.*rpmbuild --rebuild", text(os.path.join(os.path.dirname(sys.argv[1]), "copr", "offline.sh")), re.M)
check("copr/offline.sh builds without the network, as Copr does (#2064)", len(offline) == 1 and " --network=none " in offline[0], offline)
# The shell's build compares the address of the error reports with the privacy policy (D265): it is in both source packages.
for recipe in ("ppa/source.sh", "copr/srpm.sh"):
    said = text(os.path.join(os.path.dirname(sys.argv[1]), recipe))
    tree_taken = re.search(r'^git .* archive --format=tar "\$ref" (.*?) \$\(', said, re.M)
    check(f"{recipe}: the privacy policy is inside, where the shell's build reads it (D265)",
          tree_taken and "docs/privacy.md" in tree_taken[1].split(), tree_taken and tree_taken[0])
# No trial sends a report (D265): Kitokey is started with KITOKEY_REPORTS naming no address. « none », as Windows drops an empty variable.
def code(*path):
    """A file of this module or a workflow, its comments left out."""
    return re.sub(r"^\s*#.*$", "", text(os.path.join(*path)), flags=re.M)
install, workflows = os.path.dirname(sys.argv[1]), os.path.dirname(workflow_path)
begun = re.search(r"^start\(\).*?^}", code(install, "scripts", "as-user.sh"), re.M | re.S)
check("Linux: Kitokey started as its user sends no report", begun and re.search(r"runuser -u meet -- env (\S+ )*KITOKEY_REPORTS=none ", begun[0]), begun and begun[0])
for script, starts in (("trial.ps1", "Start-Process "), ("certify.ps1", "& $kit test")):
    said = code(install, "windows", script)
    before_it = said.split(starts, 1)[0]
    check(f"windows/{script}: nor does the one started here, by this script or by Windows for the package",
          starts in said and "$env:KITOKEY_REPORTS = 'none'" in before_it
          and "[Environment]::SetEnvironmentVariable('KITOKEY_REPORTS', 'none', 'User')" in before_it
          and "[Environment]::SetEnvironmentVariable('KITOKEY_REPORTS', $null, 'User')" in said.split("finally", 1)[-1], before_it[-400:])
step = code(workflows, "windows-app.yml").split("- name: The zip's Kitokey, started and still running", 1)[-1]
check("windows-app.yml: nor does the zip's", "$env:KITOKEY_REPORTS = 'none'" in step.split("Start-Process ", 1)[0], step[:300])
opened = re.findall(r"^\s*open .*Kitokey\.app.*$", code(workflows, "macos-app.yml"), re.M)
check("macos-app.yml: nor does the Mac's, each time it is opened", opened and all("--env KITOKEY_REPORTS=none" in one for one in opened), opened)
ppa_build = text(os.path.join(ppa, "build.sh"))
drawn = re.search(r"^drawn=(\S+)$", ppa_build, re.M)
check("the pull request's build is in a folder named as Launchpad draws it (#1880)",
      drawn and re.fullmatch(r"/build/kitokey-[a-z]+[A-Z][A-Za-z0-9]*", drawn[1]) and "\ntree=$drawn/" in ppa_build
      and '-w "$tree" ' in ppa_build and "/build/kitokey " not in ppa_build, drawn and drawn[0])
ppa_scripts = [f for f in os.listdir(os.path.join(ppa, "debian")) if f in ("preinst", "postinst", "prerm", "postrm", "triggers")] if os.path.isdir(os.path.join(ppa, "debian")) else ["no ppa/debian"]
check("no maintainer script in the PPA's package either", not ppa_scripts, ppa_scripts)
# What the e2e judges a request's length by (#1805): never under Qwen3's own count, nor so far over that a request
# that fits is refused. The counts are its vocabulary's (llama.cpp b12774's ggml-vocab-qwen2, 2026-12-22).
fit = runpy.run_path(os.path.join(os.path.dirname(sys.argv[1]), "scripts", "minutes-fit.py"), run_name="minutes_fit")
counted = {name: fit["tokens_at_most"]("\n".join(fit[name])) for name in ("SAID", "FIGURES")}
check("a request's tokens are counted at Qwen3's own count or up to 1.5 times it, words and figures (#1805)",
      150 <= counted["SAID"] <= 225 and 124 <= counted["FIGURES"] <= 186, counted)
lasting = {name: len(lines) * fit["LASTS"] for name, lines in fit["MEETINGS"].items()}
check("each meeting asked is under the 30 minutes from which its minutes are asked in two halves (#1805, #1437)",
      max(lasting.values()) < 30 * 60, lasting)
# What the e2e judges installed (D80), played on a tree: Copr's package has one more link a program than the spec's files,
# laid by rpm as its symbols are kept apart (D262), as 1.2.0's on Fedora 45 did. Only that package holds them, built whole
# from the source, two hours on Copr: no pull request makes it, so its tree is played here.
def judged(change=lambda at, links: None):
    with tempfile.TemporaryDirectory() as made:
        at = os.path.realpath(made)
        programs = [f"{at}/usr/bin/{name}" for name in ("kitokey", "kitokey-llm")]
        links = f"{at}/usr/lib/.build-id"
        for path in (*programs, f"{at}/usr/bin/another"):
            os.makedirs(os.path.dirname(path), exist_ok=True)
            open(path, "w").close()
        for number, path in enumerate(programs):
            os.makedirs(f"{links}/1{number}")
            os.symlink(f"../../../../usr/bin/{os.path.basename(path)}", f"{links}/1{number}/{'c' * 38}")
        change(at, links)
        listed = programs + [links] + sorted(os.path.join(folder, name) for folder, folders, names in os.walk(links) for name in folders + names)
        done = subprocess.run(["bash", os.path.join(os.path.dirname(sys.argv[1]), "scripts", "judge-installed.sh"), f"printf '%s\\n' {shlex.join(listed)}", "true"],
                              capture_output=True, text=True, env={**os.environ, "root": at, "expected": " ".join(programs), "optional": ""})
        return done.returncode, done.stdout.replace(at, "")
told = judged()
check("installed from Copr, rpm's link to each program, by its build's number, is allowed", told == (0, ""), told)
def linked(target):
    return lambda at, links: (os.makedirs(f"{links}/ab"), os.symlink(target, f"{links}/ab/{'d' * 38}"))
def plain(at, links):
    os.makedirs(f"{links}/ab")
    open(f"{links}/ab/{'d' * 38}", "w").close()
def elsewhere(at, links):
    os.symlink("../../../../usr/bin/kitokey", f"{links}/kitokey")
for what, change, where in (
        ("a second link to one program", linked("../../../../usr/bin/kitokey"), "/usr/lib/.build-id/ab/"),
        ("a link to a program that is not ours", linked("../../../../usr/bin/another"), "/usr/lib/.build-id/ab/"),
        ("a link to nothing", linked("../../../../usr/bin/absent"), "/usr/lib/.build-id/ab/"),
        ("a file in a link's place", plain, "/usr/lib/.build-id/ab/"),
        ("a link not named by a build's number", elsewhere, "/usr/lib/.build-id/kitokey"),
        ("a folder with no link", lambda at, links: os.makedirs(f"{links}/ab"), "/usr/lib/.build-id/ab")):
    told = judged(change)
    check(f"{what} is still refused, and named", told[0] == 1 and where in told[1], told)
print("test: passed" if not failed else "test: FAILED")
sys.exit(failed)
PY
