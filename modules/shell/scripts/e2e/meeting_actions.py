"""The window's e2e: meeting_actions (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import shutil
import time
import tomllib
import wave
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, axe_violations, shot, shot_themed
from e2e.page import pane_lead, press, readings_held, readings_released
from e2e.report import check, page_said
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def meeting_exported(now: dt.datetime) -> None:
    """ME. D121, criterion 2: « Partager » offers « Exporter en PDF » and « Exporter en Markdown », each the file
    `exporting/v1` writes where the user chooses in the system's dialog: the summary alone (PDR-0007 sends never the
    transcript), its first bytes the format's own; said once, in place; nothing when the dialog is closed; a file
    refused said, nothing else. « Afficher » beside the sentence opens the file's folder, never the meeting's (D282). A
    confidential meeting is exported too, explicitly, its menu saying so in a line
    (PDR-0007, amended 2026-11-24); an ordinary one has no such line. French light, English dark."""
    print("ME. « Partager »: « Exporter en PDF » and « Exporter en Markdown », the summary alone, where the user chooses (D121)")
    meetings = WORK / "exported"
    plain, private = meetings / "2026-11-24_15-00", meetings / "2026-11-23_09-00"
    for folder, started in ((plain, now - dt.timedelta(days=1)), (private, now - dt.timedelta(days=2))):
        session(folder, started, 20, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"On valide le devis."}\n'
            '{"type":"complete","duration":20.0}\n')
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v3\nmade: 2026-11-24T15:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe devis est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — jeudi\n\n## 3.\n\n- Rien\n")
    (private / "confidential").write_bytes(b"")
    menu = ("const m = document.getElementById('share-menu'); if (!m || m.hidden || !m.getClientRects().length) return null;"
            " return {items: [...m.querySelectorAll('[role=menuitem]')].map((i) => [i.id, i.textContent.trim()]),"
            " note: m.querySelector('.menu-note')?.textContent.trim() ?? null,"
            " described: m.getAttribute('aria-describedby'), heard: document.getElementById(m.getAttribute('aria-describedby') ?? '')?.textContent.trim() ?? null}")
    said = "return document.getElementById('share-said')?.textContent.trim() ?? null"
    # « Afficher » (D282): its word, what describes it, and whether it is on the sentence's own line, after it.
    show = ("const b = document.getElementById('share-show'), s = document.getElementById('share-said'); if (!b || !b.getClientRects().length) return null;"
            " const r = b.getBoundingClientRect(), t = s.getBoundingClientRect();"
            " return [b.tagName, b.textContent.trim(), document.getElementById(b.getAttribute('aria-describedby') ?? '')?.textContent.trim() ?? null,"
            " r.left >= t.right && r.top < t.bottom && r.bottom > t.top && r.right <= innerWidth + 0.5]")
    browsed = WORK / "browsed.txt"
    back = ("const done = arguments[0], old = document.getElementById('share-said'); window.dispatchEvent(new Event('focus'));"
                    " const until = Date.now() + 5000; (function look() { const now = document.getElementById('share-said');"
                    " if ((now && now !== old) || Date.now() > until) return done([now !== old, now?.textContent.trim() ?? null]); setTimeout(look, 50); })()")
    stub = ("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
            " asked === 'export_file_chosen' ? Promise.resolve(arguments[0]) : real.invoke(asked, ...rest)};"
            " window.restore = () => { window.__TAURI__.core = real; };")
    for language, theme, words in (
        ("fr_FR.UTF-8", "light", {"pdf": "Exporter en PDF", "md": "Exporter en Markdown", "done": "Exporté\u00a0: «\u00a0{}\u00a0».", "making": "Export en cours…",
                                  "failed": "Le fichier n’a pas pu être écrit", "note": "Confidentielle",
                                  "show": "Afficher", "gone": "Impossible d’ouvrir le dossier."}),
        ("en_US.UTF-8", "dark", {"pdf": "Export to PDF", "md": "Export to Markdown", "done": "Exported: “{}”.", "making": "Exporting…",
                                 "failed": "The file couldn’t be written", "note": "Confidential",
                                 "show": "Show", "gone": "Couldn’t open the folder."}),
    ):
        short = language[:2]
        window = Window(meetings, language, "reminder = false\n")
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            browser.set_window_size(1100, 800)
            for folder, confidential in ((plain, False), (private, True)):
                browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
                wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
                time.sleep(0.4)
                check(f"{short}, {folder.name}: nothing exported yet, no « {words['show']} » (D282)", browser.execute_script(show) is None, browser.execute_script(show))
                press(browser, "share-open")
                got = wait_for(browser, lambda b: b.execute_script(menu), 3)
                got = browser.execute_script(menu) or {}
                items = [said_ for _, said_ in got.get("items", [])]
                check(f"{short}, {'confidential' if confidential else 'ordinary'}: « Partager » offers « {words['pdf']} » and « {words['md']} » after its sends (D121)",
                      items[-2:] == [words["pdf"], words["md"]], got)
                note = got.get("note")
                check(f"{short}, {'confidential' if confidential else 'ordinary'}: the menu's line on a confidential meeting {'said' if confidential else 'absent'} (PDR-0007)",
                      (note is not None and note.startswith(words["note"])) if confidential else note is None, note)
                # Heard as the menu's description (ines, #1320, m7): the menu describedby the line, its words the line's;
                # an ordinary meeting's menu describedby nothing.
                check(f"{short}, {'confidential' if confidential else 'ordinary'}: the line {'is' if confidential else 'none is'} « Partager »'s description for a screen reader (aria-describedby)",
                      [got.get("described"), got.get("heard")] == (["share-confidential", note] if confidential else [None, None]),
                      [got.get("described"), got.get("heard")])
                if confidential:
                    # The line is the menu's description, never one of its items: the menu as axe reads it (WAI-ARIA's menu).
                    found = axe_violations(browser)
                    check(f"{short}, {theme}: « Partager » open on a confidential meeting, its line in it, no violation of axe's WCAG 2.2 A and AA rules",
                          found == [], found)
                # « Partager » open, for the eye against v5 (screens 4 and 9): an ordinary meeting's, a confidential one's.
                shot_themed(browser, f"me-share-{short}-{'confidential' if confidential else 'ordinary'}-{theme}", theme)
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                for kind, opener, head in (("pdf", "share-pdf", b"%PDF-"), ("md", "share-md", b"---")):
                    to = WORK / f"exported-{short}-{folder.name}.{kind}"
                    to.unlink(missing_ok=True)
                    for kept in ("export-args", "export-input"):
                        (WORK / kept).unlink(missing_ok=True)
                    browser.execute_script(stub, str(to))
                    press(browser, "share-open")
                    wait_for(browser, lambda b: b.execute_script(menu), 3)
                    press(browser, opener)
                    written = wait_for(browser, lambda b: to.is_file() and b.execute_script(said) == words["done"].format(to.name), 10)
                    args = (WORK / "export-args").read_text().split() if (WORK / "export-args").is_file() else []
                    given = json.loads((WORK / "export-input").read_text()) if (WORK / "export-input").is_file() else {}
                    first = to.read_bytes()[:len(head)] if to.is_file() else b""
                    # exporting/v1: `--format pdf|md --lang <lang>`, the summary alone; `to` the dialog's path, on the input.
                    check(f"{short}, {folder.name}, {kind}: written where chosen, the summary alone, its first bytes the format's (exporting/v1 l. 39-40, 95)",
                          written and args[1:] == ["--format", kind, "--lang", short, "--without-transcript"] and given.get("to") == str(to) and first == head,
                          [written, args[1:], given.get("to"), first])
                    check(f"{short}, {folder.name}, {kind}: said once, in place: « {words['done'].format(to.name)} » (#1252)",
                          browser.execute_script(said) == words["done"].format(to.name)
                          and browser.execute_script("return [...document.querySelectorAll('[role=status], [aria-live]')].filter((e) => e.textContent.includes(arguments[0])).length", to.name) == 1,
                          browser.execute_script(said))
                    got = browser.execute_script(show)
                    check(f"{short}, {folder.name}, {kind}: « {words['show']} » beside the sentence, a button the sentence describes (D282)",
                          got == ["BUTTON", words["show"], words["done"].format(to.name), True], got)
                    if kind == "pdf" and not confidential:
                        shot_themed(browser, f"me-said-{short}-{theme}", theme)
                    browser.execute_script("window.restore()")
            # One press hands the file's folder, never the meeting's, to the system's file manager (stood in: `BROWSER`).
            chosen = WORK / f"chosen-{short}"
            chosen.mkdir(exist_ok=True)
            browser.execute_script(stub, str(chosen / "compte rendu.md"))
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            press(browser, "share-md")
            offered = wait_for(browser, lambda b: "compte rendu.md" in (b.execute_script(said) or "") and b.execute_script(show), 10)
            browser.execute_script("window.restore()")
            browsed.unlink(missing_ok=True)
            if offered:
                press(browser, "share-show")
            opened = wait_for(browser, lambda b: browsed.is_file() and browsed.read_text() != "", 5)
            check(f"{short}: « {words['show']} » pressed: the file's folder opened, once, nothing refused (D282)",
                  opened and browsed.read_text().splitlines() == [str(chosen)] and not page_said(browser).get("shown"),
                  [offered, browsed.read_text() if browsed.is_file() else None, page_said(browser)])
            # The folder gone meanwhile: said in the page's banner, nothing handed to the system.
            browsed.unlink(missing_ok=True)
            shutil.rmtree(chosen)
            if offered:
                press(browser, "share-show")
            gone = wait_for(browser, lambda b: page_said(b).get("text", "").startswith(words["gone"]), 5)
            check(f"{short}: the folder is no longer there: said, nothing opened (D282)", gone and not browsed.exists(), page_said(browser))
            # A long sentence said (the audit of #1320 against v5): on its own line under the bar, never pushing it; the
            # whole bar in sight and the meeting's name there, at 1100 and 420 px.
            long = WORK / ("exported-" + "un-nom-de-fichier-tres-long-pour-une-reunion-" * 2 + f"{short}.pdf")
            browser.execute_script(stub, str(long))
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            press(browser, "share-pdf")
            wait_for(browser, lambda b: long.name in (b.execute_script(said) or ""), 10)
            browser.execute_script("window.restore()")
            placed = ("const bar = document.getElementById('meeting-actions').getBoundingClientRect(), s = document.getElementById('share-said').getBoundingClientRect(),"
                      " h = document.querySelector('#meeting h1').getBoundingClientRect(), buttons = [...document.querySelectorAll('#meeting-actions button')].filter((b) => b.getClientRects().length);"
                      " return [innerWidth, buttons.every((b) => { const r = b.getBoundingClientRect(); return r.left >= 0 && r.right <= innerWidth + 0.5 && r.width > 0; }),"
                      " h.width > 40 && h.right <= innerWidth + 0.5, s.top >= bar.bottom - 0.5,"
                      " (() => { const b = document.getElementById('share-show')?.getBoundingClientRect(); return !!b && b.width > 0 && b.right <= innerWidth + 0.5; })()]")
            for width, height in ((1100, 800), (420, 900)):
                browser.set_window_size(width, height)
                wait_for(browser, lambda b: abs(b.execute_script("return innerWidth") - width) < 40, 3)
                time.sleep(0.3)
                got = browser.execute_script(placed)
                check(f"{short}, {width} px: a long « {words['done'].split(' ')[0]} » line under the bar, the whole bar in sight, the meeting's name there, « {words['show']} » whole (D282)",
                      got[1:] == [True, True, True, True], got)
            if theme == "light":
                shot(browser, f"me-said-long-{short}")
            browser.set_window_size(1100, 800)
            # The dialog closed: nothing written, nothing said.
            browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
                                   " asked === 'export_file_chosen' ? Promise.resolve(null) : real.invoke(asked, ...rest)}; window.restore = () => { window.__TAURI__.core = real; };")
            (WORK / "export-args").unlink(missing_ok=True)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            press(browser, "share-pdf")
            time.sleep(1)
            check(f"{short}: the dialog closed, nothing written, nothing said, no « {words['show']} »",
                  not (WORK / "export-args").exists() and browser.execute_script(said) == "" and browser.execute_script(show) is None,
                  [browser.execute_script(said), browser.execute_script(show)])
            browser.execute_script("window.restore()")
            # A slow export (#1884): said while it is made, and the shell answers the page meanwhile.
            to = WORK / f"slow-{short}.pdf"
            to.unlink(missing_ok=True)
            (WORK / "export-slow").write_bytes(b"")
            try:
                browser.execute_script(stub, str(to))
                press(browser, "share-open")
                wait_for(browser, lambda b: b.execute_script(menu), 3)
                press(browser, "share-pdf")
                wait_for(browser, lambda b: b.execute_script(said) == words["making"] and (WORK / "export-args").is_file(), 5)
                asked = time.monotonic()
                answered = browser.execute_async_script(
                    "const done = arguments[0]; window.__TAURI__.core.invoke('makings').then(() => done('answered'), (why) => done(String(why)))")
                took = time.monotonic() - asked
                check(f"{short}: a slow export: « {words['making']} » said, the window answers while it is made, no file yet, no « {words['show']} » (#1884, D282)",
                      browser.execute_script(said) == words["making"] and answered == "answered" and took < 3 and not to.exists() and browser.execute_script(show) is None,
                      [browser.execute_script(said), answered, round(took, 1), to.exists(), browser.execute_script(show)])
                # Back to the window, as from the system's own dialog: the page is drawn anew, what it says stays.
                got = browser.execute_async_script(back)
                check(f"{short}: back to the window while it is made, the page drawn anew: « {words['making']} » still said",
                      got == [True, words["making"]], got)
            finally:
                (WORK / "export-slow").unlink(missing_ok=True)
            wait_for(browser, lambda b: b.execute_script(said) == words["done"].format(to.name), 10)
            check(f"{short}: the slow export made: its « {words['done'].split(' ')[0]} » line in place of it",
                  browser.execute_script(said) == words["done"].format(to.name) and to.is_file(), browser.execute_script(said))
            got = browser.execute_async_script(back)
            got.append(browser.execute_script(show))
            check(f"{short}: back to the window once it is made: its line still said, « {words['show']} » still beside it",
                  got == [True, words["done"].format(to.name), ["BUTTON", words["show"], words["done"].format(to.name), True]], got)
            browser.execute_script("window.restore()")
            # Made while another meeting's page is open, that one exported elsewhere since: each « Afficher » opens its own (D282).
            shown = "return document.getElementById('meeting').dataset.name ?? null"
            mine, others = WORK / f"mine-{short}", WORK / f"others-{short}"
            (WORK / "export-args").unlink(missing_ok=True)
            (WORK / "export-slow").write_bytes(b"")
            try:
                for folder, meeting in ((mine, private), (others, plain)):
                    folder.mkdir(exist_ok=True)
                    browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
                    wait_for(browser, lambda b: b.execute_script(shown) == meeting.name, 5)
                    browser.execute_script(stub, str(folder / "summary.md"))
                    press(browser, "share-open")
                    wait_for(browser, lambda b: b.execute_script(menu), 3)
                    press(browser, "share-md")
                    wait_for(browser, lambda b: b.execute_script(said) in (words["making"], words["done"].format("summary.md")), 5)
                    browser.execute_script("window.restore()")
                    if meeting is private:
                        browser.execute_script(f"location.hash = '#/meeting/{plain.name}'")
                        wait_for(browser, lambda b: b.execute_script(shown) == plain.name, 5)
                        (WORK / "export-slow").unlink()
                    wait_for(browser, lambda _: (folder / "summary.md").is_file(), 10)
                    time.sleep(0.5)
            finally:
                (WORK / "export-slow").unlink(missing_ok=True)
            browser.execute_script(f"location.hash = '#/meeting/{private.name}'")
            offered = wait_for(browser, lambda b: b.execute_script(shown) == private.name and b.execute_script(show), 5)
            browsed.unlink(missing_ok=True)
            if offered:
                press(browser, "share-show")
            opened = wait_for(browser, lambda b: browsed.is_file() and browsed.read_text() != "", 5)
            check(f"{short}: made while another meeting's page is open, « {words['show']} » opens its own file's folder, not the other's (D282)",
                  opened and browsed.read_text().splitlines() == [str(mine)], [offered, browsed.read_text() if browsed.is_file() else None])
            # Refused by the program: said, one action, the file not there.
            to = WORK / f"refused-{short}.pdf"
            (WORK / "export-refuse").write_bytes(b"")
            try:
                browser.execute_script(stub, str(to))
                press(browser, "share-open")
                wait_for(browser, lambda b: b.execute_script(menu), 3)
                press(browser, "share-pdf")
                refused = wait_for(browser, lambda b: page_said(b).get("text", "").startswith(words["failed"]), 10)
                check(f"{short}: a file refused is said in the page's banner, not under the bar, what to do with it, nothing written, no « {words['show']} » (D121 4b-2b, D282)",
                      refused and browser.execute_script(said) == "" and not to.exists() and browser.execute_script(show) is None,
                      [page_said(browser), browser.execute_script(said), browser.execute_script(show)])
                browser.execute_script("window.restore()")
                # Refused while another meeting's page is open: nothing said there, its own page says it, once.
                (WORK / "export-args").unlink(missing_ok=True)
                (WORK / "export-slow").write_bytes(b"")
                browser.execute_script(stub, str(to))
                press(browser, "share-open")
                wait_for(browser, lambda b: b.execute_script(menu), 3)
                press(browser, "share-pdf")
                wait_for(browser, lambda b: b.execute_script(said) == words["making"] and (WORK / "export-args").is_file(), 5)
                browser.execute_script(f"location.hash = '#/meeting/{plain.name}'")
                other = wait_for(browser, lambda b: b.execute_script(shown) == plain.name, 5)
                quiet = [page_said(browser).get("text", ""), browser.execute_script(said)]
                (WORK / "export-slow").unlink()
                time.sleep(2)
                quiet += [page_said(browser).get("text", ""), browser.execute_script(said)]
                browser.execute_script(f"location.hash = '#/meeting/{private.name}'")
                told = wait_for(browser, lambda b: b.execute_script(shown) == private.name and page_said(b).get("text", "").startswith(words["failed"]), 5)
                check(f"{short}: refused while another meeting's page is open: nothing said there, said on its own page",
                      other and quiet == [""] * 4 and told and browser.execute_script(said) == "", [other, quiet, page_said(browser), browser.execute_script(said)])
                # Read: the page drawn anew says it no more, nor over what was said since.
                since = []
                for sentence in ("", "Another refusal."):
                    browser.execute_script("pageRefused(arguments[0])", sentence)
                    drawn = browser.execute_async_script(back)[0]
                    since.append([drawn, page_said(browser).get("text", "")])
                check(f"{short}: its refusal read, the page drawn anew: not said again, nor over another said since",
                      since == [[True, ""], [True, "Another refusal."]], since)
                browser.execute_script("pageRefused(''); window.restore()")
                browser.execute_script("location.hash = '#/'")
                wait_for(browser, lambda b: b.execute_script(shown) != private.name, 5)
                browser.execute_script(f"location.hash = '#/meeting/{private.name}'")
                wait_for(browser, lambda b: b.execute_script(shown) == private.name, 5)
                check(f"{short}: read there and left, no longer said", page_said(browser).get("text", "") == "", page_said(browser))
            finally:
                (WORK / "export-refuse").unlink(missing_ok=True)
                (WORK / "export-slow").unlink(missing_ok=True)
            # « Partager » pressed by the gesture that brings the window back: its menu opens and stays, the page drawn once it is closed.
            time.sleep(0.6)
            browser.execute_script("window.oldSaid = document.getElementById('share-said');"
                                   " window.addEventListener('mousedown', () => setTimeout(() => window.dispatchEvent(new Event('focus')), 20), { capture: true, once: true })")
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "share-open")).click_and_hold().pause(0.6).release().perform()
            time.sleep(1.2)
            opened = browser.execute_script(menu) is not None and browser.execute_script("return window.oldSaid.isConnected")
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            drawn = wait_for(browser, lambda b: b.execute_script("return !window.oldSaid.isConnected"), 5)
            check(f"{short}: « Partager » pressed as the window comes back: its menu open, the page drawn anew once it is closed",
                  opened and drawn, [opened, drawn])
            # A drawing asked before the press, its meeting read once the menu is open: it waits too, and for the next press.
            browser.execute_script("window.oldSaid = document.getElementById('share-said')")
            readings_held(browser, "opened", answered=True)
            browser.execute_script("refresh()")
            read = wait_for(browser, lambda b: b.execute_script("return window.__answered"), 5)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            readings_released(browser)
            time.sleep(1)
            left = "return window.oldSaid.isConnected"
            stays = browser.execute_script(menu) is not None and browser.execute_script(left)
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "more-open")).click_and_hold().pause(0.6).release().perform()
            time.sleep(0.6)
            other = browser.execute_script("return document.getElementById('more-menu')?.hidden === false") and browser.execute_script(left)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            drawn = wait_for(browser, lambda b: not b.execute_script(left), 5)
            check(f"{short}: a drawing on its way as « Partager » is pressed: its menu stays, « ⋯ » pressed then opens, the page drawn anew once closed",
                  read and stays and other and drawn, [read, stays, other, drawn])
            shot_themed(browser, f"me-exported-{short}-{theme}", theme)


def meeting_trashed(now: dt.datetime) -> None:
    """BT. D100, D121: a meeting moved to the trash from its own page — « Plus », then « Mettre à la corbeille », asked
    in a dialog (MA holds its words, « Annuler » focused and Escape); confirmed, the folder goes to the system's trash
    as « Faire de la place » sends it, the page closes onto the list, the focus on the next meeting or, with none, on
    the list; « Annuler » changes nothing; refused while the meeting is recorded, said why; in French and in English."""
    print("BT. a meeting to the trash from its page: « Plus », asked in a dialog, the system's trash, the list next — French and English (D100, D121)")
    focused = "const a = document.activeElement; return !a || a === document.body ? 'body' : a.id || (a.tagName.toLowerCase() + ':' + (a.getAttribute('href') || ''))"
    asked = "return document.querySelector('dialog[open]') ? document.querySelector('dialog[open] h2')?.textContent ?? '' : null"
    trashed = WORK / "data" / "Trash" / "files"

    def keys(browser, *pressed) -> None:
        ActionChains(browser).send_keys(*pressed).perform()
        time.sleep(0.3)

    def ask_to_trash(browser) -> bool:
        """« Plus », then its last entry, « Mettre à la corbeille »: the dialog open."""
        browser.execute_script("document.getElementById('more-open').focus()")
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script("return !document.getElementById('more-menu').hidden"), 3)
        keys(browser, Keys.END, Keys.ENTER)
        return wait_for(browser, lambda b: b.execute_script(asked) is not None, 3)

    def made(folder: Path, started: dt.datetime) -> None:
        session(folder, started, 20, {"local.wav": 2000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")

    for language, (short, said) in {
        "fr_FR.UTF-8": ("fr", {"ask": "Mettre cette réunion à la corbeille ?", "cancel": "Annuler", "confirm": "Mettre à la corbeille", "refused": "Pas mise à la corbeille"}),
        "en_US.UTF-8": ("en", {"ask": "Move this meeting to the trash?", "cancel": "Cancel", "confirm": "Move to trash", "refused": "Not moved to the trash"}),
    }.items():
        meetings = WORK / f"trashing-{short}"
        older, newer = meetings / f"2026-10-2{1 if short == 'fr' else 3}_09-00", meetings / f"2026-10-2{2 if short == 'fr' else 4}_09-00"
        made(older, now - dt.timedelta(days=2))
        made(newer, now - dt.timedelta(days=1))
        # Both agreed to a service set up for one meeting (D250): one gone is named there no more, the other still is.
        window = Window(meetings, language, 'after = "nothing"\nreminder = false\n\n[[meeting_services]]\nstep = "minutes"\n'
                        f'address = "https://writes.example/v1"\nmodel = "m"\nmeetings = ["{older.name}", "{newer.name}"]\n')
        agreed = lambda: tomllib.loads(window.file.read_text()).get("meeting_services")
        with window as browser:
            browser.set_window_size(1100, 800)
            browser.execute_script(f"location.hash = '#/meeting/{newer.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "more-open"), 10)
            # « Annuler »: nothing changed, the focus back on « Plus ».
            opened = ask_to_trash(browser)
            title = browser.execute_script(asked)
            keys(browser, Keys.ENTER)
            gone = wait_for(browser, lambda b: b.execute_script(asked) is None, 3)
            check(f"{short}: « Plus » then « Mettre à la corbeille » asks « {said['ask']} »; « {said['cancel']} » leaves everything as it was, the focus back on « Plus » (D100, D121)",
                  opened and title.replace("\u202f", " ") == said["ask"] and gone and newer.is_dir() and browser.execute_script(focused) == "more-open",
                  [title, browser.execute_script(focused)])
            # The system's trash, its folder read-only, refuses it: the meeting stays, still agreed to (D250).
            kept, notes = agreed(), trashed.parent / "info"
            notes.mkdir(parents=True, exist_ok=True)
            notes.chmod(0o500)
            try:
                ask_to_trash(browser)
                keys(browser, Keys.TAB, Keys.ENTER)
                refused = wait_for(browser, lambda b: page_said(b).get("text", "").startswith(said["refused"]), 10)
            finally:
                notes.chmod(0o700)
            check(f"{short}: refused by the system's trash: said, the meeting still there and still named by the service kept (D250)",
                  refused and newer.is_dir() and agreed() == kept and newer.name in kept[0]["meetings"], [page_said(browser), agreed()])
            # Confirmed: to the system's trash, never deleted; the list next, the focus on the next meeting.
            ask_to_trash(browser)
            keys(browser, Keys.TAB)
            on = browser.execute_script("return document.activeElement?.textContent.trim()")
            keys(browser, Keys.ENTER)
            moved = wait_for(None, lambda _: not newer.exists() and (trashed / newer.name).is_dir(), 10)
            listed = wait_for(browser, lambda b: b.execute_script("return location.hash") in ("", "#/")
                              and b.execute_script(focused) == f"a:#/meeting/{older.name}", 5)
            check(f"{short}: confirmed, the meeting is in the system's trash, whole; the list next, the focus on the next meeting (D100)",
                  on == said["confirm"] and moved and listed and (trashed / newer.name / "minutes.md").is_file(),
                  [on, moved, browser.execute_script("return location.hash"), browser.execute_script(focused)])
            left = [{"step": "minutes", "address": "https://writes.example/v1", "model": "m", "meetings": [older.name]}]
            wait_for(None, lambda _: agreed() == left, 5)
            check(f"{short}: the meeting in the trash is named by no service kept, the other still is (D250)", agreed() == left, agreed())
            # The last one: the focus on the list itself.
            browser.execute_script(f"location.hash = '#/meeting/{older.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "more-open"), 10)
            ask_to_trash(browser)
            keys(browser, Keys.TAB, Keys.ENTER)
            moved = wait_for(None, lambda _: not older.exists(), 10)
            listed = wait_for(browser, lambda b: b.execute_script(focused) == "list", 5)
            check(f"{short}: the last meeting confirmed: in the trash, the focus on the list itself (D100)", moved and listed, browser.execute_script(focused))
            # Recorded: refused, said why, nothing moved.
            browser.execute_script("window.__TAURI__.core.invoke('record', { start: true })")
            recording = wait_for(None, lambda _: any((p / "session.json").is_file() for p in meetings.iterdir() if p.is_dir()), 10)
            live = next((p for p in meetings.iterdir() if p.is_dir()), None)
            if recording and live is not None:
                browser.execute_script(f"location.hash = '#/meeting/{live.name}'")
                wait_for(browser, lambda b: b.find_elements(By.ID, "more-open"), 10)
                ask_to_trash(browser)
                keys(browser, Keys.TAB, Keys.ENTER)
                why = wait_for(browser, lambda b: page_said(b).get("text", "") != "", 5)
                banner = page_said(browser)
                check(f"{short}: while it is recorded, refused, said why in the page's banner above the tabs, nothing moved (D100, D121 4b-2b)",
                      why and banner.get("shown") and banner.get("above") and not banner.get("head") and live.is_dir()
                      and not browser.find_elements(By.ID, "trash-said"), [banner, live.is_dir()])
            else:
                check(f"{short}: a recording started, to be refused (D100)", False, recording)


def meeting_named(now: dt.datetime) -> None:
    """AL. A meeting named by its minutes (D48): the title in the row and the page, as text."""
    print("AL. a meeting takes the title its minutes give it — the date beneath it in the list, above it on the page; as text; made again, the new one (D48)")
    meetings = WORK / "named"
    def written(folder: Path, contract: str, title: str | None) -> None:
        named = f"title: {json.dumps(title)}\n" if title is not None else ""
        (folder / "minutes.md").write_text(
            f"---\ncontract: {contract}\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n{named}---\n\n"
            "## 1.\n\nLe budget.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    long = "Lancement du produit — calendrier, budget, recrutement, et tout ce qui reste à fixer"[:80]
    named, marked, old, without = [meetings / f"2026-10-2{i}_14-00" for i in (8, 7, 6, 5)]
    for i, folder in enumerate((named, marked, old, without)):
        session(folder, now - dt.timedelta(days=1 + i), 10, {"local.wav": 1000})
    written(named, "minutes/v2", long)
    written(marked, "minutes/v2", "<img src=x onerror=\"window.named_ran=1\">")
    written(old, "minutes/v1", None)
    rows_said = ("return [...document.querySelectorAll('#groups .session')].map(r => ["
                 "r.querySelector('.day').textContent, r.querySelector('.day').title, r.querySelector('.on')?.textContent ?? null])")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 4, 10)
        said = browser.execute_script(rows_said)
        check("the title in its row, whole in its tooltip, the date beneath it", said[0][0] == long and said[0][1] == long and bool(said[0][2]) and "·" in said[0][2], said)
        check("minutes with no title: their first highlight titles the meeting, the date beneath (D127 c3); none: the date, nothing beneath",
              said[2][0] == "Le budget" and "·" in (said[2][2] or "") and "·" in said[3][0] and said[3][2] is None, said)
        check("markup in a title is shown as text, never as markup",
              said[1][0] == "<img src=x onerror=\"window.named_ran=1\">"
              and not browser.execute_script("return document.querySelector('#groups img') || window.named_ran"), said[1])
        fits = browser.execute_script(
            "const d = document.querySelector('#groups .session .day'); const r = d.closest('.session').getBoundingClientRect();"
            "return [getComputedStyle(d).whiteSpace, getComputedStyle(d).textOverflow, d.getBoundingClientRect().height < 30, d.getBoundingClientRect().right <= r.right]")
        check("a long title on one line, cut by an ellipsis, inside its row", fits == ["nowrap", "ellipsis", True, True], fits)
        browser.execute_script("const f = document.getElementById('find'); f.value = 'recrutement'; f.dispatchEvent(new Event('input'))")
        # The results in their own box, the list hidden whole (D127 c2): the one meeting titled so, and it alone.
        results = "return [...document.querySelectorAll('#found:not([hidden]) a.found')].map(a => decodeURIComponent(a.getAttribute('href')))"
        found = wait_for(browser, lambda b: b.execute_script(results) == [f"#/meeting/{named.name}"], 5)
        check("the search finds a meeting by its title", found, browser.execute_script(results))
        browser.execute_script("const f = document.getElementById('find'); f.value = ''; f.dispatchEvent(new Event('input'))")
        head = "return [...document.querySelectorAll('#meeting .named > *')].map(e => [e.tagName, e.className, e.textContent])"
        # From the title's last letter to its length and weight, and their bottoms (D89, board 4): the
        # title's own text, not its box, which may be as wide as the date above it.
        beside_title = ("const w = document.createTreeWalker(document.querySelector('#meeting h1'), NodeFilter.SHOW_TEXT); let t = null; while (w.nextNode()) if (w.currentNode.textContent.trim()) t = w.currentNode;"
                        " const r = document.createRange(); r.selectNodeContents(t); const rs = [...r.getClientRects()], h = rs[rs.length - 1], l = document.querySelector('#meeting .lasts').getBoundingClientRect();"
                        " return [Math.round(l.left - h.right), Math.round(l.bottom - h.bottom)]")
        # The page left goes at once: nothing there until the page asked for is drawn.
        at_head = lambda b, line, part=2: (found[line][part] if len(found := b.execute_script(head)) > line else "")
        browser.execute_script(f"location.hash = '#/meeting/{named.name}'")
        page = wait_for(browser, lambda b: at_head(b, 1, 0) == "H1" and at_head(b, 1, 2) == long, 10)
        got = browser.execute_script(head)
        check("on its page: the date above, the title its heading", page and got[0][0] != "H1" and "·" in got[0][2], got)
        # D89, board 4: how long and how heavy beside the title, on its line — never on the date's above
        # it; read where the title holds on one line beside them, 1920 wide.
        was = browser.get_window_size()
        browser.set_window_size(1920, 1080)
        wait_for(browser, lambda b: b.execute_script("return innerWidth") == 1920, 5)
        beside = browser.execute_script(beside_title)
        check("on its page: its length and weight beside the title, on the title's line (D89)", 0 < beside[0] <= 24 and abs(beside[1]) < 6, beside)
        browser.set_window_size(was["width"], was["height"])
        shot(browser, "d48-named")
        browser.execute_script(f"location.hash = '#/meeting/{marked.name}'")
        as_text = wait_for(browser, lambda b: at_head(b, 1, 2).startswith("<img"), 10)
        written(marked, "minutes/v2", "W" * 80)
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{marked.name}'")
        wide = wait_for(browser, lambda b: at_head(b, 1, 2) == "W" * 80, 10)
        check("a long title with no space does not widen the page",
              wide and browser.execute_script("const e = document.scrollingElement; return e.scrollWidth <= e.clientWidth"),
              browser.execute_script("return [document.scrollingElement.scrollWidth, document.scrollingElement.clientWidth]"))
        written(marked, "minutes/v2", "<img src=x onerror=\"window.named_ran=1\">")
        check("markup in a title is text on the page too",
              as_text and not browser.execute_script("return document.querySelector('#meeting .named img') || window.named_ran"), browser.execute_script(head))
        browser.execute_script(f"location.hash = '#/meeting/{old.name}'")
        dated = wait_for(browser, lambda b: at_head(b, 1, 0) == "H1" and at_head(b, 1, 2) == "Le budget" and "·" in at_head(b, 0, 2), 10)
        check("minutes with no title: their first highlight the heading, the date above (D127 c3)", dated, browser.execute_script(head))
        # Made again: the new title, read from the file as the list reads again.
        written(named, "minutes/v2", "Un nouveau nom")
        browser.execute_script(f"location.hash = '#/meeting/{named.name}'")
        again = wait_for(browser, lambda b: at_head(b, 1, 2) == "Un nouveau nom", 10)
        check("the minutes made again: the meeting takes the new title", again, browser.execute_script(head))
        retitled = wait_for(browser, lambda b: b.execute_script(rows_said)[0][0] == "Un nouveau nom", 10)
        check("its row too", retitled, browser.execute_script(rows_said)[0])
        # A title shorter than its date: its length and weight after its last letter all the same.
        written(named, "minutes/v2", "Point")
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{named.name}'")
        short = wait_for(browser, lambda b: at_head(b, 1, 2) == "Point", 10)
        beside = browser.execute_script(beside_title)
        check("a title shorter than its date: its length and weight just after it, on its line (D89)", short and 0 < beside[0] <= 24 and abs(beside[1]) < 6, beside)


class NeverOpened(Exception):
    """AS's field to name a meeting never came: a FAIL has said what was there instead (#897)."""


def meeting_renamed(now: dt.datetime) -> None:
    """AS. A meeting renamed by hand (D70): the heading a field, the name everywhere at once, as text."""
    # A field never opened ends AS on the FAIL that names it, never on an exception out of main():
    # none of its later steps could hold, and the next scenario is played (#897).
    try:
        renaming(now)
    except NeverOpened:
        pass


def renaming(now: dt.datetime) -> None:
    print("AS. a meeting's heading clicked, a name typed: the list, the page and Libérer de l'espace show it; Escape leaves it; emptied, the minutes' title or the date comes back (D70)")
    meetings = WORK / "renaming"
    with_minutes, bare = meetings / "2026-10-28_14-00", meetings / "2026-10-27_14-00"
    session(with_minutes, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    session(bare, now - dt.timedelta(days=40), 10, {"local.wav": 1000})
    def written(title: str) -> None:
        (with_minutes / "minutes.md").write_text(
            f"---\ncontract: minutes/v2\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\ntitle: {json.dumps(title)}\n---\n\n"
            "## 1.\n\nLe budget.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    written("Du compte rendu")
    given = with_minutes / "title.txt"
    head = lambda b: b.execute_script("return document.querySelector('#meeting h1')?.textContent")
    row = lambda b, folder: b.execute_script(
        "const r = [...document.querySelectorAll('#groups .session')].find(r => r.getAttribute('href').endsWith(arguments[0])); return r.querySelector('.day').textContent", folder.name)
    # A save draws the page again a moment after the heading changes: pressed and typed through what is there then.
    def opened(b) -> None:
        press(b, "rename")
        if not wait_for(b, lambda c: c.execute_script("const f = document.getElementById('naming'); if (f && document.activeElement === f) { f.select(); return true; } return false"), 5):
            seen = b.execute_script("const r = document.getElementById('rename'), a = document.activeElement;"
                                    " return {heading: document.querySelector('#meeting h1')?.textContent ?? null, rename: r ? (r.disabled ? 'disabled' : 'enabled') : null,"
                                    " naming: !!document.getElementById('naming'), active: a ? a.id || a.tagName : null}")
            check("the heading pressed opens the field to name the meeting, focused", False, seen)
            raise NeverOpened
    typed = lambda b, *keys: ActionChains(b).send_keys(*keys).perform()
    def name(b, text: str, key: str) -> None:
        opened(b)
        typed(b, (text or Keys.DELETE) + key)
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{with_minutes.name}'")
        wait_for(browser, lambda b: head(b) == "Du compte rendu", 10)
        # The field opened and left takes the heading's place and nothing more (D127 c3, #1418): the header keeps its
        # height and what is under it stays under the pointer — else a click that leaves the field lands beside its
        # target, as transcript_corrected's pencil did (no layout shift, WCAG 2.2 SC 3.2.1's spirit, CLS).
        # Under it, the tabs, there whether or not its sound plays (D121 criterion 5: a track the window cannot play has no player).
        placed = ("const h = document.querySelector('#meeting .meeting-head'), n = document.querySelector('#meeting [role=tablist]');"
                  " return [Math.round(h.getBoundingClientRect().height), Math.round(n.getBoundingClientRect().top), !!document.getElementById('naming')]")
        rest = browser.execute_script(placed)
        opened(browser)
        typing = browser.execute_script(placed)
        typed(browser, Keys.ESCAPE)
        left = wait_for(browser, lambda b: not b.find_elements(By.ID, "naming"), 5) and browser.execute_script(placed)
        check("a title Kitokey's or the minutes': the field opened and left, the header the same height and the page under it unmoved",
              rest[2] is False and typing[2] is True and rest[:2] == typing[:2] == left[:2], [rest, typing, left])
        # The page's reading after a save held until it is let go: the focus is not to wait for it.
        browser.execute_script("const read = refresh; refresh = (...asked) => new Promise((go) => (window.letRead = go))"
                               ".then(() => { refresh = read; return read(...asked); })")
        focused = lambda b: b.execute_script("return document.activeElement.id || document.activeElement.tagName")
        name(browser, "Point budget Q4", Keys.ENTER)
        check("Enter: the page shows it at once", wait_for(browser, lambda b: head(b) == "Point budget Q4", 5), head(browser))
        check("the focus is back on the heading, the page not read again yet", focused(browser) == "rename", focused(browser))
        browser.execute_script("letRead()")
        check("the list too", wait_for(browser, lambda b: row(b, with_minutes) == "Point budget Q4", 5), row(browser, with_minutes))
        check("kept as one line in title.txt", given.read_text() == "Point budget Q4\n", given.read_text())
        check("read again, the focus is still on the heading", focused(browser) == "rename", focused(browser))
        check("the folder keeps its name", with_minutes.is_dir() and (with_minutes / "session.json").is_file())
        name(browser, "Autre chose", Keys.ESCAPE)
        check("Escape: as it was", wait_for(browser, lambda b: head(b) == "Point budget Q4", 5) and given.read_text() == "Point budget Q4\n", head(browser))
        check("Escape: the focus is back on the heading", browser.execute_script("return document.activeElement.id") == "rename")
        # A reading of the page while typing, the window coming forward: what is typed stays.
        opened(browser)
        typed(browser, "Tapé en cours")
        browser.execute_async_script("const done = arguments[arguments.length - 1]; document.getElementById('meeting').dataset.at = '#/other'; refresh().then(done)")
        kept = browser.execute_script("const f = document.getElementById('naming'); return f && f.value === 'Tapé en cours' && document.activeElement === f")
        check("the page read again keeps what is typed, and the focus", kept)
        # The window losing the focus, the field keeping it: nothing is kept yet.
        browser.execute_script("document.getElementById('naming').dispatchEvent(new Event('blur'))")
        time.sleep(0.3)
        # Where the caret was, the page read again.
        browser.execute_script("document.getElementById('naming').setSelectionRange(2, 4)")
        browser.execute_async_script("const done = arguments[arguments.length - 1]; document.getElementById('meeting').dataset.at = '#/other'; refresh().then(done)")
        check("the page read again keeps the caret", browser.execute_script("const f = document.getElementById('naming'); return [f.selectionStart, f.selectionEnd]") == [2, 4])
        check("another window come forward keeps nothing yet", bool(browser.find_elements(By.ID, "naming")) and given.read_text() == "Point budget Q4\n")
        typed(browser, Keys.ESCAPE)
        # The same name, spaces around it: nothing written. Enter twice: saved once.
        stamp = given.stat().st_mtime_ns
        opened(browser)
        typed(browser, "  Point budget Q4  " + Keys.ENTER)
        wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 5)
        check("the same name with spaces round it writes nothing", given.stat().st_mtime_ns == stamp)
        browser.execute_script("const real = window.__TAURI__.core; window.__saves = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => { if (asked === 'title_saved') window.__saves++; return real.invoke(asked, ...rest); } }; window.restore = () => { window.__TAURI__.core = real; };")
        opened(browser)
        browser.execute_script("const f = document.getElementById('naming'); f.value = 'Une fois'; for (let i = 0; i < 2; i++) f.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));")
        wait_for(browser, lambda b: head(b) == "Une fois", 5)
        check("Enter twice saves once", browser.execute_script("return window.__saves") == 1, browser.execute_script("return window.__saves"))
        browser.execute_script("window.restore()")
        name(browser, "Point budget Q4", Keys.ENTER)
        wait_for(browser, lambda b: head(b) == "Point budget Q4", 5)
        # A reading of the page while a save is on its way: the field is not opened again over it.
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'title_saved' ? new Promise((d) => setTimeout(d, 800)).then(() => real.invoke(asked, ...rest)) : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        opened(browser)
        typed(browser, "Lent" + Keys.ENTER)
        time.sleep(0.2)
        browser.execute_script("document.getElementById('meeting').dataset.at = '#/other'; refresh()")
        wait_for(browser, lambda b: head(b) == "Lent", 5)
        check("a page read during a save: no field left open after it", not browser.find_elements(By.ID, "naming"))
        browser.execute_script("window.restore()")
        name(browser, "Point budget Q4", Keys.ENTER)
        wait_for(browser, lambda b: head(b) == "Point budget Q4", 5)
        # Gone elsewhere while the save is on its way, the focus stays where the person put it.
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'title_saved' ? new Promise((go) => (window.letSave = go)).then(() => real.invoke(asked, ...rest)) : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        opened(browser)
        typed(browser, "Ailleurs" + Keys.ENTER)
        browser.execute_script("document.getElementById('find').focus()")
        away = focused(browser)
        browser.execute_script("window.restore(); letSave()")
        check("the focus put elsewhere during a save stays there once saved and read again",
              away == "find" and wait_for(browser, lambda b: row(b, with_minutes) == "Ailleurs", 5) and focused(browser) == "find", [away, focused(browser)])
        name(browser, "Point budget Q4", Keys.ENTER)
        wait_for(browser, lambda b: head(b) == "Point budget Q4", 5)
        # Made again: it stays. Emptied: the minutes' title.
        written("Refait")
        browser.execute_script("refresh()")
        time.sleep(0.5)
        check("the minutes made again: the name stays", head(browser) == "Point budget Q4", head(browser))
        check("the minutes made again leave the file alone", given.read_text() == "Point budget Q4\n")
        name(browser, "", Keys.ENTER)
        check("emptied: the minutes' title comes back", wait_for(browser, lambda b: head(b) == "Refait", 5), head(browser))
        check("emptied: no file left", not given.exists() and not (with_minutes / ".title.part").exists())
        # Unchanged: the minutes' title is not frozen into a name of the user's.
        opened(browser)
        typed(browser, Keys.ENTER)
        check("Enter on the minutes' title unchanged writes nothing", wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 5) and not given.exists())
        # Leaving the field keeps it.
        opened(browser)
        typed(browser, "En partant")
        browser.find_element(By.ID, "find").click()
        check("leaving the field keeps it", wait_for(browser, lambda b: head(b) == "En partant", 5), head(browser))
        # As text, a path no path.
        mark = "<img src=x onerror=\"window.renamed_ran=1\">"
        name(browser, mark, Keys.ENTER)
        shown = wait_for(browser, lambda b: head(b) == mark and row(b, with_minutes) == mark, 5)
        check("markup is shown as text, on the page and in the list", shown
              and not browser.execute_script("return document.querySelector('#meeting .named img') || document.querySelector('#groups img') || window.renamed_ran"), head(browser))
        browser.execute_script("location.hash = '#/free'")
        freed = wait_for(browser, lambda b: b.execute_script("return [...document.querySelectorAll('#free .freeable .name')].some(n => n.textContent === arguments[0])", mark), 10)
        check("markup is text in Libérer de l'espace too", freed and not browser.execute_script("return document.querySelector('#free img') || window.renamed_ran"))
        browser.execute_script(f"location.hash = '#/meeting/{with_minutes.name}'")
        wait_for(browser, lambda b: head(b) == mark and b.find_elements(By.ID, "rename"), 10)
        name(browser, "../../hors-du-dossier", Keys.ENTER)
        check("a path is a name: shown as text", wait_for(browser, lambda b: head(b) == "../../hors-du-dossier", 5), head(browser))
        check("a path: no folder moved, none made",
              sorted(p.name for p in meetings.iterdir()) == [bare.name, with_minutes.name] and given.read_text() == "../../hors-du-dossier\n", sorted(p.name for p in meetings.iterdir()))
        # No minutes, no name: the date; a name; emptied: the date.
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: "·" in (head(b) or ""), 10)
        dated = head(browser)
        name(browser, "W" * 90, Keys.ENTER)
        check("80 characters at most, the field says so by stopping", wait_for(browser, lambda b: head(b) == "W" * 80, 5), head(browser))
        # A heading that fits stays on one line: the button adds nothing to its width.
        name(browser, "Revue d'équipe", Keys.ENTER)
        wait_for(browser, lambda b: head(b) == "Revue d'équipe", 5)
        one = browser.execute_script("const b = document.getElementById('rename'), r = document.createRange(); r.selectNodeContents(b); return r.getClientRects().length")
        check("a short name stays on one line", one == 1, one)
        name(browser, "W" * 90, Keys.ENTER)
        wait_for(browser, lambda b: head(b) == "W" * 80, 5)
        check("the longest name does not widen the page", browser.execute_script("const e = document.scrollingElement; return e.scrollWidth <= e.clientWidth"))
        shot(browser, "d70-named")
        opened(browser)
        shot(browser, "d70-naming")
        typed(browser, "Revue d'équipe" + Keys.ENTER)
        wait_for(browser, lambda b: head(b) == "Revue d'équipe", 5)
        # Libérer de l'espace: the name, the date beside it.
        browser.execute_script("location.hash = '#/free'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#free .freeable .name"), 10)
        freed = browser.execute_script("return [...document.querySelectorAll('#free .freeable')].map(r => [r.querySelector('.name').textContent, r.querySelector('.length').textContent])")
        check("Libérer de l'espace names it, its date beside it", any(n == "Revue d'équipe" and "·" in l for n, l in freed), freed)
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == "Revue d'équipe", 10)
        name(browser, "", Keys.ENTER)
        check("emptied, no minutes: the date comes back", wait_for(browser, lambda b: head(b) == dated, 5), head(browser))
        # Refused: said, the field still open, what was typed kept.
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'title_saved' ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        name(browser, "Refusé", Keys.ENTER)
        said = wait_for(browser, lambda b: b.find_elements(By.ID, "naming-said") and b.find_element(By.ID, "naming-said").is_displayed(), 5)
        check("a name refused is said, in French", said and browser.find_element(By.ID, "naming-said").get_attribute("textContent") == "Nom non enregistré\u00a0: REFUS")
        check("refused: the field stays, what was typed in it", browser.find_element(By.ID, "naming").get_attribute("value") == "Refusé")
        # A reading of the page keeps the sentence with the field, and leaves the focus where it is.
        browser.execute_async_script("const done = arguments[arguments.length - 1]; document.getElementById('meeting').dataset.at = '#/other'; refresh().then(done)")
        check("the page read again keeps the refusal", browser.find_element(By.ID, "naming-said").is_displayed() and browser.find_element(By.ID, "naming").get_attribute("value") == "Refusé")
        typed(browser, Keys.ESCAPE)
        # Refused, the user gone elsewhere: the page read again neither brings them back nor tries again.
        opened(browser)
        typed(browser, "Refusé ailleurs")
        browser.execute_script("window.__refused = 0; const was = window.__TAURI__.core; window.__TAURI__.core = { ...was, invoke: (asked, ...rest) => { if (asked === 'title_saved') window.__refused++; return was.invoke(asked, ...rest); } };")
        browser.find_element(By.ID, "find").click()
        wait_for(browser, lambda b: b.find_element(By.ID, "naming-said").is_displayed(), 5)
        for _ in range(2):
            browser.execute_async_script("const done = arguments[arguments.length - 1]; document.getElementById('meeting').dataset.at = '#/other'; refresh().then(done)")
        time.sleep(0.2)
        check("refused, gone elsewhere: the page read again leaves the focus there", browser.execute_script("return document.activeElement.id") == "find", browser.execute_script("return document.activeElement.id"))
        check("refused, gone elsewhere: nothing tried again without a gesture", browser.execute_script("return window.__refused") == 1, browser.execute_script("return window.__refused"))
        # The address left: each way out says it, where it stays.
        press(browser, "settings-link")
        told = wait_for(browser, lambda b: b.find_element(By.ID, "pane-said").is_displayed() and "REFUS" in b.find_element(By.ID, "pane-said").get_attribute("textContent"), 5)
        check("refused, then Réglages: said in the pane", told, browser.find_element(By.ID, "pane-said").get_attribute("textContent"))
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == dated, 10)
        # The answer coming after the page was left: said there too.
        browser.execute_script("const r = window.__TAURI__.core; window.__TAURI__.core = { ...r, invoke: (asked, ...rest) => asked === 'title_saved' ? new Promise((_, no) => setTimeout(() => no('LENT'), 500)) : r.invoke(asked, ...rest) };")
        opened(browser)
        typed(browser, "Refusé plus tard" + Keys.ENTER)
        browser.execute_script("location.hash = '#/settings'")
        told = wait_for(browser, lambda b: "LENT" in b.find_element(By.ID, "pane-said").get_attribute("textContent") and b.find_element(By.ID, "pane-said").is_displayed(), 5)
        check("refused after the page was left: said in the pane", told, browser.find_element(By.ID, "pane-said").get_attribute("textContent"))
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == dated, 10)
        browser.execute_script("window.restore(); const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'title_saved' ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        # Refused, then Escape: no sentence for the next address. Refused, then a slower try that saves: none either.
        opened(browser)
        typed(browser, "Refusé" + Keys.ENTER)
        wait_for(browser, lambda b: b.find_element(By.ID, "naming-said").is_displayed(), 5)
        typed(browser, Keys.ESCAPE)
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 5)
        check("refused, then Escape: nothing said at the next address", not browser.find_element(By.ID, "pane-said").is_displayed())
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == dated, 10)
        opened(browser)
        typed(browser, "Refusé" + Keys.ENTER)
        wait_for(browser, lambda b: b.find_element(By.ID, "naming-said").is_displayed(), 5)
        browser.execute_script("window.restore(); const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'title_saved' ? new Promise((d) => setTimeout(d, 400)).then(() => real.invoke(asked, ...rest)) : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        browser.execute_script("document.getElementById('naming').blur(); location.hash = '#/settings'")
        wait_for(browser, lambda b: (bare / "title.txt").exists(), 5)
        time.sleep(0.3)
        check("refused, then saved by a slower try: no sentence says otherwise", not browser.find_element(By.ID, "pane-said").is_displayed(), browser.find_element(By.ID, "pane-said").get_attribute("textContent"))
        (bare / "title.txt").unlink()
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == dated, 10)
        browser.execute_script("window.restore(); const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'title_saved' ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        # Refused while leaving for another meeting: said in the pane, never to no one.
        opened(browser)
        typed(browser, "Refusé en partant")
        browser.execute_script(f"document.getElementById('naming').blur(); location.hash = '#/meeting/{with_minutes.name}'")
        told = wait_for(browser, lambda b: b.find_element(By.ID, "pane-said").is_displayed() and "REFUS" in b.find_element(By.ID, "pane-said").get_attribute("textContent"), 5)
        check("refused on the way to another meeting: said in the pane", told, browser.find_element(By.ID, "pane-said").get_attribute("textContent"))
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == dated, 10)
        # Refused, then the folder gone: the address is replaced, no hashchange, and it is said all the same.
        gone = meetings / "2026-10-20_14-00"
        session(gone, now - dt.timedelta(days=45), 10, {"local.wav": 1000})
        browser.execute_async_script("const done = arguments[arguments.length - 1]; refresh().then(done)")
        browser.execute_script(f"location.hash = '#/meeting/{gone.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "rename") and b.execute_script("return document.getElementById('meeting').dataset.name") == gone.name, 10)
        opened(browser)
        typed(browser, "Refusé" + Keys.ENTER)
        wait_for(browser, lambda b: b.find_element(By.ID, "naming-said").is_displayed(), 5)
        shutil.rmtree(gone)
        browser.execute_async_script("const done = arguments[arguments.length - 1]; refresh().then(done)")
        told = wait_for(browser, lambda b: b.find_element(By.ID, "pane-said").is_displayed() and "REFUS" in b.find_element(By.ID, "pane-said").get_attribute("textContent"), 5)
        check("refused, then its folder gone: said in the pane", told, browser.find_element(By.ID, "pane-said").get_attribute("textContent"))
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: head(b) == dated, 10)
        check("then the next address says nothing", not browser.find_element(By.ID, "pane-said").is_displayed())
        browser.execute_script("window.restore()")
        # Marks that show nothing, as a paste gives them: no name, and nothing to apologise for.
        name(browser, "Provisoire", Keys.ENTER)
        check("named again: the page shows it", wait_for(browser, lambda b: head(b) == "Provisoire", 5), head(browser))
        opened(browser)
        browser.execute_script("document.getElementById('naming').value = '\\u200b\\u2060'")
        typed(browser, Keys.ENTER)
        check("marks that show nothing: the name goes, the date back, nothing refused", wait_for(browser, lambda b: head(b) == dated, 5) and not (bare / "title.txt").exists() and not browser.find_elements(By.ID, "naming-said"), head(browser))
        opened(browser)
        typed(browser, "Refusé")
        typed(browser, Keys.ESCAPE)
        check("Escape: the sentence goes, the date as it was", not browser.find_elements(By.ID, "naming-said") and head(browser) == dated, head(browser))
        # The meeting being recorded can be named too.
        live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
        # What this scenario records from here stops with a track the window plays, as capture's does (`playable-track`): its page at
        # rest is then the player's card, its range or its line before a transcript (#1076, #1134; D121 criterion 5).
        with wave.open(str(meetings / "playable-track"), "wb") as made:
            made.setnchannels(2)
            made.setsampwidth(3)
            made.setframerate(48000)
            made.writeframes(bytes(6 * 48000 * 2))
        recording = meetings / "2026-10-18_12-00"
        # The window's presses on « Enregistrer », counted as they reach it, for the stop's check (#763).
        browser.execute_script("window.__recordClicks = 0; document.getElementById('record')"
                               ".addEventListener('click', () => { window.__recordClicks += 1; }, true)")
        browser.find_element(By.ID, "record").click()
        start_pressed = time.monotonic()
        wait_for(browser, lambda b: (recording / "session.json").exists() and live(b), 10)
        # D89: while it records, the header's name says it — the dot of its i red and 1.375 times larger, the cut following.
        dot = ("const d = document.getElementById('name-dot'), g = document.getElementById('name-gap');"
               " return [getComputedStyle(d).fill === getComputedStyle(document.getElementById('record')).backgroundColor,"
               " Math.abs(d.getAttribute('r') - d.dataset.rest * 1.375) <= 0.1, g.getAttribute('r') === g.dataset.live, d.getBoundingClientRect().width > 0]")
        # Awaited, then read again: « Enregistrer » takes the red in --d-instant (`.button`'s background-color transition, D120),
        # the dot at once — read in between, the two reds differ (twice in #1619's short attests at 84e74c8).
        wait_for(browser, lambda b: b.execute_script(dot) == [True, True, True, True], 2)
        check("recording: the name's dot red and 1.375 times larger, the cut following (D89)", browser.execute_script(dot) == [True, True, True, True], browser.execute_script(dot))
        # Recording beside a page's own primary — « Transcrire » on a meeting not transcribed —: « Enregistrer » secondary (D206),
        # still red, hovered too (ines on #1714).
        browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
        wait_for(browser, lambda b: pane_lead(b) and "secondary" in b.find_element(By.ID, "record").get_attribute("class").split(), 10)
        RED = (TOKEN_COLOUR + "const red = token('--red'), r = document.getElementById('record');"
               " return [r.classList.contains('secondary'), r.classList.contains('live'), getComputedStyle(r).backgroundColor === red]")
        beside = browser.execute_script(RED)
        ActionChains(browser).move_to_element(browser.find_element(By.ID, "record")).perform()
        time.sleep(0.3)
        hovered = browser.execute_script(RED)
        ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, ".brand")).perform()
        check("recording beside a page's « Transcrire »: « Enregistrer » secondary and red, hovered too (D206)",
              pane_lead(browser) == ["make-transcript"] and beside == [True, True, True] and hovered == [True, True, True],
              [pane_lead(browser), beside, hovered])
        browser.execute_script(f"location.hash = '#/meeting/{recording.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "rename") and b.execute_script("return document.getElementById('meeting').dataset.name") == recording.name, 10)
        name(browser, "En direct", Keys.ENTER)
        check("while recording: named at once", wait_for(browser, lambda b: head(b) == "En direct", 5), head(browser))
        check("while recording: kept in its folder", (recording / "title.txt").read_text() == "En direct\n")
        waiting = browser.execute_script("return [...document.querySelectorAll('#meeting .card > p.none')].map((p) => p.textContent).sort()")
        check("while recording: its cards say what comes at the stop, never « Pas encore de … » (D150, the UX audit's m5)",
              waiting == ["La transcription s’écrira à l’arrêt.", "Le compte rendu s’écrira à l’arrêt."], waiting)
        # While it records, Libérer de l'espace names it too, busy, its date beside.
        browser.execute_script("location.hash = '#/free'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#free .freeable.busy"), 10)
        busy = browser.execute_script("return [...document.querySelectorAll('#free .freeable.busy')].map(r => [r.querySelector('.name').textContent, r.querySelector('.length').textContent])")
        check("being recorded, Libérer de l'espace names it, its date beside", bool(busy) and busy[0][0] == "En direct" and "·" in busy[0][1], busy)
        browser.execute_script(f"location.hash = '#/meeting/{recording.name}'")
        wait_for(browser, lambda b: head(b) == "En direct", 10)
        # #1076: while it records, its page shows the time running and both sides' levels, read from what the bar
        # reads (`recording_now`); neither is a live region, as the bar's are not.
        alive = ("const t = document.getElementById('page-time'), m = [...document.querySelectorAll('#meeting .page-level')];"
                 " return t && t.getClientRects().length ? {time: t.textContent, live: t.closest('[aria-live]') !== null || m.some(e => e.closest('[aria-live]') !== null),"
                 " meters: m.map(e => [e.getAttribute('role'), e.getAttribute('aria-label'), Number(e.getAttribute('aria-valuenow'))])} : null")
        first_seen = wait_for(browser, lambda b: b.execute_script(alive), 5) and browser.execute_script(alive)
        time.sleep(1.2)
        later = browser.execute_script(alive)
        check("while it records, its page shows the time running and both sides' levels as meters, no live region (#1076)",
              bool(first_seen) and bool(later) and later["time"] != first_seen["time"] and later["time"].count(":") == 2 and not later["live"]
              and [m[0] for m in later["meters"]] == ["meter", "meter"] and all(m[1] for m in later["meters"]) and all(m[2] > 0 for m in later["meters"]),
              [first_seen, later])
        # #1133: the page drawn again while it records (a focus, a change of address, a gesture) starts from what it last
        # read, never from « 00:00:00 » and empty meters until its next reading: read the very drawing, as it is put in.
        redrawn = ("const done = arguments[arguments.length - 1], old = document.getElementById('page-time');"
                   " const seen = new MutationObserver(() => { const t = document.getElementById('page-time');"
                   " if (t && t !== old) { seen.disconnect(); done({time: t.textContent,"
                   " meters: [...document.querySelectorAll('#meeting .page-level')].map(e => Number(e.getAttribute('aria-valuenow'))),"
                   " bars: [...document.querySelectorAll('#meeting .page-level')].map(e => [...e.children].filter(i => parseFloat(i.style.height) > 0).length)}); } });"
                   " seen.observe(document.body, {childList: true, subtree: true}); refresh();"
                   " setTimeout(() => { seen.disconnect(); done(null); }, 4000);")
        drawn_again = browser.execute_async_script(redrawn)
        check("while it records, drawn again: the page starts from its last reading, never « 00:00:00 » nor an empty meter (#1133), its traces going on (#1179)",
              bool(drawn_again) and drawn_again["time"] != "00:00:00" and len(drawn_again["meters"]) == 2 and all(m > 0 for m in drawn_again["meters"])
              and all(b > 1 for b in drawn_again["bars"]),
              drawn_again)
        # #1204: said confidential while it records, its header says it — the lock and its word first, beside « Enregistrement »;
        # no longer, gone.
        chips = "return [...document.querySelectorAll('#meeting .meeting-title .holds .chip')].map(c => [c.classList.contains('locked'), !!c.querySelector('svg.lock'), c.textContent.trim()])"
        browser.find_element(By.ID, "confidential-switch").click()
        said = wait_for(browser, lambda b: (b.execute_script(chips) or [[False]])[0][0], 5)
        check("while it records, said confidential: its header shows the lock and « Confidentielle » first, beside « Enregistrement » (#1204)",
              said and browser.execute_script(chips)[:2] == [[True, True, "Confidentielle"], [False, False, "Enregistrement"]], browser.execute_script(chips))
        browser.find_element(By.ID, "confidential-switch").click()
        gone = wait_for(browser, lambda b: b.execute_script(chips)[0] == [False, False, "Enregistrement"] and not any(c[0] for c in b.execute_script(chips)), 5)
        check("no longer confidential: the header's lock gone (#1204)", gone and not (recording / "confidential").exists(), browser.execute_script(chips))
        # #1112: the time large in the who-spoke area, as Voice Memos and Granola centre it, the meters under it; nothing
        # left at the legend's right, where the range stands at rest.
        big = ("const t = document.getElementById('page-time'), d = document.querySelector('#meeting .drawing'), h = document.querySelector('#meeting h1'),"
               " m = [...document.querySelectorAll('#meeting .page-level')]; if (!t || !d || !h) return null; const r = t.getBoundingClientRect();"
               " return {inside: d.contains(t), size: parseFloat(getComputedStyle(t).fontSize), heading: parseFloat(getComputedStyle(h).fontSize),"
               " tabular: getComputedStyle(t).fontVariantNumeric.includes('tabular-nums'),"
               " under: m.length === 2 && m.every(e => d.contains(e) && e.getBoundingClientRect().top >= r.bottom),"
               " right: document.querySelector('#meeting .legend .range')?.textContent ?? null,"
               # Each side's label right under its own meter (Gestalt proximity), within the meter's width.
               " labels: m.map((e, i) => { const l = e.parentElement.querySelector(i ? ':scope > .remote' : ':scope > .here'); if (!l) return false;"
               " const a = e.getBoundingClientRect(), b = l.getBoundingClientRect();"
               " return b.left >= a.left - 1 && b.right <= a.right + 1 && b.top >= a.bottom - 1 && b.top - a.bottom <= 16; })}")
        large = browser.execute_script(big)
        check("while it records, the time stands large in the who-spoke area, tabular, the meters under it, each side's label under its meter, nothing at the legend's right (#1112)",
              large is not None and large["inside"] and large["size"] >= large["heading"] and large["tabular"] and large["under"] and large["right"] is None and large["labels"] == [True, True],
              large)
        # Its page while it records, seen (#1076, T4; the source of the Store's recording shot): 420 and 1100 px, light and dark.
        size = browser.get_window_size()
        drawn_meters = ("const d = document.querySelector('#meeting .drawing')?.getBoundingClientRect(); if (!d) return null;"
                        " return [...document.querySelectorAll('#meeting .page-level')].map(e => { const r = e.getBoundingClientRect();"
                        " return [Math.round(r.width), Math.round(r.height), r.left >= d.left - 1 && r.right <= d.right + 1 && r.top >= d.top - 1 && r.bottom <= d.bottom + 1]; })")
        for width in (420, 1100):
            browser.set_window_size(width, 800)
            time.sleep(0.5)
            browser.execute_script("scrollTo(0, 0)")
            # #1112: each side's meter drawn, at both widths — wide enough to read, a bar's height, inside the area.
            meters_seen = browser.execute_script(drawn_meters)
            check(f"at {width} px, both meters drawn: at least 120 × 4 px, inside the who-spoke area (#1112)",
                  meters_seen is not None and len(meters_seen) == 2 and all(w >= 120 and h >= 4 and inside for w, h, inside in meters_seen), meters_seen)
            for theme in ("light", "dark"):
                shot_themed(browser, f"d1076-recording-{width}-{theme}", theme)
        browser.set_window_size(size["width"], size["height"])
        time.sleep(0.3)
        # Pressed once it is the stop gesture, as the shell says it: recording, nothing stopping, no
        # press of the window's still answered — and once the shell's half second has passed since
        # the start's press, which takes a press within it for the same one (D68). 6eb6ce0's red in a
        # full run: the meeting named 0.26 s after the start, the stop pressed inside that half second,
        # no stop logged (#763). On a miss, the button's, the shell's and the folder's states are said,
        # and how many presses reached the button.
        state = ("const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('header').then((h) =>"
                 " done({recording: h.recording, stopping: h.stopping, asked: recordAsked,"
                 " button: document.getElementById('record').className}))")
        gesture = lambda b: (lambda s: s["recording"] and not s["stopping"] and s["asked"] is None and "live" in s["button"])(b.execute_async_script(state))
        ready = wait_for(browser, gesture, 10)
        time.sleep(max(0.0, 0.6 - (time.monotonic() - start_pressed)))
        before = browser.execute_async_script(state)
        clicks = browser.execute_script("return window.__recordClicks")
        after_start = round(time.monotonic() - start_pressed, 2)
        browser.find_element(By.ID, "record").click()
        stopped = wait_for(browser, lambda b: "stopped" in (recording / "session.json").read_text() and not live(b), 10)
        check("stopped: the name stays", ready and stopped and (recording / "title.txt").read_text() == "En direct\n" and head(browser) == "En direct",
              {"name": head(browser), "before the press": before, "after": browser.execute_async_script(state),
               "presses reaching the button": [clicks, browser.execute_script("return window.__recordClicks")],
               "pressed, seconds after the start's press": after_start,
               "session.json": (recording / "session.json").read_text()})
        # #1076: once it stops, the page leaves the live time and meters for its rest, its poll ended: the meeting's range,
        # or, with no transcript yet, the line saying when who spoke will appear (#1134: no legend while nothing is drawn).
        resting = ("return document.querySelector('#meeting .legend .range')?.textContent"
                   " ?? document.getElementById('who-spoke-later')?.textContent ?? ''")
        at_rest = lambda b: "–" in b.execute_script(resting) or bool(b.find_elements(By.ID, "who-spoke-later"))
        settled = wait_for(browser, lambda b: b.execute_script(alive) is None and at_rest(b), 10)
        check("stopped: the page at rest again, its range or its line before a transcript, no live time nor meters (#1076, #1134)", settled,
              [browser.execute_script(alive), browser.execute_script(resting)])
        rest = ("const d = document.getElementById('name-dot'), g = document.getElementById('name-gap');"
                " return [getComputedStyle(d).fill === getComputedStyle(document.querySelector('.brand svg')).color, d.getAttribute('r') === d.dataset.rest, g.getAttribute('r') === g.dataset.rest]")
        check("stopped: the name at rest again, its dot in the name's ink (D89)", browser.execute_script(rest) == [True, True, True], browser.execute_script(rest))
        # #1076: stopped from elsewhere — by the shell's own command, as the tray, the shortcut and the bar stop it —, the
        # window's button is never pressed, and its redraw a moment after a press (`setTimeout(refresh, 1200)`) never
        # comes: the page's poll alone draws the range back.
        now_meeting = ("const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('recording_now')"
                       ".then((n) => done(n.recording && n.meeting ? n.meeting : null), () => done(null))")
        # Pressed only once the shell holds no recording nor its stop: before, a press counts as the stop going on, and
        # is let go (`ask_recording`) — s1076ok2's red was that press, not the page.
        idle_header = ("const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('header')"
                       ".then((h) => done(!h.recording && !h.stopping), () => done(false))")
        wait_for(browser, lambda b: b.execute_async_script(idle_header), 10)
        time.sleep(0.6)
        browser.execute_script("window.__TAURI__.core.invoke('record', { start: true })")
        wait_for(browser, lambda b: b.execute_async_script(now_meeting), 10)
        again = browser.execute_async_script(now_meeting)
        first_drawn = None
        if again:
            # The same folder as before (the recorder played here names it): the page left, then opened again, so it is
            # drawn for the recording. Its first drawing read as it is put in (#1133).
            browser.execute_script("location.hash = '#/'")
            first_drawn = browser.execute_async_script(
                "const done = arguments[arguments.length - 1], seen = new MutationObserver(() => {"
                " const t = document.getElementById('page-time'); if (t) { seen.disconnect(); done(t.textContent); } });"
                " seen.observe(document.body, {childList: true, subtree: true}); location.hash = arguments[0];"
                " setTimeout(() => { seen.disconnect(); done(null); }, 5000);", f"#/meeting/{again}")
        # #1133 (marc's review): a meeting recorded again under the same name — a deleted one's name is free again in the
        # same minute (capture's `new_folder`) — never starts from the last recording's reading: the time never goes back.
        check("recorded again under the same name: its page starts at « 00:00:00 », not at the last recording's time (#1133)",
              first_drawn == "00:00:00", [again, first_drawn])
        live_again = bool(again) and wait_for(browser, lambda b: b.execute_script(alive), 10)
        # #1130 (sam's review): a track gained while it records (`session-audio/v2`, *A track gained later*), as a real
        # capture writes it at once: the page offers its sound (`listen`), and a slider's children are presentational
        # (WAI-ARIA 1.2), so neither meter may stand inside one — nor the time take a press for a seek.
        if again:
            folder = recording.parent / again
            record = json.loads((folder / "session.json").read_text())
            record["tracks"] = {"local": {"device": "Mic"}}
            with wave.open(str(folder / "local.wav"), "wb") as made:
                made.setnchannels(1)
                made.setsampwidth(2)
                made.setframerate(48000)
                made.writeframes(bytes(2 * 48000))
            (folder / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
            (folder / "session.json").write_text(json.dumps(record))
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{again}")
        tracked = ("const m = [...document.querySelectorAll('#meeting [role=meter]')], t = document.getElementById('page-time');"
                   " return t && t.getClientRects().length ? {meters: m.length, in_slider: m.filter(e => e.closest('[role=slider]')).length,"
                   " time_in_slider: t.closest('[role=slider]') !== null, sliders: document.querySelectorAll('#meeting [role=slider]').length} : null")
        seen_tracked = bool(again) and wait_for(browser, lambda b: b.execute_script(tracked), 10)
        got_tracked = browser.execute_script(tracked)
        check("while it records, a track gained: both meters and the time stand in no slider (#1130)",
              seen_tracked and got_tracked is not None and got_tracked["meters"] == 2 and got_tracked["in_slider"] == 0 and not got_tracked["time_in_slider"],
              got_tracked)
        time.sleep(0.8)
        browser.execute_script("window.__TAURI__.core.invoke('record', { start: false })")
        drawn_back = live_again and wait_for(browser, lambda b: b.execute_script(alive) is None and at_rest(b), 5)
        check("stopped from elsewhere, the window's button not pressed: the page draws its rest back by itself (#1076, #1134)", drawn_back,
              [again, live_again, browser.execute_script(alive), browser.execute_script(resting)])
