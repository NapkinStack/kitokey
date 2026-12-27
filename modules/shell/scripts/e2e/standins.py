"""The window's e2e: standins (moved from e2e_window.py, D234)."""
from __future__ import annotations
import functools
import http.server
import json
import re
import sys
import threading
from pathlib import Path


BINARY, WORK = Path(sys.argv[1]), Path(sys.argv[2])


# kitokey-summary played here: it says what it was given — its arguments, the key in its
# environment, the context it would send (D59), read where the real one reads it. A test refuses a
# key at openrouter.ai and answers elsewhere; minutes are written, naming their context as the
# real ones do, the way it was called kept beside them. Nothing leaves the machine. Where a scenario
# stands a service in ($STANDIN, D60), a request for a provider elsewhere than this computer is sent
# to it, as the real one would send it there, and the minutes name the host that answered.
SUMMARY = WORK / "kitokey-summary"


SUMMARY.write_text(
    """#!/bin/sh
here=$(dirname "$0")
printf '%s\\n' "$*" > "$here/summary-args"
printf '%s' "${KITOKEY_PROVIDER_KEY:-none}" > "$here/summary-key"
# The names of a meeting's voices (D255): none, where a scenario says nothing of them.
[ "$1" = --names ] && { echo '{"event": "proposed", "voices": {}}'; exit 0; }
if [ "$1" != --test ]; then
  provider=local
  case "$3" in http://127.0.0.1*|http://localhost*) ;; *) provider=$(python3 -c "$HOST" "$3"); [ -n "$STANDIN" ] && python3 -c "$SEND" "$STANDIN/write";; esac
  [ -e "$here/slow-minutes" ] && sleep 3
  # Held until the scenario opens the gate (D92): the minutes then written as usual.
  while [ -e "$here/gate-minutes" ]; do sleep 0.1; done
  # Held, as a model answering slowly (D92): its number and its child's — deaf to TERM — noted, then waits.
  if [ -e "$here/hold-minutes" ]; then
    echo '{"event": "sending", "host": "h", "model": "m", "characters": 1}'
    echo $$ > "$here/held-minutes"; ( trap '' TERM; exec sleep 60 ) & echo $! > "$here/held-minutes-child"; sleep 60; exit 0
  fi
  [ -e "$here/fail-minutes" ] && { echo '{"event": "failed", "code": "answer.not_minutes"}'; echo "kitokey-summary: the provider's answer is not minutes" >&2; exit 1; }
  [ -e "$here/fail-plainly" ] && { echo "kitokey-summary: a failure no code names" >&2; exit 1; }
  context=$(python3 -c "$CONTEXT" "$1")
  printf '%s' "$context" > "$here/summary-context"
  echo '{"event": "sending", "host": "h", "model": "m", "characters": 1}'
  named=""; [ -n "$STANDIN" ] && named="provider: $provider\\n"
  # A format given (D130): minutes/v5 in it, as the real one writes them — its file's structure and sections.
  [ "$6" = --format ] && { python3 -c "$FIFTH" "$1" "$7" "$5"; echo '{"event": "written", "file": "x"}'; exit 0; }
  printf -- "---\\ncontract: minutes/v1\\n${named}model: %s\\ncontext: %s\\n---\\n\\n## A\\n\\n## B\\n\\n## C\\n" "$5" "$context" > "$1/minutes.md"
  echo '{"event": "written", "file": "x"}'
  exit 0
fi
[ -e "$here/test-code" ] && { echo '{"event": "sending", "host": "h", "model": "m", "characters": 1}'; echo '{"event": "failed", "code": "'"$(cat "$here/test-code")"'"}'; echo; echo "an earlier line" >&2; echo "kitokey-summary: raw words of the provider" >&2; exit 1; }
case "$*" in *openrouter.ai*) echo "kitokey-summary: the provider at openrouter.ai refused the key" >&2; exit 1;; esac
echo '{"event": "sending"}'
echo '{"event": "answered"}'
"""
)


SUMMARY.chmod(0o755)


# kitokey-export played here, as exporting/v1 says it (D108, D109): its arguments and its input
# kept beside it; the file asked for written whole at `to` — the meeting's minutes, as an md would
# hold them —, then `written`; with `export-refuse` there, `failed` with `file.unwritable`, nothing written;
# with `export-slow` there, it waits for that file to go, 10 s at most.
EXPORTER = WORK / "kitokey-export"


EXPORTER.write_text(
    """#!/bin/sh
here=$(dirname "$0")
printf '%s\\n' "$*" > "$here/export-args"
cat > "$here/export-input"
waited=0
while [ -e "$here/export-slow" ] && [ $waited -lt 100 ]; do sleep 0.1; waited=$((waited + 1)); done
if [ -e "$here/export-refuse" ]; then
  echo '{"event": "failed", "code": "file.unwritable"}'
  echo "kitokey-export: the file could not be written" >&2
  exit 1
fi
python3 - "$1" "$here/export-input" <<'END'
import json, pathlib, sys
to = pathlib.Path(json.loads(pathlib.Path(sys.argv[2]).read_text())["to"])
written = to.with_name(to.name + ".part")
args = (pathlib.Path(sys.argv[2]).parent / "export-args").read_text().split()
summary = (pathlib.Path(sys.argv[1]) / "minutes.md").read_text()
# What exporting/v1 promises, no more: `md` is CommonMark under a YAML front matter (l. 39), its first bytes « --- »;
# `pdf` a PDF (l. 40), whose first bytes are « %PDF- » (ISO 32000-2, 7.5.2). Written beside, then renamed (l. 95).
written.write_bytes(b"%PDF-1.7\\n" + summary.encode() if args[args.index("--format") + 1] == "pdf" else summary.encode())
written.replace(to)
print(json.dumps({"event": "written", "file": str(to), "bytes": to.stat().st_size}))
END
"""
)


EXPORTER.chmod(0o755)


# kitokey-transcription played here: a whole transcript, naming the model it was given — a
# service's by its host, as the real one names it; where a scenario stands the service in
# ($STANDIN, D60), its request is sent to it, as the real one would send the sound there.
# kitokey-send played here (posting/v1, D110): each call kept beside it — its arguments, and its input,
# where the address is, a secret — and answered as the real one judges an address: `https:` to a host
# that is not this computer is checked; anything else refused. It never sends anything anywhere: a send's
# outcome is played by the address's host (gone, busy, offline, silent; any other: sent).
SENDER = WORK / "kitokey-send"


SENDER.write_text(
    """#!/usr/bin/env python3
import json, sys
from pathlib import Path
said = sys.stdin.read()
with open(Path(sys.argv[0]).parent / "send-calls.jsonl", "a") as calls:
    calls.write(json.dumps({"args": sys.argv[1:], "input": said}) + "\\n")
address = json.loads(said)["address"]
host = address.split("://", 1)[-1].split("/", 1)[0]
if address.startswith("https://") and host not in ("127.0.0.1", "localhost") and not host.startswith("192.168."):
    # A send (not --check): the destination's answer played by its host, as posting/v1 names each outcome.
    played = {"gone.example": ("destination.gone", None), "busy.example": ("destination.busy", 30), "later.example": ("destination.busy", None),
              "offline.example": ("network.unreachable", None), "silent.example": ("destination.silent", None)}
    if "--check" not in sys.argv and host in played:
        code, after = played[host]
        print(json.dumps({"event": "failed", "code": code, **({"retry_after": after} if after else {})}))
        print("kitokey-send: the destination did not take it", file=sys.stderr)
        sys.exit(1)
    print(json.dumps({"event": "checked" if "--check" in sys.argv else "sent"}))
    sys.exit(0)
print(json.dumps({"event": "failed", "code": "address.refused"}))
print("kitokey-send: the address is refused: it is not https, or it points to this computer or its network", file=sys.stderr)
sys.exit(1)
"""
)


SENDER.chmod(0o755)


# The system's browser stood in (D115): it writes down the address it is handed and opens nothing.
BROWSER = WORK / "browser"


BROWSER.write_text('#!/bin/sh\nprintf \'%s\\n\' "$1" >> "$(dirname "$0")/browsed.txt"\n')


BROWSER.chmod(0o755)


HEARING = WORK / "kitokey-transcription"


HEARING.write_text(
    """#!/bin/sh
printf '%s\\n' "$*" > "$(dirname "$0")/hearing-args"
# Tester (D43, D63): the key it was given kept beside; a model that gives no times refused, as the real one says it.
if [ "$1" = --test ]; then
  printf '%s' "${KITOKEY_PROVIDER_KEY:-none}" > "$(dirname "$0")/hearing-key"
  [ -e "$(dirname "$0")/test-code" ] && { echo '{"event": "started"}'; echo '{"event": "failed", "code": "'"$(cat "$(dirname "$0")/test-code")"'"}'; echo; echo "an earlier line" >&2; echo "kitokey-transcription: raw words of the service" >&2; exit 1; }
  exit 0
fi
# A service that fails a meeting names its cause (D273): the code the file holds, none when it is empty.
[ -s "$(dirname "$0")/fail-hearing" ] && echo '{"event": "failed", "code": "'"$(cat "$(dirname "$0")/fail-hearing")"'"}'
[ -e "$(dirname "$0")/fail-hearing" ] && { echo "kitokey-transcription: the engine stopped" >&2; exit 1; }
engine=whisper.cpp
model=$(basename "$3" .bin)
if [ "$2" = --provider ]; then
  engine=$(python3 -c "$HOST" "$3"); model=$5
  [ -n "$STANDIN" ] && python3 -c "$SEND" "$STANDIN/hear"
fi
[ -e "$(dirname "$0")/slow-hearing" ] && sleep 3
# Held until the scenario opens the gate (D92): the transcript then made as usual.
while [ -e "$(dirname "$0")/gate-hearing" ]; do sleep 0.1; done
# Held, as a long meeting heard (D92): a transcript begun, its number and its child's — deaf to TERM — noted, then waits.
if [ -e "$(dirname "$0")/hold-hearing" ]; then
  printf '{"type":"header","contract":"transcript/v1","engine":"%s","model":"%s","language":null,"context":null}\n' "$engine" "$model" > "$1/transcript.jsonl"
  # Told to stop, it finishes all the same when the scenario says so: a transcript written after « Annuler ».
  [ -e "$(dirname "$0")/hold-hearing-finish" ] && trap 'printf '"'"'{"type":"complete","duration":1.0}\n'"'"' >> "$1/transcript.jsonl"; exit 0' TERM
  echo $$ > "$(dirname "$0")/held-hearing"; ( trap '' TERM; exec sleep 60 ) & echo $! > "$(dirname "$0")/held-hearing-child"; sleep 60; exit 0
fi
context=$(python3 -c "$CONTEXT" "$1")
# As long as its recording when that one lasted: less sound than was recorded is an error Kitokey reports (D269).
sound=1.0
[ -e "$(dirname "$0")/recorded" ] && read -r seconds folder < "$(dirname "$0")/recorded" && [ "$folder" = "$1" ] && [ "$seconds" -ge 10 ] && sound=$seconds.0
# A call heard (D232): its transcript holds a line of the call's track and is dated, so that the voices step follows it.
if [ -e "$(dirname "$0")/call-hearing" ]; then
  printf '{"type":"header","contract":"transcript/v1","engine":"%s","model":"%s","language":null,"context":%s}\\n{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"On commence ?"}\\n{"type":"segment","speaker":"others","track":"remote","start":1.5,"end":2.5,"text":"Oui."}\\n{"type":"complete","duration":3.0,"made":"2026-12-14T10:30:00+01:00"}\\n' "$engine" "$model" "$context" > "$1/transcript.jsonl"
  exit 0
fi
printf '{"type":"header","contract":"transcript/v1","engine":"%s","model":"%s","language":null,"context":%s}\\n{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Refait avec %s."}\\n{"type":"complete","duration":%s}\\n' "$engine" "$model" "$context" "$model" "$sound" > "$1/transcript.jsonl"
"""
)


HEARING.chmod(0o755)


# kitokey-capture played here: it says it started, then each source's level ten times a second,
# until it is told to stop. No device, nobody recorded.
RECORDER = WORK / "kitokey-capture"


RECORDER.write_text(
    """#!/bin/bash
here=$(dirname "$0")
# The system's microphones, as the scenario lists them (D74): none, the list is not offered.
if [ "$1" = microphones ]; then
  # Slow to answer, when the scenario says so: a choice is made before the list is read (D74).
  [ -e "$here/microphones-slow" ] && sleep 1
  if [ -e "$here/microphones-unread" ]; then echo "the system's microphones could not be read" >&2; exit 1; fi
  [ -e "$here/microphones" ] && cat "$here/microphones"
  exit 0
fi
# Tracks left as WAV kept as FLAC (D278), as recording/v1's *Keeping later* says it: for each FLAC the scenario gives in
# `keeps`, put in place whole, its WAV gone after it; with `keep-slow` there, it waits for that file to go. A line or its
# input closed stops it before the next track. Each run and each stop noted. Nothing given, nothing kept.
if [ "$1" = keep ]; then
  echo "$2" >> "$here/keep-runs"
  [ -d "$here/keeps" ] || exit 0
  for flac in "$here"/keeps/*/*.flac; do
    track=$(basename "$flac" .flac); folder="$2/$(basename "$(dirname "$flac")")"
    [ -e "$folder/$track.wav" ] || continue
    while :; do
      read -t 0.1 line; got=$?
      [ "$got" -gt 128 ] || { echo "${line:-closed}" >> "$here/keep-told"; exit 0; }
      [ -e "$here/keep-slow" ] || break
    done
    cp "$flac" "$folder/$track.flac.part" && mv "$folder/$track.flac.part" "$folder/$track.flac" && rm -f "$folder/$track.wav"
  done
  exit 0
fi
# Listening for « Vérifier le son » (D88): a real stream on the run's microphone, held as capture holds
# its own, read in the graph by the scenario; each side's level ten times a second — the meeting's loud
# while the scenario says it hears the test sound —; ended by « stop », its input closed or a signal.
if [ "$1" = listen ]; then
  printf '%s\n' "$*" > "$here/listen-args"
  rm -f "$here/listen-ended" "$here/listen-told" "$here/listen-how"
  # A program named as capture is, so that its stream is Kitokey's own for the shell's watcher (D30):
  # a copy of pw-cat, told to record — its name no longer says it.
  mkdir -p "$here/own"; [ -x "$here/own/kitokey-capture" ] || cp "$(command -v pw-cat)" "$here/own/kitokey-capture"
  "$here/own/kitokey-capture" --record --target kitokey_e2e_check_mic "$here/listen.wav" & held=$!
  # Written whole, then renamed over: a scenario that sees the file reads its time, never an empty one (#891).
  # How it ended goes to listen-how, one line each time — told, eof or term —, for the check's got (#1550).
  ended() { echo "$1" >> "$here/listen-how"; kill "$held" 2>/dev/null; wait "$held" 2>/dev/null; date +%s.%N > "$here/listen-ended.part"; mv "$here/listen-ended.part" "$here/listen-ended"; exit 0; }
  trap 'ended term' TERM INT
  headset=false; [ -e "$here/listen-headset" ] && headset=true
  echo '{"event":"device","source":"me","device":"Kitokey e2e mic","headset":'$headset'}'
  echo '{"event":"device","source":"others","device":"Kitokey e2e output"}'
  told=
  while :; do
    # Its time up on a line half come, `read` gives that half and the next one the rest: both kept, or « stop » reads « top ».
    read -t 0.1 line; got=$?; told+=$line
    if [ "$got" = 0 ]; then echo "$told" > "$here/listen-told"; ended told; fi
    [ "$got" -gt 128 ] || ended eof
    loud=0.05; [ -e "$here/listen-loud" ] && loud=0.8
    # The call never heard, where the scenario says so (D227's silent line).
    [ -e "$here/listen-silent" ] && loud=0
    echo '{"event":"level","source":"me","level":0.4}'
    echo '{"event":"level","source":"others","level":'$loud'}'
  done
fi
printf '%s\\n' "$*" > "$here/recorder-args"
# Its meeting's folder and times: the scenarios' fixed ones, or another a scenario names (D103's screenshots).
at=${KITOKEY_E2E_RECORDED_AT:-2026-10-18T12:00:00+02:00}; until=${KITOKEY_E2E_RECORDED_UNTIL:-2026-10-18T12:00:05+02:00}
folder="$2/${KITOKEY_E2E_RECORDED:-2026-10-18_12-00}"; mkdir -p "$folder"
printf '{"contract":"session-audio/v2","started":"%s","tracks":{}}' "$at" > "$folder/session.json"
# Stopped with a track the window plays, where the scenario asks it (`playable-track`, a WAV it wrote; D121 criterion 5):
# the page then draws its player's card at rest. Unasked, no track, as before.
tracks='{}'; track=""
if [ -e "$2/playable-track" ]; then tracks='{"local":{"device":"Mic"}}'; track="$2/playable-track"; fi
written() {
  echo "$SECONDS $folder" > "$here/recorded"
  if [ -n "$track" ]; then cp "$track" "$folder/local.wav"; echo '{"track":"local","sample":0,"at":0.0}' > "$folder/clock.jsonl"; fi
  printf '{"contract":"session-audio/v2","started":"%s","stopped":"%s","tracks":%s}' "$at" "$until" "$tracks" > "$folder/session.json"
}
# As recording/v1 says, where the scenario asks it (`faithful-recorder`, CC): its reader gone, it goes on
# (#773); its input closed stops nothing; a termination signal stops it as `stop` does — `session.json` says
# `stopped`, and it ends well. Unasked, it dies with its reader, as every other scenario has it (s961b2).
# Not everywhere yet: AZ leaves a recording behind that its next window, faithfully, finds (#981, D104).
faithful=false
if [ -e "$2/faithful-recorder" ]; then
  faithful=true
  trap '' PIPE
  echo $$ > "$here/recorder-pid"
  stopped() { written; echo '{"event":"stopped","folder":"'"$folder"'","seconds":5.0}'; exit 0; }
  trap stopped TERM INT
fi
me='"Mic"'
# No microphone to open, when the scenario says so (D49).
if [ -e "$2/waiting-me" ]; then echo '{"event":"unavailable","source":"me","reason":"none"}'; me='"unavailable"'; fi
echo '{"event":"started","folder":"'"$folder"'","sources":{"me":'"$me"',"others":"Speaker"}}'
# Both sides' levels drawn from a seed, where the scenario gives one (`store-levels`, D176): a call's voices, never
# a fixed level, the same at each run of it. A linear congruential generator's (glibc's constants).
seed=""
[ -e "$2/store-levels" ] && seed=$(cat "$2/store-levels")
level() { seed=$(( (seed * 1103515245 + 12345) % 2147483648 )); echo '{"event":"level","source":"'"$1"'","level":0.'$(( seed / 65536 % 9 + 1 ))'}'; }
n=0
while :; do
  read -t 0.1 line; got=$?
  # A line — `stop` — ends it; faithful, its input closed (1) stops nothing: it waits, as the real one records on.
  [ "$got" = 0 ] && break
  [ "$got" = 1 ] && $faithful && sleep 0.1
  n=$((n + 1))
  # Levels at silence as long as the scenario says so; what capture says of a silence, when it does (D49).
  if [ -e "$2/hush" ]; then echo '{"event":"level","source":"me","level":0}'; echo '{"event":"level","source":"others","level":0}'
  elif [ -n "$seed" ]; then level me; level others
  else
    [ -e "$2/waiting-me" ] || echo '{"event":"level","source":"me","level":0.'$((n % 9 + 1))'}'
    echo '{"event":"level","source":"others","level":0.5}'
  fi
  if [ -e "$2/nothing-me" ]; then rm "$2/nothing-me"; echo '{"event":"silent","source":"me","nothing":true}'; fi
  if [ -e "$2/silent-others" ]; then rm "$2/silent-others"; echo '{"event":"silent","source":"others"}'; fi
  if [ -e "$2/heard-me" ]; then rm "$2/heard-me"; echo '{"event":"heard","source":"me"}'; fi
  if [ -e "$2/heard-others" ]; then rm "$2/heard-others"; echo '{"event":"heard","source":"others"}'; fi
  # A device changed, or gone, when the scenario says so (D31, D33).
  if [ -e "$2/move" ]; then rm "$2/move"; echo '{"event":"device","source":"me","device":"AirPods Pro"}'; fi
  if [ -e "$2/lose" ]; then rm "$2/lose"; echo '{"event":"device","source":"others","device":null}'; fi
  # The microphone named gone, Auto taking over, and back (D74).
  if [ -e "$2/mic-gone" ]; then rm "$2/mic-gone"; echo '{"event":"microphone_gone"}'; echo '{"event":"device","source":"me","device":"Default"}'; fi
  if [ -e "$2/mic-back" ]; then d=$(cat "$2/mic-back"); rm "$2/mic-back"; echo '{"event":"microphone_back"}'; echo '{"event":"device","source":"me","device":"'"$d"'"}'; fi
  # A headset's back with no call on it: said back, what stood in closes, no stream.
  if [ -e "$2/mic-back-waits" ]; then rm "$2/mic-back-waits"; echo '{"event":"microphone_back"}'; echo '{"event":"device","source":"me","device":null}'; fi
  # Another device that reads as the one chosen, which is not back.
  if [ -e "$2/mic-same" ]; then d=$(cat "$2/mic-same"); rm "$2/mic-same"; echo '{"event":"device","source":"me","device":"'"$d"'"}'; fi
done
written
echo '{"event":"stopped","folder":"'"$folder"'","seconds":5.0}'
"""
)


RECORDER.chmod(0o755)


# What Tester says of each cause its program names (D72), as `src/words.rs` says it in French.
TEST_CAUSES = [
    ("provider.refused_key", "Le service a refusé la clé d’API. Saisissez-la à nouveau dans les Réglages."),
    ("provider.unknown_model", "Le service ne reconnaît pas ce modèle ou cette adresse. Vérifiez-les dans les Réglages."),
    ("provider.no_times", "Ce modèle ne fournit pas d’horodatage. Choisissez-en un qui en fournit dans les Réglages."),
    ("provider.no_credit", "Crédit insuffisant chez le service. Rechargez votre compte, puis réessayez."),
    ("provider.too_many", "Le service limite le nombre de demandes, ou votre quota est atteint. Patientez, ou vérifiez votre abonnement."),
    ("provider.down", "Le service rencontre un problème. Réessayez plus tard. Si le modèle tourne sur cet ordinateur, il est peut-être trop gros pour sa mémoire\u00a0: choisissez-en un plus petit."),
    ("provider.unreachable", "Impossible de joindre le service. Vérifiez votre connexion, ou qu’il est bien lancé s’il tourne sur cet ordinateur, puis réessayez."),
]

# What a transcription service says besides, or otherwise than the minutes' and the voices' (D283).
HEARING_CAUSES = [
    ("provider.refused_request", "Le service a refusé la demande. Choisissez un autre moteur dans les Réglages ou transcrivez sur cet ordinateur."),
    ("provider.failed", "Le service n’a pas pu répondre. Réessayez plus tard."),
]


# The machine's own folders, never in a window's words: its screenshots are published (#1297's first evidence showed a
# HOME). The home this e2e started from, and any person's folder, as a path is written and as the window says one.
STARTED_HOME = Path.home()


PRIVATE = sorted({str(STARTED_HOME), "/ " + " / ".join(STARTED_HOME.parts[1:]), "/home/", "/ home /", "/Users/", "/ Users /"})


# D145: what Kitokey's face says — a button, a state, a card's name and chips — never a host, a port, a
# domain or an engine's name; the source in a caption, the id behind « Détails », a select's options aside.
FACE = ("const root = document.querySelector(arguments[0]); if (!root) return null;"
        " const aside = 'details, .caption, select';"
        " return [...root.querySelectorAll('button, .state, .says, .what, .engine-card .name, .engine-card .where, .chip')]"
        ".filter((e) => e.getClientRects().length && !e.closest(aside))"
        ".map((e) => { const c = e.cloneNode(true); c.querySelectorAll(aside).forEach((a) => a.remove());"
        " return c.textContent.replace(/\\s+/g, ' ').trim(); }).filter(Boolean)")


# The signed list, which alone names the minutes' models (D241): no scenario writes one's name or its size.
REGISTRY = json.loads((Path(__file__).resolve().parents[2] / "registry" / "models.json").read_text())
MINUTES_MODELS = {model["address"].rsplit("/", 1)[-1]: model for model in REGISTRY["llm"]}


# What the computer the scenarios play on reports (`KITOKEY_MEMORY`): 16 GB, or 8 GB where one asks for less.
MEMORY, LESS_MEMORY = 16_000_000_000, 8_000_000_000


def recommended(memory: int) -> str:
    """« Recommandé » on a computer reporting `memory`: the largest it holds, else the smallest (D226)."""
    needs = {name: model["memory"] for name, model in MINUTES_MODELS.items() if model.get("good") == "recommended"}
    held = [name for name in needs if needs[name] <= memory]
    return max(held, key=needs.get) if held else min(needs, key=needs.get)


# Kitokey's own engine's model (D143) on that computer, the one of a smaller computer, and another of the list.
LLM_MODEL, SMALLER_MODEL = recommended(MEMORY), recommended(LESS_MEMORY)
OTHER_MODEL = next(name for name in MINUTES_MODELS if name not in (LLM_MODEL, SMALLER_MODEL))


def own_engine(data: Path, here: bool = True) -> dict[str, str]:
    """Kitokey's own engine stood in (D143, D219): its model in `data`'s models folder when `here`, and a program
    that binds the port it is given — 0, a free one — and answers /health as llama.cpp's server does. Returns what a
    Window's environment takes; `kitokey-summary`, stood in, never asks it more."""
    models = data / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    if here:
        (models / LLM_MODEL).write_bytes(b"GGUF")
    engine = WORK / "kitokey-llm-healthy"
    if not engine.exists():
        engine.write_text(
            "#!/usr/bin/env python3\n"
            "import http.server, sys\n"
            "class Health(http.server.BaseHTTPRequestHandler):\n"
            "    def do_GET(self):\n"
            "        self.send_response(200 if self.path == '/health' else 404)\n"
            "        self.send_header('content-length', '0')\n"
            "        self.end_headers()\n"
            "    def log_message(self, *_):\n"
            "        pass\n"
            "served = http.server.HTTPServer(('127.0.0.1', int(sys.argv[sys.argv.index('--port') + 1])), Health)\n"
            "print(f'listening on http://127.0.0.1:{served.server_port}', file=sys.stderr, flush=True)\n"
            "served.serve_forever()\n")
        engine.chmod(0o755)
    return {"XDG_DATA_HOME": str(data), "KITOKEY_LLM": str(engine)}


# Where Kitokey's own engine is saved as the minutes' writer (`llm::MARKER`, D219).
LLM_MARKER = "http://127.0.0.1/kitokey-llm"


# `kitokey-summary` given Kitokey's own engine's address: 127.0.0.1, the port the engine bound (D143).
BY_OWN_ENGINE = re.compile(r"--provider http://127\.0\.0\.1:\d+/v1(?!\S)")


# Another application, as the user's: a window of its own the desktop gives the focus to, as it
# gives it any window shown (headless.sh's extension) — Kitokey's own window still seen beside it.
ELSEWHERE = """
import gi
gi.require_version("Gtk", "4.0")
from gi.repository import Gio, Gtk
app = Gtk.Application(application_id="org.example.Elsewhere", flags=Gio.ApplicationFlags.NON_UNIQUE)
app.connect("activate", lambda a: Gtk.ApplicationWindow(application=a, title="Elsewhere").present())
app.run([])
"""


def transcribing(*models: str) -> dict:
    """OpenRouter's public list of transcription models, stood in: each of `models` gives its segments their times (D251)."""
    takes = {"timestamp_granularities": {"items": {"values": ["segment"]}}}
    return {"data": [{"id": model, "endpoints": [{"output_modalities": [{"supported_parameters": takes}]}]} for model in models]}


def gone(pid: int) -> bool:
    """A process ended: none by that number, or one ended and not yet waited for."""
    try:
        return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] == "Z"
    except (FileNotFoundError, ProcessLookupError, IndexError):
        return True


class ListServed(http.server.ThreadingHTTPServer):
    """The list of models Settings read again as they open (D221), served here: the one of the commit under test with the
    decider's signature of it (registry/), or what a scenario puts in `list` and `signature`; none answers 404. What was
    asked is kept in `asked`."""

    def __init__(self) -> None:
        super().__init__(("127.0.0.1", 0), ListAnswer)
        registry = Path(__file__).parent.parent.parent / "registry"
        self.list, self.signature = (registry / "models.json").read_bytes(), (registry / "models.json.minisig").read_bytes()
        self.asked: list[str] = []
        self.address = f"http://127.0.0.1:{self.server_address[1]}/models.json"
        threading.Thread(target=self.serve_forever, daemon=True).start()


class ListAnswer(http.server.BaseHTTPRequestHandler):
    def do_GET(self) -> None:
        self.server.asked.append(self.path)
        body = self.server.signature if self.path.endswith(".minisig") else self.server.list
        self.send_response(404 if body is None else 200)
        self.send_header("Content-Length", str(len(body or b"")))
        # HTTP/1.0 closes each connection: said, so that the shell's client never sends the
        # signature's request on the list's, closed under it (« Peer disconnected », #866).
        self.send_header("Connection", "close")
        self.end_headers()
        self.wfile.write(body or b"")

    def log_message(self, *_) -> None:
        pass


@functools.cache
def list_served() -> ListServed:
    """The one every window reads unless its scenario names another: the run never asks the published address (#1816)."""
    return ListServed()
