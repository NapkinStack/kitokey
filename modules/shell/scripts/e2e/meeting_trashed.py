"""The window's e2e: a meeting put in the trash (moved from meeting_actions.py, under its 1,000 lines)."""
from __future__ import annotations
import datetime as dt
import time
import tomllib
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.report import check, page_said
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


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
