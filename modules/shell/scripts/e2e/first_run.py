"""The window's e2e: first_run (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import shutil
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import LESS_MOTION, axe_violations, empty_led, rings_in, shot, shot_themed, tokens
from e2e.page import press
from e2e.report import check
from e2e.standins import PICTURE, WORK, picture
from e2e.window import Window, asking_less_motion, wait_for


def first_read_said(browser, ids, expected, got) -> None:
    """#965: the assistant's buttons read empty twice in 30 attests. Measured (s965de): the card at opacity exactly 0,
    its fade's first frame, where WebKitWebDriver's `.text` is '' though the text is there. A first read other than
    expected is said, with the page's state just after and a second read a second later, so that a cause other than
    that one would show; the check itself waits for the text, bounded, and judges what is then read."""
    if got == expected:
        return
    state = ("const w = document.getElementById('welcome'), c = document.querySelector('.welcome');"
             " const r = c ? c.getBoundingClientRect() : null;"
             " return {welcome_hidden: w ? w.hidden : 'absent', card: r ? [Math.round(r.width), Math.round(r.height)] : 'absent',"
             " opacity: c ? getComputedStyle(c).opacity : null, display: c ? getComputedStyle(c).display : null,"
             " buttons: arguments[0].map((id) => { const b = document.getElementById(id); return b ? [b.isConnected, b.textContent,"
             " b.getClientRects().length] : 'absent'; })}")
    now = browser.execute_script(state, list(ids))
    time.sleep(1)
    later = [browser.find_element(By.ID, i).text for i in ids]
    print(f"  #965  first read {got}, a second later {later}; the page just after the first read: {now}")


# Under less motion asked (SC 2.3.3), the first run's two pictures drawn by the window's own functions — screen (1)'s
# « Direction 1 » (`emptyPicture`, D228) and the ready one (`firstPicture`): nothing of them moves. Expected: [[], []].
STILL_PICTURES = ("const made = [emptyPicture(), firstPicture()];"
                  " const box = document.createElement('div'); box.append(...made); document.body.append(box);"
                  " const moving = made.map((m) => [...m.querySelectorAll('*')].filter((e) => getComputedStyle(e).animationName !== 'none')"
                  ".map((e) => e.getAttribute('class')).concat(m.getAnimations({ subtree: true }).map((a) => a.animationName)));"
                  " box.remove(); return moving")


def first_run_ready(now: dt.datetime) -> None:
    """CU. D126, the first run's third screen (mock-up 1c): once the assistant is answered, the window's empty
    pane says « Prêt. Enregistrez votre premier appel. » and what Kitokey does in one sentence, beside the
    shortcut, « Enregistrer » and « Essayer sur un exemple », the sidebar's record button the window's one primary
    action — its sidebar there, so that nothing is a
    dead end. Each gesture does what it says: the example opens its meeting, « Enregistrer » records. Started
    again later, the empty pane says what it said before. In both languages and themes, axe clean. Its
    picture before « Prêt », as the other two screens have theirs (D126 3c)."""
    print("CU. the first run ends on « Prêt. Enregistrez votre premier appel. », record or try the example (D126)")
    pane = ("return document.getElementById('empty').hidden ? null : [document.getElementById('none').textContent,"
            " document.getElementById('none-do').textContent, document.getElementById('empty-record').textContent,"
            " document.getElementById('empty-example').textContent,"
            " [...document.querySelectorAll('#empty .button.primary')].filter((b) => b.offsetParent).length]")
    # No disk path in a published shot (the decider, 2026-11-27): the bench's folder shown by its name alone.
    neutral = ("const f = document.getElementById('empty-folder');"
               " if (f) f.textContent = f.textContent.replace(/(dans|in) .*$/, '$1 Kitokey.')")
    for language, texts, example_opens in (
        ("fr_FR.UTF-8", ["Prêt. Enregistrez votre premier appel.",
                         "Kitokey écoute votre micro et le son de l’appel, puis écrit le compte rendu.",
                         "Enregistrer", "Essayer sur un exemple", 1], True),
        ("en_US.UTF-8", ["Ready. Record your first call.",
                         "Kitokey listens to your microphone and the call’s sound, then writes the summary.",
                         "Record", "Try it on an example", 1], False),
    ):
        short = language[:2]
        meetings = WORK / f"ready-{short}"
        meetings.mkdir()
        window = Window(meetings, language, small=True, welcomed=False, args=())
        window.env.update(XDG_DATA_HOME=str(WORK / f"data-ready-{short}"), KITOKEY_SPEECH=str(WORK / "nowhere"))
        with window as browser:
            asked = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
            check(f"{short}: not welcomed, the first run opens on its first screen", asked)
            # Screens (1) and (2) left by « Continue » (CV holds them).
            press(browser, "first-next")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-sound #first-next"), 10)
            press(browser, "first-next")
            shown = wait_for(browser, lambda b: b.execute_script(pane) == texts, 10)
            check(f"{short}: answered, the first run ends on its third screen: ready, what Kitokey does, « Enregistrer », the example; one primary action in the pane (D150)",
                  shown, browser.execute_script(pane))
            empty_led(browser, f"{short}: (3) the first run's end")
            rings = rings_in(browser, "#empty")
            check(f"{short}: (3) every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            drawn = browser.execute_script(PICTURE, "#empty")
            check(f"{short}: (3) v5's picture of the recording bar into a summary, before « Prêt », hidden from a screen reader, its tokens' colours, its motion over within 5 s",
                  drawn == picture(3), drawn)
            check(f"{short}: (3) the ready pane keeps the first run's picture, not the empty pane's (D163, D126 3c)",
                  browser.execute_script("return document.querySelector('#empty svg.empty-picture') === null"))
            # The same node after the list is drawn again: its motion is not started over (nora, #1372).
            browser.execute_script("document.querySelector('#empty svg.illus').dataset.mark = 'kept'; return refresh()")
            kept = browser.execute_script("return document.querySelector('#empty svg.illus')?.dataset.mark ?? null")
            check(f"{short}: (3) the list drawn again, the same picture kept, its motion not started over", kept == "kept", kept)
            check(f"{short}: the third screen keeps the sidebar: nothing is a dead end",
                  browser.find_element(By.ID, "sidebar").is_displayed() and browser.find_element(By.ID, "settings-link").is_displayed())
            # axe in each theme, its colours put on the page where the desktop shows the other one (as shot_themed does).
            for theme in ("light", "dark"):
                forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
                if forced:
                    browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                    time.sleep(0.3)
                violations = axe_violations(browser)
                check(f"{short}, {theme}: the third screen has no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
                browser.execute_script(neutral)
                shot(browser, f"d126-ready-{short}-{theme}")
                if forced:
                    browser.execute_script("document.documentElement.style.cssText = ''")
            if example_opens:
                # From « Enregistrer », Tab reaches the example, and Enter starts it (D171, criterion 2; WCAG 2.1.1, 2.4.3).
                browser.execute_script("document.getElementById('empty-record').focus()")
                ActionChains(browser).send_keys(Keys.TAB).perform()
                next_stop = browser.execute_script("return document.activeElement?.id")
                check("(3) Tab from « Enregistrer »: the example's button is the next stop (D171, criterion 2)", next_stop == "empty-example", next_stop)
                if next_stop == "empty-example":
                    ActionChains(browser).send_keys(Keys.ENTER).perform()
                else:
                    press(browser, "empty-example")
                opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/meeting/example-fr", 10)
                check("« Essayer sur un exemple », Enter pressed on it: the example placed, its meeting's page opened (D171, criterion 2)",
                      opened and (meetings / "example-fr" / "session.json").is_file(), browser.execute_script("return location.hash"))
                # A meeting there, then gone again in the same session: the first run is over, the ordinary words come back.
                wait_for(browser, lambda b: (meetings / "example-fr" / "minutes.md").is_file(), 20)
                shutil.rmtree(meetings / "example-fr")
                browser.execute_script("location.hash = '#/'; refresh()")
                plain = wait_for(browser, lambda b: (b.execute_script(pane) or [None])[0] not in (None, texts[0]), 10)
                check("a meeting there once, then gone in the same session: the empty window says its ordinary words, no longer ready",
                      plain, browser.execute_script(pane))
                gone = browser.execute_script("return document.querySelector('#empty svg.illus') === null")
                check("no longer ready: screen (3)'s picture gone from the empty pane", gone)
            else:
                press(browser, "empty-record")
                live = wait_for(browser, lambda b: b.execute_script("return document.getElementById('record').classList.contains('live')"), 10)
                check("« Record »: a recording starts", live)
        if example_opens:
            # Asking for less motion: the third screen the same, nothing of it moving (its shots, light and dark).
            still = meetings.parent / f"ready-{short}-still"
            still.mkdir()
            window = asking_less_motion(Window(still, language, small=True, welcomed=False, args=()))
            window.env.update(XDG_DATA_HOME=str(WORK / f"data-ready-{short}-still"), KITOKEY_SPEECH=str(WORK / "nowhere"))
            with window as browser:
                wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
                press(browser, "first-next")
                wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-sound #first-next"), 10)
                press(browser, "first-next")
                shown = wait_for(browser, lambda b: b.execute_script(pane) == texts, 10)
                check(f"{short}, less motion asked: the same third screen", shown and browser.execute_script(LESS_MOTION),
                      (browser.execute_script(pane), browser.execute_script(LESS_MOTION)))
                still_pictures = browser.execute_script(STILL_PICTURES)
                check(f"{short}, less motion asked: the first run's two pictures still (WCAG 2.2 SC 2.3.3)",
                      still_pictures == [[], []], still_pictures)
                for theme in ("light", "dark"):
                    browser.execute_script(neutral)
                    shot_themed(browser, f"d126-ready-{short}-still-{theme}", theme)
        if not example_opens:
            # Started again, welcomed, still no meeting: the empty pane says what it says outside a first run.
            (meetings / "ready").mkdir()
            window = Window(meetings / "ready", language)
            window.env.update(XDG_DATA_HOME=str(WORK / f"data-ready-{short}"), KITOKEY_SPEECH=str(WORK / "nowhere"))
            with window as browser:
                drawn = wait_for(browser, lambda b: b.execute_script(pane) is not None, 10)
                said = browser.execute_script(pane)
                check(f"{short}: started again, welcomed: the empty pane is the ordinary one, « Record » not said ready",
                      drawn and said[0] != texts[0] and said[2] != texts[2], said)
