"""The window's e2e: downloads (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import json
import os
import re
import subprocess
import threading
import time
from selenium.webdriver.common.by import By
from selenium.webdriver.support.select import Select
from e2e.look import axe_violations
from e2e.page import model_said, press, show_tab
from e2e.report import LINES, check
from e2e.standins import BY_OWN_ENGINE, LLM_MARKER, LLM_MODEL, WORK, gone, own_engine
from e2e.window import Window, session, wait_for


def own_models(now: dt.datetime) -> None:
    """BC. A meeting's own models: chosen for it alone, used when it is made and made again (D91)."""
    print("BC. a meeting's own models: written whole, used to make and make again, Settings unchanged, a model gone said (D91)")
    meetings = WORK / "own-models"
    meeting = meetings / "2026-11-11_09-00"
    session(meeting, now - dt.timedelta(hours=2), 1, {"local.wav": 1000})
    data = WORK / "data-own-models"
    folder = data / "kitokey" / "models"
    folder.mkdir(parents=True)
    own = folder / "ggml-tiny-own.bin"
    own.write_bytes(b"\0" * 16)
    model = WORK / "own-models-settings.bin"
    model.write_bytes(b"\0" * 16)
    local = "http://127.0.0.1:9/v1"
    named = f'reminder = false\nmodel = "{model}"\nminutes_provider = "{local}"\nminutes_model = "settings-writer"\n'
    hearing, writing = WORK / "hearing-args", WORK / "summary-args"
    read = lambda path: path.read_text() if path.exists() else ""
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)"
    shown = "return window.__TAURI__.core.invoke('meeting_models_shown', {name: arguments[0]})"
    window = Window(meetings, "fr_FR.UTF-8", named)
    window.env.update(XDG_DATA_HOME=str(data))
    with window as browser:
        settings_before = window.file.read_text()
        chosen = {"transcription": {"engine": "whisper", "model": own.name}, "minutes": {"provider": local, "model": "mistral-own"}}
        browser.execute_script("return window.__TAURI__.core.invoke('meeting_models_chosen', {name: arguments[0], chosen: arguments[1]})", meeting.name, chosen)
        written = wait_for(browser, lambda b: (meeting / "models.json").exists(), 5)
        check("chosen for the meeting: models.json written whole, as the contract shows it, nothing beside it",
              written and json.loads((meeting / "models.json").read_text()) == chosen
              and sorted(p.name for p in meeting.iterdir()) == ["local.wav", "models.json", "session.json"], sorted(p.name for p in meeting.iterdir()))
        hearing.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
        heard = wait_for(browser, lambda b: str(own) in read(hearing) and (meeting / "transcript.jsonl").exists(), 15)
        check("made: heard by the meeting's own Whisper model, not Settings'", heard and str(model) not in read(hearing), read(hearing))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        writing.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", meeting.name)
        wrote = wait_for(browser, lambda b: "mistral-own" in read(writing) and (meeting / "minutes.md").exists(), 15)
        check("its minutes written by the meeting's own model", wrote and "settings-writer" not in read(writing), read(writing))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        hearing.unlink(missing_ok=True)
        writing.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", meeting.name)
        again = wait_for(browser, lambda b: str(own) in read(hearing) and "mistral-own" in read(writing), 20)
        check("made again (Refaire avec ce contexte): the meeting's own models both", again, (read(hearing), read(writing)))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        check("Settings unchanged by the meeting's choice", window.file.read_text() == settings_before, window.file.read_text())
        said = browser.execute_script(shown, meeting.name)
        check("its choice shown, none gone", said == {"chosen": chosen, "gone": []}, said)
        # Its page says which models made its transcript and its minutes (criterion 3).
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        makers = lambda b: b.execute_script(LINES, ".maker")
        both = wait_for(browser, lambda b: len(makers(b)) >= 2, 10)
        texts = " | ".join(makers(browser)).lower()
        check("its page says the models that made its transcript and its minutes", both and "whisper tiny own" in texts and "mistral own" in texts, texts)
        # A Refaire… that picks Settings' own model — outside Kitokey's folder of models — is still offered
        # it, whatever the meeting chose: the models listed are Settings', never the meeting's overlay.
        hearing.unlink(missing_ok=True)
        picked = browser.execute_script(
            "return window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]}).then(() => 'made', (why) => String(why))",
            meeting.name, str(model))
        redone = wait_for(browser, lambda b: str(model) in read(hearing), 15)
        check("Refaire… with Settings' own model, beside the meeting's choice: made with it", picked == "made" and redone, (picked, read(hearing)))
        wait_for(browser, lambda b: b.execute_script(idle), 20)
        # A choice the contract refuses is refused, the file left as it was.
        for wrong in ({"transcription": {"engine": "whisper", "model": "../../etc/passwd"}}, {"minutes": {"provider": local, "model": ""}}):
            refused = browser.execute_script(
                "return window.__TAURI__.core.invoke('meeting_models_chosen', {name: arguments[0], chosen: arguments[1]}).then(() => 'kept', (why) => String(why))",
                meeting.name, wrong)
            check(f"a choice the contract refuses is refused, nothing written: {wrong}",
                  refused != "kept" and json.loads((meeting / "models.json").read_text()) == chosen, refused)
        # Another host than Settings' to write: Settings' writes it, and it is said gone.
        other = {**chosen, "minutes": {"provider": "https://other.example/v1", "model": "m"}}
        browser.execute_script("return window.__TAURI__.core.invoke('meeting_models_chosen', {name: arguments[0], chosen: arguments[1], agreed: true})", meeting.name, other)
        said = browser.execute_script(shown, meeting.name)
        check("a host to write that Settings do not name: said gone", said["gone"] == ["minutes"], said)
        # Its page names what stands in and where it runs (D225, #969): here, Settings' server on this computer.
        stands = "const g = document.getElementById('models-gone'); return g?.checkVisibility() ? g.textContent : null"
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script(stands) is None, 5)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.execute_script(stands), 10)
        said = browser.execute_script(stands) or ""
        check("a meeting's service gone, Settings' model on this computer: its page names that model and says « sur cet ordinateur » (D225, #969)",
              said.endswith("Settings Writer le remplace, sur cet ordinateur."), said)
        writing.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", meeting.name)
        wrote = wait_for(browser, lambda b: "settings-writer" in read(writing), 15)
        check("its minutes then written by Settings' model, no agreement asked for that host",
              wrote and "other.example" not in read(writing) and not browser.execute_script("return location.hash").startswith("#/agree"), read(writing))
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        browser.execute_script("return window.__TAURI__.core.invoke('meeting_models_chosen', {name: arguments[0], chosen: arguments[1]})", meeting.name, chosen)
        # The model removed: Settings' choice stands in, and it is said.
        own.unlink()
        said = browser.execute_script(shown, meeting.name)
        check("its model removed: said gone", said["gone"] == ["transcription"], said)
        hearing.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", meeting.name)
        stood = wait_for(browser, lambda b: str(model) in read(hearing), 15)
        check("made again with its model gone: Settings' model stands in", stood, read(hearing))
        wait_for(browser, lambda b: b.execute_script(idle), 20)
        # None left: the file removed.
        browser.execute_script("return window.__TAURI__.core.invoke('meeting_models_chosen', {name: arguments[0], chosen: {}})", meeting.name)
        removed = wait_for(browser, lambda b: not (meeting / "models.json").exists(), 5)
        check("none chosen: models.json removed", removed)
        # Its page drawn anew, the one before marked: nothing gone, the line hidden.
        browser.execute_script("const g = document.getElementById('models-gone'); if (g) g.dataset.before = 'yes'; location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "meeting").get_attribute("hidden") is not None, 5)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        drawn = wait_for(browser, lambda b: b.execute_script("const g = document.getElementById('models-gone'); return !!g && !g.dataset.before && !document.getElementById('meeting').hidden"), 10)
        # « Détails » opened: folded, it would hide the line whatever the page drew.
        browser.execute_script("document.getElementById('meeting-details').open = true")
        around = browser.execute_script("return document.getElementById('models-gone').parentElement.checkVisibility()")
        check("no model gone: its page, « Détails » open, says nothing of it, the line hidden (D91)",
              drawn and around and browser.execute_script(stands) is None, (drawn, around, browser.execute_script(stands)))
    # Settings' engines online (D225, #969): each sentence on the page — the service named, in both languages, then a
    # server Kitokey does not offer. Nothing is made, no host asked.
    offered = {"KITOKEY_ONLINE": "https://online.example/v1", "KITOKEY_HEARING": "https://online.example/v1"}
    settings = lambda host: (f'reminder = false\nengine = "service"\ntranscription_provider = "https://{host}/v1"\ntranscription_model = "whisper-1"\n'
                             f'transcription_agreed = "{host}"\nminutes_provider = "https://{host}/v1"\nminutes_model = "openai/gpt-4o-mini"\n')
    (meeting / "models.json").write_text(json.dumps({"transcription": {"engine": "whisper", "model": own.name}, "minutes": {"provider": "https://other.example/v1", "model": "m"}}))

    def page_says(browser) -> str:
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script(stands) is None, 5)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.execute_script(stands), 10)
        return browser.execute_script(stands) or ""

    heard, written = "Le moteur de transcription choisi pour cette réunion n’est plus disponible\u00a0: ", "Le service choisi pour le compte rendu de cette réunion n’est plus configuré\u00a0: "
    english = ("The transcription engine chosen for this meeting is no longer available. ", "The summary service chosen for this meeting is no longer set up. ")
    by_service = {"fr": f"{heard}Whisper 1 le remplace en ligne, par OpenRouter. {written}GPT 4o Mini le remplace en ligne, par OpenRouter.",
                  "en": f"{english[0]}Whisper 1 takes its place online, through OpenRouter. {english[1]}GPT 4o Mini takes its place online, through OpenRouter."}
    for language, locale in (("fr", "fr_FR.UTF-8"), ("en", "en_US.UTF-8")):
        window = Window(meetings, locale, settings("online.example"))
        window.env.update(XDG_DATA_HOME=str(data), **offered)
        with window as browser:
            said = page_says(browser)
            check(f"a meeting's engines gone, Settings' online: its page names each and the service ({language}, D225, #969)", said == by_service[language], said)
            if language == "en":
                continue
            window.file.write_text(window.file.read_text().replace("online.example", "mine.example"))
            # Read again by the app, a refusal said by the check.
            reread = browser.execute_script("return window.__TAURI__.core.invoke('models_offered', {name: arguments[0]}).then(() => 'read', (why) => JSON.stringify(why))", meeting.name)
            said = page_says(browser)
            check("Settings' on a server Kitokey does not offer: its page says it is the one chosen in Settings, never whose (D225)",
                  reread == "read" and said == f"{heard}Whisper 1 le remplace, sur le serveur choisi dans les Réglages. {written}GPT 4o Mini le remplace, sur le serveur choisi dans les Réglages.", (reread, said))
            (meeting / "confidential").write_bytes(b"")
            said = page_says(browser)
            check("the same meeting said confidential: both made on this computer, no server named (D60, D225)",
                  said.count("le remplace, sur cet ordinateur.") == 2 and "serveur" not in said and "en ligne" not in said, said)
            (meeting / "confidential").unlink()


def cancelled_at_once(now: dt.datetime) -> None:
    """BE. « Annuler » on a making the page started (D92, criterion 4, the decider's word of
    2026-11-13): ended within two seconds — its program and what it started, one deaf to TERM —,
    the version already whole shown as it was, byte for byte, nothing said by a notification;
    then another model chosen and started at once, the version shown saying it made it."""
    print("BE. Annuler: a making ended within 2 s, child and all; the whole version kept byte for byte; no notification; another model at once (D92)")
    meetings = WORK / "cancelled"
    meeting = meetings / "2026-11-13_17-31"
    session(meeting, now - dt.timedelta(hours=1), 1, {"local.wav": 1000})
    whole = ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-tiny-first","language":null,"context":null}\n'
             '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"La version entière."}\n'
             '{"type":"complete","duration":1.0}\n')
    (meeting / "transcript.jsonl").write_text(whole)
    (meeting / "minutes.md").write_text("---\ncontract: minutes/v2\nmade: 2026-11-13T17:40:00+01:00\nprovider: local\nmodel: writer-first\n"
                                        "context: null\n---\n\n## A\n\nLa version entière.\n\n## B\n\n## C\n")
    data = WORK / "data-cancelled"
    folder = data / "kitokey" / "models"
    folder.mkdir(parents=True)
    a, b = folder / "ggml-tiny-a.bin", folder / "ggml-tiny-b.bin"
    for model in (a, b):
        model.write_bytes(b"\0" * 16)
    local = "http://127.0.0.1:9/v1"
    # The minutes follow a transcript (`after`): none must follow one written after « Annuler ».
    window = Window(meetings, "fr_FR.UTF-8", f'reminder = false\nafter = "minutes"\nmodel = "{a}"\nminutes_provider = "{local}"\nminutes_model = "writer-a"\n')
    window.env.update(XDG_DATA_HOME=str(data))
    sha = lambda path: hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)"
    makers = lambda b: " | ".join(b.execute_script(LINES, ".maker")).lower()
    steps = (
        ("the transcript", meeting / "transcript.jsonl", "hearing",
         lambda b, model: b.execute_script("return window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})", meeting.name, str(model)),
         (a, b), "tiny b"),
        ("the minutes", meeting / "minutes.md", "minutes",
         lambda b, model: b.execute_script("return window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: arguments[1], model: arguments[2]})", meeting.name, local, model),
         ("writer-a", "writer-b"), "writer b"),
    )
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        # Minutes this computer wrote (`provider: local`) said as a buyer reads it, never the contract's word (#1080).
        here = wait_for(browser, lambda b: "writer first" in makers(b), 10)
        check("minutes written on this computer: « Writer first, sur cet ordinateur » — as « Transcrit par …, sur cet ordinateur » —, never « via local » (#1080)",
              here and "writer first, sur cet ordinateur" in makers(browser) and "via local" not in makers(browser), makers(browser))
        for what, file, step, start, (first, second), said_after in steps:
            before, listed = sha(file), sorted(p.name for p in meeting.iterdir())
            held, child = WORK / f"held-{step}", WORK / f"held-{step}-child"
            held.unlink(missing_ok=True)
            child.unlink(missing_ok=True)
            (WORK / f"hold-{step}").touch()
            notified = WORK / f"notified-cancelled-{step}"
            monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                                       stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
            try:
                time.sleep(0.5)
                # What the page reads before the making starts: the later answer of #823's race.
                browser.execute_script("window.__TAURI__.core.invoke('makings').then((m) => { window.before = m; })")
                start(browser, first)
                running = wait_for(browser, lambda b: held.exists() and child.exists() and child.read_text().strip() != "", 15)
                check(f"{what}: made again with the first model, held running", running)
                if not running:
                    continue
                pids = int(held.read_text()), int(child.read_text())
                offered = wait_for(browser, lambda b: b.execute_script("const c = document.getElementById('making-cancel'); return !!c && c.getClientRects().length > 0"), 10)
                check(f"{what}: « Annuler » on its page while it is made", offered)
                if not offered:
                    continue
                # Refused — its meeting gone meanwhile, the answer stood in for here —: said beside its
                # line, and still said once the makings are read again; the making goes on (D92). The
                # transcript's and the minutes' alike: one button, one note (#823).
                # The page drawn again first, as when the transcript is written: its card is a new one,
                # « Annuler » the same, and the refusal is said beside the card shown (#1502).
                card = "transcript-state" if step == "hearing" else "minutes-state"
                redrawn = browser.execute_script("const before = document.getElementById(arguments[0]); window.dispatchEvent(new Event('focus'));"
                                                 " return new Promise((done) => setTimeout(() => done(document.getElementById(arguments[0]) !== before), 1500))", card)
                browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                                       " asked === 'making_cancelled' ? Promise.reject('the meeting is gone') : real.invoke(asked, ...rest) };"
                                       " window.restore = () => { window.__TAURI__.core = real; };")
                press(browser, "making-cancel")
                refusal = lambda b: b.execute_script("const n = document.querySelector('.note.warn[data-refused]'); return n ? n.textContent : ''")
                said_now = wait_for(browser, lambda b: "Kitokey n’a pas pu annuler" in refusal(b), 3)
                beside = browser.execute_script("const n = document.querySelector('.note.warn[data-refused]');"
                                                " return !!n && n.isConnected && n.previousElementSibling === document.getElementById(arguments[0])", card)
                check(f"{what}: the page drawn again, then « Annuler » refused: said beside the card shown, never a replaced one (#1502)",
                      redrawn and said_now and beside, [redrawn, said_now, beside])
                # The makings read again meanwhile: by the gesture itself, then by the page's own reading.
                time.sleep(1.5)
                kept = refusal(browser)
                role = browser.execute_script("return document.querySelector('.note.warn[data-refused]')?.getAttribute('role')")
                check(f"{what}: « Annuler » refused: said beside its making in its own words, an alert, still said once the makings are read again, the making going on",
                      said_now and kept.startswith("Kitokey n’a pas pu annuler") and "the meeting is gone" in kept and role == "alert" and not gone(pids[0])
                      and browser.execute_script("const c = document.getElementById('making-cancel'); return !!c && !c.disabled"), kept)
                browser.execute_script("window.restore()")
                if step == "hearing":
                    # Two readings of the makings answered out of order (#823), as #816 has the bar's asks: the
                    # first answered a second late with the making still made, the second at once with the
                    # page's state before it started. The later reading wins: the late one is dropped.
                    browser.execute_script("""
                        const real = window.__TAURI__.core; let n = 0; window.raced = null;
                        window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => {
                          if (asked !== 'makings') return real.invoke(asked, ...rest);
                          n += 1;
                          if (n > 1) return Promise.resolve(window.before);
                          return real.invoke('makings').then((made) => new Promise((done) => setTimeout(() => {
                            done(made);
                            // Read once the late answer has been taken or dropped: after its reading's own turn.
                            setTimeout(() => { window.raced = [JSON.stringify(makings) === JSON.stringify(window.before),
                              !!document.getElementById('making-cancel')?.getClientRects().length]; }, 0);
                          }, 1000)));
                        } };
                        window.restore = () => { window.__TAURI__.core = real; };
                        readMakings(); readMakings();""")
                    # wait_for says whether it came, not what came: what came is read after it.
                    came = wait_for(browser, lambda b: b.execute_script("return window.raced"), 5)
                    raced = browser.execute_script("return window.raced")
                    check(f"{what}: two readings answered out of order — the late one dropped, the page drawn with the later one (#823)",
                          came and raced == [True, False], raced)
                    browser.execute_script("window.restore()")
                    # The page's own next reading draws the making again, still made, its « Annuler » back.
                    check(f"{what}: read again for real, the making is drawn as made again",
                          wait_for(browser, lambda b: b.execute_script("const c = document.getElementById('making-cancel'); return !!c && c.getClientRects().length > 0"), 5))
                pressed = time.monotonic()
                press(browser, "making-cancel")
                ended = wait_for(browser, lambda b: all(gone(pid) for pid in pids) and b.execute_script(idle), 2)
                took = time.monotonic() - pressed
                check(f"{what}: ended within two seconds, its program and the child deaf to TERM ({took:.2f} s)",
                      ended and took <= 2, [(pid, gone(pid)) for pid in pids])
                check(f"{what}: the version already whole kept, byte for byte, nothing left beside it",
                      wait_for(browser, lambda b: sha(file) == before and sorted(p.name for p in meeting.iterdir()) == listed, 3),
                      sorted(p.name for p in meeting.iterdir()))
                stopped_said = lambda b: b.execute_script("const s = document.getElementById('making-stopped'); return s ? s.textContent : ''")
                said_in_time = wait_for(browser, lambda b: "arrêté" in stopped_said(b).lower(), max(0.0, 2 - (time.monotonic() - pressed)))
                stopped_in = time.monotonic() - pressed
                check(f"{what}: the page says what was stopped, within two seconds of « Annuler » ({stopped_in:.2f} s)",
                      said_in_time and stopped_in <= 2, stopped_said(browser))
                # And it stays said: no reading answered late draws the making again over it, « Annuler » back.
                flicker = []
                for _ in range(20):
                    seen = browser.execute_script("const s = document.getElementById('making-stopped'); const c = document.getElementById('making-cancel');"
                                                  " return [s ? s.textContent : '', !!c && c.getClientRects().length > 0]")
                    if "arrêté" not in seen[0].lower() or seen[1]:
                        flicker.append(seen)
                    time.sleep(0.1)
                check(f"{what}: said stopped for the two seconds after, never drawn again as made", said_in_time and not flicker, flicker[:3])
                check(f"{what}: a refusal said before is gone with the gesture that followed it",
                      not browser.execute_script("return document.querySelector('.note.warn[data-refused]')"))
                time.sleep(2)
                check(f"{what}: no notification for a cancel", "member=Notify" not in notified.read_text(), notified.read_text()[-300:])
            finally:
                monitor.terminate()
                (WORK / f"hold-{step}").unlink(missing_ok=True)
            start(browser, second)
            made = wait_for(browser, lambda b: sha(file) != before and b.execute_script(idle), 15)
            check(f"{what}: another model started at once, without restarting Kitokey — the version shown says it made it",
                  made and wait_for(browser, lambda b: said_after in makers(b), 10), makers(browser))
        # A first transcript, none whole before it: cancelled, nothing of it is left to be taken up by
        # another model's making — the page offers to make it, and the next model makes it whole.
        fresh = meetings / "2026-11-13_18-02"
        session(fresh, now - dt.timedelta(minutes=30), 1, {"local.wav": 1000})
        held = WORK / "held-hearing"
        held.unlink(missing_ok=True)
        (WORK / "hold-hearing").touch()
        try:
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", fresh.name)
            running = wait_for(browser, lambda b: held.exists(), 15)
            browser.execute_script(f"location.hash = '#/meeting/{fresh.name}'")
            offered = running and wait_for(browser, lambda b: b.execute_script("const c = document.getElementById('making-cancel'); return !!c && c.getClientRects().length > 0"), 10)
            check("a first transcript: « Annuler » on its page while it is made", offered)
            if offered:
                # Under 1400 px, the summary's tab chosen by the person before « Annuler » from the page's bar: the
                # « make it » drawn after it sits on the tab not shown, which the focus chooses to reach (D121 4b, lina's n12).
                size = browser.get_window_size()
                browser.set_window_size(1100, 800)
                show_tab(browser, "minutes")
                tabbed = browser.execute_script(
                    "return document.getElementById('meeting-tabs-tab-minutes')?.getAttribute('aria-selected') === 'true'"
                    " && !document.getElementById('making-cancel').closest('#meeting [role=tabpanel]')")
                press(browser, "making-cancel")
                ended = wait_for(browser, lambda b: b.execute_script(idle), 2)
                check("a first transcript cancelled: ended within two seconds, nothing of it left in the meeting's folder",
                      ended and sorted(p.name for p in fresh.iterdir()) == ["local.wav", "session.json"], sorted(p.name for p in fresh.iterdir()))
                # The focus given to what the page offers in its place, never left on the button gone (D92, #938).
                focus = "return document.activeElement ? document.activeElement.id || document.activeElement.tagName : ''"
                given = wait_for(browser, lambda b: b.execute_script(focus) == "make-transcript", 2)
                chosen_tab = "return document.querySelector('#meeting [role=tab][aria-selected=true]')?.dataset.key ?? null"
                check("a first transcript cancelled, the summary's tab chosen under 1400 px: the focus on « make it » that its card offers, its tab chosen, never on the page's body",
                      tabbed and given and browser.execute_script(chosen_tab) == "transcript", [tabbed, browser.execute_script(focus), browser.execute_script(chosen_tab)])
                # Given once: moved by the user afterwards, a later drawing — the window coming forward —
                # leaves it where they put it (#938, ines' mutant G).
                browser.execute_script("document.getElementById('rename').focus()")
                redrawn = browser.execute_script("const before = document.querySelector('#meeting .columns'); window.dispatchEvent(new Event('focus'));"
                                                 " return new Promise((done) => setTimeout(() => done(document.querySelector('#meeting .columns') !== before), 1500))")
                check("a first transcript cancelled, the focus then moved by the user: the page drawn again leaves it there",
                      given and redrawn and browser.execute_script(focus) == "rename", [given, redrawn, browser.execute_script(focus)])
                browser.set_window_size(size["width"], size["height"])
        finally:
            (WORK / "hold-hearing").unlink(missing_ok=True)
        browser.execute_script("return window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})", fresh.name, str(b))
        made = wait_for(browser, lambda b: (fresh / "transcript.jsonl").exists() and b.execute_script(idle), 15)
        check("then another model makes it whole at once", made and '"model":"ggml-tiny-b"' in (fresh / "transcript.jsonl").read_text())
        # « Annuler » on a meeting's page, another opened at once: that one's card, stopped from before and
        # offering to make it, takes no focus — the cancel gives its own meeting's (#938, ines' mutant H).
        stopped_before = meetings / "2026-11-13_18-10"
        left = meetings / "2026-11-13_18-12"
        session(stopped_before, now - dt.timedelta(minutes=28), 1, {"local.wav": 1000})
        session(left, now - dt.timedelta(minutes=26), 1, {"local.wav": 1000})
        held.unlink(missing_ok=True)
        (WORK / "hold-hearing").touch()
        try:
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", stopped_before.name)
            stopped = (wait_for(browser, lambda b: held.exists(), 15)
                       and browser.execute_script("return window.__TAURI__.core.invoke('making_cancelled', {name: arguments[0]}).then(() => true, () => false)", stopped_before.name)
                       and wait_for(browser, lambda b: b.execute_script(idle), 2))
            held.unlink(missing_ok=True)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", left.name)
            running = stopped and wait_for(browser, lambda b: held.exists(), 15)
            browser.execute_script(f"location.hash = '#/meeting/{left.name}'")
            offered = running and wait_for(browser, lambda b: b.execute_script("const c = document.getElementById('making-cancel'); return !!c && c.getClientRects().length > 0"), 10)
            if offered:
                press(browser, "making-cancel")
                browser.execute_script(f"location.hash = '#/meeting/{stopped_before.name}'")
            arrived = offered and wait_for(browser, lambda b: b.execute_script(
                "const s = document.getElementById('transcript-state'); return !!s && s.dataset.name === arguments[0] && !!document.getElementById('make-transcript')",
                stopped_before.name), 5)
            # Its stop read meanwhile, and the page painted again by it.
            focus = "return document.activeElement ? document.activeElement.id || document.activeElement.tagName : ''"
            settled = arrived and wait_for(browser, lambda b: b.execute_script(idle), 2)
            time.sleep(2)
            check("« Annuler » on one meeting's page, another opened at once: its « make it », stopped from before, takes no focus",
                  settled and browser.execute_script(focus) != "make-transcript", [stopped, offered, arrived, settled, browser.execute_script(focus)])
        finally:
            (WORK / "hold-hearing").unlink(missing_ok=True)
        # Written all the same after « Annuler » (the decider's decision, 2026-11-13): kept, being
        # whole, shown as written — never said stopped —, and nothing follows it: no notification,
        # no minutes made with the model the user was changing, though the settings chain them.
        finished = meetings / "2026-11-13_18-30"
        session(finished, now - dt.timedelta(minutes=20), 1, {"local.wav": 1000})
        held.unlink(missing_ok=True)
        (WORK / "summary-args").unlink(missing_ok=True)
        (WORK / "hold-hearing").touch()
        (WORK / "hold-hearing-finish").touch()
        notified = WORK / "notified-cancelled-finished"
        monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                                   stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
        try:
            time.sleep(0.5)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", finished.name)
            running = wait_for(browser, lambda b: held.exists(), 15)
            browser.execute_script(f"location.hash = '#/meeting/{finished.name}'")
            offered = running and wait_for(browser, lambda b: b.execute_script("const c = document.getElementById('making-cancel'); return !!c && c.getClientRects().length > 0"), 10)
            check("finishing all the same: « Annuler » on its page", offered)
            if offered:
                press(browser, "making-cancel")
                ended = wait_for(browser, lambda b: b.execute_script(idle), 3)
                whole = (finished / "transcript.jsonl").read_text() if (finished / "transcript.jsonl").exists() else ""
                check("written all the same after « Annuler »: kept whole", ended and '"type":"complete"' in whole, whole)
                time.sleep(3)
                stopped = browser.execute_script("const s = document.getElementById('making-stopped'); return s ? s.textContent : ''")
                check("written all the same: not said stopped on its page", stopped == "", stopped)
                check("written all the same: no minutes made after it, though the settings chain them",
                      not (WORK / "summary-args").exists() and not (finished / "minutes.md").exists())
                # Nor said to come: never left between the two steps, its page shows no bar (#938, ines' mutant J).
                barred = browser.execute_script("const m = document.getElementById('making'); return window.__TAURI__.core.invoke('makings')"
                                                ".then((k) => ({ bar: !!m && m.getClientRects().length > 0, between: k.between }))")
                check("written all the same: no summary said to come — no bar on its page, nothing between the two steps",
                      not barred["bar"] and finished.name not in barred["between"], barred)
                check("written all the same: no notification", "member=Notify" not in notified.read_text(), notified.read_text()[-300:])
        finally:
            monitor.terminate()
            (WORK / "hold-hearing").unlink(missing_ok=True)
            (WORK / "hold-hearing-finish").unlink(missing_ok=True)
        # Made again with its context, its summary following, and written all the same after « Annuler »: the
        # same by the redo's own path — no summary said to come, none made (#938, ines' mutant J).
        held.unlink(missing_ok=True)
        (WORK / "summary-args").unlink(missing_ok=True)
        (WORK / "hold-hearing").touch()
        (WORK / "hold-hearing-finish").touch()
        try:
            browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", finished.name)
            running = wait_for(browser, lambda b: held.exists(), 15)
            offered = running and wait_for(browser, lambda b: b.execute_script("const c = document.getElementById('making-cancel'); return !!c && c.getClientRects().length > 0"), 10)
            if offered:
                press(browser, "making-cancel")
            ended = offered and wait_for(browser, lambda b: b.execute_script(idle), 3)
            whole = (finished / "transcript.jsonl").read_text() if (finished / "transcript.jsonl").exists() else ""
            time.sleep(3)
            barred = browser.execute_script("const m = document.getElementById('making'); return window.__TAURI__.core.invoke('makings')"
                                            ".then((k) => ({ bar: !!m && m.getClientRects().length > 0, between: k.between }))")
            check("made again with its context, written all the same after « Annuler »: no summary said to come — no bar, nothing between the two steps —, none made",
                  ended and '"type":"complete"' in whole and not barred["bar"] and finished.name not in barred["between"]
                  and not (WORK / "summary-args").exists() and not (finished / "minutes.md").exists(), [offered, ended, barred])
        finally:
            (WORK / "hold-hearing").unlink(missing_ok=True)
            (WORK / "hold-hearing-finish").unlink(missing_ok=True)


def models_on_the_page(now: dt.datetime) -> None:
    """BW. D93: a summary waiting for its model — the transcript whole, none written — offers its list beside
    « Rédiger le compte rendu », which names it; a model chosen there starts nothing and is kept as the meeting's own,
    in its `models.json`. A version made has no list nor button in its line any more: D160 withdrew D93's criterion 5
    (the decider, 2026-12-06), its model chosen in Refaire's dialog (BD, which also holds D91's confidential meeting)."""
    print("BW. a summary waiting: its model a choice beside « Rédiger le compte rendu »; a version's line none (D93, D160)")
    # The person's own server, named in Settings; never asked here: nothing is made with it.
    here = "http://127.0.0.1:9/v1"
    data = WORK / "data-page-models"
    engine = own_engine(data)
    (data / "kitokey" / "models" / "ggml-tiny-page.bin").write_bytes(b"\0" * 16)
    model = WORK / "ggml-page-settings.bin"
    model.write_bytes(b"\0" * 16)
    # Settings name a service that transcribes: offered on a meeting's page, never on a confidential one's.
    named = (f'after = "nothing"\nreminder = false\nmodel = "{model}"\nminutes_provider = "{here}"\nminutes_model = "qwen3:14b"\n'
             'transcription_provider = "https://hears.example/v1"\ntranscription_model = "whisper-1"\n')
    meetings = WORK / "page-models"
    made, waiting, lost = (meetings / name for name in ("2026-10-18_12-00", "2026-10-18_13-00", "2026-10-18_14-00"))
    heard = ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-page-settings.bin","language":null,"context":null}\n'
             '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n'
             '{"type":"complete","duration":1.0,"made":"2026-10-18T12:30:00+02:00"}\n')
    written = ("---\ncontract: minutes/v1\nmade: 2026-10-18T12:40:00+02:00\nmodel: qwen3:14b\ncontext: null\n---\n\n"
               "## A\n\nLes minutes d'avant.\n\n## B\n\n## C\n")
    for folder in (made, waiting, lost):
        session(folder, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(heard)
    # Its own model by a service Settings no longer name: gone (D91).
    (lost / "models.json").write_text(json.dumps({"minutes": {"provider": "https://other.example/v1", "model": "gone-1"}}))
    (made / "minutes.md").write_text(written)
    (WORK / "summary-args").unlink(missing_ok=True)
    (WORK / "hearing-args").unlink(missing_ok=True)
    own = lambda folder: json.loads((folder / "models.json").read_text()) if (folder / "models.json").exists() else None
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null)"
    untouched = lambda: (made / "minutes.md").read_text() == written and not (WORK / "summary-args").exists() and not (WORK / "hearing-args").exists()
    # Each list of the page: where it sits, what it shows and offers, how it is named; the button beside it.
    lists = ("const at = (step) => { const s = document.getElementById(`page-${step}-model`); const b = document.getElementById(`page-${step}-do`);"
             " return s ? {line: s.parentElement.classList.contains('maker'), shown: s.options[s.selectedIndex]?.textContent,"
             " offered: [...s.options].map(o => o.textContent), label: s.getAttribute('aria-label'), seen: s.getClientRects().length > 0,"
             " go: b && b.getClientRects().length > 0 ? b.textContent : null, was: (() => { const w = document.getElementById(`page-${step}-was`);"
             " return w && w.getClientRects().length > 0 && b && w.getBoundingClientRect().bottom <= b.getBoundingClientRect().top ? w.textContent : null; })()} : null; };"
             " return {minutes: at('minutes'), transcription: at('transcription'), panel: document.querySelector('#meeting .redo') !== null}")
    pick = lambda b, step, said: Select(b.find_element(By.ID, f"page-{step}-model")).select_by_visible_text(said)
    window = Window(meetings, "fr_FR.UTF-8", named, env=engine)
    with window as browser:
        browser.set_window_size(1920, 900)
        # A version made: its line a chip, no list nor button of D93's to make it again (D160).
        browser.execute_script(f"location.hash = '#/meeting/{made.name}'")
        drawn = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == made.name
                         and len(b.find_elements(By.CSS_SELECTOR, "#meeting .maker")) == 2, 10)
        got = browser.execute_script(lists)
        check("a version made: no list nor button in its line, its model chosen in Refaire's dialog (D160 withdrawing D93's criterion 5)",
              drawn and got["minutes"] is None and got["transcription"] is None and untouched(), got)
        # The meeting's own model gone: Settings' shown in its place, the one gone not offered (D91, D225).
        browser.execute_script(f"location.hash = '#/meeting/{lost.name}'")
        shown = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == lost.name
                         and (b.execute_script(lists)["minutes"] or {}).get("shown") == "Qwen3 14b, via 127.0.0.1:9", 10)
        got = browser.execute_script(lists)["minutes"] or {}
        own_said = model_said(browser, LLM_MODEL)
        check("a summary waiting, the meeting's own model gone: Settings' shown in its list, the one gone not offered (D225)",
              shown and got.get("offered") == [own_said, "Qwen3 14b, via 127.0.0.1:9"], got)
        # A summary waiting for its model: the list beside « Rédiger le compte rendu », which names it.
        (WORK / "summary-args").unlink(missing_ok=True)
        browser.execute_script(f"location.hash = '#/meeting/{waiting.name}'")
        asked = lambda b: b.find_element(By.ID, "make-minutes").text if b.find_elements(By.ID, "make-minutes") else None
        offered = wait_for(browser, lambda b: (b.execute_script(lists)["minutes"] or {}).get("shown") == "Qwen3 14b, via 127.0.0.1:9"
                           and asked(b) == "Rédiger le compte rendu avec Qwen3 14b", 10)
        got = browser.execute_script(lists)["minutes"]
        check("a summary waiting: its list beside « Rédiger le compte rendu », Settings' model shown, Kitokey's own engine offered, the button naming it (D219)",
              offered and got["seen"] and got["offered"] == [own_said, "Qwen3 14b, via 127.0.0.1:9"], (got, asked(browser)))
        pick(browser, "minutes", own_said)
        kept = wait_for(browser, lambda b: asked(b) == f"Rédiger le compte rendu avec {own_said}"
                        and own(waiting) == {"minutes": {"provider": LLM_MARKER, "model": LLM_MODEL}}, 5)
        check("a summary waiting, another model chosen: kept for the meeting, nothing made, the button naming it",
              kept and browser.execute_script(idle) and not (waiting / "minutes.md").exists() and not (WORK / "summary-args").exists(),
              (asked(browser), own(waiting)))
        press(browser, "make-minutes")
        wrote = wait_for(None, lambda _: (waiting / "minutes.md").exists() and LLM_MODEL in (WORK / "summary-args").read_text()
                         and BY_OWN_ENGINE.search((WORK / "summary-args").read_text()) is not None, 15)
        check("« Rédiger le compte rendu », that model named, makes it with Kitokey's own engine, on this computer (D219)", wrote,
              (WORK / "summary-args").read_text() if (WORK / "summary-args").exists() else None)
        wait_for(browser, lambda b: b.execute_script(idle), 15)


def fetch_shown_in_place(now: dt.datetime) -> None:
    """FP. D174, criterion 1: a model not yet on the machine, its button pressed becomes its own determinate progress — a
    bar and a percentage, a progressbar with its value (axe-core) — its box unmoved (± 1 px, read while it comes); the
    fetch cut by the server (the coordinator's reading of 2026-12-13: « cancelled » is a fetch interrupted or failed,
    no « Annuler » added), the same button back with its verb, in its box, the focus on it; the fetch whole, the
    progress gone. Criterion 2: the label a short verb, the size a caption beside it, never in the label."""
    # D222: the control D218 drew — pictogram, size alone beside, « Annuler » while it comes —, the sidebar's line while
    # it comes and once stopped, « Reprendre » there; the model on disk deleted from Settings' list after a confirmation.
    print("FP. a model's download shown where it is pressed: the button its own progress, its verb back when cut (D174)")
    served, whole = WORK / "served-in-place", os.urandom(300_000)
    served.mkdir()
    (served / "model.bin").write_bytes(whole)
    cut = {"on": True}

    # 30 kB every 0.3 s; while `cut` holds, the connection is closed after four chunks, the file short of its length.
    class Slow(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(served), **kwargs)

        def log_message(self, *_):
            pass

        def copyfile(self, source, sink):
            sent = 0
            while chunk := source.read(30_000):
                if cut["on"] and sent == 4:
                    self.close_connection = True
                    return
                sink.write(chunk)
                sink.flush()
                sent += 1
                time.sleep(0.3)

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Slow)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    host = f"127.0.0.1:{server.server_address[1]}"
    meetings, data = WORK / "fetch-in-place", WORK / "data-fetch-in-place"
    meetings.mkdir()
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_MODEL_PUBLISHED=f"http://{host}/model.bin 300000 {hashlib.sha256(whole).hexdigest()}")
    read = ("const e = document.querySelector('#model-state #model-fetch'); if (!e) return null; const r = e.getBoundingClientRect();"
            " return {tag: e.tagName.toLowerCase(), role: e.getAttribute('role'), now: e.getAttribute('aria-valuenow'),"
            " share: e.querySelector('.share')?.textContent ?? '', bar: !!e.querySelector('.done'), text: e.textContent.trim(),"
            " box: [r.x + scrollX, r.y + scrollY, r.width, r.height], focused: document.activeElement === e,"
            " cancel: document.getElementById('model-fetch-cancel')?.getAttribute('aria-label') ?? null, side: side(), drawn: drawn()};"
            " function side() { const s = document.getElementById('engines-arriving'); if (!s?.offsetParent) return null; const by = (n) => document.getElementById(n?.getAttribute('aria-describedby') ?? '')?.textContent ?? null;"
            " return [s.innerText, s.title, by(s), by(document.getElementById('engines-cancel'))] }"
            " function drawn() { const s = document.getElementById('engines-arriving'), what = s?.querySelector('.what'); if (!what) return null;"
            " return [getComputedStyle(s).backgroundColor, getComputedStyle(s.closest('.sidebar')).backgroundColor, getComputedStyle(what).animationName] }")
    with window as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = '#/settings/listening'")
        offered = wait_for(browser, lambda b: b.execute_script(read), 10)
        rest = browser.execute_script(read) or {}
        caption = browser.execute_script("return document.getElementById('model-fetch-from')?.textContent ?? ''")
        slot = browser.execute_script("const s = document.querySelector('#model-state .fetch-slot'); return s && [s.getAttribute('aria-hidden'), s.tabIndex, s.childElementCount]")
        check("D174 c2: the model's button a short verb, no size in it; its size a caption beside it",
              offered and rest.get("text") == "Télécharger" and not re.search(r"\d", rest.get("text", "")) and caption.startswith("300 ko"), (rest, caption))
        mark = browser.execute_script("return !!document.querySelector('#model-state #model-fetch svg[data-icon=\"download\"]')")
        check("D222 c1: the control D218 drew — its pictogram and verb, the size alone beside it: no host, address nor file name",
              mark and caption.strip() == "300 ko" and rest.get("side") is None, (mark, caption, rest.get("side")))
        check("D222 c1: at rest the × slot kept so the box never moves (D174), empty and inert: hidden from assistive technologies, no focus stop",
              slot == ["true", -1, 0], slot)
        browser.execute_script("window.apart = []; const s = document.getElementById('engines-arriving'); new MutationObserver(() => { const bar = document.querySelector('#model-state #model-fetch')?.getAttribute('role') === 'progressbar'; if (bar !== (s.dataset.kind === 'coming')) window.apart.push([bar, s.innerText]) }).observe(s, {childList: true})")
        browser.execute_script("const e = document.querySelector('#model-state #model-fetch'); e.focus(); e.click()")
        seen, found, start = [], None, time.monotonic()
        while time.monotonic() < start + 8:
            got = browser.execute_script(read)
            if got and got["role"] == "progressbar":
                seen.append(got)
                if found is None:
                    found = axe_violations(browser)
            elif seen:
                break
            time.sleep(0.2)
        moved = [s["box"] for s in seen if any(abs(a - b) > 1 for a, b in zip(s["box"], rest.get("box", [])))]
        check("D174 c1: pressed, the same button is its own determinate progress — a bar, a percentage, a value — its box unmoved (± 1 px)",
              bool(seen) and all(s["bar"] and re.search(r"\d+\s?%", s["share"]) and s["now"] is not None for s in seen) and moved == [],
              {"seen": seen[:3], "moved": moved[:3], "rest": rest})
        check("D174 c1: the progress coming, axe-core finds a progressbar with its value and no violation of WCAG 2.2 A and AA", found == [], found)
        check("D222 c1: while it comes, « Annuler » beside its box, an icon button named so", bool(seen) and all(s["cancel"] == "Annuler" for s in seen), seen[:3])
        check("D222 c3: while it comes, the sidebar says the engines being made ready and how far, and that recording already works",
              (wrong := [s["side"] for s in seen if not (s["side"] and "Préparation des moteurs" in s["side"][0] and re.search(r"\d+\s?%", s["side"][0]) and s["side"][1] == "Vous pouvez déjà enregistrer.")]) == [] and bool(seen), wrong)
        check("D222 c3: that recording already works is the line's description and its « Annuler »'s, said to a keyboard and a screen reader, not on hover alone",
              (wrong := [s["side"] for s in seen if (s["side"] or [])[2:] != ["Vous pouvez déjà enregistrer."] * 2]) == [] and bool(seen), wrong)
        check("D222 c3: the sidebar's line on a ground of its own, its words never faded (D218's screen 9)",
              bool(seen) and all(s["drawn"] and s["drawn"][0] != s["drawn"][1] and s["drawn"][2] == "none" for s in seen), [s["drawn"] for s in seen[:3]])
        back = wait_for(browser, lambda b: (lambda g: g and g["tag"] == "button" and g["role"] is None)(b.execute_script(read)), 15)
        after = browser.execute_script(read) or {}
        check("D222 c3: the fetch cut, the sidebar's line and the card change together, never one still coming beside the other stopped", browser.execute_script("return window.apart") == [], browser.execute_script("return window.apart"))
        check("D174 c1: the fetch cut by the server, the same button back with its verb, in its box (± 1 px), the focus on it",
              back and after.get("text") == "Télécharger" and after.get("focused")
              and all(abs(a - b) <= 1 for a, b in zip(after.get("box", []), rest.get("box", []))), (after, rest))
        cut["on"] = False
        browser.execute_script("const e = document.querySelector('#model-state #model-fetch'); e.focus(); e.click()")
        coming = wait_for(browser, lambda b: (b.execute_script(read) or {}).get("cancel") is not None, 10)
        browser.execute_script("document.getElementById('model-fetch-cancel')?.click()")
        back = wait_for(browser, lambda b: (lambda g: g and g["tag"] == "button" and g["role"] is None)(b.execute_script(read)), 10)
        after = browser.execute_script(read) or {}
        parts = sorted(str(f.relative_to(data)) for f in data.rglob("*") if f.is_file() and f.stat().st_size and "model" in f.name)
        check("D222 c1: « Annuler » pressed, the fetch stops, the same button back with its verb, the focus on it, nothing of it kept",
              coming and back and after.get("text") == "Télécharger" and after.get("focused") and parts == [], (after, parts))
        stopped = wait_for(browser, lambda b: b.execute_script(
            "const s = document.getElementById('engines-arriving'), r = document.getElementById('engines-resume');"
            " return s?.offsetParent && r && s.innerText.includes('Téléchargement arrêté') && r.textContent.trim() === 'Reprendre'"), 10)
        check("D222 c3: the download stopped, the sidebar says so and offers « Reprendre »", stopped,
              browser.execute_script("return document.getElementById('engines-arriving')?.outerHTML ?? null"))
        browser.execute_script("document.getElementById('engines-resume')?.click()")
        ended = wait_for(browser, lambda b: b.execute_script(read) is None, 20)
        check("D174 c1, D222 c3: resumed from the sidebar, the fetch whole, the progress gone, nothing offered again, the sidebar's line gone",
              ended and browser.execute_script("return !document.getElementById('engines-arriving')?.offsetParent"), browser.execute_script(read))
        # D222 c2: the model now on disk and in use, deleted from Settings' list once confirmed.
        # Reached as a person reaches it: the list is under « Sur cet ordinateur », unfolded.
        press(browser, "transcription-here")
        press(browser, "offered-toggle")
        seen = wait_for(browser, lambda b: b.execute_script("return document.querySelector('#offered .delete')?.getClientRects().length > 0"), 5)
        row = ("const r = [...document.querySelectorAll('#offered li[data-offered]')].find(r => r.querySelector('.delete')); if (!r) return null;"
               " const d = r.querySelector('.delete'); return {file: r.dataset.offered, name: d.getAttribute('aria-label'), size: r.querySelector('.state').innerText,"
               " used: !!r.querySelector('.chip'), text: r.innerText}")
        held = wait_for(browser, lambda b: b.execute_script(row), 10)
        on_disk = browser.execute_script(row) or {}
        check("D222 c2: the model on disk its size, « Utilisé » and a delete button named for it, shown, no host", held and seen and on_disk["used"]
              and "300 ko" in on_disk["size"] and on_disk["name"].startswith("Supprimer") and "127.0.0.1" not in on_disk["text"], on_disk)
        browser.find_element(By.CSS_SELECTOR, "#offered .delete").click()
        asked = wait_for(browser, lambda b: b.execute_script("return document.querySelector('dialog[open]') !== null"), 5)
        dialog = browser.execute_script(
            "const d = document.querySelector('dialog[open]'); return d && {title: d.querySelector('h2').textContent, says: d.querySelector('p').textContent,"
            " focused: document.activeElement?.dataset.role ?? null, yes: d.querySelector('.actions .destructive')?.textContent ?? null}") or {}
        check("D222 c2: « Supprimer » asks first: its title and size freed, the recommended model said to be waited for, never to take its own place, « Annuler » focused, its button destructive",
              asked and dialog.get("title", "").startswith("Supprimer ") and "300 ko" in dialog.get("says", "") and "attendront son téléchargement" in dialog.get("says", "") and "Recommandé" not in dialog.get("says", "")
              and dialog.get("focused") == "cancel" and dialog.get("yes") == "Supprimer", dialog)
        # Refused by the system: a whole sentence where the size was, the file kept, the focus on its button.
        folder = next(f.parent for f in data.rglob(on_disk["file"]))
        folder.chmod(0o555)
        try:
            browser.find_element(By.CSS_SELECTOR, "dialog[open] .actions .destructive").click()
            refused = wait_for(browser, lambda b: "Impossible de supprimer" in b.execute_script(row)["size"], 5)
        finally:
            folder.chmod(0o755)
        at = browser.execute_script("return document.activeElement?.id")
        check("D222 c2: a deletion the system refuses says so and to check the folder, never « not installed »; the file kept, the focus on its button",
              refused and "vos droits" in browser.execute_script(row)["size"] and (folder / on_disk["file"]).is_file() and at == f"delete-{on_disk['file']}",
              (browser.execute_script(row), at))
        browser.find_element(By.CSS_SELECTOR, "#offered .delete").click()
        wait_for(browser, lambda b: b.execute_script("return document.querySelector('dialog[open]') !== null"), 5)
        browser.find_element(By.CSS_SELECTOR, "dialog[open] .actions .destructive").click()
        gone = wait_for(browser, lambda b: not any(f.is_file() and f.name == on_disk.get("file") for f in data.rglob("*")), 5)
        offered_again = wait_for(browser, lambda b: b.execute_script(
            f"return !!document.querySelector('#offered li[data-offered=\"{on_disk.get('file')}\"] svg[data-icon=\"download\"]')"
            " || !!document.querySelector('#model-state #model-fetch')"), 10)
        check("D222 c2: confirmed, the file leaves the disk and its download is offered again", gone and offered_again, on_disk.get("file"))
    server.shutdown()
