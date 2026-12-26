"""The window's e2e: the title Kitokey takes from the summary (D256), and the speed a meeting is played at (D257)."""
from __future__ import annotations
import datetime as dt
import json
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import press, show_tab, toast_now
from e2e.report import check
from e2e.standins import SUMMARY, WORK
from e2e.window import Window, playable, session, wait_for

QUIET = 'after = "nothing"\nreminder = false\n'
FOCUSED = "return document.activeElement?.id || document.activeElement?.textContent.trim()"
# `kitokey-summary` played here: the summary it writes holds a title, once the gate is gone. Each run is kept.
TITLER, WRITES, HELD = WORK / "kitokey-summary-titled", WORK / "titled-runs", WORK / "gate-titled"
TITLED = "---\ncontract: minutes/v2\nmade: 2026-12-07T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\ntitle: {}\n---\n\n## 1.\n\nLe budget.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n"
TITLER.write_text(
    f"""#!/usr/bin/env python3
import os, sys, time
from pathlib import Path
if sys.argv[1].startswith("--"):
    os.execv("{SUMMARY}", ["{SUMMARY}", *sys.argv[1:]])
with open("{WRITES}", "a") as runs:
    runs.write(Path(sys.argv[1]).name + "\\n")
print('{{"event": "sending", "host": "h", "model": "m", "characters": 1}}', flush=True)
while Path("{HELD}").exists():
    time.sleep(0.05)
(Path(sys.argv[1]) / "minutes.md").write_text({TITLED.format("Budget de janvier")!r})
print('{{"event": "written", "file": "x"}}')
"""
)
TITLER.chmod(0o755)


def transcribed(folder, lines: int) -> None:
    segments = [{"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 2.0 * index, "end": 2.0 * index + 1.8,
                 "text": f"Phrase {index + 1}."} for index in range(lines)]
    (folder / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        + "".join(json.dumps(one) + "\n" for one in segments) + json.dumps({"type": "complete", "duration": 2.0 * lines}) + "\n")


def opened(browser, name: str) -> bool:
    browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
    return wait_for(browser, lambda b: b.execute_script("const m = document.getElementById('meeting'); return m && !m.hidden && m.dataset.name") == name, 15)


def seen(browser, letter: str, what: str, name: str, theme: str) -> None:
    violations = axe_violations(browser)
    check(f"axe: {what}, WCAG 2.2 A and AA, no violation", violations == [], violations)
    layout_audit(browser, f"{letter} {what}")
    shot_themed(browser, name, theme)


def title_proposed(now: dt.datetime) -> None:
    """ES. D256, D247's boards 7 to 9: on a meeting the person named, « Proposer un titre » puts the summary's title in its
    place at once, no program run; « Annuler » in the toast gives the person's back, and so does the button, the meeting
    closed and Kitokey restarted. No summary: the button says where a title comes from and offers to write it; written, the
    person's title is still theirs. A refusal is said and loses nothing. By keyboard, axe in French light and English dark,
    the layout audit (D157)."""
    print("ES. the summary's title suggested in the place of the person's, and theirs taken back (D256)")
    meetings = WORK / "titles"
    named, bare, recorded = (f"2026-12-07_1{hour}-00" for hour in range(3))
    for at, name in enumerate((named, bare, recorded)):
        session(meetings / name, now - dt.timedelta(hours=3 - at), 1, {}, form="v3")
        playable(meetings / name)
        transcribed(meetings / name, 2)
    (meetings / named / "title.txt").write_text("Point du lundi\n")
    (meetings / named / "minutes.md").write_text(TITLED.format("Revue produit"))
    (meetings / bare / "title.txt").write_text("Appel Camille\n")
    WRITES.unlink(missing_ok=True)
    ran = lambda: WRITES.read_text().split() if WRITES.is_file() else []
    title = lambda name: (meetings / name / "title.txt").read_text().strip() if (meetings / name / "title.txt").is_file() else None
    head = "return document.querySelector('#meeting h1')?.textContent ?? null"
    row = "return document.querySelector(`#groups .session[href$='${arguments[0]}'] .name, #groups .session[href$='${arguments[0]}'] .day`)?.textContent ?? null"
    button = "const b = document.getElementById('title-propose'); return b && [b.getAttribute('aria-label') ?? b.textContent.trim(), b.getAttribute('aria-disabled')]"
    mark = "return document.querySelector('#meeting .named .guessed')?.textContent ?? null"
    height = "return Math.round(document.querySelector('#meeting .meeting-head').getBoundingClientRect().height)"
    env = {"KITOKEY_SUMMARY": str(TITLER)}
    writer = 'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "m"\n'
    window = Window(meetings, "fr_FR.UTF-8", QUIET + writer, env=env)
    with window as browser:
        browser.set_window_size(1100, 800)
        opened(browser, named)
        offered = wait_for(browser, lambda b: b.execute_script(button) == ["Proposer un titre", None], 5)
        check("a meeting the person named, its summary holding a title: « Proposer un titre » beside the date", offered, browser.execute_script(button))
        seen(browser, "ES", "a title can be suggested, French light", "d256-offered-fr-light", "light")
        before = browser.execute_script(height)
        browser.execute_script("document.getElementById('title-propose')?.focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        taken = wait_for(browser, lambda b: b.execute_script(head) == "Revue produit" and b.execute_script(button) == ["Reprendre votre titre", None], 3)
        toast = toast_now(browser)
        check("pressed, the summary's title takes the place at once, marked as Kitokey's, no program run; the toast says it with « Annuler »",
              taken and browser.execute_script(mark) == "Titre proposé par Kitokey" and title(named) is None and ran() == []
              and toast[1].startswith("Titre proposé par Kitokey.") and "Annuler" in toast[1] and toast[2:] == [True, True],
              [browser.execute_script(head), browser.execute_script(button), browser.execute_script(mark), ran(), toast])
        check("the head keeps its height and the focus stays on the button", browser.execute_script(height) == before
              and browser.execute_script(FOCUSED) == "title-propose", [before, browser.execute_script(height), browser.execute_script(FOCUSED)])
        check("the list shows it too", wait_for(browser, lambda b: "Revue produit" in (b.execute_script(row, named) or ""), 5), browser.execute_script(row, named))
        seen(browser, "ES", "a title suggested, French light", "d256-suggested-fr-light", "light")
        browser.execute_script("document.querySelector('#toast .button').click()")
        check("« Annuler » gives the person's title back as it was", wait_for(browser, lambda b: b.execute_script(head) == "Point du lundi", 3)
              and title(named) == "Point du lundi" and browser.execute_script(button) == ["Proposer un titre", None],
              [browser.execute_script(head), title(named), browser.execute_script(button)])
        press(browser, "title-propose")
        wait_for(browser, lambda b: b.execute_script(head) == "Revue produit", 3)
        kept = window.file.with_name("titles-kept.json").read_text()

        # No summary: the question, its safe answer focused; Escape changes nothing.
        opened(browser, bare)
        wait_for(browser, lambda b: b.execute_script(button) == ["Proposer un titre", None], 5)
        browser.execute_script("document.getElementById('title-propose')?.focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        asks = "const d = document.querySelector('dialog[open]'); return d && [d.querySelector('h2').textContent, d.querySelector('#ask-says').textContent, ...[...d.querySelectorAll('button')].map((b) => b.textContent)]"
        wait_for(browser, lambda b: b.execute_script(asks) is not None, 3)
        got = browser.execute_script(asks)
        check("no summary: the button says a title comes from it and offers to write it, « Annuler » focused",
              got == ["Pas encore de titre à proposer", "Kitokey tire le titre du compte rendu, et cette réunion n’en a pas encore.", "Annuler", "Rédiger le compte rendu"]
              and browser.execute_script(FOCUSED) == "Annuler", [got, browser.execute_script(FOCUSED)])
        seen(browser, "ES", "no title to suggest yet, French light", "d256-none-fr-light", "light")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        check("Escape writes nothing and gives the focus back", wait_for(browser, lambda b: b.execute_script(asks) is None, 3) and ran() == []
              and browser.execute_script(FOCUSED) == "title-propose", [ran(), browser.execute_script(FOCUSED)])
        HELD.touch()
        press(browser, "title-propose")
        wait_for(browser, lambda b: b.execute_script(asks) is not None, 3)
        browser.execute_script("document.querySelector('dialog[open] .button.primary').click()")
        soon = wait_for(browser, lambda b: b.execute_script(button) == ["Titre à venir avec le compte rendu", "true"], 10)
        # The button says it before the program, started beside it, has written that it runs.
        check("accepted, the summary is written and the button says the title comes with it", soon and wait_for(browser, lambda b: ran() == [bare], 5), [browser.execute_script(button), ran()])
        HELD.unlink()
        written = wait_for(browser, lambda b: b.execute_script(button) == ["Proposer un titre", None] and (meetings / bare / "minutes.md").is_file(), 15)
        check("written, the person's title is still theirs and the summary's is one press away", written and browser.execute_script(head) == "Appel Camille"
              and title(bare) == "Appel Camille", [browser.execute_script(button), browser.execute_script(head)])
        press(browser, "title-propose")
        check("pressed, it takes the place", wait_for(browser, lambda b: b.execute_script(head) == "Budget de janvier", 3) and ran() == [bare], browser.execute_script(head))

        # A meeting nobody named: its summary names it by itself, nothing to suggest any more.
        opened(browser, recorded)
        nameless = wait_for(browser, lambda b: b.execute_script(button) == ["Proposer un titre", None], 5)
        heads = [browser.execute_script(height)]
        shot_themed(browser, "d256-nameless-fr-light", "light")
        HELD.touch()
        press(browser, "title-propose")
        wait_for(browser, lambda b: b.execute_script(asks) is not None, 3)
        browser.execute_script("document.querySelector('dialog[open] .button.primary').click()")
        wait_for(browser, lambda b: b.execute_script(button) == ["Titre à venir avec le compte rendu", "true"], 10)
        heads.append(browser.execute_script(height))
        HELD.unlink()
        check("a meeting nobody named: the button on its name's line, the head 56 px (D89), its summary being written too", heads == [56, 56], heads)
        check("a meeting nobody named: the summary written gives it its title, and there is none to take back", nameless
              and wait_for(browser, lambda b: b.execute_script(head) == "Budget de janvier" and b.execute_script(button) is None, 15),
              [browser.execute_script(head), browser.execute_script(button)])

    # Opened again in English and dark: the person's title is still kept, and comes back; a folder that refuses loses nothing.
    window = Window(meetings, "en_US.UTF-8", QUIET + writer + 'appearance = "dark"\n', env=env)
    window.file.with_name("titles-kept.json").write_text(kept)
    with window as browser:
        browser.set_window_size(1100, 800)
        opened(browser, named)
        still = wait_for(browser, lambda b: b.execute_script(button) == ["Bring your title back", None], 5)
        check("Kitokey started again: the person's title is still one press away", still, browser.execute_script(button))
        seen(browser, "ES", "a title suggested, English dark", "d256-suggested-en-dark", "dark")
        # The summary written again with neither a title nor a first highlight: nothing names the meeting any more.
        summary = (meetings / named / "minutes.md").read_text()
        (meetings / named / "minutes.md").write_text(TITLED.format("null").replace("Le budget.\n\n", ""))
        opened(browser, bare)
        opened(browser, named)
        alone = wait_for(browser, lambda b: b.execute_script(head) not in (None, "Revue produit") and b.execute_script(button) == ["Bring your title back", None], 5)
        check("the summary's title gone, the person's is still one press away", alone, [browser.execute_script(head), browser.execute_script(button)])
        (meetings / named / "minutes.md").write_text(summary)
        opened(browser, bare)
        opened(browser, named)
        wait_for(browser, lambda b: b.execute_script(head) == "Revue produit", 5)
        (meetings / named).chmod(0o500)
        press(browser, "title-propose")
        said = "return document.querySelector('#page-said:not([hidden]) p')?.textContent ?? ''"
        refused = wait_for(browser, lambda b: b.execute_script(said).startswith("Title not saved, yours is kept:"), 5)
        (meetings / named).chmod(0o700)
        check("not written: said, and the person's title still there to take back", refused and browser.execute_script(button) == ["Bring your title back", None],
              [browser.execute_script(said), browser.execute_script(button)])
        press(browser, "title-propose")
        check("pressed again, it is back", wait_for(browser, lambda b: b.execute_script(head) == "Point du lundi", 3) and title(named) == "Point du lundi"
              and browser.execute_script(said) == "", [browser.execute_script(head), title(named), browser.execute_script(said)])
        seen(browser, "ES", "a title can be suggested, English dark", "d256-offered-en-dark", "dark")
        press(browser, "title-propose")
        aside = wait_for(browser, lambda b: b.execute_script(head) == "Revue produit" and named in window.file.with_name("titles-kept.json").read_text(), 3)
        browser.execute_script("window.__TAURI__.core.invoke('freed', { names: [arguments[0]], whole: true })", named)
        trashed = WORK / "data" / "Trash" / "files" / named
        gone = wait_for(None, lambda _: trashed.is_dir() and not (meetings / named).exists(), 10)
        own = (trashed / "title.txt").read_text().strip() if (trashed / "title.txt").is_file() else None
        left = window.file.with_name("titles-kept.json").read_text()
        check("moved to the trash, the meeting takes the person's title with it: none stays beside the settings",
              aside and gone and own == "Point du lundi" and named not in left, [aside, gone, own, left])


def speed_chosen(now: dt.datetime) -> None:
    """ET. D257, D247's board 7: the player's speed, three radios at its row's end. Chosen by mouse or by keyboard, the sound
    plays at it and the line highlighted follows; its name says it; it is kept for the next meeting and the next start.
    Axe in French light and English dark, the layout audit (D157), at 1100 and 420 px."""
    print("ET. a meeting played faster, by mouse and by keyboard, its line following, the speed kept (D257)")
    meetings = WORK / "speeds"
    first, second = "2026-12-08_10-00", "2026-12-08_11-00"
    for at, name in enumerate((first, second)):
        session(meetings / name, now - dt.timedelta(hours=2 - at), 1, {}, form="v3")
        playable(meetings / name, frames=48000 * 40)
        transcribed(meetings / name, 20)
    radios = ("return [...document.querySelectorAll('#meeting .speeds input')].map((r) => [r.id, r.closest('label').textContent, r.checked])")
    shown = lambda *names, on: [[f"speed-{at}", name, at == on] for at, name in zip((10, 15, 20), names)]
    french, english = ("1×", "1,5×", "2×"), ("1×", "1.5×", "2×")
    sound = "const a = document.querySelector('audio.track'); return a && [a.currentTime, performance.now() / 1000, a.playbackRate, a.paused]"

    def pace(browser) -> float:
        """How many seconds of sound pass in one second, over two."""
        then = browser.execute_script(sound)
        time.sleep(2)
        now_ = browser.execute_script(sound)
        return round((now_[0] - then[0]) / (now_[1] - then[1]), 2)

    def follows(browser) -> bool:
        """The line highlighted is the one the sound is at, read together; a line lasts two seconds."""
        return wait_for(browser, lambda b: b.execute_script(
            "const a = document.querySelector('audio.track'), l = document.querySelector('#meeting .transcript .lines .now');"
            " return !!l && !a.paused && Math.floor(a.currentTime / 2) * 2 === Number(l.dataset.start)"), 3)

    window = Window(meetings, "fr_FR.UTF-8", QUIET)
    with window as browser:
        browser.set_window_size(1100, 800)
        opened(browser, first)
        wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
        show_tab(browser, "transcript")
        group = browser.execute_script("const g = document.querySelector('#meeting .speeds'); return g && [g.getAttribute('role'), g.getAttribute('aria-label')]")
        check("three speeds named for a screen reader, 1× chosen", group == ["radiogroup", "Vitesse de lecture"]
              and browser.execute_script(radios) == shown(*french, on=10), [group, browser.execute_script(radios)])
        press(browser, "play")
        wait_for(browser, lambda b: not b.execute_script(sound)[3] and b.execute_script(sound)[0] > 0, 5)
        slow = pace(browser)
        check("played, at 1×, the line highlighted is the one heard", 0.8 <= slow <= 1.2 and follows(browser), slow)
        browser.find_element(By.CSS_SELECTOR, "label:has(#speed-20)").click()
        fast = pace(browser)
        check("2× chosen by mouse while it plays: twice as fast at once, the line following", 1.7 <= fast <= 2.3 and follows(browser)
              and browser.execute_script(radios) == shown(*french, on=20), [fast, browser.execute_script(sound), browser.execute_script(radios)])
        browser.execute_script("document.getElementById('speed-20').focus()")
        ActionChains(browser).send_keys(Keys.ARROW_LEFT).perform()
        middle = pace(browser)
        check("the arrow chooses 1,5×, its focus kept", 1.3 <= middle <= 1.7 and follows(browser) and browser.execute_script(FOCUSED) == "speed-15"
              and browser.execute_script(radios) == shown(*french, on=15), [middle, browser.execute_script(FOCUSED), browser.execute_script(radios)])
        kept = wait_for(browser, lambda b: "speed = 1.5" in window.file.read_text(), 5)
        press(browser, "play")
        seen(browser, "ET", "a speed chosen, French light", "d257-speed-fr-light", "light")
        browser.set_window_size(420, 800)
        layout_audit(browser, "ET the player at 420 px")
        shot_themed(browser, "d257-speed-fr-light-420", "light")
        browser.set_window_size(1100, 800)
        opened(browser, second)
        wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
        press(browser, "play")
        wait_for(browser, lambda b: not b.execute_script(sound)[3] and b.execute_script(sound)[0] > 0, 5)
        next_ = pace(browser)
        check("the next meeting plays at it too", kept and 1.3 <= next_ <= 1.7 and browser.execute_script(radios) == shown(*french, on=15),
              [kept, next_, browser.execute_script(radios)])
    with Window(meetings, "en_US.UTF-8", QUIET + 'speed = 1.5\nappearance = "dark"\n') as browser:
        browser.set_window_size(1100, 800)
        opened(browser, first)
        wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
        press(browser, "play")
        wait_for(browser, lambda b: not b.execute_script(sound)[3] and b.execute_script(sound)[0] > 0, 5)
        again = pace(browser)
        check("Kitokey started again plays at the speed kept", 1.3 <= again <= 1.7 and browser.execute_script(radios) == shown(*english, on=15),
              [again, browser.execute_script(radios)])
        press(browser, "play")
        seen(browser, "ET", "a speed chosen, English dark", "d257-speed-en-dark", "dark")
