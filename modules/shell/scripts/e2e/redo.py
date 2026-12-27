"""The window's e2e: redo (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_themed, shot_themed
from e2e.page import PAGE_SETTLED, REDO_DIALOG, choose, chosen, face_plain, model_said, model_used, press, redo_choose, redo_closed, redo_open, redo_warned, typed
from e2e.report import check, page_said
from e2e.standins import LLM_MARKER, LLM_MODEL, MINUTES_MODELS, OTHER_MODEL, SMALLER_MODEL, WORK, own_engine, transcribing
from e2e.window import Window, session, wait_for


class ServiceAnswer(http.server.BaseHTTPRequestHandler):
    """An online service stood in: its public lists of models, and a key checked against `accepted`."""
    accepted = "sk-stand-in-good"
    # The times its list of transcription models was asked.
    listed: list[str] = []

    def do_GET(self):
        key = (self.headers.get("authorization") or "").removeprefix("Bearer ")
        # The lists of models are public, as OpenRouter's are; a key given is checked.
        if key != self.accepted and (key or "/models" not in self.path):
            status, body = 401, {"error": {"message": "Invalid credentials", "code": 401}}
        elif self.path.endswith("/key"):
            status, body = 200, {"data": {"label": "stand-in"}}
        elif self.path.endswith("/audio/transcriptions/models"):
            self.listed.append(self.path)
            status, body = 200, transcribing("openai/whisper-large-v3-turbo", "openai/whisper-large-v3")
        elif self.path.endswith("/models"):
            status, body = 200, {"data": [{"id": "anthropic/claude-sonnet-4-5"}, {"id": "openai/gpt-4o-mini"}, {"id": "mistralai/mistral-7b-instruct:free"}]}
        else:
            status, body = 404, {}
        raw = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("content-length", str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def log_message(self, *_):
        pass


def redo_by_the_keyboard(browser, named: dict[str, str], arrowed: list[str], what: str) -> None:
    """Refaire's dialog used by the keyboard alone, from its checked card: Tab, then Shift+Tab, stop at each control of
    `named` in turn — its id and its name as said — and come round, the two cards one stop as a radio group is (WAI-ARIA
    APG); the arrows go to the other card, `arrowed`, and back. axe finds nothing, in the light theme and in the dark."""
    shown = "const e = document.getElementById(arguments[0]); return !!e && e.getClientRects().length > 0"
    wait_for(browser, lambda b: all(b.execute_script(shown, one) for one in named), 5)  # the formats come after it opens
    at = ("const e = document.activeElement; if (!e?.closest('dialog.redo-dialog[open]')) return ['out of the dialog', e?.id || e?.tagName];"
          " return [e.id, e.labels?.length ? (e.labels[0].querySelector('.name') ?? e.labels[0]).textContent.trim() : (e.getAttribute('aria-label') ?? e.textContent).trim()]")
    start = browser.execute_script(at)
    stops = [[one, name] for one, name in named.items() if one == start[0] or one != arrowed[0]]
    turn = stops.index(start) if start in stops else 0
    for back in (False, True):
        reached = []
        for _ in stops:
            keys = ActionChains(browser)
            (keys.key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT) if back else keys.send_keys(Keys.TAB)).perform()
            reached.append(browser.execute_script(at))
        due = stops[turn + 1:] + stops[:turn + 1]
        check(f"{what}, {'Shift+Tab' if back else 'Tab'} alone: every control reached in turn and named, round to the checked card, no stop on nothing (WCAG 2.1.1, 2.4.3, 4.1.2)",
              reached == ([*reversed(due[:-1]), start] if back else due), [start, reached])
    browser.execute_script("document.querySelector('dialog.redo-dialog[open] input[type=radio]:checked').focus()")
    moved = []
    for key in (Keys.ARROW_UP, Keys.ARROW_DOWN):
        ActionChains(browser).send_keys(key).perform()
        moved.append([*browser.execute_script(at), browser.execute_script("return document.activeElement.checked")])
    check(f"{what}, the arrows: the card gone to is checked and named, one not to be chosen never is, and back",
          moved == [[one, named[one], True] for one in arrowed], moved)
    found = {theme: axe_themed(browser, theme) for theme in ("light", "dark")}
    check(f"{what}: no violation of axe's WCAG 2.2 A and AA rules, light and dark", found == {"light": [], "dark": []}, found)


def redo_says_what_is_wrong(now: dt.datetime) -> None:
    """CI. D113, criterion 3, in « Refaire ▾ »'s dialog since D121 (criterion 3): « Refaire la transcription » with
    Settings' model missing, or the meeting's folder not writable — the dialog stays, its button back, and it says
    which is wrong and what to do, never a setting the user did not touch (#771); the dialog open, the window
    crossing 840 px either way — the dialog, its choice and the focus stay (#777). In French."""
    print("CI. Refaire's dialog: what is wrong said in it, its button back; open across the 840 px break, it stays as it was (D113, D121)")
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.minutes_waiting.length === 0 && m.transcripts_waiting.length === 0)")
    # The warnings shown in the dialog: the models' line, empty, is hidden (s113cok).
    note = ("const p = document.querySelector('dialog.redo-dialog[open]'); if (!p) return null;"
            " const go = document.getElementById('redo-dialog-do');"
            " return [!!go && !go.disabled, [...p.querySelectorAll('.note.warn')].filter((n) => n.getClientRects().length).map((n) => n.textContent)]")
    model = WORK / "redo-wrong-model.bin"
    model.write_bytes(b"\0" * 16)
    for case, settings_model, read_only in (("Settings' model missing", WORK / "redo-wrong-missing.bin", False),
                                            ("the meeting's folder not writable", model, True)):
        meetings = WORK / f"redo-wrong-{'model' if not read_only else 'folder'}"
        meeting = meetings / "2026-10-18_12-00"
        session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
        settings = f'after = "nothing"\nreminder = false\nmodel = "{settings_model}"\n'
        try:
            with Window(meetings, "fr_FR.UTF-8", settings) as browser:
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
                wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.execute_script(idle), 15)
                if read_only:
                    meeting.chmod(0o555)
                redo_open(browser, "transcription")
                press(browser, "redo-dialog-do")
                told = wait_for(browser, lambda b: (b.execute_script(note) or [False, []])[1], 10)
                got = browser.execute_script(note) or [False, []]
                check(f"{case}: Refaire's dialog stays, its button back, and it says what is wrong and what to do, never « Non enregistré » (#771)",
                      told and got[0] and len(got[1]) == 1 and got[1][0].startswith("Pas refait\u00a0: ") and "Non enregistré" not in got[1][0], got)
        finally:
            meeting.chmod(0o755)
    # #777: open, another engine checked and the focus on it; the window crosses 840 px both ways.
    meetings = WORK / "redo-break"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    state = ("const p = document.querySelector('dialog.redo-dialog'), s = p?.querySelector('input[type=radio]:checked');"
             " return [!!p && p.open && p.getClientRects().length > 0, s ? s.value : null,"
             " document.activeElement === s, p ? p.dataset.kept ?? null : null]")
    with Window(meetings, "fr_FR.UTF-8", f'after = "nothing"\nreminder = false\nmodel = "{model}"\n') as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.execute_script(idle), 15)
        redo_open(browser, "transcription")
        # The last card checked, then marked: a dialog drawn anew would come without the mark.
        browser.execute_script("const p = document.querySelector('dialog.redo-dialog[open]'); const r = [...p.querySelectorAll('input[type=radio]:enabled')].at(-1);"
                               " r.click(); r.focus(); p.dataset.kept = 'yes'")
        before = browser.execute_script(state)
        for width, side in ((830, "narrowed below 840 px"), (1100, "widened again")):
            browser.set_window_size(width, 800)
            time.sleep(1.5)
            after = browser.execute_script(state)
            check(f"Refaire's dialog open, the window {side}: the dialog, its choice and the focus stay as they were (#777)",
                  before[0] and after == before, [before, after])


def redo_says_what_follows(now: dt.datetime) -> None:
    """CG. D113, criterion 1, as the decider settled it on 2026-11-18 (#804: the summary is kept), in « Refaire ▾ »'s
    dialog since D121: « Refaire la transcription » opened starts nothing; its one button names the transcript, never
    the summary, nor an engine (D121, criterion 3, over D113's « and its model »); where the meeting has a summary, the
    dialog says it is kept; the context's button names what it starts — the transcript, and the
    summary after it when one follows; Escape and « Annuler » leave everything as it was; pressed, the
    transcript alone is made again, its summary kept as it was. In French and in English."""
    print("CG. Refaire's dialog starts nothing; it makes the transcript alone, the summary kept and said so; the context's button names what it starts (D113, D121)")
    words_of = {
        "fr": {"do": "Refaire la transcription", "summary": "compte rendu",
               "both": "Refaire la transcription et le compte rendu", "alone": "Refaire la transcription",
               "keeps": "Le compte rendu actuel est gardé\u202f; refaites-le ensuite si besoin.",
               "note": "La transcription actuelle est gardée comme version précédente."},
        "en": {"do": "Write the transcript again", "summary": "summary",
               "both": "Write the transcript and the summary again", "alone": "Write the transcript again",
               "keeps": "The current summary is kept; write it again afterwards if needed.",
               "note": "The current transcript is kept as a previous version."},
    }
    model = WORK / "redo-follows-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "nothing"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.minutes_waiting.length === 0 && m.transcripts_waiting.length === 0)")
    panel = ("const p = document.querySelector('dialog.redo-dialog[open]'); if (!p) return null;"
             " const go = document.getElementById('redo-dialog-do'), note = document.getElementById('redo-dialog-note'),"
             " kept = document.getElementById('redo-dialog-keeps-minutes');"
             " return [go ? go.textContent : null, note ? note.textContent : null, p.querySelector('h2').textContent, kept ? kept.textContent : null]")
    hearing, writing = WORK / "hearing-args", WORK / "summary-args"
    for language, short in (("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")):
        said = words_of[short]
        meetings = WORK / f"redo-follows-{short}"
        both, alone = meetings / "2026-10-18_12-00", meetings / "2026-10-18_13-00"
        for folder in (both, alone):
            session(folder, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
            (folder / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
        (both / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-18T13:00:00+02:00\nprovider: local\nmodel: mistral\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
        with Window(meetings, language, settings) as browser:
            for meeting, summarised, what in ((both, True, "with a summary"), (alone, False, "without one")):
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
                wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.execute_script(idle), 15)
                hearing.unlink(missing_ok=True)
                writing.unlink(missing_ok=True)
                summary = lambda: (meeting / "minutes.md").read_bytes() if (meeting / "minutes.md").exists() else None
                summary_before = summary()
                redo_open(browser, "transcription")
                opened = wait_for(browser, lambda b: b.execute_script(panel) is not None, 5)
                time.sleep(1.5)
                got = browser.execute_script(panel) or [None, None, None, None]
                quiet = not hearing.exists() and not writing.exists()
                named = got[0] == said["do"] and said["summary"] not in got[0]
                check(f"{short}, {what}: Refaire's dialog opened starts nothing; its button names the transcript, never the summary nor an engine (D113, D121)",
                      opened and quiet and named and got[1] == said["note"] and got[2] == said["alone"], [got, quiet])
                check(f"{short}, {what}: " + ("the dialog says the summary is kept (D113, the decider 2026-11-18)" if summarised else "no summary, none said kept (D113)"),
                      got[3] == (said["keeps"] if summarised else None), got[3])
                # Settings make none after a transcript: the context's button names the summary only where there is one.
                context = browser.execute_script("const c = document.getElementById('context-redo'); return c ? c.textContent : null")
                check(f"{short}, {what}: the context's button names what it starts (D113)",
                      context == (said["both"] if summarised else said["alone"]), context)
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                closed = wait_for(browser, lambda b: b.execute_script(panel) is None, 3)
                time.sleep(1)
                check(f"{short}, {what}: Escape closes the dialog, nothing started (D113)",
                      closed and not hearing.exists() and not writing.exists(), [closed, hearing.exists(), writing.exists()])
                # « Annuler » as Escape (ines' pre-read: only Escape was pinned): the panel closed, nothing started.
                redo_open(browser, "transcription")
                reopened = wait_for(browser, lambda b: b.execute_script(panel) is not None, 5)
                if reopened:
                    press(browser, "redo-dialog-cancel")
                shut = reopened and wait_for(browser, lambda b: b.execute_script(panel) is None, 3)
                time.sleep(1)
                check(f"{short}, {what}: « Annuler » closes the dialog, nothing started (D113)",
                      shut and not hearing.exists() and not writing.exists(), [reopened, shut, hearing.exists(), writing.exists()])
                redo_open(browser, "transcription")
                press(browser, "redo-dialog-do")
                heard = wait_for(None, lambda b: hearing.exists(), 15)
                done = heard and wait_for(browser, lambda b: b.execute_script(idle), 20)
                time.sleep(1)
                check(f"{short}, {what}: pressed, the transcript alone is made again, no summary written, the one there kept as it was (D113)",
                      heard and done and not writing.exists() and summary() == summary_before, [heard, done, writing.exists(), summary() == summary_before])


def redo_from_the_bar(now: dt.datetime) -> None:
    """DC. D160 (after D121, criterion 3): each card's « Refaire… » opens a dialog of the page (D120) set to that card's
    step, with D122's engine card for the meeting, the meeting's own choice checked, « Par défaut » being Settings'; its
    button names the making, never an engine; Escape keeps everything as it was, the focus back on that card's
    « Refaire… »; another engine chosen is kept for the meeting and the making starts."""
    print("DC. each card's « Refaire… »: a dialog set to its step, with the engine card (D160, D121, D122)")

    # Settings' minutes by the person's own server on this computer; Kitokey's own engine, its model here, beside it (D219).
    base = "http://127.0.0.1:9"
    engine = own_engine(WORK / "data-redo-bar")
    named = f'after = "nothing"\nreminder = false\nminutes_provider = "{base}/v1"\nminutes_model = "qwen3:14b"\n'
    meetings = WORK / "redo-bar"
    meeting = meetings / "2026-10-19_12-00"
    session(meeting, now - dt.timedelta(hours=1), 3, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    minutes = "---\ncontract: minutes/v1\nmodel: qwen3:14b\ncontext: null\n---\n\n## A\n\nLes minutes d'avant.\n\n## B\n\n## C\n"
    (meeting / "minutes.md").write_text(minutes)
    (WORK / "summary-args").unlink(missing_ok=True)
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null)"
    untouched = lambda: (meeting / "minutes.md").read_text() == minutes and not (WORK / "summary-args").exists()  # noqa: E731
    dialog = ("const d = document.querySelector('dialog[open]'); if (!d) return null; const cards = d.querySelector('fieldset.engine-cards');"
              " return {modal: d.matches(':modal'), title: d.querySelector('h2')?.textContent ?? '', job: cards?.dataset.job ?? null,"
              " names: cards ? [...cards.querySelectorAll('.engine-card')].map((c) => c.textContent.trim()) : [],"
              " checked: cards?.querySelector('input[type=radio]:checked')?.value ?? null,"
              " go: [...d.querySelectorAll('.actions button')].map((b) => b.textContent.trim())}")
    with Window(meetings, "fr_FR.UTF-8", named, env=engine) as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-redo"), 10)
        time.sleep(0.5)
        at = lambda: browser.execute_script("return document.activeElement?.id ?? null")  # noqa: E731
        keys = lambda *k: ActionChains(browser).send_keys(*k).perform()  # noqa: E731
        # The summary's card's « Refaire… » by the keyboard: Enter opens its dialog, the focus on the meeting's own
        # choice (WCAG 2.4.3).
        browser.execute_script("document.getElementById('minutes-redo').focus()")
        keys(Keys.ENTER)
        opened = wait_for(browser, lambda b: b.execute_script(dialog), 5)
        check("Enter on the summary's « Refaire… »: its dialog, the focus on the meeting's own choice (D160, WCAG 2.4.3)",
              bool(opened) and browser.execute_script("return document.activeElement?.matches('dialog[open] input[type=radio]:checked') ?? false"),
              [bool(opened), browser.execute_script("return document.activeElement?.outerHTML?.slice(0, 120)")])
        got = browser.execute_script(dialog) or {}
        check("« Refaire le compte rendu… »: a dialog of the page, modal, the engine card to write, Settings' own checked, its button naming the making, never an engine (D121, D122)",
              bool(opened) and got.get("modal") is True and got.get("title") == "Refaire le compte rendu" and got.get("job") == "write"
              and got.get("checked") == "online" and got.get("go") == ["Annuler", "Refaire le compte rendu"]
              and any(name.startswith("Sur cet ordinateur") for name in got.get("names", [])), got)
        if not opened:
            return
        # Read once the checked card's transition has ended: mid-way its colours are neither's (e117708, a contrast).
        wait_for(browser, lambda b: b.execute_script("return document.getAnimations().every((a) => a.playState !== 'running')"), 3)
        redo_by_the_keyboard(browser, {"redo-engine-here": "Sur cet ordinateur", "redo-here-change": "Changer de modèle", "redo-engine-online": "Service en ligne ou votre serveur",
                                       "redo-online-change": "Changer de modèle", "redo-format": "Format", "redo-dialog-cancel": "Annuler",
                                       "redo-dialog-do": "Refaire le compte rendu"}, ["redo-engine-here", "redo-engine-online"], "the dialog open, a service set up")
        shot_themed(browser, "dc-redo-minutes-fr-light", "light")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        closed = wait_for(browser, lambda b: b.execute_script(dialog) is None, 3)
        check("Escape: everything as it was, nothing kept for the meeting, nothing made, the focus back on the card's « Refaire… » (D160)",
              closed and not (meeting / "models.json").exists() and untouched() and browser.execute_script(idle)
              and browser.execute_script("return document.activeElement?.id") == "minutes-redo",
              [closed, (meeting / "models.json").exists(), browser.execute_script("return document.activeElement?.id")])
        press(browser, "minutes-redo")
        wait_for(browser, lambda b: b.execute_script(dialog), 5)
        browser.execute_script("const d = document.querySelector('dialog[open]');"
                               " [...d.querySelectorAll('.engine-card')].find((c) => c.textContent.includes('Sur cet ordinateur')).querySelector('input[type=radio]').click()")
        made = browser.execute_script("return document.getElementById('minutes-state')?.dataset.made")
        browser.execute_script("const d = document.querySelector('dialog[open]'); [...d.querySelectorAll('.actions button')].find((b) => b.textContent.trim() === 'Refaire le compte rendu').click()")
        started = wait_for(browser, lambda b: (WORK / "summary-args").exists() and (meeting / "models.json").exists(), 15)
        kept = (meeting / "models.json").read_text() if (meeting / "models.json").exists() else ""
        check("another engine chosen: kept for the meeting, the making started, the dialog closed (D121, D93)",
              started and LLM_MARKER in kept and browser.execute_script(dialog) is None, [started, kept])
        wait_for(browser, lambda b: b.execute_script(idle), 30)
        # The minutes written, the page drawn again: the focus still on the card's « Refaire… » (#1337, D160).
        redrawn = wait_for(browser, lambda b: (meeting / "minutes.md").read_text() != minutes and at() == "minutes-redo"
                           and b.execute_script("return document.getElementById('minutes-state')?.dataset.made") != made, 10)
        check("the making done and the page drawn again, the focus still on the card's « Refaire… » (WCAG 2.4.3)", bool(redrawn), at())
        press(browser, "minutes-redo")
        reopened = wait_for(browser, lambda b: b.execute_script(dialog), 5) and browser.execute_script(dialog)
        # Opened again once another engine is kept: the focus on that choice, not on the first card (the verifier's
        # mutant m6 on #1337: « Par défaut » is both the first card and the first choice, so only this tells them apart).
        focused = browser.execute_script("const a = document.activeElement; return a?.matches('dialog[open] input[type=radio]:checked')"
                                         " ? a.closest('.engine-card')?.textContent.trim() ?? '' : a?.outerHTML?.slice(0, 120) ?? null")
        check("« Refaire le compte rendu… » opened again: the engine kept for the meeting checked, the focus on it (WCAG 2.4.3)",
              bool(reopened) and reopened.get("checked") == "here" and "Sur cet ordinateur" in (focused or ""), [reopened, focused])
        # A making written while the dialog is open: no redraw under it, « Refaire… » kept to come back to (#1337).
        # Written once the dialog is open: a reading between the press and the dialog drew the page again, as it
        # should, and took the node kept before (#1576, a probe: a read 40 ms after the press, the dialog at 144 ms).
        browser.execute_script("const n = arguments[0]; window.backTo = document.getElementById('minutes-redo'); const real = window.__TAURI__.core;"
                               " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'makings'"
                               " ? real.invoke(asked, ...rest).then((m) => ({ ...m, made: { ...m.made, [n]: (m.made[n] ?? 0) + 7 } }))"
                               " : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };", meeting.name)
        time.sleep(3.5)  # two of the header's readings (1.5 s)
        under = browser.execute_script("return [window.backTo.isConnected, !!document.querySelector('dialog[open]')]")
        keys(Keys.ESCAPE)
        wait_for(browser, lambda b: b.execute_script(dialog) is None, 3)
        check("a making read while the dialog is open: the page not drawn under it, Escape back on the card's « Refaire… »",
              under == [True, True] and at() == "minutes-redo", [under, at()])
        browser.execute_script("window.restore()")
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('minutes-redo') !== window.backTo"), 5)
        press(browser, "transcript-redo")
        wait_for(browser, lambda b: b.execute_script(dialog), 5)
        got = browser.execute_script(dialog) or {}
        loses = "const w = document.getElementById('redo-dialog-loses-corrections'); return w && w.closest('dialog[open]') ? w.textContent : null"
        check("« Refaire la transcription… »: the engine card to transcribe, its button naming the making, no word of corrections where there are none (D121, D122)",
              got.get("title") == "Refaire la transcription" and got.get("job") == "transcribe"
              and got.get("go") == ["Annuler", "Refaire la transcription"] and browser.execute_script(loses) is None, [got, browser.execute_script(loses)])
        keys(Keys.ESCAPE)
        wait_for(browser, lambda b: b.execute_script(dialog) is None, 3)
        (WORK / "summary-args").unlink(missing_ok=True)
        # Asked, the shell slow then refusing: Escape keeps the dialog, the refusal is said in it, its buttons back (#1337).
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'minutes_redo'"
                               " ? new Promise((_, no) => { window.release = () => no('refusé pour l’essai'); }) : real.invoke(asked, ...rest) };"
                               " window.restore = () => { window.__TAURI__.core = real; };")
        press(browser, "minutes-redo")
        wait_for(browser, lambda b: b.execute_script(dialog), 5)
        browser.execute_script("[...document.querySelectorAll('dialog[open] .actions button')].at(-1).click()")
        wait_for(browser, lambda b: b.execute_script("return typeof window.release === 'function'"), 3)
        keys(Keys.ESCAPE)
        time.sleep(0.3)
        held = browser.execute_script("const d = document.querySelector('dialog[open]'); return d && [...d.querySelectorAll('.actions button')].map((b) => b.disabled)")
        browser.execute_script("window.release()")
        refusal = "const w = document.querySelector('dialog[open] #redo-dialog-wrong'); return w && !w.hidden && w.textContent"
        said = wait_for(browser, lambda b: b.execute_script(refusal), 3) and browser.execute_script(refusal)  # the text, not wait_for's True
        back = browser.execute_script("const d = document.querySelector('dialog[open]'); return d && [...d.querySelectorAll('.actions button')].map((b) => b.disabled)")
        check("asked, Escape keeps the dialog and its buttons wait; refused, « Non refait » said in it, its buttons back, nothing made",
              held == [True, True] and bool(said) and "refusé pour l’essai" in (said or "") and back == [False, False]
              and not (WORK / "summary-args").exists(), [held, said, back])
        keys(Keys.ESCAPE)
        wait_for(browser, lambda b: b.execute_script(dialog) is None, 3)
        # The models not read: said under the bar, no dialog (#1337).
        browser.execute_script("window.restore(); const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'models_offered'"
                               " ? Promise.reject('illisible pour l’essai') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        press(browser, "minutes-redo")
        unread = wait_for(browser, lambda b: "illisible pour l’essai" in page_said(b).get("text", ""), 3)
        check("the models not read: said in the page's banner, no dialog opened (D121 4b-2b)", bool(unread) and browser.execute_script(dialog) is None,
              [page_said(browser), browser.execute_script(dialog)])
        browser.execute_script("window.restore()")
        # A transcript a person corrected: its dialog says, before it starts, that the corrections will be lost, as the
        # card's panel says (ADR-0014; the author's own reading of #1337).
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour à tous.","edited":"2026-10-19T12:30:00+02:00"}\n'
            '{"type":"complete","duration":1.0}\n')
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        wait_for(browser, lambda b: b.execute_async_script(PAGE_SETTLED), 15)
        press(browser, "transcript-redo")
        warned = wait_for(browser, lambda b: b.execute_script(loses), 5) and browser.execute_script(loses)
        check("« Refaire la transcription » of a corrected transcript says, before it starts, that its corrections will be lost (ADR-0014)",
              bool(warned) and "seront perdues" in warned, warned)
        keys(Keys.ESCAPE)


def redo_choice_starts_nothing(now: dt.datetime) -> None:
    """BO. An engine checked in « Refaire ▾ »'s dialog starts nothing, and the dialog stays open, the choice shown;
    Escape and « Annuler » leave everything as it was (D96, criterion 2: the decider saw a choice close the panel,
    2026-11-15). Its button names the making alone, never an engine, before a choice and after (D121, criterion 3,
    over D96's « names the making and its model »). The bar's « Avancé », which this held too, is gone with D125 (CV)."""
    print("BO. an engine checked in Refaire's dialog starts nothing, the dialog stays open, its button names no engine (D96, D121)")

    # Settings' minutes by the person's own server on this computer; Kitokey's own engine, its model here, beside it (D219).
    base = "http://127.0.0.1:9"
    engine = own_engine(WORK / "data-redo-choice")
    named = f'after = "nothing"\nreminder = false\nminutes_provider = "{base}/v1"\nminutes_model = "qwen3:14b"\n'
    meetings = WORK / "redo-choice"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 3, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n'
    )
    minutes = "---\ncontract: minutes/v1\nmodel: qwen3:14b\ncontext: null\n---\n\n## A\n\nLes minutes d'avant.\n\n## B\n\n## C\n"
    (meeting / "minutes.md").write_text(minutes)
    (WORK / "summary-args").unlink(missing_ok=True)
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null)"
    untouched = lambda: (meeting / "minutes.md").read_text() == minutes and not (WORK / "summary-args").exists()
    with Window(meetings, "fr_FR.UTF-8", named, env=engine) as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        got = redo_open(browser, "minutes") or {}
        check("Refaire's dialog: its button names the making, never an engine — Settings' checked at first (D121, criterion 3)",
              got.get("go") == ["Annuler", "Refaire le compte rendu"] and got.get("checked") == "online", got)
        redo_choose(browser, "here")
        time.sleep(0.5)
        got = browser.execute_script(REDO_DIALOG) or {}
        check("another engine checked: the button still names the making alone — nothing started",
              got.get("go") == ["Annuler", "Refaire le compte rendu"] and browser.execute_script(idle) and untouched(), got)
        # Past the page's own reading, a second and a half: drawn again, the dialog would be gone.
        time.sleep(3.5)
        kept = browser.execute_script(REDO_DIALOG) or {}
        seen = browser.execute_script("const d = document.querySelector('dialog.redo-dialog[open]'); return !!d && d.getClientRects().length > 0"
                                      " && !!document.getElementById('redo-dialog-do')?.getClientRects().length")
        check("an engine checked in Refaire's dialog starts nothing, and the dialog stays open, the choice shown (D96)",
              kept.get("checked") == "here" and seen and browser.execute_script(idle) and untouched(), [kept, seen])
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        closed = redo_closed(browser)
        check("Escape leaves everything as it was — the dialog closed, nothing kept for the meeting, nothing made",
              closed and not (meeting / "models.json").exists() and untouched() and browser.execute_script(idle),
              (closed, (meeting / "models.json").exists()))
        # « Annuler », after a choice: the same.
        redo_open(browser, "minutes")
        redo_choose(browser, "here")
        press(browser, "redo-dialog-cancel")
        closed = redo_closed(browser)
        check("« Annuler » after a choice leaves everything as it was — the dialog closed, nothing kept, nothing made",
              closed and not (meeting / "models.json").exists() and untouched() and browser.execute_script(idle),
              (closed, (meeting / "models.json").exists()))
    # No model for the summary in Settings, none chosen: this computer, the button the making alone (D96, D225).
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        got = redo_open(browser, "minutes") or {}
        check("no model for the summary in Settings: this computer checked and « Par défaut », the button the making alone",
              got.get("marked") == ["here"] and got.get("checked") == "here" and got.get("go") == ["Annuler", "Refaire le compte rendu"], got)
        press(browser, "redo-dialog-cancel")


def redo_offers_the_services_models(now: dt.datetime) -> None:
    """BQ. D96, criterion 1. A service set up in Settings with its key: the redo panel of a meeting's summary
    offers the models that service lists, said as people say them and grouped under the service's name,
    beside those on this computer — not Settings' one alone; a meeting said confidential is offered the
    models on this computer alone (D91)."""
    print("BQ. Refaire: a service set up with its key offers every model it lists, grouped under its name (D96)")
    good = ServiceAnswer.accepted
    # The service that transcribes answers on a host of its own, to its own key alone: its key is kept under the
    # transcription's account (D43), and read under the host — where none is kept for it — no model is offered.
    heard = "sk-stand-in-heard"

    Heard = type("Heard", (ServiceAnswer,), {"accepted": heard})
    servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) for handler in (ServiceAnswer, Heard)]
    for server in servers:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    stand = f"http://127.0.0.1:{servers[0].server_address[1]}/api/v1"
    meetings = WORK / "redo-services"
    made = '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n' \
           '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n'
    for name in ("2026-10-18_12-00", "2026-10-18_14-00"):
        session(meetings / name, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
        (meetings / name / "transcript.jsonl").write_text(made)
        (meetings / name / "minutes.md").write_text("---\ncontract: minutes/v1\nmodel: m\ncontext: null\n---\n\n## A\n\n## B\n\n## C\n")
    (meetings / "2026-10-18_14-00" / "confidential").touch()
    window = Window(meetings, "fr_FR.UTF-8", env=own_engine(WORK / "data-services-models"))
    window.env.update(KITOKEY_ONLINE=stand, KITOKEY_HEARING=f"http://127.0.0.1:{servers[1].server_address[1]}/api/v1")
    options = "return [...document.querySelectorAll(`#${arguments[0]} option`)].filter(o => !o.disabled).map(o => o.textContent)"
    try:
        with window as browser:
            # The service set up as Settings guide it (BJ): a service, its key tested and kept, a model saved.
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-write"), 5)
            press(browser, "minutes-online")
            wait_for(browser, lambda b: b.execute_script(options, "minutes-service"), 5)
            choose(browser, "minutes-service", "0")
            if not typed(browser, "minutes-key", good):
                return
            press(browser, "minutes-key-test")
            wait_for(browser, lambda b: b.find_element(By.ID, "minutes-models").is_displayed(), 10)
            choose(browser, "minutes-models", "anthropic/claude-sonnet-4-5")
            # The radio as drawn before the save, marked: a node drawn anew carries no mark. (A WebElement of the old
            # node passed back to the page would be stale once it is replaced, and never compare.)
            browser.execute_script("document.getElementById('transcription-online').dataset.beforeSave = 'yes'")
            press(browser, "minutes-online-save")
            saved = wait_for(browser, lambda b: 'minutes_model = "anthropic/claude-sonnet-4-5"' in window.file.read_text(), 5)
            check("a service set up in Settings, its key kept, a model saved", saved, window.file.read_text())
            # Settings drawn anew by the save before the next click (#930): the file is written 13 to 18 ms
            # before that drawing ends, and a click resolved meanwhile — on the radio that drawing replaces —
            # can land, once placeBack has scrolled the page back, on whatever is then at its point.
            anew = "const r = document.getElementById('transcription-online'); return !!r && r.dataset.beforeSave !== 'yes'"
            drawn = wait_for(browser, lambda b: b.execute_script(anew), 5)
            check("Settings drawn anew by the save before the next click (#930)", drawn,
                  browser.execute_script("const r = document.getElementById('transcription-online');"
                                         " return r ? {marked: r.dataset.beforeSave || null, checked: r.checked} : 'absent'"))
            # A service that transcribes, set up as BG guides it: its key kept under the transcription's account.
            press(browser, "transcription-online")
            taken = wait_for(browser, lambda b: b.find_element(By.ID, "transcription-online").is_selected(), 3)
            check("« Un service » chosen for the transcription: its radio checked (#930)", taken,
                  browser.execute_script("const a = document.activeElement; return [a ? a.id || a.tagName : null, scrollY]"))
            wait_for(browser, lambda b: b.execute_script(options, "transcription-service"), 5)
            choose(browser, "transcription-service", "0")
            if not typed(browser, "transcription-key", heard):
                return
            press(browser, "transcription-key-test")
            wait_for(browser, lambda b: b.find_element(By.ID, "transcription-models").is_displayed(), 10)
            choose(browser, "transcription-models", "openai/whisper-large-v3-turbo")
            press(browser, "transcription-save")
            heard = wait_for(browser, lambda b: 'transcription_model = "openai/whisper-large-v3-turbo"' in window.file.read_text(), 5)
            check("a service that transcribes set up, its key kept, a model saved", heard, window.file.read_text())
            # The meeting's own service, Settings now naming another, agreed to as its save writes it: gone, though its key is
            # kept; the other's card checked, and the sentence names what will hear (D91, D225).
            kept, models = window.file.read_text(), meetings / "2026-10-18_12-00" / "models.json"
            own = {"engine": "service", "provider": window.env["KITOKEY_HEARING"], "model": "openai/whisper-large-v3-turbo"}
            models.write_text(json.dumps({"transcription": own}))
            window.file.write_text(kept.replace(f'transcription_provider = "{own["provider"]}"', 'transcription_provider = "https://elsewhere.example/v1"\ntranscription_agreed = "elsewhere.example"'))
            browser.execute_script("location.hash = '#/meeting/2026-10-18_12-00'")
            got = redo_open(browser, "transcription") or {}
            cards = browser.execute_script("return [...document.querySelectorAll('dialog.redo-dialog[open] .engine-card input')].map((i) => [i.value, i.checked])")
            check("the meeting's service set up still, Settings naming another: said gone, never replaced on this computer, « Par défaut » checked on theirs (D91, D225)",
                  window.file.read_text() != kept and "ne peut pas être utilisé" in (got.get("said") or "") and "sur cet ordinateur" not in got["said"]
                  and cards == [["here", False], ["online", True]] and got.get("marked") == ["online"], (got, cards))
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
            window.file.write_text(kept)
            models.unlink()
            browser.execute_script("location.hash = '#/'")
            # Refaire's dialog for the summary: the service's models, each named with the service, beside this computer's.
            browser.execute_script("location.hash = '#/meeting/2026-10-18_12-00'")
            redo_open(browser, "minutes")
            got = browser.execute_script(REDO_DIALOG) or {}
            face_plain(browser, "dialog.redo-dialog[open] fieldset.engine-cards", "Refaire's engine cards")
            check("Refaire's dialog: Settings' service checked and « Par défaut », its model as people say it, this computer beside it (D225)",
                  got.get("checked") == "online" and got.get("marked") == ["online"] and got.get("free") == ["here", "online"]
                  and got["models"]["online"] == "Claude Sonnet 4.5" and got["typed"] == 0, got)
            redo_choose(browser, "online", "openai/gpt-4o-mini")
            got = browser.execute_script(REDO_DIALOG) or {}
            check("« Changer de modèle » offers the service's models: another chosen is said on its card, nothing kept yet (D96, D225)",
                  got["models"]["online"] == "GPT 4o Mini" and not (meetings / "2026-10-18_12-00" / "models.json").exists(), got)
            check("its button names the making, never a model (D121, criterion 3, over D96's « and its model »)",
                  got.get("go") == ["Annuler", "Refaire le compte rendu"], got)
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
            # Refaire la transcription: the service's transcription models, named with the service.
            got = redo_open(browser, "transcription") or {}
            check("Refaire la transcription: Settings' service checked, « Par défaut », its model said; the button the making alone (D96, D121, D225)",
                  got.get("marked") == ["online"] and got.get("checked") == "online" and got["models"]["online"] == "Whisper Large V3 Turbo"
                  and got.get("go") == ["Annuler", "Refaire la transcription"], got)
            redo_choose(browser, "online", "openai/whisper-large-v3")
            time.sleep(0.5)
            after = browser.execute_script(REDO_DIALOG) or {}
            check("another of the service's models chosen: the button unchanged, nothing started (D96, D121)",
                  after["models"]["online"] == "Whisper Large V3" and after.get("go") == ["Annuler", "Refaire la transcription"], after)
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
            # This computer transcribes, a service only named: its list is asked once its card is checked, never before (D251).
            kept = window.file.read_text()
            row = "return document.querySelector('#redo-model-gone [role=status]')?.textContent ?? null"
            window.file.write_text(kept.replace('engine = "service"', 'engine = "whisper"').replace('"openai/whisper-large-v3-turbo"', '"openai/whisper-2"'))
            named, before = window.file.read_text(), len(ServiceAnswer.listed)
            got = redo_open(browser, "transcription") or {}
            time.sleep(1)
            check("Refaire, this computer checked, a service named in Settings: its list not asked (D251)",
                  named != kept and got.get("checked") == "here" and len(ServiceAnswer.listed) == before and browser.execute_script(row) is None,
                  [got, ServiceAnswer.listed[before:], browser.execute_script(row)])
            redo_choose(browser, "online")
            wait_for(browser, lambda b: b.execute_script(row), 10)
            check("its card checked: its list asked once, its model said no longer offered",
                  len(ServiceAnswer.listed) == before + 1 and "n’est plus proposé par OpenRouter" in (browser.execute_script(row) or ""),
                  [ServiceAnswer.listed[before:], browser.execute_script(row)])
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
            window.file.write_text(kept)
            # Settings' model no longer offered by its service (D251): said, another proposed, chosen for this making alone.
            window.file.write_text(kept.replace('transcription_model = "openai/whisper-large-v3-turbo"', 'transcription_model = "openai/whisper-1"'))
            gone = window.file.read_text()
            redo_open(browser, "transcription")
            told = "return document.querySelector('#redo-model-gone [role=status]')?.textContent ?? null"
            says = "Whisper 1 n’est plus proposé par OpenRouter\u00a0: Whisper Large V3 Turbo peut prendre sa place."
            wait_for(browser, lambda b: b.execute_script(told) == says, 10)
            got = browser.execute_script(REDO_DIALOG) or {}
            ready = "return document.querySelector('.redo-dialog [data-where=online] .state').checkVisibility()"
            check("Refaire, the model chosen no longer offered: said, another proposed, the card still on the one chosen, not called ready (D251)",
                  gone != kept and browser.execute_script(told) == says and got["models"]["online"] == "Whisper 1" and not browser.execute_script(ready), [browser.execute_script(told), got])
            for theme in ("light", "dark"):
                shot_themed(browser, f"d251-redo-gone-fr-{theme}", theme)
                found = axe_themed(browser, theme)
                check(f"{theme}: Refaire with a model no longer offered, axe's WCAG 2.2 A and AA rules: no violation", found == [], found)
            redo_choose(browser, "here")
            press(browser, "redo-model-gone-seen")
            wait_for(browser, lambda b: b.execute_script(told) == "", 5)
            got = browser.execute_script(REDO_DIALOG) or {}
            focus = browser.execute_script("return document.activeElement?.id")
            check("« Choisir … » pressed, this computer checked since: the service's card checked, ready, on the model proposed, said no more, the focus on its button, nothing written before « Refaire »",
                  got["models"]["online"] == "Whisper Large V3 Turbo" and got["checked"] == "online" and browser.execute_script(told) == "" and focus == "redo-online-change" and browser.execute_script(ready)
                  and window.file.read_text() == gone and not (meetings / "2026-10-18_12-00" / "models.json").exists(), [got, focus, window.file.read_text()])
            press(browser, "redo-dialog-cancel")
            redo_closed(browser)
            window.file.write_text(kept)
            # Confidential: this computer's models alone.
            browser.execute_script("location.hash = '#/meeting/2026-10-18_14-00'")
            local = redo_open(browser, "minutes") or {}
            time.sleep(2)
            local = browser.execute_script(REDO_DIALOG) or local
            # The service's own answer for it: none. Settings' card stays, its model named — the stand-in is on
            # 127.0.0.1, which D91 rightly counts as this computer —: nothing leaves by either card.
            answered = browser.execute_async_script(
                "const done = arguments[arguments.length - 1];"
                " window.__TAURI__.core.invoke('services_offered', {name: arguments[0]}).then(done, (why) => done(String(why)))",
                "2026-10-18_14-00")
            check("a meeting said confidential: none asked of the service that transcribes, and nothing leaves by any card offered (D91, D96)",
                  answered == [] and local.get("free") == ["here", "online"]
                  and all(says == "Rien de vos réunions ne part pour cette étape." for says in local["says"].values()), (answered, local))
    finally:
        for server in servers:
            server.shutdown()


def redo_adds_a_service(now: dt.datetime) -> None:
    """EA. D225, criterion 1. « Ajouter un service… » in Refaire's dialog, no service set up: Settings open at the
    engine, the service's form open — the dialog itself takes no address and no key —, and say before anything is
    saved that the service is for this meeting only, and what leaves; left without saving, Settings are as they were and
    nothing comes back; saved, the meeting comes back, its dialog open, the service checked, over the meeting's own choice,
    Settings' own choice as it was (D250). A save refused, its warning declined, this computer's model or the other step's
    saved: Settings stay."""
    print("EA. Refaire: « Ajouter un service… » opens Settings at the engine, and comes back with the service checked (D225)")
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), ServiceAnswer)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    meetings = WORK / "redo-adds"
    name = "2026-10-18_12-00"
    session(meetings / name, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
    (meetings / name / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    (meetings / name / "minutes.md").write_text("---\ncontract: minutes/v1\nmodel: m\ncontext: null\n---\n\n## A\n\n## B\n\n## C\n")
    # The meeting's own choice, this computer: the service added is checked all the same.
    own = json.dumps({"minutes": {"provider": LLM_MARKER, "model": LLM_MODEL}})
    (meetings / name / "models.json").write_text(own)
    window = Window(meetings, "fr_FR.UTF-8", env=own_engine(WORK / "data-redo-adds"))
    other = SMALLER_MODEL
    (WORK / "data-redo-adds" / "kitokey" / "models" / other).write_bytes(b"GGUF")
    window.env.update(KITOKEY_ONLINE=f"http://127.0.0.1:{server.server_address[1]}/api/v1")
    settings = lambda: window.file.read_text() if window.file.exists() else ""
    at = "return location.hash"
    # The form as shown: what it says of its reach, what its card says leaves, whether « Enregistrer » shows yet.
    form = ("const shown = (id) => !!document.getElementById(id)?.checkVisibility(), said = document.getElementById('minutes-for-one');"
            " return { hash: location.hash, open: shown('minutes-service'), focus: document.activeElement?.id, one: said?.checkVisibility() ? said.textContent : null,"
            " described: document.getElementById('minutes-service')?.getAttribute('aria-describedby') ?? null,"
            " leaves: document.querySelector('#engine-cards-write [data-where=online] .where')?.textContent, save: shown('minutes-online-save') }")
    one = "Ce service sert à cette réunion seulement. Les autres suivent les Réglages."
    came_back = lambda b: b.execute_script(at) == f"#/meeting/{name}" and b.execute_script(REDO_DIALOG)

    def overtaken(browser) -> None:
        """The drawing of the next address overtaken by another before it draws: the window taking the focus back meanwhile."""
        browser.execute_script("window.addEventListener('hashchange', () => window.dispatchEvent(new Event('focus')), {once: true})")

    def stays(browser) -> bool:
        """Settings still shown, no dialog come back, a moment after what could have led back."""
        time.sleep(0.5)
        return browser.execute_script(at) == "#/settings/listening" and browser.execute_script(REDO_DIALOG) is None

    def save_refused(browser, save: str, said: str, warned: bool = False) -> str:
        """`save` pressed, the settings' folder read-only, its warning accepted when it is `warned`: what `said` then says."""
        window.file.parent.chmod(0o555)
        try:
            press(browser, save)
            if warned:
                redo_warned(browser, accept=True)
            wait_for(browser, lambda b: b.execute_script("return document.getElementById(arguments[0])?.textContent", said), 5)
            return browser.execute_script("return document.getElementById(arguments[0])?.textContent ?? ''", said)
        finally:
            window.file.parent.chmod(0o755)

    def to_settings(browser, step: str, twice: bool = False) -> bool:
        """« Ajouter un service… » pressed in a step's dialog, its form awaited — `twice`, its drawing overtaken by another;
        False, said, where nothing could follow."""
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
        got = redo_open(browser, step) or {}
        offered = bool(browser.find_elements(By.ID, "redo-add-service"))
        check(f"Refaire's dialog ({step}), no service set up: its online card offers « Ajouter un service… », no field takes an address or a key",
              offered and got.get("typed") == 0 and got.get("free") == ["here"] and got["buttons"].get("online") == "Ajouter un service…", got)
        if not offered:
            return False
        if twice:
            overtaken(browser)
        press(browser, "redo-add-service")
        opened = wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == f"{step}-service", 10)
        check(f"pressed ({step}{', the drawing overtaken by another' if twice else ''}): the dialog gone, Settings at the engine, the service's form open, the focus on its first field",
              opened and browser.execute_script(REDO_DIALOG) is None and browser.execute_script(at) == "#/settings/listening",
              browser.execute_script(form))
        return browser.execute_script("return !!document.getElementById(arguments[0])?.checkVisibility()", f"{step}-service")

    try:
        with window as browser:
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
            redo_open(browser, "minutes")
            tops = browser.execute_script("return [...document.querySelectorAll('dialog.redo-dialog[open] .engine-card')].map((c) => Math.round(c.getBoundingClientRect().top))")
            check("Refaire's dialog in a window this wide: its two cards side by side, as D218's screen 4", len(tops) == 2 and tops[0] == tops[1], tops)
            wait_for(browser, lambda b: not b.execute_script("return document.querySelector('dialog.redo-dialog[open]').getAnimations().length"), 3)  # drawn whole, not as it fades in
            for theme in ("light", "dark"):
                shot_themed(browser, f"d225-redo-fr-{theme}", theme)
            # The card of a service not set up yet is no choice: its button is reached, its radio never.
            redo_by_the_keyboard(browser, {"redo-engine-here": "Sur cet ordinateur", "redo-here-change": "Changer de modèle", "redo-add-service": "Ajouter un service…",
                                           "redo-format": "Format", "redo-dialog-cancel": "Annuler", "redo-dialog-do": "Refaire le compte rendu"},
                                 ["redo-engine-here", "redo-engine-here"], "the dialog open, no service set up")
            if not to_settings(browser, "minutes"):
                return
            said = browser.execute_script(form)
            check("before anything is saved, Settings say the service is for this meeting only, and what leaves",
                  said["one"] == one and said["described"] == "minutes-for-one" and not said["save"]
                  and said["leaves"] == "Le texte et le contexte partent.", said)
            face_plain(browser, "#minutes-away", "Settings' form come from Refaire")
            for theme in ("light", "dark"):
                shot_themed(browser, f"d225-add-service-fr-{theme}", theme)
            at_find = browser.execute_async_script(
                "const done = arguments[0]; document.getElementById('find').focus(); refresh().then(() => done(document.activeElement?.id))")
            check("Settings drawn again, the focus moved since: left where it is, never taken back to the form's first field", at_find == "find", at_find)
            # Left another way: nothing saved, no dialog, and Settings opened later say nothing of that meeting.
            before = settings()
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
            wait_for(browser, lambda b: b.execute_async_script(PAGE_SETTLED), 15)
            time.sleep(0.5)
            check("Settings left without saving: no dialog comes back, Settings' own choice as it was",
                  browser.execute_script(REDO_DIALOG) is None and settings() == before and "minutes_provider" not in before, settings())
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-setup"), 10)
            press(browser, "minutes-setup")
            said = browser.execute_script(form)
            check("Settings opened by themselves: the form says nothing of a meeting", said["open"] and said["one"] is None, said)
            # Come for a service, this computer's model saved instead: no service to come back with.
            if not to_settings(browser, "minutes"):
                return
            press(browser, "minutes-here")
            model_used(browser, "minutes-change", other)
            kept = wait_for(browser, lambda b: f'minutes_model = "{other}"' in settings(), 5)
            check("come for a service, « Sur cet ordinateur » and its model saved instead: Settings stay, no dialog comes back",
                  kept and stays(browser), [browser.execute_script(at), settings()])
            # Saved: the key tested, a model chosen, the meeting back — each way's drawing overtaken by another.
            if not to_settings(browser, "minutes", twice=True):
                return
            choose(browser, "minutes-service", "0")
            if not typed(browser, "minutes-key", ServiceAnswer.accepted):
                return
            press(browser, "minutes-key-test")
            wait_for(browser, lambda b: b.find_element(By.ID, "minutes-models").is_displayed(), 10)
            choose(browser, "minutes-models", "openai/gpt-4o-mini")
            said = browser.execute_script(form)
            check("« Enregistrer » offered: what it is for is still said above it", said["save"] and said["one"] == one, said)
            why = save_refused(browser, "minutes-online-save", "not-saved")
            check("the service's save refused: Settings stay, saying why, no dialog comes back",
                  why.startswith("Non enregistré") and stays(browser) and "gpt-4o-mini" not in settings(), [why, browser.execute_script(at), settings()])
            overtaken(browser)
            press(browser, "minutes-online-save")
            back = wait_for(browser, came_back, 10)
            got = browser.execute_script(REDO_DIALOG) or {}
            check("saved, the meeting's drawing overtaken by another: back at the meeting, its dialog open, the service checked, « Par défaut » still on this computer, no field in it",
                  back and got.get("checked") == "online" and got.get("marked") == ["here"] and got["models"]["online"] == "GPT 4o Mini" and got["typed"] == 0, [browser.execute_script(at), got, settings()])
            check("the service kept beside Settings' own choice, which is as it was (D250)",
                  'model = "openai/gpt-4o-mini"' in settings().partition("[[meeting_services]]")[2]
                  and f'minutes_model = "{other}"' in settings() and "gpt-4o-mini" not in settings().partition("[[meeting_services]]")[0], settings())
            check("nothing kept for the meeting until « Refaire » is pressed", (meetings / name / "models.json").read_text() == own,
                  (meetings / name / "models.json").read_text())
            if back:
                press(browser, "redo-dialog-cancel")
                redo_closed(browser)
                focus = browser.execute_script("return document.activeElement?.id")
                check("the dialog come back, then closed: the focus on the card's « Refaire… » (WCAG 2.4.3)", focus == "minutes-redo", focus)
            # The transcription's: a host elsewhere, the meeting's own warning before it is saved, never Settings' box.
            if not to_settings(browser, "transcription"):
                return
            model_used(browser, "minutes-change", LLM_MODEL)
            kept = wait_for(browser, lambda b: f'minutes_model = "{other}"' not in settings(), 5)
            check("come for the transcription's service, the minutes' saved: Settings stay, no dialog comes back",
                  kept and stays(browser), [browser.execute_script(at), settings()])
            press(browser, "transcription-advanced")
            if not typed(browser, "transcription-provider", "https://hears.example/v1") or not typed(browser, "transcription-model", "whisper-1"):
                return
            box = browser.find_element(By.ID, "transcription-own-agreed").is_displayed()
            press(browser, "transcription-own-save")
            asked = redo_warned(browser, accept=False)
            check("the transcription's: no box for every meeting, this one's warning names the host; declined, nothing saved, Settings stay",
                  not box and asked and asked["title"] == "Envoyer cette réunion à hears.example\u202f?" and stays(browser)
                  and "hears.example" not in settings(), [box, asked, settings()])
            # Emptied first: what it says next is this save's answer, not the one before.
            browser.execute_script("document.getElementById('transcription-said').textContent = ''")
            why = save_refused(browser, "transcription-own-save", "transcription-said", warned=True)
            check("accepted, its save refused: Settings stay, saying why, no dialog comes back",
                  why.startswith("Non enregistré") and stays(browser) and "hears.example" not in settings(), [why, browser.execute_script(at), settings()])
            press(browser, "transcription-own-save")
            redo_warned(browser, accept=True)
            back = wait_for(browser, came_back, 10)
            got = browser.execute_script(REDO_DIALOG) or {}
            check("accepted and saved: back at the meeting, the transcription's dialog open, the service checked, Settings' engine as it was",
                  back and "transcription_provider" not in settings() and got.get("title") == "Refaire la transcription" and got.get("checked") == "online" and got["typed"] == 0,
                  [browser.execute_script(at), got])
    finally:
        server.shutdown()


def redo_changes_the_model(now: dt.datetime) -> None:
    """EG. D225, criterion 1. « Changer de modèle » in Refaire's dialog: the model used checks its card and keeps the
    focus; one not on this computer is shown, never chosen, and none is deleted from here; the transcription's are named
    as people say them, and one alone offers no change; a list refused is said. Settings' model not here: its card says
    so. A transcription's model kept by the dialog stays kept when the page changes the minutes'."""
    print("EG. Refaire: « Changer de modèle », on this computer and by a server that does not answer (D225)")
    data = WORK / "data-redo-changes"
    engine = own_engine(data)
    models = data / "kitokey" / "models"
    other, absent = SMALLER_MODEL, OTHER_MODEL
    (models / other).write_bytes(b"GGUF")
    small, tiny = models / "ggml-small.bin", models / "ggml-tiny-a.bin"
    for model in (small, tiny):
        model.write_bytes(b"\0" * 16)
    # The person's own server for the minutes, answering nothing.
    settings = f'after = "nothing"\nreminder = false\nmodel = "{small}"\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "qwen3:14b"\n'
    meetings = WORK / "redo-changes"
    written, waiting = meetings / "2026-10-18_12-00", meetings / "2026-10-18_13-00"
    for meeting in (written, waiting):
        session(meeting, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    (written / "minutes.md").write_text("---\ncontract: minutes/v1\nmodel: m\ncontext: null\n---\n\n## A\n\n## B\n\n## C\n")
    picker = ("const d = document.querySelector('dialog.model-choice[open]'); if (!d) return null; const rows = [...d.querySelectorAll('.models > *')];"
              " return { free: Object.fromEntries(rows.map((r) => [r.querySelector('input').value, !r.querySelector('input').disabled])),"
              " names: rows.map((r) => (r.querySelector('.title') ?? r.querySelector('.name')).firstChild.textContent.trim()), buttons: d.querySelectorAll('.models button').length }")
    window = Window(meetings, "fr_FR.UTF-8", settings, env=engine)

    def offered(browser) -> dict:
        """What this computer's « Changer de modèle » shows, closed again."""
        press(browser, "redo-here-change")
        wait_for(browser, lambda b: b.execute_script(picker), 10)
        got = browser.execute_script(picker) or {}
        if got:
            press(browser, "model-choice-cancel")
            wait_for(browser, lambda b: b.execute_script(picker) is None, 3)
        return got

    def cancelled(browser) -> None:
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)

    with window as browser:
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{written.name}")
        first = redo_open(browser, "minutes") or {}
        got = offered(browser)
        check("this computer's models for the minutes: those not here shown and never chosen, none deleted from here",
              got.get("free") == {model: model in (LLM_MODEL, other) for model in MINUTES_MODELS} and got["buttons"] == 0, got)
        model_used(browser, "redo-here-change", other)
        got = browser.execute_script(REDO_DIALOG) or {}
        focus = browser.execute_script("return document.activeElement?.id")
        check("a model used on the card not checked: that card checked, the model on it",
              first.get("checked") == "online" and got.get("checked") == "here" and got["models"]["here"] == model_said(browser, other), [first, got])
        check("a model used: the focus back on that card's « Changer de modèle » (WCAG 2.4.3)", focus == "redo-here-change", focus)
        press(browser, "redo-online-change")
        wrong = "const w = document.getElementById('redo-dialog-wrong'); return w?.checkVisibility() ? w.textContent.trim() : ''"
        said = wait_for(browser, lambda b: b.execute_script(wrong), 15)
        check("the server's models refused: the dialog stays and says why, no list opens",
              said and browser.execute_script(REDO_DIALOG) is not None and browser.execute_script(picker) is None, browser.execute_script(wrong))
        cancelled(browser)
        redo_open(browser, "transcription")
        got = offered(browser)
        check("this computer's models for the transcription: named as people say them, never by their files",
              got.get("names") == ["Whisper small", "Whisper tiny a"], got)
        cancelled(browser)
        tiny.unlink()
        got = redo_open(browser, "transcription") or {}
        check("one transcription model alone on this computer: named, no « Changer de modèle »",
              got["models"]["here"] == "Whisper small" and got["buttons"]["here"] is None if got else False, got)
        cancelled(browser)
        tiny.write_bytes(b"\0" * 16)
        # Those two lines alone: the meetings' folder stays named.
        before = window.file.read_text()
        window.file.write_text(before.replace('"http://127.0.0.1:9/v1"', f'"{LLM_MARKER}"').replace('"qwen3:14b"', f'"{absent}"'))
        got = redo_open(browser, "minutes") or {}
        chip = browser.execute_script("return document.querySelector('dialog.redo-dialog[open] [data-where=here] .state')?.textContent ?? ''")
        check("Settings' model not on this computer: its card says « À télécharger », never « Prêt »",
              got.get("checked") == "here" and got["models"]["here"] == model_said(browser, absent) and got["states"]["here"] == "download" and chip.startswith("À télécharger"), [got, chip])
        cancelled(browser)
        window.file.write_text(before)
        # A meeting whose minutes are not written: their model is a list on the page, read before the transcription is redone.
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{waiting.name}")
        own = "return [...document.querySelectorAll('#page-minutes-model option')].map((o) => o.value).find((v) => v.includes(arguments[0])) ?? null"
        wait_for(browser, lambda b: b.execute_script(own, LLM_MODEL), 10)
        redo_open(browser, "transcription")
        redo_choose(browser, "here", tiny.name)
        press(browser, "redo-dialog-do")
        # Its version before is set aside first: for a moment the file is absent.
        held = lambda path: path.read_text() if path.is_file() else ""  # noqa: E731
        redone = wait_for(browser, lambda b: "Refait avec ggml-tiny-a." in held(waiting / "transcript.jsonl") and b.execute_async_script(PAGE_SETTLED), 15)
        wait_for(browser, lambda b: b.execute_script(own, LLM_MODEL), 10)
        value = browser.execute_script(own, LLM_MODEL)
        if value:
            chosen(browser, "page-minutes-model", value)
        kept = lambda: json.loads(held(waiting / "models.json") or "{}")  # noqa: E731
        wait_for(browser, lambda b: (kept().get("minutes") or {}).get("model") == LLM_MODEL, 5)
        check("the transcription redone by another model, then the minutes' changed on the page: both kept for the meeting",
              redone and (kept().get("minutes") or {}).get("model") == LLM_MODEL and (kept().get("transcription") or {}).get("model") == tiny.name, [redone, value, kept()])
        # « Refaire » back to Settings' model, then the minutes' changed as the dialog goes, before the page is drawn again:
        # its lists still those drawn before, they keep what the dialog chose.
        wait_for(browser, lambda b: b.execute_async_script(PAGE_SETTLED), 15)
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('page-minutes-model')?.value.includes(arguments[0])", LLM_MODEL), 10)
        redo_open(browser, "transcription")
        redo_choose(browser, "here", small.name)
        next_minutes = browser.execute_script(own, "qwen3:14b")
        browser.execute_script(
            "const list = document.getElementById('page-minutes-model'), value = arguments[0]; new MutationObserver((_, seen) => {"
            " if (document.querySelector('dialog.redo-dialog')) return; seen.disconnect(); window.changedAsDrawn = list.isConnected;"
            " list.value = value; list.dispatchEvent(new Event('change')); }).observe(document.body, { childList: true });", next_minutes)
        press(browser, "redo-dialog-do")
        wait_for(browser, lambda b: (kept().get("minutes") or {}).get("model") == "qwen3:14b", 10)
        as_drawn = browser.execute_script("return window.changedAsDrawn ?? null")
        check("the transcription given back to Settings by Refaire, then the minutes' changed before the page is drawn again: both kept",
              as_drawn is True and (kept().get("minutes") or {}).get("model") == "qwen3:14b" and kept().get("transcription") is None, [as_drawn, next_minutes, kept()])
