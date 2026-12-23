"""The window's e2e: a model that left the signed list serves until its replacement is here (D241)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import json
import os
import re
import threading
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, shot_themed, themed
from e2e.page import press
from e2e.report import check
from e2e.standins import LLM_MODEL, WORK, own_engine
from e2e.voices_files import TELLER
from e2e.window import Window, playable, session, wait_for

# The minutes model and the voices' two files of an earlier list: no list of today's names them.
LEFT_MODEL, LEFT_VOICES = "Earlier-4B-Q4_K_M.gguf", ("earlier-seg.onnx", "earlier-emb.onnx")


def models_left(now: dt.datetime) -> None:
    """EJ. D241, criteria 4 and 5: a minutes model and the voices' files are on disk, the list names others. The minutes
    are written and the voices told with those on disk, as their entry said, nothing waited for nor fetched. Settings'
    blocks say once each that a newer engine is available, its size and D222's control beside it, and show what left the
    list, with its size and its deletion. Downloaded from the keyboard, the newer one writes the next minutes; the
    earlier ones are then deleted from the keyboard. Cancelled midway, the newer one is still offered once another writer is
    chosen on this computer. Axe in French light and English dark."""
    print("EJ. a model that left the list serves until its replacement is here; said, downloaded, then deleted (D241)")
    bodies = {LLM_MODEL: os.urandom(120_000), "newer-seg.onnx": os.urandom(90_000), "newer-emb.onnx": os.urandom(240_000)}
    asked: list[str] = []
    pace = {"seconds": 0.0}

    class Host(http.server.BaseHTTPRequestHandler):
        def log_message(self, *_) -> None:
            pass

        def do_GET(self) -> None:
            asked.append(self.path.lstrip("/"))
            body = bodies[asked[-1]]
            self.send_response(200)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            # In ten parts: long enough, when a scenario says so, for the download to be cancelled midway.
            for at in range(0, len(body), len(body) // 10):
                time.sleep(pace["seconds"])
                try:
                    self.wfile.write(body[at:at + len(body) // 10])
                except (BrokenPipeError, ConnectionResetError):
                    return

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Host)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    named = {name: f"http://127.0.0.1:{server.server_address[1]}/{name} {len(body)} {hashlib.sha256(body).hexdigest()}" for name, body in bodies.items()}
    meetings, data = WORK / "models-left", WORK / "data-models-left"
    first, second = meetings / "2026-12-01_10-00", meetings / "2026-12-01_11-00"
    for folder in (first, second):
        session(folder, now - dt.timedelta(hours=2), 1, {}, form="v3")
        playable(folder)
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":1.0,"text":"On commence."}\n'
            '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":1.5,"end":2.5,"text":"Les tests passent."}\n'
            '{"type":"complete","duration":3.0,"made":"2026-12-01T10:30:00+01:00"}\n')
    (first / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 3}) + "\n")
    env = own_engine(data, here=False)
    models = data / "kitokey" / "models"
    (models / LEFT_MODEL).write_bytes(b"\0" * 200_000)
    for file in LEFT_VOICES:
        (models / file).write_bytes(b"\0" * 50_000)
    sha = "0" * 64
    entry = lambda file, **more: {"address": f"https://huggingface.co/earlier/models/resolve/main/{file}", "bytes": 200_000, "sha256": sha, **more}
    (data / "kitokey" / "models.known").write_text(json.dumps({
        "llm": [entry(LEFT_MODEL, memory=8_000_000_000, speed="fast", quality="good", good="recommended", name="Le modèle d’avant", reasoning=False, sampling={"temperature": 0.6})],
        "voices": [{"segmentation": entry(LEFT_VOICES[0]), "embedding": entry(LEFT_VOICES[1]), "threshold": 0.7, "hint": "exact"}]}))
    # The two programs stood in, their arguments kept beside them.
    engine_args, teller_args = WORK / "models-left-engine-args", WORK / "models-left-teller-args"
    engine, teller = WORK / "models-left-engine", WORK / "models-left-teller"
    engine.write_text(f"#!/bin/sh\nprintf '%s\\n' \"$*\" > '{engine_args}'\nexec '{env['KITOKEY_LLM']}' \"$@\"\n")
    teller.write_text(f"#!/bin/sh\nprintf '%s\\n' \"$*\" > '{teller_args}'\nexec '{TELLER}' \"$@\"\n")
    for program in (engine, teller):
        program.chmod(0o755)
    writing = WORK / "summary-args"
    read = lambda path: path.read_text() if path.exists() else ""
    rows = ("return [...document.querySelectorAll(`#${arguments[0]} > .row`)].filter((r) => r.checkVisibility()).map((r) => ({id: r.id,"
            " name: r.querySelector('.name').textContent, says: r.querySelector('.said .says').textContent,"
            " size: r.querySelector('.fetch-size')?.textContent ?? '', chip: r.querySelector('.state .chip')?.textContent.trim() ?? null,"
            " buttons: [...r.querySelectorAll('button')].map((b) => b.id)}))")
    voices = ("const f = document.getElementById('voices-fetch'); return {says: document.getElementById('voices-fetch-said')?.textContent ?? '',"
              " offered: f?.tagName ?? null, size: document.getElementById('voices-fetch-from')?.textContent ?? '',"
              " state: document.querySelector('#engine-cards-voices .engine-card')?.dataset.state}")
    at = "const a = document.activeElement; return !a || a === document.body ? 'body' : a.id || a.dataset.role || a.tagName.toLowerCase()"
    dialog = "return document.getElementById('ask-title')?.closest('dialog')?.querySelector('p').textContent ?? ''"
    plain = lambda text: re.sub(r"\s", " ", text)

    def started(language: str, more: str = "") -> Window:
        window = Window(meetings, language, 'reminder = false\nafter = "nothing"\n' + more)
        window.env.update(env, KITOKEY_LLM=str(engine), KITOKEY_VOICES=str(teller), KITOKEY_LLM_PUBLISHED=named[LLM_MODEL],
                          KITOKEY_VOICES_PUBLISHED=f"{named['newer-seg.onnx']};{named['newer-emb.onnx']}")
        return window

    def engines(browser) -> None:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.execute_script(rows, "minutes-offered") and b.execute_script(rows, "voices-left"), 10)

    def entered(browser, control: str) -> bool:
        """Enter on the control, focused as Tab leaves it."""
        focused = "const c = document.getElementById(arguments[0]); c?.focus(); return !!c && document.activeElement === c"
        ready = wait_for(browser, lambda b: b.execute_script(focused, control), 10)
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        return bool(ready)

    def written(browser, meeting) -> bool:
        writing.unlink(missing_ok=True)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
        press(browser, "make-minutes")
        return bool(wait_for(browser, lambda b: (meeting / "minutes.md").is_file(), 20))

    def deleted(browser, file: str) -> tuple[str, str, str]:
        """Its deletion asked and confirmed from the keyboard: the dialog's words, where its focus was, then the page's."""
        entered(browser, f"delete-{file}")
        wait_for(browser, lambda b: b.execute_script(dialog), 5)
        said = browser.execute_script(dialog)
        held = browser.execute_script(at)
        ActionChains(browser).send_keys(Keys.TAB).send_keys(Keys.ENTER).perform()
        wait_for(browser, lambda b: not (models / file).exists() and not b.execute_script("return document.getElementById(arguments[0])", f"row-{file}"), 10)
        time.sleep(0.5)
        return plain(said), held, browser.execute_script(at)

    with started("fr_FR.UTF-8") as browser:
        told = wait_for(browser, lambda b: "told" in json.loads((first / "voices.json").read_text()), 20)
        given = read(teller_args)
        check("the voices' files that left the list tell a meeting's voices, with their own threshold (D241 c4)",
              told and all(str(models / file) in given for file in LEFT_VOICES) and "--threshold 0.7" in given, given)
        made = written(browser, first)
        given = read(engine_args)
        check("the minutes written with the model that left the list, started as its entry said, nothing waited for (D241 c4)",
              made and LEFT_MODEL in read(writing) and LEFT_MODEL in given and "--reasoning off --temp 0.6" in given, [made, read(writing), given])
        check("nothing fetched, and the sidebar and the meeting's page offer no download (D241 c4)",
              asked == [] and not browser.execute_script("return ['engines-arriving', 'llm-fetch', 'voices-fetch'].some((id) => document.getElementById(id)?.checkVisibility())"), asked)
        counted = browser.execute_script("return window.__TAURI__.core.invoke('makings').then((read) => read.first_bytes)")
        speech = json.loads((Path(__file__).resolve().parents[2] / "registry/models.json").read_text())["whisper"][0]["bytes"]
        check("the first screen's download counts the speech model alone, neither the newer engine nor the newer voices' files (D241 c4)", counted == speech, [counted, speech])

        engines(browser)
        got = browser.execute_script(rows, "minutes-offered")
        newer, left = got if len(got) == 2 else ({}, {})
        check("the minutes' block says once that a newer engine is available, its size and its download beside it (D241 c5)",
              newer.get("says") == "Un moteur plus récent est disponible" and plain(newer["size"]) == "120 ko" and newer["buttons"] == ["offered-llm"]
              and sum(row["says"] == newer["says"] for row in got) == 1, got)
        check("the model that left the list: the name its entry gives, its size, in use, its deletion (D241 c5)",
              left.get("id") == f"row-{LEFT_MODEL}" and left["name"] == "Le modèle d’avant" and left["says"] == "N’est plus proposé" and plain(left["size"]) == "200 ko"
              and left["chip"] == "Utilisé" and left["buttons"] == [f"delete-{LEFT_MODEL}"], got)
        got, gone = browser.execute_script(voices), browser.execute_script(rows, "voices-left")
        check("the voices' block: ready, a newer engine said once with its size and its download; the earlier files one row, both their sizes (D241 c5)",
              got["state"] == "ready" and got["says"] == "Un moteur plus récent est disponible" and got["offered"] == "BUTTON" and plain(got["size"]) == "330 ko"
              and [(row["id"], plain(row["size"]), row["chip"]) for row in gone] == [(f"row-{LEFT_VOICES[0]}", "100 ko", "Utilisé")], [got, gone])
        found = axe_violations(browser)
        check("axe: newer engines and those that left, French light, WCAG 2.2 A and AA, no violation (D241 c5)", found == [], found)
        # The toast of the minutes just written gone, and the page at rest: the minutes' block is what is looked at.
        wait_for(browser, lambda b: not b.execute_script("return !!document.getElementById('toast')?.checkVisibility()"), 15)
        browser.execute_script("document.getElementById('minutes-offered').scrollIntoView({block: 'center'})")
        shot_themed(browser, "ej-left-fr-light", "light")

        # The model in use: its deletion says what needs it and that it does not come back; « Annuler » keeps it.
        entered(browser, f"delete-{LEFT_MODEL}")
        wait_for(browser, lambda b: b.execute_script(dialog), 5)
        said = plain(browser.execute_script(dialog))
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        wait_for(browser, lambda b: not b.execute_script(dialog), 5)
        check("its deletion asked: it does not come back, summaries need it; « Annuler » first, the file kept, the focus back (D222, D241 c5)",
              said == "Cela libère 200 ko. Vous ne pourrez plus le télécharger. Les comptes rendus écrits sur cet ordinateur en ont besoin."
              and (models / LEFT_MODEL).is_file() and browser.execute_script(at) == f"delete-{LEFT_MODEL}", [said, browser.execute_script(at)])

        # The newer minutes model, downloaded from the keyboard.
        entered(browser, "offered-llm")
        came = wait_for(browser, lambda b: (models / LLM_MODEL).is_file() and len(b.execute_script(rows, "minutes-offered")) == 1, 15)
        time.sleep(0.5)
        got = browser.execute_script(rows, "minutes-offered")
        check("the newer engine downloaded on its button alone: no more said, the earlier one no more in use, the focus on the page (D241 c5)",
              came and asked == [LLM_MODEL] and [(row["id"], row["chip"]) for row in got] == [(f"row-{LEFT_MODEL}", None)] and browser.execute_script(at) != "body",
              [asked, got, browser.execute_script(at)])
        made = written(browser, second)
        check("the next minutes are written with the newer one (D241 c4)", made and LLM_MODEL in read(writing) and LLM_MODEL in read(engine_args), [read(writing), read(engine_args)])
        engines(browser)
        said, held, focus = deleted(browser, LEFT_MODEL)
        check("the earlier one deleted from the keyboard: what it frees, « Annuler » focused first, its file and its row gone, the focus on the page (D222, D241 c5)",
              said == "Cela libère 200 ko. Vous ne pourrez plus le télécharger." and held == "cancel" and not (models / LEFT_MODEL).exists()
              and browser.execute_script(rows, "minutes-offered") == [] and focus != "body", [said, held, focus])

    # A service tells the voices (D239), another writes: no newer engine said beside it, the earlier files here and in use by no one.
    # The newer one aside: here, it would hide that the earlier is the one in use, and the download offered beside a service.
    (models / LLM_MODEL).rename(models.parent / "aside")
    (models / LEFT_MODEL).write_bytes(b"\0" * 200_000)
    with started("en_US.UTF-8", 'voices_provider = "https://voices.example/v1"\nvoices_model = "m-diarize"\nvoices_agreed = "voices.example"\n'
                 'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n') as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.execute_script(rows, "voices-left"), 10)
        got, gone = browser.execute_script(voices), browser.execute_script(rows, "voices-left")
        check("the voices told by a service: no newer engine said, the earlier files shown, not in use, still deletable (D241 c5, D239)",
              got["says"] == "" and got["offered"] is None and [(row["says"], row["chip"], len(row["buttons"])) for row in gone] == [("No longer offered", None, 1)], [got, gone])
        got = browser.execute_script(rows, "minutes-offered")
        focus = deleted(browser, LEFT_MODEL)[2] if got else "body"
        check("the minutes written by a service: the earlier engine shown alone, not in use, deleted, the focus on the page (D241 c5)",
              [(row["id"], row["chip"]) for row in got] == [(f"row-{LEFT_MODEL}", None)] and not (models / LEFT_MODEL).exists() and focus != "body", [got, focus])

    (models.parent / "aside").rename(models / LLM_MODEL)
    # In English, the voices' own: the newer files downloaded, then the earlier two deleted as one.
    with started("en_US.UTF-8") as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.execute_script(rows, "voices-left") and b.execute_script(voices)["offered"], 10)
        got, gone = browser.execute_script(voices), browser.execute_script(rows, "voices-left")
        check("the same in English (D241 c5)", got["says"] == "A newer engine is available" and [(row["says"], row["chip"]) for row in gone] == [("No longer offered", "In use")], [got, gone])
        browser.execute_script("document.getElementById('voices-left').scrollIntoView({block: 'center'})")
        shot_themed(browser, "ej-left-en-dark", "dark")
        with themed(browser, "dark"):
            found = axe_violations(browser)
        check("axe: the same, English dark, no violation (D241 c5)", found == [], found)
        entered(browser, "voices-fetch")
        came = wait_for(browser, lambda b: b.execute_script(voices)["offered"] is None and [row["chip"] for row in b.execute_script(rows, "voices-left")] == [None], 15)
        got = browser.execute_script(voices)
        check("the newer voices' files downloaded on their button: no more said, the earlier ones no more in use (D241 c5)",
              came and asked[1:] == ["newer-seg.onnx", "newer-emb.onnx"] and got["says"] == "" and got["state"] == "ready", [asked, got, browser.execute_script(rows, "voices-left")])
        said, held, focus = deleted(browser, LEFT_VOICES[0])
        check("the earlier voices' two files deleted as one, the newer kept, the focus on the page (D222, D241 c5)",
              said == "It frees 100 kB. You won’t be able to download it again." and held == "cancel" and focus != "body"
              and sorted(one.name for one in models.glob("*.onnx")) == ["newer-emb.onnx", "newer-seg.onnx"], [said, held, focus, sorted(one.name for one in models.iterdir())])

    # The newer one cancelled midway while a service writes, then this computer chosen: the earlier one writes, and
    # « Reprendre » still brings the newer (#1828's rule, D241).
    (models / LLM_MODEL).unlink(missing_ok=True)
    (models / LEFT_MODEL).write_bytes(b"\0" * 200_000)
    with started("fr_FR.UTF-8") as browser:
        save = ("const done = arguments[2]; window.__TAURI__.core.invoke(arguments[0], arguments[1])"
                ".then(() => done('saved'), (why) => done(JSON.stringify(why)))")
        away = browser.execute_async_script(save, "minutes_saved", {"provider": "http://127.0.0.1:9/v1", "model": "mistral", "key": None})
        pace["seconds"] = 0.5
        browser.execute_script("window.__TAURI__.core.invoke('llm_fetch', {file: arguments[0]})", LLM_MODEL)
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
        press(browser, "engines-cancel")
        resume = bool(wait_for(browser, lambda b: b.find_elements(By.ID, "engines-resume"), 10))
        back = browser.execute_async_script(save, "settings_saved", {"change": {"here": "write"}})
        stays = browser.execute_script("return readMakings().then(() => !!document.getElementById('engines-resume'))")
        pace["seconds"] = 0.0
        if stays:
            press(browser, "engines-resume")
        came = wait_for(browser, lambda _: (models / LLM_MODEL).is_file(), 10)
        check("the newer engine cancelled midway, then this computer chosen, where the earlier one writes: « Reprendre » stays, and brings the newer (D241, #1828)",
              away == back == "saved" and resume and stays and came, [away, resume, back, stays, came])
    server.shutdown()
