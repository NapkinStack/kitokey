"""The window's e2e: engines (moved from e2e_window.py, D234)."""
from __future__ import annotations
import contextlib
import datetime as dt
import hashlib
import http.server
import json
import os
import re
import shutil
import signal
import socket
import subprocess
import threading
import time
from pathlib import Path
from selenium.common.exceptions import WebDriverException
from selenium.webdriver.common.by import By
from e2e.look import axe_violations, buttons_fit, fetch_measured, measured_where_asked, shot_themed
from e2e.page import away, model_said, press, redo_choose, redo_closed, redo_open, show_tab
from e2e.report import check
from e2e.settings_models import DIALOG
from e2e.standins import BY_OWN_ENGINE, LESS_MEMORY, LLM_MARKER, LLM_MODEL, MINUTES_MODELS, OTHER_MODEL, SMALLER_MODEL, WORK, own_engine
from e2e.window import Window, instances, session, tray_click, wait_for


def living(pid: int) -> bool:
    """Whether a process still has a thread that is not a zombie: one whose main thread has ended lives
    on as long as another of its threads does, its leader a zombie meanwhile (#1493)."""
    try:
        tasks = list(Path(f"/proc/{pid}/task").iterdir())
    except OSError:
        return False
    for task in tasks:
        try:
            if (task / "stat").read_text().rsplit(")", 1)[1].split()[0] not in ("Z", "X"):
                return True
        except (OSError, IndexError):
            pass
    return False


def kitokey_llm_written(now: dt.datetime) -> None:
    """DQ. D143, ADR-0020: no Ollama, and the model of ADR-0010's list in Kitokey's models folder — the minutes written
    on this computer by `kitokey-llm`, which the shell starts on 127.0.0.1, checks ready, gives `kitokey-summary` as
    its provider, no agreement asked; and stops when Kitokey ends, no process left. The engine stood in."""
    print("DQ. no Ollama, its model here: the minutes written by kitokey-llm, started, checked ready, stopped with Kitokey (D143)")
    meetings = WORK / "kitokey-llm"
    meeting = meetings / "2026-10-20_10-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    data = WORK / "data-kitokey-llm"
    models = data / "kitokey" / "models"
    models.mkdir(parents=True)
    (models / LLM_MODEL).write_bytes(b"GGUF")
    # The engine stood in: it says its arguments, its pid and its port, and answers /health as llama.cpp's server does.
    engine, said, pid_file, bound = WORK / "kitokey-llm-engine", WORK / "llm-args", WORK / "llm-pid", WORK / "llm-port"
    # The key it was given, as llama.cpp's server reads it (`LLAMA_API_KEY`, D220).
    engine_key = WORK / "llm-key"
    engine.write_text(
        "#!/usr/bin/env python3\n"
        "import http.server, os, sys\n"
        f"open({str(said)!r}, 'w').write(' '.join(sys.argv[1:]))\n"
        f"open({str(engine_key)!r}, 'w').write(os.environ.get('LLAMA_API_KEY', ''))\n"
        f"open({str(pid_file)!r}, 'w').write(str(os.getpid()))\n"
        "class Health(http.server.BaseHTTPRequestHandler):\n"
        "    def do_GET(self):\n"
        "        self.send_response(200 if self.path == '/health' else 404)\n"
        "        self.send_header('content-length', '0')\n"
        "        self.end_headers()\n"
        "    def log_message(self, *_):\n"
        "        pass\n"
        # Given port 0, it binds a free port itself and says which, as llama.cpp's server does (#1481).
        "served = http.server.HTTPServer(('127.0.0.1', int(sys.argv[sys.argv.index('--port') + 1])), Health)\n"
        f"open({str(bound)!r}, 'w').write(str(served.server_port))\n"
        "print(f'listening on http://127.0.0.1:{served.server_port}', file=sys.stderr, flush=True)\n"
        "served.serve_forever()\n")
    engine.chmod(0o755)
    writing = WORK / "summary-args"
    read = lambda path: path.read_text() if path.exists() else ""
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.minutes === null && m.minutes_waiting.length === 0)"
    # Another local engine answering with a model, on the port the environment named for it before D219 and on its
    # own default port when free: Kitokey's own engine writes all the same, and nothing is asked of the other (D219).
    asked_elsewhere: list[str] = []
    class Elsewhere(http.server.BaseHTTPRequestHandler):
        def answer(self) -> None:
            asked_elsewhere.append(f"{self.command} {self.path}")
            body = b'{"models":[{"name":"qwen3:8b"}],"data":[{"id":"qwen3:8b"}]}'
            self.send_response(200)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
        do_GET = do_POST = answer
        def log_message(self, *_):
            pass
    elsewhere = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), Elsewhere)]
    try:
        elsewhere.append(http.server.ThreadingHTTPServer(("127.0.0.1", 11434), Elsewhere))
    except OSError:
        print("    (port 11434 taken: the other engine stood in on the named port alone)")
    for server in elsewhere:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    # The variable that named another engine's address before D219, set as a computer that had it would.
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(engine), KITOKEY_OLLAMA=f"http://127.0.0.1:{elsewhere[0].server_port}")
    started = None
    logs = WORK / "state" / "kitokey" / "logs"
    logged = lambda event: sum(p.read_text().count(f'"{event}"') for p in logs.glob("shell.*.jsonl"))
    ended = {}
    try:
        with window as browser:
            writing.unlink(missing_ok=True)
            browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", meeting.name)
            written = wait_for(browser, lambda b: (meeting / "minutes.md").is_file() and b.execute_script(idle), 20)
            args = read(said).split()
            port = read(bound).strip() or None
            check("no Ollama, its model here: kitokey-llm started on 127.0.0.1 with the model in Kitokey's models folder (D143)",
                  args[:2] == ["-m", str(models / LLM_MODEL)] and "--host" in args and args[args.index("--host") + 1] == "127.0.0.1",
                  args)
            check("kitokey-llm binds its port itself (port 0), none picked and released before (#1481)",
                  "--port" in args and args[args.index("--port") + 1] == "0", args)
            check("kitokey-llm started for what this short meeting needs, 12 288 tokens, never its model's whole context (#1798)",
                  "-c" in args and args[args.index("-c") + 1] == "12288", args)
            check("the minutes written by kitokey-llm: kitokey-summary given its address, no agreement asked (D143)",
                  written and port is not None and f"--provider http://127.0.0.1:{port}/v1" in read(writing)
                  and not browser.execute_script("return location.hash").startswith("#/agree"), [read(writing), browser.execute_script("return location.hash")])
            check("another local engine answering with a model: Kitokey's own writes, nothing asked of the other (D219)",
                  written and not asked_elsewhere, [read(writing), asked_elsewhere])
            key, given = read(engine_key), read(WORK / "summary-key")
            check("kitokey-llm answers Kitokey alone: a key of 256 bits drawn at its launch, given to kitokey-summary, never an argument (D220)",
                  len(key) == 64 and all(c in "0123456789abcdef" for c in key) and given == key and key not in " ".join(args) + read(writing),
                  [len(key), given == key, key in " ".join(args) + read(writing)])
            # The settings file as Kitokey keeps it, read once the minutes are written (D220 2).
            kept = window.file.read_text()
            check("kitokey-llm's key written nowhere: not in the settings file Kitokey keeps (D220)",
                  len(key) == 64 and key not in kept, [len(key), key in kept])
            started = int(read(pid_file)) if read(pid_file).strip().isdigit() else None
            # Kitokey ended by SIGTERM, as a session's end (#961), from within the window: the window left first, its
            # session would end Kitokey its own way, never through SIGTERM, and nothing of Kitokey's own would run.
            before = {event: logged(event) for event in ("shell.terminated", "shell.llm_stopped")}
            for kitokey in instances():
                os.kill(kitokey, signal.SIGTERM)
            # At a logout the session's bus and display go together: the bus closing is what sends SIGTERM (GDBus's
            # exit-on-close), the display lost ends the process at once (GDK's _exit), nothing of Kitokey's own run
            # after. Kitokey killed as soon as it says it heard SIGTERM (the release run, 2026-12-07, D143).
            until = time.monotonic() + 5
            while logged("shell.terminated") == before["shell.terminated"] and time.monotonic() < until:
                time.sleep(0.005)
            for kitokey in instances():
                os.kill(kitokey, signal.SIGKILL)
            wait_for(None, lambda _: not instances(), 5)
            ended = {event: logged(event) - count for event, count in before.items()}
            print(f"    (Kitokey ended by SIGTERM, killed once heard; its log since: {ended})")
    except WebDriverException:
        # The window's own end, Kitokey already gone.
        pass
    for server in elsewhere:
        server.shutdown()
        server.server_close()
    # Kitokey ended: the engine with it.
    def gone(pid: int) -> bool:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return True
        return Path(f"/proc/{pid}/stat").exists() and Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[-1].split()[0] == "Z"
    until = time.monotonic() + 5
    while started is not None and not gone(started) and time.monotonic() < until:
        time.sleep(0.1)
    check("Kitokey ended: kitokey-llm stopped with it, no process left (D143)", started is not None and gone(started), started)
    if started is not None and not gone(started):
        os.kill(started, signal.SIGKILL)
    check("Kitokey ended: kitokey-llm's pid file removed, the engine stopped by Kitokey itself (D143)",
          not (data / "kitokey" / "kitokey-llm.pid").exists(), [sorted(p.name for p in (data / "kitokey").iterdir()), ended])
    # Stopped before Kitokey says it heard SIGTERM: never left to the event loop's end, which a lost display never reaches.
    said = [line for p in sorted(logs.glob("shell.*.jsonl")) for line in p.read_text().splitlines()
            if '"shell.llm_stopped"' in line or '"shell.terminated"' in line][-2:]
    check("SIGTERM heard: kitokey-llm stopped first, before anything a lost display can cut short (#1493)",
          len(said) == 2 and '"shell.llm_stopped"' in said[0] and '"shell.terminated"' in said[1], said)
    # The engine refused (its program missing): the making fails with its reason in the log, kitokey-summary never started.
    refused = meetings / "2026-10-20_11-00"
    session(refused, now - dt.timedelta(minutes=30), 10, {"local.wav": 1000})
    (refused / "transcript.jsonl").write_text((meeting / "transcript.jsonl").read_text())
    # Its reason logged where the engine refused (`shell.llm_refused`); the making then ends failed.
    failed_said = lambda: "".join(line for p in logs.glob("shell.*.jsonl") for line in p.read_text().splitlines()
                                  if '"shell.llm_refused"' in line and "kitokey-llm could not be started" in line)
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(WORK / "no-such-kitokey-llm"))
    with window as browser:
        writing.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", refused.name)
        failed = wait_for(browser, lambda b: b.execute_script(
            "return window.__TAURI__.core.invoke('makings').then(m => arguments[0] in m.failed)", refused.name), 20)
        check("kitokey-llm refused: the making failed, its reason in the log, kitokey-summary never started (D143)",
              failed and failed_said() != "" and not writing.exists() and not (refused / "minutes.md").exists(),
              [failed, failed_said()[-300:], read(writing)])
    # SIGTERM while the engine is still starting (never ready: it never says its port): the engine's stop is bounded,
    # then it is killed by its pid, said by « shell.llm_killed » — macOS has nothing that would end it with Kitokey —
    # and Kitokey leaves within 1.5 s, never held until the engine is ready (#1493).
    starting = meetings / "2026-10-20_12-00"
    session(starting, now - dt.timedelta(minutes=20), 10, {"local.wav": 1000})
    (starting / "transcript.jsonl").write_text((meeting / "transcript.jsonl").read_text())
    deaf, deaf_pid = WORK / "kitokey-llm-deaf", WORK / "llm-deaf-pid"
    deaf.write_text(f"#!/usr/bin/env python3\nimport os, time\nopen({str(deaf_pid)!r}, 'w').write(str(os.getpid()))\ntime.sleep(600)\n")
    deaf.chmod(0o755)
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(deaf))
    heard, gone, kills, signalled = None, None, 0, []
    try:
        with window as browser:
            # Its model still loading after 10 s: said on the meeting's page, and « Annuler » ends the engine at once —
            # it is waited for as long as it lives, whatever the disk.
            browser.execute_script("location.hash = '#/meeting/' + arguments[0]", starting.name)
            step = lambda b: b.execute_script("const s = document.getElementById('making-step'); return s?.getClientRects().length ? s.textContent : null")
            browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", starting.name)
            began = wait_for(None, lambda _: read(deaf_pid).strip().isdigit(), 10) and wait_for(browser, step, 5)
            first = step(browser)
            loading = began and wait_for(browser, lambda b: step(b) == "Préparation du moteur de rédaction", 20)
            check("kitokey-llm slow to load: the summary said being written, then, past 10 s, its engine said being prepared",
                  first == "Rédaction du compte rendu" and loading, [first, step(browser)])
            shot_themed(browser, "llm-loading-fr-light", "light")
            violations = axe_violations(browser)
            check("axe: a meeting whose summary's model loads, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
            slow = int(read(deaf_pid) or 0)
            press(browser, "making-cancel")
            stopped = wait_for(browser, lambda b: not living(slow) and step(b) is None, 5)
            check("« Annuler » while the model loads: the engine ended, nothing written, no failure said",
                  slow > 0 and stopped and not (starting / "minutes.md").exists()
                  and starting.name not in browser.execute_script("return window.__TAURI__.core.invoke('makings').then(m => Object.keys(m.failed))"),
                  [slow, living(slow), step(browser)])
            deaf_pid.unlink(missing_ok=True)
            browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", starting.name)
            wait_for(None, lambda _: read(deaf_pid).strip().isdigit(), 10)
            count, kills = logged("shell.terminated"), logged("shell.llm_killed")
            sent = time.monotonic()
            # The pids read before SIGTERM: a Kitokey whose main thread has ended while another thread
            # lives on no longer shows its program in /proc, and instances() misses it (#1493).
            signalled = instances()
            for kitokey in signalled:
                os.kill(kitokey, signal.SIGTERM)
            while logged("shell.terminated") == count and time.monotonic() < sent + 5:
                time.sleep(0.01)
            heard = time.monotonic() - sent if logged("shell.terminated") > count else None
            wait_for(None, lambda _: not [pid for pid in signalled if living(pid)], 3)
            gone = time.monotonic() - sent if not [pid for pid in signalled if living(pid)] else None
    except WebDriverException:
        pass
    killed = logged("shell.llm_killed") - kills if heard is not None else 0
    left = [pid for pid in signalled if living(pid)] if heard is not None else instances()
    check("SIGTERM while kitokey-llm is still starting: Kitokey says it heard it within 1.5 s and leaves, never held for the engine (#1493)",
          heard is not None and heard < 1.5 and not left, [heard, left])
    check("SIGTERM while kitokey-llm is still starting: the engine killed by its pid, said once, Kitokey gone within 1.5 s (#1493)",
          killed == 1 and gone is not None and gone < 1.5, [killed, gone])
    for pid in left + ([int(read(deaf_pid))] if read(deaf_pid).strip().isdigit() else []):
        with contextlib.suppress(ProcessLookupError):
            os.kill(pid, signal.SIGKILL)
    # The tray's « Quitter » while the engine is still starting: no SIGTERM handler there, `RunEvent::Exit` alone stops
    # the engine, bounded too, never held until it is ready (#1493).
    quitting = meetings / "2026-10-20_13-00"
    session(quitting, now - dt.timedelta(minutes=20), 10, {"local.wav": 1000})
    (quitting / "transcript.jsonl").write_text((meeting / "transcript.jsonl").read_text())
    deaf_pid.unlink(missing_ok=True)
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(deaf))
    gone, kills, quitters, clicked = None, logged("shell.llm_killed"), [], False
    try:
        with window as browser:
            browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", quitting.name)
            wait_for(None, lambda _: read(deaf_pid).strip().isdigit(), 10)
            quitters, sent = instances(), time.monotonic()
            clicked = tray_click("Quitter Kitokey")
            wait_for(None, lambda _: not [pid for pid in quitters if living(pid)], 3)
            gone = time.monotonic() - sent if not [pid for pid in quitters if living(pid)] else None
    except WebDriverException:
        pass
    if gone is None and clicked and quitters and not [pid for pid in quitters if living(pid)]:
        gone = time.monotonic() - sent
    left = [pid for pid in quitters if living(pid)]
    check("« Quitter » while kitokey-llm is still starting: the engine killed by its pid, said once, Kitokey gone within 1.5 s (#1493)",
          clicked and logged("shell.llm_killed") - kills == 1 and gone is not None and gone < 1.5, [clicked, logged("shell.llm_killed") - kills, gone, left])
    run = (WORK / "state" / "kitokey" / "reports" / "running").read_text()
    check("« Quitter »: this run says it leaves, no error said at the next start (D261)", clicked and not left and "leaves" in run.splitlines(), [clicked, left, run])
    for pid in left + ([int(read(deaf_pid))] if read(deaf_pid).strip().isdigit() else []):
        with contextlib.suppress(ProcessLookupError):
            os.kill(pid, signal.SIGKILL)


def engines_ran_on(now: dt.datetime) -> None:
    """RO. D186: a meeting's page says where each engine on this computer ran, last on the maker line of its transcript
    (D185's `ran_on`) and of minutes kitokey-llm wrote (the device it said as it loaded), in the voice guide's words —
    « sur la carte graphique », « sur le processeur » —; nothing for a transcript without the field, nor for minutes it
    did not write or made since. Read with the chip's sentence; axe-core finds no violation. French, then English."""
    print("RO. where each engine ran, said last on the transcript's and the minutes' maker lines: carte graphique, processeur (D186)")
    meetings = WORK / "ran-on"
    said = ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n')
    card, cpu, none = meetings / "2026-10-21_10-00", meetings / "2026-10-21_11-00", meetings / "2026-10-21_12-00"
    for hours, folder, field in ((3, card, ',"ran_on":"Vulkan0"'), (2, cpu, ',"ran_on":"processor"'), (1, none, "")):
        session(folder, now - dt.timedelta(hours=hours), 10, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(said + '{"type":"complete","duration":2.0' + field + "}\n")
    # Minutes there before, made by no engine of this run: nothing said of where.
    (cpu / "minutes.md").write_text("---\ncontract: minutes/v1\nmade: 2026-10-21T11:30:00+02:00\nprovider: local\nmodel: qwen3:8b\n"
                                    "context: null\n---\n\n## A\n\nUn point.\n\n## B\n\n## C\n")
    data = WORK / "data-ran-on"
    models = data / "kitokey" / "models"
    models.mkdir(parents=True)
    (models / LLM_MODEL).write_bytes(b"GGUF")
    # The engine stood in: as it loads, it says the device its layers work on as llama.cpp b12774 does — at `-lv 4` alone (#1797) —,
    # then listens.
    engine = WORK / "kitokey-llm-ran-on"
    engine.write_text(
        "#!/usr/bin/env python3\n"
        "import http.server, sys\n"
        "if '-lv' in sys.argv and int(sys.argv[sys.argv.index('-lv') + 1]) >= 4:\n"
        "    print('llama_kv_cache:    Vulkan0 KV buffer size =  5120.00 MiB', file=sys.stderr, flush=True)\n"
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
    # kitokey-summary stood in as the real one writes: the minutes say when they were made (`made`, minutes/v1).
    summary = WORK / "kitokey-summary-ran-on"
    summary.write_text(
        "#!/bin/sh\n"
        "printf -- '---\\ncontract: minutes/v1\\nmade: 2026-10-21T10:40:00+02:00\\nprovider: local\\nmodel: qwen3:8b\\ncontext: null\\n---\\n\\n"
        "## A\\n\\nUn point.\\n\\n## B\\n\\n## C\\n' > \"$1/minutes.md\"\n"
        "echo '{\"event\": \"sending\", \"host\": \"h\", \"model\": \"m\", \"characters\": 1}'\n"
        "echo '{\"event\": \"written\", \"file\": \"x\"}'\n")
    summary.chmod(0o755)
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.minutes === null && m.minutes_waiting.length === 0)"
    # Each card's maker line as it is read and shown: its chip's sentence, and the place drawn beside it.
    lines = ("const p = document.querySelector('#meeting .card.' + arguments[0] + ' .maker');"
             " if (!p || p.getClientRects().length === 0) return null;"
             " const c = p.querySelector('.model-chip'), r = p.querySelector('.ran-on');"
             " return {label: c ? c.getAttribute('aria-label') : p.textContent, shown: r ? r.textContent : null,"
             " hidden: r ? r.getAttribute('aria-hidden') : null}")

    def makers(browser, meeting: Path, minutes: bool) -> dict:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.execute_script(
            "return document.getElementById('minutes-state')?.dataset.name === arguments[0]", meeting.name), 10)
        read = {}
        for tab in ("transcript", "minutes") if minutes else ("transcript",):
            show_tab(browser, tab)
            read[tab] = wait_for(browser, lambda b, tab=tab: b.execute_script(lines, tab), 10) and browser.execute_script(lines, tab)
        return read

    def ends(read: dict | None, place: str | None) -> bool:
        # Said last, read with its sentence, shown beside the chip and never read twice; none, nothing.
        if not read:
            return False
        if place is None:
            return read["shown"] is None and not any(word in read["label"] for word in ("graphique", "processeur", "graphics card", "processor"))
        return read["label"].endswith(f" · {place}") and read["shown"] == place and read["hidden"] == "true"

    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(engine), KITOKEY_SUMMARY=str(summary))
    kept = window.file.with_name("minutes-ran.json")
    with window as browser:
        browser.set_window_size(1100, 800)
        before = sorted(p.name for p in card.iterdir())
        browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", card.name)
        written = wait_for(browser, lambda b: (card / "minutes.md").is_file() and b.execute_script(idle), 20)
        on_card = makers(browser, card, True)
        check("a transcript Whisper made on a graphics device: its maker line ends « sur la carte graphique » (D186)",
              ends(on_card.get("transcript"), "sur la carte graphique"), on_card.get("transcript"))
        check("minutes kitokey-llm wrote on the device it said as it loaded: their maker line ends « sur la carte graphique » (D186)",
              written and ends(on_card.get("minutes"), "sur la carte graphique"), [written, on_card.get("minutes")])
        check("where kitokey-llm ran kept in the shell's own file beside its settings, nothing added to the meeting's folder but its"
              " minutes (D186)", kept.is_file() and sorted(p.name for p in card.iterdir()) == sorted(before + ["minutes.md"]),
              [kept.is_file(), before, sorted(p.name for p in card.iterdir())])
        violations = axe_violations(browser)
        check("a page saying where its engines ran: axe-core finds no violation (WCAG 2.2 A and AA, D186)", violations == [], violations)
        on_cpu = makers(browser, cpu, True)
        check("a transcript Whisper made on no graphics device: its maker line ends « sur le processeur » (D186)",
              ends(on_cpu.get("transcript"), "sur le processeur"), on_cpu.get("transcript"))
        check("minutes kitokey-llm did not write: nothing said of where (D186)", ends(on_cpu.get("minutes"), None), on_cpu.get("minutes"))
        bare = makers(browser, none, False)
        check("a transcript that says nothing of where: nothing added to its maker line (D186, D185)",
              ends(bare.get("transcript"), None), bare.get("transcript"))
    window = Window(meetings, "en_US.UTF-8", "reminder = false\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(engine), KITOKEY_SUMMARY=str(summary))
    # Each language has settings of its own here (`Window`): the same person's shell file, as a change of language keeps it.
    if kept.is_file():
        shutil.copy(kept, window.file.with_name("minutes-ran.json"))
    with window as browser:
        browser.set_window_size(1100, 800)
        on_card, on_cpu = makers(browser, card, True), makers(browser, cpu, False)
        check("in English: « on the graphics card » on both lines, « on the processor » on the transcript made there (D186)",
              ends(on_card.get("transcript"), "on the graphics card") and ends(on_card.get("minutes"), "on the graphics card")
              and ends(on_cpu.get("transcript"), "on the processor"), [on_card, on_cpu])
        violations = axe_violations(browser)
        check("in English: axe-core finds no violation (D186)", violations == [], violations)
        # Minutes made since by something else: the place kept was theirs, not these minutes', and nothing is said.
        (card / "minutes.md").write_text((cpu / "minutes.md").read_text())
        browser.execute_script("location.hash = '#/'")
        again = makers(browser, card, True)
        check("minutes made since by something else: nothing said of where (D186)", ends(again.get("minutes"), None), again.get("minutes"))


def kitokey_llm_fetched(now: dt.datetime) -> None:
    """DR. D143: `kitokey-llm` shipped, its model absent — offered on a confidential meeting's summary card and in
    Settings' list. Fetched on a click: how far and how long said,
    no room said before anything is fetched, a cut said and taken up where it stopped, a wrong sum said and nothing
    kept; once it is here, the minutes that waited written by it. The published file and the engine stood in."""
    print("DR. kitokey-llm's model offered and fetched: progress, no room, a cut, a wrong sum, then written (D143)")
    body = bytes((n * 2654435761 >> 24) & 0xFF for n in range(3_000_000))
    sha = hashlib.sha256(body).hexdigest()
    asked: list[str] = []
    # The first answer cut at 1.2 MB, sent slowly enough that its speed is measured; the others whole, at once.
    # A length added to `cuts`: sent as slowly, cut there — or whole, when it is all that is left.
    cuts = [1_200_000]

    class Published(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            ranged = self.headers.get("Range", "")
            asked.append(ranged)
            start = int(ranged.removeprefix("bytes=").rstrip("-")) if ranged else 0
            rest = body[start:]
            self.send_response(206 if start else 200)
            self.send_header("Content-Length", str(len(rest)))
            self.end_headers()
            cut = cuts.pop(0) if cuts else None
            try:
                if cut is None:
                    self.wfile.write(rest)
                    return
                for at in range(0, cut, 30_000):
                    self.wfile.write(rest[at:min(at + 30_000, cut)])
                    self.wfile.flush()
                    time.sleep(0.15)
                self.close_connection = True
                self.connection.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Published)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    address = f"http://127.0.0.1:{server.server_address[1]}/{LLM_MODEL}"
    # The engine stood in, as DQ's: it answers /health as llama.cpp's server does.
    engine = WORK / "kitokey-llm-fetched-engine"
    engine.write_text(
        "#!/usr/bin/env python3\n"
        "import http.server, os, sys\n"
        "os.path.isfile(sys.argv[sys.argv.index('-m') + 1]) or sys.exit(1)\n"  # as llama.cpp's server, its model missing
        "open(sys.argv[0] + '.model', 'w').write(os.path.basename(sys.argv[sys.argv.index('-m') + 1]))\n"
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
    meetings = WORK / "kitokey-llm-fetched"
    meeting = meetings / "2026-10-21_10-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    (meeting / "confidential").touch()
    data = WORK / "data-kitokey-llm-fetched"
    models = data / "kitokey" / "models"
    state = "return document.getElementById('minutes-state')?.innerText || ''"
    focused = "const a = document.activeElement; return !a || a === document.body ? 'body' : a.id || a.tagName.toLowerCase()"
    button = lambda b, at: b.execute_script(f"return document.getElementById('{at}')?.textContent ?? ''")

    def started(published: str | None, named: str = "", **more: str) -> "Window":
        window = Window(meetings, "fr_FR.UTF-8", f"reminder = false\n{named}")
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_LLM=str(engine), **({"KITOKEY_LLM_PUBLISHED": published} if published else {}), **more)
        return window

    def offered(browser) -> bool:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
        press(browser, "make-minutes")
        return wait_for(browser, lambda b: b.find_elements(By.ID, "llm-fetch"), 10)

    # A computer reporting 8 GB, no model named for the trial: the signed list's own is offered, nothing fetched.
    with started(None, KITOKEY_MEMORY=str(LESS_MEMORY)) as browser:
        offered(browser)
        size = browser.execute_script("return document.getElementById('llm-fetch-from')?.textContent ?? ''")
        gigabytes = f"{MINUTES_MODELS[SMALLER_MODEL]['bytes'] / 1e9:.1f}".removesuffix(".0").replace(".", ",")
        check("a computer of 8 GB, its model not here: the summary card offers its recommended model at the size the list gives, never a larger computer's (D226, D241)",
              re.sub(r"\s", " ", size) == f"{gigabytes} Go" and not (models.exists() and any(models.iterdir())), size)
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-change"), 10)
        press(browser, "minutes-change")
        wait_for(browser, lambda b: (b.execute_script(DIALOG) or {}).get("ids"), 10)
        got = browser.execute_script(DIALOG) or {}
        advised = [model for model, chips in zip(got.get("ids", []), got.get("chips", [])) if "Recommandé" in chips]
        check("a computer of 8 GB, « Changer de modèle »: « Recommandé » on its own model's card alone, the one in use (D224, D226)",
              advised == [SMALLER_MODEL] == got.get("checked"), got)

    # No room: said before anything is fetched, with what it needs; Settings' list offers the engine.
    with started(f"{address} {10 ** 16} {sha}") as browser:
        shown = offered(browser)
        source = "return document.getElementById('llm-fetch-from')?.textContent ?? ''"
        check("its model not here, kitokey-llm shipped: the summary card offers its engine, 28 characters at most, its size alone beside it, no host (D143, D165, D222)",
              shown and button(browser, "llm-fetch") == "Télécharger le moteur"
              and re.fullmatch(r"\d[\d\u202f,]* \S+", browser.execute_script(source))
              and browser.execute_script("return document.getElementById('llm-fetch')?.getAttribute('aria-describedby')") == "llm-fetch-from", [button(browser, "llm-fetch"), browser.execute_script(source), browser.execute_script(state)])
        found = axe_violations(browser)
        check("the card offering the engine: no violation of axe's WCAG 2.2 A and AA rules (D143)", found == [], found)
        wide = browser.get_window_size()
        browser.set_window_size(420, wide["height"])
        buttons_fit(browser, "#minutes-state", "the summary card offering the engine (D165)")
        browser.set_window_size(wide["width"], wide["height"])
        browser.execute_script("document.getElementById('llm-fetch').focus()")
        press(browser, "llm-fetch")
        refused = wait_for(browser, lambda b: "Libérez de l’espace" in b.execute_script(state), 10)
        check("no room: said in place before anything is fetched, how much it needs, Try again (D143)",
              refused and "Il faut " in browser.execute_script(state) and button(browser, "llm-fetch") == "Réessayer"
              and asked == [] and not (models.exists() and any(models.iterdir())),
              [browser.execute_script(state), asked])
        check("the engine's button pressed, then said refused: the focus not left to the page's start (WCAG 2.4.3, D101)",
              browser.execute_script(focused) != "body", browser.execute_script(focused))
        found = axe_violations(browser)
        check("the card said refused, Réessayer: no violation of axe's WCAG 2.2 A and AA rules (D143)", found == [], found)
        # Its button drawn anew by a later reading — the page's own, its last drawing forgotten —: the focus kept on it (#1461).
        browser.execute_script("const b = document.getElementById('llm-fetch'); b.focus(); b.dataset.old = '1';"
                               "document.getElementById('minutes-state').dataset.key = ''")
        anew = wait_for(browser, lambda b: b.execute_script("return document.getElementById('llm-fetch')?.dataset.old === undefined"), 5)
        check("the card's engine button drawn anew by a later reading: the focus still on it (WCAG 2.4.3, #1461)",
              anew and browser.execute_script(focused) == "llm-fetch", [anew, browser.execute_script(focused)])
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-offered"), 10)
        item = "return document.querySelector('#minutes-offered li[data-by]')?.innerText || ''"
        listed = wait_for(browser, lambda b: b.find_elements(By.ID, "offered-llm"), 10)
        check("Settings, the minutes' block, its model not here: the engine offered, nothing to unfold (D143, D223)",
              listed and browser.execute_script("return document.getElementById('offered-llm').checkVisibility()"), browser.execute_script(item))
        browser.execute_script("const b = document.getElementById('offered-llm'); b.focus(); b.dataset.old = '1';"
                               "document.querySelector('#minutes-offered li[data-by]').dataset.kind = ''")
        anew = wait_for(browser, lambda b: b.execute_script("return document.getElementById('offered-llm')?.dataset.old === undefined"), 5)
        check("Settings' engine button drawn anew by a later reading: the focus still on it (WCAG 2.4.3, #1461)",
              anew and browser.execute_script(focused) == "offered-llm", [anew, browser.execute_script(focused)])

    # A cut: how far and how long said while it comes, then said cut; taken up where it stopped, and written.
    with started(f"{address} {len(body)} {sha}") as browser:
        offered(browser)
        # D165: the engine's button pressed becomes its progress, in its own box; the bytes beside, then the time left.
        measured = fetch_measured(browser, "#llm-fetch", 5)
        check("pressed, the engine's button becomes its progress in the same box, named by its task, its value rising, the bytes beside (D165)",
              measured_where_asked(measured, "Téléchargement du moteur de rédaction"), measured)
        # Its first 2 s: the bytes alone, the speed not yet measured (lina, #1461: counted in time, not in readings).
        beside = [(s["t"], s["says"]) for s in measured["seen"]]
        check("its first 2 s: « X sur Y » beside it, no time left until its speed is measured over 2 s (D143, D165)",
              any(t < 1.8 for t, _ in beside) and not any("environ" in said for t, said in beside if t < 1.8), beside)
        check("while it comes: « X sur Y · environ Z » beside it, from its speed (D143, D165)",
              any(re.fullmatch(r"\d[\d,]* \S+ sur \d[\d,]* \S+ · environ \d+ (s|min)", said) for _, said in beside), beside)
        cut = wait_for(browser, lambda b: "reprend là où il s’est arrêté" in b.execute_script(state), 20)
        part = models / f"{LLM_MODEL}.part"
        check("cut: said in place, Try again, what came kept and never the model (D143)",
              cut and button(browser, "llm-fetch") == "Réessayer" and part.exists() and part.stat().st_size == 1_200_000
              and not (models / LLM_MODEL).exists(), [browser.execute_script(state), part.exists() and part.stat().st_size])
        browser.execute_script("document.getElementById('llm-fetch').focus()")
        # The rest sent slowly: at once, the minutes could be written before its progress was ever drawn (#1800).
        cuts.append(len(body) - 1_200_000)
        press(browser, "llm-fetch")
        # Read once the button is gone, its progress (D165) in its place: until then it holds the focus.
        gone = wait_for(browser, lambda b: not b.find_elements(By.CSS_SELECTOR, "button#llm-fetch"), 10)
        after_again = browser.execute_script("const a = document.activeElement; return [a.id, a.getAttribute('role')]")
        check("Réessayer pressed, its progress in its place holds the focus, never the page's start (WCAG 2.4.3, D101, D165)",
              gone and after_again == ["llm-fetch", "progressbar"], [gone, after_again])
        written = wait_for(browser, lambda b: (meeting / "minutes.md").is_file(), 30)
        check("Try again: taken up where it stopped, its sum checked, the minutes that waited written by kitokey-llm (D143)",
              written and asked[-1] == "bytes=1200000-" and (models / LLM_MODEL).read_bytes() == body,
              [asked, written])
    # A wrong sum: said, nothing of it kept.
    (models / LLM_MODEL).unlink()
    (meeting / "minutes.md").unlink()
    with started(f"{address} {len(body)} {'0' * 64}") as browser:
        offered(browser)
        # Sent slowly again, so « Annuler » is pressed while it comes.
        cuts.append(1_200_000)
        press(browser, "llm-fetch")
        came = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#llm-fetch-cancel:not(:disabled)") and part.exists() and part.stat().st_size, 10)
        press(browser, "llm-fetch-cancel")
        back = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "button#llm-fetch:not(:disabled)"), 10)
        check("« Annuler » on the summary card: the same button back, no failure said, no Try again, nothing of it kept (D222 1)",
              came and back and button(browser, "llm-fetch") == "Télécharger le moteur" and "reprend" not in browser.execute_script(state)
              and sorted(p.name for p in models.iterdir()) == [],
              [came, back, button(browser, "llm-fetch"), browser.execute_script(state), sorted(p.name for p in models.iterdir())])
        press(browser, "llm-fetch")
        wrong = wait_for(browser, lambda b: "n’était pas celui attendu" in b.execute_script(state), 20)
        check("a wrong sum: said in place, Try again, nothing of it kept (D143)",
              wrong and button(browser, "llm-fetch") == "Réessayer" and sorted(p.name for p in models.iterdir()) == [],
              [browser.execute_script(state), sorted(p.name for p in models.iterdir())])
        cuts.append(1_200_000)
        press(browser, "llm-fetch")
        came = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#llm-fetch-cancel:not(:disabled)") and part.exists() and part.stat().st_size, 10)
        press(browser, "llm-fetch-cancel")
        back = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "button#llm-fetch:not(:disabled)"), 10)
        check("a download that failed, asked for again then « Annuler »: offered as at first, why the one before failed said no more (D143, D222 1)",
              came and back and button(browser, "llm-fetch") == "Télécharger le moteur" and "attendu" not in browser.execute_script(state),
              [came, back, button(browser, "llm-fetch"), browser.execute_script(state)])
    # On a computer of 8 GB, no model named, cut then taken up: what comes is kept as the model « Recommandé » is there,
    # and named by the minutes.
    larger, smaller = LLM_MODEL, SMALLER_MODEL
    with started(f"{address.replace(larger, smaller)} {len(body)} {sha}", KITOKEY_MEMORY=str(LESS_MEMORY)) as browser:
        offered(browser)
        cuts.append(1_200_000)
        press(browser, "llm-fetch")
        cut = wait_for(browser, lambda b: "reprend là où il s’est arrêté" in b.execute_script(state), 20)
        short = browser.execute_script("return window.__TAURI__.core.invoke('makings').then((m) => m.short_bytes)")
        check("a computer of 8 GB, its download cut: its model's size is counted among what stopped short (D222 3, D226)", short == len(body), short)
        press(browser, "llm-fetch")
        said = lambda: next(iter(re.findall(r"^model: (.*)$", (meeting / "minutes.md").read_text(), re.M)), "") if (meeting / "minutes.md").is_file() else ""
        wait_for(browser, lambda b: said(), 30)
        kept = sorted(p.name for p in models.iterdir())
        check("a computer of 8 GB, no model named: the model fetched is kept under its recommended one's name, and the minutes that waited name it (D226)",
              cut and kept == [said()] == [smaller], [cut, said(), kept])
        wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then((m) => m.minutes === null)"), 10)
        refused = browser.execute_script("return window.__TAURI__.core.invoke('model_delete', {file: arguments[0]}).then(() => null, (why) => String(why))", smaller)
        check("a computer of 8 GB: its model deleted leaves the disk (D222 2, D226)", refused is None and not any(models.iterdir()), [refused, sorted(p.name for p in models.iterdir())])
    # On a computer of 8 GB, a larger model named, by the meeting or by Settings, and not here: it is the one waited for and the
    # one that writes, though the smaller, « Recommandé » there, is here (D224).
    (meeting / "models.json").write_text(json.dumps({"minutes": {"provider": LLM_MARKER, "model": larger}}))
    invoke = "return window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(() => null, (why) => String(why))"
    toml = lambda provider: f'minutes_provider = "{provider}"\nminutes_model = "{larger}"\n'
    # Of the makings, whether this meeting waits for the engine, and whether its last summary is said failed.
    held = lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then((m) => [arguments[0] in m.llm_waiting, arguments[0] in m.failed])", meeting.name)
    # The file the engine was last started with: the minutes' own line says the model asked for, not the one that ran.
    ran = Path(f"{engine}.model")
    ran_with = lambda: ran.read_text() if ran.exists() else None
    for who, named in (("the confidential meeting", ""), ("Settings", toml(LLM_MARKER)), ("Refaire…, Settings naming another", toml("http://127.0.0.1:9/v1"))):
        for file in (meeting / "minutes.md", ran, *models.iterdir()):
            file.unlink(missing_ok=True)
        (models / smaller).write_bytes(b"GGUF")
        with started(f"{address} {len(body)} {sha}", named, KITOKEY_MEMORY=str(LESS_MEMORY)) as browser:
            if who.startswith("Refaire"):
                # Its summary failed by Settings' writer first: a wait that follows takes that failure away.
                (WORK / "fail-minutes").touch()
                browser.execute_script(invoke, "minutes_asked", {"name": meeting.name})
                failed = wait_for(browser, lambda b: held(b) == [False, True], 15)
                (WORK / "fail-minutes").unlink()
                browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'; {invoke}", "minutes_redo", {"name": meeting.name, "provider": LLM_MARKER, "model": larger})
            shown = wait_for(browser, lambda b: b.find_elements(By.ID, "llm-fetch"), 10) if who.startswith("Refaire") else offered(browser)
            if who.startswith("Refaire"):
                waits = wait_for(browser, lambda b: held(b)[0], 5)
                check("a summary that failed, made again by Kitokey's own engine, not here: it waits, no longer said failed (#1824)",
                      failed and waits and held(browser) == [True, False], [failed, held(browser)])
            if who == "the confidential meeting":
                # An online service saved in Settings writes no confidential meeting: it goes on waiting, and is written below.
                refused = browser.execute_script(invoke, "minutes_saved", {"provider": "https://openrouter.ai/api/v1", "model": "m", "key": None})
                check("another writer saved in Settings: the confidential meeting still waits for its engine (D226, D60)",
                      refused is None and held(browser)[0] is True, [refused, held(browser)])
            if who == "Settings":
                browser.execute_script(invoke, "minutes_saved", {"provider": LLM_MARKER, "model": larger, "key": None})
                freed = wait_for(browser, lambda b: not b.find_elements(By.ID, "llm-fetch"), 10)
                # Its page left, then opened again: the click took #make-minutes away, only a new drawing brings it back.
                browser.execute_script("location.hash = '#/settings'")
                wait_for(browser, lambda b: b.find_elements(By.ID, "offered-toggle"), 10)
                shown = freed and offered(browser)
                check("the writer chosen again in Settings: the summary waits for the engine no longer, it is offered anew (D226)",
                      freed and shown, [freed, shown, browser.execute_script(state)])
            shown and (press(browser, "llm-fetch"), wait_for(browser, lambda b: said(), 30))
            check(f"a computer of 8 GB, a larger model named by {who}, not here: its download offered, then the minutes written with it, never with the smaller (D224)",
                  shown and said() == larger == ran_with() and (models / smaller).read_bytes() == b"GGUF", [bool(shown), said(), ran_with(), browser.execute_script(state)])
            check(f"named by {who}: once written, the summary waits for the engine no longer, so no later download writes it again (#1824)",
                  bool(said()) and held(browser)[0] is False, [said(), held(browser)])
        (meeting / "models.json").unlink(missing_ok=True)
        (meeting / "confidential").unlink(missing_ok=True)
    # The model waited for given up for « Recommandé », here: nothing waits any longer, confidential or not.
    for confidential in (False, True):
        for file in (meeting / "minutes.md", *models.iterdir()):
            file.unlink(missing_ok=True)
        (models / smaller).write_bytes(b"GGUF")
        if confidential:
            (meeting / "confidential").touch()
        largest = OTHER_MODEL
        both = ";".join(f"{address.replace(larger, model)} {len(body)} {sha}" for model in (larger, largest))
        with started(both, toml(LLM_MARKER), KITOKEY_MEMORY=str(LESS_MEMORY)) as browser:
            waited = offered(browser) and held(browser)[0]
            if confidential:
                # Another model not here chosen: a confidential meeting, which this computer alone writes, waits for that one now.
                browser.execute_script(invoke, "minutes_saved", {"provider": LLM_MARKER, "model": largest, "key": None})
                file = "return window.__TAURI__.core.invoke('makings').then((m) => m.llm_waiting[arguments[0]]?.file)"
                check("a confidential meeting waiting, another model not here chosen in Settings: it waits for that one, never the former (D224, D60)",
                      waited and wait_for(browser, lambda b: b.execute_script(file, meeting.name) == largest, 5), browser.execute_script(file, meeting.name))
            refused = browser.execute_script(invoke, "settings_saved", {"change": {"here": "write"}})
            freed = wait_for(browser, lambda b: held(b)[0] is False, 5)
            browser.execute_script(invoke, "minutes_asked", {"name": meeting.name})
            wait_for(browser, lambda b: said(), 30)
            check(f"A larger model waited for, then « Recommandé » taken{', the meeting confidential' if confidential else ''}: it waits no longer, and is written with the smaller, here (D224, D226)",
                  waited and refused is None and freed and said() == smaller, [waited, refused, held(browser), said()])
    (meeting / "confidential").unlink(missing_ok=True)
    server.shutdown()


# A list's chosen entry: whether it fits the list as drawn, and what is said whole under it, if anything —
# inside the window's width.
def models_advanced(now: dt.datetime) -> None:
    """BD. A meeting's own engines (D91), chosen in « Refaire ▾ »'s dialog since D121 (criterion 3) with D122's engine card:
    Settings' first, « Par défaut », the meeting's own checked, kept with the meeting once Refaire is pressed, never on
    Annuler, Settings unchanged; a model gone, Settings unreadable, a service unused while confidential said in the
    dialog; a confidential meeting offered no service; a long name kept inside the dialog. The bar offers none since
    D125 (CV)."""
    print("BD. Refaire's dialog: Settings' first, the meeting's own engine checked and kept, Settings unchanged, a model gone said, no service when confidential (D91, D121)")

    # Settings' minutes by the person's own server on this computer (D219's criterion 2): nothing answers there, kitokey-summary
    # stood in; Kitokey's own engine, its model here, the other engine on this computer the dialog offers.
    here = "http://127.0.0.1:9/v1"
    data = WORK / "data-advanced"
    folder = data / "kitokey" / "models"
    folder.mkdir(parents=True)
    tiny = folder / "ggml-tiny-adv.bin"
    tiny.write_bytes(b"\0" * 16)
    model = WORK / "ggml-adv-settings.bin"
    model.write_bytes(b"\0" * 16)
    named = (f'after = "transcript"\nreminder = false\nmodel = "{model}"\nminutes_provider = "{here}"\nminutes_model = "qwen3:14b"\n'
             'transcription_provider = "https://hears.example/v1"\ntranscription_model = "whisper-1"\n')
    meetings = WORK / "advanced"
    meetings.mkdir()
    meeting = meetings / "2026-10-18_12-00"
    hearing, writing = WORK / "hearing-args", WORK / "summary-args"
    read = lambda path: path.read_text() if path.exists() else ""
    own = lambda: json.loads((meeting / "models.json").read_text()) if (meeting / "models.json").exists() else None
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)"
    # The meeting Refaire opens, as a recording leaves it: its transcript heard by the model it chose,
    # tiny, Settings' for the minutes. A meeting's engine is chosen in Refaire's dialog (D121, D122).
    session(meeting, now - dt.timedelta(hours=2), 1, {"local.wav": 1000})
    (meeting / "models.json").write_text(json.dumps({"transcription": {"engine": "whisper", "model": tiny.name}}))
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-tiny-adv","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n'
    )
    full = Window(meetings, "fr_FR.UTF-8", named)
    full.env.update(own_engine(data))
    with full as browser:
        before = full.file.read_text()
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        got = redo_open(browser, "transcription") or {}
        check("« Refaire la transcription »: this computer checked and « Par défaut », the meeting's own model on it (D91, D225)",
              got.get("marked") == ["here"] and got.get("checked") == "here" and got["models"]["here"] == "Whisper tiny adv", got)
        # Annuler: nothing changed.
        redo_choose(browser, "here", model.name)
        press(browser, "redo-dialog-cancel")
        closed = redo_closed(browser)
        check("Annuler: the dialog closed, the meeting's engines as they were",
              closed and own() == {"transcription": {"engine": "whisper", "model": tiny.name}}, own())
        redo_open(browser, "transcription")
        redo_choose(browser, "here", model.name)
        hearing.unlink(missing_ok=True)
        press(browser, "redo-dialog-do")
        redone = wait_for(None, lambda b: str(model) in read(hearing), 15)
        check("Refaire with Settings' own model chosen: made again by Settings' model, the meeting's own choice dropped",
              redone and own() is None, (read(hearing), own()))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        # Its minutes first, by Settings' model: then Refaire on them.
        browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", meeting.name)
        wait_for(None, lambda b: (meeting / "minutes.md").exists(), 15)
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        got = redo_open(browser, "minutes") or {}
        check("« Refaire le compte rendu »: Settings' server checked and « Par défaut », nothing leaving this computer, Kitokey's own engine beside it (D225, D219)",
              got.get("marked") == ["online"] and got.get("checked") == "online" and got.get("free") == ["here", "online"]
              and got["says"]["online"] == "Rien ne quitte cet ordinateur.", got)
        redo_choose(browser, "here")
        writing.unlink(missing_ok=True)
        press(browser, "redo-dialog-do")
        wrote = wait_for(None, lambda b: BY_OWN_ENGINE.search(read(writing)), 15)
        check("Refaire with « Sur cet ordinateur » checked: made again by Kitokey's own engine, kept for the meeting (D219)",
              wrote and here not in read(writing) and own() == {"minutes": {"provider": LLM_MARKER, "model": LLM_MODEL}}, (read(writing), own()))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        got = redo_open(browser, "minutes") or {}
        check("opened again: the meeting's own engine checked, « Par défaut » on Settings'", got.get("checked") == "here" and got.get("marked") == ["online"], got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        # Its own model on the person's server not the one Settings name: a local provider is always usable
        # (meeting_models::applied), so it is the meeting's, said on its card (sam's M4 on #1342, D225).
        (meeting / "models.json").write_text(json.dumps({"minutes": {"provider": here, "model": "ancien:1b"}}))
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        got = redo_open(browser, "minutes") or {}
        check("its own model on Settings' server: that card checked, the meeting's model said on it, never Settings'",
              got.get("checked") == "online" and got.get("marked") == ["online"] and got["models"]["online"] == "Ancien 1b", got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        (meeting / "models.json").write_text(json.dumps({"minutes": {"provider": LLM_MARKER, "model": LLM_MODEL}}))
        # Its own model fails: the page names it, and where to choose another — « Refaire › Refaire le compte rendu », not Settings.
        failure = "const w = document.querySelector('#minutes-state .what'); return w ? w.textContent : ''"
        # The notification, read before the page: the same sentence.
        notified = WORK / "notified-own-minutes"
        monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                                   stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
        time.sleep(0.5)
        (WORK / "fail-minutes").touch()
        try:
            redo_open(browser, "minutes")
            # Its end awaited with another application in front: told only then (D92).
            away(browser, lambda: (press(browser, "redo-dialog-do"), wait_for(None, lambda b: "pas pu être refait" in notified.read_text(), 15)))
            failed = wait_for(browser, lambda b: "Le dernier Refaire a échoué" in b.execute_script(failure), 15)
            told = browser.execute_script(failure)
            check("the meeting's own minutes model fails: the page names it, and « Refaire › Refaire le compte rendu » to choose another",
                  failed and model_said(browser, LLM_MODEL) in told and "Refaire\u00a0› Refaire le compte rendu" in told and "réglages" not in told and "Avancé" not in told, told)
            heard_own = wait_for(None, lambda b: "pas pu être refait" in notified.read_text(), 10)
            since = len(notified.read_text())
            said_own = notified.read_text()
            check("and its notification says the same: the model named, « Refaire › Refaire le compte rendu », never Settings",
                  heard_own and model_said(browser, LLM_MODEL) + ", choisi pour cette réunion" in said_own and "Refaire\u00a0› Refaire le compte rendu" in said_own
                  and "réglages" not in said_own, said_own[-500:])
            # Settings' model fails: Settings' wording, as before.
            (meeting / "models.json").unlink()
            wait_for(browser, lambda b: b.execute_script(idle), 15)
            browser.execute_script("location.hash = '#/'")
            browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
            redo_open(browser, "minutes")
            writing.unlink(missing_ok=True)
            away(browser, lambda: (press(browser, "redo-dialog-do"),
                                   wait_for(None, lambda b: "pas pu être refait" in notified.read_text()[since:], 15)))
            failed = wait_for(browser, lambda b: "qwen3:14b" in read(writing) and "Le dernier Refaire a échoué" in b.execute_script(failure), 15)
            told = browser.execute_script(failure)
            check("Settings' minutes model fails: Settings' wording, no « Refaire › »",
                  failed and "dans les Réglages" in told and "Refaire\u00a0›" not in told, told)
            heard_settings = wait_for(None, lambda b: "pas pu être refait" in notified.read_text()[since:], 10)
            said_settings = notified.read_text()[since:]
            check("and its notification keeps Settings' wording",
                  heard_settings and "dans les Réglages" in said_settings and "Refaire\u00a0›" not in said_settings, said_settings[-500:])
        finally:
            monitor.terminate()
            (WORK / "fail-minutes").unlink()
            (meeting / "models.json").write_text(json.dumps({"minutes": {"provider": LLM_MARKER, "model": LLM_MODEL}}))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        check("Settings unchanged by Refaire", full.file.read_text() == before, full.file.read_text())
        # Refaire la transcription: the transcript alone, by the meeting's engines — its minutes untouched.
        minutes_before = (meeting / "minutes.md").read_text()
        hearing.unlink(missing_ok=True)
        writing.unlink(missing_ok=True)
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        redo_open(browser, "transcription")
        press(browser, "redo-dialog-do")
        heard = wait_for(None, lambda b: str(model) in read(hearing), 15)
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        time.sleep(2)
        check("Refaire la transcription makes the transcript alone, its minutes untouched",
              heard and not writing.exists() and (meeting / "minutes.md").read_text() == minutes_before, (read(hearing), read(writing)))
        # Settings unreadable: the dialog still opens, from those last read, and says why.
        kept_settings = full.file.read_text()
        full.file.write_text("this is [not toml")
        got = redo_open(browser, "transcription")
        full.file.write_text(kept_settings)
        check("Settings unreadable: Refaire's dialog opens all the same, offering what was last read, and says it",
              bool(got) and got["marked"] == ["here"] and got["models"]["here"] == "Whisper adv settings" and bool(got["said"]), got)
        if got:
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
        # A model gone: said on the page, Settings' standing in. « Détails » folded first by the person, as a meeting
        # opens: the page opens it by itself to say it (D121 4b, nora's y25).
        if browser.execute_script("return document.getElementById('meeting-details')?.open === true"):
            browser.find_element(By.CSS_SELECTOR, "#meeting-details > summary").click()
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting-details')?.open === false"), 3)
        (meeting / "models.json").write_text(json.dumps({"transcription": {"engine": "whisper", "model": tiny.name}}))
        tiny.unlink()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        said = wait_for(browser, lambda b: b.find_elements(By.ID, "models-gone") and b.find_element(By.ID, "models-gone").is_displayed(), 10)
        gone_said = browser.execute_script("return document.getElementById('models-gone')?.textContent")
        check("a model chosen for the meeting and gone: said on its page, Settings' standing in",
              said and gone_said == "Le moteur de transcription choisi pour cette réunion ne peut pas être utilisé\u00a0: Whisper adv settings le remplace, sur cet ordinateur.", gone_said)
        check("« Détails » folded, opened by the page to say it (D121 4b)",
              browser.execute_script("return document.getElementById('meeting-details')?.open") is True, browser.execute_script("return document.getElementById('meeting-details')?.open"))
        got = redo_open(browser, "transcription") or {}
        check("and in Refaire's dialog: « Par défaut » checked, by its role (D145), the model gone said, never silently another",
              got.get("checked") == "here" and got["models"]["here"] == "Whisper adv settings" and "Whisper adv settings le remplace, sur cet ordinateur" in (got.get("said") or ""), got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        # Both gone: each step's dialog says its own alone (D225, ines' reading of #1814).
        (meeting / "models.json").write_text(json.dumps({"transcription": {"engine": "whisper", "model": tiny.name}, "minutes": {"provider": "https://other.example/v1", "model": "m"}}))
        for step, alone in (("transcription", "Le moteur de transcription choisi pour cette réunion ne peut pas être utilisé\u00a0: Whisper adv settings le remplace, sur cet ordinateur."),
                            ("minutes", "Le service choisi pour le compte rendu de cette réunion ne peut pas être utilisé\u00a0: Qwen3 14b le remplace, sur cet ordinateur.")):
            got = redo_open(browser, step) or {}
            check(f"both of the meeting's engines gone: Refaire's dialog says the one it makes again by alone ({step}, D225)", got.get("said") == alone, got)
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
        # Confidential, Settings hearing and writing by services: no card is online — Settings' says who makes it
        # here —; a service chosen is said unused, and refused.
        serviced = kept_settings + ('engine = "service"\ntranscription_agreed = "hears.example"\n'
                                    'minutes_agreed = "writes.example"\n')
        serviced = serviced.replace(f'minutes_provider = "{here}"', 'minutes_provider = "https://writes.example/v1"').replace('minutes_model = "qwen3:14b"', 'minutes_model = "gpt-4.1-mini"')
        full.file.write_text(serviced)
        (meeting / "confidential").write_bytes(b"")
        (meeting / "models.json").write_text(json.dumps({"transcription": {"engine": "service", "provider": "https://hears.example/v1", "model": "whisper-1"}}))
        got = redo_open(browser, "transcription") or {}
        check("confidential, Settings naming a service: this computer alone to choose, « Par défaut », the other card saying why (D60, D225)",
              got.get("free") == ["here"] and got.get("marked") == ["here"] and "Réunion confidentielle" in got["says"]["online"] and got["buttons"]["online"] is None, got)
        check("a service the confidential meeting chose: not checked, « Par défaut » is, said unused while confidential",
              got.get("checked") == "here" and "le service en ligne choisi n’est pas utilisé" in (got.get("said") or ""), got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        got = redo_open(browser, "minutes") or {}
        check("its minutes' dialog: this computer alone either", got.get("free") == ["here"] and got.get("checked") == "here", got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        refused = browser.execute_async_script(
            "const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('meeting_models_chosen', {name: arguments[0], chosen: arguments[1]}).then(() => done('kept'), () => done('refused'))",
            meeting.name, {"minutes": {"provider": "https://writes.example/v1", "model": "gpt-4.1-mini"}})
        check("a service chosen for a confidential meeting is refused, nothing written",
              refused == "refused" and own() == {"transcription": {"engine": "service", "provider": "https://hears.example/v1", "model": "whisper-1"}}, [refused, own()])
        (meeting / "confidential").unlink()
        full.file.write_text(kept_settings)
    # In English: the same dialog, its words.
    english_full = Window(meetings, "en_US.UTF-8", named)
    english_full.env.update(own_engine(data))
    with english_full as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        got = redo_open(browser, "minutes") or {}
        check("in English: « Write the summary again », Settings' server « Default », its button naming the making",
              got.get("title") == "Write the summary again" and got.get("marked") == ["online"] and got["names"]["online"] == "Online service or your server"
              and got.get("go") == ["Cancel", "Write the summary again"], got)
        press(browser, "redo-dialog-cancel")
