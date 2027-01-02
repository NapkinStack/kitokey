#!/usr/bin/env bash
# The module's end-to-end scenarios (cycle 01, D3): Kitokey started for real, its tray's menu
# driven as a click drives it — over the desktop's bus — with a recorder played here: a
# script that says what contracts/recording/v1 describes. No sound, nobody recorded.
#
# It needs a desktop session that shows tray items; where there is none — a CI runner — it
# says so and runs nothing. For half a minute a tray icon and a few notifications appear, and
# the window, three times.
set -euo pipefail
cd "$(dirname "$0")/.."
# Where its text goes: the module's `.evidence`, or a shard's own folder when the run is cut in
# shards side by side (scripts/e2e_sharded.sh, #862); `tray`, a shard that plays the tray's part alone.
out=${KITOKEY_E2E_OUT:-.evidence}
part=${KITOKEY_E2E_PART:-}
mkdir -p "$out"
: > "$out/e2e.txt"
say() { echo "$*" | tee -a "$out/e2e.txt"; }
# Each of the tray's scenarios timed, said when the next one begins or the window's part does: where
# a run's minutes go (#862). `SECONDS` is bash's own clock, whole seconds.
scenario="" scenario_at=0
scenario_done() { [ -z "$scenario" ] || say "    ($scenario: $((SECONDS - scenario_at)) s)"; scenario=""; }
scenario() { scenario_done; scenario=$1; scenario_at=$SECONDS; say "$1. $2"; }
# A partial run's names (KITOKEY_E2E_ONLY, scripts/e2e_only.py), checked before anything is built or
# started: a typo refused at once, named; a blank value a full run. Passed on as read, for the window
# and the logs to read the same.
if ! only=$(python3 -I scripts/e2e_only.py --asked scripts/e2e_window.py 2>&1); then say "$only"; exit 3; fi
export KITOKEY_E2E_ONLY="$only"
# The run's logs and screenshots, where NapkinStack reads them after it (nstack e2e shell).
evidence=${NSTACK_EVIDENCE:-$PWD/$out/e2e}
mkdir -p "$evidence"

watcher="org.kde.StatusNotifierWatcher /StatusNotifierWatcher org.kde.StatusNotifierWatcher"
if ! command -v busctl >/dev/null || ! busctl --user get-property $watcher RegisteredStatusNotifierItems >/dev/null 2>&1; then
  say "e2e: NOT RUN — no desktop session that shows tray items here"; exit 77
fi
# The user's own Kitokey shares the desktop's bus and microphones: it would be offered the
# run's calls, and take its clicks into its own settings (D23's trial, 2026-10-24). In a session
# of the run's own (scripts/headless.sh) it shares neither.
if [ -z "${KITOKEY_HEADLESS:-}" ] && pgrep -x kitokey >/dev/null; then
  say "e2e: NOT RUN — a Kitokey is running outside the run: quit it first (its menu, Quitter Kitokey)"; exit 1
fi
cargo build --locked 2>&1 | tail -1 >> "$out/e2e.txt"
bin=${CARGO_TARGET_DIR:-$PWD/target}/debug/kitokey
work=$(mktemp -d)
app=""
mic_module=""; old_source=""; quiet_module=""
ended() {
  [ -z "$app" ] || kill "$app" 2>/dev/null || true; pkill -P $$ 2>/dev/null || true
  # The bus's watcher by its own number: an e2e stopped outright left it running for days.
  [ -z "${monitor:-}" ] || kill "$monitor" 2>/dev/null || true
  [ -z "${answers:-}" ] || kill "$answers" 2>/dev/null || true
  # Scenario S's microphone, made for the run, taken away; the system's default put back.
  [ -z "$old_source" ] || pactl set-default-source "$old_source" 2>/dev/null || true
  [ -z "$mic_module" ] || pactl unload-module "$mic_module" 2>/dev/null || true
  [ -z "$quiet_module" ] || pactl unload-module "$quiet_module" 2>/dev/null || true
  rm -rf "$work"
}
trap ended EXIT

# The recorder, played: it notes what it was given and told, says a source is silent, and
# stops when told — or, named "deaf", never says it stopped.
cat > "$work/kitokey-capture" <<'PLAYED'
#!/bin/sh
echo "$1 $2" > "$2/given"
echo "{\"event\":\"started\",\"folder\":\"$2/2026-10-13_14-05\"}"
echo '{"event":"silent","source":"others"}'
# The user switches devices: a headset's microphone, then no output left (D31).
echo '{"event":"device","source":"me","device":"Casque Mic"}'
echo '{"event":"device","source":"others","device":null}'
echo '{"event":"device","source":"others","device":"Casque"}'
# Its input closed is no order to stop: it records on, as the real one does.
read line || exec sleep 20
echo "$line" > "$2/told"
echo "{\"event\":\"stopped\",\"folder\":\"$2/2026-10-13_14-05\",\"seconds\":1912.4}"
PLAYED
chmod +x "$work/kitokey-capture"

# What the desktop is asked to show, kept. The desktop passes each request on to itself: only
# those addressed to it by name are Kitokey's own.
dbus-monitor --session "interface='org.freedesktop.Notifications',member='Notify'" > "$work/notified" 2>/dev/null &
monitor=$!
titles() {
  awk -v title="   string \"$1\"" '/^method call/ { ours = /destination=org.freedesktop.Notifications / } ours && $0 == title { n++ } END { print n + 0 }' "$work/notified"
}

start() { # the language, the settings file's text, the recorder
  mkdir -p "$work/config/kitokey" "$work/sessions"; rm -f "$work/sessions/given" "$work/sessions/told"
  # Set up already (D58): the first run's assistant is the window's scenario's, never these.
  printf 'sessions = "%s"\nwelcomed = true\n%b\n' "$work/sessions" "$2" > "$work/config/kitokey/settings.toml"
  LANGUAGE= LC_ALL="$1" LANG="$1" XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state" KITOKEY_CAPTURE="$3" \
    KITOKEY_TRANSCRIPTION="$work/kitokey-transcription" KITOKEY_MODEL_PUBLISHED="$published" KITOKEY_SUMMARY="$work/kitokey-summary" KITOKEY_KEYRING=memory "$bin" 2>> "$work/errors" &
  app=$!
  # Its own tray item, found by its program's number: a Kitokey the user runs has one too. The
  # watcher lists an item as `bus@path`, or since GNOME's AppIndicator 66 as its path alone: the
  # bus is the one of the program's own that answers for that path's menu.
  # Each call bounded to a second: one of the program's connections that does not serve the menu
  # left a call waiting for D-Bus's own 25 s, twice a start — 50 s each, 23 minutes a run (#862).
  # The same 50 s bound the whole search; found, it stops at once.
  item="" started_at=$SECONDS tries=0
  while [ -z "$item" ] && [ $((SECONDS - started_at)) -lt 50 ]; do
    tries=$((tries + 1))
    for one in $(busctl --user --timeout=1 get-property $watcher RegisteredStatusNotifierItems | grep -o '[^" ]*kitokey[^" ]*'); do
      for name in $(busctl --user --timeout=1 list --no-legend 2>/dev/null | awk -v pid="$app" '$2 == pid && $1 ~ /^:/ {print $1}'); do
        busctl --user --timeout=1 call "$name" "${one#*@}/Menu" com.canonical.dbusmenu GetLayout iias 0 -- -1 0 >/dev/null 2>&1 &&
          item="$name@${one#*@}" && break 2
      done
    done
    [ -n "$item" ] || sleep 0.1
  done
  # How long the tray item took to be found, and in how many looks (#862).
  say "    (started: its tray item found in $((SECONDS - started_at)) s, $tries look(s))"
  bus=${item%@*}; menu=${item#*@}/Menu
}
# This session's Kitokeys alone: a run cut in shards plays the same binary side by side, each session
# its own XDG_RUNTIME_DIR (#862).
ours() {
  local pid count=0
  for pid in $(pgrep -f "^$bin" || true); do
    grep -qzx "XDG_RUNTIME_DIR=${XDG_RUNTIME_DIR:-}" "/proc/$pid/environ" 2>/dev/null && count=$((count + 1))
  done
  echo "$count"
}
again() { # a second start, the first one's settings: it hands over to the running one and leaves
  LANGUAGE= LC_ALL=fr_FR.UTF-8 LANG=fr_FR.UTF-8 XDG_CONFIG_HOME="$work/config" XDG_DATA_HOME="$work/data" XDG_STATE_HOME="$work/state" \
    KITOKEY_KEYRING=memory timeout 10 "$bin" "$@" 2>> "$work/errors" && left=0 || left=$?
  check is "$left" 0
  check is "$(ours)" 1
}
greyed() { busctl --user call "$bus" "$menu" com.canonical.dbusmenu GetLayout iias 0 -- -1 0 | grep -o '"enabled" b false' | wc -l; }
labels() { # busctl writes what is not ASCII as escapes: printf reads them back
  printf '%b' "$(busctl --user call "$bus" "$menu" com.canonical.dbusmenu GetLayout iias 0 -- -1 0 | grep -o '"label" s "[^"]*"' | cut -d'"' -f4 | paste -sd'|')"
}
entry() { # the menu's number of an entry, by its label
  busctl --user --json=short call "$bus" "$menu" com.canonical.dbusmenu GetLayout iias 0 -- -1 0 | python3 -c '
import json, sys
def walk(item):
    number, props, children = item["data"] if "data" in item else item
    if props.get("label", {}).get("data", "").startswith(sys.argv[1]): print(number)
    for child in children: walk(child["data"] if "data" in child else child)
walk(json.load(sys.stdin)["data"][1])' "$1"
}
windows() { ps -o comm= --ppid "$app" | grep -c '^WebKitWebProces' || true; }
# Quit may leave before its click is answered: then the bus says the peer left, which is no fault.
click() {
  busctl --user call "$bus" "$menu" com.canonical.dbusmenu Event isvu "$1" clicked s "" 0 >/dev/null 2> "$work/clicked" ||
    grep -q 'Remote peer disconnected' "$work/clicked"
  sleep 1
}
published=""
failed=0
# A partial run (KITOKEY_E2E_ONLY, scripts/e2e_only.py): the window's scenarios it names alone — the
# tray's not played, the logs' completeness not owed —, said first and last, and never passed.
[ -z "$only" ] || say "partial run: $only — the tray's scenarios not played"
check() { if "$@"; then say "  ok    $*"; else say "  FAIL  $*"; failed=1; fi; }
is() { [ "$1" = "$2" ] || { say "        got: $1"; return 1; }; }

# The tray's part: neither in a window shard (KITOKEY_E2E_ONLY) nor in main()'s own (#862).
if [ -z "$only" ] && [ "$part" != main ]; then
# The program that hears, played: it notes what it was given, fails, is slow or stuck when told.
cat > "$work/kitokey-transcription" <<'PLAYED'
#!/bin/sh
here=$(dirname "$1"); echo "$*" >> "$here/heard"; echo "${KITOKEY_LOG:-unset}" >> "$here/log-level"
if [ -e "$here/fail-once" ]; then rm "$here/fail-once"; echo "kitokey-transcription: the engine stopped" >&2; exit 1; fi
if [ -e "$here/slow" ]; then rm "$here/slow"; sleep 3; fi
if [ -e "$here/stuck" ]; then echo $$ > "$here/hearing"; sleep 30; fi
mkdir -p "$1" && printf '{"type":"header","contract":"transcript/v1","engine":"e","model":"m","language":null,"context":null}\n{"type":"complete","duration":1.0}\n' > "$1/transcript.jsonl"
PLAYED
chmod +x "$work/kitokey-transcription"
: > "$work/model.bin"

scenario A "in French: start from the menu, the reminder, a silent source, stop"
start fr_FR.UTF-8 "transcript = false" "$work/kitokey-capture"
check is "$(labels)" "Ouvrir Kitokey|Démarrer un enregistrement|Transcrire le dernier enregistrement|Rédiger le compte rendu du dernier enregistrement|Quitter Kitokey"
# A window is a web view, a process of WebKit's under Kitokey: none before the user asks.
check is "$(windows)" 0
# Started with the user's session from its first start, in the tray alone (D32).
check grep -qx 'Exec=kitokey' "$work/config/autostart/com.napkinstack.Kitokey.desktop"
check grep -qx 'autostart = true' "$work/config/kitokey/settings.toml"
# Started again that way while it runs: one Kitokey, and still no window (D35, #386).
again
sleep 2                                           # as long as a window takes to open, below
check is "$(windows)" 0
# The log says the computer, once for each start.
check is "$(cat "$work"/state/kitokey/logs/shell.*.jsonl | grep -c '"message":"shell.setup","computer":"Kitokey [0-9.]*, linux ')" 2
# From the applications' menu, while it runs: the running one shows its window, the second leaves.
check grep -qx 'Exec=kitokey --window' linux/com.napkinstack.Kitokey.desktop
again --window
for _ in $(seq 50); do [ "$(windows)" -ge 1 ] && break; sleep 0.1; done
check test "$(windows)" -ge 1
click 2; sleep 2
check test "$(windows)" -ge 1
click 4                                           # no session yet: said, nothing heard
check is "$(titles 'Aucun enregistrement à transcrire')" 1
click 3
check is "$(labels)" "Ouvrir Kitokey|Arrêter l’enregistrement|Transcrire le dernier enregistrement|Rédiger le compte rendu du dernier enregistrement|Quitter Kitokey"
check is "$(cat "$work/sessions/given")" "record $work/sessions"
check is "$(titles 'Enregistrement en cours')" 1
check is "$(titles 'Aucun son de la réunion')" 1
check is "$(titles 'Micro changé')" 1
check grep -q $'Enregistré maintenant\u00a0: Casque Mic' "$work/notified"
check is "$(titles 'Le son de la réunion n’est plus enregistré')" 1
check grep -q 'Votre micro reste enregistré' "$work/notified"
check is "$(titles 'Le son de la réunion est de nouveau enregistré')" 1
click 3
check is "$(cat "$work/sessions/told")" "stop"
check is "$(labels)" "Ouvrir Kitokey|Démarrer un enregistrement|Transcrire le dernier enregistrement|Rédiger le compte rendu du dernier enregistrement|Quitter Kitokey"
# The window opened above is seen: the stop is not told, the window says it (D44); with none
# seen, it is told with its length (M, below).
check is "$(titles 'Enregistrement arrêté')" 0
check test ! -e "$work/sessions/heard"
check is "$(grep -c 'Transcription en cours.' "$work/notified")" 0

scenario B "quit while recording: the recording is stopped first, then Kitokey leaves"
click 3; rm -f "$work/sessions/told"
click 6; sleep 1
check is "$(cat "$work/sessions/told")" "stop"
check is "$(kill -0 "$app" 2>/dev/null && echo running || echo gone)" "gone"

scenario C "in English, the reminder switched off; Kitokey killed while recording"
start en_GB.UTF-8 "reminder = false\ntranscript = false" "$work/kitokey-capture"
check is "$(labels)" "Open Kitokey|Start recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
click 3
check is "$(titles 'Recording')" 0
recorder=$(pgrep -P "$app" -f kitokey-capture || true)
kill -KILL "$app"; sleep 1
check test ! -e "$work/sessions/told"          # the recorder was not told to stop
check kill -0 "$recorder"                       # and it records on
kill "$recorder" 2>/dev/null || true            # gone before the next start finds it (S2)

scenario D "no recorder, or one that ends before it starts: said, and the menu still offers to start"
start en_GB.UTF-8 "transcript = false" "$work/nowhere"
click 3
check is "$(titles 'Kitokey can’t record')" 1
check is "$(labels)" "Open Kitokey|Start recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
click 6
printf '#!/bin/sh\necho "kitokey-capture: no source could be opened: nothing to record" >&2\nexit 1\n' > "$work/refuses"; chmod +x "$work/refuses"
start en_GB.UTF-8 "transcript = false" "$work/refuses"
click 3
check is "$(titles 'Kitokey can’t record')" 2
check is "$(titles 'Recording stopped unexpectedly')" 0
check grep -q 'Reinstall Kitokey to fix it.' "$work/notified"
# What the program said is the log's, never a notification's (D29).
check is "$(grep -c 'nothing to record' "$work/notified")" 0
click 6

scenario E "one gesture, pressed twice: one recording; a recorder that never ends: quit asked twice leaves"
printf '#!/bin/sh\necho $$ > "$2/stubborn"\necho x >> "$2/starts"\necho "{\\"event\\":\\"started\\",\\"folder\\":\\"$2/s\\"}"\nwhile read line; do echo "$line" >> "$2/told"; done\nexec sleep 20\n' > "$work/stubborn"; chmod +x "$work/stubborn"
start en_GB.UTF-8 "reminder = false\ntranscript = false" "$work/stubborn"
busctl --user call "$bus" "$menu" com.canonical.dbusmenu Event isvu 3 clicked s "" 0 >/dev/null
click 3
check is "$(wc -l < "$work/sessions/starts")" 1
check is "$(windows)" 0                           # both presses on the recording's entry
check is "$(labels)" "Open Kitokey|Stop recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
click 6
check is "$(cat "$work/sessions/told")" "stop"
check is "$(kill -0 "$app" 2>/dev/null && echo waiting || echo gone)" "waiting"
click 6
check is "$(kill -0 "$app" 2>/dev/null && echo waiting || echo gone)" "gone"
kill "$(cat "$work/sessions/stubborn")" 2>/dev/null || true   # still going: gone before F's start finds it

scenario F "the transcript follows the stop; a failed one is made again from the menu; no model is said"
# The logs' level chosen in the developer mode reaches the programs Kitokey starts (D29).
start en_GB.UTF-8 "reminder = false\nmodel = \"$work/model.bin\"\nlog = \"debug\"" "$work/kitokey-capture"
click 3; click 3; sleep 1
check is "$(head -1 "$work/sessions/log-level")" "debug"
check grep -q '32 min recorded. Transcribing now.' "$work/notified"
check is "$(cat "$work/sessions/heard")" "$work/sessions/2026-10-13_14-05 --model $work/model.bin"
check is "$(titles 'Transcript ready')" 1
check test -s "$work/sessions/2026-10-13_14-05/transcript.jsonl"
echo '{}' > "$work/sessions/2026-10-13_14-05/session.json"; touch "$work/sessions/fail-once"
click 4; sleep 1
check is "$(titles 'Transcription failed')" 1
check grep -q 'to resume where it stopped.' "$work/notified"
check is "$(grep -c 'engine stopped' "$work/notified")" 0
click 4; sleep 1
check is "$(titles 'Transcript ready')" 2
check is "$(wc -l < "$work/sessions/heard")" 3
check is "$(greyed)" 0
# Asked for while recording, it is greyed: the recording's transcript follows its stop.
click 3
check is "$(greyed)" 1
click 4; click 3; sleep 1
check is "$(wc -l < "$work/sessions/heard")" 4
check is "$(titles 'Transcript ready')" 3
touch "$work/sessions/slow"
click 4
check is "$(greyed)" 1
click 3; click 3; sleep 5
check is "$(wc -l < "$work/sessions/heard")" 6
check is "$(titles 'Transcript ready')" 5
check is "$(greyed)" 0
touch "$work/sessions/stuck"
click 4; sleep 1; hearing=$(cat "$work/sessions/hearing"); click 6; sleep 1
check is "$(kill -0 "$hearing" 2>/dev/null && echo hearing || echo ended)" "ended"
check is "$(kill -0 "$app" 2>/dev/null && echo running || echo gone)" "gone"
rm "$work/sessions/stuck"
start en_GB.UTF-8 "reminder = false\nmodel = \"$work/model.bin\"" "$work/kitokey-capture"
click 3; click 6; sleep 1
check is "$(cat "$work/sessions/told") $(kill -0 "$app" 2>/dev/null || echo gone)" "stop gone"
check is "$(wc -l < "$work/sessions/heard")" 7
start en_GB.UTF-8 "reminder = false\nmodel = \"$work/no-model.bin\"" "$work/kitokey-capture"
click 3; click 3; sleep 1
check is "$(titles 'Can’t transcribe: model missing')" 1
check is "$(wc -l < "$work/sessions/heard")" 7
click 6

scenario G "the default model missing: offered with its size and host, fetched on the click, then the transcripts in line"
mkdir -p "$work/served"; head -c 300000 /dev/urandom > "$work/served/model.bin"; head -c 300000 /dev/urandom > "$work/right.bin"
# Served slowly — 30 kB every 0.6 s, six seconds a fetch — so that a stop can come during one.
(cd "$work/served" && exec python3 -u -c '
import http.server, time
class Slow(http.server.SimpleHTTPRequestHandler):
    def copyfile(self, source, sink):
        while chunk := source.read(30000):
            sink.write(chunk); sink.flush(); time.sleep(0.6)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Slow)
print("port", server.server_address[1]); server.serve_forever()' > "$work/server" 2>&1) &
for _ in $(seq 50); do port=$(grep -o 'port [0-9]*' "$work/server" | cut -d' ' -f2) && [ -n "$port" ] && break; sleep 0.1; done
published="http://127.0.0.1:$port/model.bin 300000 $(sha256sum "$work/right.bin" | cut -d' ' -f1)"
# A recorder that names each session anew, so that several wait in line.
{ echo '#!/bin/sh'; echo 'n=$(( $(cat "$2/numbered" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$2/numbered"'
  sed '1d; s#2026-10-13_14-05#2026-10-17_09-0$n#g' "$work/kitokey-capture"; } > "$work/numbering"
chmod +x "$work/numbering"
start en_GB.UTF-8 "reminder = false" "$work/numbering"
before=$(wc -l < "$work/sessions/heard")
click 3; click 3; sleep 1; click 3; click 3; sleep 1    # two sessions, both waiting for the model
check is "$(titles 'Transcription model needed')" 2
check is "$(labels)" "Open Kitokey|Start recording|Transcribe last recording|Download the model (0 MB, 127.0.0.1:$port)|Write summary of last recording|Quit Kitokey"
check is "$(grep -c 'GET' "$work/server")" 0      # nothing fetched before the click
# Served first is not the published file: refused, nothing in place, and the entry tries again.
click "$(entry Download)"; sleep 7
check is "$(titles 'Model download failed')" 1
check test ! -e "$work/data/kitokey/models/ggml-large-v3-turbo-q8_0.bin"
check test ! -e "$work/data/kitokey/models/ggml-large-v3-turbo-q8_0.bin.part"
check is "$(greyed)" 0
cp "$work/right.bin" "$work/served/model.bin"
# A third stop during the fetch: it waits in line, nothing is offered again, the entry stays greyed.
click "$(entry Download)"; click 3; click 3
check is "$(titles 'Transcription model needed')" 2
check is "$(greyed)" 1
sleep 5
check is "$(titles 'Model ready')" 1
check is "$(titles 'Transcription model needed')" 2    # nor later in the fetch
check cmp -s "$work/right.bin" "$work/data/kitokey/models/ggml-large-v3-turbo-q8_0.bin"
check is "$(wc -l < "$work/sessions/heard")" "$((before + 3))"
# No level chosen, none is named: the programs log at their usual one.
check is "$(tail -3 "$work/sessions/log-level" | sort -u)" "unset"
check is "$(tail -3 "$work/sessions/heard" | grep -o '2026-10-17_09-0[0-9]' | paste -sd' ')" "2026-10-17_09-01 2026-10-17_09-02 2026-10-17_09-03"   # in the order stopped
check is "$(labels)" "Open Kitokey|Start recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
click 6
published=""

scenario L "audio kept longer than the settings say goes to the trash, the transcript stays"
old="$work/sessions/2026-01-05_09-00"
mkdir -p "$old/derived"
printf '{"contract":"session-audio/v2","started":"2026-01-05T09:00:00+01:00","stopped":"2026-01-05T10:00:00+01:00","tracks":{}}' > "$old/session.json"
printf '{"type":"header","contract":"transcript/v1","engine":"e","model":"m","language":null,"context":null}\n{"type":"complete","duration":3600.0}\n' > "$old/transcript.jsonl"
head -c 1000 /dev/zero > "$old/local.wav"; head -c 1000 /dev/zero > "$old/derived/local.wav"
# A trash that cannot be made: the audio stays, and the refusal is said.
mkdir -p "$work/data"; : > "$work/data/Trash"
start fr_FR.UTF-8 "keep_audio = 1" "$work/kitokey-capture"
sleep 3
check test -e "$old/local.wav" -a -e "$old/derived/local.wav"
check is "$(titles 'Audio pas entièrement mis à la corbeille')" 1
check grep -q "rien n.a .t. supprim" "$work/notified"
check test -z "$(grep -F "$work/data/Trash" "$work/notified")"   # the trash's own words name its folder
click 6
rm "$work/data/Trash"
start fr_FR.UTF-8 "keep_audio = 1" "$work/kitokey-capture"
sleep 3
check test ! -e "$old/local.wav" -a ! -e "$old/derived/local.wav"
check test -s "$old/transcript.jsonl" -a -s "$old/session.json"
# The system's trash — here the scenario's own, its data folder being the scenario's.
check test -n "$(find "$work/data/Trash/files" -name 'local*.wav' 2>/dev/null)"
check is "$(titles 'Audio déplacé dans la corbeille')" 1
click 6

scenario M "the minutes from the tray: on this computer at once; online only once agreed, nothing sent before"
# kitokey-summary played here: it says what it was given and writes the minutes.
cat > "$work/kitokey-summary" <<'PLAYED'
#!/bin/sh
here=$(dirname "$0")
echo "$*" >> "$here/summarised"
printf '%s\n' "${KITOKEY_PROVIDER_KEY:-none}" >> "$here/summary-keys"
echo '{"event":"sending","host":"h","model":"m","characters":1}'
printf -- '---\ncontract: minutes/v1\n---\n\n## A\n\n## B\n\n## C\n' > "$1/minutes.md"
echo "{\"event\":\"written\",\"file\":\"$1/minutes.md\"}"
PLAYED
chmod +x "$work/kitokey-summary"
rm -rf "$work/sessions"; meeting="$work/sessions/2026-10-18_10-00"; mkdir -p "$meeting"
printf '{"contract":"session-audio/v2","started":"2026-10-18T10:00:00+02:00","stopped":"2026-10-18T10:30:00+02:00","tracks":{}}' > "$meeting/session.json"
printf '{"type":"header","contract":"transcript/v1","engine":"e","model":"m","language":null,"context":null}\n{"type":"segment","speaker":"others","track":"remote","start":0.0,"end":2.0,"text":"On confirme le 3 juin."}\n{"type":"complete","duration":1800.0}\n' > "$meeting/transcript.jsonl"
start fr_FR.UTF-8 "minutes_provider = \"http://127.0.0.1:9/v1\"\nminutes_model = \"mistral\"" "$work/kitokey-capture"
click 5; sleep 2
check test -s "$meeting/minutes.md"
check is "$(cat "$work/summarised")" "$meeting --provider http://127.0.0.1:9/v1 --model mistral"
check is "$(titles 'Compte rendu prêt')" 1
click 6
# An address that names no host: said, nothing run.
start fr_FR.UTF-8 "minutes_provider = \"nowhere\"\nminutes_model = \"m\"" "$work/kitokey-capture"
click 5; sleep 2
check is "$(titles 'Le compte rendu n’a pas pu être rédigé')" 1
check is "$(wc -l < "$work/summarised")" 1
click 6
# Online, not agreed: nothing is sent, the window opens to ask.
rm "$meeting/minutes.md"
start fr_FR.UTF-8 "minutes_provider = \"https://openrouter.ai/api/v1\"\nminutes_model = \"a-model\"" "$work/kitokey-capture"
click 5; sleep 3
check is "$(titles 'Le compte rendu attend votre accord')" 1
check is "$(wc -l < "$work/summarised")" 1
check test ! -e "$meeting/minutes.md"
check is "$(windows)" 1
click 6
# Agreed to that host: sent, with no key kept.
start fr_FR.UTF-8 "minutes_provider = \"https://openrouter.ai/api/v1\"\nminutes_model = \"a-model\"\nminutes_agreed = \"openrouter.ai\"" "$work/kitokey-capture"
click 5; sleep 2
check is "$(tail -1 "$work/summarised")" "$meeting --provider https://openrouter.ai/api/v1 --model a-model"
check is "$(tail -1 "$work/summary-keys")" none
check is "$(titles 'Compte rendu prêt')" 2
click 6
# Chained: a recording stopped, its transcript, then its minutes — no other gesture. No window
# seen: the reminder, the stop and the minutes ready, three notifications and no more (D44).
reminded=$(titles 'Enregistrement en cours'); ended=$(titles 'Enregistrement arrêté'); heard=$(titles 'Transcription prête')
start fr_FR.UTF-8 "after = \"minutes\"\nmodel = \"$work/model.bin\"\nminutes_provider = \"http://127.0.0.1:9/v1\"\nminutes_model = \"mistral\"" "$work/kitokey-capture"
click 3; click 3; sleep 4
check test -s "$work/sessions/2026-10-13_14-05/minutes.md"
check is "$(tail -1 "$work/summarised")" "$work/sessions/2026-10-13_14-05 --provider http://127.0.0.1:9/v1 --model mistral"
check is "$(titles 'Compte rendu prêt')" 3
check is "$(( $(titles 'Enregistrement en cours') - reminded ))/$(( $(titles 'Enregistrement arrêté') - ended ))/$(( $(titles 'Transcription prête') - heard ))" "1/1/0"
check grep -Eq '[0-9] (s|min) enregistrées?\. Transcription en cours\.' "$work/notified"
click 6

scenario S "a call takes a microphone in another application: offered once, named; never while recording, nor with offers off (D30)"
# The call is pw-record on a microphone made for the run, the system's default meanwhile, so
# that nothing reaches the computer's own: nobody is recorded.
if ! command -v pw-record >/dev/null || [ -n "$(pactl list short source-outputs 2>/dev/null)" ]; then
  # Not run is not passed, as H: D30's checks would be missing from a run that reads green (#384).
  say "  NOT RUN — pw-record missing, or an application holds a microphone: a call may be in progress; run it again after the call"
  failed=1
else
  old_source=$(pactl get-default-source)
  mic_module=$(pactl load-module module-null-sink sink_name=kitokey_e2e_offer media.class=Audio/Source/Virtual)
  pactl set-default-source kitokey_e2e_offer
  call() { timeout "$1" pw-record --target kitokey_e2e_offer /dev/null || true; }
  offers() { titles 'pw-cat utilise votre micro'; }
  offered() { for _ in $(seq 30); do [ "$(offers)" -ge "$1" ] && return 0; sleep 0.1; done; return 1; }
  # The desktop's answers to Kitokey: each notification's number, for its buttons to be pressed.
  dbus-monitor --session "type='method_return',sender='org.freedesktop.Notifications'" > "$work/answered" 2>/dev/null &
  answers=$!
  # The offer is counted when Kitokey asks for it; its number comes with the desktop's answer to
  # that very call, a moment later: a gesture waits for it, never takes the last number seen.
  number() {
    local call; id=""
    call=$(awk -v title="   string \"pw-cat utilise votre micro\"" '
      /^method call/ { ours = / destination=org\.freedesktop\.Notifications /
        match($0, / sender=[^ ]+/); from = substr($0, RSTART + 8, RLENGTH - 8)
        match($0, / serial=[0-9]+/); serial = substr($0, RSTART + 8, RLENGTH - 8) }
      ours && $0 == title { last = from " " serial } END { print last }' "$work/notified")
    for _ in $(seq 50); do
      id=$(awk -v to="${call% *}" -v serial="${call#* }" '
        /^method return/ { ours = index($0, " destination=" to " ") && $0 ~ (" reply_serial=" serial "$") }
        ours && /^ +uint32 / { print $2; exit }' "$work/answered")
      [ -n "$id" ] && break
      sleep 0.1
    done
    asker=${call% *}
  }
  # A button pressed in GNOME's own notification: its server tells Kitokey, as for a person's click. GNOME runs this
  # only in the e2e's session (headless.sh, unsafe mode).
  gesture() {
    number
    check grep -q "^(true" <<< "$(gdbus call --session --dest org.gnome.Shell --object-path /org/gnome/Shell --method org.gnome.Shell.Eval \
      "Main.notificationDaemon._fdoNotificationDaemon._notifications.get($id).actions.find(a => a.label === '$1').activate()" 2>&1)"
    sleep 1
  }
  settings_file="$work/config/kitokey/settings.toml"
  start fr_FR.UTF-8 "transcript = false" "$work/kitokey-capture"
  sleep 1
  reminded=$(titles 'Enregistrement en cours')
  call 4 & calling=$!
  check offered 1                                  # within three seconds, named
  # Another program of the session says Record was pressed, to all then to Kitokey alone: nothing starts.
  number
  for to in "" "--dest=$asker"; do
    gdbus emit --session $to --object-path /org/freedesktop/Notifications --signal \
      org.freedesktop.Notifications.ActionInvoked "uint32 $id" "'record'"
  done
  sleep 1
  check test -n "$id"
  check test ! -e "$work/sessions/given"
  gesture Enregistrer                              # Record: as from the menu, the reminder too
  check test -s "$work/sessions/given"
  check is "$(titles 'Enregistrement en cours')" "$((reminded + 1))"
  wait "$calling"
  call 2                                           # while recording: no offer
  check is "$(offers)" 1
  click 3; sleep 1
  call 2 & calling=$!; call 2; wait "$calling"     # two applications at once: one offer each
  check offered 3
  rm -f "$work/sessions/given"
  gesture "Pas cette fois"                         # Not this time: nothing more
  check test ! -e "$work/sessions/given"
  call 2 & calling=$!
  check offered 4
  gesture "Ne plus proposer"                       # Never offer: kept in the settings file
  wait "$calling"
  check grep -q '^offer = false' "$settings_file"
  call 2
  check is "$(offers)" 4
  # What was seen is the notification's alone: the log says each gesture, never the application.
  shell_logged=$(cat "$work"/state/kitokey/logs/shell.*.jsonl 2>/dev/null || true)
  for step in made taken declined off; do check grep -q "\"message\":\"shell.offer_$step\"" <<< "$shell_logged"; done
  check is "$(grep -c 'pw-cat' <<< "$shell_logged" || true)" 0
  watching=$(pgrep -P "$app" -x pw-dump || true)
  click 6; sleep 1
  # Its watch of the graph ends with it.
  check test -n "$watching"
  check test -z "$(ps -o pid= -p "$watching" 2>/dev/null || true)"
  kill "$answers" 2>/dev/null || true; answers=""
  # Off in the file from the start: none.
  start fr_FR.UTF-8 "reminder = false\ntranscript = false\noffer = false" "$work/kitokey-capture"
  sleep 1
  call 2
  check is "$(offers)" 4
  click 6
  # The trial over on the stand-in licence (D83): Record refused, nothing recorded, the window
  # opened to say why. Begun 30 days ago, ten meetings made here since.
  day=$(( $(date +%s) - 30 * 86400 ))
  printf '%s\n' "$day" > "$work/sessions/.kitokey-trial"
  for i in $(seq 0 9); do
    mkdir -p "$work/sessions/trial-$i"
    at=$(date -u -d "@$(( day + (i + 1) * 86400 ))" +%FT%TZ)
    printf '{"contract":"session-audio/v2","started":"%s","stopped":"%s","tracks":{}}' "$at" "$at" > "$work/sessions/trial-$i/session.json"
    echo "trial-$i" >> "$work/sessions/.kitokey-trial-meetings"
  done
  echo trial > "$work/licence"
  dbus-monitor --session "type='method_return',sender='org.freedesktop.Notifications'" > "$work/answered" 2>/dev/null &
  answers=$!
  KITOKEY_LICENCE="$work/licence" start fr_FR.UTF-8 "transcript = false" "$work/kitokey-capture"
  sleep 1
  check is "$(windows)" 0
  # What the licence read at each start is, in the log, before any recording is asked (D83): the
  # stand-in's trial over, refused; the starts before it, not from the Store, never refused.
  read_at_start() { grep '"message":"shell.licence_read"' "$work"/state/kitokey/logs/shell.*.jsonl | grep -c "\"licence\":\"$1\".*\"refused\":$2\|\"refused\":$2.*\"licence\":\"$1\"" || true; }
  check is "$(read_at_start Trial true)" 1
  check test "$(read_at_start NotFromStore false)" -ge 1
  call 4 & calling=$!
  check offered 5
  gesture Enregistrer                              # Record: refused, said in the window
  wait "$calling"
  check test ! -e "$work/sessions/given"
  check test "$(windows)" -ge 1
  check grep -q '"message":"shell.recording_refused"' <(cat "$work"/state/kitokey/logs/shell.*.jsonl)
  click 6
  # A stand-in that does not read: the licence unread at the start, said so, never refused.
  echo garbled > "$work/licence"
  KITOKEY_LICENCE="$work/licence" start fr_FR.UTF-8 "transcript = false" "$work/kitokey-capture"
  sleep 1
  check is "$(read_at_start unread false)" 1
  click 6
  kill "$answers" 2>/dev/null || true; answers=""
  rm -rf "$work/licence" "$work/sessions/.kitokey-trial" "$work/sessions/.kitokey-trial-meetings" "$work/sessions"/trial-*
  pactl set-default-source "$old_source"; old_source=""
  pactl unload-module "$mic_module"; mic_module=""
fi

scenario S2 "Kitokey ended while recording, started again: the recording it left is found, shown from its start, and stopped (#773)"
# The recorder played as the real one behaves when its shell is gone: the session's file written at the
# start, its input closed and its output gone no order to stop, stopped by a signal (recording/v1).
cat > "$work/orphaned" <<'PLAYED'
#!/bin/sh
trap '' PIPE
echo "$1 $2" > "$2/given"; echo $$ > "$2/recorder"
folder="$2/2026-11-13_09-00"; mkdir -p "$folder"
since=$(date -d '-90 seconds' +%Y-%m-%dT%H:%M:%S%:z)
printf '{"contract":"session-audio/v3","started":"%s","tracks":{}}\n' "$since" > "$folder/session.json"
stop() {
  printf '{"contract":"session-audio/v3","started":"%s","stopped":"%s","tracks":{}}\n' "$since" "$(date +%Y-%m-%dT%H:%M:%S%:z)" > "$folder/session.json"
  echo "{\"event\":\"stopped\",\"folder\":\"$folder\",\"seconds\":90}"; exit 0
}
trap 'echo signal > "$2/told"; stop' TERM INT
trap stop USR1
echo "{\"event\":\"started\",\"folder\":\"$folder\"}"
( while read line; do echo "$line" > "$2/told"; kill -USR1 $$; done ) &
while :; do sleep 0.2 & wait $!; done
PLAYED
chmod +x "$work/orphaned"
start en_GB.UTF-8 "reminder = false\nmodel = \"$work/model.bin\"" "$work/orphaned"
click 3
recorder=$(cat "$work/sessions/recorder")
kill -TERM "$app"; wait "$app" 2>/dev/null || true; app=""
check test ! -e "$work/sessions/told"          # the recorder was not told to stop
check kill -0 "$recorder"                       # and it records on
start en_GB.UTF-8 "reminder = false\nmodel = \"$work/model.bin\"" "$work/orphaned"; sleep 1
check is "$(labels)" "Open Kitokey|Stop recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
check test ! -e "$work/sessions/given"         # no second recording was started
found=$(cat "$work"/state/kitokey/logs/shell.*.jsonl 2>/dev/null | grep '"message":"shell.recording_found"' | grep -o '"seconds":[0-9.]*' | tail -1 | cut -d: -f2 || true)
check test "${found%.*}" -ge 90 2>/dev/null      # its length counted from the session's start
# Started again while it shows the recording found: the running one keeps it, nothing started anew.
again
check is "$(labels)" "Open Kitokey|Stop recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
check test ! -e "$work/sessions/given"
click 3; sleep 1
check is "$(cat "$work/sessions/told")" "signal"
check is "$(kill -0 "$recorder" 2>/dev/null && echo recording || echo ended)" "ended"
check grep -q '"stopped"' "$work/sessions/2026-11-13_09-00/session.json"
check is "$(labels)" "Open Kitokey|Start recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
check is "$(tail -1 "$work/sessions/heard")" "$work/sessions/2026-11-13_09-00 --model $work/model.bin"
check test ! -e "$work/config/kitokey/recording.json"   # nothing kept once it ended
click 6
rm -rf "$work/sessions/2026-11-13_09-00"
# Killed outright (SIGKILL), as a crash leaves it: found all the same, and Quit stops it first (as B).
start en_GB.UTF-8 "reminder = false\ntranscript = false" "$work/orphaned"
click 3
recorder=$(cat "$work/sessions/recorder")
kill -KILL "$app"; wait "$app" 2>/dev/null || true; app=""
check kill -0 "$recorder"
start en_GB.UTF-8 "reminder = false\ntranscript = false" "$work/orphaned"; sleep 1
check is "$(labels)" "Open Kitokey|Stop recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
check test ! -e "$work/sessions/given"
click 6
check is "$(cat "$work/sessions/told")" "signal"
check is "$(kill -0 "$recorder" 2>/dev/null && echo recording || echo ended) $(kill -0 "$app" 2>/dev/null && echo running || echo gone)" "ended gone"
check grep -q '"stopped"' "$work/sessions/2026-11-13_09-00/session.json"
check test ! -e "$work/config/kitokey/recording.json"
# Started once more: nothing is left to find.
start en_GB.UTF-8 "reminder = false\ntranscript = false" "$work/orphaned"; sleep 1
check is "$(labels)" "Open Kitokey|Start recording|Transcribe last recording|Write summary of last recording|Quit Kitokey"
check test ! -e "$work/sessions/given"
click 6
rm -rf "$work/sessions/2026-11-13_09-00" "$work/sessions/recorder"

fi

scenario_done
# The window (cycle 03): Kitokey started with --window by tauri-driver, its page read over
# WebDriver (scripts/e2e_window.py). For a few seconds a window appears, twice.
if [ "$part" = tray ]; then
  say "the window's scenarios: in the other shards"
elif ! command -v WebKitWebDriver >/dev/null; then
  say "H. the window: NOT RUN — WebKitGTK's WebDriver is missing (Fedora: webkit2gtk4.1-devel)"
  failed=1
else
  command -v tauri-driver >/dev/null || cargo install tauri-driver --locked --version 2.1.0 2>&1 | tail -1 >> "$out/e2e.txt"
  mkdir -p "$work/window"
  # Its pages as they were drawn, kept for an eye against D11's boards — the author's first.
  # Kept where the user says, untouched; by default in the evidence, this run's alone.
  if [ -z "${KITOKEY_SCREENSHOTS:-}" ]; then
    export KITOKEY_SCREENSHOTS="$evidence/shots"
    rm -rf "$KITOKEY_SCREENSHOTS"
  fi
  # The window plays a meeting (D26) to an output made for the run, never the speakers: its
  # volume left alone, as the system remembers it for the user's own Kitokey.
  quiet_module=$(pactl load-module module-null-sink sink_name=kitokey_e2e_quiet)
  export PULSE_SINK=kitokey_e2e_quiet
  # A window that stops answering fails the run, never holds it: it takes about 6 minutes.
  if ! timeout --kill-after=30 1200 uv run --quiet --with selenium==4.51.0 --with jsonschema==4.23.0 --with rfc3339-validator==0.1.4 python -u scripts/e2e_window.py "$bin" "$work/window" | tee -a "$out/e2e.txt"; then
    # Killed by its timeout, the run says so and names the scenario it cut — never a FAILED with no FAIL (#1129).
    if [[ "${PIPESTATUS[0]}" =~ ^(124|137)$ ]]; then last=$(sed -nE 's/^    \(([a-z_]+): [0-9.]+ s\)$/\1/p' "$out/e2e.txt" | tail -1); say "  FAIL  killed by its timeout of 1200 s during $(tr , '\n' <<< "$only" | awk -v last="$last" 'last == "" || seen { print; exit } $0 == last { seen = 1 }' | grep . || echo "the scenario after ${last:-the start}")"; fi
    failed=1
  fi
fi

# Its log (ADR-0007): each recording and making under an id, never a path of the run's folder.
shell_log=$(cat "$work"/state/kitokey/logs/shell.*.jsonl 2>/dev/null || true)
if [ -z "$only" ] && [ "$part" != main ]; then
  check grep -q '"message":"shell.recording_started"' <<< "$shell_log"
  check grep -q '"message":"shell.minutes_written"' <<< "$shell_log"
fi
check test -z "$(grep -F "$work" <<< "$shell_log")"
check test ! -s "$work/errors"
# Every warning and error logged is one a scenario provokes, and each one named is logged: the
# logs read, not thrown away with the run's folder (D29).
logs_read() { uv run --quiet --with pyyaml==6.0.3 python scripts/e2e_logs.py "$work" "$evidence" MANIFEST.yaml | tee -a "$out/e2e.txt"; return "${PIPESTATUS[0]}"; }
check logs_read
[ -s "$work/errors" ] && sed 's/^/    /' "$work/errors" >> "$out/e2e.txt"
if [ -n "$part" ]; then
  # A shard, never the module's e2e: its status a partial run's, its last line says which.
  [ "$failed" = 0 ] && say "e2e: shard ($part): its checks passed" || say "e2e: shard ($part): FAILED"
  exit 3
fi
if [ -n "$only" ]; then
  # Never read as the module's e2e: its status is a failure either way, its last line says which.
  [ "$failed" = 0 ] && say "e2e: partial run ($only): its checks passed — not the module's e2e" || say "e2e: partial run ($only): FAILED"
  exit 3
fi
[ "$failed" = 0 ] && say "e2e: passed" || say "e2e: FAILED"
exit "$failed"
