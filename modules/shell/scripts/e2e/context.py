"""The window's e2e: context (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, buttons_fit, shot_themed
from e2e.page import BAR_H, BAR_W, context_opened, drawn_under, press, tab_for
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, stop_from_small, tray_click, wait_for


def context_before_start(now: dt.datetime) -> None:
    """BB. The context typed before the start (D91, board 5): in the bar's row at rest, kept for the
    next recording until the user clears it — its ✕, or emptied —, said under the row while kept; Enter
    in it starts the recording; the new meeting's context.txt once its session.json is there, under
    D59's rules; another meeting being made does not close it; recording, the shell takes none."""
    print("BB. the context before the start: in the row at rest, kept until cleared and said so, Enter starts, the next meeting's context.txt, open while another is made (D91)")
    model = WORK / "before-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = f'after = "transcript"\nreminder = false\nmodel = "{model}"\n'
    focused = "const a = document.activeElement; return a.id || a.className"
    field = ("const a = document.getElementById('small-next-context'); const k = document.getElementById('small-context-kept');"
             "const x = document.getElementById('small-context-clear'); const seen = (e) => !!e && e.getClientRects().length > 0;"
             "if (!a) return {shown: false, in_row: false, value: null};"
             "return {value: a.value, placeholder: a.placeholder, name: a.getAttribute('aria-label'), closed: a.readOnly || a.disabled, shown: seen(a),"
             " in_row: !!a.closest('.bar-row'), kept: k ? k.textContent : null, kept_shown: seen(k), clear: seen(x), clear_name: x ? x.getAttribute('aria-label') : null,"
             " described: (a.getAttribute('aria-describedby') || '').split(' '), height: " + BAR_H + "}")
    # The placeholder whole in its field (D125): its text measured in the field's own font against the room
    # inside its padding, and the field's own scroll, at the bar's one width, 440; 12 px to spare, as macOS's
    # and Windows' faces are wider or narrower than this one (the coordinator, 2026-11-29).
    placeholder_fits = ("const a = document.getElementById('small-next-context'); const s = getComputedStyle(a);"
                        "const c = document.createElement('canvas').getContext('2d'); c.font = `${s.fontStyle} ${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;"
                        "const room = a.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight);"
                        "return {text: a.placeholder, needs: Math.ceil(c.measureText(a.placeholder).width), room: Math.floor(room),"
                        " scroll: [a.scrollWidth, a.clientWidth], width: " + BAR_W + ","
                        " others: (arguments[0] || []).map((t) => [t, Math.floor(room) - Math.ceil(c.measureText(t).width)])}")
    fits = ("const e = document.scrollingElement; const p = document.getElementById('small');"
            "const out = [...p.querySelectorAll('*')].filter(x => { const r = x.getBoundingClientRect(); return r.width > 0 && r.height > 0"
            " && (r.left < -0.5 || r.right > innerWidth + 0.5 || r.bottom > innerHeight + 0.5); }).map(x => x.id || x.className.baseVal || x.className);"
            "const cut = [...p.querySelectorAll('.bar-row button, .bar-lines p')].filter(x => x.getClientRects().length && x.scrollWidth > x.clientWidth + 1).map(x => x.textContent);"
            "const f = document.getElementById('small-next-context').getBoundingClientRect();"
            "return {scroll: [e.scrollHeight, e.clientHeight, e.scrollWidth, e.clientWidth], out, cut, size: [" + BAR_W + ", " + BAR_H + "], field: Math.round(f.width),"
            " page: Math.ceil(p.getBoundingClientRect().height)}")

    def keys(browser, *pressed) -> None:
        ActionChains(browser).send_keys(*pressed).perform()
        time.sleep(0.2)

    def asked(browser, command: str, args: dict | None = None):
        """A command of the shell, as the page asks it: its answer, or « refused: » and why."""
        return browser.execute_async_script(
            "const done = arguments[arguments.length - 1];"
            "window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(done, (why) => done('refused: ' + JSON.stringify(why)))",
            command, args or {})

    def kept(browser) -> str:
        return asked(browser, "next_context")["text"]

    def fit(browser, what: str, wide: int = 120) -> None:
        holds = lambda got: (got["scroll"][0] <= got["scroll"][1] and got["scroll"][2] <= got["scroll"][3] and not got["out"] and not got["cut"]
                             and got["size"][0] == 440 and abs(got["size"][1] - got["page"]) <= 1 and got["field"] >= wide)
        wait_for(browser, lambda b: holds(b.execute_script(fits)), 3)
        got = browser.execute_script(fits)
        check(f"{what}: 440 wide, the field at least {wide} px, as tall as it shows, nothing overflows or is cut", holds(got), got)

    def tab_round(browser, count: int) -> list[str]:
        reached = []
        for _ in range(count):
            keys(browser, Keys.TAB)
            reached.append(browser.execute_script(focused))
        return reached

    said = "Budget du T4 avec Inès Durand et l’équipe achats."
    then = "Point d’étape avec Siobhán O’Neill."
    meetings = WORK / "before-fr-light"
    meetings.mkdir()
    meeting = meetings / "2026-10-18_12-00"
    with Window(meetings, "fr_FR.UTF-8", settings, small=True) as browser:
        wait_for(browser, lambda b: b.execute_script(focused) == "small-record", 10)
        wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48, 3)
        got = browser.execute_script(field)
        check("fr light: at rest, the context's field is in the row, empty, named by what it shows (D168, WCAG 2.2 SC 2.5.3), open; no ✕, no sentence, the bar 48 high",
              got["in_row"] and got["shown"] and got["value"] == "" and got["placeholder"] == "Sujet de l’appel, participants"
              and got["name"] == got["placeholder"] and not got["closed"]
              and not got["clear"] and not got["kept_shown"] and got["height"] == 48, got)
        if not got["shown"]:
            return
        fit(browser, "fr light: at rest, the field empty")
        violations = axe_violations(browser)
        check("fr light: the bar at rest, its context's field shown: axe finds no violation of WCAG 2.2 A and AA (D168)", violations == [], violations)
        got = browser.execute_script(placeholder_fits)
        # Measured: what the sentence leaves, for whoever changes it next (D125, the coordinator, 2026-11-29).
        print(f"    measured: fr light, at 440 px, the field's room {got['room']} px; « {got['text']} » leaves {got['room'] - got['needs']} px;"
              + "".join(f" « {text} » would leave {left} px;" for text, left in got["others"]))
        check("fr light: at rest, 440 wide, the placeholder « Sujet de l’appel, participants » whole in its field, 12 px to spare for other fonts (D125)",
              got["width"] == 440 and got["needs"] + 12 <= got["room"] and got["scroll"][0] <= got["scroll"][1], got)
        order = tab_round(browser, 5)
        check("fr light: Tab goes round the row — options, whole window, hide, the context, then ● — as board 5 orders it from the context",
              order == ["small-more", "small-full", "small-hide", "small-next-context", "small-record"], order)
        back_tab = lambda b: ActionChains(b).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
        back_tab(browser)
        time.sleep(0.2)
        keys(browser, said)
        got = browser.execute_script(field)
        check("fr light: typed at rest, the ✕ is offered, named, and under the row it is said kept for the next recording until cleared",
              got["value"] == said and got["clear"] and got["clear_name"] == "Effacer le contexte" and got["kept_shown"]
              and got["kept"] == "Conservé pour le prochain enregistrement." and "small-context-kept" in got["described"], got)
        held = wait_for(browser, lambda b: kept(b) == said, 3)
        check("fr light: typed at rest, the shell keeps it for the next recording; nothing is written anywhere yet",
              held and not any(meetings.iterdir()), [kept(browser), sorted(p.name for p in meetings.iterdir())])
        fit(browser, "fr light: at rest, a context kept, its sentence under the row")
        check("fr light: kept, the bar grows by its line", browser.execute_script("return " + BAR_H) > 48, browser.execute_script("return " + BAR_H))
        time.sleep(0.3)
        shot_themed(browser, "d91-context-rest-fr-light", "light")
        order = tab_round(browser, 2)
        check("fr light: filled, Tab goes from the context to its ✕, then ●", order == ["small-context-clear", "small-record"], order)
        # One field: the options at rest hold none of their own.
        press(browser, "small-more")
        wait_for(browser, lambda b: any(e.is_displayed() for e in b.find_elements(By.ID, "small-check")), 3)
        got = browser.execute_script("return [document.getElementById('small-context').getClientRects().length, document.getElementById('small-next-context').value]")
        check("fr light: the options opened at rest hold no second field; the row's keeps the context", got == [0, said], got)
        press(browser, "small-more")
        # Kept by the shell, not by the page: the bar drawn again shows it.
        browser.refresh()
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 10)
        drawn = wait_for(browser, lambda b: b.execute_script(field)["value"] == said and b.execute_script(field)["kept_shown"], 3)
        check("fr light: the bar drawn again, the context kept is shown, and said", drawn, browser.execute_script(field))
        # Over D59's 400 characters, the shell refuses it, what was kept stays.
        refused = asked(browser, "next_context_kept", {"text": "é" * 401})
        check("fr light: over 400 characters, the shell refuses it and keeps what it had",
              str(refused).startswith("refused:") and kept(browser) == said, [refused, kept(browser)])
        # Enter in the field starts the recording: the new meeting's context.txt, whole, beside its session.json.
        browser.find_element(By.ID, "small-next-context").click()
        keys(browser, Keys.END, Keys.ENTER)
        started = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
        written = wait_for(None, lambda b: (meeting / "context.txt").is_file() and (meeting / "context.txt").read_text() == said, 5)
        check("fr light: Enter in the field starts the recording; the context typed before is the new meeting's context.txt, whole, beside its session.json, nothing else",
              started and written and sorted(p.name for p in meeting.iterdir()) == ["context.txt", "session.json"],
              sorted(p.name for p in meeting.iterdir()) if meeting.exists() else None)
        got = browser.execute_script(field)
        check("fr light: recording, the row holds no field, nothing is said kept", not got["shown"] and not got["kept_shown"] and not got["clear"], got)
        press(browser, "small-more")
        shown = wait_for(browser, lambda b: b.execute_script("return document.getElementById('small-context').value") == said, 3)
        check("fr light: recording, the options' field is this meeting's and shows it", shown, browser.execute_script("return document.getElementById('small-context').value"))
        check("fr light: taken by this meeting, nothing is kept for the next", kept(browser) == "", kept(browser))
        # Recording, a context for the next is refused — a key typed as the tray starts one would land in the meeting after.
        late = asked(browser, "next_context_kept", {"text": "Tapé trop tard"})
        check("fr light: recording, the shell takes no context for the next, and what it kept stays",
              str(late).startswith("refused:") and kept(browser) == "", [late, kept(browser)])
        # Stopped: its transcript is made, slowly — another meeting being made —, the field open for the next.
        (WORK / "slow-hearing").touch()
        (WORK / "hearing-args").unlink(missing_ok=True)
        try:
            # Past the half-second in which the shell takes a second press for the same gesture.
            time.sleep(0.6)
            stop_from_small(browser)
            wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10)
            making = wait_for(None, lambda b: (WORK / "hearing-args").is_file(), 5)
            got = browser.execute_script(field)
            check("fr light: back at rest, the row's field is empty — the next meeting's own — while the one before is made",
                  making and got["shown"] and got["value"] == "" and not got["kept_shown"] and not (meeting / "transcript.jsonl").exists(), [making, got])
            browser.find_element(By.ID, "small-next-context").click()
            keys(browser, then)
            got = browser.execute_script(field)
            still = not (meeting / "transcript.jsonl").exists()
            check("fr light: another meeting being made does not close the field: typed, kept for the next",
                  still and not got["closed"] and got["value"] == then and wait_for(browser, lambda b: kept(b) == then, 3), [still, got])
            heard = wait_for(None, lambda b: (meeting / "transcript.jsonl").is_file(), 15)
            header = json.loads((meeting / "transcript.jsonl").read_text().splitlines()[0]) if heard else {}
            check("fr light: the meeting's transcript heard the context typed before its start", header.get("context") == said, header)
        finally:
            (WORK / "slow-hearing").unlink(missing_ok=True)
        # The next recording, started from the tray, takes what was kept.
        meeting.rename(meetings / "2026-10-18_11-00")
        tray_click("Démarrer")
        started = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
        written = wait_for(None, lambda b: (meeting / "context.txt").is_file() and (meeting / "context.txt").read_text() == then, 5)
        check("fr light: the next recording, started from the tray, takes the context kept", started and written,
              (meeting / "context.txt").read_text() if (meeting / "context.txt").is_file() else None)
        time.sleep(0.6)
        stop_from_small(browser)
        wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10)
        wait_for(None, lambda b: (meeting / "transcript.jsonl").is_file(), 15)
        # Cleared by its ✕: nothing is kept for the next, the sentence gone, the bar its row of 48 and nothing under it
        # but the meeting just stopped (D92's line), the focus in the field.
        browser.find_element(By.ID, "small-next-context").click()
        keys(browser, "Pour la suite")
        wait_for(browser, lambda b: kept(b) == "Pour la suite", 3)
        press(browser, "small-context-clear")
        row_alone = ("const lines = [...document.querySelectorAll('#small .bar-lines > *')].filter(e => e.id !== 'small-last' && e.getClientRects().length);"
                     " const p = document.getElementById('small'), l = document.getElementById('small-last');"
                     " return lines.length === 0 && Math.round(document.querySelector('#small .bar-row').getBoundingClientRect().height) === 48"
                     " && Math.abs(" + BAR_H + " - Math.ceil(p.getBoundingClientRect().height)) <= 1 && (l.hidden || l.getBoundingClientRect().height <= 20)")
        cleared = wait_for(browser, lambda b: kept(b) == "" and b.execute_script(row_alone), 3)
        got = browser.execute_script(field)
        check("fr light: cleared by its ✕, nothing is kept, nothing said of it, the row 48 high and D92's one line alone under it, the focus in the field",
              cleared and got["value"] == "" and not got["kept_shown"] and not got["clear"] and browser.execute_script(focused) == "small-next-context", [kept(browser), got])
        # A button of the small bar keeps its line and its height: the row's, and D92's « Ouvrir » (#1544, its attest at c3e752dc).
        buttons_fit(browser, "#small", "fr light, the small bar at rest")
        # Emptied by the keyboard too.
        keys(browser, "Encore")
        wait_for(browser, lambda b: kept(b) == "Encore", 3)
        ActionChains(browser).key_down(Keys.CONTROL).send_keys("a").key_up(Keys.CONTROL).send_keys(Keys.BACKSPACE).perform()
        emptied = wait_for(browser, lambda b: kept(b) == "" and not b.execute_script(field)["kept_shown"], 3)
        check("fr light: emptied by the keyboard, nothing is kept", emptied, [kept(browser), browser.execute_script(field)])

    meetings = WORK / "before-en-dark"
    meetings.mkdir()
    window = Window(meetings, "en_US.UTF-8", settings, small=True)
    window.env.update(GTK_THEME="Adwaita:dark")
    typed = "Q4 budget with Inès Durand and the purchasing team."
    with window as browser:
        wait_for(browser, lambda b: b.execute_script(focused) == "small-record", 10)
        got = browser.execute_script(placeholder_fits)
        print(f"    measured: en dark, at 440 px, the field's room {got['room']} px; « {got['text']} » leaves {got['room'] - got['needs']} px")
        check("en dark: at rest, 440 wide, the placeholder « Call topic, attendees » whole in its field, 12 px to spare for other fonts (D125)",
              got["text"] == "Call topic, attendees" and got["width"] == 440 and got["needs"] + 12 <= got["room"]
              and got["scroll"][0] <= got["scroll"][1], got)
        browser.find_element(By.ID, "small-next-context").click()
        keys(browser, typed)
        got = browser.execute_script(field)
        check("en dark: at rest, the row's field, its ✕, and the sentence kept for the next recording until cleared",
              got["placeholder"] == "Call topic, attendees" and got["name"] == got["placeholder"] and got["clear_name"] == "Clear context"
              and got["kept"] == "Kept for the next recording." and got["kept_shown"] and got["clear"] and not got["closed"], got)
        fit(browser, "en dark: at rest, a context kept")
        time.sleep(0.3)
        shot_themed(browser, "d91-context-rest-en-dark", "dark")
        wait_for(browser, lambda b: kept(b) == typed, 3)
    # Kitokey quit and started again: the context typed before the start is still kept for the next.
    with Window(meetings, "en_US.UTF-8", settings, small=True) as browser:
        wait_for(browser, lambda b: b.execute_script(focused) == "small-record", 10)
        again = wait_for(browser, lambda b: b.execute_script(field)["value"] == typed and b.execute_script(field)["kept_shown"], 5)
        check("en: Kitokey started again, the context typed before the start is still kept, and said", again, browser.execute_script(field))


def context_written(now: dt.datetime) -> None:
    """O. A meeting's context (D59): written during a recording, by the keyboard, heard by the
    transcript and the minutes; changed after, made again with it; the field closed meanwhile."""
    print("O. a meeting's context: written while recording, read by the transcript and the minutes, made again with it (D59)")
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()
    focused = lambda b: b.execute_script("return document.activeElement.id")
    fits = lambda b: b.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight];")
    count = lambda b, id_: b.execute_script("return document.getElementById(arguments[0]).textContent", f"{id_}-count")
    # The bar's window follows what it shows (`bar_fit`), after it: waited for, never a time.
    held = lambda b: wait_for(b, lambda b: fits(b)[0] <= fits(b)[1], 3)
    grown = "Math.abs(" + BAR_H + " - Math.ceil(document.getElementById('small').getBoundingClientRect().height)) <= 1"
    model = WORK / "context-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')

    def seen(browser, name: str) -> None:
        """A screenshot in the theme its name says."""
        time.sleep(0.3)
        shot_themed(browser, name, "light" if "light" in name.split("-") else "dark")

    def recording(name: str, language: str, dark: bool = False) -> tuple["Window", Path]:
        meetings = WORK / f"context-{name}"
        meetings.mkdir()
        window = Window(meetings, language, settings, small=True)
        if dark:
            window.env.update(GTK_THEME="Adwaita:dark")
        return window, meetings / "2026-10-18_12-00"

    def to_field(browser) -> bool:
        """By the keyboard alone: Tab to « Plus d’options », Enter, then Tab to the context's field (D90)."""
        for _ in range(6):
            if focused(browser) == "small-more":
                break
            keys(browser, Keys.TAB)
        if focused(browser) != "small-more":
            return False
        keys(browser, Keys.ENTER)
        for _ in range(6):
            if focused(browser) == "small-context":
                return True
            keys(browser, Keys.TAB)
        return focused(browser) == "small-context"

    said = "Budget du T4 avec Inès Durand, Jiří Novák et l’équipe achats."
    window, meeting = recording("fr", "fr_FR.UTF-8")
    with window as browser:
        # Started by the keyboard: the recording's gesture has the focus at rest — once the page has it.
        wait_for(browser, lambda b: focused(b) == "small-record", 10)
        keys(browser, Keys.ENTER)
        started = wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        more = browser.find_element(By.ID, "small-more")
        check("recording, the bar offers the context under « Plus d’options », closed", started and more.get_attribute("aria-label") == "Plus d’options"
              and more.get_attribute("aria-expanded") == "false" and not browser.find_element(By.ID, "small-context").is_displayed(), more.get_attribute("aria-label"))
        time.sleep(0.4)
        seen(browser, "d59-1-small-closed-light")
        check("closed, it holds in its window", held(browser), fits(browser))
        reached = to_field(browser)
        opened = wait_for(browser, lambda b: focused(b) == "small-context", 2)
        area = browser.find_element(By.ID, "small-context")
        check("the options opened by Enter, the field reached by Tab, named by its label",
              reached and opened and area.get_attribute("aria-label") == "De quoi parle la réunion ? Qui y participe ?"
              and area.get_attribute("placeholder") == area.get_attribute("aria-label"), (reached, focused(browser), area.get_attribute("aria-label")))
        # Opened, the options fade in from nothing (`settle`): WebDriver says the note is not displayed until the first
        # frame has drawn it, late on a loaded machine (e2e 51989726450). The window grown is checked with it.
        note = browser.find_element(By.ID, "small-note")
        both = wait_for(browser, lambda b: note.is_displayed() and b.execute_script("return " + grown), 3)
        check("open, the note on the transcript under it, the bar growing to hold both", both,
              browser.execute_script("const n = arguments[0]; return {hidden: n.hidden, opacity: getComputedStyle(n.closest('.small-live')).opacity,"
                                     " bar: " + BAR_H + ", shown: document.getElementById('small').getBoundingClientRect().height}", note))
        check("its count is said where a screen reader hears it, before a word is typed",
              browser.find_element(By.ID, "small-context-count").get_attribute("role") == "status"
              and area.get_attribute("aria-describedby") == "small-context-count"
              and count(browser, "small-context") == "400 caractères maximum · 400 restants", count(browser, "small-context"))
        keys(browser, said)
        left = 400 - len(said)
        counted = wait_for(browser, lambda b: count(b, "small-context") == f"400 caractères maximum · {left} restants", 2)
        check("the count follows each character typed", counted, count(browser, "small-context"))
        kept = wait_for(browser, lambda b: (meeting / "context.txt").exists() and (meeting / "context.txt").read_text() == said, 3)
        check("what is typed is the meeting's context.txt, whole, as typed", kept, (meeting / "context.txt").read_text() if (meeting / "context.txt").exists() else None)
        check("nothing is left beside it", sorted(p.name for p in meeting.iterdir()) == ["context.txt", "session.json"], sorted(p.name for p in meeting.iterdir()))
        check("open and written, it holds in the bar — 440 wide, as tall as it shows", held(browser)
              and browser.execute_script("return " + BAR_W) == 440, (fits(browser), browser.execute_script("return [" + BAR_W + ", " + BAR_H + "]")))
        seen(browser, "d59-2-small-open-light")
        # Another script: said in the count, the window still whole.
        keys(browser, " Γιώργος Παπαδόπουλος.")
        other = wait_for(browser, lambda b: "Dans cet alphabet" in count(b, "small-context"), 2)
        check("a Greek name is said: Whisper may keep only its end, a service may refuse it", other
              and count(browser, "small-context").startswith(f"{left - len(' Γιώργος Παπαδόπουλος.')} restants"), count(browser, "small-context"))
        check("said, it still holds in its window", held(browser), fits(browser))
        seen(browser, "d59-3-small-script-light")
        for _ in range(len(" Γιώργος Παπαδόπουλος.")):
            keys(browser, Keys.BACKSPACE)
        back = wait_for(browser, lambda b: (meeting / "context.txt").read_text() == said and "Dans cet alphabet" not in count(b, "small-context"), 3)
        check("taken out, the context is as it was, the script no longer said", back, (meeting / "context.txt").read_text())
        keys(browser, Keys.ESCAPE)
        closed = wait_for(browser, lambda b: focused(b) == "small-more", 2)
        check("Escape closes the options, the focus back on « Plus d’options »",
              closed and browser.find_element(By.ID, "small-more").get_attribute("aria-expanded") == "false" and (meeting / "context.txt").read_text() == said, focused(browser))
        stop_from_small(browser)
        heard = wait_for(browser, lambda b: (meeting / "minutes.md").exists(), 15)
        header = json.loads((meeting / "transcript.jsonl").read_text().splitlines()[0]) if (meeting / "transcript.jsonl").exists() else {}
        check("the transcript made at the stop heard it", header.get("context") == said, header)
        asked = (WORK / "summary-context").read_text() if (WORK / "summary-context").exists() else None
        check("the minutes' request carried it", heard and asked is not None and json.loads(asked) == said, asked)

    # The meeting's page: the context shown, changed, made again with it — from its audio, which the
    # stand-in capture does not write: a track of its own, numbers only.
    (meeting / "local.wav").write_bytes(b"\0" * 1000)
    window = Window(meeting.parent, "fr_FR.UTF-8", settings)
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        shown = wait_for(browser, lambda b: b.find_elements(By.ID, "context-text"), 10)
        area = context_opened(browser)
        label = browser.execute_script("return document.querySelector('label[for=context-text]')?.textContent")
        check("a meeting's page shows its context, labelled", shown and area.get_attribute("value") == said
              and label == "De quoi parle la réunion ? Qui y participe ?", (area.get_attribute("value"), label))
        check("made with it, nothing is offered to make again", not browser.find_element(By.ID, "context-changed").is_displayed())
        more = " Siobhán O’Neill (juridique)."
        made = lambda: tuple((p.read_text(), p.stat().st_mtime_ns) for p in (meeting / "transcript.jsonl", meeting / "minutes.md"))
        made_before = made()
        area.click()
        keys(browser, Keys.END, more)
        changed = wait_for(browser, lambda b: b.find_element(By.ID, "context-changed").is_displayed(), 3)
        # D113, criterion 1 (ines' pre-read): a changed context starts nothing by itself — it waits for its button. Judged
        # first, before any step a making started by itself would break (s1055nctxauto). A making the fakes end within the
        # wait would leave the same text: it is seen by the files' times, and by the field it closes while typed in
        # (s1055nctxauto3).
        time.sleep(1.5)
        still = browser.execute_script("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
                                       " && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)")
        check("a changed context starts nothing by itself: no making, the transcript and the summary as they were (D113)",
              still and made() == made_before and (meeting / "context.txt").read_text() == said + more
              and browser.find_element(By.ID, "context-text").get_attribute("readonly") is None,
              [still, made() == made_before, (meeting / "context.txt").read_text()[-40:]])
        # Its button names what it starts: the transcript, and its summary after it (D113).
        check("changed after its transcript and minutes, the context's button is offered, naming both, said why",
              changed and (meeting / "context.txt").read_text() == said + more
              and browser.find_element(By.CSS_SELECTOR, "#context-changed .says").text == "La transcription et le compte rendu ont été faits avec un autre contexte."
              and browser.find_element(By.ID, "context-redo").text == "Refaire la transcription et le compte rendu",
              ((meeting / "context.txt").read_text(), browser.find_element(By.ID, "context-redo").text))
        seen(browser, "d59-4-page-changed-light")
        # Made again, slowly: the field closed meanwhile, and said.
        (WORK / "slow-hearing").touch()
        try:
            browser.find_element(By.ID, "context-redo").send_keys(Keys.ENTER)
            making = wait_for(browser, lambda b: b.find_element(By.ID, "context-text").get_attribute("readonly") is not None, 5)
            sentence = browser.find_element(By.ID, "context-said").text
            check("while it is made again, the field is closed, and says so",
                  making and sentence == "Le contexte ne peut pas être modifié pendant la transcription ou la rédaction du compte rendu."
                  and not browser.find_element(By.ID, "context-changed").is_displayed(), sentence)
            seen(browser, "d59-5-page-closed-light")
            browser.find_element(By.ID, "context-text").send_keys(" X")
            check("closed, nothing typed is taken", (meeting / "context.txt").read_text() == said + more)
            # The shell itself refuses, not only the page.
            refused = browser.execute_async_script(
                "const done = arguments[arguments.length - 1], name = arguments[0];"
                "Promise.all([window.__TAURI__.core.invoke('context_saved', {name, text: 'X'}).then(() => 'saved', () => 'refused'),"
                "window.__TAURI__.core.invoke('context_redo', {name}).then(() => 'redone', () => 'refused')]).then(done)",
                meeting.name,
            )
            check("and the shell refuses a context written or made again meanwhile",
                  refused == ["refused", "refused"] and (meeting / "context.txt").read_text() == said + more, refused)
        finally:
            (WORK / "slow-hearing").unlink()
        remade = wait_for(browser, lambda b: json.loads((meeting / "minutes.md").read_text().split("context: ", 1)[1].split("\n", 1)[0]) == said + more, 20)
        header = json.loads((meeting / "transcript.jsonl").read_text().splitlines()[0])
        check("made again: the transcript, then the minutes, with the context as it is now",
              remade and header.get("context") == said + more and json.loads((WORK / "summary-context").read_text()) == said + more, header)
        check("the transcript set aside is not left beside the new one", not list(meeting.glob("transcript-before-*")), sorted(p.name for p in meeting.iterdir()))
        reopened = wait_for(browser, lambda b: b.find_element(By.ID, "context-text").get_attribute("readonly") is None
                            and not b.find_element(By.ID, "context-changed").is_displayed(), 10)
        check("made, the field opens again, nothing left to make again", reopened)
        # Made again and failing: the transcript and the minutes there put back, never one of another context.
        before = (meeting / "transcript.jsonl").read_text(), (meeting / "minutes.md").read_text()
        browser.find_element(By.ID, "context-text").send_keys(Keys.END, " Et Lena.")
        wait_for(browser, lambda b: b.find_element(By.ID, "context-changed").is_displayed(), 3)
        (WORK / "fail-hearing").touch()
        try:
            press(browser, "context-redo")
            failed = wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-transcript"), 10)
        finally:
            (WORK / "fail-hearing").unlink()
        retry_said = browser.execute_script("const a = document.getElementById('step-again-transcript'); return a && [a.textContent, a.getAttribute('aria-label')]")
        check("the transcript's retry names what it starts: « Réessayer la transcription » (#933)", retry_said == ["Réessayer", "Réessayer la transcription"], retry_said)
        check("failing, the transcript and the minutes made with the earlier context are put back",
              failed and ((meeting / "transcript.jsonl").read_text(), (meeting / "minutes.md").read_text()) == before
              and not list(meeting.glob("transcript-before-*")), sorted(p.name for p in meeting.iterdir()))
        check("and Refaire avec ce contexte is offered again", wait_for(browser, lambda b: b.find_element(By.ID, "context-changed").is_displayed(), 5))
        # Pasted past the most: cut to it, as the shell counts — in characters. As WebKit pastes: a
        # beforeinput that may refuse it, then the text in and an input.
        browser.execute_script(
            "const a = document.getElementById('context-text'), data = '🙂'.repeat(10) + 'é'.repeat(440);"
            "const asked = new InputEvent('beforeinput', {inputType: 'insertFromPaste', data, cancelable: true});"
            "if (a.dispatchEvent(asked)) { a.value = data; a.dispatchEvent(new InputEvent('input', {inputType: 'insertFromPaste', data})) }"
        )
        cut = wait_for(browser, lambda b: len((meeting / "context.txt").read_text()) == 400, 3)
        check("a paste past 400 characters is cut to 400, in the field and the file",
              cut and len(browser.find_element(By.ID, "context-text").get_attribute("value")) == 400
              and count(browser, "context-text") == "400 caractères maximum · 0 restant", count(browser, "context-text"))
        full_ = (meeting / "context.txt").read_text()
        browser.find_element(By.ID, "context-text").send_keys(Keys.END, "x")
        browser.find_element(By.ID, "context-text").send_keys(Keys.CONTROL, Keys.HOME)
        browser.find_element(By.ID, "context-text").send_keys("x")
        time.sleep(0.5)
        check("at 400, a character typed is not taken, at the end or at the start — nothing of the rest pushed out",
              (meeting / "context.txt").read_text() == full_ == browser.find_element(By.ID, "context-text").get_attribute("value")
              and len(full_) == 400 and full_.startswith("🙂"), len(full_))

    # A transcript left unfinished: the field closed, said so.
    unfinished = WORK / "context-unfinished"
    session(unfinished / "half", now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
    (unfinished / "half" / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n'
    )
    with Window(unfinished, "fr_FR.UTF-8", settings) as browser:
        browser.execute_script("location.hash = '#/meeting/half'")
        closed = wait_for(browser, lambda b: b.find_elements(By.ID, "context-text") and b.find_element(By.ID, "context-text").get_attribute("readonly") is not None, 10)
        # Read as written: WebDriver's text makes a no-break space a plain one.
        sentence = browser.execute_script("return document.getElementById('context-said').textContent") if closed else ""
        check("a transcript left unfinished closes the field, said with its way out",
              sentence == "La transcription n’est pas terminée. Cliquez sur Réessayer pour la finir avant de modifier le contexte.", sentence)

    # In English, in the dark theme: the small window and a meeting's page.
    window, meeting = recording("en", "en_GB.UTF-8", dark=True)
    with window as browser:
        wait_for(browser, lambda b: focused(b) == "small-record", 10)
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        more = browser.find_element(By.ID, "small-more").get_attribute("aria-label")
        check("in English, the context is offered under « More options »", more == "More options", more)
        time.sleep(0.4)
        seen(browser, "d59-1-small-closed-dark")
        to_field(browser)
        wait_for(browser, lambda b: focused(b) == "small-context", 2)
        english = "Q4 budget with Inès Durand and Jiří Novák."
        keys(browser, english)
        counted = wait_for(browser, lambda b: count(b, "small-context") == f"400 characters max · {400 - len(english)} left", 2)
        kept = wait_for(browser, lambda b: (meeting / "context.txt").exists() and (meeting / "context.txt").read_text() == english, 3)
        check("in English, counted, kept, and holding in its window", counted and kept and held(browser),
              (count(browser, "small-context"), fits(browser)))
        seen(browser, "d59-2-small-open-dark")
        keys(browser, " 王小明")
        wait_for(browser, lambda b: "In this script" in count(b, "small-context"), 2)
        check("a Chinese name is said, in English, the window whole", "In this script" in count(browser, "small-context")
              and held(browser), (count(browser, "small-context"), fits(browser)))
        seen(browser, "d59-3-small-script-dark")
        stop_from_small(browser)
        wait_for(browser, lambda b: (meeting / "minutes.md").exists(), 15)
    (meeting / "local.wav").write_bytes(b"\0" * 1000)
    # No summary yet, the settings making one (`after = "minutes"`): made again, one follows (D113).
    (meeting / "minutes.md").unlink()
    window = Window(meeting.parent, "en_GB.UTF-8", settings)
    window.env.update(GTK_THEME="Adwaita:dark")
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "context-text"), 10)
        context_opened(browser).send_keys(Keys.END, " And Lena.")
        changed = wait_for(browser, lambda b: b.find_element(By.ID, "context-changed").is_displayed(), 3)
        check("in English, a meeting without its summary, the settings making one: the context's button names both", changed
              and browser.find_element(By.ID, "context-redo").text == "Write the transcript and the summary again", browser.find_element(By.ID, "context-redo").text)
        seen(browser, "d59-4-page-changed-dark")
    # And Settings making none after a transcript (D113, from D93's 1f31a6d): the button names what will be
    # made, not what is there — the transcript alone.
    alone = WORK / "context-no-minutes"
    bare = alone / "2026-10-18_12-00"
    session(bare, now - dt.timedelta(hours=1), 3, {"local.wav": 1000})
    (bare / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n'
    )
    (bare / "context.txt").write_text("Point budget.")
    with Window(alone, "fr_FR.UTF-8", settings.replace('after = "minutes"', 'after = "transcript"')) as browser:
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "context-changed"), 10)
        offered = wait_for(browser, lambda b: b.find_element(By.ID, "context-changed").is_displayed(), 10)
        label = browser.find_element(By.ID, "context-redo").text if offered else None
        check("no summary, Settings' after = transcript: the context's button names what will be made, « Refaire la transcription » (D113)",
              offered and label == "Refaire la transcription" and not (bare / "minutes.md").exists(), label)


def context_gaps(now: dt.datetime) -> None:
    """AH. What D59's criteria said and O did not run: the full window's page of the meeting being
    recorded, a Cyrillic name and an emoji typed, nothing of it leaving in private mode, « Refaire
    avec ce contexte » by the engine the settings name, the minutes set aside put back when they
    fail, nothing overflowing sideways at 380 × 400."""
    print("AH. a meeting's context: on the page being recorded, kept here in private mode, made again by the settings' engine (D59)")
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()
    model = WORK / "context-gaps-model.bin"
    model.write_bytes(b"\0" * 16)
    here = f'after = "minutes"\nreminder = false\nmodel = "{model}"\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
    hearing, writing = WORK / "hearing-args", WORK / "summary-args"
    meetings = WORK / "context-gaps"
    meetings.mkdir()
    meeting = meetings / "2026-10-18_12-00"
    typed = "Иван Петров и Ольга 🙂"
    hearing.unlink(missing_ok=True)
    writing.unlink(missing_ok=True)
    with Window(meetings, "fr_FR.UTF-8", here) as browser:
        live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
        # « Record » draws the page 1.2 s after its press: over before anything is done there, never under the driver (#1842).
        browser.execute_script(
            "const real = window.setTimeout; window.setTimeout = (what, ...rest) => { if (what !== refresh) return real(what, ...rest);"
            " window.setTimeout = real; return real(() => refresh().then(() => { window.recordDrawn = true; }), ...rest); }")
        browser.find_element(By.ID, "record").click()
        wait_for(browser, lambda b: (meeting / "session.json").exists() and live(b), 10)
        wait_for(browser, lambda b: b.execute_script("return window.recordDrawn === true"), 10)
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        open_ = wait_for(browser, lambda b: b.find_elements(By.ID, "context-text")
                         and b.find_element(By.ID, "context-text").get_attribute("readonly") is None, 10)
        context_opened(browser).click()
        keys(browser, typed)
        kept = wait_for(browser, lambda b: (meeting / "context.txt").exists() and (meeting / "context.txt").read_text() == typed, 3)
        check("the full window's page of the meeting being recorded offers its context: a Cyrillic name and an emoji kept whole",
              open_ and kept, (meeting / "context.txt").read_text() if (meeting / "context.txt").exists() else None)
        # The page drawn again under a letter (#1842).
        keys(browser, Keys.HOME)
        drawn_under(browser, lambda: keys(browser, "a"))
        keys(browser, "b")
        field = lambda b: b.execute_script("const f = document.getElementById('context-text'); return [f.value, f.selectionStart, document.activeElement === f]")
        whole = wait_for(browser, lambda b: field(b) == ["ab" + typed, 2, True] and (meeting / "context.txt").read_text() == "ab" + typed, 3)
        check("a letter typed in the context between the page's reading and its drawing: kept, its caret and its focus too (#1842)",
              whole, (field(browser), (meeting / "context.txt").read_text()))
        # Typed over by the keyboard, as a person does: the driver's `clear()` is no typing, the page is told of none.
        ActionChains(browser).key_down(Keys.CONTROL).send_keys("a").key_up(Keys.CONTROL).send_keys(typed).perform()
        wait_for(browser, lambda b: (meeting / "context.txt").read_text() == typed, 3)
        # Being recorded, no track written yet — the stand-in's `"tracks":{}`, as a waiting microphone leaves a real
        # one (session-audio/v2, a track gained later): nothing says its audio deleted, row or page (#1054).
        freed = browser.execute_script(
            "return [...document.querySelectorAll('.chip.gone')].filter((c) => c.offsetParent).map((c) => c.textContent)"
            ".concat([...document.querySelectorAll('#no-player')].map((p) => p.textContent))")
        check("a meeting being recorded, no sound file yet: nothing says its audio deleted, on its row or its page (#1054)",
              freed == [], freed)
        # The button says it at the click now (D68); a press within half a second is the same press.
        time.sleep(0.6)
        browser.find_element(By.ID, "record").click()
        stopped = wait_for(browser, lambda b: "stopped" in (meeting / "session.json").read_text() and not live(b), 10)
        made = wait_for(browser, lambda b: (meeting / "minutes.md").exists() and writing.exists(), 20)
        header = json.loads((meeting / "transcript.jsonl").read_text().splitlines()[0]) if (meeting / "transcript.jsonl").exists() else {}
        check("in private mode the context goes to Whisper and a server on this computer alone",
              made and header.get("context") == typed and "--provider" not in hearing.read_text()
              and "--provider http://127.0.0.1:9/v1" in writing.read_text(),
              (stopped, sorted(p.name for p in meeting.iterdir()), hearing.read_text() if hearing.exists() else "", writing.read_text() if writing.exists() else ""))
        if not made:
            return
    # A service the settings name hears from now on: « Refaire avec ce contexte » by it, the minutes failing.
    (meeting / "local.wav").write_bytes(b"\0" * 1000)
    service = here + 'engine = "service"\ntranscription_provider = "http://127.0.0.1:9/v1"\ntranscription_model = "hears"\n'
    with Window(meetings, "fr_FR.UTF-8", service) as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "context-text"), 10)
        minutes = (meeting / "minutes.md").read_text()
        # Typed under a drawing here too: what was made had another context, and the page says so (#1842).
        context_opened(browser).click()
        keys(browser, Keys.END)
        drawn_under(browser, lambda: keys(browser, " Et Lena."))
        said = wait_for(browser, lambda b: b.find_element(By.ID, "context-changed").is_displayed(), 3)
        check("the context changed under a drawing: « Refaire avec ce contexte » offered (#1842)",
              said and (meeting / "context.txt").read_text() == typed + " Et Lena.", (meeting / "context.txt").read_text())
        # What a drawing shows of the context: the person's selection, their emptied text, a text written elsewhere since,
        # and one that could not be written, until it is or another is (#1842).
        file = meeting / "context.txt"
        shown = lambda b: b.execute_script("const f = document.getElementById('context-text'); return [f.value, f.selectionStart, f.selectionEnd, document.activeElement === f]")
        sentence = lambda b: b.execute_script("return document.getElementById('context-said').textContent")
        browser.execute_script("document.getElementById('context-text').setSelectionRange(0, 4)")
        drawn_under(browser, lambda: None)
        check("words selected in the context, then a drawing: selected still (#1842)", shown(browser) == [typed + " Et Lena.", 0, 4, True], shown(browser))
        drawn_under(browser, lambda: ActionChains(browser).key_down(Keys.CONTROL).send_keys("a").key_up(Keys.CONTROL).send_keys(Keys.DELETE).perform())
        time.sleep(0.5)
        check("the context emptied under a drawing: empty, on the page and in its file (#1842)",
              shown(browser)[0] == "" and (not file.exists() or file.read_text() == ""), (shown(browser), file.read_text() if file.exists() else None))
        file.write_text("ailleurs")
        drawn_under(browser, lambda: None)
        time.sleep(0.5)
        check("the context written elsewhere since it was typed here: shown, and never written over (#1842)",
              shown(browser)[0] == "ailleurs" and file.read_text() == "ailleurs", (shown(browser), file.read_text()))
        meeting.chmod(0o555)
        try:
            keys(browser, Keys.END, "Z")
            told = wait_for(browser, lambda b: "Impossible d’enregistrer le contexte" in sentence(b), 3)
            drawn_under(browser, lambda: None)
            still = wait_for(browser, lambda b: shown(b)[0] == "ailleursZ" and "Impossible d’enregistrer le contexte" in sentence(b), 3)
            check("the context's writing refused, then a drawing: what was typed and why it is not kept, still said (#1842)",
                  told and still and file.read_text() == "ailleurs", (told, shown(browser), sentence(browser), file.read_text()))
        finally:
            meeting.chmod(0o755)
        drawn_under(browser, lambda: None)
        kept = wait_for(browser, lambda b: file.read_text() == "ailleursZ" and sentence(b) == "", 3)
        check("its folder writable again, the next drawing writes it, and nothing says it is not kept (#1842)", kept and shown(browser)[0] == "ailleursZ", (shown(browser), sentence(browser), file.read_text()))
        keys(browser, Keys.END, "A")
        wait_for(browser, lambda b: file.read_text() == "ailleursZA", 3)
        meeting.chmod(0o555)
        try:
            keys(browser, "B")
            told = wait_for(browser, lambda b: "Impossible d’enregistrer le contexte" in sentence(b), 3)
            drawn_under(browser, lambda: None)
            still = wait_for(browser, lambda b: shown(b)[0] == "ailleursZAB" and "Impossible d’enregistrer le contexte" in sentence(b), 3)
            check("a letter written, the next one refused, then a drawing: both on the page, and why the last is not kept (#1842)",
                  told and still and file.read_text() == "ailleursZA", (told, shown(browser), sentence(browser), file.read_text()))
        finally:
            meeting.chmod(0o755)
        drawn_under(browser, lambda: None)
        wait_for(browser, lambda b: file.read_text() == "ailleursZAB" and sentence(b) == "", 3)
        meeting.chmod(0o555)
        try:
            keys(browser, Keys.END, "Y")
            told = wait_for(browser, lambda b: "Impossible d’enregistrer le contexte" in sentence(b), 3)
        finally:
            meeting.chmod(0o755)
        file.write_text(typed + " Et Lena.")
        drawn_under(browser, lambda: None)
        time.sleep(0.5)
        check("its writing refused, then the context written elsewhere: the one in the file is shown, and never written over (#1842)",
              told and shown(browser)[0] == typed + " Et Lena." and file.read_text() == typed + " Et Lena.", (told, shown(browser), file.read_text()))
        tab_for(browser, "search")
        browser.find_element(By.ID, "search").send_keys("bn", Keys.LEFT)
        drawn_under(browser, lambda: keys(browser, "o"))
        keys(browser, "x")
        found = browser.execute_script("const f = document.getElementById('search'); return [f.value, f.selectionStart, document.activeElement === f]")
        check("a letter typed in the meeting's search under a drawing: kept, its caret where it was (#1842)", found == ["boxn", 3, True], found)
        hearing.unlink(missing_ok=True)
        writing.unlink(missing_ok=True)
        (WORK / "fail-minutes").touch()
        try:
            press(browser, "context-redo")
            def context_heard() -> object:
                """The context the transcript's header names — none while it is set aside and made again."""
                try:
                    return json.loads((meeting / "transcript.jsonl").read_text().splitlines()[0]).get("context")
                except (FileNotFoundError, IndexError, ValueError):
                    return None

            heard = wait_for(browser, lambda b: hearing.exists() and context_heard() == typed + " Et Lena.", 15)
            # Asked of the step, which fails: then nothing is being written, and nothing left set aside.
            failed = wait_for(browser, lambda b: writing.exists() and b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.minutes === null && m.minutes_waiting.length === 0)") and not list(meeting.glob("minutes-before-*")), 15)
        finally:
            (WORK / "fail-minutes").unlink()
        check("« Refaire avec ce contexte » hears by the engine the settings name: the service",
              heard and "--provider http://127.0.0.1:9/v1" in hearing.read_text() and "--model hears" in hearing.read_text(), hearing.read_text() if hearing.exists() else "")
        check("its minutes failing, the ones set aside are put back", failed and (meeting / "minutes.md").read_text() == minutes,
              sorted(p.name for p in meeting.iterdir()))
    # The small window at 380 × 400, the field open and full of a long name: nothing sideways.
    small = WORK / "context-gaps-small"
    small.mkdir()
    with Window(small, "fr_FR.UTF-8", here, small=True) as browser:
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-record"), 10)
        browser.find_element(By.ID, "small-record").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        browser.find_element(By.ID, "small-more").click()
        wait_for(browser, lambda b: b.find_element(By.ID, "small-context").is_displayed(), 2)
        browser.find_element(By.ID, "small-context").send_keys("Константинопольская-Переяславская " * 3)
        time.sleep(0.5)
        wide = browser.execute_script("const e = document.scrollingElement; return [e.scrollWidth, e.clientWidth, " + BAR_W + "]")
        check("440 wide, the field open and a long name typed, nothing overflows sideways", wide[0] <= wide[1] and wide[2] == 440, wide)
        stop_from_small(browser)
