"""The window's e2e: silence (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import shot, shot_themed
from e2e.page import service_checked, context_opened, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def nothing_silent(now: dt.datetime) -> None:
    """AP. What the user does and fails says so; a folder that cannot be read is no empty list (D67)."""
    print("AP. a command that fails says it, in the user's language; a folder unread is said and tried again (D67)")
    meetings = WORK / "silence"
    session(meetings / "2026-10-20_10-00", now - dt.timedelta(days=3), 20, {"local.wav": 1000})
    shown = lambda b, id_: b.find_element(By.ID, id_).is_displayed()
    text = lambda b, id_: b.find_element(By.ID, id_).get_attribute("textContent")
    # `core` itself is frozen, the object holding it not: a copy with the command stood in.
    refuse = "const real = window.__TAURI__.core, refused = arguments[0]; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === refused ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };"
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: shown(b, "meeting"), 10)
        # The real commands on a meeting gone: what the user reads is the shell's own sentence.
        for step in ("minutes", "transcript"):
            browser.execute_script("stepAgain('gone', arguments[0], 'failed').click()", step)
            banner = lambda b: b.execute_script("const p = document.getElementById('page-said'); return p && !p.hidden ? p.querySelector('p').textContent : ''")
            wait_for(browser, banner, 5)
            said = banner(browser)
            check(f"{step}: « Réessayer » on a meeting gone says so, in French, never the command's raw text",
                  said.startswith("Impossible de relancer") and "n’est plus dans le dossier" in said, said)
        browser.execute_script("pageRefused('')")
        browser.execute_script(refuse, "agreement_shown")
        browser.execute_script("location.hash = '#/agree/2026-10-20_10-00'")
        refused = wait_for(browser, lambda b: shown(b, "pane-said"), 5)
        check("an agreement refused: said in the pane, back at the list", refused
              and text(browser, "pane-said") == "Impossible d’envoyer cette réunion\u00a0: REFUS", text(browser, "pane-said"))
        browser.execute_script("window.restore(); location.hash = '#/settings/listening'")
        check("another address: the sentence goes", wait_for(browser, lambda b: not shown(b, "pane-said"), 5))
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(refuse, "settings_saved")
        press(browser, "fold")
        folded = wait_for(browser, lambda b: shown(b, "pane-said"), 5)
        check("the sidebar's fold not kept: said in the pane, the sidebar still as asked",
              folded and text(browser, "pane-said") == "La position de la barre latérale ne sera pas mémorisée\u00a0: REFUS"
              and not shown(browser, "sidebar"), text(browser, "pane-said"))
        shot(browser, "d67-pane-said")
        browser.execute_script("window.restore()")
        press(browser, "unfold")
        check("kept at last: the sentence goes", wait_for(browser, lambda b: not shown(b, "pane-said"), 5))
        browser.execute_script(refuse, "transcription_models")
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "transcription-online"), 10)
        # Settings drawn before, drawn anew: the key tested once that drawing is done.
        time.sleep(1)
        press(browser, "transcription-online")
        if shown(browser, "transcription-agreed"):
            press(browser, "transcription-agreed")
        answer = service_checked(browser, "transcription")
        check("a hearing service's key test refused: said where it is asked, no model listed (D95)",
              answer == "REFUS" and not shown(browser, "transcription-models"), answer)
        browser.execute_script("window.restore()")
        browser.execute_script("location.hash = '#/'")
        # The folder refused, then given back: said, and read again on the click.
        meetings.chmod(0)
        try:
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            said = wait_for(browser, lambda b: shown(b, "empty-again"), 10)
            check("the meetings' folder unread: said, no recording offered as if it were empty, a way to try again",
                  said and text(browser, "none") == "Impossible de lire les réunions de Dossier personnel / silence."
                  and text(browser, "none-do").startswith("Vérifiez que le disque")
                  and text(browser, "empty-again") == "Réessayer" and not shown(browser, "empty-record"), text(browser, "none"))
            browser.set_window_size(420, 400)
            browser.execute_script("document.getElementById('empty').scrollIntoView()")
            for theme in ("light", "dark"):
                shot_themed(browser, f"d67-unread-{theme}", theme)
            press(browser, "empty-again")
            time.sleep(0.3)
            check("tried again, still refused: still said", shown(browser, "empty-again"))
        finally:
            meetings.chmod(0o755)
        browser.set_window_size(1100, 800)
        browser.execute_script("document.getElementById('empty-again').click()")
        check("tried again, given back: the meetings are there", wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#groups .session") and not shown(b, "empty"), 10))
    # A meeting's folder locked while it is recorded: the mark refused for real, the switch on says so.
    recorded = WORK / "silence-marked"
    recorded.mkdir()
    with Window(recorded, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True) as browser:
        press(browser, "small-record")
        wait_for(browser, lambda b: shown(b, "small-stop"), 10)
        made = wait_for(browser, lambda b: list(recorded.glob("*/session.json")) and shown(b, "small-lock"), 15)
        folder = next(recorded.glob("*/session.json")).parent if made else recorded
        folder.chmod(0o555)
        click = "document.getElementById('small-lock').click()"
        top = "return document.getElementById('small-stop').getBoundingClientRect().top"
        try:
            before = browser.execute_script(top)
            browser.execute_script(click)
            said = wait_for(browser, lambda b: shown(b, "small-said"), 8)
            check("said, Arrêter stays where it is", browser.execute_script(top) == before)
            check("confidential refused in the small window: said, its lock not pressed, never promising what is not so",
                  said and "Impossible de marquer la réunion comme confidentielle" in text(browser, "small-said")
                  and browser.execute_script("return document.getElementById('small-lock').getAttribute('aria-pressed')") == "false",
                  text(browser, "small-said"))
        finally:
            folder.chmod(0o755)
        check("given back, it is kept at the next try and the sentence goes",
              wait_for(browser, lambda b: not shown(b, "small-said") and (folder / "confidential").exists(), 8), sorted(p.name for p in folder.glob("*")))
        browser.execute_script(click)
        wait_for(browser, lambda b: not (folder / "confidential").exists(), 5)
        folder.chmod(0o555)
        try:
            browser.execute_script(click)
            wait_for(browser, lambda b: shown(b, "small-said"), 8)
        finally:
            folder.chmod(0o755)
        # A press within half a second of the last is taken for the same one.
        time.sleep(0.6)
        press(browser, "small-stop")
        check("stopped before the next try: tried once more, and kept",
              wait_for(browser, lambda b: shown(b, "small-record") and (folder / "confidential").exists() and not shown(b, "small-said"), 10))
        # The clock stood in: the next recording is the same folder, its mark taken away.
        (folder / "confidential").unlink()
        time.sleep(2)
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 15)
        time.sleep(0.6)
        folder.chmod(0o555)
        try:
            browser.execute_script(click)
            wait_for(browser, lambda b: shown(b, "small-said"), 8)
            time.sleep(0.6)
            press(browser, "small-stop")
            at_rest = wait_for(browser, lambda b: shown(b, "small-record") and "n’est pas confidentielle" in text(b, "small-said"), 10)
            first = browser.execute_script("const s = document.getElementById('small-said'); return (s.parentElement.id === 'small' ? s : s.parentElement).previousElementSibling.className")
            check("stopped with the mark refused: said at rest as it is, right under the bar's row, and nothing marked",
                  at_rest and first == "bar-row" and not (folder / "confidential").exists(), (text(browser, "small-said"), first))
        finally:
            folder.chmod(0o755)
        time.sleep(2)
        press(browser, "small-record")
        check("the next recording starts clean", wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed() and not shown(b, "small-said"), 15))
        time.sleep(0.6)
        press(browser, "small-stop")
    for language, raw in (("fr_FR.UTF-8", False), ("en_US.UTF-8", True)):
        with Window(meetings, language, "reminder = false\n" + ("developer = true\n" if raw else ""), ) as browser:
            told = browser.execute_async_script(
                "const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('minutes_again', { name: 'gone' }).then(() => done(''), (why) => done(String(why)));")
            check(f"the raw text only in developer mode ({'on' if raw else 'off'})", ("gone is no session" in told) == raw, told)
            if raw:
                # « More » with its items (D89, D121): Enter opens it on the first, ↑ on the last (the trash, D121), expanded while open.
                wait_for(browser, lambda b: b.find_elements(By.ID, "more-open"), 10)
                opened_on = []
                for key in (Keys.ENTER, Keys.ARROW_UP):
                    browser.execute_script("document.getElementById('more-open').focus()")
                    ActionChains(browser).send_keys(key).perform()
                    wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 2)
                    opened_on.append(browser.execute_script("return [document.activeElement.id, document.getElementById('more-open').getAttribute('aria-expanded')]"))
                    ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                    wait_for(browser, lambda b: not b.find_element(By.ID, "more-menu").is_displayed(), 2)
                check("in developer mode, « More » opens on its first by Enter, on its last by ↑, expanded while open (D89, D121)",
                      opened_on == [["rename-item", "true"], ["trash-meeting", "true"]], opened_on)
                browser.execute_script("document.getElementById('more-open').focus()")
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 2)
                ActionChains(browser).send_keys(Keys.TAB).perform()
                left_ = wait_for(browser, lambda b: not b.find_element(By.ID, "more-menu").is_displayed(), 2)
                check("Tab leaves « More » closed, not expanded (D89)",
                      left_ and browser.execute_script("return document.getElementById('more-open').getAttribute('aria-expanded')") == "false")
                described = browser.execute_script("const b = document.getElementById('confidential-switch'); return document.getElementById(b.getAttribute('aria-describedby'))?.textContent")
                check("in English, the switch's description: « This meeting stays on this computer » (D89)", described == "This meeting stays on this computer", described)
    # What the page reads and cannot: said where the eye is, in the user's language; asked by no gesture
    # or not, never only a line in the log (D67).
    for language, not_opened, not_read, unread, gone in (
        ("fr_FR.UTF-8", "Impossible d’ouvrir cette réunion\u00a0: ", "Impossible de relire le contexte\u00a0: ", "Les réunions ne peuvent pas être lues", "n’est plus dans le dossier"),
        ("en_US.UTF-8", "Couldn’t open this meeting: ", "Couldn’t reload the context: ", "The meetings cannot be read", "is no longer in the meetings"),
    ):
        context_file = meetings / "2026-10-20_10-00" / "context.txt"
        context_file.write_text("Budget 2026")
        with Window(meetings, language, "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: shown(b, "meeting") and b.find_elements(By.ID, "context"), 10)
            # A making stood in, then over, the context not read back: its text stays, the sentence comes.
            browser.execute_script(
                "const real = window.__TAURI__.core, name = arguments[0]; window.making = true; window.refusing = true;"
                "window.__TAURI__.core = { ...real, invoke: async (asked, ...rest) => {"
                " if (asked === 'context_shown' && window.refusing) throw 'REFUS';"
                " const answer = await real.invoke(asked, ...rest);"
                " return asked === 'makings' && window.making ? { ...answer, minutes: { name, model: 'm', provider: 'p' } } : answer; } };"
                "window.restore = () => { window.__TAURI__.core = real; };", "2026-10-20_10-00")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('context').dataset.making === 'true'"), 8)
            focused = browser.execute_script("document.getElementById('play')?.focus(); return document.activeElement.id || document.activeElement.tagName")
            browser.execute_script("window.making = false")
            said = wait_for(browser, lambda b: text(b, "context-said") == not_read + "REFUS" and shown(b, "context-said"), 8)
            check(f"a context not read back after a making: said ({language})", said, text(browser, "context-said"))
            # Said in « Détails », a status, the focus left where it was (D67).
            where = browser.execute_script("const s = document.getElementById('context-said');"
                                           " return [!!s.closest('#meeting-details'), s.getAttribute('role'), document.activeElement.id || document.activeElement.tagName]")
            check(f"said in « Détails », a status, the focus where it was ({language})",
                  where == [True, "status", focused], (where, focused))
            check("its text stays as it was", browser.execute_script("return document.getElementById('context-text').value") == "Budget 2026")
            # Read back after the next making: the sentence goes.
            def a_making(refusing: bool) -> None:
                browser.execute_script("window.refusing = arguments[0]; window.making = true", refusing)
                wait_for(browser, lambda b: b.execute_script("return document.getElementById('context').dataset.making === 'true'"), 8)
                browser.execute_script("window.making = false")
                wait_for(browser, lambda b: b.execute_script("return document.getElementById('context').dataset.making === 'false'"), 8)
            a_making(False)
            check("read back at the next making: the sentence goes", wait_for(browser, lambda b: not shown(b, "context-said"), 5), text(browser, "context-said"))
            a_making(True)
            wait_for(browser, lambda b: shown(b, "context-said"), 5)
            # Written since: it is no longer the last word, with no redraw to wipe it.
            browser.execute_script("window.__card = document.getElementById('context')")
            context_opened(browser).send_keys(" X")
            gone_said = wait_for(browser, lambda b: not shown(b, "context-said") and context_file.read_text() == "Budget 2026 X", 5)
            check("written after it could not be read: the sentence goes, on the same page", gone_said and browser.execute_script("return window.__card === document.getElementById('context')"), text(browser, "context-said"))
            browser.execute_script("window.restore()")
            browser.execute_script(refuse, "opened")
            browser.execute_script("location.hash = '#/meeting/2026-10-20_10-00'")
            # The sentence is said first, the list drawn after: what is judged is waited for whole, here and below (#1998).
            said = wait_for(browser, lambda b: shown(b, "pane-said") and text(b, "pane-said") == not_opened + "REFUS" and not shown(b, "meeting"), 5)
            check(f"a meeting that cannot be opened: said in the pane, back at the list ({language})",
                  said and browser.execute_script("return location.hash") == "#/" and not shown(browser, "meeting"), text(browser, "pane-said"))
            browser.execute_script("window.restore(); location.hash = '#/settings/listening'")
            check("another address: the sentence goes", wait_for(browser, lambda b: not shown(b, "pane-said"), 5))
            # The real command, on a meeting gone: the shell's own sentence, not the stand-in's.
            browser.execute_script("location.hash = '#/meeting/gone'")
            said = wait_for(browser, lambda b: shown(b, "pane-said") and text(b, "pane-said").startswith(not_opened), 5)
            check(f"a meeting gone: said, with what the shell tells of it ({language})", said and gone in text(browser, "pane-said"), text(browser, "pane-said"))
            check("said at the list: never to go back to it", not any(word in text(browser, "pane-said") for word in ("revenez", "go back")), text(browser, "pane-said"))
            # A folder there that holds no session: the same sentence.
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: not shown(b, "pane-said"), 5)
            (meetings / "not-a-session").mkdir(exist_ok=True)
            (meetings / "not-a-session" / "session.json").write_text('{"contract":"another/v1"}')
            browser.execute_script("location.hash = '#/meeting/not-a-session'")
            said = wait_for(browser, lambda b: shown(b, "pane-said") and text(b, "pane-said").startswith(not_opened), 5)
            check(f"a folder that is no session: said, never to go back to the list ({language})",
                  said and gone in text(browser, "pane-said") and not any(word in text(browser, "pane-said") for word in ("revenez", "go back")), text(browser, "pane-said"))
            (meetings / "not-a-session" / "session.json").unlink()
            (meetings / "not-a-session").rmdir()
            # At the smallest size the pane is hidden on the list: the sentence is seen all the same, above it.
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: not shown(b, "pane-said"), 5)
            browser.set_window_size(420, 400)
            wait_for(browser, lambda b: b.execute_script("return innerWidth") < 840, 5)
            browser.execute_script(refuse, "opened")
            browser.execute_script("location.hash = '#/meeting/2026-10-20_10-00'")
            place = "const r = document.getElementById('pane-said').getBoundingClientRect(), l = document.querySelector('#groups .session').getBoundingClientRect(); return [r.width > innerWidth * 0.8, r.top >= 0, r.bottom <= innerHeight, r.bottom <= l.top, location.hash, getComputedStyle(document.querySelector('.pane > .back')).display]"
            seen = wait_for(browser, lambda b: text(b, "pane-said") == not_opened + "REFUS" and b.execute_script(place) == [True, True, True, True, "#/", "none"], 5)
            check(f"at 420 × 400, back at the list: the sentence is seen, above the list, no way back offered ({language})",
                  seen and browser.execute_script(place) == [True, True, True, True, "#/", "none"], browser.execute_script(place))
            browser.execute_script("window.restore(); location.hash = '#/settings/listening'")
            check("at 420 × 400, the next address: the sentence goes", wait_for(browser, lambda b: not shown(b, "pane-said"), 5))
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: b.execute_script("return innerWidth") >= 840, 5)
            # Refused late, the user gone to another address meanwhile: that address stays, nothing said.
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: not shown(b, "pane-said") and b.find_elements(By.ID, "model"), 5)
            browser.execute_script("const real = window.__TAURI__.core; window.late = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'opened' ? new Promise((_, no) => setTimeout(() => { window.late += 1; no('REFUS'); }, 300)) : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; }; location.hash = '#/meeting/2026-10-20_10-00'; setTimeout(() => { location.hash = '#/settings'; }, 50);")
            wait_for(browser, lambda b: b.execute_script("return window.late") >= 1, 5)
            time.sleep(0.2)
            check(f"refused late, another address since: it stays, nothing said ({language})",
                  browser.execute_script("return location.hash") == "#/settings" and not shown(browser, "pane-said"), browser.execute_script("return location.hash"))
            browser.execute_script("window.restore()")
        with Window(recorded, language, 'after = "nothing"\nreminder = false\n', small=True) as browser:
            browser.execute_script(refuse, "context_shown")
            time.sleep(1.1)
            press(browser, "small-record")
            said = wait_for(browser, lambda b: shown(b, "small-said") and text(b, "small-said") == not_read + "REFUS", 10)
            check(f"a recording's context not read: said under the switch, Arrêter stays ({language})", said, text(browser, "small-said"))
            browser.execute_script("window.restore()")
            time.sleep(0.6)
            press(browser, "small-stop")
            wait_for(browser, lambda b: shown(b, "small-record"), 10)
            # Another meeting's context, read: the sentence of the last one goes.
            time.sleep(2)
            press(browser, "small-record")
            cleared = wait_for(browser, lambda b: shown(b, "small-stop") and not shown(b, "small-said"), 10)
            check(f"the next recording's context read: the sentence goes ({language})", cleared, text(browser, "small-said"))
            time.sleep(0.6)
            press(browser, "small-stop")
            wait_for(browser, lambda b: shown(b, "small-record"), 10)
    empty = WORK / "silence-none"
    empty.mkdir()
    with Window(empty, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(420, 400)
        said = wait_for(browser, lambda b: shown(b, "none"), 10)
        # No meeting at all: the sentence alone comes first, the header and Démarrer still in sight.
        browser.execute_script("location.hash = '#/meeting/gone'")
        place = "const y = (id) => document.getElementById(id).getBoundingClientRect(); return [y('pane-said').top >= 0, y('pane-said').bottom <= y('record').top, y('record').bottom <= innerHeight, y('record').bottom <= y('empty-record').top]"
        seen = wait_for(browser, lambda b: shown(b, "pane-said") and text(b, "pane-said").startswith("Impossible d’ouvrir cette réunion")
                        and b.execute_script(place) == [True, True, True, True], 5)
        check("no meeting, at 420 × 400: the sentence, then the header and Démarrer in sight, what to do under them",
              seen and browser.execute_script(place) == [True, True, True, True], browser.execute_script(place))
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: not shown(b, "pane-said"), 5)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: shown(b, "none"), 5)
        check("no meeting: what to do first, never only a path", said and text(browser, "none-do").startswith("Pour commencer, cliquez sur Enregistrer") and shown(browser, "empty-record"))
        check("no meeting: the pane says the meetings stay on this computer, no folder (D150, v5's p-empty)",
              text(browser, "empty-folder") == "Vos réunions restent sur cet ordinateur.", text(browser, "empty-folder"))
        browser.execute_script("document.getElementById('empty').scrollIntoView()")
        for theme in ("light", "dark"):
            shot_themed(browser, f"d67-none-{theme}", theme)
