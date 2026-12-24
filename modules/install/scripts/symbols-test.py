"""D262, read here for the three systems: a published version's symbols are kept beside its programs, which hold none, and
give an offset its name. The programs are tests/symbols/'s, made by its make.sh; the recipes and the workflows are read.
"""
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile

HERE = os.path.dirname(os.path.abspath(__file__))
INSTALL = os.path.dirname(HERE)
FLOWS = os.path.join(INSTALL, "..", "..", ".github", "workflows")
MADE = os.path.join(INSTALL, "tests", "symbols")
SYMBOLS = os.path.join(HERE, "symbols.py")
failed = 0


def check(what, held, got=""):
    global failed
    print(f"  {'ok  ' if held else 'FAIL'}  {what}" + ("" if held else f"\n        got: {got}"))
    failed |= not held


def text(*path):
    with open(os.path.join(*path), encoding="utf-8") as file:
        return file.read()


def ran(*command):
    done = subprocess.run([sys.executable, *command], capture_output=True, text=True)
    return done.returncode, (done.stdout + done.stderr).strip()


# Each system: its program as packaged, its symbols, where a build leaves them, what is kept, and the address the
# function of fault.c is at, less the module's start: what a report says (D267).
SYSTEMS = {
    "linux": ("kitokey-linux", "kitokey-linux.debug", ".build-id/ab/cd.debug", ["kitokey-linux.debug"], 0x12c0),
    "windows": ("kitokey-windows.exe", "kitokey_windows.pdb", "release/deps/kitokey_windows.pdb",
                ["kitokey-windows.exe", "kitokey_windows.pdb"], 0x1000),
    "mac": ("kitokey-mac", "kitokey-mac.dwarf", "kitokey-mac.dSYM/Contents/Resources/DWARF/kitokey-mac",
            ["kitokey-mac.dSYM/Contents/Resources/DWARF/kitokey-mac"], 0x2f0),
}


def laid(folder, *files):
    for made, name in files:
        path = os.path.join(folder, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        shutil.copy(os.path.join(MADE, made), path)


def altered(path):
    """The same symbols of another build: every copy of the identifier has its first byte changed."""
    with open(path, "rb") as file:
        data = file.read()
    sys.path.insert(0, HERE)
    import symbols
    identifier = bytes.fromhex(symbols.identity(path))
    with open(path, "wb") as file:
        file.write(data.replace(identifier, bytes([identifier[0] ^ 1]) + identifier[1:]))


for system, (program, symbol, left, kept, offset) in SYSTEMS.items():
    with tempfile.TemporaryDirectory() as work:
        package, build, out = (os.path.join(work, name) for name in ("package", "build", "symbols.zip"))
        laid(package, (program, program))
        # llama.cpp's server is not a program of ours: its symbols are not asked for.
        open(os.path.join(package, "kitokey-llm" + (".exe" if system == "windows" else "")), "wb").close()
        laid(build, (symbol, left))
        got = ran(SYMBOLS, "keep", package, out, build)
        names = sorted(zipfile.ZipFile(out).namelist()) if os.path.exists(out) else None
        check(f"{system}: a program's symbols are kept, found by the identifier both hold", got[0] == 0 and names == kept, (got, names))
        got = ran(SYMBOLS, "name", out, program, hex(offset))
        check(f"{system}: they give a report's offset its function, file and line",
              got[0] == 0 and got[1].startswith("reads_a_wrong_address\n") and re.search(r"fault\.c:[23]\b", got[1]), got)
        got = ran(SYMBOLS, "name", out, program, "0xfffff0")
        check(f"{system}: an offset no function holds is said, and given no name", got[0] == 1 and "no function" in got[1], got)
        got = ran(SYMBOLS, "name", out, "libvulkan_radeon.so", hex(offset))
        check(f"{system}: so is a module that is no program of ours", got[0] == 1 and "holds no symbols of libvulkan_radeon.so" in got[1], got)
        if os.path.exists(out):
            os.remove(out)
        altered(os.path.join(build, left))
        got = ran(SYMBOLS, "keep", package, out, build)
        check(f"{system}: another build's symbols are refused, the program named",
              got[0] == 1 and f"no symbols of {program}" in got[1] and not os.path.exists(out), got)

for system, whole in (("linux", "kitokey-linux.debug"), ("mac", "kitokey-mac.unstripped")):
    program, symbol, left, _, _ = SYSTEMS[system]
    with tempfile.TemporaryDirectory() as work:
        laid(os.path.join(work, "package"), (whole, program))
        laid(os.path.join(work, "build"), (symbol, left))
        got = ran(SYMBOLS, "keep", os.path.join(work, "package"), os.path.join(work, "out.zip"), os.path.join(work, "build"))
        check(f"{system}: a package whose program still holds symbols is refused", got[0] == 1 and f"{program} still holds" in got[1], got)

# Apple's strip leaves a mark of its own in a stripped program's table, of the kind a debugger's are.
with tempfile.TemporaryDirectory() as work:
    program, symbol, left, _, _ = SYSTEMS["mac"]
    laid(os.path.join(work, "package"), (program, program))
    laid(os.path.join(work, "build"), (symbol, left))
    path = os.path.join(work, "package", program)
    with open(path, "rb") as file:
        data = bytearray(file.read())
    at = 32
    while struct.unpack_from("<I", data, at)[0] != 0x2:
        at += struct.unpack_from("<I", data, at + 4)[0]
    data[struct.unpack_from("<I", data, at + 8)[0] + 4] = 0x3C
    with open(path, "wb") as file:
        file.write(data)
    got = ran(SYMBOLS, "keep", os.path.join(work, "package"), os.path.join(work, "out.zip"), os.path.join(work, "build"))
    check("mac: the mark Apple's strip leaves is not taken for symbols", got[0] == 0, got)

for system, (program, symbol, left, _, _) in SYSTEMS.items():
    with tempfile.TemporaryDirectory() as work:
        shipped = os.path.join("libraries", left)
        laid(os.path.join(work, "package"), (program, program), (symbol, shipped))
        laid(os.path.join(work, "build"), (symbol, left))
        got = ran(SYMBOLS, "keep", os.path.join(work, "package"), os.path.join(work, "out.zip"), os.path.join(work, "build"))
        named = shipped.split("/Contents/")[0]
        check(f"{system}: a package that holds a file of symbols is refused, the file named", got[0] == 1 and f"holds {named}" in got[1], got)

# What Partner Center takes: the package, and its symbols beside it.
with tempfile.TemporaryDirectory() as work:
    stem = "Kitokey-1.2.3-x64"
    package = os.path.join(work, f"{stem}.msix")
    with open(package, "wb") as file:
        file.write(b"the package, as msix.py made it")
    laid(os.path.join(work, "package"), ("kitokey-windows.exe", "kitokey-windows.exe"))
    laid(os.path.join(work, "build"), ("kitokey_windows.pdb", "kitokey_windows.pdb"))
    kept = os.path.join(work, "symbols.zip")
    ran(SYMBOLS, "keep", os.path.join(work, "package"), kept, os.path.join(work, "build"))
    got = ran(os.path.join(INSTALL, "windows", "msixupload.py"), package, kept, work)
    upload = os.path.join(work, f"{stem}.msixupload")
    held = zipfile.ZipFile(upload) if os.path.exists(upload) else None
    names = sorted(held.namelist()) if held else None
    check("the Microsoft Store's upload file holds the package as it was made, and its symbols",
          names == [f"{stem}.appxsym", f"{stem}.msix"] and held.read(f"{stem}.msix") == b"the package, as msix.py made it", (got, names))
    if held:
        with held.open(f"{stem}.appxsym") as inner, zipfile.ZipFile(inner) as symbols_held:
            names = symbols_held.namelist()
        check("its .appxsym holds each .pdb, and nothing else", names == ["kitokey_windows.pdb"], names)

# Every build that is published is made with its lines, and what makes it keeps them.
ASKED = {"CARGO_PROFILE_RELEASE_DEBUG": "line-tables-only", "CARGO_PROFILE_RELEASE_STRIP": "none"}
for where, said in (("kitokey.spec", text(INSTALL, "kitokey.spec")), ("ppa/debian/rules", text(INSTALL, "ppa", "debian", "rules")),
                    ("windows-app.yml", text(FLOWS, "windows-app.yml")), ("macos-app.yml", text(FLOWS, "macos-app.yml"))):
    lost = [name for name, value in ASKED.items() if not re.search(rf"{name}(=| := |: ){value}\b", said)]
    check(f"{where}: every program is built with its lines, and not stripped by cargo", not lost, lost)
    flag = "-Z7" if where == "windows-app.yml" else "-g1"
    lost = [name for name in ("HOST_CFLAGS", "HOST_CXXFLAGS") if not re.search(rf"{name}(=| := |: ){flag}(?!\S)", said)]
    check(f"{where}: the C and C++ in them too, whisper.cpp's first", not lost, lost)
spec, rules = text(INSTALL, "kitokey.spec"), text(INSTALL, "ppa", "debian", "rules")
check("Copr makes the package of symbols: the spec neither turns it off nor strips first when built from source",
      "debug_package" not in spec and re.search(r"^%if !0%\{\?from_source\}\n(?:#.*\n)*for program in .*strip", spec, re.M) is not None)
check("Launchpad makes it too", "--no-automatic-dbgsym" not in rules)
for flow, job, asset in (("copr.yml", "symbols", "fedora"), ("ppa.yml", "symbols", "ubuntu-24.04"),
                         ("windows-app.yml", "release", "windows-x64"), ("macos-symbols.yml", "symbols", "macos-arm64")):
    said = text(FLOWS, flow) if os.path.exists(os.path.join(FLOWS, flow)) else ""
    found = re.search(rf"^  {job}:\n    name: .*\n(?:(?:    .*)?\n)+", said, re.M)
    check(f"{flow}: the symbols are attached to the version's release", found is not None and "contents: write" in found[0]
          and "gh release upload" in found[0] and "symbols" in found[0], asset)

mac = text(FLOWS, "macos-app.yml")
check("macos-app.yml: the symbols are kept before the build is given to Apple",
      -1 < mac.find("name: kitokey-macos-arm64-symbols") < mac.find("- name: The app for the Mac App Store"))

sys.exit(failed)
