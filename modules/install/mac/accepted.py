"""Run by build.sh on the app it built, before it is zipped: what App Store Connect reads of it at the upload and refuses
it for, one line for each and exit 1 (D140: errors 90983, 90869, 90236 and 90242, main's run 51050156044, 2026-12-22;
90049, build 737, the same day, #1849).
Usage: accepted.py <Kitokey.app>

The least macOS is the file `minimum`'s: Info.plist says it, and each program was compiled for it — one compiled for a
newer macOS may not start on a Mac the Store sells the app to.
"""
import pathlib
import plistlib
import re
import struct
import sys
import xml.parsers.expat
from collections.abc import Iterator

# Apple's SpeechAnalyzer is macOS 26's: transcription starts this program there alone (ADR-0012).
NEWER = {"kitokey-speech"}
MACH_O_64, LC_BUILD_VERSION, LC_SEGMENT_64 = 0xFEEDFACF, 0x32, 0x19


def numbers(version: str) -> tuple[int, ...]:
    return tuple(int(number) for number in version.split("."))


def commands(program: bytes) -> Iterator[tuple[int, int]]:
    """The load commands of a program's Mach-O header: each one's kind, and where it is."""
    if len(program) < 32 or struct.unpack_from("<I", program)[0] != MACH_O_64:
        return
    at = 32
    for _ in range(struct.unpack_from("<I", program, 16)[0]):
        command, size = struct.unpack_from("<2I", program, at)
        yield command, at
        at += size


def least(program: bytes) -> str | None:
    """The least macOS a program was compiled for, as its Mach-O header says it."""
    for command, at in commands(program):
        if command == LC_BUILD_VERSION:
            version = struct.unpack_from("<I", program, at + 12)[0]
            return f"{version >> 16}.{version >> 8 & 255}"
    return None


def embedded(program: bytes) -> bytes | None:
    """The Info.plist a program holds inside itself, its section __TEXT,__info_plist; most hold none."""
    for command, at in commands(program):
        if command == LC_SEGMENT_64:
            for section in range(at + 72, at + 72 + 80 * struct.unpack_from("<I", program, at + 64)[0], 80):
                if program[section:section + 32] == b"__info_plist".ljust(16, b"\0") + b"__TEXT".ljust(16, b"\0"):
                    size, start = struct.unpack_from("<QI", program, section + 40)
                    return program[start:start + size]
    return None


def identifier(plist: bytes) -> str:
    """The CFBundleIdentifier an Info.plist says, empty when it says none or does not read."""
    try:
        return str(plistlib.loads(plist).get("CFBundleIdentifier", ""))
    except (plistlib.InvalidFileException, xml.parsers.expat.ExpatError, ValueError, AttributeError):
        return ""


def images(icns: bytes) -> set[bytes]:
    """The images an .icns holds, by type: ic10 is 512 pt @2x, 1024 px."""
    held, at = set(), 8
    while icns[:4] == b"icns" and at + 8 <= len(icns):
        kind, size = struct.unpack_from(">4sI", icns, at)
        held.add(kind)
        at += max(size, 8)
    return held


def refused(app: pathlib.Path) -> list[str]:
    contents = app / "Contents"
    info = plistlib.loads((contents / "Info.plist").read_bytes())
    why = []
    minimum = (pathlib.Path(__file__).parent / "minimum").read_text(encoding="utf-8").strip()
    said = info.get("LSMinimumSystemVersion")
    if not said:
        why.append("90983: Info.plist has no LSMinimumSystemVersion")
    elif said != minimum:
        why.append(f"90983: Info.plist's LSMinimumSystemVersion is {said}, mac/minimum says {minimum}")
    if numbers(said or "0") < (12, 0):
        why.append(f"90869: an app for Apple chips alone needs an LSMinimumSystemVersion of 12.0 or later, not {said}")
    for program in sorted((contents / "MacOS").iterdir()):
        read = program.read_bytes()
        own = embedded(read)
        # Letters, digits, hyphens and periods alone: Apple's CFBundleIdentifier.
        if own is not None and not re.fullmatch(r"[A-Za-z0-9.-]+", identifier(own)):
            why.append(f"90049: {program.name} embeds an Info.plist whose CFBundleIdentifier is '{identifier(own)}'")
        built = least(read)
        if built is None:
            why.append(f"{program.name} does not say the least macOS it was compiled for")
        elif built != minimum and not (program.name in NEWER and numbers(built) > numbers(minimum)):
            why.append(f"90869: {program.name} was compiled for macOS {built}, mac/minimum says {minimum}")
    icon = contents / "Resources" / f"{info.get('CFBundleIconFile')}.icns"
    if not icon.is_file() or b"ic10" not in images(icon.read_bytes()):
        why.append("90236: the icon holds no image of 512 pt @2x, 1024 px")
    if not str(info.get("LSApplicationCategoryType", "")).startswith("public.app-category."):
        why.append("90242: Info.plist has no LSApplicationCategoryType")
    return why


if __name__ == "__main__":
    said = refused(pathlib.Path(sys.argv[1]))
    for line in said:
        print(f"::error::App Store Connect would refuse the app. {line}")
    sys.exit(1 if said else 0)
