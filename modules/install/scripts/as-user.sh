#!/usr/bin/env bash
# Sourced in the e2e's container, as root, Kitokey installed: what a user of it does — its first
# start, a folder of their own for the meetings, one meeting there — and how a later start is read.
# Used by removal.sh (D80), minutes-fit.sh (#1805), copr/upgrade-inside.sh (D78) and ppa/check-inside.sh (D180). Needs:
#   $tools  what drives the window, installed here     $driver  WebKitWebDriver's path
failed=0
check() { if eval "$2"; then echo "  ok    $1"; else echo "  FAIL  $1"; failed=1; fi; }
eval "$tools" >/tmp/tools.log 2>&1 || { tail -5 /tmp/tools.log; echo "  FAIL  what drives the window installed"; exit 1; }
# Made once: an upgrade sources this again in the same container.
id meet >/dev/null 2>&1 || useradd -m meet
home=$(getent passwd meet | cut -d: -f6)
# As the applications' menu starts it, on a display and a session bus of its own. Automation is
# what tauri-driver turns on; WebKit's own sandbox needs namespaces a container does not give. No trial sends a report (D265).
start() { # start [<the script that starts it: start-as-user.py, unless told>]
  runuser -u meet -- env HOME="$home" KITOKEY_REPORTS=none PYTHONUNBUFFERED=1 TAURI_WEBVIEW_AUTOMATION=true WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1 \
    xvfb-run -a dbus-run-session -- timeout 180 python3 "${1:-/start-as-user.py}" "$driver" >/tmp/start.out 2>/tmp/start.log
  grep '^{' /tmp/start.out | tail -1
}
# The home as a list: each path, its kind, owner, group and mode, and each file's content.
snapshot() {
  (cd "$home" && find . -mindepth 1 -printf '%p %y %u %g %m\n' | sort && find . -type f -exec sha256sum {} + | sort -k2)
}
welcomes() { cat "$home"/.local/state/kitokey/logs/shell.*.jsonl 2>/dev/null | grep -c '"shell.welcome_shown"'; }
before=$(cd "$home" && find . -mindepth 1 | sort)
# Where the user keeps the meetings — not the default —, and the one they hold.
chosen="$home/Meetings"
meeting="$chosen/2026-11-04_10-00"

# Its first start, the folder the user chooses, a meeting written there.
first_use() {
  first=$(start)
  folder=$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["folder"])' "$first" 2>/dev/null)
  check "its first start, as its user: the window opens and says where the meetings go" "test -n \"\$folder\" || { tail -3 /tmp/start.out; grep -v -E \"dbus-daemon|portal|fuse|^\$\" /tmp/start.log | tail -8; false; }"
  check "the first start shows the welcome" "test \"\$(welcomes)\" = 1"
  check "the first start writes the settings" "test -f \$home/.config/kitokey/settings.toml"
  # The user chooses where the meetings go, as Settings writes it: only the settings read again can
  # tell a later start of it — the default is the folder above.
  runuser -u meet -- sh -c "printf 'sessions = \"%s\"\n' '$chosen' >> '$home/.config/kitokey/settings.toml'"
  # A meeting as capture leaves one (contract session-audio/v2), and its minutes beside it.
  runuser -u meet -- mkdir -p "$meeting"
  runuser -u meet -- sh -c "printf '%s\n' '{\"contract\": \"session-audio/v2\", \"started\": \"2026-11-04T10:00:00+01:00\", \"stopped\": \"2026-11-04T10:30:00+01:00\", \"tracks\": {\"local\": {\"device\": \"Mic\"}}}' > '$meeting/session.json'
  printf '# A meeting\n' > '$meeting/minutes.md'"
}
# What an upgrade must leave besides: a sound in that meeting, five seconds of a note as a microphone gives it
# (session-audio/v2), and models downloaded before, 1.1.1's own for a computer of 16 GB among them: Qwen3-8B has
# left the list since. Stand-ins: Kitokey knows a model by its file, and none is run here.
keeps_more() {
  runuser -u meet -- python3 - "$meeting/local.wav" "$home/.local/share/kitokey/models" <<'PY'
import math, pathlib, sys, wave
with wave.open(sys.argv[1], "wb") as sound:
    sound.setnchannels(1); sound.setsampwidth(3); sound.setframerate(48000)
    sound.writeframes(b"".join(int(2_000_000 * math.sin(at * math.tau * 440 / 48000)).to_bytes(3, "little", signed=True) for at in range(5 * 48000)))
folder = pathlib.Path(sys.argv[2])
folder.mkdir(parents=True, exist_ok=True)
for name in ("ggml-large-v3-turbo-q8_0.bin", "Qwen3-8B-Q4_K_M.gguf", "model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
    (folder / name).write_text("stand-in\n")
PY
}
# The last start, read: that meeting played in its page, and no model left to download.
plays_with_what_is_there() {
  check "the meeting it left there plays, in its page" "python3 -c 'import json, sys; sys.exit(sys.argv[2] not in json.loads(sys.argv[1])[\"played\"])' \"\$again\" \"\$meeting\" || { tail -3 /tmp/start.log; false; }"
  check "the models already there serve: nothing to download" "python3 -c 'import json, sys; left = json.loads(sys.argv[1])[\"to_download\"]; print(\"        to download:\", left, \"bytes\") if left else None; sys.exit(left != 0)' \"\$again\""
}
# Started again: the settings, the meeting and the welcome as the user left them.
reads_again() {
  again=$(start)
  # The window says the folder from the user's home, « ~/ » then its name, never from the machine's root (#1304).
  check "started again, it reads the settings it left: the meetings' folder the user chose" "python3 -c 'import json, sys; sys.exit(json.loads(sys.argv[1])[\"folder\"] != sys.argv[2])' \"\$again\" \"~/\${chosen#\"\$home\"/}\""
  check "started again, it lists the meeting it left there" "python3 -c 'import json, sys; sys.exit(sys.argv[2] not in json.loads(sys.argv[1])[\"meetings\"])' \"\$again\" \"\$meeting\""
  check "started again, no welcome a second time" "test \"\$(welcomes)\" = 1"
}
