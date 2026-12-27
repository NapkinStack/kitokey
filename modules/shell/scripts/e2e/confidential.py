"""The window's e2e: confidential (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import re
import threading
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, axe_violations, contrast, shot_themed
from e2e.page import BAR_H, BAR_W, face_plain, press
from e2e.report import check
from e2e.standins import BY_OWN_ENGINE, LLM_MARKER, LLM_MODEL, WORK, own_engine
from e2e.window import Window, read, session, stop_from_small, tray_click, tray_labels, wait_for


def confidential_every_way(now: dt.datetime) -> None:
    """AI. A meeting said confidential (D60), its transcript made again every way the criterion names
    — from the tray, by Réessayer, by « Refaire avec ce contexte » — and its minutes from the tray:
    Whisper and Kitokey's own engine here, nothing asked of the services the settings name."""
    print("AI. a confidential meeting made again from the tray, by Réessayer, by Refaire avec ce contexte: here alone (D60)")
    counted = {"hear": 0, "write": 0}

    class Service(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"

        def do_POST(self):
            counted[self.path.strip("/")] += 1
            self.rfile.read(int(self.headers.get("content-length") or 0))
            self.send_response(200)
            self.send_header("content-length", "0")
            self.end_headers()

        def log_message(self, *_):
            pass

    servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)]
    for server in servers:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    standin = f"http://127.0.0.1:{servers[0].server_port}"
    model = WORK / "every-way-model.bin"
    model.write_bytes(b"\0" * 16)
    named = (f'reminder = false\nmodel = "{model}"\n'
             'engine = "service"\ntranscription_provider = "https://hears.example/v1"\ntranscription_model = "whisper-1"\n'
             'transcription_agreed = "hears.example"\nminutes_provider = "https://writes.example/v1"\nminutes_model = "gpt-4.1-mini"\n'
             'minutes_agreed = "writes.example"\n')
    meetings = WORK / "every-way"
    meeting = meetings / "2026-10-28_15-00"
    session(meeting, now - dt.timedelta(hours=3), 1, {"local.wav": 1000})
    (meeting / "confidential").write_bytes(b"")
    (meeting / "context.txt").write_text("Budget.")
    hearing, writing = WORK / "hearing-args", WORK / "summary-args"
    heard_here = lambda: hearing.exists() and "--provider" not in hearing.read_text()

    def header() -> dict:
        try:
            return json.loads((meeting / "transcript.jsonl").read_text().splitlines()[0])
        except (FileNotFoundError, IndexError, ValueError):
            return {}

    window = Window(meetings, "fr_FR.UTF-8", named)
    window.env.update(STANDIN=standin, **own_engine(WORK / "data-every-way"))
    try:
        with window as browser:
            wait_for(browser, lambda b: tray_labels() != [], 10)
            # From the tray: the last recording's transcript, the engine named a service.
            hearing.unlink(missing_ok=True)
            clicked = tray_click("Transcrire le dernier enregistrement")
            made = wait_for(browser, lambda b: hearing.exists() and header().get("engine") == "whisper.cpp", 15)
            check("from the tray: Whisper hears it here, the service named in the settings asked nothing",
                  clicked and made and heard_here() and counted["hear"] == 0, (hearing.read_text() if hearing.exists() else "", counted))
            # By Réessayer: a making that failed, asked again — once the tray's is over: one being
            # made is refused, as the page's button would be.
            wait_for(browser, lambda b: b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.transcripts_waiting.length === 0)"), 15)
            (WORK / "fail-hearing").touch()
            hearing.unlink(missing_ok=True)
            browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", meeting.name)
            failed = wait_for(browser, lambda b: hearing.exists() and b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.transcripts_waiting.length === 0)"), 15)
            (WORK / "fail-hearing").unlink()
            hearing.unlink(missing_ok=True)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_again', {name: arguments[0]})", meeting.name)
            again = wait_for(browser, lambda b: hearing.exists(), 15)
            check("by Réessayer: here again, nothing asked of the service", failed and again and heard_here() and counted["hear"] == 0,
                  (hearing.read_text() if hearing.exists() else "", counted))
            # From the tray: the last recording's minutes.
            wait_for(browser, lambda b: b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.minutes === null && m.minutes_waiting.length === 0)"), 15)
            writing.unlink(missing_ok=True)
            clicked = tray_click("Rédiger le compte rendu du dernier enregistrement")
            written = wait_for(browser, lambda b: writing.exists(), 15)
            check("its minutes from the tray: Kitokey's own engine here, no agreement asked, nothing sent (D219)",
                  clicked and written and BY_OWN_ENGINE.search(writing.read_text()) and counted == {"hear": 0, "write": 0}
                  and not browser.execute_script("return location.hash").startswith("#/agree"), (writing.read_text() if writing.exists() else "", counted))
            # By « Refaire avec ce contexte »: the transcript and the minutes, here.
            wait_for(browser, lambda b: b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null && m.minutes_waiting.length === 0)"), 15)
            hearing.unlink(missing_ok=True)
            writing.unlink(missing_ok=True)
            browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", meeting.name)
            redone = wait_for(browser, lambda b: hearing.exists() and writing.exists(), 20)
            check("by Refaire avec ce contexte: Whisper and Kitokey's own engine here, nothing asked of either service (D219)",
                  redone and heard_here() and BY_OWN_ENGINE.search(writing.read_text()) is not None and counted == {"hear": 0, "write": 0},
                  (hearing.read_text() if hearing.exists() else "", writing.read_text() if writing.exists() else "", counted))
    finally:
        for server in servers:
            server.shutdown()


def confidential_sent(now: dt.datetime) -> None:
    """CN. D119, PDR-0007 §4 as amended on 2026-11-24: a confidential meeting's page offers « Envoyer… » too, and each
    send asks once more, in one sentence, that the meeting is confidential and its summary will leave this computer
    for that destination, with « Envoyer » and « Annuler ». « Annuler » sends nothing; « Envoyer » starts kitokey-send
    with `confirmed_confidential: true` on its input (posting/v1, D118); the question comes back at every send, never
    remembered; the switch still says where the summary went. A meeting that is not confidential is sent as before,
    no such field on its input. By keyboard alone, in French; the sentence in English too. Addresses are made up."""
    print("CN. a confidential meeting's summary sent only once the user confirms, asked again every time (D119)")
    calls = WORK / "send-calls.jsonl"
    secret = "made-up-secret-c119"
    offered = "return !!document.getElementById('send-open')"
    asked = "return document.getElementById('send-confidential')?.textContent ?? null"
    said_now = "return document.getElementById('send-said')?.textContent ?? ''"
    made = lambda: [json.loads(line) for line in calls.read_text().splitlines()] if calls.exists() else []
    for language, short in (("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")):
        meetings = WORK / f"sending-confidential-{short}"
        secret_one, open_one = meetings / "2026-11-21_09-00", meetings / "2026-11-21_10-00"
        for folder in (secret_one, open_one):
            session(folder, now - dt.timedelta(days=2), 30, {"local.wav": 1000})
            (folder / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
            (folder / "minutes.md").write_text(
                "---\ncontract: minutes/v1\nmade: 2026-11-21T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
                "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
        (secret_one / "confidential").write_text("")
        with Window(meetings, language, 'after = "nothing"\n') as browser:
            def page(folder):
                browser.execute_script("location.hash = '#/'")
                browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
                return wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed()
                                and b.execute_script("return !!document.querySelector('.card.minutes')"), 10)
            browser.execute_script("location.hash = '#/settings/sharing'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "destination-open"), 10)
            press(browser, "destination-open")
            browser.execute_script("document.getElementById('destination-kind-discord').click()")
            for field, value in (("destination-name", "#équipe"), ("destination-address", f"https://discord.example/api/webhooks/1/{secret}")):
                element = browser.find_element(By.ID, field)
                element.clear()
                element.send_keys(value)
            press(browser, "destination-add")
            wait_for(browser, lambda b: b.execute_script("return document.querySelectorAll('#destinations li').length") == 1, 10)
            calls.unlink(missing_ok=True)
            page(secret_one)
            shown = wait_for(browser, lambda b: b.execute_script(offered), 10)
            check(f"{short}: a confidential meeting with a summary offers « Envoyer… » (D119)", shown, browser.execute_script(offered))
            # One destination: « Envoyer… » says where in its name and tooltip (#1239), its panel as before.
            where = {"fr": "Envoyer à «\xa0#équipe\xa0»…", "en": "Send to “#équipe”…"}[short]
            named_send = browser.execute_script("const tip = (e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/[ \\t\\n\\r]+/g, ' ').trim() : null; }; const b = document.getElementById('send-open'); return b ? [b.getAttribute('aria-label'), tip(b), b.hasAttribute('title')] : null")
            check(f"{short}: one destination, « Envoyer… » names it: « {where} » (#1239)", named_send == [where, where, False], named_send)

            def choose():
                # By keyboard alone: « Envoyer… » reached and pressed by Enter, the destination by Enter. Absent, it
                # says so: the rows below fail, never raise.
                if not browser.execute_script(offered):
                    return ""
                browser.execute_script("document.getElementById('send-open').focus()")
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                wait_for(browser, lambda b: b.execute_script("return document.activeElement?.classList.contains('send-to')"), 5)
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                return wait_for(browser, lambda b: b.execute_script(asked), 5) and browser.execute_script(asked)

            question = choose() or ""
            if short == "en":
                check("en: the question, in one sentence: the meeting is confidential, its summary will leave this computer for “#équipe”",
                      question == "This meeting is confidential: its summary will leave this computer for “#équipe”.", question)
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                wait_for(browser, lambda b: not b.find_elements(By.ID, "send-panel"), 5)
                check("en: Escape closes it, nothing sent", not calls.exists(), made())
                continue
            check("fr: asked in one sentence: the meeting is confidential, its summary will leave this computer for « #équipe »",
                  question.replace("\xa0", " ").replace(" ", " ") == "Cette réunion est confidentielle : son compte rendu va quitter cet ordinateur pour « #équipe ».", question)
            choices = browser.execute_script("const c = document.getElementById('send-confirm'), n = document.getElementById('send-cancel');"
                                             " return [c?.textContent, n?.textContent, document.activeElement?.id, c?.getAttribute('aria-describedby') ?? '']")
            check("fr: « Envoyer » and « Annuler »; the focus on « Annuler », the choice that sends nothing; « Envoyer » described by the question",
                  choices[:3] == ["Envoyer", "Annuler", "send-cancel"] and "send-confidential" in choices[3].split(), choices)
            # The question drawn, wide and at 420 px, light and dark, for the eye (the sheet's T5).
            size = browser.get_window_size()
            for width in (1100, 420):
                browser.set_window_size(width, 800)
                time.sleep(0.4)
                browser.execute_script("document.getElementById('send-confidential')?.scrollIntoView({block: 'center'})")
                for theme in ("light", "dark"):
                    shot_themed(browser, f"cn-asked-{width}-{theme}", theme)
            browser.set_window_size(size["width"], size["height"])
            time.sleep(0.4)
            browser.execute_script("document.getElementById('send-cancel')?.focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            closed = wait_for(browser, lambda b: not b.find_elements(By.ID, "send-panel"), 5)
            time.sleep(1)
            check("fr: « Annuler » by Enter: nothing sent, kitokey-send never started, the focus back on « Envoyer… »",
                  closed and not calls.exists() and browser.execute_script("return document.activeElement.id") == "send-open",
                  [made(), browser.execute_script("return document.activeElement.id")])
            for round_ in (1, 2):
                again = choose()
                check(f"fr: send {round_}: the question asked again, never remembered", bool(again), again)
                # « Envoyer » is before « Annuler »: Shift+Tab, then Enter.
                ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
                on = browser.execute_script("return document.activeElement.id")
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                wait_for(browser, lambda b: b.execute_script(said_now) and not b.execute_script(said_now).endswith("…"), 15)
                said = browser.execute_script(said_now).replace("\xa0", " ")
                got = made()
                check(f"fr: send {round_}: confirmed, kitokey-send started once more, `confirmed_confidential: true` on its input, the address there alone",
                      on == "send-confirm" and len(got) == round_ and json.loads(got[-1]["input"]).get("confirmed_confidential") is True
                      and all(secret not in arg for arg in got[-1]["args"]) and said.startswith("Envoyé à « #équipe »"), [on, got[-1:] and got[-1]["input"].replace(secret, "…"), said])
            left = wait_for(browser, lambda b: "#équipe" in (b.execute_script("return document.getElementById('confidential-left-tip')?.textContent ?? ''")), 10)
            check("fr: the switch says where its summary went (PDR-0007 §4)", left,
                  browser.execute_script("return document.getElementById('confidential-left-tip')?.textContent ?? null"))
            # Not confidential: sent as before — no question, no such field on the input.
            page(open_one)
            wait_for(browser, lambda b: b.execute_script(offered), 10)
            press(browser, "send-open")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#send-panel button.send-to"), 5)
            browser.execute_script("document.querySelector('#send-panel button.send-to').click()")
            wait_for(browser, lambda b: b.execute_script(said_now) and not b.execute_script(said_now).endswith("…"), 15)
            got = made()
            check("fr: a meeting not confidential: no question, sent at once, no `confirmed_confidential` on its input (D119, criterion 2)",
                  browser.execute_script(asked) is None and len(got) == 3 and "confirmed_confidential" not in json.loads(got[-1]["input"]),
                  [browser.execute_script(asked), got[-1:] and got[-1]["input"].replace(secret, "…")])


def confidential_locked(now: dt.datetime) -> None:
    """CP. #1204, D125: while it records, the bar's row holds one lock, a toggle button — pressed, the meeting is
    confidential, its file written; named for a screen reader and in its tooltip, at 3:1 at least pressed; never at
    rest. No switch under « Plus d’options » any more, no second lock beside it."""
    print("CP. recording: one lock in the bar's row, a toggle button (aria-pressed) saying the meeting confidential, named, 3:1 at least pressed, "
          "in both themes and languages; no switch in the options; gone at rest (#1204, D125)")
    lock = ("const l = document.getElementById('small-lock'); if (!l) return null; const r = l.getBoundingClientRect();"
            " const ground = (e) => { while (e) { const c = getComputedStyle(e).backgroundColor; if (c && !c.endsWith(', 0)') && c !== 'transparent') return c; e = e.parentElement; } return 'rgb(255, 255, 255)'; };"
            " return {shown: l.getClientRects().length > 0, tag: l.tagName, type: l.type, pressed: l.getAttribute('aria-pressed'), label: l.getAttribute('aria-label'), title: l.title,"
            " drawn: !!l.querySelector('svg'), colour: getComputedStyle(l).color, ground: ground(l),"
            " inside: r.left >= 0 && r.right <= innerWidth + 0.5 && r.top >= 0 && r.bottom <= innerHeight + 0.5, size: [Math.round(r.width), Math.round(r.height)],"
            " row: l.closest('.bar-row') !== null, others: ['small-confidential', 'small-locked'].filter((id) => document.getElementById(id) !== null)}")
    rgb = lambda text: [float(n) for n in re.findall(r"[\d.]+", text)[:3]]
    for language, named in (("fr_FR.UTF-8", "Réunion confidentielle"), ("en_US.UTF-8", "Confidential meeting")):
        short = language[:2]
        for theme in ("light", "dark"):
            taping = WORK / f"locked-{short}-{theme}"
            taping.mkdir()
            window = Window(taping, language, 'after = "nothing"\nreminder = false\n', small=True)
            if theme == "dark":
                window.env.update(GTK_THEME="Adwaita:dark")
            with window as browser:
                check(f"{short}, {theme}: at rest, no lock", not (browser.execute_script(lock) or {}).get("shown"), browser.execute_script(lock))
                shot_themed(browser, f"cp-rest-{short}-{theme}", theme)
                found = axe_violations(browser)
                check(f"{short}, {theme}: the bar at rest, axe's WCAG 2.2 A and AA rules: no violation (D125)", found == [], found)
                browser.find_element(By.ID, "small-record").click()
                wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
                # Half a second after the start: a press within it is the same one (D68), and ■ below would be lost.
                time.sleep(0.6)
                ringed = browser.execute_script("const a = document.activeElement, s = getComputedStyle(a); return [a.id, s.outlineStyle, s.outlineWidth]")
                check(f"{short}, {theme}: started by the pointer, ■ focused and not ringed (D125)", ringed[0] == "small-stop" and (ringed[1] == "none" or ringed[2] == "0px"), ringed)
                made = wait_for(browser, lambda b: list(taping.glob("*/session.json")), 5)
                folder = next(taping.glob("*/session.json")).parent if made else taping
                got = browser.execute_script(lock) or {}
                check(f"{short}, {theme}: recording, one lock in the row, a button not pressed, named « {named} » for a screen reader and in its tooltip; no switch, no second lock",
                      got.get("shown") and got["tag"] == "BUTTON" and got["type"] == "button" and got["pressed"] == "false" and got["label"] == named
                      and got["title"] == named and got["drawn"] and got["inside"] and got["row"] and got["others"] == [], got)
                shot_themed(browser, f"cp-unpressed-{short}-{theme}", theme)
                found = axe_violations(browser)
                check(f"{short}, {theme}: the bar recording, axe's WCAG 2.2 A and AA rules: no violation (D125)", found == [], found)
                browser.execute_script("document.getElementById('small-lock').click()")
                pressed = wait_for(browser, lambda b: b.execute_script(lock)["pressed"] == "true" and (folder / "confidential").exists(), 3)
                got = browser.execute_script(lock)
                ratio = contrast(rgb(got["colour"]), rgb(got["ground"]))
                check(f"{short}, {theme}: pressed, the meeting confidential — its file written —, its name unchanged", pressed and got["label"] == named, [got, sorted(p.name for p in folder.iterdir())])
                check(f"{short}, {theme}: pressed, the lock at 3:1 at least on the bar ({ratio:.2f})", ratio >= 3.0, got)
                private = browser.execute_script(TOKEN_COLOUR + "return token('--color-private', document.getElementById('small-lock').parentElement)")
                check(f"{short}, {theme}: pressed, the lock in the violet of « Confidentielle », as on the meeting's page and in the list (PDR-0008, D289)",
                      got["colour"] == private, [got["colour"], private])
                shot_themed(browser, f"cp-locked-{short}-{theme}", theme)
                browser.execute_script("document.getElementById('small-lock').click()")
                check(f"{short}, {theme}: pressed again, no longer confidential: not pressed, its file gone",
                      wait_for(browser, lambda b: b.execute_script(lock)["pressed"] == "false" and not (folder / "confidential").exists(), 3), browser.execute_script(lock))
                stop_from_small(browser)
                rest = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 10)
                check(f"{short}, {theme}: stopped, at rest: no lock", rest and not (browser.execute_script(lock) or {}).get("shown"), browser.execute_script(lock))


def confidential_kept(now: dt.datetime) -> None:
    """AA. A meeting said confidential (D60): with a service named in the settings to hear and to
    write, nothing is asked of it — a stand-in service counts its requests —; the meeting is made
    here, by Whisper and Kitokey's own engine (D219); turned on while a service makes it, after it wrote, or while its
    agreement is asked, made again here and what had left said; turned off, the settings choose
    again."""
    print("AA. a meeting said confidential: nothing sent to the services the settings name, made here; turned off, the settings choose again (D60)")
    counted = {"hear": 0, "write": 0}

    # The services the settings name, stood in: each request the steps send them is counted.
    class Service(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"

        def do_POST(self):
            counted[self.path.strip("/")] += 1
            self.rfile.read(int(self.headers.get("content-length") or 0))
            self.send_response(200)
            self.send_header("content-length", "0")
            self.end_headers()

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    standin = f"http://127.0.0.1:{server.server_port}"
    # Kitokey's own engine on this computer, its model here (D143, D219).
    engine_data = WORK / "data-confidential"
    own = own_engine(engine_data)
    model = WORK / "confidential-model.bin"
    model.write_bytes(b"\0" * 16)
    named = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
             'engine = "service"\ntranscription_provider = "https://hears.example/v1"\ntranscription_model = "whisper-1"\n'
             'transcription_agreed = "hears.example"\nminutes_provider = "https://writes.example/v1"\nminutes_model = "gpt-4.1-mini"\n')
    agreed = named + 'minutes_agreed = "writes.example"\n'
    fits = lambda b: b.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight];")
    # The bar's window grows to its content after a row is added, asynchronously: waited for as a state,
    # never a fixed pause, which a loaded machine outruns (#850).
    whole = lambda b: fits(b)[0] <= fits(b)[1]
    front = lambda folder, key: next((line.split(": ", 1)[1] for line in (folder / "minutes.md").read_text().splitlines()
                                      if line.startswith(f"{key}: ")), None) if (folder / "minutes.md").exists() else None
    engine = lambda folder: json.loads((folder / "transcript.jsonl").read_text().splitlines()[0]).get("engine") \
        if (folder / "transcript.jsonl").exists() and (folder / "transcript.jsonl").read_text().strip() else None
    names = lambda folder: sorted(p.name for p in folder.iterdir())
    switch = lambda b, id_: b.find_element(By.ID, id_)
    focused = lambda b: b.execute_script("return document.activeElement.id")
    left = "const t = document.getElementById('confidential-left-tip'); return !t || t.parentElement.hidden ? '' : t.textContent"

    def seen(browser, name: str) -> None:
        """A screenshot in the theme its name says."""
        time.sleep(0.3)
        shot_themed(browser, name, "light" if "light" in name.split("-") else "dark")

    def window(folder: Path, language: str, more: str, small: bool = False, dark: bool = False) -> "Window":
        made = Window(folder, language, more, small=small, env=own)
        made.env.update(STANDIN=standin)
        if dark:
            made.env.update(GTK_THEME="Adwaita:dark")
        return made

    # While recording, in the small window: said confidential by the keyboard, the file written.
    meetings = WORK / "confidential"
    meetings.mkdir()
    meeting = meetings / "2026-10-18_12-00"
    with window(meetings, "fr_FR.UTF-8", agreed, small=True) as browser:
        # Started by the keyboard, once the page has the focus.
        wait_for(browser, lambda b: focused(b) == "small-record", 10)
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        started = wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        press(browser, "small-more")
        # One lock in the row (D125): a toggle button, named, not pressed.
        lock = ("const l = document.getElementById('small-lock');"
                " return l && [l.getClientRects().length > 0, l.getAttribute('aria-label'), l.getAttribute('aria-pressed'), l.querySelector('svg')?.getAttribute('aria-hidden')]")
        check("recording, the bar's row offers its lock « Réunion confidentielle », not pressed, its drawing never read aloud",
              started and browser.execute_script(lock) == [True, "Réunion confidentielle", "false", "true"], browser.execute_script(lock))
        time.sleep(0.4)
        seen(browser, "d60-1-small-off-light")
        wait_for(browser, lambda b: (meeting / "session.json").exists(), 3)
        browser.execute_script("document.getElementById('small-lock').focus()")
        ActionChains(browser).send_keys(Keys.SPACE).perform()
        marked = wait_for(browser, lambda b: (meeting / "confidential").exists(), 3)
        check("turned on by the keyboard, the meeting's file confidential is written, empty, nothing beside it",
              marked and (meeting / "confidential").read_bytes() == b"" and names(meeting) == ["confidential", "session.json"], names(meeting))
        held = wait_for(browser, whole, 5)
        check("on, with its context, the bar holds whole — 440 wide, as tall as it shows", held
              and browser.execute_script("return " + BAR_W) == 440, (fits(browser), browser.execute_script("return [" + BAR_W + ", " + BAR_H + "]")))
        seen(browser, "d60-2-small-on-light")
        stop_from_small(browser)
        made = wait_for(browser, lambda b: front(meeting, "provider") == "local", 20)
        check("stopped: the transcript made by Whisper with the settings' model, the minutes by Kitokey's own engine (D219)",
              made and engine(meeting) == "whisper.cpp" and front(meeting, "model") == LLM_MODEL
              and BY_OWN_ENGINE.search((WORK / "summary-args").read_text()) is not None, (engine(meeting), front(meeting, "model")))
        check("the services the settings name count no request", counted == {"hear": 0, "write": 0}, counted)

    # In the full window: the list's lock; turned off, the settings choose again; on, made again here.
    with window(meetings, "fr_FR.UTF-8", agreed) as browser:
        chips = browser.execute_script("return [...document.querySelectorAll('.session .mark.locked')].map(c => [c.getAttribute('aria-label'), c.title, !!c.querySelector('svg')])")
        check("the list shows the meeting with a lock, its word its name and tooltip (D89)", chips == [["Confidentielle", "Confidentielle", True]], chips)
        seen(browser, "d60-4-list-light")
        # Its audio freed: no player's card (D121 criterion 5, replacing #1233's dotted lanes), one muted line says why.
        freed_read = ("const n = document.getElementById('no-player');"
                      " return n ? [!!document.querySelector('#meeting .drawn'), !!document.getElementById('play'), n.innerText] : null")
        freed_ = wait_for(browser, lambda b: b.execute_script(freed_read), 10) and browser.execute_script(freed_read)
        check("no audio: no player's card, no « Écouter », and why said in one line (D121 criterion 5)",
              freed_ and not freed_[0] and not freed_[1] and "supprimé" in freed_[2], freed_)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        # The last meeting, drawn beside the list already: its page may be drawn again under the driver.
        shown = wait_for(browser, lambda b: b.find_elements(By.ID, "confidential-switch"), 10)
        # Its summary's sections, made with nothing under them (#1234): each says so, never a bare title.
        sections_read = ("return [...document.querySelectorAll('#meeting .minutes .body h2')].map(h => [h.textContent,"
                         " h.nextElementSibling && h.nextElementSibling.tagName !== 'H2' ? h.nextElementSibling.textContent : null])")
        sections = wait_for(browser, lambda b: b.execute_script(sections_read), 10) and browser.execute_script(sections_read)
        check("a summary's section with nothing under it says « Rien de noté », never its title alone (#1234)",
              sections and len(sections) == 3 and all(said == "Rien de noté" for _, said in sections), sections)
        # A section whose only words are « Rien », « Aucun », « None », « Nothing » or « n/a » is said as one with nothing (D151, m2).
        nothing = browser.execute_script(
            "const b = document.createElement('div'); b.innerHTML = '<h2>A</h2><p>Rien</p><h2>B</h2><ul><li>Aucun.</li></ul><h2>C</h2><p>None</p><h2>D</h2><p>Nothing</p><h2>F</h2><p>N/A</p><h2>E</h2><p>Rien de spécial à dire</p>';"
            " sectionsSaid(b, words); return [...b.querySelectorAll('h2')].map((h) => h.nextElementSibling?.textContent ?? null)")
        check("a section whose only words are « Rien », « Aucun », « None », « Nothing » or « n/a » says « Rien de noté »; a sentence holding « Rien » is kept (D151, the UX audit's m2)",
              nothing == ["Rien de noté", "Rien de noté", "Rien de noté", "Rien de noté", "Rien de noté", "Rien de spécial à dire"], nothing)
        check("its page says it, the switch on, nothing said to have left",
              shown and read(browser, lambda b: switch(b, "confidential-switch").get_attribute("aria-pressed") == "true")
              and browser.execute_script(left) == "")
        press(browser, "confidential-switch")
        off = wait_for(browser, lambda b: not (meeting / "confidential").exists(), 3)
        check("turned off, the file is removed", off and "confidential" not in names(meeting), names(meeting))
        (meeting / "minutes.md").unlink()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
        press(browser, "make-minutes")
        sent = wait_for(browser, lambda b: front(meeting, "provider") == "writes.example", 10)
        check("turned off, the settings choose again: the service named writes them", sent and counted["write"] == 1, counted)
        press(browser, "confidential-switch")
        again = wait_for(browser, lambda b: front(meeting, "provider") == "local", 10)
        said = wait_for(browser, lambda b: b.execute_script(left) == "Déjà envoyé auparavant\u00a0: la transcription à writes.example.", 5)
        check("turned on after a service wrote them: written again here, nothing more sent",
              again and front(meeting, "model") == LLM_MODEL and counted["write"] == 1, (front(meeting, "provider"), counted))
        check("and the page says what had left, to which host", said, browser.execute_script(left))
        seen(browser, "d60-5-page-left-light")
        # Turned off again, then « Refaire… » with a service's model other than Settings': written with
        # the one chosen — nothing left of « written here » from its last end, even when it was said as
        # that making ended, to send the choice back to Settings' (#1546's verifier).
        press(browser, "confidential-switch")
        wait_for(browser, lambda b: not (meeting / "confidential").exists(), 3)
        browser.execute_script("return window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: arguments[1], model: arguments[2]})",
                               meeting.name, "https://writes.example/v1", "gpt-4.1")
        sent = wait_for(browser, lambda b: front(meeting, "provider") == "writes.example" and front(meeting, "model") == "gpt-4.1", 10)
        check("turned off again after it was written here, « Refaire… » with a service's model: written by it, with that model",
              sent and counted["write"] == 2, (front(meeting, "provider"), front(meeting, "model"), counted))
        # This sequence's own request: the ones below count from the one before it.
        counted["write"] -= 1

    # Turned on while a service hears it: ended, heard here, the minutes after it here too.
    heard = WORK / "confidential-heard"
    session(heard / "live", now - dt.timedelta(hours=1), 3, {"local.wav": 1000})
    (WORK / "slow-hearing").touch()
    try:
        with window(heard, "fr_FR.UTF-8", agreed) as browser:
            browser.execute_script("location.hash = '#/meeting/live'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-transcript"), 10)
            press(browser, "make-transcript")
            asked = wait_for(browser, lambda b: counted["hear"] == 1, 10)
            press(browser, "confidential-switch")
            remade = wait_for(browser, lambda b: front(heard / "live", "provider") == "local", 25)
            check("turned on while a service hears it: ended, heard here by Whisper, the minutes written here",
                  asked and remade and engine(heard / "live") == "whisper.cpp" and counted == {"hear": 1, "write": 1}, (engine(heard / "live"), counted))
            said = wait_for(browser, lambda b: b.execute_script(left) == "Déjà envoyé auparavant\u00a0: le son à hears.example.", 5)
            check("the page says the sound had left, to which host", said, browser.execute_script(left))
            check("its end is no failure said", not browser.find_elements(By.ID, "step-again-transcript"))
    finally:
        (WORK / "slow-hearing").unlink()

    # Its agreement asked: no longer, made here.
    asking = WORK / "confidential-asked"
    session(asking / "asked", now - dt.timedelta(hours=2), 3, {"local.wav": 1000, "transcript.jsonl": 0})
    (asking / "asked" / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n'
    )
    with window(asking, "fr_FR.UTF-8", named) as browser:
        browser.execute_script("location.hash = '#/meeting/asked'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
        press(browser, "make-minutes")
        agreeing = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/agree/asked", 5)
        browser.execute_script("location.hash = '#/meeting/asked'")
        waits = wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-agree"), 10)
        check("a service not agreed to: the agreement is asked, nothing sent", agreeing and waits and counted["write"] == 1, counted)
        press(browser, "confidential-switch")
        here = wait_for(browser, lambda b: front(asking / "asked", "provider") == "local", 10)
        check("turned on while it is asked: no longer asked, written here, nothing sent",
              here and not browser.find_elements(By.ID, "minutes-agree") and counted["write"] == 1, counted)
        browser.execute_script("location.hash = '#/agree/asked'")
        back = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/", 5)
        check("its agreement page is no longer shown", back, browser.execute_script("return location.hash"))

    # The summary failing here: its retry said; then Kitokey's own engine's model gone: the minutes wait, said, nothing sent.
    waiting = WORK / "confidential-waiting"
    session(waiting / "wait", now - dt.timedelta(hours=3), 3, {"local.wav": 1000, "transcript.jsonl": 0})
    (waiting / "wait" / "transcript.jsonl").write_text((asking / "asked" / "transcript.jsonl").read_text())
    (waiting / "wait" / "confidential").touch()
    state = "return document.getElementById('minutes-state')?.innerText || ''"
    (WORK / "fail-minutes").touch()
    try:
        with window(waiting, "fr_FR.UTF-8", agreed) as browser:
            browser.execute_script("location.hash = '#/meeting/wait'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
            press(browser, "make-minutes")
            failed = wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-minutes"), 10)
            retry_said = browser.execute_script("const a = document.getElementById('step-again-minutes'); return a && [a.textContent, a.getAttribute('aria-label')]")
            check("the summary's retry names what it starts: « Réessayer le compte rendu » (#933)",
                  failed and retry_said == ["Réessayer", "Réessayer le compte rendu"] and counted["write"] == 1, (retry_said, counted))
            (WORK / "fail-minutes").unlink()
            (engine_data / "kitokey" / "models" / LLM_MODEL).unlink()
            press(browser, "step-again-minutes")
            missing = wait_for(browser, lambda b: "Il manque le moteur de rédaction" in b.execute_script(state) or b.find_elements(By.ID, "llm-fetch"), 10)
            check("Kitokey's own engine's model not here: the minutes wait, said, nothing asked nor sent, no other engine named (D60, D219)",
                  missing and counted["write"] == 1 and not (waiting / "wait" / "minutes.md").exists()
                  and "ollama" not in browser.execute_script(state).lower(), browser.execute_script(state))
            face_plain(browser, "#minutes-state", "a confidential meeting's summary waiting for its engine")
            seen(browser, "d60-6-engine-missing-light")
    finally:
        (WORK / "fail-minutes").unlink(missing_ok=True)
        (engine_data / "kitokey" / "models" / LLM_MODEL).write_bytes(b"GGUF")

    # In English, in the dark theme.
    english = WORK / "confidential-en"
    english.mkdir()
    with window(english, "en_GB.UTF-8", agreed, small=True, dark=True) as browser:
        wait_for(browser, lambda b: focused(b) == "small-record", 10)
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        wait_for(browser, lambda b: (english / "2026-10-18_12-00" / "session.json").exists(), 3)
        press(browser, "small-more")
        press(browser, "small-lock")
        marked = wait_for(browser, lambda b: (english / "2026-10-18_12-00" / "confidential").exists(), 3)
        row = browser.execute_script("const l = document.getElementById('small-lock'); return [l.getAttribute('aria-label'), l.getAttribute('aria-pressed')]")
        held = wait_for(browser, whole, 5)
        # Which part failed said with it (#850): the mark written, the lock's name and state, the window's height.
        check("in English, the lock « Confidential meeting » pressed, the window whole",
              marked and row == ["Confidential meeting", "true"] and held,
              {"marked": marked, "row": row, "fits": fits(browser)})
        seen(browser, "d60-2-small-on-dark")
        stop_from_small(browser)
        wait_for(browser, lambda b: front(english / "2026-10-18_12-00", "provider") == "local", 20)
    with window(english, "en_GB.UTF-8", agreed, dark=True) as browser:
        chips = browser.execute_script("return [...document.querySelectorAll('.session .mark.locked')].map(c => c.getAttribute('aria-label'))")
        seen(browser, "d60-4-list-dark")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_12-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "confidential-switch"), 10)
        check("in English, the list and the page say it", chips == ["Confidential"] and read(browser, lambda b: switch(b, "confidential-switch").get_attribute("aria-pressed") == "true")
              and counted == {"hear": 1, "write": 1}, (chips, counted))
        seen(browser, "d60-5-page-dark")

    # Turned on while a service writes the minutes: that making ended, written again here.
    writing = WORK / "confidential-writing"
    session(writing / "sent", now - dt.timedelta(hours=3), 3, {"local.wav": 1000, "transcript.jsonl": 0})
    (writing / "sent" / "transcript.jsonl").write_text((asking / "asked" / "transcript.jsonl").read_text())
    (WORK / "slow-minutes").touch()
    try:
        with window(writing, "fr_FR.UTF-8", agreed) as browser:
            browser.execute_script("location.hash = '#/meeting/sent'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
            press(browser, "make-minutes")
            asked = wait_for(browser, lambda b: counted["write"] == 2, 10)
            press(browser, "confidential-switch")
            here = wait_for(browser, lambda b: front(writing / "sent", "provider") == "local", 25)
            check("turned on while a service writes the minutes: ended, written here, nothing more sent",
                  asked and here and counted == {"hear": 1, "write": 2}, (front(writing / "sent", "provider"), counted))
            said = wait_for(browser, lambda b: b.execute_script(left) == "Déjà envoyé auparavant\u00a0: la transcription à writes.example.", 5)
            check("the page says the transcript had left, to which host", said, browser.execute_script(left))
            check("its end is no failure said", not browser.find_elements(By.ID, "step-again-minutes"))
    finally:
        (WORK / "slow-minutes").unlink()

    # Turned on while its minutes are written here already: written once, never a second time (#1546's verifier).
    by_hand = WORK / "confidential-local"
    session(by_hand / "kept", now - dt.timedelta(hours=3), 3, {"local.wav": 1000, "transcript.jsonl": 0})
    (by_hand / "kept" / "transcript.jsonl").write_text((asking / "asked" / "transcript.jsonl").read_text())
    written_here = named.replace('minutes_provider = "https://writes.example/v1"\nminutes_model = "gpt-4.1-mini"\n',
                                 f'minutes_provider = "{LLM_MARKER}"\nminutes_model = "{LLM_MODEL}"\n')
    (WORK / "summary-args").unlink(missing_ok=True)
    (WORK / "gate-minutes").touch()
    try:
        with window(by_hand, "fr_FR.UTF-8", written_here) as browser:
            browser.execute_script("location.hash = '#/meeting/kept'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
            press(browser, "make-minutes")
            started = wait_for(browser, lambda b: (WORK / "summary-args").exists(), 10)
            press(browser, "confidential-switch")
            marked = wait_for(browser, lambda b: (by_hand / "kept" / "confidential").exists(), 3)
            (WORK / "summary-args").unlink(missing_ok=True)
            (WORK / "gate-minutes").unlink()
            here = wait_for(browser, lambda b: front(by_hand / "kept", "provider") == "local", 10)
            again = wait_for(browser, lambda b: (WORK / "summary-args").exists(), 3)
            check("turned on while its minutes are written here: written here once, not made a second time",
                  started and marked and here and not again, (started, marked, front(by_hand / "kept", "provider"), again))
    finally:
        (WORK / "gate-minutes").unlink(missing_ok=True)

    # A service named to hear, the default Whisper model not there: said confidential, the meeting
    # waits for the model, offered as Settings offer it, and nothing is sent.
    unmodelled = WORK / "confidential-no-model"
    session(unmodelled / "kept", now - dt.timedelta(hours=4), 3, {"local.wav": 1000})
    (unmodelled / "kept" / "confidential").touch()
    bare = window(unmodelled, "fr_FR.UTF-8", agreed.replace(f'model = "{model}"\n', ""))
    # Its own data folder: no default model fetched there by an earlier scenario.
    bare.env.update(XDG_DATA_HOME=str(WORK / "data-confidential"))
    with bare as browser:
        browser.execute_script("location.hash = '#/meeting/kept'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-transcript"), 10)
        press(browser, "make-transcript")
        waits = "return document.getElementById('transcript-state')?.innerText || ''"
        offered = wait_for(browser, lambda b: "En attente du modèle de transcription" in b.execute_script(waits)
                           and b.find_elements(By.CSS_SELECTOR, "#transcript-state #model-fetch"), 10)
        check("the Whisper model missing: said and offered as Settings offer it, the service named asked nothing",
              offered and counted == {"hear": 1, "write": 2}, (browser.execute_script(waits), counted, names(unmodelled / "kept")))
    server.shutdown()
