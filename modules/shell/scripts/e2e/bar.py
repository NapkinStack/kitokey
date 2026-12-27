"""The window's e2e: bar (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import re
import subprocess
import time
from pathlib import Path
from selenium.common.exceptions import NoSuchWindowException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, axe_violations, check_buttons_whole, contrast, rings_off, shot, shot_themed, themed
from e2e.page import BAR_H, BAR_W, TOAST_WATCH, press, said_in_place, toast_now
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, stop_from_small, tray_click, tray_entries, tray_labels, wait_for


def tray_colour() -> str:
    """The tray's icon of the Kitokey under test as the desktop draws it: "blue" at rest, "red" while
    recording (D89), from the image the item names — the toolkit writes it to a file and gives its
    folder and name (IconThemePath, IconName); "" when none is read."""
    bus, path, _ = tray_entries()
    if not bus:
        return ""
    def prop(name: str) -> str:
        said = subprocess.run(["busctl", "--user", "get-property", bus, path, "org.kde.StatusNotifierItem", name],
                              capture_output=True, text=True).stdout.split(" ", 1)
        return said[1].strip().strip('"') if len(said) == 2 else ""
    folder, name = prop("IconThemePath"), prop("IconName")
    found = [f for f in (Path(name), Path(folder) / f"{name}.png", Path(folder) / name) if name and f.is_file()]
    if not found:
        return ""
    mean = subprocess.run(["magick", str(found[0]), "-background", "white", "-alpha", "remove", "-resize", "1x1!",
                           "-format", "%[fx:int(255*r)] %[fx:int(255*g)] %[fx:int(255*b)]", "info:"],
                          capture_output=True, text=True).stdout.split()
    if len(mean) != 3:
        return ""
    r, g, b = (int(v) for v in mean)
    return "red" if r > b + 40 else "blue" if b > r + 40 else f"{r},{g},{b}"


def announced(now: dt.datetime) -> None:
    """AM. The reminder said in the bar, the announcement one click away (D50, D90); on the meeting's page too (#780)."""
    print("AM. the reminder in a line under the bar's row for fifteen seconds, its announcement copied; then the row alone; the reminder off, neither (D50, D90)")
    line = "const a = document.getElementById('small-announce'); return [!!a && a.getClientRects().length > 0, a && a.textContent]"
    place = "return document.getElementById('small-stop').getBoundingClientRect().top"
    for theme in ("light", "dark"):
        taping = WORK / f"announcing-{theme}"
        taping.mkdir()
        window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\n', small=True)
        # The dark theme asked of GTK; the other, the desktop's own.
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        with window as browser:
            # The tray's icon at rest, then while recording (D89): the tile blue, then red.
            rest = wait_for(browser, lambda b: tray_colour() == "blue", 10)
            check("the tray's icon at rest: the mark on its blue tile", rest, tray_colour())
            browser.find_element(By.ID, "small-record").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.execute_script(line)[0], 10)
            check("recording, the tray's icon turns red", wait_for(browser, lambda b: tray_colour() == "red", 5), tray_colour())
            shown = browser.execute_script(line)
            check("recording, the reminder says it", shown[0] and "Prévenez les participants que cette réunion est enregistrée." in shown[1], shown)
            order = browser.execute_script("const a = document.getElementById('small-announce'); return [a.parentElement.className, a.parentElement.previousElementSibling.className]")
            check("in the line under the bar's row, its timer and its levels", order == ["bar-lines", "bar-row"], order)
            # The bar grows to hold it: nothing to scroll.
            held = wait_for(browser, lambda b: b.execute_script("const e = document.scrollingElement; return e.scrollHeight <= e.clientHeight"), 3)
            check("nothing to scroll with it", held, browser.execute_script("const e = document.scrollingElement; return [e.scrollHeight, e.clientHeight]"))
            shot(browser, f"d50-announce-{theme}")
            browser.execute_script("window.copied_for_test = null; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {writeText: async (t) => { window.copied_for_test = t; }}})")
            browser.execute_script(TOAST_WATCH)
            browser.find_element(By.ID, "small-announce-copy").click()
            copied = wait_for(browser, lambda b: toast_now(b) == ["status", "Copié", True, True], 3)
            if copied:
                shot(browser, f"d120-toast-bar-{theme}", "#toast")
            text = browser.execute_script("return window.copied_for_test")
            room = browser.execute_script(
                "const h = document.getElementById('toast'), e = document.scrollingElement; if (!h) return [e.scrollHeight <= e.clientHeight, null];"
                " const t = h.getBoundingClientRect();"
                " const over = [...document.querySelectorAll('button, [role=button], a[href]')].filter((c) => !h.contains(c) && c.getClientRects().length)"
                ".filter((c) => { const r = c.getBoundingClientRect(); return r.left < t.right && t.left < r.right && r.top < t.bottom && t.top < r.bottom; }).map((c) => c.id);"
                " return [e.scrollHeight <= e.clientHeight, over]")
            check("in the bar, « Copié » said by its toast inside the window, over none of its buttons, nothing to scroll, nothing in place (D120)",
                  copied and room == [True, []] and said_in_place(browser, "Copié") == [], (toast_now(browser), room, said_in_place(browser, "Copié")))
            check("Copier l’annonce: the sentence on the clipboard", copied and text == "J’enregistre cette réunion pour en faire le compte rendu. Dites-le-moi si vous préférez que je ne le fasse pas.", text)
            before = browser.execute_script(place)
            gone = wait_for(browser, lambda b: not b.execute_script(line)[0], 20)
            check("after fifteen seconds it is gone", gone, browser.execute_script(line))
            check("gone, the bar is its row alone again: 440 × 48", wait_for(browser, lambda b: b.execute_script("return [" + BAR_W + ", " + BAR_H + "]") == [440, 48], 3), browser.execute_script("return [" + BAR_W + ", " + BAR_H + "]"))
            check("Arrêter has not moved", browser.execute_script(place) == before, [before, browser.execute_script(place)])
            stop_from_small(browser)
            check("stopped, the tray's icon is blue again", wait_for(None, lambda b: tray_colour() == "blue", 20), tray_colour())
    speaking = WORK / "announcing-en"
    speaking.mkdir()
    with Window(speaking, "fr_FR.UTF-8", 'after = "nothing"\nmeeting_language = "en"\n', small=True) as browser:
        browser.find_element(By.ID, "small-record").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.execute_script(line)[0], 10)
        # By script: a slow machine may be past the fifteen seconds, and what is judged here is the sentence.
        browser.execute_script("window.copied_for_test = null; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {writeText: async (t) => { window.copied_for_test = t; }}})")
        browser.execute_script("document.getElementById('small-announce-copy').click()")
        wait_for(browser, lambda b: b.execute_script("return window.copied_for_test"), 3)
        text = browser.execute_script("return window.copied_for_test")
        check("a meeting said in English: the announcement in English, the window in French", text == "I’m recording this meeting to write a summary. Let me know if you’d rather I didn’t.", text)
        # Its own language file comes before the settings', as a meeting's own word does.
        folder = next(p for p in speaking.iterdir() if (p / "session.json").exists())
        (folder / "language").write_text("fr\n")
        browser.execute_script("window.copied_for_test = null")
        time.sleep(0.5)
        browser.execute_script("document.getElementById('small-announce-copy').click()")
        wait_for(browser, lambda b: b.execute_script("return window.copied_for_test"), 3)
        text = browser.execute_script("return window.copied_for_test")
        check("the meeting's own language comes first", text.startswith("J’enregistre"), text)
        # Refused: said of the announcement, in place, nothing moved.
        before = browser.execute_script(place)
        browser.execute_script("Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {writeText: () => Promise.reject(new Error('refused'))}})")
        browser.execute_script("document.getElementById('small-announce-copy').click()")
        refused = wait_for(browser, lambda b: b.find_element(By.ID, "small-announce-copied").text == "Non copiée.", 3)
        check("a clipboard refused: said of the announcement, Arrêter where it was", refused and browser.execute_script(place) == before, browser.find_element(By.ID, "small-announce-copied").text)
        # Said a moment, then gone: the line does not keep it (sam's mutant on #1329).
        cleared = wait_for(browser, lambda b: b.find_element(By.ID, "small-announce-copied").text == "", 4)
        check("the refusal said, then gone", refused and cleared, browser.find_element(By.ID, "small-announce-copied").text)
        stop_from_small(browser)
    quiet = WORK / "announcing-off"
    quiet.mkdir()
    with Window(quiet, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True) as browser:
        browser.find_element(By.ID, "small-record").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop"), 10)
        time.sleep(1.5)
        check("the reminder off: neither the line nor the button shows", not browser.execute_script(line)[0], browser.execute_script(line))
        stop_from_small(browser)
    announced_on_page()


def announced_on_page() -> None:
    """#780: started from the window, the page of the meeting being recorded says the reminder too."""
    line = ("const a = document.getElementById('page-announce'); return a && a.checkVisibility({visibilityProperty: true})"
            " ? [a.textContent, !!a.closest('.live-now')] : null")
    # What stands under the line, and the page's length: nothing moves when it goes.
    place = "return [document.querySelector('#meeting .columns').getBoundingClientRect().top + scrollY, document.scrollingElement.scrollHeight]"
    for name, reminder in (("on", ""), ("off", "reminder = false\n")):
        taping = WORK / f"announcing-page-{name}"
        taping.mkdir()
        with Window(taping, "fr_FR.UTF-8", 'after = "nothing"\n' + reminder) as browser:
            wait_for(browser, lambda b: b.find_elements(By.ID, "record"), 10)
            press(browser, "record")
            wait_for(browser, lambda b: any((p / "session.json").exists() for p in taping.iterdir()), 10)
            folder = next(p for p in taping.iterdir() if (p / "session.json").exists())
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{folder.name}")
            running = lambda b: b.execute_script("return document.getElementById('page-time')?.textContent ?? '00:00:00'") != "00:00:00"
            wait_for(browser, running, 10)
            if reminder:
                check("started from the window, the reminder off: the page neither says it nor offers the announcement (#780)",
                      running(browser) and browser.execute_script(line) is None, browser.execute_script(line))
            else:
                shown = wait_for(browser, lambda b: b.execute_script(line), 5) and browser.execute_script(line)
                check("started from the window, the meeting's page says the reminder under its time and its levels, « Copier l’annonce » beside (#780)",
                      shown == ["Prévenez les participants que cette réunion est enregistrée.Copier l’annonce", True], shown)
                browser.execute_script("window.copied_for_test = null; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {writeText: async (t) => { window.copied_for_test = t; }}})")
                # From the keyboard, the line kept as long as the focus is on its button.
                ActionChains(browser).send_keys(Keys.TAB).perform()
                browser.execute_script("document.getElementById('page-announce-copy').focus()")
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                wait_for(browser, lambda b: b.execute_script("return window.copied_for_test"), 3)
                text = browser.execute_script("return window.copied_for_test")
                check("its announcement copied from the keyboard (#780)", (text or "").startswith("J’enregistre cette réunion"), text)
                # Read while the focus holds the line: a slow machine may be past the fifteen seconds.
                for theme in ("light", "dark"):
                    with themed(browser, theme):
                        violations = axe_violations(browser)
                        shows = browser.execute_script(line) is not None
                        check(f"axe, {theme}: the page of a meeting being recorded, its reminder shown, WCAG 2.2 A and AA, no violation (#780)",
                              shows and violations == [], [shows, violations])
                        shot(browser, f"i780-page-announce-{theme}")
                before = browser.execute_script(place)
                late = lambda b: b.execute_script("return document.getElementById('page-time')?.textContent ?? ''") >= "00:00:17"
                wait_for(browser, late, 25)
                held = [browser.execute_script(line) is not None, browser.execute_script("return document.activeElement.id")]
                check("past fifteen seconds, never gone under the keyboard's focus (#780, WCAG 2.4.3)", late(browser) and held == [True, "page-announce-copy"], held)
                # The window come back to, as from the call where the announcement was pasted: its page is drawn again.
                browser.execute_script("document.getElementById('page-announce').dataset.before = ''; window.dispatchEvent(new Event('focus'))")
                anew = wait_for(browser, lambda b: b.execute_script("const a = document.getElementById('page-announce'); return !!a && !('before' in a.dataset)"), 5)
                time.sleep(0.5)  # Five readings of the recording: what they paint holds too.
                held = [browser.execute_script(line) is not None, browser.execute_script("return document.activeElement.id")]
                check("the page drawn again past fifteen seconds, the line and the focus on its button are kept (#780, WCAG 2.4.3)",
                      bool(anew) and held == [True, "page-announce-copy"], [anew, held])
                browser.execute_script("document.activeElement.blur()")
                gone = wait_for(browser, lambda b: b.execute_script(line) is None, 3)
                check("the focus elsewhere, it is gone, and nothing under it moved (#780)", gone and browser.execute_script(place) == before,
                      [browser.execute_script(line), before, browser.execute_script(place)])
                # A control right after the gone line, which the next drawing does not have: the focus goes to one before it.
                browser.execute_script("const b = document.createElement('button'); b.id = 'not-drawn-again';"
                                       " document.getElementById('page-announce').after(b); b.focus(); window.dispatchEvent(new Event('focus'))")
                anew = wait_for(browser, lambda b: b.execute_script("return !document.getElementById('not-drawn-again')"), 5)
                time.sleep(0.5)
                taken = browser.execute_script("const a = document.activeElement; return [a.id || a.tagName, a !== document.body && a.checkVisibility({visibilityProperty: true})]")
                check("a control gone with a drawing beside the gone line: the focus goes to one that shows, never to the line's hidden button (#780)",
                      bool(anew) and taken[1], [anew, taken])
            press(browser, "record")
            wait_for(browser, lambda b: "stopped" in (folder / "session.json").read_text(), 10)


def bar_window(now: dt.datetime) -> None:
    """AY. The bar as a window (D90, board 8): no title bar, « Masquer la barre »; hidden during a
    recording, it never comes back by itself — the tray's « Afficher la barre d’enregistrement » brings it back."""
    print("AY. the bar without a title bar; hidden while recording, it stays hidden whatever happens, the tray stops and brings it back (D90)")
    taping = WORK / "bar-hidden"
    taping.mkdir()
    hidden = "return document.visibilityState"
    with Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True) as browser:
        wait_for(browser, lambda b: b.find_element(By.ID, "small-hide").is_displayed(), 8)
        got = browser.execute_script("const h = document.getElementById('small-hide'); return [h.getAttribute('aria-label'), h.title, h.getBoundingClientRect().height, h.textContent.trim(), outerHeight - innerHeight]")
        check("« Masquer la barre »: an icon of 32 px, named by its words; no title bar over the row", got[:4] == ["Masquer la barre", "Masquer la barre", 32, ""] and got[4] == 0, got)
        check("shown, the tray offers no « Afficher la barre d’enregistrement »", "Afficher la barre d’enregistrement" not in tray_labels(), tray_labels())
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed() and tray_colour() == "red", 10)
        press(browser, "small-hide")
        gone = wait_for(browser, lambda b: b.execute_script(hidden) == "hidden", 5)
        check("hidden during a recording: the bar goes, the recording goes on, the tray's icon red", gone and tray_colour() == "red", browser.execute_script(hidden))
        # After the recording's entry, as board 8 sets it.
        check("the tray offers « Afficher la barre d’enregistrement », after « Arrêter l’enregistrement »",
              wait_for(None, lambda b: tray_labels()[1:3] == ["Arrêter l’enregistrement", "Afficher la barre d’enregistrement"], 5), tray_labels())
        # Whatever happens but a gesture: a device changes, the microphone goes and comes back.
        (taping / "move").touch()
        (taping / "mic-gone").touch()
        time.sleep(1)
        (taping / "mic-back").write_text("Mic")
        time.sleep(2)
        check("a device changed, the microphone gone and back: the bar stays hidden", browser.execute_script(hidden) == "hidden", browser.execute_script(hidden))
        # The tray's stop, the gesture the shortcut shares (toggle_recording): stopped, the bar still hidden.
        tray_click("Arrêter l’enregistrement")
        stopped = wait_for(None, lambda b: tray_colour() == "blue", 15)
        time.sleep(1)
        check("stopped from the tray, as the shortcut stops: the bar does not come back by itself", stopped and browser.execute_script(hidden) == "hidden", browser.execute_script(hidden))
        tray_click("Afficher la barre d’enregistrement")
        back = wait_for(browser, lambda b: b.execute_script(hidden) == "visible", 5)
        check("« Afficher la barre d’enregistrement » brings it back, at rest, and leaves the menu", back and browser.find_element(By.ID, "small-record").is_displayed()
              and wait_for(None, lambda b: "Afficher la barre d’enregistrement" not in tray_labels(), 5), tray_labels())
        # At rest too: hidden, « Ouvrir Kitokey » opens the window left, the bar.
        press(browser, "small-hide")
        wait_for(browser, lambda b: b.execute_script(hidden) == "hidden", 5)
        tray_click("Ouvrir Kitokey")
        check("hidden at rest, « Ouvrir Kitokey » shows it again", wait_for(browser, lambda b: b.execute_script(hidden) == "visible", 5), browser.execute_script(hidden))
        # Hidden, then closed by another path — the full window opened on a page, as a notification
        # does —: the tray offers no bar that is gone.
        press(browser, "small-hide")
        wait_for(browser, lambda b: b.execute_script(hidden) == "hidden", 5)
        wait_for(None, lambda b: "Afficher la barre d’enregistrement" in tray_labels(), 5)
        browser.execute_script("window.__TAURI__.core.invoke('full_window', {page: '#/settings'})")
        check("hidden, then closed for the full window on a page: « Afficher la barre d’enregistrement » leaves the menu",
              wait_for(None, lambda b: "Afficher la barre d’enregistrement" not in tray_labels(), 5), tray_labels())


def recording_found(now: dt.datetime) -> None:
    """BI. A recording left running by a Kitokey ended before this one, found at the start (#773): the bar
    shows it with ■ and its time from the session's own start, and its ■ stops it by a signal."""
    print("BI. a recording left running by an ended Kitokey: the bar shows ■ and its time from its real start, and stops it (#773)")
    taping = WORK / "recording-found"
    taping.mkdir()
    folder = taping / "2026-11-13_09-00"
    folder.mkdir()
    started = dt.datetime.now().astimezone() - dt.timedelta(seconds=90)
    stamp = started.isoformat(timespec="seconds")
    (folder / "session.json").write_text(json.dumps({"contract": "session-audio/v3", "started": stamp, "tracks": {}}))
    # The recorder as the real one is once its shell is gone: no input, no one reading it, stopped by a signal
    # that writes `stopped` (recording/v1, session-audio).
    script = (
        "trap '' PIPE\n"
        "trap 'echo signal > \"$1/told\"; printf %s \"$2\" > \"$1/session.json\"; exit 0' TERM INT\n"
        "while :; do sleep 0.1 & wait $!; done\n"
    )
    ended = json.dumps({"contract": "session-audio/v3", "started": stamp, "stopped": dt.datetime.now().astimezone().isoformat(timespec="seconds"), "tracks": {}})
    recorder = subprocess.Popen(["sh", "-c", script, "sh", str(folder), ended], stdin=subprocess.DEVNULL,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    try:
        since = int(Path(f"/proc/{recorder.pid}/stat").read_text().rsplit(")", 1)[1].split()[19])
        window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True)
        kept = window.file.parent / "recording.json"
        kept.write_text(json.dumps({"id": recorder.pid, "since": since, "folder": str(folder)}))
        begun = time.monotonic()
        with window as browser:
            shown = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
            check("found at the start: the bar shows ■, ● gone, the tray's icon red",
                  shown and not browser.find_element(By.ID, "small-record").is_displayed() and tray_colour() == "red", tray_colour())
            clock = browser.find_element(By.CSS_SELECTOR, "#small .time").text
            parts = clock.split(":")
            seconds = int(parts[0]) * 3600 + int(parts[1]) * 60 + int(parts[2]) if len(parts) == 3 and all(p.isdigit() for p in parts) else -1
            upper = 90 + (time.monotonic() - begun) + 2
            check("its time counted from the session's start, not from Kitokey's", 90 <= seconds <= upper, (clock, upper))
            check("the recorder is not told anything by being found", recorder.poll() is None and not (folder / "told").exists())
            stop_from_small(browser)
            gone = wait_for(None, lambda b: recorder.poll() is not None, 10)
            check("■ in the bar stops it by a termination signal, as the line stop would", gone and recorder.returncode == 0
                  and (folder / "told").read_text().strip() == "signal", recorder.returncode)
            check("its session says stopped", "stopped" in json.loads((folder / "session.json").read_text()))
            back = wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and tray_colour() == "blue", 10)
            check("the bar and the tray back at rest", back, tray_colour())
            check("nothing kept for the next start", wait_for(None, lambda b: not kept.exists(), 5))
    finally:
        if recorder.poll() is None:
            recorder.kill()
        recorder.wait()


def recording_found_not_forgotten(now: dt.datetime) -> None:
    """BH. A recording found at the start, the settings' folder read-only, so that its `recording.json`
    can be neither removed nor set aside (#818): stopped, the bar at rest, the removal refused logged once;
    at the next start, nothing found again, the bar at rest, nothing more warned. Then a `recording.json`
    that cannot be read: nothing found at that start nor the next, its warning once at each."""
    print("BH. a found recording whose recording.json cannot be removed: stopped, at rest at that start and the next, its warning once (#818)")
    logs = WORK / "state" / "kitokey" / "logs"
    logged = lambda message: sum(f.read_text().count(f'"message":"{message}"') for f in logs.glob("shell.*.jsonl"))
    counted = ("shell.recording_found", "shell.recording_gone", "shell.recording_not_forgotten", "shell.recording_unread")
    since_start = lambda before: {name: logged(name) - before[name] for name in counted}
    at_rest = lambda b: (b.find_element(By.ID, "small-record").is_displayed() and not b.find_element(By.ID, "small-stop").is_displayed()
                         and tray_colour() == "blue")
    taping = WORK / "recording-not-forgotten"
    taping.mkdir()
    folder = taping / "2026-11-14_09-00"
    folder.mkdir()
    started = dt.datetime.now().astimezone() - dt.timedelta(seconds=90)
    stamp = started.isoformat(timespec="seconds")
    (folder / "session.json").write_text(json.dumps({"contract": "session-audio/v3", "started": stamp, "tracks": {}}))
    # The recorder left running, as BI plays it: stopped by a signal that writes `stopped`.
    script = (
        "trap '' PIPE\n"
        "trap 'printf %s \"$2\" > \"$1/session.json\"; exit 0' TERM INT\n"
        "while :; do sleep 0.1 & wait $!; done\n"
    )
    ended = json.dumps({"contract": "session-audio/v3", "started": stamp, "stopped": dt.datetime.now().astimezone().isoformat(timespec="seconds"), "tracks": {}})
    recorder = subprocess.Popen(["sh", "-c", script, "sh", str(folder), ended], stdin=subprocess.DEVNULL,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    # The start-up entry decided already: the start writes nothing to the settings, which BH does not claim (D32).
    window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\nautostart = false\n', small=True)
    settings = window.file.parent
    kept = settings / "recording.json"
    try:
        since = int(Path(f"/proc/{recorder.pid}/stat").read_text().rsplit(")", 1)[1].split()[19])
        text = json.dumps({"id": recorder.pid, "since": since, "folder": str(folder)})
        kept.write_text(text)
        settings.chmod(0o555)
        before = {name: logged(name) for name in counted}
        with window as browser:
            shown = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
            check("the settings' folder read-only: the recording left running is found, ■ shown", shown)
            stop_from_small(browser)
            gone = wait_for(None, lambda b: recorder.poll() is not None, 10)
            check("■ stops it", gone and recorder.returncode == 0, recorder.returncode)
            check("the bar and the tray back at rest", wait_for(browser, at_rest, 10), tray_colour())
            removed = wait_for(None, lambda b: since_start(before)["shell.recording_not_forgotten"] >= 1, 5)
            check("recording.json cannot be removed: left as it was, its removal refused logged once",
                  removed and kept.read_text() == text and since_start(before) == {"shell.recording_found": 1, "shell.recording_gone": 0,
                                                                                    "shell.recording_not_forgotten": 1, "shell.recording_unread": 0},
                  since_start(before))
        before = {name: logged(name) for name in counted}
        with window as browser:
            # Found at the start, before the window opens: read once the shell said what it found.
            read = wait_for(None, lambda b: since_start(before)["shell.recording_gone"] >= 1, 10)
            check("the next start: the program kept is gone, nothing found, the bar and the tray at rest",
                  read and wait_for(browser, at_rest, 5) and not browser.find_element(By.ID, "small-stop").is_displayed(), tray_colour())
            time.sleep(1)
            check("the next start: nothing more warned — its file still there, read as gone",
                  since_start(before) == {"shell.recording_found": 0, "shell.recording_gone": 1, "shell.recording_not_forgotten": 0, "shell.recording_unread": 0}
                  and kept.exists() and at_rest(browser), since_start(before))
        # A file that cannot be read, in the same read-only folder: it cannot be set aside either.
        settings.chmod(0o755)
        kept.write_text("{}")
        kept.chmod(0)
        settings.chmod(0o555)
        for start in ("its first start", "the next start"):
            before = {name: logged(name) for name in counted}
            with window as browser:
                read = wait_for(None, lambda b: since_start(before)["shell.recording_unread"] >= 1, 10)
                check(f"recording.json unreadable, {start}: nothing found, the bar and the tray at rest",
                      read and wait_for(browser, at_rest, 5), tray_colour())
                time.sleep(1)
                check(f"recording.json unreadable, {start}: said once, left in place",
                      since_start(before) == {"shell.recording_found": 0, "shell.recording_gone": 0, "shell.recording_not_forgotten": 0, "shell.recording_unread": 1}
                      and kept.exists() and not list(settings.glob("recording.json.unreadable-*")), since_start(before))
    finally:
        settings.chmod(0o755)
        if kept.exists():
            kept.chmod(0o644)
        if recorder.poll() is None:
            recorder.kill()
        recorder.wait()


def bar_after_stop(now: dt.datetime) -> None:
    """BV. D92, criterion 1: a recording stopped from the bar, the bar at rest names its meeting and its
    stage — the transcript, then the summary, then ready with « Ouvrir » to its page —, in a polite live
    region that says each stage once; until its page is opened or another recording starts. A step that
    fails is said there in two lines, its first sentence whole, the rest its tooltip, then « Ouvrir » (D125); so is
    a summary written but not to the export folder (D109). By the keyboard alone, in French and in English,
    light then dark; axe on the failure said."""
    print("BV. after the stop, the bar names the meeting and its stage, ready with Ouvrir; a failure said with its cause (D92)")
    focused = "return document.activeElement ? document.activeElement.id : ''"
    said = "const s = document.getElementById('small-last-said'); return s && s.getClientRects().length ? s.textContent : ''"
    shown = "const b = document.getElementById('small-last-open'); return !!b && b.getClientRects().length > 0"
    # Nothing to say: no line at all under the row, the bar its 48 px — never an empty band.
    bare = "const l = document.getElementById('small-last'); return !!l && l.getClientRects().length === 0 && " + BAR_H + " === 48"
    model = WORK / "after-stop-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')

    def keys(browser, *pressed) -> None:
        ActionChains(browser).send_keys(*pressed).perform()
        time.sleep(0.2)

    def running(browser) -> bool:
        """Recording, its time past 00:00:00: a second at least since the start, past the 500 ms in which the
        shell takes a second press for the same one (`ask_recording`)."""
        return wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed()
                        and b.find_element(By.CSS_SELECTOR, "#small .time").text not in ("", "00:00:00"), 10)

    def to(browser, target: str) -> bool:
        for _ in range(16):
            if browser.execute_script(focused) == target:
                return True
            keys(browser, Keys.TAB)
        return browser.execute_script(focused) == target

    for language, short, theme, meeting, stages, not_made in (
        ("fr_FR.UTF-8", "fr", "light", "La réunion du 18 oct. à 12:00",
         (" : transcription en cours", " : compte rendu en cours", " : prête"),
         " : Le compte rendu n’a pas pu être rédigé. La transcription n’a pas changé. Le modèle n’a pas produit de compte rendu."
         " Réessayez ou choisissez un autre modèle dans les Réglages."),
        ("en_US.UTF-8", "en", "dark", "The meeting of Oct 18 at 12:00 PM",
         (": transcribing", ": summary being written", ": ready"),
         ": The summary couldn’t be written. The transcript is unchanged. The model didn’t produce a summary. Try again or choose another"
         " model in Settings."),
    ):
        hearing, summary, ready = (meeting + stage for stage in stages)
        meetings = WORK / f"after-stop-{short}"
        meetings.mkdir()
        window = Window(meetings, language, settings, small=True)
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        gates = [WORK / "gate-hearing", WORK / "gate-minutes"]
        with window as browser:
            wait_for(browser, lambda b: b.execute_script(focused) == "small-record", 10)
            check(f"{short}: at rest before any recording, the bar says no meeting: no line under its row, 48 px high (D92)",
                  browser.execute_script(said) == "" and not browser.execute_script(shown) and wait_for(browser, lambda b: b.execute_script(bare), 3),
                  [browser.execute_script(said), browser.execute_script("return innerHeight")])
            for gate in gates:
                gate.touch()
            try:
                # Started and stopped by the keyboard alone.
                keys(browser, Keys.ENTER)
                started = running(browser)
                stopped = to(browser, "small-stop")
                keys(browser, Keys.ENTER)
                rest = wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10)
                heard = wait_for(browser, lambda b: b.execute_script(said) == hearing, 10)
                region = browser.execute_script("const s = document.getElementById('small-last-live'); return s && s.textContent === arguments[0] ? s.getAttribute('aria-live') : null", hearing)
                check(f"{short}: stopped by the keyboard, the bar at rest names the meeting and its transcript under way, in a polite live region (D92)",
                      started and stopped and rest and heard and region == "polite" and not browser.execute_script(shown),
                      [started, stopped, rest, browser.execute_script(said), region, browser.execute_script(shown)])
                # Each stage said once: the live region's text is changed only when the stage changes.
                browser.execute_script("window.saidLast = []; const s = document.getElementById('small-last-live');"
                                       " new MutationObserver(() => window.saidLast.push(s.textContent)).observe(s, {childList: true, characterData: true, subtree: true})")
                gates[0].unlink()
                writing = wait_for(browser, lambda b: b.execute_script(said) == summary, 10)
                check(f"{short}: then the summary under way (D92)", writing, browser.execute_script(said))
                gates[1].unlink()
                done = wait_for(browser, lambda b: b.execute_script(said) == ready and b.execute_script(shown), 10)
                time.sleep(3.5)  # two of the window's readings at least: nothing said again
                check(f"{short}: then ready, « Ouvrir » beside it, each stage said once, the focus left where it was (D92)",
                      done and browser.execute_script("return window.saidLast") == [summary, ready]
                      and browser.execute_script(focused) != "small-last-open",
                      [browser.execute_script(said), browser.execute_script("return window.saidLast"), browser.execute_script(focused)])
                shot_themed(browser, f"d92-bar-ready-{short}-{theme}", theme)
                # A stage that did not fail keeps its one line, cut by an ellipsis (D92): two lines are a failure's alone (D125;
                # ines's surviving m3 on #1315).
                one = browser.execute_script(
                    "const l = document.getElementById('small-last'), s = document.getElementById('small-last-said');"
                    " return [l.classList.contains('failed'), getComputedStyle(s).whiteSpace, Math.round(s.getBoundingClientRect().height / parseFloat(getComputedStyle(s).lineHeight))]")
                check(f"{short}: ready, its line not a failure's: one line, cut by its ellipsis where it is longer (D92, D125)", one == [False, "nowrap", 1], one)
                # « Ouvrir » by the keyboard: the full window opens on its page, in the bar's place (one window, D35),
                # and the shell no longer says the meeting; then back to the bar, as a person goes back.
                small = browser.current_window_handle
                reached = to(browser, "small-last-open")
                try:
                    keys(browser, Keys.ENTER)
                except NoSuchWindowException:
                    pass  # the bar goes with the press, sometimes before the driver has answered it
                replaced = wait_for(browser, lambda b: len(b.window_handles) == 1 and b.window_handles != [small], 10)
                browser.switch_to.window(browser.window_handles[0])
                paged = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/meeting/2026-10-18_12-00"
                                 and b.find_element(By.ID, "meeting").is_displayed(), 10)
                forgotten = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('header').then(h => h.last === null)"), 5)
                check(f"{short}: « Ouvrir » by the keyboard opens its page in the full window, and the meeting is said no more (D92)",
                      reached and replaced and paged and forgotten,
                      [reached, browser.window_handles, browser.execute_script("return location.hash"),
                       browser.execute_script("return window.__TAURI__.core.invoke('header').then(h => h.last)")])
                main = browser.current_window_handle
                press(browser, "small-link")
                wait_for(browser, lambda b: len(b.window_handles) == 2, 10)
                browser.switch_to.window([h for h in browser.window_handles if h != main][0])
                back = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.find_element(By.ID, "small-record").is_displayed(), 10)
                check(f"{short}: back in the bar, it says no meeting: no line under its row, 48 px high (D92)",
                      back and browser.execute_script(said) == "" and not browser.execute_script(shown) and wait_for(browser, lambda b: b.execute_script(bare), 3),
                      [browser.execute_script(said), browser.execute_script("return innerHeight")])
                # Another meeting stopped, its transcript held — its page never opened —, and a recording started while it
                # is made: nothing said of it while that one records (D92).
                (WORK / "fail-minutes").touch()
                gates[0].touch()
                # Clicked — the keyboard's path is held above —, 0.6 s after the gesture before at least: never inside
                # the shell's 500 ms.
                record = lambda: (time.sleep(0.6), press(browser, "small-record"), running(browser))[2]
                stop = lambda: (press(browser, "small-stop"),
                                wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10))[1]
                held = record() and stop() and wait_for(browser, lambda b: b.execute_script(said) == hearing, 10)
                again = record()
                time.sleep(3.5)  # two of the window's readings at least, the first meeting still being made
                quiet = browser.execute_script(said) == "" and not browser.execute_script(shown)
                check(f"{short}: a meeting stopped and still made, its page not opened: another recording started, nothing said of it while it records (D92)",
                      held and again and quiet, [held, again, browser.execute_script(said)])
                # The first one ends meanwhile, its summary failing; the one recording stopped, its summary failing too:
                # said in one line, the page's sentence and its cause, « Ouvrir » beside it.
                gates[0].unlink()
                ended = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then(m => m.failed['2026-10-18_12-00'] !== undefined)"), 15)
                failed = stop() and wait_for(browser, lambda b: b.execute_script(said) == meeting + not_made and b.execute_script(shown), 15)
                # Two lines (D125), never one cut in its first words: the meeting and the cause's first sentence whole inside
                # them, the whole of it its tooltip and its live region's; then « Ouvrir », after the words, inside the bar;
                # the window as tall as it shows — waited for: bar_fit follows the page's size, after it.
                wait_for(browser, lambda b: b.execute_script("return Math.abs(" + BAR_H + " - Math.ceil(document.getElementById('small').getBoundingClientRect().height)) <= 1"), 3)
                line = browser.execute_script(
                    "const s = document.getElementById('small-last-said'), o = document.getElementById('small-last-open');"
                    " const r = s.getBoundingClientRect(), b = o.getBoundingClientRect(), high = parseFloat(getComputedStyle(s).lineHeight);"
                    " const t = s.firstChild, end = t.textContent.indexOf('.', t.textContent.indexOf(': ') + 2) + 1, first = document.createRange(); first.setStart(t, 0); first.setEnd(t, end);"
                    " const f = [...first.getClientRects()];"
                    " return {lines: Math.round(r.height / high), first: t.textContent.slice(0, end), whole: f.length > 0 && f.every((x) => x.bottom <= r.bottom + 0.5 && x.right <= r.right + 0.5),"
                    " title: s.title, live: document.getElementById('small-last-live').textContent,"
                    " after: b.left >= r.right - 0.5 && b.right <= innerWidth + 0.5, fits: Math.abs(" + BAR_H + " - Math.ceil(document.getElementById('small').getBoundingClientRect().height)) <= 1}")
                check(f"{short}: its summary failing, the bar says so in two lines, the meeting and the cause's first sentence whole, the whole of it its tooltip and its live region's, then « Ouvrir » (D92, D125)",
                      ended and failed and line["lines"] == 2 and line["whole"] and line["title"] == line["live"] == meeting + not_made and line["after"] and line["fits"],
                      [ended, browser.execute_script(said), browser.execute_script(shown), line])
                shot_themed(browser, f"d92-bar-failed-{short}-{theme}", theme)
                # The other theme too, its roles put on the page (D125: the bar's shots in both).
                other = "dark" if theme == "light" else "light"
                shot_themed(browser, f"d92-bar-failed-{short}-{other}", other)
                found = axe_violations(browser)
                check(f"{short}: the failure said in the bar, axe's WCAG 2.2 A and AA rules: no violation (D125)", found == [], found)
                # D109: a summary written, but not to the export folder that refuses it: said here too, as its page says it.
                refused = {"fr": "Impossible d’écrire le compte rendu dans le dossier d’export. Choisissez un autre dossier dans les Réglages.",
                           "en": "Kitokey could not write the summary to the export folder. Choose another folder in Settings."}[short]
                folder = WORK / f"bar-export-{short}-{theme}"
                folder.mkdir()
                browser.execute_script("return window.__TAURI__.core.invoke('settings_saved', {change: {export: arguments[0]}})", str(folder))
                (WORK / "fail-minutes").unlink()
                (WORK / "export-refuse").touch()
                noted = record() and stop() and wait_for(
                    browser, lambda b: b.execute_script(said).endswith(refused) and b.execute_script(shown), 20)
                check(f"{short}: its summary written, not to the export folder: the bar says so as its page does, « Ouvrir » beside it (D109)",
                      noted and not any(folder.iterdir()), [browser.execute_script(said), browser.execute_script(shown)])
                late = {"fr": "Le compte rendu a mis trop longtemps à s’écrire dans le dossier d’export. Exportez-le depuis «\u00a0Partager\u00a0».",
                        "en": "The summary took too long to write to the export folder. Export it from “Share”."}[short]
                browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: async (asked, ...rest) => {"
                                       " const got = await real.invoke(asked, ...rest); if (asked === 'makings') for (const name in got.not_exported) got.not_exported[name] = true; return got; }};"
                                       " window.restore = () => { window.__TAURI__.core = real; };")
                check(f"{short}: an export that took too long says so in the bar, not another folder (#1884)",
                      wait_for(browser, lambda b: b.execute_script(said).endswith(late), 5), browser.execute_script(said))
                browser.execute_script("window.restore()")
            finally:
                for gate in gates:
                    gate.unlink(missing_ok=True)
                (WORK / "fail-minutes").unlink(missing_ok=True)
                (WORK / "export-refuse").unlink(missing_ok=True)


def bar_opened(now: dt.datetime) -> None:
    """BA. The bar opened (D90, board 6): at rest, the microphone and « Vérifier le son » — D88's panel in
    the bar; recording, the context and the microphone recorded, « Vérifier le son » not offered: the meters
    and the lock are in the row (D125)."""
    print("BA. the bar opened: at rest the microphone, « Vérifier le son » opening its panel in the bar, recording the context and the microphone recorded — keyboard alone, both themes, French and English, nothing overflowing (D90)")
    listed = WORK / "microphones"
    listed.write_text(json.dumps({"event": "microphone", "name": "alsa_laptop", "description": "Digital Microphone"}) + "\n")
    mic = subprocess.run(["pactl", "load-module", "module-null-sink", "sink_name=kitokey_e2e_check_mic", "media.class=Audio/Source/Virtual"],
                         capture_output=True, text=True).stdout.strip()
    focused = "const a = document.activeElement; return a.id || a.className"
    # Every element of the opened bar inside its window, no text cut, nothing to scroll; the window as
    # tall as the bar shows (bar_fit).
    fits = ("const e = document.scrollingElement; const o = document.getElementById('small-options');"
            "const out = [...o.querySelectorAll('*')].filter(x => { const r = x.getBoundingClientRect(); return r.width > 0 && r.height > 0"
            " && (r.left < -0.5 || r.right > innerWidth + 0.5 || r.bottom > innerHeight + 0.5); }).map(x => x.id || x.className.baseVal || x.className);"
            "const cut = [...o.querySelectorAll('button, p, .name, .says')].filter(x => x.getClientRects().length && x.scrollWidth > x.clientWidth + 1).map(x => x.textContent);"
            "return {scroll: [e.scrollHeight, e.clientHeight, e.scrollWidth, e.clientWidth], out, cut, size: [" + BAR_W + ", " + BAR_H + "],"
            " page: Math.ceil(document.getElementById('small').getBoundingClientRect().height)}")
    panel = ("const d = document.getElementById('check-sound'); if (!d || !d.open) return null; const r = d.getBoundingClientRect();"
             "const cut = [...d.querySelectorAll('button, .check-said span, h2')].filter(x => x.getClientRects().length && (x.getBoundingClientRect().right > r.right + 0.5 || x.scrollWidth > x.clientWidth + 1)).map(x => x.textContent);"
             "return {inside: r.left >= -0.5 && r.top >= -0.5 && r.right <= innerWidth + 0.5 && r.bottom <= innerHeight + 0.5, cut, height: Math.ceil(r.height), size: [" + BAR_W + ", " + BAR_H + "], active: d.contains(document.activeElement)}")
    def keys(browser, *pressed) -> None:
        ActionChains(browser).send_keys(*pressed).perform()
        time.sleep(0.2)
    def back_tab(browser) -> None:
        ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
        time.sleep(0.2)
    def tabbed(browser, count: int) -> list[str]:
        reached = []
        for _ in range(count):
            keys(browser, Keys.TAB)
            reached.append(browser.execute_script(focused))
        return reached
    def to_more(browser) -> bool:
        for _ in range(8):
            if browser.execute_script(focused) == "small-more":
                return True
            keys(browser, Keys.TAB)
        return browser.execute_script(focused) == "small-more"
    def answered_late(browser, late: dict) -> None:
        # The shell's answers to the commands named, given that many ms late (0 for none): the page's own calls
        # go through it; `__invoked` calls the shell at once.
        browser.execute_script(
            "if (!window.__invoked) { const t = window.__TAURI__; const core = t.core; window.__invoked = core.invoke.bind(core);"
            " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, {invoke: (c, a, o) => window.__late[c]"
            " ? new Promise((r) => setTimeout(r, window.__late[c])).then(() => window.__invoked(c, a, o)) : window.__invoked(c, a, o)});"
            " const top = Object.assign({}, t, {core: late}); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', {configurable: true, writable: true, value: top}); }"
            " window.__late = arguments[0];", late)
    def unfold(browser) -> bool:
        # The options opened whatever a step before left: each check after holds on its own.
        if browser.execute_script("return document.getElementById('small-options').hidden"):
            browser.execute_script("document.getElementById('small-more').click()")
        return wait_for(browser, lambda b: any(e.is_displayed() for e in b.find_elements(By.ID, "small-check")), 3)
    def fit(browser, what: str) -> None:
        holds = lambda got: (got["scroll"][0] <= got["scroll"][1] and got["scroll"][2] <= got["scroll"][3] and not got["out"] and not got["cut"]
                             and got["size"][0] == 440 and abs(got["size"][1] - got["page"]) <= 1)
        wait_for(browser, lambda b: holds(b.execute_script(fits)), 3)
        got = browser.execute_script(fits)
        check(f"{what}: 440 wide, as tall as it shows, nothing overflows or is cut", holds(got), got)
    try:
        for language, (short, said) in {
            "fr_FR.UTF-8": ("fr", {"check": "Vérifier le son", "advanced": "Avancé — modèles", "models": "Pour cette réunion uniquement\u202f; les Réglages ne changent pas.",
                                   "settings": ["Modèle de transcription", "Modèle du compte rendu"], "recorded": "Micro utilisé : Micro par défaut. Un changement s’appliquera au prochain enregistrement."}),
            "en_US.UTF-8": ("en", {"check": "Check the sound", "advanced": "Advanced — models", "models": "For this meeting only; Settings stay the same.",
                                   "settings": ["Transcription model", "Summary model"], "recorded": "Recording from the default microphone. Changes apply to the next recording."}),
        }.items():
            for theme in ("light", "dark"):
                name = f"{short} {theme}"
                taping = WORK / f"bar-opened-{short}-{theme}"
                taping.mkdir()
                window = Window(taping, language, 'after = "nothing"\nreminder = false\n', small=True)
                if theme == "dark":
                    window.env.update(GTK_THEME="Adwaita:dark")
                with window as browser:
                    wait_for(browser, lambda b: b.execute_script(focused) == "small-record", 10)
                    # At rest, by the keyboard alone: « Plus d’options », Enter.
                    reached = to_more(browser)
                    keys(browser, Keys.ENTER)
                    opened = wait_for(browser, lambda b: b.execute_script("return " + BAR_H) > 48 and any(e.is_displayed() for e in b.find_elements(By.ID, "small-check")), 3)
                    check(f"{name}: at rest, « Plus d’options » reached by Tab opens the options under the row by Enter", reached and opened, browser.execute_script("return innerHeight"))
                    if not opened:
                        continue
                    order = tabbed(browser, 4)
                    check(f"{name}: at rest, Tab goes from the row to the microphone, then « Vérifier le son », the options' last (D125: no « Avancé »)",
                          order == ["small-full", "small-hide", "small-microphone", "small-check"], order)
                    got = browser.execute_script("const c = document.getElementById('small-check'); return [c.textContent, c.querySelectorAll('svg.glyph').length]")
                    check(f"{name}: « {said['check']} », labelled with its icon", got == [said["check"], 1], got)
                    fit(browser, f"{name}: at rest, opened")
                    shot_themed(browser, f"d90-opened-rest-{short}-{theme}", theme)
                    # « Vérifier le son » by the keyboard, the focus on it: D88's panel, in the bar, the bar as tall as it.
                    (WORK / "listen-args").unlink(missing_ok=True)
                    pill_at = browser.execute_script("const r = document.getElementById('small').getBoundingClientRect(); return [r.left, r.top, r.width]")
                    on = browser.execute_script(focused)
                    keys(browser, Keys.ENTER)
                    shown = wait_for(browser, lambda b: b.execute_script(panel) and (WORK / "listen-args").is_file(), 5)
                    wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("inside"), 3)
                    got = browser.execute_script(panel)
                    check(f"{name}: Enter on « {said['check']} » opens its panel, capture listening", on == "small-check" and shown, [on, got])
                    check(f"{name}: the panel inside the bar, the bar as tall as it, nothing cut, the focus inside",
                          got and got["inside"] and not got["cut"] and got["size"][0] == 440 and got["size"][1] >= got["height"] and got["active"], got)
                    # The same card as the pill (D230): in its place and as wide, its radius and its shadow, the window's
                    # clear room left around it for that shadow — but where the system draws the shadow (macOS).
                    card = browser.execute_script(
                        "const probe = (property, value) => { const p = document.createElement('i'); p.style[property] = value; document.body.append(p);"
                        " const got = getComputedStyle(p)[property]; p.remove(); return got; };"
                        " const d = document.getElementById('check-sound'), s = getComputedStyle(d), r = d.getBoundingClientRect();"
                        " return {at: [r.left, r.top, r.width], bottom: r.bottom, room: innerHeight, system: document.body.classList.contains('system-shadow'),"
                        "  radius: s.borderTopLeftRadius, wanted_radius: probe('borderTopLeftRadius', 'var(--r-xl)'),"
                        "  shadow: s.boxShadow, wanted_shadow: probe('boxShadow', 'var(--e2)')}")
                    if not card["system"]:
                        check(f"{name}: the panel the pill's card, in its place and as wide, its radius and its shadow, whole in the window's"
                              " clear room (D230, #1769 e5)",
                              all(abs(a - b) <= 0.5 for a, b in zip(card["at"], pill_at)) and card["at"][0] >= 12 and card["bottom"] <= card["room"] - 24
                              and card["radius"] == card["wanted_radius"] and card["shadow"] == card["wanted_shadow"], {"pill": pill_at, "card": card})
                    check_buttons_whole(browser, name)
                    shot_themed(browser, f"d90-opened-check-{short}-{theme}", theme)
                    shot_themed(browser, f"d168-check-panel-{short}-{theme}", theme)
                    keys(browser, Keys.ESCAPE)
                    back = wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null") and b.execute_script(focused) == "small-check", 3)
                    check(f"{name}: Escape closes the panel, the focus back on « {said['check']} »", back, browser.execute_script(focused))
                    fit(browser, f"{name}: the panel closed, the bar back to its options")
                    # × by Enter: the panel goes, capture stops listening, the bar back to its options.
                    keys(browser, Keys.ENTER)
                    wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("inside"), 5)
                    for _ in range(8):
                        if browser.execute_script(focused) == "check-sound-close":
                            break
                        keys(browser, Keys.TAB)
                    ended = WORK / "listen-ended"
                    ended.unlink(missing_ok=True)
                    keys(browser, Keys.ENTER)
                    back = wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null") and b.execute_script(focused) == "small-check", 3)
                    check(f"{name}: × by Enter closes the panel, capture stops listening, the focus back on « {said['check']} »",
                          back and wait_for(None, lambda b: ended.is_file(), 3), [browser.execute_script(focused), ended.is_file()])
                    fit(browser, f"{name}: closed by ×, the bar back to its options")
                    keys(browser, Keys.ESCAPE)
                    folded = wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48 and b.execute_script(focused) == "small-more", 3)
                    check(f"{name}: Escape closes the options, 48 high, the focus on « Plus d’options »", folded, [browser.execute_script("return innerHeight"), browser.execute_script(focused)])
                    # A recording started from the panel by the keyboard: the panel goes, the focus follows to ■.
                    keys(browser, Keys.ENTER)
                    wait_for(browser, lambda b: any(e.is_displayed() for e in b.find_elements(By.ID, "small-check")), 3)
                    tabbed(browser, 4)
                    keys(browser, Keys.ENTER)
                    wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("inside"), 5)
                    for _ in range(8):
                        if browser.execute_script(focused) == "check-record":
                            break
                        keys(browser, Keys.TAB)
                    keys(browser, Keys.ENTER)
                    started = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed() and b.execute_script("return document.getElementById('check-sound') === null"), 8)
                    held = wait_for(browser, lambda b: b.execute_script(focused) == "small-stop", 3)
                    check(f"{name}: recording started from the panel by Enter: the panel gone, the focus on ■", started and held, browser.execute_script(focused))
                    reached = to_more(browser)
                    keys(browser, Keys.ENTER)
                    opened = wait_for(browser, lambda b: b.find_element(By.ID, "small-context").is_displayed(), 3)
                    check(f"{name}: recording, « Plus d’options » opened by Enter", reached and opened, browser.execute_script(focused))
                    order = tabbed(browser, 4)
                    check(f"{name}: recording, Tab goes to the context, then the microphone, the options' last (D125: no « Avancé », the lock in the row)",
                          order == ["small-full", "small-hide", "small-context", "small-microphone"], order)
                    got = browser.execute_script("return [document.getElementById('small-check').getClientRects().length, document.getElementById('small-microphone-next').textContent]")
                    check(f"{name}: recording, « {said['check']} » is not offered; the microphone says the one recorded, and that a change is for the next",
                          got == [0, said["recorded"]], got)
                    fit(browser, f"{name}: recording, opened")
                    shot_themed(browser, f"d90-opened-recording-{short}-{theme}", theme)
                    # D157, S7: the line 8 px (--sp-2) under the microphone's name, its 4 px ring clear of it — the
                    # audit sees a ring only when it overlaps, and one that merely touches the line passes it.
                    under = browser.execute_script("return Math.round((document.getElementById('small-microphone-next').getBoundingClientRect().top"
                                                   " - document.getElementById('small-microphone').getBoundingClientRect().bottom) * 10) / 10")
                    check(f"{name}: recording, the microphone recorded 8 px under its name, its ring clear of it (D157, S7)", under == 8, under)
                    # A microphone the list names: the line says it by the list's description, never the system's id (D151, m3).
                    (taping / "mic-back").write_text("alsa_laptop")
                    named = said["recorded"].replace("Micro par défaut", "Digital Microphone").replace("the default microphone", "Digital Microphone")
                    wait_for(browser, lambda b: b.execute_script("return document.getElementById('small-microphone-next').textContent") == named, 5)
                    got = browser.execute_script("return document.getElementById('small-microphone-next').textContent")
                    check(f"{name}: recording from a microphone the list names, the line says its description: « {named} »", got == named, got)
                    stop_from_small(browser)
                    wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 8)
                    # Escape in the row folds the options too (board 5, #757): from « Plus d’options » itself,
                    # the focus kept there; from the context's field, its text and the focus kept.
                    reached = to_more(browser)
                    keys(browser, Keys.ENTER)
                    wait_for(browser, lambda b: any(e.is_displayed() for e in b.find_elements(By.ID, "small-check")), 3)
                    keys(browser, Keys.ESCAPE)
                    folded = wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48 and b.execute_script(focused) == "small-more", 3)
                    check(f"{name}: Escape on « Plus d’options », opened, folds the options, the focus kept on it",
                          reached and folded, [browser.execute_script("return innerHeight"), browser.execute_script(focused)])
                    unfolded = unfold(browser)
                    browser.execute_script("document.getElementById('small-next-context').focus()")
                    keys(browser, "Point")
                    # Whether the bar took the Escape, read on the document once its own listener has run.
                    browser.execute_script("window.__escaped = []; document.addEventListener('keydown', (e) => { if (e.key === 'Escape') window.__escaped.push(e.defaultPrevented); })")
                    keys(browser, Keys.ESCAPE)
                    # Folded to the row and the line saying the context kept: no longer 48 high.
                    folded = wait_for(browser, lambda b: b.execute_script("return document.getElementById('small-options').hidden"), 3)
                    got = browser.execute_script("const f = document.getElementById('small-next-context'); return [f.value, document.activeElement === f, window.__escaped]")
                    check(f"{name}: Escape in the row's context folds the options, taken by the bar, its text and the focus kept", unfolded and folded and got == ["Point", True, [True]],
                          [unfolded, browser.execute_script("return document.getElementById('small-options').hidden"), got])
                    # The options closed, Escape in the row changes nothing and is left to whatever else hears it.
                    browser.execute_script("window.__escaped = []")
                    before = browser.execute_script("return [innerHeight, document.getElementById('small-options').hidden]")
                    keys(browser, Keys.ESCAPE)
                    got = browser.execute_script("const f = document.getElementById('small-next-context');"
                                                 " return [innerHeight, document.getElementById('small-options').hidden, f.value, document.activeElement === f, window.__escaped]")
                    check(f"{name}: the options closed, Escape in the row's context changes nothing, the key not taken", got == [*before, "Point", True, [False]], [before, got])
                    browser.execute_script("document.getElementById('small-context-clear').click()")
                    # A recording started elsewhere while « Vérifier le son » shows in the bar (#754): the panel
                    # goes, capture stops listening, the focus follows to ■ — whichever of the panel's close and the
                    # bar's tick ends first, each order forced by answering one of them late.
                    for late in ({}, {"sound_check_close": 400}, {"recording_now": 300}, {"recording_now": 300, "sound_check_close": 400}):
                        unfold(browser)
                        browser.execute_script("document.getElementById('small-check').focus()")
                        keys(browser, Keys.ENTER)
                        wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("active"), 5)
                        ended = WORK / "listen-ended"
                        ended.unlink(missing_ok=True)
                        answered_late(browser, late)
                        # Half a second after the last press: a second within it is the same one (D68).
                        time.sleep(0.6)
                        browser.execute_script("window.__invoked('record', { start: true })")
                        started = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed() and b.execute_script("return document.getElementById('check-sound') === null"), 8)
                        # Held a while: a focus given back late by the panel's close must not take it away.
                        time.sleep(1)
                        got = [browser.execute_script(focused), ended.is_file()]
                        answered_late(browser, {})
                        check(f"{name}: a recording started elsewhere while « {said['check']} » shows, {' and '.join(f'{k} {v} ms late' for k, v in late.items()) or 'nothing late'}:"
                              " the panel gone, capture no longer listening, the focus on ■", started and got == ["small-stop", True], [started, got])
                        stop_from_small(browser)
                        wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and b.execute_script(focused) == "small-record", 8)
                    # Stopped elsewhere — the tray —, the focus on a control of the options recording, hidden at rest:
                    # it follows to ●.
                    tray = {"fr": ("Démarrer", "Arrêter"), "en": ("Start", "Stop")}[short]
                    offered = lambda words: wait_for(None, lambda b: any(label.startswith(words) for label in tray_labels()), 5) and tray_click(words)
                    for where in ("small-lock", "small-context"):
                        time.sleep(0.6)
                        started = offered(tray[0]) and wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 8)
                        browser.execute_script("document.getElementById('small-more').click()")
                        wait_for(browser, lambda b: b.find_element(By.ID, where).is_displayed(), 3)
                        browser.execute_script(f"document.getElementById('{where}').focus()")
                        on = browser.execute_script(focused)
                        # Where the focus went meanwhile, said if it fails.
                        browser.execute_script("window.__went = []; document.addEventListener('focusin', (e) => window.__went.push(e.target.id || e.target.tagName))")
                        time.sleep(0.6)
                        stopped = offered(tray[1]) and wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 8)
                        time.sleep(1)
                        check(f"{name}: the focus on {where} recording, stopped from the tray: at rest, the focus on ●",
                              started and on == where and stopped and browser.execute_script(focused) == "small-record",
                              [started, on, stopped, browser.execute_script(focused), browser.execute_script("return [window.__went, document.hasFocus()]")])
    finally:
        listed.unlink(missing_ok=True)
        subprocess.run(["pactl", "unload-module", mic], capture_output=True)


def bar_is_a_pill(now: dt.datetime) -> None:
    """CW. D230 (D218's board 12): the bar a pill — 440 × 48, its radius half its height, the raised surface, opaque,
    and the soft shadow, the window clear around it —; its one primary action filled, « Enregistrer » at rest and
    « Arrêter » recording, icon buttons of 32 px named and titled; the time in the text's colour at 4.5:1 on the pill,
    red for the live dot alone; a separator before « Arrêter »; the row's buttons ringed by the focus from the
    keyboard alone (D125's :focus-visible), both themes."""
    print("CW. the bar a pill: 440 × 48, radius 24, raised and shadowed, the window clear around it; one primary action filled, "
          "32 px icon buttons named and titled; the time at 4.5:1; red for the live dot alone; the ring from the keyboard alone — both themes (D230)")
    # A token's value as the page resolves it, read through a probe of the same property.
    probe = ("const probe = (property, value) => { const p = document.createElement('i'); p.style[property] = value; document.body.append(p);"
             " const got = getComputedStyle(p)[property]; p.remove(); return got; };")
    action = (" const button = (id) => { const b = document.getElementById(id), s = getComputedStyle(b), r = b.getBoundingClientRect();"
              "  return {size: [Math.round(r.width), Math.round(r.height)], ground: s.backgroundColor, colour: s.color, radius: s.borderTopLeftRadius,"
              "   name: b.getAttribute('aria-label'), title: b.title, primary: b.matches('.button.primary.icon'), text: b.textContent.trim()}; };")
    pill = (" const page = document.getElementById('small'), p = getComputedStyle(page), r = page.getBoundingClientRect();"
            " const pill = {size: [Math.round(r.width), Math.round(r.height)], radius: p.borderTopLeftRadius, wanted_radius: probe('borderTopLeftRadius', 'var(--r-xl)'),"
            "  ground: p.backgroundColor, raised: probe('backgroundColor', 'var(--color-raised)'), shadow: p.boxShadow, wanted_shadow: probe('boxShadow', 'var(--e2)'),"
            "  around: [getComputedStyle(document.body).backgroundColor, getComputedStyle(document.documentElement).backgroundColor],"
            "  accent: probe('backgroundColor', 'var(--color-accent)'), on_accent: probe('color', 'var(--color-on-accent)'), wanted_button_radius: probe('borderTopLeftRadius', 'var(--r-sm)')};")
    at_rest = probe + action + pill + " return {...pill, record: button('small-record'), mic: !!document.querySelector('#small-record svg.glyph'), primaries: [...document.querySelectorAll('#small .button.primary')].filter((b) => b.getClientRects().length).length};"
    looks = (probe + action + pill +
             " const stop = document.getElementById('small-stop'), square = stop.querySelector('.stop-square'), row = stop.closest('.bar-row'), before = stop.previousElementSibling;"
             " const live = document.querySelector('#small .handle .dot'), time = document.querySelector('#small .time');"
             " const reds = [...row.querySelectorAll('*')].filter((x) => x.getClientRects().length && x !== live"
             "   && [getComputedStyle(x).color, getComputedStyle(x).backgroundColor, getComputedStyle(x).fill].includes(probe('color', 'var(--color-record)'))).map((x) => x.id || x.className.baseVal || x.className);"
             " return {...pill, row: Math.round(row.getBoundingClientRect().height), stop: button('small-stop'), square: getComputedStyle(square).backgroundColor,"
             " primaries: [...document.querySelectorAll('#small .button.primary')].filter((b) => b.getClientRects().length).length, time: getComputedStyle(time).color, text_colour: probe('color', 'var(--color-text)'),"
             " live: getComputedStyle(live).fill, record: probe('color', 'var(--color-record)'), reds,"
             " out: [...row.children].filter((x) => x.getClientRects().length && (x.getBoundingClientRect().left < r.left - 0.5 || x.getBoundingClientRect().right > r.right + 0.5)).map((x) => x.id || x.className),"
             " scroll: [row.scrollWidth, row.clientWidth], gap: getComputedStyle(row).columnGap, wanted_gap: probe('columnGap', 'var(--sp-2)'),"
             " separated: !!before && before.classList.contains('bar-separator') && before.getAttribute('aria-hidden') === 'true' && before.getClientRects().length > 0};")
    ring = "const a = document.activeElement; const s = getComputedStyle(a); return [a.id, s.outlineStyle, s.outlineWidth]"
    hover = TOKEN_COLOUR + "return [getComputedStyle(document.getElementById('small-stop')).backgroundColor, token('--color-accent-hover')]"
    rgb = lambda colour: [float(x) for x in re.findall(r"[\d.]+", colour)[:3]]
    clear = lambda colour: colour in ("transparent", "rgba(0, 0, 0, 0)")
    for theme in ("light", "dark"):
        taping = WORK / f"bar-pill-{theme}"
        taping.mkdir()
        window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True)
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        with window as browser:
            wait_for(browser, lambda b: b.execute_script("return document.activeElement.id") == "small-record", 10)
            # Opened, no key pressed yet: « Enregistrer » holds the focus, unringed — the ring shows once the keyboard is used (D125).
            time.sleep(0.3)
            ring_open = browser.execute_script(ring)
            check(f"{theme}: opened, « Enregistrer » focused and not ringed: no key used yet", ring_open[0] == "small-record" and (ring_open[1] == "none" or ring_open[2] == "0px"), ring_open)
            wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48, 3)
            got = browser.execute_script(at_rest)
            check(f"{theme}: at rest, a pill of 440 × 48, its radius half its height, the raised surface, the soft shadow; the window clear around it",
                  got["size"] == [440, 48] and got["radius"] == got["wanted_radius"] == "24px" and got["ground"] == got["raised"]
                  and got["shadow"] == got["wanted_shadow"] and all(clear(c) for c in got["around"]), got)
            check(f"{theme}: at rest, one primary action, « Enregistrer », filled: a 32 px icon button, the microphone, named and titled",
                  got["primaries"] == 1 and got["record"]["primary"] and got["mic"] and got["record"]["size"] == [32, 32] and got["record"]["text"] == ""
                  and got["record"]["ground"] == got["accent"] and got["record"]["radius"] == got["wanted_button_radius"]
                  and got["record"]["name"] == "Enregistrer" and got["record"]["title"].startswith(got["record"]["name"]), got)
            shot_themed(browser, f"cw-bar-rest-{theme}", theme)
            # Tab, then Shift+Tab back: the keyboard used, the focus ringed.
            ActionChains(browser).send_keys(Keys.TAB).perform()
            time.sleep(0.2)
            ring_tab = browser.execute_script(ring)
            ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
            time.sleep(0.2)
            ring_back = browser.execute_script(ring)
            check(f"{theme}: Tab, then Shift+Tab back to « Enregistrer »: each focus ringed",
                  ring_tab[1] != "none" and ring_tab[2] != "0px" and ring_back[0] == "small-record" and ring_back[1] != "none" and ring_back[2] != "0px", [ring_tab, ring_back])
            rings = rings_off(browser, "#small")
            check(f"{theme}: at rest, every control of the bar reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            browser.execute_script("document.getElementById('small-record').focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
            wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48, 3)
            time.sleep(0.5)
            got = browser.execute_script(looks)
            check(f"{theme}: recording, the pill still 440 × 48, its row 48 high", got["size"] == [440, 48] and got["row"] == 48, got)
            check(f"{theme}: a separator, unseen by a screen reader, then « Arrêter »", got["separated"], got)
            check(f"{theme}: recording, the row's items 8 px apart (Round 4), the whole row inside the pill, nothing to scroll",
                  got["gap"] == got["wanted_gap"] and got["out"] == [] and got["scroll"][0] <= got["scroll"][1], got)
            check(f"{theme}: recording, one primary action, « Arrêter », filled: a 32 px icon button in the accent, its square in the colour on it, named and titled",
                  got["primaries"] == 1 and got["stop"]["primary"] and got["stop"]["size"] == [32, 32] and got["stop"]["ground"] == got["accent"]
                  and got["square"] == got["stop"]["colour"] == got["on_accent"] and got["stop"]["name"] == "Arrêter l’enregistrement"
                  and got["stop"]["title"].startswith(got["stop"]["name"]), got)
            check(f"{theme}: « Arrêter »'s square at 3:1 on its ground (WCAG 2.2 SC 1.4.11)", contrast(rgb(got["square"]), rgb(got["stop"]["ground"])) >= 3,
                  [got["square"], got["stop"]["ground"], round(contrast(rgb(got["square"]), rgb(got["stop"]["ground"])), 2)])
            check(f"{theme}: the time in the text's colour, at 4.5:1 on the pill (WCAG 2.2 SC 1.4.3); red for the live dot alone",
                  got["time"] == got["text_colour"] and contrast(rgb(got["time"]), rgb(got["ground"])) >= 4.5 and got["live"] == got["record"] and got["reds"] == [],
                  [got["time"], got["ground"], round(contrast(rgb(got["time"]), rgb(got["ground"])), 2), got["reds"]])
            # The focus on « Arrêter » from the keyboard: ringed. Given by a click: none.
            ring_key = browser.execute_script(ring)
            check(f"{theme}: « Arrêter » reached from the keyboard, ringed by the focus", ring_key[0] == "small-stop" and ring_key[1] != "none" and ring_key[2] != "0px", ring_key)
            rings = rings_off(browser, "#small")
            check(f"{theme}: recording, every control of the bar reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            violations = axe_violations(browser)
            check(f"{theme}: the pill recording: axe finds no violation of WCAG 2.2 A and AA", violations == [], violations)
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "small-lock")).click().perform()
            time.sleep(0.3)
            ring_click = browser.execute_script(ring)
            check(f"{theme}: the lock pressed by the pointer, no focus ring", ring_click[0] == "small-lock" and (ring_click[1] == "none" or ring_click[2] == "0px"), ring_click)
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "small-stop")).perform()
            time.sleep(0.4)
            under = browser.execute_script(hover)
            check(f"{theme}: « Arrêter » under the pointer, the primary's hover ground", under[0] == under[1], under)
            shot_themed(browser, f"cw-bar-recording-{theme}", theme)
            stop_from_small(browser)
            # A key first, then « Enregistrer » by the pointer: the pointer takes the keyboard's ring away — « Arrêter »,
            # focused by the bar, unringed (ines, #1308: the case the pointer's listener is for).
            wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10)
            time.sleep(0.6)
            ActionChains(browser).send_keys(Keys.TAB).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
            time.sleep(0.2)
            keyed = browser.execute_script(ring)
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "small-record")).click().perform()
            wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
            time.sleep(0.6)
            ring_after = browser.execute_script(ring)
            check(f"{theme}: a key first, then « Enregistrer » by the pointer: « Arrêter » focused and not ringed",
                  keyed[1] != "none" and ring_after[0] == "small-stop" and (ring_after[1] == "none" or ring_after[2] == "0px"), [keyed, ring_after])
            stop_from_small(browser)
