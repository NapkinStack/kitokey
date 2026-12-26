"""Reproducer for answer.not_minutes on qwen3:8b (bench of 2026-11-25): what does the model answer?

Copied on 2026-12-04 from marc's bench (kept/bench-scripts/repro_minutes.py, #1221) as D141's oracle: #1221's case
replayed, no answer.not_minutes asked of it. Three changes: the program is KITOKEY_SUMMARY when set, the run ends
with how many answers were refused, failing when one was (an answer cut and asked again is not: D141), and its session.json is `session-audio/v3`, the one summary reads.

Builds a made-up meeting's transcript.jsonl directly — the same invented sentences as make_meeting.py, no audio —,
runs a recording proxy between kitokey-summary and an Ollama, and keeps the raw answers (content, thinking) beside
the transcript. Run OUTSIDE the agents' sandbox (it reaches Ollama on localhost):

    [KITOKEY_SUMMARY=<kitokey-summary>] [RUNS=<n>] python3 -I repro_minutes.py <folder> <ollama, e.g. http://127.0.0.1:11434> [turns, default 148] [model, default qwen3:8b]
    python3 -I repro_minutes.py --recount <a replay's printed log>     (its verdict again, counted as below)
    python3 -I repro_minutes.py --tenths <a folder with transcript.jsonl and minutes.md>     (its actions judged again)

Each run's minutes are judged too (D276, #1437): each tenth of the meeting that assigns a task has one in the actions,
and the actions of one subject follow each other. The engine is an Ollama, or one that speaks OpenAI's API (llama.cpp's
server), its address given without /v1; its key, when it asks one, is KITOKEY_PROVIDER_KEY.

The bench's meeting was 148 turns (make_meeting.py, seed 1205): drawn in the same order here, they are the same
sentences, timed as the bench's audio was (espeak-ng's length is estimated, the words are not).

Writes <folder>/answer-<n>.json for each request summary makes (it asks again once on not_minutes), and prints the
start of each answer's content and of its thinking. No real meeting: invented sentences only.
"""

import http.server, json, os, random, re, subprocess, sys, threading, urllib.error, urllib.request


def count(runs):
    """Each answer judged as summary judged it, from each run's exit code and its answers, each its done_reason and
    whether its request was asked again of the one before: an answer asked again was refused (answer.not_minutes),
    unless it was cut (length: answer.cut_retried); so was the last of a run that failed. A meeting asked in parts is
    several requests (#1864): one that follows another is no refusal. After a cut, any request counts: its lines are
    asked again in smaller parts, not the same (D276)."""
    refused, cut_retried, without = 0, 0, 0
    for code, answers in runs:
        for (reason, _), (_, again) in zip(answers, answers[1:]):
            cut_retried += reason == "length"
            refused += again and reason != "length"
        if code != 0:
            refused += bool(answers)
            without += 1
    return refused, cut_retried, without


def said(runs):
    """The replay's verdict, printed: it fails on a refused answer or a run without minutes."""
    refused, cut_retried, without = count(runs)
    attempts = sum(len(answers) for _, answers in runs)
    print(f"answer.not_minutes: {refused} of {attempts} answers; runs without minutes: {without} of {len(runs)}")
    print(f"answer.cut_retried: {cut_retried}")
    return 1 if refused or without else 0


# The invented meeting's words, drawn below; a sentence that opens so assigns a task (#1437).
WHO = ["Camille", "Hugo", "l'équipe produit", "le support", "Léa", "le client", "Samir", "la direction"]
DO = ["prépare", "relit", "envoie", "valide", "chiffre", "termine", "présente", "corrige"]
WHAT = ["la version 2.4", "le devis du projet Lumen", "les notes de version", "le planning de décembre",
        "les tests de charge", "la migration de la base", "le budget du trimestre", "la page de tarifs",
        "l'export en PDF", "le compte rendu de l'atelier", "les retours des clients", "la connexion SSO"]
ASSIGNS = ("Je pense que ", "Est-ce que ", "D'accord, on garde ", "Il faudrait que ", "Parfait, je note : ")


def named(names, text):
    """Those of `names` a text says, whatever the case, the apostrophe and the article."""
    bare = lambda words: re.sub(r"^(l'|le |la |les )", "", words)
    text = text.lower().replace("’", "'")
    return [name for name in names if re.search(rf"(?<!\w){re.escape(bare(name.lower()))}(?!\w)", text)]


def judged(folder):
    """The actions of `folder`'s minutes against its transcript, printed: whether each tenth that assigns a task has one,
    and whether a subject's follow each other. An action is true when a line that starts within 5 s of its time
    assigns that subject to that person: a time alone proves nothing (#1437)."""
    with open(os.path.join(folder, "transcript.jsonl"), encoding="utf-8") as file:
        lines = [line for line in map(json.loads, file) if line["type"] == "segment"]
    with open(os.path.join(folder, "minutes.md"), encoding="utf-8") as file:
        sections = re.split(r"^## .*$", file.read(), flags=re.M)
    lasted = lines[-1]["end"]
    tenth = lambda line: min(int(line["start"] * 10 / lasted), 9) + 1
    tasks = [line for line in lines if line["text"].startswith(ASSIGNS)]
    actions = re.findall(r"^\s*(?:[-*+]|\d+[.)]) +(.+)$", sections[2], re.M)
    kept, true, subjects = set(), 0, []
    for action in actions:
        subjects += named(WHAT, action)[:1]
        time = re.search(r"[\[(](\d+):(\d\d)[\])]\.?\s*$", action)  # in round brackets too, as some models write it
        at = int(time[1]) * 60 + int(time[2]) if time else None
        found = [line for line in tasks if at is not None and abs(int(line["start"]) - at) <= 5
                 and set(named(WHAT, line["text"])) & set(named(WHAT, action))
                 and set(named(WHO, line["text"])) & set(named(WHO, action))]
        true += bool(found)
        kept |= {tenth(line) for line in found}
    asked = {tenth(line) for line in tasks}
    missing = sorted(asked - kept)
    groups = sum(one != two for one, two in zip([None] + subjects, subjects))
    print(f"tenths with a task kept: {len(asked & kept)} of {len(asked)}; missing: {', '.join(map(str, missing)) or 'none'}")
    print(f"actions: {len(actions)}, true at their time: {true}; subjects: {len(set(subjects))}, written in {groups} groups")
    return 1 if missing or groups != len(set(subjects)) else 0


if len(sys.argv) == 3 and sys.argv[1] == "--tenths":
    sys.exit(judged(sys.argv[2]))

# `--recount <log>`: the verdict again from a replay's printed log, its runs and its answers in order.
if len(sys.argv) == 3 and sys.argv[1] == "--recount":
    log = open(sys.argv[2], encoding="utf-8").read()
    answers = re.findall(r"^--- answer \d+: done_reason=(\S+)(?: asked_again=(\w+))?", log, re.M)
    runs = []
    for code, made in re.findall(r"^run \d+: rc=(-?\d+) answers=(\d+)", log, re.M):
        # A log of before #1864 says not which were asked again: the meeting was one request, so all but the first.
        runs.append((int(code), [(reason, again == "True" if again else n > 0)
                                 for n, (reason, again) in enumerate(answers[:int(made)])]))
        answers = answers[int(made):]
    sys.exit(said(runs))

folder, upstream = sys.argv[1], sys.argv[2].rstrip("/")
turns = int(sys.argv[3]) if len(sys.argv) > 3 else 148
model = sys.argv[4] if len(sys.argv) > 4 else "qwen3:8b"
here = os.path.dirname(os.path.abspath(__file__))

random.seed(1205)
WHEN = ["avant jeudi", "d'ici vendredi", "la semaine prochaine", "demain matin", "pour la fin du mois", "dès que possible"]
SAY = [
    "Je pense que {who} {do} {what} {when}.",
    "Est-ce que {who} peut regarder {what} {when} ?",
    "D'accord, on garde {what} pour {when}, et {who} s'en occupe.",
    "Le point bloquant reste {what} : {who} attend une réponse.",
    "Bonne question. Sur {what}, les chiffres baissent de {n} pour cent ce mois-ci.",
    "On a eu {n} tickets sur {what} depuis lundi, c'est moins que prévu.",
    "Il faudrait que {who} {do} {what}, sinon on décale {when}.",
    "Parfait, je note : {who} {do} {what} {when}.",
]
sentence = lambda: random.choice(SAY).format(who=random.choice(WHO), do=random.choice(DO), what=random.choice(WHAT),
                                             when=random.choice(WHEN), n=random.randint(3, 48))

os.makedirs(folder, exist_ok=True)
json.dump({"contract": "session-audio/v3", "started": "2026-11-23T14:30:00+01:00", "stopped": "2026-11-23T15:00:00+01:00",
           "tracks": {"local": {"device": "none: an invented meeting, no audio"}}},
          open(os.path.join(folder, "session.json"), "w"))
lines = [{"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0",
          "language": "fr", "context": None}]
at, turn = 0.0, 0
while turn < turns:
    me = turn % 2 == 0
    turn_said = [sentence() for _ in range(random.randint(1, 4))]
    # One segment a sentence, as Whisper cut the bench's turns: each line carries its own time and speaker.
    for text in turn_said:
        length = len(text) / 14  # espeak-ng at -s 155: some 14 characters a second (the times only)
        lines.append({"type": "segment", "speaker": "me" if me else "others", "track": "local" if me else "remote",
                      "voice": None, "start": round(at, 2), "end": round(at + length, 2), "text": text})
        at += length + 0.1
    at += random.uniform(0.3, 1.2)
    turn += 1
with open(os.path.join(folder, "transcript.jsonl"), "w") as f:
    f.writelines(json.dumps(line, ensure_ascii=False) + "\n" for line in lines)
print(f"transcript: {turn} turns, {sum(len(l.get('text', '')) for l in lines)} characters")

answers = []


def read(body):
    """An answer's text, thinking and end, sent whole or in pieces: Ollama's lines or OpenAI's events, as summary reads them."""
    text = body.decode("utf-8")
    try:
        pieces = [json.loads(text)]
    except ValueError:
        lines = [line.removeprefix("data:").strip() for line in text.splitlines()
                 if not line.startswith((":", "event:", "id:", "retry:"))]
        pieces = [json.loads(line) for line in lines if line and line != "[DONE]"]
    answer = {"content": "", "thinking": "", "done_reason": None, "eval_count": None, "prompt_eval_count": None}
    for piece in pieces:
        choice = (piece.get("choices") or [{}])[0]
        message = choice.get("delta") or choice.get("message") or piece.get("message") or {}
        usage, timings = piece.get("usage") or {}, piece.get("timings") or {}
        answer["content"] += message.get("content") or ""
        answer["thinking"] += message.get("thinking") or message.get("reasoning_content") or ""
        for name, *said in (
            ("done_reason", choice.get("finish_reason"), piece.get("done_reason")),
            ("eval_count", piece.get("eval_count"), usage.get("completion_tokens"), timings.get("predicted_n")),
            ("prompt_eval_count", piece.get("prompt_eval_count"), usage.get("prompt_tokens"), timings.get("prompt_n")),
        ):
            answer[name] = next((value for value in said if value is not None), answer[name])
    return answer


class Proxy(http.server.BaseHTTPRequestHandler):
    def forward(self, method):
        body = self.rfile.read(int(self.headers.get("Content-Length", 0) or 0)) if method == "POST" else None
        headers = {"Content-Type": self.headers.get("Content-Type", "application/json")}
        if self.headers.get("Authorization"):
            headers["Authorization"] = self.headers["Authorization"]
        request = urllib.request.Request(upstream + self.path, data=body, method=method, headers=headers)
        try:
            with urllib.request.urlopen(request, timeout=7200) as response:
                data, status = response.read(), response.status
        except urllib.error.HTTPError as refused:  # an engine that is no Ollama says 404 to its questions
            data, status = refused.read(), refused.code
        if method == "POST" and self.path.endswith(("/chat", "/chat/completions")) and status == 200:
            n = len(answers) + 1
            open(os.path.join(folder, f"answer-{n}.json"), "wb").write(data)
            open(os.path.join(folder, f"request-{n}.json"), "wb").write(body)
            answers.append({**read(data), "again": bool(answers) and answers[-1]["body"] == body, "body": body})
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.forward("GET")

    def do_POST(self):
        self.forward("POST")

    def log_message(self, *args):
        pass


server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Proxy)
threading.Thread(target=server.serve_forever, daemon=True).start()
port = server.server_address[1]
summary = os.environ.get("KITOKEY_SUMMARY") or os.path.join(here, "bin", "kitokey-summary")
import shutil, time
runs = int(os.environ.get("RUNS", "1"))
# Each run on a copy of the meeting, its minutes.md not there; each answer judged by count() below.
attempts, took_all, runs_seen, short = 0, [], [], 0
for run_n in range(1, runs + 1):
    work = os.path.join(folder, f"run-{run_n}") if runs > 1 else folder
    if runs > 1:
        os.makedirs(work, exist_ok=True)
        for name in ("session.json", "transcript.jsonl"):
            shutil.copy(os.path.join(folder, name), work)
    first = len(answers)
    started = time.monotonic()
    result = subprocess.run([summary, work, "--provider", f"http://127.0.0.1:{port}/v1", "--model", model],
                            capture_output=True, text=True)
    took = time.monotonic() - started
    took_all.append(took)
    made = len(answers) - first
    attempts += made
    runs_seen.append((result.returncode, [(answer["done_reason"], n > 0 and answer["again"])
                                          for n, answer in enumerate(answers[first:])]))
    print(f"run {run_n}: rc={result.returncode} answers={made} took {took:.1f} s {result.stderr.strip()[:160]}")
    if result.returncode == 0:
        short += judged(work)
server.shutdown()
if runs > 1:
    print(f"answers: {attempts}; median time {sorted(took_all)[len(took_all) // 2]:.1f} s")
for n, answer in enumerate(answers, 1):
    content, thinking = answer["content"], answer["thinking"]
    print(f"--- answer {n}: done_reason={answer['done_reason']} asked_again={answer['again']} eval_count={answer['eval_count']} "
          f"prompt_eval_count={answer['prompt_eval_count']} content={len(content)} chars thinking={len(thinking)} chars")
    print("content starts:", repr(content[:200]))
# D141: an answer refused (answer.not_minutes) or a run without minutes fails the replay; an answer cut and
# asked again (answer.cut_retried) does not. D276: so do minutes without a task of each tenth, or not grouped.
print(f"minutes short of a tenth or not grouped: {short} of {runs}")
sys.exit(max(said(runs_seen), min(short, 1)))
