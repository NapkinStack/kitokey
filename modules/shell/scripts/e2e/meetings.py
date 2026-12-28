"""The window's e2e: meetings (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import re
import shutil
import time
import wave
from pathlib import Path
from urllib.parse import unquote
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import GROUND, shot
from e2e.page import group, press, rows, week_of
from e2e.report import check, page_said
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def meetings_by_week(now) -> None:
    """The meetings by week, what each holds and weighs, in French."""
    sessions = WORK / "sessions"
    # Sessions this week, last week, earlier this month when there is room for one, two months
    # ago; one whose start is written with an offset of hours alone; one whose start is no instant.
    this, last, months = now - dt.timedelta(seconds=30), now - dt.timedelta(days=7), now - dt.timedelta(days=61)
    earlier = (week_of(now) - dt.timedelta(days=8)).replace(hour=12)
    hours_only = (now - dt.timedelta(days=3)).astimezone(dt.timezone(dt.timedelta(hours=2)))
    session(
        sessions / "a", last, 42, {"me.wav": 100_000_000, "others.wav": 100_000_000, "transcript.jsonl": 7000, "minutes.md": 500}, "v1"
    )
    session(sessions / "b", this, None, {"local.wav": 2000})
    session(sessions / "c", months, 35, {"transcript.jsonl": 3000})
    session(sessions / "e", earlier, 20, {"transcript.jsonl": 1000})
    session(sessions / "f", hours_only, 10, {"local.wav": 999_999})
    record = json.loads((sessions / "f" / "session.json").read_text())
    for key in ("started", "stopped"):
        record[key] = record[key].replace("+02:00", "+02")
    (sessions / "f" / "session.json").write_text(json.dumps(record))
    (sessions / "g").mkdir(parents=True)
    (sessions / "g" / "session.json").write_text(json.dumps({"contract": "session-audio/v2", "started": "yesterday", "tracks": {}}))
    (sessions / "not-a-session").mkdir()
    expected = sorted(
        [
            (this, "Interrompu"),
            (last, "42 min|Compte rendu|Transcription"),
            (months, "35 min|Transcription|Audio supprimé"),
            (earlier, "20 min|Transcription|Audio supprimé"),
            (hours_only, "10 min"),
        ],
        key=lambda pair: pair[0],
        reverse=True,
    )
    expected = [(group(day.astimezone(), now), holds) for day, holds in expected]
    expected.append(("Sans date", "Interrompu|Audio supprimé"))

    with Window(sessions, "fr_FR.UTF-8") as browser:
        check("the sidebar is named in French", browser.find_element(By.ID, "sidebar").get_attribute("aria-label") == "Réunions")
        lang = browser.execute_script("return document.documentElement.lang")
        check("the page says it is in French", lang == "fr", lang)
        sections = browser.find_element(By.TAG_NAME, "nav").get_attribute("aria-label")
        check("its sections are named in French for a screen reader", sections == "Navigation", sections)
        listed = rows(browser)
        shot(browser, "1-sessions")
        granted = browser.find_element(By.ID, "record").get_attribute("title")
        check("the shortcut is said as a person reads it, in the recording's tooltip, never in GTK's notation (#312, D89)",
              granted.startswith("Enregistrer (") and "<" not in granted and "Press" not in granted, granted)
        # The header's gesture, as the board has it — never pressed here: no recorder is played.
        said = browser.find_element(By.ID, "record").text
        check("the header offers to start a recording", said == "Enregistrer", said)
        # Compact rows (D89, boards 2 and 4): no relief; what each holds an icon, its word its name and tooltip.
        drawn = browser.execute_script(
            "return [document.querySelectorAll('#groups .relief').length, [...document.querySelectorAll('#groups .mark')].map(m =>"
            " [m.getAttribute('role'), m.title === m.getAttribute('aria-label'), m.textContent, m.querySelectorAll('svg.glyph').length])]")
        check("the list's rows: no relief, each mark an icon named, its tooltip its name (D89)", drawn[0] == 0 and drawn[1]
              and all(mark == ["img", True, "", 1] for mark in drawn[1]), drawn)
        # A meeting with its audio and no transcript offers one — never asked here: no engine is played.
        browser.execute_script("location.hash = '#/meeting/f'")
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "make-transcript"), 5)
        check("a meeting without its transcript offers it on its page", offered)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        check(
            "every session, newest first, each under its week; the one with no readable day last",
            [(heading, holds) for heading, _, holds in listed] == expected,
            listed,
        )
        check("a session with no readable day is named by its folder", listed[-1][1] == "g", listed[-1])
        total = browser.find_element(By.ID, "weight").text
        # No bar under it (#775): it showed the audio against the text, and read as a disk full.
        check("what they weigh, on one line, no bar under it (#775)", total == "201 Mo · 6 réunions" and not browser.find_elements(By.ID, "bar"), total)
        # The theme is the system's: the page's ground is that of the theme the system shows.
        dark = browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
        ground = browser.execute_script("return getComputedStyle(document.body).backgroundColor")
        check(f"the ground of the system's {'dark' if dark else 'light'} theme", ground == GROUND["dark" if dark else "light"], ground)
        # Every action from the keyboard: the first stop of Tab is the section's link.
        browser.find_element(By.TAG_NAME, "body").send_keys(Keys.TAB)
        focused = browser.execute_script("return document.activeElement.id")
        check("Tab reaches the window's first action, in the sidebar: the button that folds it (D61)", focused == "fold", focused)
        # A session recorded meanwhile is shown when the window comes forward again.
        session(sessions / "d", now - dt.timedelta(minutes=5), 3, {"local.wav": 1000, "remote.wav": 1000})
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        came = wait_for(browser, lambda b: len(rows(b)) == 7)
        check("a new session is listed when the window comes forward", came, rows(browser))


def space_freed(now) -> None:
    """Freeing space: the audio alone or the whole meeting, to the trash."""
    roomy = WORK / "roomy"
    now = dt.datetime.now().astimezone()
    session(roomy / "light", now - dt.timedelta(days=40), 10, {"local.wav": 1_000_000, "transcript.jsonl": 100})
    session(roomy / "heavy", now - dt.timedelta(days=2), 60, {"local.wav": 5_000_000, "derived/local.wav": 1_000_000, "transcript.jsonl": 100})
    session(roomy / "old", now - dt.timedelta(days=60), 30, {"local.wav": 3_000_000, "minutes.md": 50})
    with Window(roomy, "fr_FR.UTF-8") as browser:
        offered = browser.find_element(By.ID, "free-link").get_attribute("aria-label")
        check("the weights offer to free space", offered == "Faire de la place", offered)
        browser.find_element(By.ID, "free-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "free-do"))
        shot(browser, "3-free")
        weighs = [w.text for w in browser.find_elements(By.CSS_SELECTOR, "#free .weighs")]
        check("the heaviest first, by their audio", weighs == ["6 Mo", "3 Mo", "1 Mo"], weighs)
        check("nothing is freed before a choice", not browser.find_element(By.ID, "free-do").is_enabled())
        browser.find_element(By.ID, "free-older").click()
        check("the page drawn again, the focus stays where the keyboard left it", browser.execute_script("return document.activeElement.id") == "free-older")
        browser.find_element(By.CSS_SELECTOR, "#free .freeable input[value=heavy]").click()
        browser.find_element(By.CSS_SELECTOR, "#free .freeable input[value=heavy]").click()
        check("on a meeting's box too", browser.execute_script("return document.activeElement.value") == "heavy", browser.execute_script("return document.activeElement.outerHTML"))
        ticked = browser.execute_script("return [...document.querySelectorAll('#free .freeable input:checked')].map(i => i.value)")
        check("those older than 30 days are ticked at once", sorted(ticked) == ["light", "old"], ticked)
        said = browser.find_element(By.CSS_SELECTOR, "#free .free-total").text
        check("what will be freed is said before anything is done", "2 réunions" in said and "corbeille" in said, said)
        browser.find_element(By.ID, "free-do").click()
        gone = wait_for(browser, lambda b: not (roomy / "old" / "local.wav").exists() and not (roomy / "light" / "local.wav").exists(), 10)
        trash = WORK / "data" / "Trash" / "files"
        # Read by where each came from, never by the name the trash gives it: a second « local.wav » is renamed as the system likes.
        notes = {n.stem: re.search(r"^Path=(.*)$", n.read_text(), re.M)[1] for n in (trash.parent / "info").glob("*.trashinfo")}
        came = sorted(unquote(path) for name, path in notes.items() if (trash / name).is_file() and unquote(path).startswith(f"{roomy}/"))
        check(
            "their audio alone goes to the trash; transcript and minutes stay",
            gone and (roomy / "light" / "transcript.jsonl").exists() and (roomy / "old" / "minutes.md").exists()
            and (roomy / "heavy" / "local.wav").exists() and came == [str(roomy / name / "local.wav") for name in ("light", "old")],
            came,
        )
        # The whole meeting: its folder, to the trash.
        # The page is drawn again after each gesture: each is found afresh.
        time.sleep(1)
        browser.execute_script("document.querySelector('#free input[name=free-what][value=true]').click()")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#free .freeable input[value=heavy]"))
        browser.execute_script("document.querySelector('#free .freeable input[value=heavy]').click()")
        button = browser.find_element(By.ID, "free-do")
        check("the whole meeting is said as such", button.text == "Mettre les réunions à la corbeille", button.text)
        button.click()
        whole = wait_for(browser, lambda b: not (roomy / "heavy").exists(), 10)
        check("the whole meeting's folder goes to the trash", whole and (trash / "heavy").is_dir(), sorted(p.name for p in trash.glob("*")))
        browser.execute_script("location.hash = '#/'")
        listed = wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 2, 5)
        check("a meeting whose audio was freed is still listed; the whole one is not", listed)


def meetings_in_english(now) -> None:
    """The window in English, and a folder with no session."""
    empty = WORK / "empty"
    empty.mkdir()
    with Window(empty, "en_GB.UTF-8") as browser:
        said = [browser.find_element(By.ID, i).text for i in ("none", "empty-folder")]
        check("an empty folder is said on a line of its own, the meetings staying on this computer, no path (#775, D150)", said == ["No meeting yet.", "Your meetings stay on this computer."], said)
        # Unreadable, said in English from the home too (#1304), then read again once given back.
        empty.chmod(0)
        try:
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            none = lambda b: b.find_element(By.ID, "none").text  # noqa: E731
            unread = wait_for(browser, lambda b: none(b) == "Can’t read the meetings in Home folder / empty.", 10)
            check("an unreadable folder is said, in English, from the home (#1304)", unread, none(browser))
        finally:
            empty.chmod(0o755)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        wait_for(browser, lambda b: b.find_element(By.ID, "none").text == "No meeting yet.", 10)
        check("the sidebar is named in English", browser.find_element(By.ID, "sidebar").get_attribute("aria-label") == "Meetings")
        lang = browser.execute_script("return document.documentElement.lang")
        check("the page says it is in English", lang == "en", lang)
        sections = browser.find_element(By.TAG_NAME, "nav").get_attribute("aria-label")
        check("its sections are named in English for a screen reader", sections == "Navigation", sections)
        check("no weight is shown for nothing", not browser.find_element(By.ID, "weight").is_displayed())
        # One meeting is one, not "1 meetings".
        session(empty / "one", now - dt.timedelta(hours=2), 10, {"local.wav": 3000})
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        wait_for(browser, lambda b: b.find_element(By.ID, "weight").is_displayed())
        one = browser.find_element(By.ID, "taken").text
        check("one meeting is said in the singular", one == "1 meeting", one)
        # A failure of the page's own, thrown and rejected: logged by the shell (declared in the
        # manifest), its kind and where — never its sentence.
        browser.execute_script(
            "class ScenarioI extends Error { name = 'ScenarioI' }"
            " setTimeout(() => { throw new ScenarioI('Réunion avec Paul-Scenario') });"
            " setTimeout(() => Promise.reject(new ScenarioI('Réunion avec Paul-Scenario')))")
        logs = WORK / "state" / "kitokey" / "logs"
        logged = lambda: "".join(p.read_text() for p in logs.glob("shell.*.jsonl")).count('"shell.page_failed"')
        wait_for(browser, lambda b: logged() >= 2, 10)
        text = "".join(p.read_text() for p in logs.glob("shell.*.jsonl"))
        check("the page's failures reach the log, never their sentence", logged() >= 2 and "Paul-Scenario" not in text)
        # What the notification plugin's own script asks at each page's start is answered: refused,
        # it failed every page, a rejection nobody catches.
        asked = browser.execute_async_script(
            "const done = arguments[arguments.length - 1];"
            " window.__TAURI_INTERNALS__.invoke('plugin:notification|is_permission_granted')"
            ".then(() => done('answered'), (why) => done('refused: ' + why))")
        check("the notification plugin's question at a page's start is answered", asked == "answered", asked)


def left_tracks_kept(now: dt.datetime) -> None:
    """EX. A track a recording left as WAV is kept as FLAC once nothing else is under way, nothing asked nor shown (D278,
    #1215): the meeting still plays, is transcribed again and exported. What starts meanwhile goes first, a deletion too."""
    print("EX. a track left as WAV is kept as FLAC when Kitokey has nothing else to do; a recording and a deletion go first (D278)")
    example = Path(__file__).resolve().parents[2] / "ui" / "example" / "fr"
    folders = {name: WORK / f"left-{name}" / "2026-11-26_10-00" for name in ("kept", "recorded", "after", "freed")}
    keeps, slow, runs, told = (WORK / name for name in ("keeps", "keep-slow", "keep-runs", "keep-told"))
    lines = lambda file: file.read_text().splitlines() if file.is_file() else []
    model = WORK / "left-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = f'after = "nothing"\nreminder = false\nmodel = "{model}"\n'

    def left(folder: Path) -> None:
        """The example's meeting, its microphone's track a WAV of the same form and length, as a killed compressing leaves it."""
        session(folder, now - dt.timedelta(days=1), 37 / 60, {}, form="v3")
        record = json.loads((folder / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}, "remote": {"device": "Speaker"}}
        (folder / "session.json").write_text(json.dumps(record))
        for name in ("clock.jsonl", "remote.flac"):
            shutil.copy(example / name, folder / name)
        with wave.open(str(folder / "local.wav"), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(3)
            made.setframerate(24000)
            made.writeframes(bytes(3 * 869_589))
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"On valide le devis."}\n'
            '{"type":"complete","duration":36.0}\n')
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v3\nmade: 2026-11-26T11:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
            "## 1.\n\nLe devis est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")

    def asked(browser, command: str, given: dict) -> str | None:
        return browser.execute_async_script(
            "const done = arguments[2]; window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(() => done(null), (why) => done(JSON.stringify(why)))",
            command, given)

    live = lambda b: "live" in b.find_element(By.ID, "record").get_attribute("class")
    held = lambda folder: sorted(file.name for file in folder.iterdir() if file.name.startswith("local"))
    # What the window says, the weights aside: a FLAC weighs less than its WAV.
    says = lambda b: re.sub(r"[\d,.]+\s(?:o|ko|Mo|Go)\b", "", b.execute_script("return document.body.innerText"))
    for name, folder in folders.items():
        if name == "after":
            folder.parent.mkdir(parents=True, exist_ok=True)
        else:
            left(folder)
        (keeps / folder.name).mkdir(parents=True, exist_ok=True)
    shutil.copy(example / "local.flac", keeps / "2026-11-26_10-00" / "local.flac")
    try:
        folder = folders["kept"]
        # The scenarios before leave meetings with a WAV, taken up too.
        for file in (runs, told):
            file.unlink(missing_ok=True)
        slow.write_bytes(b"")
        with Window(folder.parent, "fr_FR.UTF-8", settings) as browser:
            taken = wait_for(browser, lambda _: lines(runs) == [str(folder.parent)], 15)
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.find_elements(By.ID, "share-open"), 10)
            time.sleep(1)
            before = says(browser)
            check("Kitokey started, a track left as WAV: capture's keep is asked for the meetings' folder, once", taken and lines(runs) == [str(folder.parent)], lines(runs))
            slow.unlink()
            kept = wait_for(browser, lambda _: held(folder) == ["local.flac"], 10)
            check("the track is kept: its FLAC there, its WAV gone", kept, held(folder))
            time.sleep(1.5)
            after = says(browser)
            check("nothing shown nor said, while it is kept and after", taken and before == after and not page_said(browser).get("shown"),
                  [set(before.splitlines()) ^ set(after.splitlines()), page_said(browser)])
            check("kept, it is not taken up again", len(lines(runs)) == 1, lines(runs))
            lasts = wait_for(browser, lambda b: abs((b.execute_script("return document.querySelector('audio.track')?.duration") or 0) - 869_589 / 24000) < 0.3, 10)
            press(browser, "play")
            playing = wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('audio.track'); return !!a && !a.paused && a.currentTime > 0.5"), 10)
            check("the meeting plays, as long as it lasted", kept and lasts and playing,
                  browser.execute_script("const a = document.querySelector('audio.track'); return a && [a.duration, a.currentTime, a.paused, a.error?.message]"))
            press(browser, "play")
            refused = asked(browser, "transcript_redo_own", {"name": folder.name})
            # Its version before is set aside first: for a moment the file is absent.
            heard = lambda: (folder / "transcript.jsonl").read_text() if (folder / "transcript.jsonl").is_file() else ""
            again = wait_for(browser, lambda _: "Refait avec" in heard(), 15)
            check("its transcript is made again", kept and refused is None and again, [refused, heard()])
            to = WORK / "left-exported.md"
            refused = asked(browser, "meeting_export", {"name": folder.name, "format": "md", "to": str(to)})
            check("its summary is exported", kept and refused is None and to.is_file(), refused)
        # A recording starts while a track is being kept: it goes first, and the track is taken up after it.
        folder = folders["recorded"]
        for file in (runs, told):
            file.unlink(missing_ok=True)
        slow.write_bytes(b"")
        with Window(folder.parent, "fr_FR.UTF-8", settings) as browser:
            taken = wait_for(browser, lambda _: len(lines(runs)) == 1, 15)
            press(browser, "record")
            started = wait_for(browser, live, 10)
            stopped = wait_for(browser, lambda _: lines(told) == ["stop"], 5)
            check("a recording starts while a track is kept: it records, the keeping told to stop", taken and started and stopped, [lines(runs), started, lines(told)])
            slow.unlink()
            time.sleep(3)
            check("nothing is kept while it records", taken and len(lines(runs)) == 1 and held(folder) == ["local.wav"], [lines(runs), held(folder)])
            press(browser, "record")
            kept = wait_for(browser, lambda b: held(folder) == ["local.flac"] and not live(b), 15)
            check("the recording stopped, the track is kept", kept and len(lines(runs)) == 2, [lines(runs), held(folder)])
        # Nothing left at the start: a track left since is taken up at a recording's end, Kitokey not started again.
        folder = folders["after"]
        for file in (runs, told):
            file.unlink(missing_ok=True)
        with Window(folder.parent, "fr_FR.UTF-8", settings) as browser:
            press(browser, "record")
            started = wait_for(browser, live, 10)
            left(folder)
            time.sleep(2)
            check("a track left since Kitokey started: not taken up while it records", started and lines(runs) == [] and held(folder) == ["local.wav"], [started, lines(runs), held(folder)])
            press(browser, "record")
            kept = wait_for(browser, lambda b: held(folder) == ["local.flac"] and not live(b), 15)
            check("the recording's end takes it up, with no other start of Kitokey", kept, [lines(runs), held(folder)])
        # A meeting's audio deleted while its track is being kept: nothing of it comes back.
        folder = folders["freed"]
        for file in (runs, told):
            file.unlink(missing_ok=True)
        slow.write_bytes(b"")
        with Window(folder.parent, "fr_FR.UTF-8", settings) as browser:
            taken = wait_for(browser, lambda _: len(lines(runs)) == 1, 15)
            refused = asked(browser, "freed", {"names": [folder.name], "whole": False})
            gone = held(folder)
            slow.unlink()
            time.sleep(2)
            check("its audio deleted while a track is kept: the keeping told to stop, the audio gone, nothing back",
                  taken and refused is None and lines(told) == ["stop"] and gone == [] and held(folder) == [] and not (folder / "remote.flac").exists(),
                  [lines(runs), refused, lines(told), gone, sorted(file.name for file in folder.iterdir())])
    finally:
        slow.unlink(missing_ok=True)
        shutil.rmtree(keeps, ignore_errors=True)
