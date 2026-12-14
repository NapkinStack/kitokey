"""D193's second count, fixed before any run: the words a transcript adds on silence.

    python3 silence.py <session-folder> [<session-folder> ...]

A segment of a side is said on silence when no turn of that side (and, for the local side, no
turn of the television) lies within half a second of it. Its words are counted. Printed as the
lowest, the median and the highest of the folders, as bench/counts.py prints its counts.
"""

import json
import statistics
import sys
from pathlib import Path

SIDES = {"me": "local", "others": "remote"}
MARGIN = 0.5


def added(folder: Path) -> int:
    kept = json.loads((folder / "truth.json").read_text(encoding="utf-8"))
    spoken = {"local": [], "remote": []}
    for turn in kept["turns"]:
        spoken[turn["side"]].append((turn["start"], turn["end"]))
    for turn in kept.get("television", []):
        spoken["local"].append((turn["start"], turn["end"]))
    count = 0
    for line in (folder / "transcript.jsonl").read_text(encoding="utf-8").splitlines():
        line = json.loads(line) if line.strip() else {}
        if line.get("type") != "segment":
            continue
        side = SIDES[line["speaker"]]
        start, end = line["start"] - MARGIN, line["end"] + MARGIN
        if not any(a < end and b > start for a, b in spoken[side]):
            count += len(line.get("text", "").split())
    return count


def main(argv: list[str]) -> int:
    numbers = sorted(added(Path(folder)) for folder in argv[1:])
    print(f"words added on silence: {numbers[0]} – {statistics.median(numbers):g} – {numbers[-1]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
