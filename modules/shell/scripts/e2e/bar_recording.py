"""The window's e2e: bar_recording (moved from e2e_window.py, D234)."""
from __future__ import annotations
import time
from selenium.common.exceptions import NoSuchWindowException
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, shot
from e2e.page import BAR_H, BAR_W, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, wait_for


def bar_at_rest_then_recording(now) -> None:
    """The recording bar: at rest, recording in it, back to rest."""
    taping = WORK / "taping"
    taping.mkdir()
    with (window := Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True)) as browser:
        small = browser.current_window_handle
        start = browser.find_element(By.ID, "small-record")
        check("opened from the menu the first time, the bar, at rest, alone", start.get_attribute("aria-label") == "Démarrer un enregistrement" and browser.window_handles == [small], (start.get_attribute("aria-label"), browser.window_handles))
        check("the recording's gesture has the focus", browser.execute_script("return document.activeElement.id") == "small-record")
        # The bar as the decider's boards draw it (D90): one row, its buttons icons alone, 32 px, each
        # named by its words — its tooltip too, the shortcut beside ● when the desktop granted one.
        row = ("const shown = (q) => [...document.querySelectorAll(q)].filter(b => b.getClientRects().length);"
               "return {size: [" + BAR_W + ", " + BAR_H + "], row: document.querySelector('#small .bar-row').getBoundingClientRect().height,"
               " mark: shown('#small .handle svg.mark').length, buttons: shown('#small .bar-row button').map(b => [b.id, b.getBoundingClientRect().height, b.getBoundingClientRect().width, b.textContent.trim(), b.getAttribute('aria-label'), b.title]),"
               " gone: shown('#small .last, #small-keys, #small .none').length, scroll: [document.scrollingElement.scrollHeight, document.scrollingElement.clientHeight]}")
        rest = wait_for(browser, lambda b: b.execute_script(row)["size"] == [440, 48], 5)
        got = browser.execute_script(row)
        check("at rest the bar is 440 × 48: one row, the mark as its handle, nothing to scroll", rest and got["row"] == 48 and got["mark"] == 1 and got["scroll"][0] <= got["scroll"][1], got)
        check("●, « Plus d’options », the whole window and « Masquer la barre », each 32 px, an icon alone named by its words, its tooltip the same",
              [b[0] for b in got["buttons"]] == ["small-record", "small-more", "small-full", "small-hide"] and all(b[1] == b[2] == 32 and b[3] == "" and b[4] and b[5].startswith(b[4]) for b in got["buttons"])
              and got["buttons"][2][4] == "Ouvrir la fenêtre complète", got["buttons"])
        keys = browser.execute_script("return window.__TAURI__.core.invoke('header')")["shortcut"]
        check("●'s tooltip: « Démarrer un enregistrement », the shortcut beside when granted", got["buttons"][0][5] == (f"Démarrer un enregistrement ({keys})" if keys else "Démarrer un enregistrement"), [got["buttons"][0][5], keys])
        check("the last meeting and the shortcut's line are no longer in it (D90)", got["gone"] == 0, got)
        reached = []
        for _ in range(5):
            browser.switch_to.active_element.send_keys(Keys.TAB)
            reached.append(browser.execute_script("return document.activeElement.id"))
        check("Tab reaches each of its controls — the context's field too (D91) —, then comes back round",
              reached == ["small-more", "small-full", "small-hide", "small-next-context", "small-record"], reached)
        shot(browser, "6-small-rest")
        start.click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop"))
        time.sleep(1.5)
        check("Démarrer un enregistrement records in the same window", browser.window_handles == [small], browser.window_handles)
        live = (TOKEN_COLOUR + "const s = document.getElementById('small-stop'); const d = document.querySelector('#small .handle .dot'); const t = document.querySelector('#small .bar-row .time');"
                "return {stop: [s.getBoundingClientRect().height, s.getBoundingClientRect().width, s.textContent.trim(), s.getAttribute('aria-label'), s.closest('.bar-row') !== null],"
                " dot: [getComputedStyle(d).fill === token('--color-record'), d.getAttribute('r')], time: [t.getClientRects().length, getComputedStyle(t).fontVariantNumeric], record: document.getElementById('small-record').getClientRects().length,"
                " scroll: [document.scrollingElement.scrollHeight, document.scrollingElement.clientHeight], width: " + BAR_W + "}")
        got = browser.execute_script(live)
        check("recording: ■ in the row, 32 px, an icon named « Arrêter l’enregistrement »; ● gone", got["stop"] == [32, 32, "", "Arrêter l’enregistrement", True] and got["record"] == 0, got)
        check("the handle's dot red — the recording's red, « Arrêter » in the accent (D230) — and larger; the time in the row, in tabular figures", got["dot"] == [True, "2.2"] and got["time"] == [1, "tabular-nums"], got)
        check("as at rest, 440 × 48: the row alone, its meters in it (D90)", wait_for(browser, lambda b: b.execute_script("return [" + BAR_W + ", " + BAR_H + "]") == [440, 48], 3), browser.execute_script("return [" + BAR_W + ", " + BAR_H + "]"))
        shot(browser, "6-small")
        fits = browser.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight];")
        check("it holds in its window, nothing to scroll", fits[0] <= fits[1], fits)
        trace = lambda b, id: b.execute_script("return [...document.getElementById(arguments[0]).children].map((i) => parseFloat(i.style.height))", id)
        moving = {tuple(trace(browser, "level-me")) for _ in range(6) if time.sleep(0.15) is None}
        clock = browser.find_element(By.CSS_SELECTOR, "#small .time").text
        check("it shows the time recorded and the levels, moving as sound comes", clock.startswith("00:00:0") and clock != "00:00:00" and len(moving) > 1, (clock, moving))
        check("the meeting's level too", trace(browser, "level-others")[-1] == 50, trace(browser, "level-others"))
        # « B · Trace » (#1179): a bar a reading, the newest at the right, the ones before moved left — never redrawn otherwise.
        before = trace(browser, "level-me")
        wait_for(browser, lambda b: trace(b, "level-me") != before, 2)
        after = trace(browser, "level-me")
        check("the trace moves left a bar a reading, the newest at the right (#1179)",
              len(after) == len(before) == 40 and any(after[:-k] == before[k:] for k in (1, 2, 3)), [before, after])
        # Each side's colour: here in the accent (board 5), the meeting in the others' voice colour, as every mark of theirs (D228, criterion 3).
        colours = browser.execute_script(
            TOKEN_COLOUR + "return [getComputedStyle(document.querySelector('#level-me > i')).backgroundColor === token('--accent'), getComputedStyle(document.querySelector('#level-others > i')).backgroundColor === token('--color-voice-others')]")
        check("your level in the accent (board 5), the meeting's in the others' voice colour (D228, criterion 3)", colours == [True, True], colours)
        # What each side is recorded from, named under its level, and followed (D33).
        # Read from the page: WebKitWebDriver leaves this line out of an element's text, though drawn (shot 6-small-devices).
        named = lambda b: tuple(b.execute_script("return ['device-me', 'device-others'].map(id => document.getElementById(id).textContent)"))
        check("it names the microphone and the output recorded", named(browser) == ("Mic", "Speaker"), named(browser))
        (taping / "move").touch()
        moved = wait_for(browser, lambda b: named(b) == ("AirPods Pro", "Speaker"), 1.5)
        (taping / "lose").touch()
        lost = wait_for(browser, lambda b: named(b) == ("AirPods Pro", ""), 1.5)
        check("a device changed is named within a second; a side with none names none", moved and lost, named(browser))
        shot(browser, "6-small-devices")
        check("nothing follows the stop here: the small window does not say the transcript writes itself", not browser.find_element(By.ID, "small-note").is_displayed())
        browser.find_element(By.ID, "small-stop").click()
        rest = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 5)
        stopped = '"stopped"' in (taping / "2026-10-18_12-00" / "session.json").read_text()
        check("■ stops the recording, and the bar comes back to rest — it does not close", rest and stopped and browser.window_handles == [small], browser.window_handles)
        back = wait_for(browser, lambda b: b.execute_script(row)["size"] == [440, 48], 5)
        check("at rest again, 440 × 48, the handle's dot back", back and browser.execute_script("return document.querySelector('#small .handle .dot').getAttribute('r')") == "1.6", browser.execute_script(row))
        shot(browser, "6-small-after")
        try:
            browser.find_element(By.ID, "small-full").click()
        except NoSuchWindowException:
            pass  # the small window goes with the click, sometimes before the driver has answered it
        full = wait_for(browser, lambda b: len(b.window_handles) == 1 and b.window_handles != [small], 5)
        check("Ouvrir la fenêtre complète replaces the small one: one window", full, browser.window_handles)
        browser.switch_to.window(browser.window_handles[0])
        wait_for(browser, lambda b: b.execute_script("return (document.getElementById('settings-link').getAttribute('aria-label') || '') !== ''"))
        check("the full window left is the one kept in the settings", 'window = "full"' in window.file.read_text(), window.file.read_text())
        back = browser.find_element(By.ID, "small-link")
        check("at rest too, the full window offers the small one", back.is_displayed() and back.get_attribute("aria-label") == "Barre d’enregistrement", back.get_attribute("aria-label"))
        main = browser.current_window_handle
        back.click()
        smaller = wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
        browser.switch_to.window([h for h in browser.window_handles if h != main][0])
        shown = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record"), 5)
        browser.switch_to.window(main)
        hidden = browser.execute_script("return document.visibilityState")
        check("Petite fenêtre replaces the full one, hidden behind it", smaller and shown and hidden == "hidden", (browser.window_handles, hidden))
        check("the small window left is the one kept in the settings", 'window = "small"' in window.file.read_text(), window.file.read_text())
    taping_en = WORK / "taping-en"
    taping_en.mkdir()
    with Window(taping_en, "en_GB.UTF-8", "reminder = false\n") as browser:
        main = browser.current_window_handle
        browser.find_element(By.ID, "record").click()
        wait_for(browser, lambda b: b.find_element(By.ID, "record").get_attribute("class").find("live") >= 0, 5)
        check("a recording started from the full window opens no other window", browser.window_handles == [main], browser.window_handles)
        browser.find_element(By.ID, "small-link").click()
        wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
        browser.switch_to.window([h for h in browser.window_handles if h != main][0])
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop"))
        time.sleep(1)
        fits = browser.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight];")
        said = browser.execute_script("return document.querySelector('#small .meter .track').getAttribute('aria-label')")
        check("in English too, it holds in its window", said == "Your microphone" and fits[0] <= fits[1], (said, fits))
        starts = browser.execute_script("return [...document.querySelectorAll('#small .track')].map(t => t.getBoundingClientRect().left)")
        check("the two meters start at the same place", len(starts) == 2 and starts[0] == starts[1], starts)
        press(browser, "small-more")
        note = browser.find_element(By.ID, "small-note")
        check("the transcript follows the stop: the bar's options say so", wait_for(browser, lambda b: note.is_displayed(), 3) and "transcript" in note.text, note.text)
        browser.find_element(By.ID, "small-stop").click()
        rest = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 5)
        check("opened from the full window during a recording, it too comes back to rest, in English", rest and browser.find_element(By.ID, "small-record").get_attribute("aria-label") == "Start recording")
        # Its transcript follows the stop: the bar at rest is its row of 48 and D92's one line alone under it, saying
        # that meeting (#939), as context_before_start reads it.
        rest_alone = ("const lines = [...document.querySelectorAll('#small .bar-lines > *')].filter(e => e.id !== 'small-last' && e.getClientRects().length);"
                      " const p = document.getElementById('small'), l = document.getElementById('small-last');"
                      " return " + BAR_W + " === 440 && lines.length === 0 && Math.round(document.querySelector('#small .bar-row').getBoundingClientRect().height) === 48"
                      " && Math.abs(" + BAR_H + " - Math.ceil(p.getBoundingClientRect().height)) <= 1 && (l.hidden || l.getBoundingClientRect().height <= 20)")
        back = wait_for(browser, lambda b: b.execute_script(rest_alone), 5)
        check("at rest, in English, 440 wide again: its row of 48, and D92's one line alone under it (#939)", back,
              browser.execute_script("return [" + BAR_W + ", " + BAR_H + ", document.getElementById('small-last')?.textContent]"))
