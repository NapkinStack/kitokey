"""A recording started or stopped from elsewhere than the full window: the window says it, and its buttons ask what they say."""
from __future__ import annotations
import datetime as dt
import time
from selenium.common.exceptions import NoSuchWindowException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.page import press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, stop_from_small, tray_click, wait_for

SETTINGS = 'after = "nothing"\nreminder = false\n'
# The page told neither that it has the focus nor that it is shown: a system that says none of it, as #1955's may. Its
# timers stopped too: the page of the meeting recorded, when it is the one open, sees the end by itself, even hidden.
UNTOLD = ("clearInterval(pageLive); window.setInterval = () => 0;"
          " window.addEventListener('focus', (event) => { if (event.target === window) event.stopImmediatePropagation(); }, true);"
          " Object.defineProperty(document, 'hidden', { get: () => true });")
UNFOCUSED = "window.addEventListener('focus', (event) => { if (event.target === window) event.stopImmediatePropagation(); }, true);"
SAID = ("return { live: document.getElementById('record').classList.contains('live'), said: document.getElementById('record-said').textContent,"
        " meetings: document.querySelectorAll('#groups .session').length }")
# Each meeting listed: whether its row says it is being recorded.
UNDER_WAY = "return [...document.querySelectorAll('#groups .session')].map((row) => row.querySelector('.chip.live') !== null)"
RUNS = "const done = arguments[0]; window.__TAURI__.core.invoke('recording_now').then((now) => done(now.recording))"


def bar_shown(browser, main: str) -> str:
    """The compact bar in place of the full window, the driver on it."""
    press(browser, "small-link")
    wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
    small = next(handle for handle in browser.window_handles if handle != main)
    browser.switch_to.window(small)
    return small


def runs(browser) -> bool:
    return browser.execute_async_script(RUNS)


def held(browser, wanted: bool, seconds: float = 2) -> bool:
    """Whether the recording runs, or does not, as wanted for so long: a wrong press shows within the second."""
    return not wait_for(browser, lambda b: runs(b) != wanted, seconds)


def stopped_elsewhere(now: dt.datetime) -> None:
    """EY. #1955: after a stop from the compact bar, the full window shows no recording and lists the meeting, whether or
    not the system says it is shown or gives it the focus; « Arrêter » never starts a recording, « Enregistrer » never
    stops one, whatever the window shows. A recording it saw neither start nor end — a name being typed, the page
    hidden — is listed as soon as it may be, never under what is typed."""
    print("EY. a recording stopped from the bar: the full window says it and lists the meeting; a button asks only what it says (#1955)")
    at_rest = lambda b: b.execute_script(SAID) == {"live": False, "said": "Enregistrer", "meetings": 1}
    live = lambda b: b.execute_script(SAID)["live"]
    for way, page in (("the bar's button", None), ("a page asked by the bar", "#/meeting/2026-10-18_12-00")):
        meetings = WORK / f"elsewhere-{'page' if page else 'button'}"
        meetings.mkdir()
        with Window(meetings, "fr_FR.UTF-8", SETTINGS) as browser:
            main = browser.current_window_handle
            # From the tray, as from a call's offer: no press in the window, whose list, read again 1.2 s later, would hide the defect.
            tray_click("Démarrer")
            wait_for(browser, live, 8)
            browser.execute_script(UNTOLD)
            small = bar_shown(browser, main)
            wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 5)
            stop_from_small(browser)
            wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 8)
            browser.switch_to.window(main)
            before = browser.execute_script(SAID)
            check(f"back by {way}: hidden, the window still says the recording", before["live"], before)
            browser.switch_to.window(small)
            try:
                if page:
                    browser.execute_script("window.__TAURI__.core.invoke('full_window', { page: arguments[0] })", page)
                else:
                    press(browser, "small-full")
            except NoSuchWindowException:
                pass
            wait_for(browser, lambda b: len(b.window_handles) == 1, 5)
            browser.switch_to.window(main)
            wait_for(browser, at_rest, 5)
            check(f"back by {way}, neither shown nor focused as the page is told: no recording said, the meeting listed",
                  at_rest(browser), browser.execute_script(SAID))
    meetings = WORK / "elsewhere-pressed"
    meetings.mkdir()
    with Window(meetings, "fr_FR.UTF-8", SETTINGS) as browser:
        main = browser.current_window_handle
        # At rest, no meeting yet: both « Enregistrer » are there. The bar starts a recording the hidden window has not seen,
        # told nothing: hidden, it may still catch up by itself, and its button then says what runs.
        browser.execute_script(UNTOLD)
        bar_shown(browser, main)
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 8)
        for button in ("record", "empty-record"):
            browser.switch_to.window(main)
            # Past the half second in which two presses are one.
            time.sleep(0.7)
            said = browser.execute_script(f"const said = (() => {{ {SAID} }})(); document.getElementById(arguments[0]).click(); return said", button)
            kept = held(browser, True)
            # The first press has the header read again: the empty pane's own button always says « Enregistrer ».
            late = button == "empty-record" or not said["live"]
            check(f"« Enregistrer » ({button}) pressed in a window that has not seen the recording: it goes on", late and kept,
                  [said, kept, browser.execute_script(SAID)])
        wait_for(browser, live, 5)
        check("the window then says the recording under way", live(browser), browser.execute_script(SAID))
    meetings = WORK / "elsewhere-stopped"
    meetings.mkdir()
    with Window(meetings, "fr_FR.UTF-8", SETTINGS) as browser:
        main = browser.current_window_handle
        # Started from the tray, for the same reason; the bar stops it, and the hidden window, told nothing, still says it runs.
        tray_click("Démarrer")
        wait_for(browser, live, 8)
        browser.execute_script(UNTOLD)
        bar_shown(browser, main)
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 5)
        time.sleep(0.7)
        stop_from_small(browser)
        ended = wait_for(browser, lambda b: not runs(b), 8)
        time.sleep(0.7)
        browser.switch_to.window(main)
        # Read and pressed at once: what the button says is what is pressed.
        said = browser.execute_script(f"const said = (() => {{ {SAID} }})(); document.getElementById('record').click(); return said")
        kept = held(browser, False)
        check("« Arrêter » pressed in a window that has not seen the stop: no recording starts", ended and said["live"] and kept,
              [ended, said, kept, browser.execute_script(SAID)])
        wait_for(browser, at_rest, 5)
        check("the window then says it is over, and lists the meeting", at_rest(browser), browser.execute_script(SAID))
    meetings = WORK / "elsewhere-tray"
    meetings.mkdir()
    with Window(meetings, "fr_FR.UTF-8", SETTINGS) as browser:
        browser.execute_script(UNFOCUSED)
        started = tray_click("Démarrer") and wait_for(browser, live, 8)
        # The list read again at the start too: the meeting under way has its row, and the row says so (#1991).
        wait_for(browser, lambda b: b.execute_script(UNDER_WAY) == [True], 5)
        rows = browser.execute_script(UNDER_WAY)
        check("started from the tray, the window shown and never focused: the meeting under way listed, said to be recorded",
              started and live(browser) and rows == [True], [started, rows, browser.execute_script(SAID)])
        time.sleep(0.7)
        stopped = tray_click("Arrêter") and wait_for(browser, lambda b: not runs(b), 8)
        wait_for(browser, at_rest, 5)
        check("started and stopped from the tray, the window shown and never focused: the meeting listed with no gesture",
              started and stopped and at_rest(browser), [started, stopped, browser.execute_script(SAID)])
    listed = lambda count: lambda b: b.execute_script(SAID) == {"live": False, "said": "Enregistrer", "meetings": count}
    typed = "return document.activeElement?.id === 'naming' && document.activeElement.value.includes('Tape')"

    def recorded_from_the_tray(browser) -> bool:
        """Started then stopped from the tray, past the half second in which two presses are one."""
        time.sleep(0.7)
        started = tray_click("Démarrer") and wait_for(browser, runs, 8)
        time.sleep(1.5)
        return started and tray_click("Arrêter") and wait_for(browser, lambda b: not runs(b), 8)

    # A folder each: the capture's stand-in names every recording the same, and one more adds a meeting only once.
    for unseen in ("typed", "hidden"):
        meetings = WORK / f"elsewhere-unseen-{unseen}"
        old = meetings / "2026-10-28_14-00"
        session(old, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
        with Window(meetings, "fr_FR.UTF-8", SETTINGS) as browser:
            browser.execute_script(UNFOCUSED)
            wait_for(browser, listed(1), 8)
            if unseen == "typed":
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{old.name}")
                wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 10)
                press(browser, "rename")
                wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == "naming", 5)
                ActionChains(browser).send_keys("Tape").perform()
                done = recorded_from_the_tray(browser)
                # Two of the header's readings and more: the list is left as it is under the name being typed.
                time.sleep(4)
                under = [browser.execute_script(typed), browser.execute_script(SAID)["meetings"]]
                check("started and stopped from the tray while a name is typed: the field and what it holds stay, the list not read under it",
                      done and under == [True, 1], [done, under])
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                what = "the typing left after the stop: the meeting listed with no other gesture"
            else:
                browser.execute_script("window.away = true; Object.defineProperty(document, 'hidden', { get: () => window.away })")
                done = recorded_from_the_tray(browser)
                time.sleep(2)
                done = done and browser.execute_script(SAID)["meetings"] == 1
                browser.execute_script("window.away = false")
                what = "started and stopped while the page is hidden, then shown and never focused: the meeting listed with no gesture"
            wait_for(browser, listed(2), 5)
            check(what, done and listed(2)(browser), [done, browser.execute_script(SAID)])
