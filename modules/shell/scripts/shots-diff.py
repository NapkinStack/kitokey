#!/usr/bin/env python3
"""Two runs' e2e shots compared, pixel by pixel (D120, criterion 1: a change that must move no pixel).

    python3 scripts/shots-diff.py <before> <after>

Each folder is searched for PNGs at any depth (an attest keeps them per shard, `<n>/e2e/shots/`); a shot is
named by its file name. Prints, for each shot in both, the pixels that differ, and the shots in one alone.
Exits 1 when a pixel differs or a shot is missing, 0 otherwise.
"""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path


def shots(folder: Path) -> dict[str, Path]:
    return {path.name: path for path in sorted(folder.rglob("*.png"))}


def pixels(shot: Path) -> tuple[str, bytes]:
    """A shot's size and its pixels, 8-bit RGBA, read by ImageMagick as the e2e reads its shots."""
    size = subprocess.run(["magick", "identify", "-format", "%wx%h", str(shot)], capture_output=True, text=True,
                          check=True).stdout
    return size, subprocess.run(["magick", str(shot), "-depth", "8", "rgba:-"], capture_output=True, check=True).stdout


def differing(before: Path, after: Path) -> int:
    """The pixels that differ, each compared byte for byte; two shots of different sizes differ by all of the
    larger's."""
    (size, one), (other_size, other) = pixels(before), pixels(after)
    if size != other_size:
        return max(len(one), len(other)) // 4
    return sum(one[at:at + 4] != other[at:at + 4] for at in range(0, len(one), 4))


def main() -> int:
    before, after = (shots(Path(arg)) for arg in sys.argv[1:3])
    bad = 0
    for name in sorted(before.keys() | after.keys()):
        if name not in after or name not in before:
            print(f"{name}: only in {'before' if name in before else 'after'}")
            bad += 1
            continue
        pixels = differing(before[name], after[name])
        print(f"{name}: {pixels} px")
        bad += pixels > 0
    print(f"{len(before.keys() & after.keys())} shots in both, {bad} differ or are missing")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
