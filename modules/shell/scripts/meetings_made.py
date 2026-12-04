#!/usr/bin/env python3
"""Meetings made for measuring the search (D127, criterion 2): COUNT folders of MINUTES each, as Kitokey writes
them — `session.json`, a whole `transcript.jsonl` of a line every few seconds, a `minutes.md` of `minutes/v4` —,
nothing of a real meeting. The same seed makes the same meetings, so two runs measure the same files.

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


def sentence(chance: random.Random) -> str:
    words = [chance.choice(WORDS) for _ in range(chance.randint(6, 16))]
    return (" ".join(words) + ".").capitalize()


def meeting(folder: Path, at: int, started: dt.datetime, minutes: int, chance: random.Random) -> None:
    folder.mkdir(parents=True)
    stopped = started + dt.timedelta(minutes=minutes)
    (folder / "session.json").write_text(json.dumps({
        "contract": "session-audio/v2", "started": started.isoformat(timespec="seconds"),
        "stopped": stopped.isoformat(timespec="seconds"), "tracks": {}}), encoding="utf-8", newline="\n")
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
