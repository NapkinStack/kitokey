"""A published version's symbols (D262): kept beside its programs, which hold none, and read to name a report's offset.

A program and its symbols hold the same identifier, written by the linker: ELF's build id, Mach-O's UUID, the GUID a
Windows program shares with its .pdb. Nothing else says that symbols are those of a program: a version's number does not.

Usage: symbols.py keep <the folder of the programs as packaged> <the .zip to write> <a folder to look in>...
       symbols.py name <version or .zip> [<system>] <module> <offset>
<system>: fedora-<n>, ubuntu-24.04, windows-x64 or macos-arm64; its symbols are the release's of that version, read with gh.
"""
import glob
import mmap
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import zipfile

# llama.cpp's server, whose source and build are its own; on Windows the very program its authors publish.
NOT_OURS = "kitokey-llm"
ELF, MACHO, PDB = b"\x7fELF", b"\xcf\xfa\xed\xfe", b"Microsoft C/C++ MSF 7.00\r\n\x1aDS\0\0\0"


def elf(data):
    """An ELF file's identifier, the address it is laid from, its sections' sizes by name, and where its code is."""
    segments, sections = struct.unpack_from("<QQ", data, 32)
    segment_size, segment_count, section_size, section_count, names = struct.unpack_from("<5H", data, 54)
    loaded = [struct.unpack_from("<IIQQQQQ", data, segments + index * segment_size) for index in range(segment_count)]
    loaded = [(flags, address, address + size) for kind, flags, _, address, _, _, size in loaded if kind == 1]
    start = min((address for _, address, _ in loaded), default=0)
    headers = [struct.unpack_from("<IIQQQQ", data, sections + index * section_size) for index in range(section_count)]
    sizes, identifier = {}, None
    for name, kind, _, _, at, size in headers:
        begins = headers[names][4] + name
        named = data[begins:data.find(b"\0", begins)].decode()
        sizes[named] = size
        if named == ".note.gnu.build-id" and kind == 7:
            owner, length = struct.unpack_from("<II", data, at)
            identifier = data[at + 12 + owner:at + 12 + owner + length]
    return identifier, start, sizes, [(begins, ends) for flags, begins, ends in loaded if flags & 1]


def macho(data):
    """The same of a Mach-O file; what it keeps for a debugger in its table of symbols is `stabs`."""
    identifier, start, sizes, code, at = None, 0, {}, [], 32
    for _ in range(struct.unpack_from("<I", data, 16)[0]):
        command, length = struct.unpack_from("<II", data, at)
        if command == 0x1B:
            identifier = data[at + 8:at + 24]
        elif command == 0x2:
            symbols, count = struct.unpack_from("<II", data, at + 8)
            # Apple's strip leaves one, N_OPT (0x3c), « radr://5614542 », in a program it stripped (cctools, strip.c).
            sizes["stabs"] = sum(1 for index in range(count) if data[symbols + 16 * index + 4] & 0xE0
                                 and data[symbols + 16 * index + 4] != 0x3C)
        elif command == 0x19:
            if data[at + 8:at + 24].rstrip(b"\0") == b"__TEXT":
                start, size = struct.unpack_from("<QQ", data, at + 24)
                code = [(start, start + size)]
            for index in range(struct.unpack_from("<I", data, at + 64)[0]):
                section = at + 72 + 80 * index
                sizes[data[section:section + 16].rstrip(b"\0").decode()] = struct.unpack_from("<Q", data, section + 40)[0]
        at += length
    return identifier, start, sizes, code


def windows(data):
    """The same of a Windows program, and the name of its .pdb."""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    sections, optional = struct.unpack_from("<H", data, pe + 6)[0], struct.unpack_from("<H", data, pe + 20)[0]
    start = struct.unpack_from("<Q", data, pe + 48)[0]
    entries, size = struct.unpack_from("<II", data, pe + 24 + 112 + 8 * 6)
    identifier, held, code = None, None, []
    for index in range(sections):
        virtual_size, virtual, _, raw = struct.unpack_from("<4I", data, pe + 24 + optional + 40 * index + 8)
        if struct.unpack_from("<I", data, pe + 24 + optional + 40 * index + 36)[0] & 0x20000000:
            code.append((start + virtual, start + virtual + virtual_size))
        if virtual <= entries < virtual + virtual_size:
            for entry in range(entries - virtual + raw, entries - virtual + raw + size, 28):
                kind, length, _, at = struct.unpack_from("<4I", data, entry + 12)
                if kind == 2 and data[at:at + 4] == b"RSDS":
                    path = data[at + 24:at + length].split(b"\0")[0].decode()
                    identifier, held = data[at + 4:at + 20], re.split(r"[/\\]", path)[-1]
    return identifier, start, held, code


def pdb(data):
    """A .pdb's identifier, in the second of its streams."""
    block, _, _, directory_size, _, directory_map = struct.unpack_from("<6I", data, 32)
    blocks = struct.unpack_from(f"<{-(-directory_size // block)}I", data, directory_map * block)
    directory = b"".join(data[number * block:(number + 1) * block] for number in blocks)
    count, first = struct.unpack_from("<II", directory)
    held = 0 if first == 0xFFFFFFFF else -(-first // block)
    at = struct.unpack_from("<I", directory, 4 + 4 * count + 4 * held)[0] * block
    return data[at + 12:at + 28], 0, {}, []


def read(path):
    """(its format, its identifier, its start, its sections or its .pdb's name, its code), or None: no program, no symbols."""
    if os.path.getsize(path) < 64:
        return None
    with open(path, "rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        for magic, reader in ((ELF, elf), (MACHO, macho), (PDB, pdb), (b"MZ", windows)):
            if data[:len(magic)] == magic:
                return (reader.__name__, *reader(data))
    return None


def identity(path):
    found = read(path)
    return found and found[1] and found[1].hex()


def lined(found):
    """Whether symbols give lines; a .pdb says it only to who reads it whole."""
    return found[0] == "pdb" or found[0] in ("elf", "macho") and any(found[3].get(name) for name in (".debug_line", "__debug_line"))


def keep(package, out, *folders):
    ours = sorted(name for name in os.listdir(package) if name.startswith("kitokey") and name.removesuffix(".exe") != NOT_OURS)
    shipped = [path for path in glob.glob("**", root_dir=package, recursive=True, include_hidden=True)
               if path.endswith((".pdb", ".debug", ".dSYM"))]
    if shipped:
        sys.exit(f"symbols: the package holds {', '.join(sorted(shipped))}: symbols are kept beside it, never in it")
    built = {}
    for path in (path for folder in folders for path in glob.glob(os.path.join(folder, "**", "*"), recursive=True, include_hidden=True)):
        if (path.endswith((".pdb", ".debug")) or "/Contents/Resources/DWARF/" in path) and os.path.isfile(path):
            found = read(path)
            if found and found[1] and lined(found):
                built[found[1]] = path
    kept = []
    for name in ours:
        program = os.path.join(package, name)
        found = read(program) or sys.exit(f"symbols: {name} is no program")
        kind, identifier, _, held, _ = found
        left = [] if kind == "windows" else [part for part in (".symtab", ".debug_info", ".gnu_debugdata", "__debug_info", "stabs") if held.get(part)]
        if left:
            sys.exit(f"symbols: {name} still holds {', '.join(left)}: the package is made of stripped programs")
        if identifier not in built:
            sys.exit(f"symbols: no symbols of {name} ({identifier.hex() if identifier else 'no identifier'}) in {', '.join(folders)}")
        if kind == "windows":
            # A .pdb gives an address its name through its program, which says where it is laid.
            kept += [(program, name), (built[identifier], held)]
        else:
            kept.append((built[identifier], f"{name}.debug" if kind == "elf" else f"{name}.dSYM/Contents/Resources/DWARF/{name}"))
    if not kept:
        sys.exit(f"symbols: no program of Kitokey's in {package}")
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as archive:
        for path, name in kept:
            archive.write(path, name)
    print(f"symbols: {os.path.basename(out)} keeps those of {', '.join(ours)}")


def symbolizer():
    """LLVM's, the one that reads the three systems' symbols on any of them; its newest where names carry a number."""
    numbered = glob.glob("/usr/bin/llvm-symbolizer-[0-9]*") + glob.glob("/usr/lib/llvm-*/bin/llvm-symbolizer") + glob.glob("/opt/homebrew/opt/llvm*/bin/llvm-symbolizer")
    return shutil.which("llvm-symbolizer") or max(numbered, key=lambda path: int((re.findall(r"\d+", path) or ["0"])[0]), default=None) or sys.exit(
        "symbols: llvm-symbolizer is not installed: Fedora's and Ubuntu's package llvm, Homebrew's llvm")


def name(which, *report):
    system, module, offset = report if len(report) == 3 else (None, *report)
    with tempfile.TemporaryDirectory() as folder:
        archive = which
        if system:
            archive = os.path.join(folder, f"Kitokey-{which}-{system}-symbols.zip")
            subprocess.run(["gh", "release", "download", f"v{which}", "--repo", "NapkinStack/kitokey", "--dir", folder,
                            "--pattern", os.path.basename(archive)], check=True, timeout=600)
        with zipfile.ZipFile(archive) as held:
            wanted = {module, f"{module}.debug", f"{module}.dSYM/Contents/Resources/DWARF/{module}"} & set(held.namelist())
            if not wanted:
                sys.exit(f"symbols: {os.path.basename(archive)} holds no symbols of {module}: the system's, a driver's or llama.cpp's own")
            held.extractall(folder)
        path = os.path.join(folder, wanted.pop())
        _, _, start, _, code = read(path)
        address = start + int(offset, 16)
        # Past the code, LLVM's gives the nearest name: a wrong one.
        if not any(begins <= address < ends for begins, ends in code):
            sys.exit(f"symbols: {module} has no function at {offset}: is it the version, and the system, of the report?")
        said = subprocess.run([symbolizer(), f"--obj={path}", "--demangle", hex(address)], capture_output=True, text=True, timeout=600, check=True)
    if said.stdout.startswith("??"):
        sys.exit(f"symbols: {module} has no function at {offset}: is it the version, and the system, of the report?")
    print(said.stdout.strip())


if __name__ == "__main__":
    verbs = {"keep": keep, "name": name}
    if len(sys.argv) < 5 or sys.argv[1] not in verbs:
        sys.exit(__doc__)
    verbs[sys.argv[1]](*sys.argv[2:])
