"""The window's e2e: voices (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import shutil
import time
import wave
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import press, real_keys, show_tab
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def speakers_named(now: dt.datetime) -> None:
    """CQ. #1205, session-audio/v3's speakers.json: the two sides of a complete transcript named from its card —
    « Nommer les intervenants… », two labelled fields, Enter saves —, every line and the copy following at once, kept
    with the meeting and read again; a field left empty gives the side back « Vous » or « Les autres »; Escape closes
    it as it was; a folder that cannot be written says so under the fields, what was typed kept. No naming offered
    before v3, nor while the transcript is not complete. No name is logged."""
    print("CQ. the speakers of a transcript named on its card, kept with the meeting, the lines following (#1205)")
    meetings = WORK / "speakers"
    named_one, older, unfinished = (meetings / name for name in ("2026-11-21_09-00", "2026-11-21_10-00", "2026-11-21_11-00"))
    for folder, form in ((named_one, "v3"), (older, "v2"), (unfinished, "v3")):
        session(folder, now - dt.timedelta(days=2), 30, {"local.wav": 1000}, form=form)
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":1.0,"text":"On commence par la 2.4."}\n'
            '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":1.5,"end":3.0,"text":"Les tests passent."}\n'
            + ('' if folder == unfinished else '{"type":"complete","duration":3.0}\n'))
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map(w => w.textContent)"
    offered = "return !!document.getElementById('speakers-open')"
    window = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\n')
    with window as browser:
        def page(folder):
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{folder.name}")
            return wait_for(browser, lambda b: b.execute_script(
                "const p = document.getElementById('meeting'); return !!p && p.dataset.name === arguments[0]"
                " && p.querySelectorAll('.transcript .lines li').length > 0", folder.name), 10)

        page(older)
        check("a meeting before session-audio/v3 offers no naming: its version names no speakers.json",
              not browser.execute_script(offered), browser.execute_script(offered))
        page(unfinished)
        check("a transcript not yet complete offers no naming", not browser.execute_script(offered), browser.execute_script(offered))
        page(named_one)
        check("a complete transcript of a v3 meeting: « Nommer les intervenants… » on its card, the sides as the page says them",
              browser.execute_script(offered) and browser.execute_script(whos) == ["Vous", "Les autres"]
              and browser.find_element(By.ID, "speakers-open").get_attribute("aria-label") == "Nommer les intervenants…",
              [browser.execute_script(offered), browser.execute_script(whos)])
        # By keyboard alone: the button pressed by Enter, the first field focused, its label read with it.
        browser.execute_script("document.getElementById('speakers-open').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        opened = wait_for(browser, lambda b: b.find_elements(By.ID, "speakers-panel"), 5)
        focused = browser.execute_script("return document.activeElement.id")
        labels = browser.execute_script("return ['speaker-me', 'speaker-others'].map(id => document.getElementById(id).closest('label').textContent)")
        check("the panel opens with the focus on « Vous »'s field, each field labelled by its side",
              opened and focused == "speaker-me" and labels == ["Vous (votre micro)", "Les autres (le son de l’appel)"]
              and browser.find_element(By.ID, "speakers-open").get_attribute("aria-expanded") == "true", [focused, labels])
        ActionChains(browser).send_keys("Sarah").perform()
        # Back to the window while typing (window.js's focus draws the page anew): the panel and what is typed stay.
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        time.sleep(1.5)
        typed = browser.execute_script("return document.getElementById('speaker-me')?.value ?? null")
        check("back to the window while naming: the panel stays, what was typed kept", typed == "Sarah", typed)
        show_tab(browser, "transcript")
        browser.find_element(By.ID, "speaker-me").click()
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        closed = wait_for(browser, lambda b: not b.find_elements(By.ID, "speakers-panel"), 5)
        check("Escape closes it as it was: nothing kept, the focus back on the button",
              closed and not (named_one / "speakers.json").exists() and browser.execute_script(whos) == ["Vous", "Les autres"]
              and browser.execute_script("return document.activeElement.id") == "speakers-open",
              [closed, (named_one / "speakers.json").exists(), browser.execute_script("return document.activeElement.id")])
        press(browser, "speakers-open")
        wait_for(browser, lambda b: b.find_elements(By.ID, "speaker-me"), 5)
        browser.find_element(By.ID, "speaker-me").send_keys("  Sarah ")
        browser.find_element(By.ID, "speaker-others").send_keys("L’équipe produit")
        browser.find_element(By.ID, "speaker-others").send_keys(Keys.ENTER)
        kept = wait_for(browser, lambda b: not b.find_elements(By.ID, "speakers-panel"), 5)
        written = json.loads((named_one / "speakers.json").read_text()) if (named_one / "speakers.json").exists() else None
        check("Enter saves: speakers.json holds both names, trimmed, as session-audio/v3 says",
              kept and written == {"me": "Sarah", "others": "L’équipe produit"}, written)
        check("every line names its side at once", browser.execute_script(whos) == ["Sarah", "L’équipe produit"], browser.execute_script(whos))
        browser.execute_script("window.copied_for_test = null; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {writeText: async (t) => { window.copied_for_test = t; }}})")
        press(browser, "copy-transcript")
        wait_for(browser, lambda b: b.execute_script("return window.copied_for_test"), 5)
        copied = browser.execute_script("return window.copied_for_test") or ""
        check("the transcript copied names them too", "Sarah" in copied and "L’équipe produit" in copied and "Vous" not in copied, copied)
        page(older)
        page(named_one)
        check("read again with the meeting: the names stay", browser.execute_script(whos) == ["Sarah", "L’équipe produit"], browser.execute_script(whos))
        press(browser, "speakers-open")
        wait_for(browser, lambda b: b.find_elements(By.ID, "speaker-me"), 5)
        values = browser.execute_script("return [document.getElementById('speaker-me').value, document.getElementById('speaker-others').value]")
        check("the fields open with the names kept", values == ["Sarah", "L’équipe produit"], values)
        browser.find_element(By.ID, "speaker-others").clear()
        press(browser, "speakers-save")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "speakers-panel"), 5)
        written = json.loads((named_one / "speakers.json").read_text()) if (named_one / "speakers.json").exists() else None
        check("a field left empty gives its side back « Les autres »; the other name kept",
              written == {"me": "Sarah"} and browser.execute_script(whos) == ["Sarah", "Les autres"], [written, browser.execute_script(whos)])
        # The folder unwritable: said under the fields, what was typed kept, the lines as they were.
        named_one.chmod(0o555)
        try:
            press(browser, "speakers-open")
            wait_for(browser, lambda b: b.find_elements(By.ID, "speaker-others"), 5)
            browser.find_element(By.ID, "speaker-others").send_keys("Camille")
            press(browser, "speakers-save")
            said_now = "return document.getElementById('speakers-said')?.hidden === false ? document.getElementById('speakers-said').textContent : ''"
            wait_for(browser, lambda b: b.execute_script(said_now), 5)
            check("not kept: one sentence says so under the fields, what was typed kept, the lines unchanged",
                  browser.execute_script(said_now) == "Kitokey n’a pas pu enregistrer ces noms. Réessayez."
                  and browser.find_element(By.ID, "speaker-others").get_attribute("value") == "Camille"
                  and browser.execute_script(whos) == ["Sarah", "Les autres"],
                  [browser.execute_script(said_now), browser.execute_script(whos)])
        finally:
            named_one.chmod(0o755)
    logs = WORK / "state" / "kitokey" / "logs"
    lines = [line for log in sorted(logs.glob("*.jsonl")) for line in log.read_text().splitlines() if "speakers_named" in line]
    check("the naming is logged, never a name", lines and not any(name in line for line in lines for name in ("Sarah", "équipe", "Camille")), lines)


def speakers_by_line(now: dt.datetime) -> None:
    """DJ. D131, #1230's S2: each line of a complete transcript says who spoke, named by the user. Its speaker, a button
    on the line, opens « Qui parle sur cette ligne ? »: a name given to this line alone gives it a voice of the
    person's own (`transcript/v1`'s `voice` and `given`, #1244), its name in `speakers.json`'s `voices`; « Toutes les
    lignes de cette voix » names every line of it; Escape closes it as it was; a blank name is said under the field,
    what was typed kept; the field stays when the window comes back. Each line's speaker follows its line in the
    order of Tab (D62). A transcript made again keeps the
    voices given, carried by their stretch of the clock, and says the named lines it could not find again (D113).
    By keyboard alone; axe on the open field. No name is logged."""
    print("DJ. each line of a transcript named by the user: one line, or a voice everywhere, kept across a redo (D131)")
    meetings = WORK / "speakers-by-line"
    meeting = meetings / "2026-11-30_14-00"
    session(meeting, now - dt.timedelta(hours=2), 1, {}, form="v3")
    # A sound that plays, as AB's: each line a button in the order of Tab, one at a time (D26, D62).
    with wave.open(str(meeting / "local.wav"), "wb") as made:
        made.setparams((2, 3, 48000, 0, "NONE", "not compressed"))
        made.writeframes(bytes(6 * 48000 * 10))
    (meeting / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    record = json.loads((meeting / "session.json").read_text())
    (meeting / "session.json").write_text(json.dumps(record | {"tracks": {"local": {"device": "Mic"}}}))
    current = meeting / "transcript.jsonl"
    current.write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":1.0,"text":"On commence."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":1.5,"end":3.0,"text":"Les tests passent."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":3.5,"end":5.0,"text":"Je confirme pour la 2.4."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":5.5,"end":7.0,"text":"Et la démo vendredi."}\n'
        '{"type":"complete","duration":7.0}\n')
    # A model on disk for the redo (D113): the stand-in transcriber writes one line, local, 0.0–1.0.
    data = WORK / "data-speakers-by-line"
    model = data / "kitokey" / "models" / "ggml-tiny-a.bin"
    model.parent.mkdir(parents=True)
    model.write_bytes(b"\0" * 16)
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)")
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map(w => w.textContent.trim())"
    def text() -> str:
        # Set aside while it is made again: absent for a moment, read as empty, never raised.
        try:
            return current.read_text()
        except OSError:
            return ""
    held = lambda: [json.loads(line) for line in text().splitlines() if line.strip()]
    voices = lambda: (json.loads((meeting / "speakers.json").read_text()) if (meeting / "speakers.json").is_file() else {}).get("voices")
    panel_open = lambda b: bool(b.find_elements(By.ID, "voice-name"))
    window = Window(meetings, "fr_FR.UTF-8", f'after = "nothing"\nreminder = false\nmodel = "{model}"\n')
    window.env.update(XDG_DATA_HOME=str(data))
    with window as browser:
        def page():
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
            return wait_for(browser, lambda b: b.execute_script(
                "return document.querySelectorAll('#meeting .transcript .lines .who').length") > 0, 15)

        # Each line's speaker by its id, never a reference held across a redraw: absent, None.
        def who(index):
            found = browser.execute_script("return [...document.querySelectorAll('#meeting .transcript .lines .who')].map(w => w.id)")
            return found[index] if index < len(found) and found[index] else None

        def focused_on(index):
            return who(index) is not None and browser.execute_script("return document.activeElement?.id") == who(index)

        def name(index, typed, everywhere=False, key=Keys.ENTER):
            """Line `index`'s speaker by keyboard alone: focused, Enter, the scope chosen, the name typed, `key`."""
            if who(index) is None:
                return False
            browser.execute_script("document.getElementById(arguments[0]).focus()", who(index))
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            if not wait_for(browser, panel_open, 5):
                return False
            # The scope always chosen: a line with a voice opens with « Toutes les lignes de cette voix » (D202).
            scope = "voice-all" if everywhere else "voice-line"
            if browser.find_elements(By.ID, scope):
                browser.execute_script("document.getElementById(arguments[0]).click(); document.getElementById('voice-name').focus()", scope)
            field = browser.find_element(By.ID, "voice-name")
            field.send_keys(Keys.CONTROL, "a")
            field.send_keys(typed)
            ActionChains(browser).send_keys(key).perform()
            # A name the meeting already holds is offered under the field: the first Enter takes the suggestion, as a
            # combobox's does (APG), the next one saves.
            if not wait_for(browser, lambda b: not panel_open(b), 1.5) and panel_open(browser):
                ActionChains(browser).send_keys(key).perform()
            return wait_for(browser, lambda b: not panel_open(b), 5)

        page()
        tags = browser.execute_script("return [...document.querySelectorAll('#meeting .transcript .lines .who')].map(w => w.tagName + (w.querySelector('svg.glyph') ? ' ⌄' : ''))")
        check("each line's speaker is a button, its side as the page says it, its chevron drawn at rest (#1096: never text alone)",
              browser.execute_script(whos) == ["Vous", "Les autres", "Les autres", "Les autres"] and set(tags) == {"BUTTON ⌄"},
              [browser.execute_script(whos), tags])
        if who(2) is not None:
            browser.execute_script("document.getElementById(arguments[0]).focus()", who(2))
            ActionChains(browser).send_keys(Keys.ENTER).perform()
        opened = wait_for(browser, panel_open, 5)
        got = browser.execute_script(
            "const f = document.getElementById('voice-name'); return f ? [document.activeElement.id, f.labels[0]?.textContent.trim(),"
            " document.getElementById('voice-line')?.checked, document.getElementById(arguments[0] ?? '')?.getAttribute('aria-expanded')] : null", who(2))
        check("Enter on a line's speaker opens « Qui parle sur cette ligne ? », its field focused and labelled, « Cette ligne seulement » chosen",
              opened and got == ["voice-name", "Qui parle sur cette ligne\u202f?", True, "true"], got)
        violations = axe_violations(browser) if opened else [("the field absent", None, 0, [])]
        check("axe: the open field, WCAG 2.2 A and AA, no violation", violations == [], violations)
        typed = "return document.getElementById('voice-name')?.value ?? null"
        said_now = "const s = document.getElementById('voice-said'); return s && !s.hidden ? s.textContent : ''"
        # Nothing but spaces: said under the field, what was typed kept, nothing written.
        ActionChains(browser).send_keys("   ").perform()
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        shown = wait_for(browser, lambda b: b.execute_script(said_now), 5)
        check("a blank name: « Saisissez un nom, ou appuyez sur Échap pour annuler. » under the field, what was typed kept, nothing written",
              shown and browser.execute_script(said_now) == "Saisissez un nom, ou appuyez sur Échap pour annuler."
              and browser.execute_script(typed) == "   " and all("given" not in line for line in held()) and voices() is None,
              [browser.execute_script(said_now), browser.execute_script(typed), voices()])
        browser.execute_script("document.getElementById('voice-name')?.select()")
        ActionChains(browser).send_keys("Personne").perform()
        # Back to the window while typing (window.js's focus draws the page anew): the field and what is typed stay.
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        time.sleep(1.5)
        check("back to the window while naming: the field stays, what was typed kept",
              browser.execute_script(typed) == "Personne", browser.execute_script(typed))
        if browser.find_elements(By.ID, "voice-name"):
            browser.execute_script("document.getElementById('voice-name').focus()")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        closed = wait_for(browser, lambda b: not panel_open(b), 5)
        check("Escape closes it as it was: nothing written, the focus back on the line's speaker",
              closed and all("given" not in line for line in held()) and voices() is None
              and focused_on(2),
              [closed, voices(), browser.execute_script("return document.activeElement?.className")])

        # Criterion 1: one line named, that line alone.
        done = name(2, "Maya")
        lines = held()
        check("a name given to one line: that line alone takes it, its voice the person's own (#1), given the instant",
              done and browser.execute_script(whos) == ["Vous", "Les autres", "Maya", "Les autres"]
              and [line.get("voice") for line in lines[1:5]] == [None, None, "#1", None]
              and bool(lines[3].get("given")) and voices() == {"remote/#1": "Maya"},
              [browser.execute_script(whos), [line.get("voice") for line in lines[1:5]], voices()])
        check("saved: the focus back on that line's speaker", focused_on(2), browser.execute_script("return document.activeElement?.id"))
        named = browser.execute_script("return document.getElementById(arguments[0] ?? '')?.getAttribute('aria-label') ?? null", who(2))
        check("its accessible name holds the name shown, then what pressing it does (WCAG 2.5.3)",
              named == "Maya\u00a0: changer qui parle à 00:03", named)
        # D62's order of Tab: one line in it by its time's button (#1411), its speaker with it; the arrows move both.
        tabs = ("return [...document.querySelectorAll('#meeting .transcript .lines li')].map(l => [l.querySelector('button.at')?.tabIndex ?? null,"
                " l.querySelector('button.who')?.tabIndex])")
        rows = browser.execute_script(tabs)
        browser.execute_script("document.querySelector('#meeting .transcript .lines li button.at[tabindex=\"0\"]')?.focus()")
        ActionChains(browser).send_keys(Keys.ARROW_DOWN).perform()
        moved = browser.execute_script(tabs)
        check("each line's speaker follows its line's time in the order of Tab, one line at a time, the arrows moving both (D62)",
              bool(rows) and all(time is not None for time, _ in rows) and all(time == who_ for time, who_ in rows)
              and [time for time, _ in rows].count(0) == 1 and all(time == who_ for time, who_ in moved) and moved != rows,
              [rows, moved])

        done = name(3, "Maya")
        check("the same name on another line is the same voice",
              done and [line.get("voice") for line in held()[1:5]] == [None, None, "#1", "#1"]
              and browser.execute_script(whos) == ["Vous", "Les autres", "Maya", "Maya"], browser.execute_script(whos))

        # Criterion 2: a voice named, every line of it.
        done = name(3, "Maya Durand", everywhere=True)
        check("« Toutes les lignes de cette voix »: every line of it takes the name, the others as they were",
              done and browser.execute_script(whos) == ["Vous", "Les autres", "Maya Durand", "Maya Durand"]
              and voices() == {"remote/#1": "Maya Durand"}, [browser.execute_script(whos), voices()])
        page()
        check("read again with the meeting: the names stay",
              browser.execute_script(whos) == ["Vous", "Les autres", "Maya Durand", "Maya Durand"], browser.execute_script(whos))

        # Criterion 3: a redo keeps them. The stand-in writes one line, local, 0.0–1.0: « Vous »'s line given to
        # Sarah falls within it; the call's two named lines have none and are said.
        named = name(0, "Sarah")
        # The name held by the meeting before the redo is asked: a red below then says the redo lost it, never that
        # the naming was lost first (#1779).
        saved = wait_for(None, lambda b: (held()[1:2] or [{}])[0].get("voice") is not None and "Sarah" in (voices() or {}).values(), 5)
        check("the name given to « Vous »'s line is held by the meeting before the redo is asked (D113, #1779)",
              named and saved, [named, held()[1:2], voices()])
        browser.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})",
                               meeting.name, str(model))
        made = wait_for(browser, lambda b: "Refait avec" in text() and b.execute_script(idle), 20)
        carried = wait_for(None, lambda b: (held()[1:2] or [{}])[0].get("voice") == "#1", 10)
        page()
        said = "return [...document.querySelectorAll('#meeting [role=status]')].map(s => s.textContent).join(' ')"
        check("made again: the line given to Sarah keeps its voice and its name (D113)",
              made and carried and browser.execute_script(whos) == ["Sarah"], [made, held()[1:2], browser.execute_script(whos)])
        check("the named lines the new transcript does not hold are said, never dropped silently",
              wait_for(browser, lambda b: "2 lignes nommées" in b.execute_script(said), 5), browser.execute_script(said))
    logs = WORK / "state" / "kitokey" / "logs"
    logged = [line for log in sorted(logs.glob("*.jsonl")) for line in log.read_text().splitlines()]
    given = [line for line in logged if "shell.voice_given" in line]
    check("each naming is logged, never a name", len(given) >= 3 and not any(n in line for line in logged for n in ("Maya", "Sarah", "Personne")),
          [len(given), [line for line in logged if any(n in line for n in ("Maya", "Sarah", "Personne"))][:3]])


def voices_number_asked(now: dt.datetime) -> None:
    """DW. D202 (a), PDR-0011 4: a meeting whose transcript is dated (`made`) and whose call's track holds a segment, the
    voices step on, asks on its page « Combien de personnes vous parlaient ? »: a region, never a dialog, that takes no
    focus; its one live line (`role="status"`) asks, then says the answer, the same node throughout; the answers
    1 · 2 · 3 · 4 · 5+ a radio group named by that line, one Tab stop, 44 px each.
    The arrows move the choice, Enter, Space or a click answers it: one answer, kept in `voices.json`'s hint, folds the
    question into « 3 personnes vous parlaient. Modifier »; « 5+ » takes the exact number, 5 to 20, in the same place.
    Ignored, nothing is split and the lines keep « Les autres ». Not asked with no call's line, a transcript not dated,
    or Settings' « Distinguer les voix des autres » off. Axe in French light and English dark, the layout audit (D157)."""
    print("DW. after a call, the number of people who spoke asked once on the meeting's page, by keyboard or pointer (D202)")
    meetings = WORK / "voices-asked"
    called, alone, undated = (meetings / name for name in ("2026-12-01_10-00", "2026-12-01_11-00", "2026-12-01_12-00"))
    made = ',"made":"2026-12-01T10:30:00+01:00"'
    for at, (meeting, track_lines, dated) in enumerate([(called, ("local", "remote", "remote"), True),
                                                       (alone, ("local", "local"), True), (undated, ("local", "remote"), False)]):
        session(meeting, now - dt.timedelta(hours=3 - at), 1, {}, form="v3")
        segments = "".join(
            json.dumps({"type": "segment", "speaker": "me" if track == "local" else "others", "track": track, "voice": None,
                        "start": 2.0 * index, "end": 2.0 * index + 1.5, "text": f"Phrase {index + 1}."}) + "\n"
            for index, track in enumerate(track_lines))
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            + segments + '{"type":"complete","duration":6.0' + (made if dated else "") + "}\n")
    # The voices model on disk, never fetched by a run (D200 fetches what is absent), and a step that ends making nothing:
    # what it would make is D202 (b)'s.
    data = WORK / "data-voices-asked"
    models = data / "kitokey" / "models"
    models.mkdir(parents=True)
    for name in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
        (models / name).write_bytes(b"\0" * 16)
    hint = lambda: (json.loads((called / "voices.json").read_text()).get("hint") if (called / "voices.json").is_file() else None)
    region = "return document.getElementById('voices-asked')"
    asked = ("const r = document.getElementById('voices-asked'); if (!r) return null;"
             " const f = r.querySelector('fieldset'); const radios = [...r.querySelectorAll('input[type=radio]')];"
             " const l = document.getElementById('voices-line');"
             " return {role: r.getAttribute('role'), status: [...r.querySelectorAll('[role=status]')].map((n) => n.id),"
             " legend: f && f.getAttribute('aria-labelledby') === 'voices-line' && l ? l.textContent.trim() : null,"
             " hint: document.getElementById('voices-hint')?.textContent.trim() ?? null,"
             " described: f?.getAttribute('aria-describedby') ?? null,"
             " answers: radios.map((b) => b.labels[0]?.textContent.trim()), names: [...new Set(radios.map((b) => b.name))].length,"
             " checked: radios.filter((b) => b.checked).map((b) => b.value),"
             " heights: radios.map((b) => Math.round(b.labels[0]?.getBoundingClientRect().height ?? 0)),"
             " focused: r.contains(document.activeElement)}")
    said = "const s = document.getElementById('voices-said'); return s ? s.textContent.trim() : null"
    focused = "return document.activeElement?.id ?? null"
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map(w => w.textContent.trim())"
    window = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n')
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=shutil.which("true") or "/bin/true")
    with window as browser:
        def page(meeting: Path) -> bool:
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
            return wait_for(browser, lambda b: b.execute_script(
                "return document.querySelectorAll('#meeting .transcript .lines .who').length") > 0, 15)

        def keys(*pressed: str) -> None:
            for key in pressed:
                ActionChains(browser).send_keys(key).perform()
                time.sleep(0.15)

        page(called)
        wait_for(browser, lambda b: b.execute_script(asked) is not None, 5)
        got = browser.execute_script(asked)
        check("a dated transcript with a call's line: the page asks « Combien de personnes vous parlaient ? », a status, its"
              " answers 1 · 2 · 3 · 4 · 5+ one radio group named by it and its hint, none chosen, no focus taken (PDR-0011 4);"
              " the question its one live line, the region none",
              got is not None and got["role"] is None and got["status"] == ["voices-line"]
              and got["legend"] == "Combien de personnes vous parlaient\u202f?"
              and got["hint"] == "sans vous compter · pour distinguer leurs voix sur les lignes de l’appel"
              and got["described"] == "voices-hint" and got["answers"] == ["1", "2", "3", "4", "5+"] and got["names"] == 1
              and got["checked"] == [] and not got["focused"], got)
        check("each answer a target of at least 44 px (WCAG 2.2 2.5.8, PDR-0011)", got is not None and min(got["heights"] or [0]) >= 44,
              got and got["heights"])
        check("ignored: nothing is split, the call's lines keep « Les autres », nothing written",
              browser.execute_script(whos) == ["Vous", "Les autres", "Les autres"] and hint() is None,
              [browser.execute_script(whos), hint()])
        violations = axe_violations(browser) if got else [("the question absent", None, 0, [])]
        check("axe: the question asked, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, "DW fr light, asked")
        shot_themed(browser, "d202-asked-fr-light", "light")  # beside D201's board 1
        # One Tab stop: from the first answer, Tab leaves the group; Shift+Tab comes back to it.
        browser.execute_script("document.getElementById('voices-1')?.focus()")
        keys(Keys.TAB)
        left = browser.execute_script(focused)
        ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
        time.sleep(0.15)
        back = browser.execute_script(focused)
        answers = ("voices-1", "voices-2", "voices-3", "voices-4", "voices-more")
        check("the answers are one Tab stop: Tab leaves them, Shift+Tab comes back (WAI-ARIA APG radio group), nothing answered",
              left not in answers and back in answers and hint() is None, [left, back, hint()])
        browser.execute_script("document.getElementById('voices-1')?.focus()")
        keys(Keys.ARROW_RIGHT, Keys.ARROW_RIGHT)
        time.sleep(1)
        moved = [browser.execute_script(focused), browser.execute_script(asked)["checked"], hint()]
        check("the arrows move the choice, never answering: « 3 » chosen, nothing kept yet", moved == ["voices-3", ["3"], None], moved)
        browser.execute_script("const l = document.getElementById('voices-line'); if (l) l.dataset.dw = 'asked'")
        keys(Keys.ENTER)
        kept = wait_for(browser, lambda b: hint() == 3 and b.execute_script(said) == "3 personnes vous parlaient.", 5)
        live = browser.execute_script("const l = document.getElementById('voices-line'); return l ? [l.dataset.dw ?? null,"
                                      " l.getAttribute('role'), l.contains(document.getElementById('voices-said'))] : null")
        check("Enter answers: « 3 » kept in voices.json's hint, the question folded into « 3 personnes vous parlaient. », said"
              " in the same live line that asked (a status announced on change, never a new one), the focus on « Modifier »",
              kept and live == ["asked", "status", True] and browser.execute_script(focused) == "voices-change"
              and browser.execute_script("return document.getElementById('voices-change')?.textContent.trim()") == "Modifier",
              [hint(), browser.execute_script(said), live, browser.execute_script(focused)])
        keys(Keys.ENTER)
        reopened = wait_for(browser, lambda b: b.execute_script(focused) == "voices-3", 5)
        check("« Modifier » unfolds the answers, the one kept chosen and focused", reopened and browser.execute_script(asked)["checked"] == ["3"],
              [browser.execute_script(focused), browser.execute_script(asked)])
        # Space on the answer already checked (ines, #1722): its keydown answers; neither the click its keyup fires on the
        # radio nor that keyup on « Modifier », focused by then, may answer again or unfold the answers. A real key, through
        # Mutter: WebDriver's own keys may not play the activation a keyup gives.
        browser.execute_script("window.given = 0; const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " { if (asked === 'voices_given') window.given += 1; return real.invoke(asked, ...rest); } };"
                               " window.restore = () => { window.__TAURI__.core = real; };")
        sent = real_keys("0020")
        wait_for(browser, lambda b: b.execute_script(said) == "3 personnes vous parlaient.", 5)
        time.sleep(1)
        once = [sent, browser.execute_script("return window.given"), hint(), browser.execute_script(said), browser.execute_script(focused)]
        browser.execute_script("window.restore()")
        check("a real Space on the answer already checked answers once: one voices_given, « 3 » kept and said, the focus on"
              " « Modifier », the answers not unfolded again", once == [True, 1, 3, "3 personnes vous parlaient.", "voices-change"], once)
        keys(Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script(focused) == "voices-3", 5)
        keys(Keys.ARROW_RIGHT, Keys.ARROW_RIGHT, Keys.SPACE)
        field = wait_for(browser, lambda b: b.execute_script(focused) == "voices-exact", 5)
        exact = browser.execute_script(
            "const f = document.getElementById('voices-exact'); return f ? [f.type, f.min, f.max, f.labels[0]?.textContent.trim() ?? f.getAttribute('aria-label'),"
            " document.getElementById('voices-exact-hint')?.textContent.trim()] : null")
        check("« 5+ » by Space: a number field in the same place, focused, 5 to 20, labelled, its hint « De 5 à 20, sans vous compter »",
              field and exact == ["number", "5", "20", "Nombre de personnes", "De 5 à 20, sans vous compter"] and hint() == 3, [exact, hint()])
        violations = axe_violations(browser) if field else [("the field absent", None, 0, [])]
        check("axe: the exact number's field, WCAG 2.2 A and AA, no violation", violations == [], violations)
        shot_themed(browser, "d202-exact-fr-light", "light")  # board 2, « 5+ »
        keys("4", Keys.ENTER)
        refused = wait_for(browser, lambda b: b.execute_script(
            "const s = document.getElementById('voices-exact-said'); return s && !s.hidden ? s.textContent.trim() : ''"), 5)
        check("4 refused: « Saisissez un nombre de 5 à 20. » under the field, the field invalid and kept, nothing written",
              refused and browser.execute_script("return document.getElementById('voices-exact-said').textContent.trim()") == "Saisissez un nombre de 5 à 20."
              and browser.execute_script("return document.getElementById('voices-exact').getAttribute('aria-invalid')") == "true"
              and browser.execute_script(focused) == "voices-exact" and hint() == 3,
              [browser.execute_script("return document.getElementById('voices-exact-said')?.textContent"), browser.execute_script(focused), hint()])
        browser.execute_script("document.getElementById('voices-exact')?.select()")
        keys("21", Keys.ENTER)
        time.sleep(1)
        above = [browser.execute_script("const s = document.getElementById('voices-exact-said'); return s && !s.hidden"),
                 browser.execute_script("return document.getElementById('voices-exact')?.getAttribute('aria-invalid') ?? null"),
                 browser.execute_script(focused), hint()]
        check("21 refused, past the upper bound: the field still invalid and focused, nothing written (ines, #1722)",
              above == [True, "true", "voices-exact", 3], above)
        browser.execute_script("document.getElementById('voices-exact')?.select()")
        keys("7", Keys.ENTER)
        seven = wait_for(browser, lambda b: hint() == 7 and b.execute_script(said) == "7 personnes vous parlaient.", 5)
        check("7 and Enter: kept, said « 7 personnes vous parlaient. »", seven, [hint(), browser.execute_script(said)])
        # By pointer: « Modifier », « 5+ », « Retour » gives the answers back; « 1 » answers at once.
        browser.find_element(By.ID, "voices-change").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "voices-more"), 5)
        # The question's words a node marked now: through « 5+ » and « Retour » the live line keeps them, never says them again.
        browser.execute_script("const t = document.getElementById('voices-line')?.firstChild; if (t) t.dwAsked = true")
        browser.execute_script("document.getElementById('voices-more').labels[0].click()")
        reopened = wait_for(browser, lambda b: b.find_elements(By.ID, "voices-exact-back"), 5)
        opened = [bool(reopened), browser.execute_script("return document.getElementById('voices-exact')?.value ?? null"),
                  browser.execute_script(focused)]
        check("« 5+ », already checked, clicked: the exact number's field opens, 7 in it, focused (ines, #1722)",
              opened == [True, "7", "voices-exact"], opened)
        if not reopened:
            return
        browser.find_element(By.ID, "voices-exact-back").click()
        back = wait_for(browser, lambda b: b.find_elements(By.ID, "voices-1") and not b.find_elements(By.ID, "voices-exact"), 5)
        unsaid = browser.execute_script("return document.getElementById('voices-line')?.firstChild?.dwAsked === true")
        check("« Retour » gives the answers back, nothing changed, the focus on « 5+ » that holds the 7 kept, the question"
              " not said again (its words the same node in the live line through « 5+ » and « Retour »)",
              back and hint() == 7 and unsaid and browser.execute_script(focused) == "voices-more",
              [back, hint(), unsaid, browser.execute_script(focused)])
        browser.execute_script("document.getElementById('voices-1').labels[0].click()")
        one = wait_for(browser, lambda b: hint() == 1 and b.execute_script(said) == "1 personne vous parlait.", 5)
        check("« 1 » clicked: answered at once, « 1 personne vous parlait. »", one, [hint(), browser.execute_script(said)])
        violations = axe_violations(browser) if one else [("the answer absent", None, 0, [])]
        check("axe: the question answered, WCAG 2.2 A and AA, no violation", violations == [], violations)
        shot_themed(browser, "d202-answered-fr-light", "light")  # board 2, answered
        page(called)
        check("the answer is the meeting's: the page opened again says it", wait_for(browser, lambda b: b.execute_script(said) == "1 personne vous parlait.", 5),
              browser.execute_script(said))
        for meeting, why in ((alone, "no line of the call"), (undated, "a transcript not dated")):
            page(meeting)
            check(f"{why}: nothing asked", browser.execute_script(region) is None)
        # The focus leaving the answers with another number chosen by the arrows answers it, once (ines, #1722).
        page(called)
        wait_for(browser, lambda b: b.find_elements(By.ID, "voices-change"), 5)
        browser.find_element(By.ID, "voices-change").click()
        wait_for(browser, lambda b: b.execute_script(focused) == "voices-1", 5)
        browser.execute_script("window.given = 0; const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " { if (asked === 'voices_given') window.given += 1; return real.invoke(asked, ...rest); } };"
                               " window.restore = () => { window.__TAURI__.core = real; };")
        keys(Keys.ARROW_RIGHT, Keys.ARROW_RIGHT, Keys.TAB)
        wait_for(browser, lambda b: b.execute_script(said) == "3 personnes vous parlaient.", 5)
        time.sleep(1)
        left = [browser.execute_script("return window.given"), hint(), browser.execute_script(said)]
        browser.execute_script("window.restore()")
        check("the arrows to « 3 », then Tab out of the answers: answered once, « 3 » kept and said", left == [1, 3, "3 personnes vous parlaient."], left)
        # Settings' « Moteurs », under the models: « Distinguer les voix des autres », on by default; off, nothing asked.
        # Under the models, not in « Après un enregistrement » as D201's board 6 drew it: there it pushed the models past
        # the Store shot's frame (D123, D176; 1176 px needed, design-backlog, the coordinator, 2026-12-19).
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "voices-told"), 10)
        got = browser.execute_script("const b = document.getElementById('voices-told'); return b ? [b.checked, b.getAttribute('role'),"
                                     " b.closest('label')?.textContent ?? '', b.closest('section')?.querySelector('h2')?.textContent ?? null,"
                                     " b.closest('label') === b.closest('section')?.lastElementChild] : null")
        check("Settings' « Moteurs » end on « Distinguer les voix des autres », under the models, a switch, on by default",
              got is not None and got[0] is True and got[1] == "switch" and "Distinguer les voix des autres" in got[2]
              and got[3] == "Moteurs" and got[4] is True, got)
        browser.find_element(By.ID, "voices-told").click()
        off = wait_for(browser, lambda b: "voices = false" in window.file.read_text(), 3)
        page(called)
        check("turned off: kept in the settings, and the meeting asks nothing", off and browser.execute_script(region) is None, [off, window.file.read_text()])
    (called / "voices.json").unlink()
    window = Window(meetings, "en_US.UTF-8", 'after = "nothing"\nreminder = false\nappearance = "dark"\n')
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=shutil.which("true") or "/bin/true")
    with window as browser:
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{called.name}")
        wait_for(browser, lambda b: b.execute_script(asked) is not None, 15)
        got = browser.execute_script(asked)
        check("in English: « How many people were talking to you? », « not counting you · … »",
              got is not None and got["legend"] == "How many people were talking to you?"
              and got["hint"] == "not counting you · to tell their voices apart on the call’s lines", got)
        violations = axe_violations(browser) if got else [("the question absent", None, 0, [])]
        check("axe: the question asked, English dark, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, "DW en dark, asked")
        shot_themed(browser, "d202-asked-en-dark", "dark")
        browser.execute_script("document.getElementById('voices-more')?.labels[0].click()")
        wait_for(browser, lambda b: b.find_elements(By.ID, "voices-exact"), 5)
        violations = axe_violations(browser)
        check("axe: the exact number's field, English dark, no violation", violations == [], violations)
        layout_audit(browser, "DW en dark, the exact number")


def voices_on_the_lines(now: dt.datetime) -> None:
    """DX. D202 (b), PDR-0011 3: a `voices.json` aligned on the transcript (`aligned_on` its `made`) tells the call's
    lines apart: each line a turn covers reads « Voix 1 », « Voix 2 »…, marked by a shape too (a dot, a ring, a square,
    never colour alone, D201's drawing); a line no turn covers keeps « Les autres », « Vous » is never split. A
    `voices.json` aligned on another transcript, or one whose hint is 1, changes nothing. Naming one voice names every
    line of it (D113), « Toutes les lignes de cette voix (n) » chosen by default. In both languages; axe in French
    light and English dark, the layout audit (D157)."""
    print("DX. the call's lines read « Voix 1 », « Voix 2 » from voices.json, one name names a voice (D202)")
    meetings = WORK / "voices-lines"
    told, other, one = (meetings / name for name in ("2026-12-02_10-00", "2026-12-02_11-00", "2026-12-02_12-00"))
    made = "2026-12-02T10:30:00+01:00"
    tracks = ("remote", "remote", "remote", "remote", "remote", "local")
    for at, meeting in enumerate((told, other, one)):
        session(meeting, now - dt.timedelta(hours=3 - at), 1, {}, form="v3")
        segments = "".join(
            json.dumps({"type": "segment", "speaker": "me" if track == "local" else "others", "track": track, "voice": None,
                        "start": 2.0 * index, "end": 2.0 * index + 1.5, "text": f"Phrase {index + 1}."}) + "\n"
            for index, track in enumerate(tracks))
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            + segments + '{"type":"complete","duration":12.0,"made":"' + made + '"}\n')
    turns = [{"track": "remote", "start": 0.0, "voice": "1"}, {"track": "remote", "start": 2.0, "voice": "2"},
             {"track": "remote", "start": 4.0, "voice": "1"}, {"track": "remote", "start": 6.0, "voice": "3"}]
    for meeting, aligned_on, hint, told_turns in ((told, made, 2, turns), (other, "2026-12-01T09:00:00+01:00", 2, turns), (one, made, 1, [])):
        (meeting / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": hint, "aligned_on": aligned_on, "engine": "e",
                                                         "model": "m", "made": made, "told": told_turns}))
    whos = ("return [...document.querySelectorAll('#meeting .transcript .lines .who')].map((w) => [w.textContent.trim(),"
            " w.querySelector('.voice-mark')?.dataset.shape ?? null, w.querySelector('.voice-mark')?.getAttribute('aria-hidden') ?? null])")
    # English first: French then names a voice, which writes the transcript.
    for language, look, voice, others, you in (("en_US.UTF-8", 'appearance = "dark"\n', "Voice", "Others", "You"),
                                               ("fr_FR.UTF-8", "", "Voix", "Les autres", "Vous")):
        # No step runs on opening a meeting (`voices_run` follows a transcript written or a number given): what is
        # read is the voices.json written here.
        window = Window(meetings, language, 'after = "nothing"\nreminder = false\n' + look)
        with window as browser:
            def page(meeting: Path) -> bool:
                browser.execute_script("location.hash = '#/'")
                wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
                return wait_for(browser, lambda b: len(b.execute_script(whos)) == 6, 15)

            page(told)
            got = browser.execute_script(whos)
            check(f"{language}: each line a turn covers reads « {voice} n », marked by a dot, a ring, a dot again, a square, hidden from"
                  f" screen readers; the line no turn covers « {others} », « {you} » never split (PDR-0011 3)",
                  got == [[f"{voice} 1", "0", "true"], [f"{voice} 2", "1", "true"], [f"{voice} 1", "0", "true"], [f"{voice} 3", "2", "true"], [others, None, None],
                          [you, None, None]], got)
            looks = ("return [...document.querySelectorAll('#meeting .transcript .lines .who')].map((w) =>"
                     " [getComputedStyle(w).fontStyle, getComputedStyle(w).color])")
            got = browser.execute_script(looks)
            check(f"{language}: the line no turn covers says « {others} » in the design system's quiet tone, italic and its"
                  " colour neither a voice's nor « You »'s (D201's drawing, 3)",
                  len(got) == 6 and got[4][0] == "italic" and got[4][1] not in (got[0][1], got[5][1])
                  and all(style == "normal" for style, _ in got[:4] + got[5:]), got)
            # The shapes drawn, not only named: a filled dot, a ring (a border, no fill), a filled square (D201's drawing, 3).
            drawn = ("return [...document.querySelectorAll('#meeting .transcript .lines .voice-mark')].map((m) => {"
                     " const s = getComputedStyle(m); return [m.dataset.shape, s.borderTopWidth, s.borderRadius,"
                     " s.backgroundColor === 'rgba(0, 0, 0, 0)' || s.backgroundColor === 'transparent' ? 'none' : 'filled'] })")
            got = browser.execute_script(drawn)
            shapes = {shape: (border, radius, fill) for shape, border, radius, fill in got}
            check(f"{language}: the marks drawn apart: a filled round dot, a ring with no fill, a filled square",
                  len(got) == 4 and len(shapes) == 3 and shapes["0"][0] == "0px" and shapes["0"][1] not in ("0px", "") and shapes["0"][2] == "filled"
                  and shapes["1"][0] == "2px" and shapes["1"][1] not in ("0px", "") and shapes["1"][2] == "none"
                  and shapes["2"][0] == "0px" and shapes["2"][1] == "0px" and shapes["2"][2] == "filled", got)
            if language.startswith("fr"):
                violations = axe_violations(browser)
                check("axe: the call's voices on the lines, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
                layout_audit(browser, "DX fr light, the voices")
                shot_themed(browser, "d202-lines-fr-light", "light")  # board 3
                for meeting, why in ((other, "a voices.json aligned on another transcript"), (one, "a voices.json whose hint is 1")):
                    page(meeting)
                    time.sleep(1)
                    got = [w[0] for w in browser.execute_script(whos)]
                    check(f"{why}: the call's lines keep « Les autres », in their own tone", got == ["Les autres"] * 5 + ["Vous"]
                          and all(style == "normal" for style, _ in browser.execute_script(looks)), [got, browser.execute_script(looks)])
                # Naming the first voice: « Toutes les lignes de cette voix (2) » chosen by default, both its lines named.
                page(told)
                first = browser.find_elements(By.CSS_SELECTOR, "#meeting .transcript .lines .who")[0]
                browser.execute_script("arguments[0].focus()", first)
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                wait_for(browser, lambda b: b.find_elements(By.ID, "voice-name"), 5)
                scope = browser.execute_script(
                    "const a = document.getElementById('voice-all'); const l = document.getElementById('voice-line');"
                    " return a && l ? [a.checked, l.checked, a.labels[0]?.textContent.trim()] : null")
                check("a line with a voice: « Toutes les lignes de cette voix (2) » chosen by default (D201's drawing, 4)",
                      scope == [True, False, "Toutes les lignes de cette voix (2)"], scope)
                shot_themed(browser, "d202-name-voice-fr-light", "light")  # board 4
                browser.find_element(By.ID, "voice-name").send_keys("Maya")
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                named = wait_for(browser, lambda b: [w[0] for w in b.execute_script(whos)] == ["Maya", "Voix 2", "Maya", "Voix 3", "Les autres", "Vous"], 5)
                check("one name names every line of that voice, and those alone; the name drawn with no shape (D113)", named
                      and [w[1] for w in browser.execute_script(whos)] == [None, "1", None, "2", None, None], browser.execute_script(whos))
                page(told)
                got = [w[0] for w in browser.execute_script(whos)]
                check("the name is the meeting's: the page opened again says it", got == ["Maya", "Voix 2", "Maya", "Voix 3", "Les autres", "Vous"], got)
            else:
                violations = axe_violations(browser)
                check("axe: the call's voices on the lines, English dark, WCAG 2.2 A and AA, no violation", violations == [], violations)
                layout_audit(browser, "DX en dark, the voices")
                shot_themed(browser, "d202-lines-en-dark", "dark")


# The voices program played (D239): what it was asked with, then the service's failure while `untold` is there, else the
# voices of the call's lines, two of them.
SERVICE_VOICES = r'''#!/bin/sh
here="$(dirname "$0")"
echo "$*" >> "$here/asked"
if [ -e "$here/untold" ]; then
  echo '{"event": "failed", "code": "provider.refused_key"}'
  echo "kitokey-voices: the service refused the key" >&2
  exit 1
fi
python3 -c "import json, pathlib, sys; f = pathlib.Path(sys.argv[1], 'voices.json'); kept = json.loads(f.read_text());
lines = [json.loads(l) for l in pathlib.Path(sys.argv[1], 'transcript.jsonl').read_text().splitlines()];
made = [l.get('made') for l in lines if l.get('type') == 'complete'];
calls = [l for l in lines if l.get('track') == 'remote'];
told = [{'track': 'remote', 'start': l['start'], 'voice': str(n % 2 + 1)} for n, l in enumerate(calls)];
kept.update(made='2026-12-03T10:31:00+01:00', aligned_on=made[0], engine='e', model='m', told=told); f.write_text(json.dumps(kept) + chr(10))" "$1"
'''


def voices_by_a_service(now: dt.datetime) -> None:
    """EF. D239: the voices told by the online service Settings name, the program played. It fails: the meeting's page says
    in the warning banner that the transcript is intact, why, and what to do, an alert that takes no focus (WCAG 2.2 SC
    4.1.3); the transcript is the same, its lines keep « Les autres », and nothing else is started in its place. « Réessayer »
    runs the step again: told another number of voices than the one given, the page says both. A confidential meeting's are
    told on this computer whatever Settings name (D60). Axe and the layout audit (D157) in French light and English dark."""
    print("EF. the voices told by a service: why it failed and « Réessayer », another number of voices said, confidential never sent (D239)")
    played = WORK / "voices-service"
    played.mkdir()
    program, asked, untold = (played / name for name in ("kitokey-voices", "asked", "untold"))
    program.write_text(SERVICE_VOICES)
    program.chmod(0o755)
    models = played / "data" / "kitokey" / "models"
    models.mkdir(parents=True)
    for name in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
        (models / name).write_bytes(b"\0" * 16)
    runs = lambda: asked.read_text().splitlines() if asked.is_file() else []
    # The service on this computer: its host asks no agreement, so that what is read here is the step alone.
    settings = ('after = "nothing"\nreminder = false\nvoices_provider = "http://127.0.0.1:9"\nvoices_model = "a-model"\n')
    banner = ("const b = document.getElementById('voices-untold'); return b && {shown: b.getClientRects().length > 0,"
              " said: document.getElementById('voices-untold-said').textContent, role: b.getAttribute('role'),"
              " again: document.getElementById('voices-again').textContent.trim()}")
    said = "return document.getElementById('voices-said')?.textContent.trim() ?? null"
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map(w => w.textContent.trim())"
    focused = "return document.activeElement?.id ?? null"
    for language, theme, look, others, you, voice, why, again, given, number in (
        ("fr_FR.UTF-8", "light", "", "Les autres", "Vous", "Voix",
         "Les voix n’ont pas été distinguées, la transcription est intacte. Le service a refusé la clé d’API. Saisissez-la à nouveau dans les Réglages.",
         "Réessayer", "3 personnes vous parlaient.", "3 personnes vous parlaient, Kitokey a distingué 2 voix."),
        ("en_US.UTF-8", "dark", 'appearance = "dark"\n', "Others", "You", "Voice",
         "The voices weren’t told apart, the transcript is intact. The service rejected the API key. Enter it again in Settings.",
         "Try again", "3 people were talking to you.", "3 people were talking to you, Kitokey found 2 voices."),
    ):
        short = language[:2]
        meetings = played / short
        open_, private = (meetings / name for name in ("2026-12-03_10-00", "2026-12-03_11-00"))
        for at, meeting in enumerate((open_, private)):
            session(meeting, now - dt.timedelta(hours=2 - at), 1, {}, form="v3")
            segments = "".join(
                json.dumps({"type": "segment", "speaker": "me" if track == "local" else "others", "track": track, "voice": None,
                            "start": 2.0 * index, "end": 2.0 * index + 1.5, "text": f"Phrase {index + 1}."}) + "\n"
                for index, track in enumerate(("local", "remote", "remote")))
            (meeting / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                + segments + '{"type":"complete","duration":6.0,"made":"2026-12-03T10:30:00+01:00"}\n')
        (private / "confidential").touch()
        transcript = (open_ / "transcript.jsonl").read_bytes()
        asked.unlink(missing_ok=True)
        untold.touch()
        window = Window(meetings, language, settings + look)
        window.env.update(XDG_DATA_HOME=str(played / "data"), KITOKEY_VOICES=str(program))
        with window as browser:
            def page(meeting: Path) -> bool:
                browser.execute_script("location.hash = '#/'")
                wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting-actions"), 5)
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
                return wait_for(browser, lambda b: b.find_elements(By.ID, "voices-3"), 15)

            page(open_)
            got = browser.execute_script(banner)
            check(f"{short}, {theme}: nothing failed yet, no banner", got is not None and not got["shown"], got)
            browser.execute_script("document.getElementById('voices-3').labels[0].click()")
            wait_for(browser, lambda b: (b.execute_script(banner) or {}).get("shown"), 15)
            got = browser.execute_script(banner)
            check(f"{short}, {theme}: the service refused the key: the page says the transcript is intact, why, and what to do, « {again} »"
                  " beside it, an alert", got == {"shown": True, "said": why, "role": "alert", "again": again}, got)
            check(f"{short}, {theme}: the focus stays where the number was given, never taken by the alert (WCAG 2.2 SC 4.1.3)",
                  browser.execute_script(focused) == "voices-change", browser.execute_script(focused))
            check(f"{short}, {theme}: the number is kept and said alone, the lines keep « {others} », the transcript the same to the byte",
                  browser.execute_script(said) == given and browser.execute_script(whos) == [you, others, others]
                  and (open_ / "transcript.jsonl").read_bytes() == transcript, [browser.execute_script(said), browser.execute_script(whos)])
            time.sleep(1)
            check(f"{short}, {theme}: the service alone was asked, once: nothing started in its place",
                  len(runs()) == 1 and "--provider http://127.0.0.1:9 --model a-model" in runs()[0], runs())
            violations = axe_violations(browser)
            check(f"axe: why the service failed, {short} {theme}, WCAG 2.2 A and AA, no violation", violations == [], violations)
            layout_audit(browser, f"EF {short} {theme}, untold")
            shot_themed(browser, f"d239-untold-{short}-{theme}", theme)
            # By the keyboard: from « Modifier », Tab reaches it, Enter runs the step again.
            untold.unlink()
            ActionChains(browser).send_keys(Keys.TAB).perform()
            reached = browser.execute_script(focused)
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            told = wait_for(browser, lambda b: b.execute_script(said) == number, 15)
            check(f"{short}, {theme}: Tab then Enter on « {again} » run the step again; two voices told for three people given: the page says both",
                  reached == "voices-again" and told and len(runs()) == 2, [reached, browser.execute_script(said), runs()])
            got = browser.execute_script(banner)
            check(f"{short}, {theme}: told, the banner is gone, the lines read « {voice} 1 » and « {voice} 2 », the focus on what stays",
                  got is not None and not got["shown"] and browser.execute_script(whos) == [you, f"{voice} 1", f"{voice} 2"]
                  and browser.execute_script(focused) == "voices-change", [got, browser.execute_script(whos), browser.execute_script(focused)])
            violations = axe_violations(browser)
            check(f"axe: another number of voices said, {short} {theme}, no violation", violations == [], violations)
            layout_audit(browser, f"EF {short} {theme}, another number")
            shot_themed(browser, f"d239-other-number-{short}-{theme}", theme)
            page(private)
            browser.execute_script("document.getElementById('voices-2').labels[0].click()")
            wait_for(browser, lambda b: len(runs()) == 3, 15)
            check(f"{short}, {theme}: a confidential meeting's voices told on this computer, the service never asked (D60)",
                  len(runs()) == 3 and "--segmentation" in runs()[2] and "--provider" not in runs()[2], runs())
