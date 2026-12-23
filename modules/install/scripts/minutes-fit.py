"""The context Kitokey starts kitokey-llm for holds what kitokey-summary then sends it (#1805): both
programs the package's own, neither a stand-in. The window sizes the context from the transcript before the
request is written; one longer is refused by the engine, and the minutes are not written (#1798).

Run as the user, as start-as-user.py is: `python3 minutes-fit.py <driver>`. Kitokey is started with, in
kitokey-llm's place, a server that keeps the context it is started for (`-c`) and the request it is sent,
and refuses it: no model is loaded, nothing is written. Each invented meeting is asked its minutes, in the
general format then in a person's own at its longest. Prints one line of JSON: for each, the context asked,
and the most tokens the request and its answer may take.
"""

import http.server
import importlib
import json
import os
import pathlib
import re
import sys
import tempfile
import time

# How Qwen splits a text before it looks for its tokens, but for contractions: a word with the space or sign
# before it, a digit alone, signs, spaces.
PIECE = re.compile(r"[^\r\n\w]?[^\W\d_]+|\d| ?(?:[^\s\w]|_)+[\r\n]*|\s*[\r\n]+|\s+")


def tokens_at_most(text: str) -> int:
    """At least the tokens Qwen3 makes of a request, without its vocabulary: one for every three bytes begun of each
    piece. An estimate, not a proof: a rare word alone may take one more. On whole requests, against the vocabulary
    itself (llama.cpp b12774's ggml-vocab-qwen2, 2026-12-22), 1.06 times the real count for one-word lines, 1.26 and 1.44
    for French, 1.50 for English, 1.82 for the rules alone."""
    return sum(-(-len(piece.encode()) // 3) for piece in PIECE.findall(text))


def engine(kept: str, given: list[str]) -> None:
    """In kitokey-llm's place: ready at once, one request kept, then gone — the next meeting's context is asked
    anew, never one left larger by the meeting before."""

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            self.answer(200 if self.path == "/health" else 404)

        def do_POST(self) -> None:
            body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
            said = {"pid": os.getpid(), "context": int(given[given.index("-c") + 1]), "body": body}
            pathlib.Path(kept + ".part").write_text(json.dumps(said), encoding="utf-8")
            os.replace(kept + ".part", kept)
            self.answer(400)
            self.server.asked = True

        def answer(self, status: int) -> None:
            self.send_response(status)
            self.send_header("Content-Length", "0")
            self.end_headers()

        def log_message(self, *_: object) -> None:
            pass

    server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
    server.asked = False
    print(f"server is listening on http://127.0.0.1:{server.server_port}", file=sys.stderr, flush=True)
    while not server.asked:
        server.handle_request()


SAID = [
    "Il faudrait que l'équipe termine la nouvelle version avant la fin du mois, sinon on décale la présentation.",
    "D'accord, je prépare le compte rendu de l'atelier et je l'envoie à tout le monde demain matin.",
    "Est-ce qu'on a eu une réponse du fournisseur concernant les délais de livraison ?",
    "Pas encore, je les relance cet après-midi et je vous tiens au courant dès que possible.",
    "Le problème, c'est que personne n'a vérifié les chiffres présentés à la réunion précédente.",
    "On garde donc la première proposition, et on réexaminera la seconde après les congés d'été.",
]
FIGURES = [
    "Le numéro est le 06 12 34 56 78, et le bureau le 01 98 76 54 32.",
    "On passe de 125 400 euros à 131 750 euros, soit 5,1 % de plus.",
    "Le compte est FR76 3000 4000 0312 3456 7890 143, à créditer le 14/03/2027.",
]
WORDS = ["Oui.", "Non.", "Ok.", "Ah."]
# Each close under a step of the window's context (computed 2026-12-22): 5 to 9 more lines, and it asks 4,096 tokens
# more. So little is left over, and a request grown past its allowance is seen; the short one shows it first.
MEETINGS = {
    "a short French meeting": [SAID[at % len(SAID)] for at in range(60)],
    "a long French meeting": [SAID[at % len(SAID)] for at in range(440)],
    "one-word lines": [WORDS[at % len(WORDS)] for at in range(1380)],
    "lines of figures": [FIGURES[at % len(FIGURES)] for at in range(370)],
}
# How long a line lasts, in seconds. From 30 minutes on, kitokey-summary asks an engine a meeting in two halves (#1437), in its
# own format or « general »: each is shorter than what the context is sized for. Every meeting here is under that, so asked
# whole, the longest request there is. A person's own format is asked whole at any length.
LASTS = 1.0


def write(folder: pathlib.Path, lines: list[str]) -> None:
    """A meeting as capture then transcription leave one (contracts session-audio/v2 and transcript/v1)."""
    folder.mkdir(parents=True)
    session = {"contract": "session-audio/v2", "started": "2026-11-05T10:00:00+01:00", "stopped": "2026-11-05T12:00:00+01:00", "tracks": {"local": {"device": "Mic"}}}
    (folder / "session.json").write_text(json.dumps(session), encoding="utf-8")
    written = [{"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "invented", "language": "fr", "context": None}]
    for at, text in enumerate(lines):
        speaker, track = (("me", "local"), ("others", "remote"))[at % 2]
        written.append({"type": "segment", "speaker": speaker, "track": track, "voice": None, "start": at * LASTS, "end": (at + 1) * LASTS, "text": text})
    written.append({"type": "complete", "duration": len(lines) * LASTS})
    (folder / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in written), encoding="utf-8")


def gone(pid: int) -> bool:
    try:
        return pathlib.Path(f"/proc/{pid}/stat").read_text().rpartition(")")[2].split()[0] == "Z"
    except FileNotFoundError:
        return True


def main(driver: str) -> None:
    work = pathlib.Path(tempfile.mkdtemp())
    kept = work / "asked.json"
    stand_in = work / "kitokey-llm"
    stand_in.write_text(f'#!/bin/sh\nexec python3 "{os.path.abspath(__file__)}" --engine "{kept}" "$@"\n')
    stand_in.chmod(0o755)
    os.environ["KITOKEY_LLM"] = str(stand_in)
    made = []
    with importlib.import_module("start-as-user").started(driver) as invoke:
        folder = pathlib.Path(invoke("listed")["folder"]).expanduser()
        # The model, never read: a file under its name, where Kitokey keeps its models.
        engine_of = invoke("minutes_shown")
        model = pathlib.Path("~/.local/share/kitokey/models").expanduser() / engine_of["llm_model"]
        model.parent.mkdir(parents=True, exist_ok=True)
        model.touch()
        # As long as the format's editor lets it be: six sections, 40 characters of title, 200 of what goes in it.
        sections = [{"title": f"{place} {'détaillé' * 5}"[:40], "about": ("Écris précisément ce qui a été décidé, réglé ou différé ; " * 4)[:200]}
                    for place in ("un", "deux", "trois", "quatre", "cinq", "six")]
        own = invoke("format_changed", change={"change": "made", "name": "Longest", "sections": sections, "actions": 5})["structure"]
        for structure, called in (("general", "the general format"), (own, "a person's own format")):
            invoke("format_changed", change={"change": "default", "structure": structure})
            for number, (what, lines) in enumerate(MEETINGS.items()):
                name = f"2026-11-05_1{number}-{'00' if structure == 'general' else '30'}"
                write(folder / name, lines)
                kept.unlink(missing_ok=True)
                invoke("minutes_asked", name=name)
                until = time.monotonic() + 20
                while not kept.exists() and time.monotonic() < until:
                    time.sleep(0.1)
                if not kept.exists():
                    made.append({"what": f"{what}, {called}", "context": 0, "needs": 0})
                    continue
                asked = json.loads(kept.read_text(encoding="utf-8"))
                while not gone(asked["pid"]) and time.monotonic() < until:
                    time.sleep(0.05)
                request = "".join(message["content"] for message in asked["body"]["messages"])
                # The whole meeting and the format chosen are in what is counted.
                whole = request.count(lines[0]) >= lines.count(lines[0]) and (structure == "general" or sections[5]["about"] in request)
                needs = tokens_at_most(request) + asked["body"]["max_tokens"] if whole else 0
                made.append({"what": f"{what}, {called}", "context": asked["context"], "needs": needs})
    print(json.dumps({"made": made}))


if __name__ == "__main__":
    if sys.argv[1] == "--engine":
        engine(sys.argv[2], sys.argv[3:])
    else:
        main(sys.argv[1])
