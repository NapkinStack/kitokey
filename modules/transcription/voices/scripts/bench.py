"""The voices step on the bench's call (D199, criteria 1 and 5; ADR-0023's success criterion).

    python3 bench.py <kitokey-voices> <bench-draw> <models.json> <models-folder> [--runs 3] [--most 0.11]

`<bench-draw>` is one draw the bench rendered (`modules/platform`'s `bench.render`): its tracks, its
`session.json` and its `truth.json`. `<models.json>` is the shell's registry: the first entry of its
list `voices` names the segmentation and embedding files, their bytes and SHA-256, the threshold and
the hint; `<models-folder>` holds those files under their address's last name, checked here.

The transcript is the truth's turns, as a complete `transcript/v1` would give them, so that what is
measured is the voices step alone; the number given is the count of the truth's remote voices. The
step runs `--runs` times on its own copy, each from nothing. Fails unless every run writes the same
turns and the same `voices.json` but for `made`, every segment of `remote` is told, the voices told
match the truth's — one label to one voice, for at least 80 % of the segments (D191's verdict) — and
the median time of a run, the program started to its end, is at most `--most` of the call's length.
Prints a table for the pull request.
"""

import argparse
import hashlib
import json
import os
import pathlib
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
import wave
from collections import Counter

MADE = "2026-10-14T09:06:00+02:00"


def entry(registry: pathlib.Path, models: pathlib.Path) -> tuple[pathlib.Path, pathlib.Path, float, str]:
    """The registry's first voices entry, its two files found and checked whole."""
    first = json.loads(registry.read_text())["voices"][0]
    files = []
    for part in ("segmentation", "embedding"):
        named = first[part]
        path = models / named["address"].rsplit("/", 1)[-1]
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        if path.stat().st_size != named["bytes"] or digest != named["sha256"]:
            sys.exit(f"{part}: {path.name} is not the file the registry names")
        files.append(path)
    return files[0], files[1], float(first["threshold"]), first["hint"]


def meeting(draw: pathlib.Path, into: pathlib.Path) -> tuple[list[dict], int]:
    """A copy of the draw whose transcript is the truth's turns, complete, and the number given."""
    shutil.copytree(draw, into)
    turns = json.loads((draw / "truth.json").read_text())["turns"]
    with wave.open(str(draw / "others.wav")) as track:
        length = track.getnframes() / track.getframerate()
    lines = [{"type": "header", "contract": "transcript/v1", "engine": "bench", "model": "truth", "language": "fr", "context": None}]
    for turn in sorted(turns, key=lambda turn: turn["start"]):
        speaker = "others" if turn["side"] == "remote" else "me"
        lines.append({"type": "segment", "speaker": speaker, "track": turn["side"], "voice": None,
                      "start": round(turn["start"], 3), "end": round(turn["end"], 3), "text": turn["text"]})
    lines.append({"type": "complete", "duration": length, "made": MADE})
    (into / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines))
    remote = [turn for turn in turns if turn["side"] == "remote"]
    voices = len({turn["voice"] for turn in remote})
    (into / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": voices}))
    return remote, voices


def agreement(remote: list[dict], told: list[dict]) -> float:
    """The share of the remote segments whose label is their voice's, each voice taking the label
    most of its segments got and no label taken twice."""
    said = {round(entry["start"], 3): entry["voice"] for entry in told}
    pairs = Counter((turn["voice"], said.get(round(turn["start"], 3))) for turn in remote)
    taken, right = set(), 0
    for (voice, label), count in pairs.most_common():
        if label is not None and voice not in {v for v, _ in taken} and label not in {l for _, l in taken}:
            taken.add((voice, label))
            right += count
    return right / len(remote)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("program")
    parser.add_argument("draw", type=pathlib.Path)
    parser.add_argument("registry", type=pathlib.Path)
    parser.add_argument("models", type=pathlib.Path)
    parser.add_argument("--runs", type=int, default=3)
    parser.add_argument("--most", type=float, default=0.11)
    args = parser.parse_args()
    segmentation, embedding, threshold, hint = entry(args.registry, args.models)
    if hint != "exact":
        sys.exit(f"the registry's hint is {hint!r}: this measure gives the number, exact")
    with wave.open(str(args.draw / "others.wav")) as track:
        length = track.getnframes() / track.getframerate()
    times, turns, files, ran_on = [], [], [], set()
    with tempfile.TemporaryDirectory() as work:
        logs = pathlib.Path(work, "logs")
        logs.mkdir()
        for run in range(args.runs):
            folder = pathlib.Path(work, f"run-{run}")
            remote, voices = meeting(args.draw, folder)
            command = [args.program, str(folder), "--segmentation", str(segmentation),
                       "--embedding", str(embedding), "--threshold", str(threshold)]
            began = time.monotonic()
            done = subprocess.run(command, env=dict(os.environ, KITOKEY_LOG_DIR=str(logs)), capture_output=True, text=True)
            times.append(time.monotonic() - began)
            if done.returncode != 0:
                sys.exit(f"run {run + 1} failed: {done.stderr.strip()}")
            written = json.loads((folder / "voices.json").read_text())
            ran_on.add(written.get("ran_on"))
            turns.append(json.loads((folder / "derived" / "turns.json").read_text())["turns"])
            written.pop("made")
            written.pop("made_in")
            files.append(written)
    told = files[0]["told"]
    labels = {entry["voice"] for entry in told}
    share = agreement(remote, told)
    median = statistics.median(times)
    print(f"| call | {length:.1f} s, {len(remote)} segments of `remote`, {voices} voices given |")
    print("|---|---|")
    print(f"| runs | {', '.join(f'{t:.2f} s' for t in times)} — median {median:.2f} s, {median / length:.1%} of the call (at most {args.most:.0%}) |")
    print(f"| ran on | {', '.join(sorted(map(str, ran_on)))} |")
    print(f"| told | {len(told)} of {len(remote)} segments, {len(labels)} voices; {share:.0%} match the truth's voices |")
    print(f"| the same each run | turns {'yes' if all(t == turns[0] for t in turns) else 'NO'}, voices.json {'yes' if all(f == files[0] for f in files) else 'NO'} |")
    failures = []
    if any(t != turns[0] for t in turns) or any(f != files[0] for f in files):
        failures.append("the runs did not all write the same turns and voices")
    if len(told) != len(remote):
        failures.append(f"{len(remote) - len(told)} segments of remote told no voice")
    if len(labels) != voices:
        failures.append(f"{len(labels)} voices told, {voices} given")
    if share < 0.8:
        failures.append(f"{share:.0%} of the segments match the truth's voices, under 80 %")
    if median > args.most * length:
        failures.append(f"the median run took {median / length:.1%} of the call, over {args.most:.0%}")
    for failure in failures:
        print(f"FAIL: {failure}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
