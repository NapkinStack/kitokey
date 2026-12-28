"""The window's e2e: the names Kitokey proposes for a meeting's voices, each with the line it was read in (D255)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import os
import shutil
import signal
import threading
import time
from selenium.common.exceptions import WebDriverException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.engines import living
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import press, show_tab
from e2e.report import check
from e2e.standins import LLM_MODEL, SUMMARY, WORK, own_engine
from e2e.voices_again import MADE, TELLER
from e2e.window import Window, instances, playable, session, wait_for

ONLINE = "writes.example"
# `kitokey-summary --names` played here as `summarising/v1` writes it: each run kept with its meeting, provider and process, held while
# the gate is there; a provider elsewhere would be asked, as the real minutes are. Anything else is the minutes' stand-in's.
NAMER, SEARCHES, GATE, ANSWERS = (WORK / name for name in ("kitokey-summary-names", "names-runs.jsonl", "gate-names", "names-answers.json"))
NAMER.write_text(
    f"""#!/usr/bin/env python3
import json, os, sys, time, urllib.request
from pathlib import Path
if sys.argv[1] != "--names":
    os.execv("{SUMMARY}", ["{SUMMARY}", *sys.argv[1:]])
meeting, provider = Path(sys.argv[2]).name, sys.argv[sys.argv.index("--provider") + 1]
with open("{SEARCHES}", "a") as runs:
    runs.write(json.dumps([meeting, provider, os.getpid()]) + "\\n")
if not provider.startswith("http://127.0.0.1:"):
    urllib.request.urlopen(urllib.request.Request(os.environ["STANDIN"] + "/names", data=b"{{}}"))
print(json.dumps({{"event": "sending", "host": "local", "model": "m", "characters": 1}}), flush=True)
while Path("{GATE}").exists():
    time.sleep(0.05)
voices = json.loads(Path("{ANSWERS}").read_text())[meeting]
if voices is None:
    print("kitokey-summary: the model's answer is not names", file=sys.stderr)
    sys.exit(1)
print(json.dumps({{"event": "proposed", "voices": voices}}), flush=True)
"""
)
NAMER.chmod(0o755)


def voices_names_proposed(now: dt.datetime) -> None:
    """EO. D255, D247's boards 5 and 6: once a meeting's voices are told, their names are looked for on this computer
    alone, though an online service writes the minutes. The search gives way to a summary asked, a recording, a transcript
    and Kitokey being quit, and is taken up again; a meeting told before is never searched. The names found wait folded in the line that
    said they were sought, then show with the line each was read in; one gesture gives a name to every line of its voice
    or sets it aside, and « Annuler » takes either back. Nobody named, or a search that failed, is said. By keyboard,
    axe in French light and English dark, the layout audit (D157)."""
    print("EO. the names proposed for a meeting's voices, with their line, accepted or set aside (D255)")
    meetings, data = WORK / "voices-names", WORK / "data-voices-names"
    called, nobody, fails, before, heard = (f"2026-12-05_1{hour}-00" for hour in range(5))
    lines = (("local", "Hugo, où en sont les tests ?"), ("remote", "Tout passe depuis hier."), ("local", "Camilleri arrive. Et toi Camille, tu prends les notes ?"),
             ("remote", "Oui, pour mercredi."), ("remote", "On a fini."))
    for at, name in enumerate((called, nobody, fails, before, heard)):
        folder = meetings / name
        session(folder, now - dt.timedelta(hours=5 - at), 1, {}, form="v3")
        playable(folder)
        segments = [{"type": "segment", "speaker": "others" if track == "remote" else "me", "track": track, "voice": None,
                     "start": 1.0 * index, "end": index + 0.8, "text": text} for index, (track, text) in enumerate(lines)]
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            + "".join(json.dumps(one) + "\n" for one in segments) + json.dumps({"type": "complete", "duration": 5.0, "made": MADE}) + "\n")
    (meetings / before / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 2, "aligned_on": MADE, "engine": "sherpa-onnx",
        "model": "m", "made": MADE, "told": [{"track": "remote", "start": start, "voice": voice} for start, voice in ((1.0, "1"), (3.0, "2"), (4.0, "1"))]}))
    own = own_engine(data)
    for file in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
        (data / "kitokey" / "models" / file).write_bytes(b"\0" * 16)
    tiny = data / "kitokey" / "models" / "ggml-tiny-a.bin"
    tiny.write_bytes(b"\0" * 16)
    found = {"remote/1": {"name": "Hugo", "line": {"speaker": "me", "start": 0.0}}, "remote/2": {"name": "Camille", "line": {"speaker": "me", "start": 2.0}}}
    ANSWERS.write_text(json.dumps({called: found, nobody: {}, fails: None, before: found}))
    asked: list[str] = []

    class Online(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            asked.append(self.path)
            self.send_response(200)
            self.send_header("content-length", "0")
            self.end_headers()

        def log_message(self, *_):
            pass

    online = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Online)
    threading.Thread(target=online.serve_forever, daemon=True).start()
    writer = f'minutes_provider = "https://{ONLINE}/v1"\nminutes_model = "m"\nminutes_agreed = "{ONLINE}"\n'
    env = {**own, "KITOKEY_VOICES": str(TELLER), "KITOKEY_SUMMARY": str(NAMER), "STANDIN": f"http://127.0.0.1:{online.server_port}"}

    runs = lambda: [tuple(json.loads(line)) for line in SEARCHES.read_text().splitlines()] if SEARCHES.is_file() else []
    names = lambda name: json.loads((meetings / name / "speakers.json").read_text()).get("voices", {}) if (meetings / name / "speakers.json").is_file() else {}
    lived = lambda name: [json.loads(line) for line in (meetings / name / "transcript.jsonl").read_text().splitlines()]
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map((w) => w.textContent.trim())"
    focused = "return document.activeElement?.id ?? null"
    line = "return document.getElementById('voices-line')?.textContent.trim() ?? null"
    rows = ("return [...document.querySelectorAll('#voices-asked .name-row')].map((r) => { const t = (s) => r.querySelector(s)?.textContent.trim() ?? null;"
            " return {state: r.dataset.state, voice: t('.name-who .who'), lines: t('.name-who .says'), at: t('.name-proof .line-time'),"
            " proof: [...r.querySelectorAll('.name-proof p')].map((p) => p.textContent.trim()), marked: t('.name-proof mark'),"
            " field: r.querySelector('input')?.value ?? null, yes: t('.is-it'), done: t('.name-done'), none: t('.name-none')}; })")

    def until(holds, seconds: float = 10) -> bool:
        end = time.monotonic() + seconds
        while time.monotonic() < end and not holds():
            time.sleep(0.05)
        return holds()

    def keys(browser, *pressed: str) -> None:
        for key in pressed:
            ActionChains(browser).send_keys(key).perform()

    def page(browser, meeting: str) -> None:
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting}")
        wait_for(browser, lambda b: b.execute_script("const p = document.getElementById('meeting');"
                 " return p?.dataset.name === arguments[0] && p.querySelectorAll('.transcript .lines .who').length > 0", meeting), 15)
        show_tab(browser, "transcript")

    def told(browser, meeting: str) -> None:
        browser.execute_script("window.__TAURI__.core.invoke('voices_given', {name: arguments[0], hint: 2})", meeting)

    def seen(browser, what: str, name: str, theme: str) -> None:
        violations = axe_violations(browser)
        check(f"axe: {what}, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, f"EO {what}")
        shot_themed(browser, name, theme)

    SEARCHES.unlink(missing_ok=True)
    GATE.touch()
    searching = "Kitokey cherche leurs prénoms dans la transcription."
    quiet = 'after = "nothing"\nreminder = false\n'
    window = Window(meetings, "fr_FR.UTF-8", quiet + writer, env=env)
    kept = window.file.with_name("names-proposed.json")
    second, ended = 0, False
    try:
        with window as browser:
            page(browser, called)
            told(browser, called)
            said = wait_for(browser, lambda b: b.execute_script(line) == searching and len(runs()) == 1, 15)
            check("the voices told, their names are looked for at once and the page says it, on this computer though a service writes the"
                  " minutes; a meeting told before is not searched", said and runs()[0][0] == called and runs()[0][1].startswith("http://127.0.0.1:")
                  and asked == [], [browser.execute_script(line), runs(), asked])
            seen(browser, "the names looked for, French light", "d255-searching-fr-light", "light")
            # A summary asked meanwhile goes first.
            first = runs()[0][2] if runs() else 0
            (WORK / "gate-minutes").touch()
            browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", called)
            gave = until(lambda: bool(first) and not living(first) and asked == ["/write"])
            time.sleep(1.5)
            check("a summary asked while they are looked for: the search stops at once, nothing said failed, and none runs beside it",
                  gave and len(runs()) == 1 and browser.execute_script(line) == searching, [gave, runs(), asked, browser.execute_script(line)])
            (WORK / "gate-minutes").unlink(missing_ok=True)
            again = until(lambda: (meetings / called / "minutes.md").is_file() and len(runs()) == 2, 15)
            check("the summary written, the search is taken up again", again, [runs(), asked])
            # A recording started, then a transcript made again: each goes first too, for as long as it lasts.
            invoke = lambda command, **given: browser.execute_script("window.__TAURI__.core.invoke(arguments[0], arguments[1])", command, given)
            hearing = WORK / "gate-hearing"
            hearing.touch()
            for what, begin, end in (("a recording", lambda: invoke("record", start=True), lambda: invoke("record", start=False)),
                                     ("a transcript", lambda: invoke("transcript_redo", name=heard, model=str(tiny)), hearing.unlink)):
                before_it, running = len(runs()), runs()[-1][2] if runs() else 0
                begin()
                gave = until(lambda: bool(running) and not living(running))
                time.sleep(1.5)
                alone = len(runs()) == before_it
                end()
                check(f"{what} started while they are looked for: the search stops at once and none runs beside it; ended, it is taken up again",
                      gave and alone and until(lambda: len(runs()) == before_it + 1, 15), [gave, alone, before_it, runs()])
            second = runs()[-1][2] if runs() else 0
            for kitokey in instances():
                os.kill(kitokey, signal.SIGTERM)
            ended = until(lambda: bool(second) and not living(second))
    except WebDriverException:
        # Kitokey ended under its driver.
        pass
    check("Kitokey ended, the search ends with it", ended, second)

    SEARCHES.unlink(missing_ok=True)
    with Window(meetings, "fr_FR.UTF-8", quiet + writer, env=env) as browser:
        page(browser, called)
        again = until(lambda: [run[0] for run in runs()] == [called], 15)
        check("started again, Kitokey takes the search up where it was due, and there alone", again
              and wait_for(browser, lambda b: b.execute_script(line) == searching, 5), [runs(), browser.execute_script(line)])
        files = {file.name: file.read_bytes() for file in (meetings / called).iterdir() if file.is_file()}
        GATE.unlink()
        folded = wait_for(browser, lambda b: b.execute_script(line) == "2 prénoms entendus dans la réunion.", 10)
        check("found while the page is read, they wait folded in the line that said they were sought", folded and browser.execute_script(rows) == [],
              [browser.execute_script(line), browser.execute_script(rows)])
        check("nobody has agreed: no name in any file of the meeting", {file.name: file.read_bytes() for file in (meetings / called).iterdir() if file.is_file()}
              == files and not any(b"Hugo\"" in content for content in files.values()) and kept.is_file(), sorted(files))
        browser.execute_script("document.getElementById('names-see')?.focus()")
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script(rows) != [], 5)
        got = browser.execute_script(rows)
        check("« Voir » shows a row a voice, each with the line its name was read in, marked, and the voice's answer; the first « C’est » focused"
              " (D247's board 5)", got == [
                  {"state": "open", "voice": "Voix 1", "lines": "2 lignes", "at": "0:00", "proof": ["Vous Hugo, où en sont les tests ?", "Voix 1 Tout passe depuis hier."],
                   "marked": "Hugo", "field": "Hugo", "yes": "C’est Hugo", "done": None, "none": None},
                  {"state": "open", "voice": "Voix 2", "lines": "1 ligne", "at": "0:02", "proof": ["Vous Camilleri arrive. Et toi Camille, tu prends les notes ?", "Voix 2 Oui, pour mercredi."],
                   "marked": "Camille", "field": "Camille", "yes": "C’est Camille", "done": None, "none": None}]
              and browser.execute_script(line) == "Qui vous parlait\u202f?" and browser.execute_script(focused) == "name-is-1", [got, browser.execute_script(focused)])
        got = browser.execute_script("return [...document.querySelectorAll('#voices-asked .name-proof mark')].map((m) => m.previousSibling.textContent)")
        check("the name is marked where it is said, not inside a longer one before it", got[1:] == ["Camilleri arrive. Et toi "], got)
        seen(browser, "the names proposed, French light", "d255-names-fr-light", "light")
        transcript = lived(called)
        keys(browser, Keys.ENTER)
        named = wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Hugo", "Vous", "Voix 2", "Hugo"], 10)
        got = browser.execute_script(rows)
        check("one gesture names every line of the voice; its row says so and the next one is focused (board 6)", named and list(names(called).values()) == ["Hugo"]
              and [row["state"] for row in got] == ["named", "open"] and got[0]["done"] == "Hugo" and browser.execute_script(focused) == "name-is-2",
              [browser.execute_script(whos), names(called), got, browser.execute_script(focused)])
        seen(browser, "one name accepted, French light", "d255-named-fr-light", "light")
        browser.execute_script("document.getElementById('name-undo-1')?.focus()")
        keys(browser, Keys.ENTER)
        back = wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Voix 1", "Vous", "Voix 2", "Voix 1"], 10)
        check("« Annuler » gives the meeting back as it was, the name proposed again and focused", back and names(called) == {} and lived(called) == transcript
              and wait_for(browser, lambda b: b.execute_script(focused) == "name-is-1", 5), [browser.execute_script(whos), names(called), browser.execute_script(focused)])

        def corrected() -> tuple[str | None, str | None, bool]:
            # Emptied by its keys: the driver's `clear` says no `input`, which a person's gesture does.
            browser.find_element(By.ID, "name-field-1").click()
            ActionChains(browser).key_down(Keys.CONTROL).send_keys("a").key_up(Keys.CONTROL).send_keys(Keys.BACKSPACE).perform()
            emptied = browser.execute_script("return document.getElementById('name-is-1').getAttribute('aria-disabled')")
            keys(browser, "Hugues")
            typed = browser.execute_script(rows)[0]["yes"]
            keys(browser, Keys.ENTER)
            return emptied, typed, wait_for(browser, lambda b: b.execute_script(whos)[1:2] == ["Hugues"], 10)

        emptied, typed, named = corrected()
        check("a name corrected in its field is the one given; none typed, nothing to give", emptied == "true" and typed == "C’est Hugues" and named
              and list(names(called).values()) == ["Hugues"], [emptied, typed, browser.execute_script(whos), names(called)])
        press(browser, "name-undo-1")
        wait_for(browser, lambda b: b.execute_script(rows)[0]["state"] == "open", 10)
        got = browser.execute_script(rows)[0]
        check("a name corrected, then « Annuler »: the row proposes the name it was read with, not the one typed", [got["field"], got["yes"]] == ["Hugo", "C’est Hugo"], got)
        # The page drawn again while a name is typed: the caret stays where it was.
        browser.find_element(By.ID, "name-field-1").click()
        browser.execute_script("document.getElementById('name-field-1').setSelectionRange(2, 2)")
        browser.execute_async_script("const done = arguments[0]; document.getElementById('name-field-1').dataset.before = 'true'; refresh().then(() => done())")
        got = browser.execute_script("const f = document.activeElement; return [f.id, f.selectionStart, f.selectionEnd, f.dataset.before ?? null]")
        check("the page drawn again while a name is typed: the focus and the caret stay in its field", got == ["name-field-1", 2, 2, None], got)
        corrected()
        press(browser, "name-no-2")
        aside = wait_for(browser, lambda b: b.execute_script(rows)[1]["done"] == "Prénom écarté", 5)
        press(browser, "name-undo-2")
        back = wait_for(browser, lambda b: b.execute_script(rows)[1]["state"] == "open", 5)
        press(browser, "name-no-2")
        aside = aside and wait_for(browser, lambda b: b.execute_script(rows)[1]["done"] == "Prénom écarté", 5)
        check("a name set aside is said, comes back with « Annuler », and gives nobody a name", aside and back and list(names(called).values()) == ["Hugues"],
              [browser.execute_script(rows), names(called)])
        # The person changes the name on the line itself: the row's « Annuler » would take back a name no longer there, and goes.
        renamed = lambda who: browser.execute_script(
            "window.__TAURI__.core.invoke('voice_named', {name: arguments[0], track: 'remote', start: 1.0, who: arguments[1]}).then(() => refresh())", called, who)
        renamed("Maya")
        changed = wait_for(browser, lambda b: b.execute_script(whos)[1:2] == ["Maya"] and [row["voice"] for row in b.execute_script(rows)] == ["Voix 2"], 10)
        check("a name changed since in the transcript is not « Annuler »'s to take away", changed and not browser.find_elements(By.ID, "name-undo-1"),
              [browser.execute_script(whos), browser.execute_script(rows), names(called)])
        renamed("Hugues")
        wait_for(browser, lambda b: b.execute_script(whos)[1:2] == ["Hugues"], 10)

    # In English and dark: the same person's shell file, kept through a change of language.
    window = Window(meetings, "en_US.UTF-8", quiet + writer + 'appearance = "dark"\n', env=env)
    if kept.is_file():
        shutil.copy(kept, window.file.with_name(kept.name))
    with window as browser:
        page(browser, called)
        time.sleep(1.5)
        check("opened again, a name given or set aside is not asked again, and nothing is searched twice", browser.execute_script(rows) == []
              and browser.execute_script("return document.getElementById('voices-said')?.textContent ?? null") is not None and len(runs()) == 1,
              [browser.execute_script(line), runs()])
        told(browser, called)
        shown = wait_for(browser, lambda b: len(b.execute_script(rows)) == 1 or b.find_elements(By.ID, "names-see"), 15)
        if browser.find_elements(By.ID, "names-see"):
            press(browser, "names-see")
        got = browser.execute_script(rows)
        check("its voices told again, the name set aside is proposed again, the voice the person named is not questioned", shown and len(got) == 1
              and [got[0]["voice"], got[0]["yes"]] == ["Voice 2", "It’s Camille"] and list(names(called).values()) == ["Hugues"], [got, names(called)])
        seen(browser, "a name proposed, English dark", "d255-names-en-dark", "dark")
        # An answer holds for the voices it was read on: told again, « 2 » may be another person.
        press(browser, "name-no-2")
        wait_for(browser, lambda b: [row["done"] for row in b.execute_script(rows)] == ["Name dismissed"], 5)
        aside, stale = browser.execute_script(rows), json.loads((meetings / called / "voices.json").read_text())["made"]
        told(browser, called)
        asked_anew = wait_for(browser, lambda b: b.find_elements(By.ID, "names-see") or [row["state"] for row in b.execute_script(rows)] == ["open"], 15)
        if browser.find_elements(By.ID, "names-see"):
            press(browser, "names-see")
        got = browser.execute_script(rows)
        check("a name set aside, then the voices told again: the answer goes with the voices it was given on, the name is proposed anew", asked_anew
              and [row["state"] for row in aside] == ["dropped"] and [(row["voice"], row["state"]) for row in got] == [("Voice 2", "open")], [aside, got])
        held = names(called)
        refused = browser.execute_async_script("const [name, told, done] = arguments; window.__TAURI__.core.invoke('name_given',"
            " {name, told, start: 3.0, who: 'Camille'}).then(() => done('given'), (why) => done(JSON.stringify(why)))", called, stale)
        check("an answer given to the voices as they were before is refused, says so, and names nobody", "voices have changed" in refused and names(called) == held,
              [refused, names(called)])
        # The same from the page: its row was read before the voices were told again.
        voices = meetings / called / "voices.json"
        as_told = voices.read_text()
        voices.write_text(json.dumps({**json.loads(as_told), "made": stale}))
        press(browser, "name-is-2")
        banner = "const p = document.getElementById('page-said'); return p && !p.hidden ? p.textContent.trim() : null"
        says = wait_for(browser, lambda b: "voices have changed" in (b.execute_script(banner) or ""), 5)
        check("a name given on the page to voices told again since: the page says why it is refused, and nobody is named", says and names(called) == held,
              [browser.execute_script(banner), names(called)])
        voices.write_text(as_told)
        browser.execute_script("refresh()")
        wait_for(browser, lambda b: [row["state"] for row in b.execute_script(rows)] == ["open"], 10)
        press(browser, "name-is-2")
        wait_for(browser, lambda b: [row["state"] for row in b.execute_script(rows)] == ["named"], 10)
        # The row and the lines are drawn apart: the lines may say the name one drawing after the row.
        named = wait_for(browser, lambda b: b.execute_script(whos) == ["You", "Hugues", "You", "Camille", "Hugues"], 10)
        check("accepted, the name is on its line", named, browser.execute_script(whos))
        seen(browser, "one name accepted, English dark", "d255-named-en-dark", "dark")
        page(browser, nobody)
        told(browser, nobody)
        check("nobody named: said, with what to do", wait_for(browser, lambda b: b.execute_script(line)
              == "No name is said clearly. Name a voice from one of its lines, in the transcript.", 15), browser.execute_script(line))
        seen(browser, "no name said, English dark", "d255-nobody-en-dark", "dark")
        # The question's place is taken: the number of voices is still the person's to change, from the transcript's card (D254).
        before_it = len(runs())
        browser.execute_script("document.getElementById('voices-redo')?.focus()")
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script(focused) == "redo-voices-2", 5)
        press(browser, "redo-voices-3")
        press(browser, "redo-voices-do")
        more = wait_for(browser, lambda b: b.execute_script(whos) == ["You", "Voice 1", "You", "Voice 2", "Voice 3"], 15)
        check("nobody named, « Tell the voices apart again » still changes their number, and their names are looked for again", more
              and json.loads((meetings / nobody / "voices.json").read_text())["hint"] == 3 and until(lambda: len(runs()) == before_it + 1, 15)
              and wait_for(browser, lambda b: (b.execute_script(line) or "").startswith("No name is said clearly."), 15),
              [browser.execute_script(whos), runs(), browser.execute_script(line)])
        page(browser, fails)
        told(browser, fails)
        failed = wait_for(browser, lambda b: b.execute_script(line) == "The search for names didn’t finish.", 15)
        check("a search that failed is said, with « Try again »", failed and len(browser.find_elements(By.ID, "names-again")) == 1, browser.execute_script(line))
        seen(browser, "the search failed, English dark", "d255-failed-en-dark", "dark")
        # Its model gone from this computer: nothing can look for them, and nothing is said of them.
        model = data / "kitokey" / "models" / LLM_MODEL
        model.rename(model.with_suffix(".away"))
        page(browser, fails)
        got = [browser.execute_script("return document.querySelector('#voices-asked.names-card') !== null"), browser.execute_script(line)]
        check("no model on this computer to look for them: the page says nothing of names", got[0] is False and "names" not in (got[1] or ""), got)
        model.with_suffix(".away").rename(model)
        page(browser, fails)
        wait_for(browser, lambda b: b.find_elements(By.ID, "names-again"), 5)
        ANSWERS.write_text(json.dumps({**json.loads(ANSWERS.read_text()), fails: found}))
        browser.execute_script("document.getElementById('names-again')?.focus()")
        keys(browser, Keys.ENTER)
        check("pressed, it is searched again and found", wait_for(browser, lambda b: b.execute_script(line) in
              ("2 names heard in the meeting.", "Who was talking to you?"), 15), [browser.execute_script(line), runs()])
        check("no name was ever asked of the service that writes the minutes, nor of a meeting told before", asked == ["/write"]
              and all(run[1].startswith("http://127.0.0.1:") and run[0] != before for run in runs()), [asked, runs()])
    online.shutdown()
