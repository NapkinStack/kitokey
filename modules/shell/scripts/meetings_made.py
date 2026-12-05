#!/usr/bin/env python3
"""Meetings made for measuring the search (D127, criterion 2): COUNT folders of MINUTES each, as Kitokey writes
them, a stopped meeting of `session-audio/v2` — `session.json` naming its two tracks, `local.wav` and `remote.wav` of
the meeting's length, `clock.jsonl`, a whole `transcript.jsonl` of a line every few seconds, a `minutes.md` of
`minutes/v4` —, nothing of a real meeting. The tracks are silence, each as long and as heavy as an hour recorded, made
as sparse files where the file system allows it: a set of 500 hours takes little room. The same seed makes the same
meetings, so two runs measure the same files.

Words placed for the measure, each in known meetings and nowhere else:
- « devis » said in three transcripts (the 8th, the 251st and the 494th meetings), late in each: a rare word;
- « budget » in every summary: a word found everywhere;
- « zzqx », nowhere: every file read, nothing found.

Usage: meetings_made.py FOLDER [--count 500] [--minutes 60] [--seed 127]
"""

import argparse
import datetime as dt
import json
import random
import struct
from pathlib import Path

# Words of a work meeting, none of the placed ones.
WORDS = (
    "projet équipe client semaine planning livraison réunion point suivi retour produit version fonction écran "
    "utilisateur test bug correctif priorité sprint objectif chiffre vente marché contrat fournisseur délai date "
    "lundi mardi mercredi jeudi vendredi matin soir demain hier rapport document présentation question réponse "
    "idée proposition décision action tâche responsable groupe service support serveur données sécurité accès "
    "compte facture paiement commande stock prix coût marge partenaire réseau formation recrutement poste"
).split()
PLACED = {7: "devis", 250: "devis", 493: "devis"}
# A track as `session-audio/v2` writes it: PCM, 24 bits, the rate and channels its source delivered.
RATE, CHANNELS, BYTES = 48_000, 2, 3
DEVICES = {"local": "Built-in Microphone", "remote": "Built-in Speakers"}


def track(path: Path, seconds: int) -> None:
    """A WAV of silence, `seconds` long: its header, then its data left as a hole the file system need not write."""
    data = seconds * RATE * CHANNELS * BYTES
    with path.open("wb") as wav:
        wav.write(b"RIFF" + struct.pack("<I", 36 + data) + b"WAVEfmt " +
                  struct.pack("<IHHIIHH", 16, 1, CHANNELS, RATE, RATE * CHANNELS * BYTES, CHANNELS * BYTES, BYTES * 8) +
                  b"data" + struct.pack("<I", data))
        wav.truncate(44 + data)


def sentence(chance: random.Random) -> str:
    words = [chance.choice(WORDS) for _ in range(chance.randint(6, 16))]
    return (" ".join(words) + ".").capitalize()


def meeting(folder: Path, at: int, started: dt.datetime, minutes: int, chance: random.Random) -> None:
    folder.mkdir(parents=True)
    stopped = started + dt.timedelta(minutes=minutes)
    (folder / "session.json").write_text(json.dumps({
        "contract": "session-audio/v2", "started": started.isoformat(timespec="seconds"),
        "stopped": stopped.isoformat(timespec="seconds"),
        "tracks": {name: {"device": device} for name, device in DEVICES.items()}}), encoding="utf-8", newline="\n")
    for name in DEVICES:
        track(folder / f"{name}.wav", minutes * 60)
    # A point every ten seconds of each track, as capture writes them.
    (folder / "clock.jsonl").write_text("".join(
        json.dumps({"track": name, "sample": at * RATE, "at": float(at)}) + "\n"
        for at in range(0, minutes * 60, 10) for name in DEVICES), encoding="utf-8", newline="\n")
    lines = [{"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0",
              "language": "fr", "context": None}]
    start, end_of_meeting = 0.0, minutes * 60.0
    while start < end_of_meeting - 5:
        length = round(chance.uniform(2.0, 6.0), 1)
        # As `transcript/v1` has it: `me` heard on `local`, `others` on `remote` — any other line the shell skips.
        speaker = chance.choice(["me", "others"])
        lines.append({"type": "segment", "speaker": speaker, "track": "local" if speaker == "me" else "remote",
                      "voice": None, "start": round(start, 1), "end": round(start + length, 1), "text": sentence(chance)})
        start += length + round(chance.uniform(0.2, 1.5), 1)
    if at in PLACED:
        # Late in the meeting: a scan that stops at the first hit reads nearly all of it.
        lines[-3]["text"] = f"On renvoie le {PLACED[at]} vendredi, signé."
    lines.append({"type": "complete", "duration": end_of_meeting})
    (folder / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines),
                                             encoding="utf-8", newline="\n")
    made = stopped + dt.timedelta(minutes=3)
    (folder / "minutes.md").write_text(
        f"---\ncontract: minutes/v4\nmade: {made.isoformat(timespec='seconds')}\nprovider: local\nmodel: qwen3:8b\n"
        f"context: null\ntitle: {json.dumps(f'Point {at + 1}')}\n---\n\n"
        f"## Points saillants\n\nLe budget est revu. {sentence(chance)}\n\n"
        f"## Actions\n\n" + "".join(f"- {sentence(chance)}\n" for _ in range(4)) +
        "\n## Points clés\n\n" + "".join(f"- {sentence(chance)}\n" for _ in range(4)),
        encoding="utf-8", newline="\n")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("folder", type=Path)
    parser.add_argument("--count", type=int, default=500)
    parser.add_argument("--minutes", type=int, default=60)
    parser.add_argument("--seed", type=int, default=127)
    asked = parser.parse_args()
    if asked.folder.exists() and any(asked.folder.iterdir()):
        raise SystemExit(f"{asked.folder} is not empty: the meetings are made in an empty folder")
    chance = random.Random(asked.seed)
    first = dt.datetime(2026, 1, 5, 9, 0, tzinfo=dt.timezone(dt.timedelta(hours=1)))
    for at in range(asked.count):
        started = first + dt.timedelta(hours=8 * at)
        meeting(asked.folder / started.strftime("%Y-%m-%d_%H-%M"), at, started, asked.minutes, chance)


if __name__ == "__main__":
    main()
