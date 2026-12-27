"""The window's e2e: trial (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import shutil
import time
import wave
from selenium.common.exceptions import NoSuchWindowException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import PRIMARIES, shot
from e2e.page import press, show_tab
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, record_pressed, session, tray_click, wait_for


def trial_over(now: dt.datetime) -> None:
    """AV. The trial over on a stand-in licence (PDR-0005, D83): no recording from the window, the
    small one or the tray; why and « Acheter Kitokey » said in the full window; every meeting still read, played, corrected and
    copied; bought while open, the next one records; a licence not read records, said once."""
    print("AV. the trial over: nothing recorded from the window, the small one or the tray, said in the full window with « Acheter Kitokey »; every meeting"
          " still read, played, corrected, copied; bought while open, the next records; not read, it records (D83)")
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()
    logs = WORK / "state" / "kitokey" / "logs"
    logged = lambda message: sum(f.read_text().count(f'"message":"{message}"') for f in logs.glob("shell.*.jsonl"))
    asked = WORK / "recorder-args"
    licence = WORK / "licence"
    # As the page holds it: the driver's text turns a space that does not break into a plain one.
    text = lambda browser, element_id: browser.execute_script("return document.getElementById(arguments[0]).textContent", element_id)
    over_fr = "Votre essai est terminé. Vos réunions restent à vous\u00a0: vous pouvez toujours les lire, les écouter et les exporter."
    over_en = "Your trial has ended. Your meetings stay yours: you can still read, play and export them."
    # Begun 30 days ago, ten meetings made here since: over.
    meetings = WORK / "trial-over"
    day = now - dt.timedelta(days=30)
    names = [(day + dt.timedelta(days=index + 1)).strftime("%Y-%m-%d_10-00") for index in range(10)]
    for index, name in enumerate(names):
        session(meetings / name, day + dt.timedelta(days=index + 1, hours=1), 10, {})
    (meetings / ".kitokey-trial").write_text(f"{int(day.timestamp())}\n")
    made = "".join(f"{name}\n" for name in names)
    (meetings / ".kitokey-trial-meetings").write_text(made)
    # The last one heard, its minutes written: read, played, corrected, copied.
    heard = meetings / names[-1]
    record = json.loads((heard / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (heard / "session.json").write_text(json.dumps(record))
    with wave.open(str(heard / "local.wav"), "wb") as written:
        written.setnchannels(1)
        written.setsampwidth(2)
        written.setframerate(48000)
        written.writeframes(bytes(2 * 48000 * 3))
    (heard / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    (heard / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.4,"end":1.2,"text":"Bonjour à tous."}\n'
        '{"type":"complete","duration":3.0}\n')
    (heard / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    licence.write_text("trial")
    refusals = logged("shell.recording_refused")
    window = Window(meetings, "fr_FR.UTF-8", 'reminder = false\nafter = "nothing"\n')
    window.env["KITOKEY_LICENCE"] = str(licence)
    with window as browser:
        asked.unlink(missing_ok=True)
        record_pressed(lambda: press(browser, "record"))
        said = wait_for(browser, lambda b: b.find_element(By.ID, "refused").is_displayed(), 5)
        time.sleep(1)
        check("from the window: nothing recorded, the button at rest, what stays said under it, as information, with « Acheter Kitokey » its primary action",
              said and not asked.exists() and "live" not in browser.find_element(By.ID, "record").get_attribute("class")
              and text(browser, "refused") == over_fr and browser.find_element(By.ID, "refused").get_attribute("role") == "status"
              and browser.find_element(By.ID, "buy").text == "Acheter Kitokey" and len([f for f in meetings.iterdir() if f.is_dir()]) == 10
              # Information, not a failure: the window's neutral note, never the red of an error; buying, its primary action.
              and browser.find_element(By.ID, "refused").get_attribute("class") == "note"
              and browser.execute_script(PRIMARIES) == ["buy"] and "secondary" in browser.find_element(By.ID, "record").get_attribute("class").split(),
              (text(browser, "refused"), asked.exists(), browser.execute_script(PRIMARIES), browser.find_element(By.ID, "record").get_attribute("class")))
        shot(browser, "d83-trial-over-fr")
        check("from the tray: nothing recorded either, the refusal logged each time",
              record_pressed(lambda: tray_click("Démarrer")) and wait_for(browser, lambda b: logged("shell.recording_refused") == refusals + 2, 5) and not asked.exists(),
              logged("shell.recording_refused") - refusals)
        # Every meeting still read, played, corrected and copied (PDR-0001).
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .lines .edit") and b.find_elements(By.ID, "play")
                 and b.find_elements(By.ID, "copy-minutes"), 10)
        check("a meeting is still read: its transcript and its minutes",
              "Bonjour à tous." in browser.find_element(By.CSS_SELECTOR, "#meeting .lines").get_attribute("textContent")
              and "Le budget est validé." in browser.find_element(By.CSS_SELECTOR, "#meeting .minutes").get_attribute("textContent"))
        browser.find_element(By.ID, "play").click()
        check("and played", wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('audio.track'); return !!a && !a.paused"), 10))
        browser.find_element(By.ID, "play").click()
        show_tab(browser, "transcript")
        browser.find_element(By.CSS_SELECTOR, "#meeting .lines .edit").click()
        wait_for(browser, lambda b: b.execute_script("return document.activeElement.id") == "correcting", 2)
        keys(browser, Keys.END, " Et à toutes.", Keys.ENTER)
        check("and corrected", wait_for(browser, lambda b: "Et à toutes." in (heard / "transcript.jsonl").read_text(), 3))
        browser.execute_script("window.__copied = []; Object.defineProperty(navigator, 'clipboard', {configurable: true,"
                               " value: {writeText: (text) => (window.__copied.push(text), Promise.resolve())}})")
        press(browser, "copy-minutes")
        check("and its minutes copied", wait_for(browser, lambda b: "Le budget est validé." in "".join(b.execute_script("return window.__copied")), 3))
        purchases = logged("shell.purchase_asked")
        # Clicked from the page's own script: whether the button is disabled is read before the
        # command can answer.
        pending = browser.execute_script("const buy = document.getElementById('buy'); buy.click(); return buy.disabled")
        check("« Acheter Kitokey » is disabled while the purchase is asked: one purchase at a time", pending is True, pending)
        check("« Acheter Kitokey » asks the purchase — the stand-in's, said in the log —; not bought, the refusal stays",
              wait_for(browser, lambda b: logged("shell.purchase_asked") == purchases + 1, 5) and browser.find_element(By.ID, "refused").is_displayed())
        check("the purchase answered, « Acheter Kitokey » is enabled again",
              wait_for(browser, lambda b: not b.find_element(By.ID, "buy").get_property("disabled"), 5))
        ActionChains(browser).move_to_element(browser.find_element(By.ID, "buy")).click_and_hold().pause(1.7).release().perform()
        check("« Acheter Kitokey » pressed while the header is read again: the purchase asked",
              wait_for(browser, lambda b: logged("shell.purchase_asked") == purchases + 2, 5), logged("shell.purchase_asked") - purchases)
        wait_for(browser, lambda b: not b.find_element(By.ID, "buy").get_property("disabled"), 5)
        # From the small window: it has no room to say why; the full window comes in its place and says it.
        main = browser.current_window_handle
        press(browser, "small-link")
        wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
        browser.switch_to.window([h for h in browser.window_handles if h != main][0])
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-record"))
        try:
            record_pressed(lambda: browser.find_element(By.ID, "small-record").click())
        except NoSuchWindowException:
            pass  # the small window goes with the click
        replaced = wait_for(browser, lambda b: len(b.window_handles) == 1, 5)
        browser.switch_to.window(browser.window_handles[0])
        said = wait_for(browser, lambda b: b.find_element(By.ID, "refused").is_displayed(), 5)
        check("from the small window: nothing recorded, the full window in its place says why, with « Acheter Kitokey »",
              replaced and said and not asked.exists() and text(browser, "refused") == over_fr, (browser.window_handles, asked.exists()))
        # Bought in the Store's dialog — the stand-in's turn —: « Acheter Kitokey » reads the licence
        # again once the purchase is answered, and the refusal goes, nothing recorded.
        licence.write_text("bought")
        press(browser, "buy")
        check("« Acheter Kitokey », the purchase answered: the licence read again, the refusal gone, nothing recorded",
              wait_for(browser, lambda b: not b.find_element(By.ID, "refused").is_displayed(), 5)
              and not browser.find_element(By.ID, "buy").is_displayed() and not asked.exists())
        # Bought while Kitokey is open: the next recording records, no restart.
        record_pressed(lambda: press(browser, "record"))
        recorded = wait_for(browser, lambda b: "live" in b.find_element(By.ID, "record").get_attribute("class") and asked.exists(), 5)
        check("bought while open: the next recording records, nothing said of the trial any more",
              recorded and not browser.find_element(By.ID, "refused").is_displayed() and not browser.find_element(By.ID, "buy").is_displayed()
              and browser.execute_script(PRIMARIES) == ["record"], browser.execute_script(PRIMARIES))
        time.sleep(1)
        record_pressed(lambda: press(browser, "record"))
        wait_for(browser, lambda b: "live" not in b.find_element(By.ID, "record").get_attribute("class"), 5)
        check("bought, a meeting is not counted for the trial", (meetings / ".kitokey-trial-meetings").read_text() == made)
    licence.write_text("trial")
    window = Window(meetings, "en_GB.UTF-8", 'reminder = false\nafter = "nothing"\n')
    window.env["KITOKEY_LICENCE"] = str(licence)
    with window as browser:
        asked.unlink(missing_ok=True)
        record_pressed(lambda: press(browser, "record"))
        said = wait_for(browser, lambda b: b.find_element(By.ID, "refused").is_displayed(), 5)
        check("in English: why, and « Buy Kitokey »", said and not asked.exists() and text(browser, "refused") == over_en
              and browser.find_element(By.ID, "buy").text == "Buy Kitokey", text(browser, "refused"))
        shot(browser, "d83-trial-over-en")
        # A licence that cannot be read: it records, each time, said once in the log.
        licence.write_text("unread")
        unread = logged("shell.licence_unread")
        for _ in range(2):
            asked.unlink(missing_ok=True)
            record_pressed(lambda: press(browser, "record"))
            recorded = wait_for(browser, lambda b: "live" in b.find_element(By.ID, "record").get_attribute("class") and asked.exists(), 5)
            time.sleep(1)
            record_pressed(lambda: press(browser, "record"))
            wait_for(browser, lambda b: "live" not in b.find_element(By.ID, "record").get_attribute("class"), 5)
            check("a licence that cannot be read records", recorded)
        time.sleep(1)
        check("and is said once in the log", logged("shell.licence_unread") == unread + 1, logged("shell.licence_unread") - unread)
    # A trial just begun: its day kept at the start, each recording counted as made here.
    begun = WORK / "trial-begun"
    begun.mkdir()
    licence.write_text("trial")
    window = Window(begun, "fr_FR.UTF-8", 'reminder = false\nafter = "nothing"\n')
    window.env["KITOKEY_LICENCE"] = str(licence)
    with window as browser:
        check("the first start on a trial licence keeps its day", wait_for(browser, lambda b: (begun / ".kitokey-trial").is_file(), 5))
        record_pressed(lambda: press(browser, "record"))
        wait_for(browser, lambda b: "live" in b.find_element(By.ID, "record").get_attribute("class"), 5)
        counted = wait_for(browser, lambda b: (begun / ".kitokey-trial-meetings").is_file()
                           and (begun / ".kitokey-trial-meetings").read_text() == "2026-10-18_12-00\n", 5)
        check("a trial not over records, the meeting counted as made here", counted and not browser.find_element(By.ID, "refused").is_displayed())
        # The limit reached while it records: never cut, and its stop is no start to judge.
        shutil.copy(meetings / ".kitokey-trial", begun / ".kitokey-trial")
        for name in names:
            shutil.copytree(meetings / name, begun / name)
        with open(begun / ".kitokey-trial-meetings", "a") as kept:
            kept.write(made)
        time.sleep(2)
        check("a recording in progress when the limit is reached is not cut", "live" in browser.find_element(By.ID, "record").get_attribute("class")
              and '"stopped"' not in (begun / "2026-10-18_12-00" / "session.json").read_text())
        record_pressed(lambda: press(browser, "record"))
        stopped = wait_for(browser, lambda b: "live" not in b.find_element(By.ID, "record").get_attribute("class")
                           and '"stopped"' in (begun / "2026-10-18_12-00" / "session.json").read_text(), 5)
        check("and it stops as asked", stopped and not browser.find_element(By.ID, "refused").is_displayed())


def trial_left(now: dt.datetime) -> None:
    """AW. Settings on a trial licence say what is left of it, in days and in meetings (PDR-0005, D83):
    the 14 days and the 10 meetings whole at its first start, each in its number, the days alone once 10
    meetings are made, the meetings alone once the days have passed; nothing once it is over, nor on a
    licence bought, not active, not read or not from the Store."""
    print("AW. Settings on a trial licence say what is left of it, in days and in meetings; nothing when over, bought or outside the Store (D83)")
    licence = WORK / "licence-left"
    meetings = WORK / "trial-left"
    meetings.mkdir()
    # Ten meetings in the folder, an hour ago: those named in the list of meetings made here count.
    names = [f"left-{index}" for index in range(10)]
    for name in names:
        session(meetings / name, now - dt.timedelta(hours=1), 10, {})

    def kept(past: dt.timedelta, count: int) -> None:
        """The trial begun `past` ago, the first `count` meetings made here."""
        (meetings / ".kitokey-trial").write_text(f"{int((now - past).timestamp())}\n")
        (meetings / ".kitokey-trial-meetings").write_text("".join(f"{name}\n" for name in names[:count]))

    def line(browser) -> list[str] | None:
        """Settings drawn anew, as the window does when it comes back: the trial's line, its name and what it says."""
        browser.execute_script("document.getElementById('settings').replaceChildren(); window.dispatchEvent(new Event('focus'))")
        wait_for(browser, lambda b: b.find_elements(By.ID, "sessions"), 5)
        # As the page holds it: the driver's text turns a space that does not break into a plain one.
        return browser.execute_script("const t = document.getElementById('trial-left');"
                                      " return t ? [t.querySelector('.name').textContent, t.querySelector('.says').textContent] : null")

    both_fr = " ; l’essai se termine quand les deux sont épuisés."
    both_en = ". The trial ends when both run out."
    licence.write_text("trial")
    window = Window(meetings, "fr_FR.UTF-8", 'reminder = false\nafter = "nothing"\n')
    window.env["KITOKEY_LICENCE"] = str(licence)
    with window as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: (meetings / ".kitokey-trial").is_file(), 5)
        browser.execute_script("location.hash = '#/settings/general'")
        said = line(browser)
        first = browser.execute_script("return document.querySelector('#settings > section')?.id")
        # One line in a card as the model's state is, never a card stretched below it.
        tall = browser.execute_script("return document.getElementById('trial-left').getBoundingClientRect().height")
        check("at its first start: the 14 days whole and the 10 meetings, the first thing Settings say, on one card no taller than its words",
              said == ["Essai gratuit", f"Il reste 14 jours et 10 réunions{both_fr}"] and first == "trial-left" and tall < 140, (said, first, tall))
        shot(browser, "d83-trial-left-fr")
        kept(dt.timedelta(days=13, hours=1), 9)
        said = line(browser)
        check("a day begun and one meeting left: each in the singular", said == ["Essai gratuit", f"Il reste 1 jour et 1 réunion{both_fr}"], said)
        kept(dt.timedelta(days=13, hours=1), 10)
        said = line(browser)
        check("ten meetings made, days left: the days alone", said == ["Essai gratuit", "Il reste 1 jour."], said)
        kept(dt.timedelta(days=30), 3)
        said = line(browser)
        check("the days past, meetings left: the meetings alone", said == ["Essai gratuit", "Il reste 7 réunions."], said)
        kept(dt.timedelta(days=30), 10)
        said = line(browser)
        check("over: nothing said of what is left", said is None, said)
        kept(dt.timedelta(days=3, hours=1), 3)
        said = line(browser)
        check("days and meetings left, in the plural", said == ["Essai gratuit", f"Il reste 11 jours et 7 réunions{both_fr}"], said)
        for word in ["bought", "inactive", "none", "unread"]:
            licence.write_text(word)
            said = line(browser)
            check(f"a licence {word}: nothing said of a trial", said is None, said)
        licence.write_text("trial")
        said = line(browser)
        check("a trial licence again: said again", said == ["Essai gratuit", f"Il reste 11 jours et 7 réunions{both_fr}"], said)
    window = Window(meetings, "en_GB.UTF-8", 'reminder = false\nafter = "nothing"\n')
    window.env["KITOKEY_LICENCE"] = str(licence)
    with window as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = '#/settings'")
        said = line(browser)
        check("in English: days and meetings left", said == ["Free trial", f"11 days and 7 meetings left{both_en}"], said)
        shot(browser, "d83-trial-left-en")
        kept(dt.timedelta(days=13, hours=1), 9)
        said = line(browser)
        check("in English, in the singular", said == ["Free trial", f"1 day and 1 meeting left{both_en}"], said)
        kept(dt.timedelta(days=3, hours=1), 10)
        said = line(browser)
        check("in English, the days alone", said == ["Free trial", "11 days left."], said)
        kept(dt.timedelta(days=30), 9)
        said = line(browser)
        check("in English, the meetings alone", said == ["Free trial", "1 meeting left."], said)
        licence.write_text("none")
        said = line(browser)
        check("in English, outside the Store: nothing said of a trial", said is None, said)
