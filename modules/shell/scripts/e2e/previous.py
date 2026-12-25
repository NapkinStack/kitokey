"""The window's e2e: previous (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import shutil
import subprocess
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, shot_themed, tokens
from e2e.page import away, kept_versions, press, show_tab, version_back
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


VERSIONS_ROWS = ("const d = document.querySelector('dialog.versions-dialog[open]'); return d ? [...d.querySelectorAll('.version')]"
                 ".map((r) => [r.dataset.step, r.dataset.which, r.querySelector('.provenance').textContent]) : null")


def version_kept(browser, step: str):
    """A card's « Versions » (D160, D121 4a), opened and closed again: the line of the version kept for a step —
    "minutes" or "transcript" —, or None when the card offers no « Versions » or none is kept for it."""
    if not browser.find_elements(By.ID, f"{step}-versions"):
        return None
    press(browser, f"{step}-versions")
    wait_for(browser, lambda b: b.execute_script(VERSIONS_ROWS), 3)
    rows = browser.execute_script(VERSIONS_ROWS) or []
    ActionChains(browser).send_keys(Keys.ESCAPE).perform()
    wait_for(browser, lambda b: not b.execute_script(VERSIONS_ROWS), 3)
    return next((line for kind, which, line in rows if kind == step and which == "previous"), None)


def previous_summary_back(now: dt.datetime) -> None:
    """CJ. D113, D189, the summary: made again, the one it replaced stays in the meeting's `versions/`, which no step
    reads, in place of going to the trash, whatever the number kept before; « Refaire ▾ › Versions » offers each with
    its time and model, newest first (D121 4a); made current, the one shown is kept in its place. In French."""
    print("CJ. a summary made again keeps the one it replaced, the page offering it back with its time and model; going back swaps them (D113)")
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.minutes_waiting.length === 0)")
    meetings = WORK / "previous-summary"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    first = ("---\ncontract: minutes/v1\nmade: 2026-10-18T13:00:00+02:00\nprovider: local\nmodel: qwen3:14b\ncontext: null\n---\n\n"
             "## 1.\n\nLa première version.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    (meeting / "minutes.md").write_text(first)
    settings = 'after = "nothing"\nreminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
    kept = lambda: kept_versions(meeting, "minutes")
    asides = lambda: sorted(p.name for p in meeting.iterdir() if p.name.startswith("minutes") and p.name not in ("minutes.md", "minutes-previous.md"))
    # The trash is shared with the scenarios before: what this one sends there is read against what it held at its start.
    trash = WORK / "data" / "Trash" / "files"
    binned = lambda: sorted(p.name for p in trash.iterdir()) if trash.exists() else []
    binned_before = binned()
    with Window(meetings, "fr_FR.UTF-8", settings) as browser:
        page = lambda: (browser.execute_script("location.hash = '#/'"),
                        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}"),
                        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-state") and b.execute_script(idle), 15))
        page()
        check("no version replaced yet: nothing offered back (D113)", version_kept(browser, "minutes") is None, version_kept(browser, "minutes"))
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
        made = wait_for(browser, lambda b: (meeting / "minutes.md").read_text() != first and b.execute_script(idle), 15)
        second = (meeting / "minutes.md").read_text()
        check("made again: the one replaced kept in versions/, nothing else set aside (D113, D189)",
              made and kept() == [first] and asides() == [], [len(kept()), asides()])
        page()
        offered = wait_for(browser, lambda b: version_kept(b, "minutes"), 10)
        got = version_kept(browser, "minutes") or ""
        check("the card’s « Versions » offers the kept one, with its time and model (D113, D121 4a)",
              offered and "18 oct." in got and "Qwen3 14b" in got, got)
        # Pressed when it is there; absent, the rows below fail saying so, never raise (s113bred).
        if offered:
            version_back(browser, "minutes")
        held = lambda path: path.read_text() if path.is_file() else "the file absent"
        swapped = offered and wait_for(None, lambda b: held(meeting / "minutes.md") == first and kept() == [second], 10)
        shown = wait_for(browser, lambda b: "La première version." in b.execute_script(
            "return document.querySelector('#meeting .minutes .body')?.textContent ?? ''"), 10)
        named = wait_for(browser, lambda b: "Mistral" in (version_kept(b, "minutes") or ""), 10)
        check("pressed: the one kept made current, the one shown kept in its place, the page offering it (D113, D189)",
              swapped and shown and named, [version_kept(browser, "minutes") or "the button absent", asides()])
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
        again = wait_for(browser, lambda b: held(meeting / "minutes.md") != first and b.execute_script(idle), 15)
        check("the next redo: both earlier ones kept, none sent to the trash (D189)",
              again and kept() == sorted([first, second]) and asides() == [] and binned() == binned_before, [len(kept()), asides(), binned()])
        # A third: three kept, « Versions » lists them all, newest first, the oldest made current; the
        # files on disk read after each gesture (D189, criterion 2).
        third = held(meeting / "minutes.md")
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
        # The stand-in writes the same minutes each time: waited for by the count kept.
        thrice = wait_for(browser, lambda b: len(kept()) == 3 and not asides() and b.execute_script(idle), 15)
        fourth = held(meeting / "minutes.md")
        page()
        press(browser, "minutes-versions")
        wait_for(browser, lambda b: b.execute_script(VERSIONS_ROWS), 3)
        listed = [row for row in browser.execute_script(VERSIONS_ROWS) or [] if row[1] == "previous"]
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        wait_for(browser, lambda b: not b.execute_script(VERSIONS_ROWS), 3)
        check("three redos kept: three versions on disk, « Versions » lists the three, the oldest last (D189)",
              thrice and kept() == sorted([first, second, third]) and len(listed) == 3 and "18 oct." in listed[2][2],
              [len(kept()), [row[2] for row in listed]])
        version_back(browser, "minutes", 2)
        oldest = wait_for(None, lambda b: held(meeting / "minutes.md") == first and kept() == sorted([second, third, fourth]), 10)
        check("the oldest made current: shown, the one shown kept among the three, nothing to the trash (D189)",
              oldest and binned() == binned_before, [held(meeting / "minutes.md")[:60], len(kept()), binned()])
        # One deleted among three (D189, criterion 2): each kept one rewritten with its own text and time, so the row
        # listed in the middle is known; pressed, that one goes to the trash and the other two stay (ines, #1645 F2).
        files = sorted((meeting / "versions").glob("minutes-*.md"))
        by_hour = {}
        for hour, path in zip((14, 15, 16), files):
            by_hour[hour] = first.replace("T13:00:00", f"T{hour}:00:00").replace("La première version.", f"La version de {hour} h.")
            path.write_text(by_hour[hour])
        page()
        press(browser, "minutes-versions")
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-forget-2"), 3)
        # Each row's buttons described by their own row's line, so « Voir, Voir, Voir » are told apart (WCAG 2.4.6, #1645 F3).
        described = browser.execute_script(
            "return [0, 1, 2].map((p) => ['seen', 'made-current', 'forget'].map((k) => {"
            " const b = document.getElementById(`minutes-${k}-${p}`);"
            " const d = b && document.getElementById(b.getAttribute('aria-describedby') ?? '');"
            " return d && d.closest('.version') === b.closest('.version') ? d.textContent : null; }))")
        lines = [row[2] for row in browser.execute_script(VERSIONS_ROWS) or [] if row[1] == "previous"]
        check("three kept: each row's « Voir », « Revenir à cette version » and « Supprimer… » described by its own row's line (WCAG 2.4.6)",
              len(files) == 3 and len(lines) == 3 and described == [[line] * 3 for line in lines], [described, lines])
        trashed_before = binned()
        if browser.find_elements(By.ID, "minutes-forget-1"):
            press(browser, "minutes-forget-1")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('ask-title')?.closest('dialog[open]')"), 3)
            browser.execute_script("[...document.getElementById('ask-title').closest('dialog').querySelectorAll('button')].find((b) => b.textContent.trim() === 'Supprimer').click()")
        middle = wait_for(None, lambda b: kept() == sorted([by_hour[14], by_hour[16]]), 10)
        trashed = [(trash / name).read_text() for name in binned() if name not in trashed_before and (trash / name).is_file()]
        check("one deleted among three: the row pressed, the middle one, to the trash, the other two kept on disk (D189)",
              middle and trashed == [by_hour[15]], [[text[-60:-30] for text in kept()], [text[-60:-30] for text in trashed]])
        # « Versions » stays open after a delete (D194): closed here, the page behind it is what follows.
        if wait_for(browser, lambda b: b.execute_script(VERSIONS_ROWS), 3):
            press(browser, "versions-close")
            wait_for(browser, lambda b: not b.execute_script(VERSIONS_ROWS), 3)
        # ines' pre-read of #1065, the summary's mirrors of #1070's T8 and T9. A redo that fails, or is cancelled, leaves every
        # version as it was, nothing set aside, nothing in the trash.
        page()
        before = (held(meeting / "minutes.md"), kept(), binned())
        redo = lambda: browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
        (WORK / "fail-minutes").touch()
        try:
            redo()
            failed = wait_for(browser, lambda b: b.execute_script(idle), 15)
        finally:
            (WORK / "fail-minutes").unlink(missing_ok=True)
        after_failure = (held(meeting / "minutes.md"), kept(), binned())
        (WORK / "hold-minutes").touch()
        try:
            redo()
            holding = wait_for(None, lambda b: (WORK / "held-minutes").exists(), 15)
            browser.execute_script("return window.__TAURI__.core.invoke('making_cancelled', {name: arguments[0]})", meeting.name)
            cancelled = wait_for(browser, lambda b: b.execute_script(idle), 15)
        finally:
            (WORK / "hold-minutes").unlink(missing_ok=True)
            (WORK / "held-minutes").unlink(missing_ok=True)
        after_cancel = (held(meeting / "minutes.md"), kept(), binned())
        check("a summary's redo that fails or is cancelled leaves both versions as they were, nothing set aside, nothing in the trash (D113)",
              failed and holding and cancelled and after_failure == before and after_cancel == before and asides() == [],
              [failed, holding, cancelled, after_failure == before, after_cancel == before, asides()])
        # A versions/ that refuses: the older versions stay, the one replaced set aside beside them, and it is said — by its
        # notification, the window away (D92).
        kept_older = kept()
        notified = WORK / "notified-previous-summary"
        monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                                   stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
        (meeting / "versions").chmod(0o500)
        try:
            time.sleep(0.5)
            away(browser, lambda: (redo(), wait_for(None, lambda b: "n’a pas pu rejoindre les autres versions" in notified.read_text(), 15)))
            said_kept = "n’a pas pu rejoindre les autres versions" in notified.read_text()
        finally:
            (meeting / "versions").chmod(0o700)
            monitor.terminate()
        aside_now = asides()
        check("a summary's versions/ that refuses: the older ones stay, the one replaced set aside beside them, said (D189)",
              said_kept and kept() == kept_older and len(aside_now) == 1 and aside_now[0] in notified.read_text(),
              [said_kept, len(kept()), aside_now])
        for name in aside_now:
            (meeting / name).unlink()
        # Kept, it is the meeting's: in its text's weight, and in the trash with it (ines, #1062). Two left, the
        # middle one of three deleted above.
        text = browser.execute_script("return window.__TAURI__.core.invoke('listed')"
                                      ".then((l) => l.sessions.filter((s) => s.folder.endsWith(arguments[0])).map((s) => s.text))", meeting.name)
        sizes = len((meeting / "minutes.md").read_bytes()) + sum(len(text.encode()) for text in kept())
        check("the kept versions count in the meeting's text weight (D113, D189)", len(kept()) == 2 and len(text) == 1 and text[0] >= sizes, [text, sizes])
        browser.execute_script("window.__TAURI__.core.invoke('freed', {names: [arguments[0]], whole: true})", meeting.name)
        trashed = WORK / "data" / "Trash" / "files" / meeting.name
        gone = wait_for(None, lambda b: not meeting.exists(), 10)
        check("the meeting moved to the trash takes its kept versions with it (D113, D189)",
              gone and kept_versions(trashed, "minutes") == kept_older, [meeting.exists(), sorted(p.name for p in trashed.iterdir()) if trashed.exists() else None])


def versions_kept(now: dt.datetime) -> None:
    """VE. D121, criterion 4 and criterion 3's going back (part 4a): « Refaire ▾ » offers « Versions » once a version
    is kept (D113); its dialog lists the current one and the kept one, each with its line of provenance — when, its
    model —; the kept one is made current, said in a toast with « Annuler », which swaps them back; or deleted after
    a confirmation, « Annuler » focused, its button destructive (PDR-0008), to the trash; the current one cannot be
    deleted; the card no longer offers « Revenir à la version précédente ». The kept one can be seen (part 4b-2c): « Voir »
    unfolds it under its row, read-only, said as the previous version with its line, « Revenir à cette version » at its foot.
    The transcript's kept version deleted with the summary made on it (#1070), refused while the meeting is being made.
    Each gesture read on disk. In French."""
    print("VE. « Refaire ▾ › Versions »: the kept version made current, said with « Annuler », or deleted after asking (D121 4a)")
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.minutes_waiting.length === 0)")
    rows = ("const d = document.querySelector('dialog.versions-dialog[open]'); return d ? [...d.querySelectorAll('.version')]"
            ".map((r) => [r.dataset.step, r.dataset.which, r.querySelector('.title').textContent, r.querySelector('.provenance').textContent,"
            " [...r.querySelectorAll('button')].map((b) => b.textContent.trim())]) : null")
    # Its buttons with a word: « Fermer », an icon button named by its aria-label (D161), is DT's.
    toast = "const t = document.getElementById('toast'); return t && !t.hidden ? [t.textContent.trim(), [...t.querySelectorAll('button:not(.toast-close)')].map((b) => b.textContent.trim())] : null"
    # The kept version of a step unfolded by its « Voir » (part 4b-2c): the button's state, then its panel — shown, its
    # heading, its line, its text, what in it can be typed into, its buttons — and the summary on the page behind.
    seen = ("const b = document.getElementById(`${arguments[0]}-seen-0`); const p = b && document.getElementById(b.getAttribute('aria-controls'));"
            " return b ? [b.getAttribute('aria-expanded'), !!p && !p.hidden, p?.querySelector('h4')?.textContent ?? null,"
            " p?.querySelector('.provenance')?.textContent ?? null, p?.querySelector('.seen-text')?.textContent ?? '',"
            " p ? p.querySelectorAll('input, textarea, [contenteditable=true]').length : null,"
            " p ? [...p.querySelectorAll('button')].map((x) => x.textContent.trim()) : null,"
            " document.querySelector('.card.minutes .body')?.textContent ?? ''] : null")
    # Its outline (ines, #1462): the kept text's own headings — none at h2 beside « Versions », its titles at h5 under the
    # panel's h4 —, and its scrolling frame a region named by that h4 (WAI-ARIA APG's scrollable region), a Tab stop
    # however short its text (WCAG 2.1.1); the panel itself labelled by that h4 (APG's disclosure; ines's m6, m7).
    outline = ("const p = document.getElementById(`${arguments[0]}-seen-panel-0`); const t = p?.querySelector('.seen-text');"
               " return p ? [p.querySelectorAll('h1, h2, h3').length, [...p.querySelectorAll('h5')].map((h) => h.textContent),"
               " t?.getAttribute('role') ?? null, t?.getAttribute('aria-labelledby') === p.querySelector('h4')?.id,"
               " t?.tabIndex ?? null, p.getAttribute('aria-labelledby') === p.querySelector('h4')?.id] : null")
    meetings = WORK / "versions"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    # The kept version says how long it took and what it cost (minutes/v4, D97, D51): its line in « Versions » says both.
    first = ("---\ncontract: minutes/v4\nmade: 2026-10-18T13:00:00+02:00\nprovider: local\nmodel: qwen3:14b\ncontext: null\n"
             "cost: 0.0123\ncurrency: USD\nmade_in: 125\n---\n\n"
             "## Points saillants\n\nLa première version.\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n")
    (meeting / "minutes.md").write_text(first)
    settings = 'after = "nothing"\nreminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
    current, kept = meeting / "minutes.md", meeting / "minutes-previous.md"
    held = lambda path: path.read_text() if path.is_file() else "the file absent"
    trashed = WORK / "data" / "Trash" / "files"
    # What the trash holds, by name; and what came into it since `before` under a name starting with `start` — read
    # by its text, never by a name another scenario may have put there first (sam's n6 on #1371).
    binned = lambda: {p.name: p.read_text() for p in trashed.iterdir() if p.is_file()} if trashed.exists() else {}
    came = lambda before, start: sorted(text for name, text in binned().items() if name not in before and name.startswith(start))

    def versions(browser, step="minutes"):
        """The card's « Versions » of `step` pressed (D160), its dialog awaited: its rows, or None when it is not offered."""
        if browser.execute_script(rows):
            return browser.execute_script(rows)
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        if not wait_for(browser, lambda b: b.find_elements(By.ID, f"{step}-versions"), 3):
            return None
        press(browser, f"{step}-versions")
        return wait_for(browser, lambda b: b.execute_script(rows), 5) and browser.execute_script(rows)

    with Window(meetings, "fr_FR.UTF-8", settings) as browser:
        page = lambda: (browser.execute_script("location.hash = '#/'"),
                        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}"),
                        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-state") and b.execute_script(idle), 15))
        page()
        check("no version kept: the card offers no « Versions » (D160)", versions(browser) is None)
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
        wait_for(browser, lambda b: held(current) != first and b.execute_script(idle), 15)
        second = held(current)
        page()
        check("the card no longer offers « Revenir à la version précédente »: « Versions » does (D121)",
              not browser.find_elements(By.ID, "minutes-previous"), len(browser.find_elements(By.ID, "minutes-previous")))
        listed = versions(browser) or []
        mine = [row for row in listed if row[0] == "minutes"]
        check("« Versions »: the summary's current one, then the kept one, each its line of provenance — when, its model, how long it took and its cost when its file says —; only the kept one made current or deleted",
              len(mine) == 2 and mine[0][1:3] == ["current", "Actuelle"] and "Mistral" in mine[0][3] and mine[0][4] == []
              and mine[1][1:3] == ["previous", "Précédente"] and "18 oct." in mine[1][3] and "Qwen3 14b" in mine[1][3]
              and "en 2 min 05 s" in mine[1][3] and "0,012" in mine[1][3] and "$" in mine[1][3]
              and mine[1][4][:1] == ["Voir"] and mine[1][4][-2:] == ["Rendre actuelle", "Supprimer…"], listed)
        folded = browser.execute_script(seen, "minutes")
        if browser.find_elements(By.ID, "minutes-seen-0"):
            press(browser, "minutes-seen-0")
        unfolded = browser.execute_script(seen, "minutes")
        # D173 2: every heading of the kept summary smaller than the dialog's title, each with room above it.
        sizes = browser.execute_script(
            "const t = document.getElementById('versions-title'), p = document.getElementById('minutes-seen-panel-0'); if (!t || !p) return null;"
            " const px = (e, k) => parseFloat(getComputedStyle(e)[k]);"
            " return {title: px(t, 'fontSize'), heads: [...p.querySelectorAll('.seen-text h1, .seen-text h2, .seen-text h3, .seen-text h4, .seen-text h5, .seen-text h6')]"
            " .map((h) => [h.textContent, px(h, 'fontSize'), px(h, 'marginTop')])}")
        check("« Voir »: every heading of the kept summary smaller than the dialog's title, 8 px at least above it (D173)",
              sizes and len(sizes["heads"]) == 3 and all(size < sizes["title"] and above >= 8 for _, size, above in sizes["heads"]), sizes)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d121-version-seen-{theme}", theme)
        check("« Voir » (part 4b-2c): folded first; pressed, the kept summary unfolds under its row, read-only — said as the previous version with its line, its text the kept one's, nothing to type into, « Revenir à cette version » its one button —, the page's summary still the current one",
              folded is not None and folded[:2] == ["false", False] and unfolded is not None and unfolded[:2] == ["true", True]
              and "version précédente" in (unfolded[2] or "").lower() and "lecture seule" in (unfolded[2] or "")
              and "18 oct." in (unfolded[3] or "") and "La première version." in unfolded[4] and "Mistral" not in unfolded[4]
              and unfolded[5] == 0 and unfolded[6] == ["Revenir à cette version"] and "La première version." not in unfolded[7]
              and browser.execute_script("return document.activeElement?.id") == "minutes-seen-0", [folded, unfolded])
        shape = browser.execute_script(outline, "minutes")
        check("the kept summary unfolded keeps its outline under the panel's heading: its section titles h5, none at h2 beside « Versions »; its frame a region named by that heading, reached by Tab (WCAG 1.3.1, 2.1.1); the panel labelled by it",
              shape == [0, ["Points saillants", "Actions", "Points clés"], "region", True, 0, True], shape)
        # A step's heading under the dialog's title (D156, the design audit's F7): `--fs-title-sm`, 16 px above it.
        heading = browser.execute_script(
            "const h = document.querySelector('dialog.versions-dialog[open] .versions-part h3'); if (!h) return null;"
            " const c = getComputedStyle(h); return [h.textContent, c.fontSize, c.marginTop, getComputedStyle(document.getElementById('versions-title')).fontSize]")
        check("« Versions »: a step's heading at --fs-title-sm (17 px), 16 px above it, under the dialog's 20 px title (D156)",
              heading is not None and heading[1:] == ["17px", "16px", "20px"], heading)
        found = axe_violations(browser)
        check("fr, light: « Versions » open, the kept version unfolded, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
        # Dark too: the panel's border and soft text are its own (ines, #1462); the theme's roles put on the page, then taken off.
        browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens("dark"), "dark")
        found = axe_violations(browser)
        browser.execute_script("document.documentElement.style.cssText = ''")
        check("fr, dark: « Versions » open, the kept version unfolded, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
        if browser.find_elements(By.ID, "minutes-seen-0"):
            press(browser, "minutes-seen-0")
        again = browser.execute_script(seen, "minutes")
        check("« Voir » pressed again folds it", again is not None and again[:2] == ["false", False], again)
        if browser.find_elements(By.ID, "minutes-seen-0"):
            press(browser, "minutes-seen-0")
        if browser.find_elements(By.ID, "minutes-seen-made-current-0"):
            press(browser, "minutes-seen-made-current-0")
        swapped = wait_for(None, lambda b: held(current) == first and kept_versions(meeting, "minutes") == [second], 10)
        said = wait_for(browser, lambda b: b.execute_script(toast), 5) and browser.execute_script(toast)
        check("made current: the two swap on disk, the one shown kept in versions/ (D189), the dialog closed, said in a toast with « Annuler », the focus back on the card's « Versions » (D160)",
              swapped and browser.execute_script("return document.querySelector('dialog[open]')") is None
              and said == ["Version précédente rétablie.Annuler", ["Annuler"]] and browser.execute_script("return document.activeElement?.id") == "minutes-versions",
              [swapped, said, browser.execute_script("return document.activeElement?.id")])
        browser.execute_script("[...document.querySelectorAll('#toast button')].find((b) => b.textContent.trim() === 'Annuler')?.click()")
        check("« Annuler »: the two swap back on disk",
              wait_for(None, lambda b: held(current) == second and kept_versions(meeting, "minutes") == [first], 10),
              [held(current)[:40], [text[:40] for text in kept_versions(meeting, "minutes")]])
        page()
        versions(browser)
        if browser.find_elements(By.ID, "minutes-forget-0"):
            press(browser, "minutes-forget-0")
        asked = wait_for(browser, lambda b: b.execute_script("return document.getElementById('ask-title')?.closest('dialog[open]')"), 3) and browser.execute_script(
            "const d = document.getElementById('ask-title')?.closest('dialog[open]'); return [d.querySelector('h2').textContent, document.activeElement.textContent.trim(),"
            " [...d.querySelectorAll('button')].map((b) => [b.textContent.trim(), b.classList.contains('destructive')])]")
        check("« Supprimer… » asks first: « Supprimer la version précédente ? », « Annuler » focused, « Supprimer » destructive (PDR-0008)",
              asked == ["Supprimer la version précédente\u202f?", "Annuler", [["Annuler", False], ["Supprimer", True]]], asked)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        check("Escape keeps it", wait_for(None, lambda b: kept_versions(meeting, "minutes") == [first], 2), kept_versions(meeting, "minutes"))
        def forget(step):
            """« Versions › Supprimer… » of `step` pressed and confirmed."""
            versions(browser, step)
            if browser.find_elements(By.ID, f"{step}-forget-0"):
                press(browser, f"{step}-forget-0")
                wait_for(browser, lambda b: b.execute_script("return document.getElementById('ask-title')?.closest('dialog[open]')"), 3)
                browser.execute_script("[...document.getElementById('ask-title').closest('dialog').querySelectorAll('button')].find((b) => b.textContent.trim() === 'Supprimer').click()")

        before = binned()
        forget("minutes")
        gone = wait_for(None, lambda b: kept_versions(meeting, "minutes") == [], 10)
        # The dialog stays open, none left in it: the focus on « Fermer » (D194). Closed, the card's « Versions » gone with
        # the last version kept: the focus on its « Refaire… », never lost (D160, S4).
        stays = wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == "versions-close", 5)
        at_close = browser.execute_script("return [document.activeElement?.id, document.activeElement?.tagName]")
        if stays:
            press(browser, "versions-close")
        focused = wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == "minutes-redo", 5)
        check("the last version deleted: the dialog open, the focus on « Fermer »; closed, on the summary's card's « Refaire… », its « Versions » gone (D194, D160, WCAG 2.4.3)",
              stays and focused, [at_close, browser.execute_script("return [document.activeElement?.id, document.activeElement?.tagName]")])
        check("confirmed: the kept one to the trash, the current one untouched, « Versions » no longer offered",
              gone and held(current) == second and came(before, "minutes-") == [first] and (page(), versions(browser))[1] is None,
              [gone, sorted(binned())])
        # The transcript's kept version (criterion 4), with the summary made on it: one version (#1070). Each file read
        # on disk after each gesture: refused while the meeting is being made, then deleted with its summary.
        stamp = lambda at, text: ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-' + text + '","language":"fr","context":null}\n'
                                  '{"type":"segment","speaker":"me","track":"local","start":0.5,"end":1.5,"text":"' + text + '."}\n'
                                  '{"type":"complete","duration":2.0,"made":"' + at + '"}\n')
        summary = lambda at, said_: ('---\ncontract: minutes/v4\nmade: ' + at + '\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n'
                                     '## Points saillants\n\n' + said_ + '\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n')
        transcript, transcript_kept = meeting / "transcript.jsonl", meeting / "transcript-previous.jsonl"
        pair = {transcript: stamp("2026-10-18T15:00:00+02:00", "deuxieme"), transcript_kept: stamp("2026-10-18T13:00:00+02:00", "premiere"),
                current: summary("2026-10-18T15:05:00+02:00", "Sur la deuxième."), kept: summary("2026-10-18T13:05:00+02:00", "Sur la première.")}
        for path, text in pair.items():
            path.write_text(text)
        as_written = lambda: all(held(path) == text for path, text in pair.items())
        before = binned()
        (WORK / "hold-minutes").touch()
        try:
            browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
            holding = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then(m => m.minutes !== null)"), 15)
            refused = browser.execute_script("return window.__TAURI__.core.invoke('previous_forgotten', {name: arguments[0], step: 'transcript', id: 'transcript-previous.jsonl'})"
                                             ".then(() => null, (why) => String(why?.message ?? why))", meeting.name)
            kept_then = as_written() and came(before, "") == []
            browser.execute_script("return window.__TAURI__.core.invoke('making_cancelled', {name: arguments[0]})", meeting.name)
            wait_for(browser, lambda b: b.execute_script(idle), 15)
        finally:
            (WORK / "hold-minutes").unlink(missing_ok=True)
            (WORK / "held-minutes").unlink(missing_ok=True)
        check("the transcript's kept version not deleted while the meeting is being made: refused, every file as it was, nothing in the trash",
              holding and refused is not None and kept_then and as_written(), [holding, refused, kept_then, sorted(binned())])
        page()
        # Both kept, each card's « Versions » lists its own step alone (D160, S3).
        own_rows = []
        for step in ("minutes", "transcript"):
            own_rows.append(sorted({row[0] for row in versions(browser, step) or []}))
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            wait_for(browser, lambda b: not b.execute_script(rows), 3)
        versions(browser, "transcript")
        check("both kept: the summary's card's « Versions » lists the summary's alone, the transcript's the transcript's alone (D160)",
              own_rows == [["minutes"], ["transcript"]], own_rows)
        if browser.find_elements(By.ID, "transcript-seen-0"):
            press(browser, "transcript-seen-0")
        heard = browser.execute_script(seen, "transcript")
        check("the transcript's kept version seen the same way: its lines, their time and text, read-only (part 4b-2c)",
              heard is not None and heard[:2] == ["true", True] and "[00:00]" in heard[4] and "premiere." in heard[4] and "deuxieme" not in heard[4]
              and heard[5] == 0 and heard[6] == ["Revenir à cette version"], heard)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        wait_for(browser, lambda b: not b.execute_script(rows), 3)
        forget("transcript")
        both = wait_for(None, lambda b: not transcript_kept.exists() and not kept.exists(), 10)
        check("the transcript's kept version deleted with the summary made on it, both to the trash; the current ones untouched (#1070)",
              both and held(transcript) == pair[transcript] and held(current) == pair[current]
              and came(before, "transcript-previous") == [pair[transcript_kept]] and came(before, "minutes-previous") == [pair[kept]],
              [both, held(transcript_kept)[:60], held(kept)[:60], sorted(set(binned()) - set(before))])


def versions_tidied(now: dt.datetime) -> None:
    """VT. D194 (#1646): « Versions » stays open after a kept version is deleted, so several are tidied in one visit:
    the row gone, its status line saying what was deleted, announced (`role=status`, `aria-live`), the focus on the next
    row's first button, the previous row's when it was the last, « Fermer » when none is left; the files on disk read
    after each delete; axe-core clean on the dialog after a delete, in French and English, light and dark. « Revenir à
    cette version » still closes it, said with « Annuler »: VE's check."""
    print("VT. « Versions » stays open after a delete, the focus on the next row, what was deleted said (D194)")
    state = ("const d = document.querySelector('dialog.versions-dialog[open]'); const t = document.getElementById('versions-said');"
             " return d ? {lines: [...d.querySelectorAll('.version[data-which=previous] .provenance')].map((p) => p.textContent),"
             " said: t && t.textContent ? t.textContent : null, live: t ? [t.getAttribute('role'), t.getAttribute('aria-live')] : null,"
             " region: t ? {hidden: t.hidden, shown: getComputedStyle(t).display !== 'none' && getComputedStyle(t).visibility !== 'hidden',"
             " text: t.textContent, inDialog: d.contains(t)} : null,"
             " focused: document.activeElement?.id ?? null} : null")
    made = lambda hour: ("---\ncontract: minutes/v4\nmade: 2026-10-18T" + f"{hour}" + ":00:00+02:00\nprovider: local\nmodel: qwen3:14b\ncontext: null\n---\n\n"
                         "## Points saillants\n\nLa version de " + f"{hour}" + " h.\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n")
    for language, short, confirm, said in (("fr_FR.UTF-8", "fr", "Supprimer", "Version précédente supprimée ({})."),
                                           ("en_US.UTF-8", "en", "Delete", "Previous version deleted ({}).")):
        meetings = WORK / f"versions-tidied-{short}"
        meeting = meetings / "2026-10-18_12-00"
        session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
        (meeting / "minutes.md").write_text(made(17))
        (meeting / "versions").mkdir()
        # Three kept, the oldest first by their names, as versions.rs names them (`minutes-<seconds>.md`).
        texts = {hour: made(hour) for hour in (14, 15, 16)}
        for hour, text in texts.items():
            (meeting / "versions" / f"minutes-{1760788800 + hour * 3600}.md").write_text(text)
        window = Window(meetings, language, 'after = "nothing"\nreminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
        with window as browser:
            browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-versions"), 10)
            press(browser, "minutes-versions")
            wait_for(browser, lambda b: (b.execute_script(state) or {}).get("lines", []) and len(b.execute_script(state)["lines"]) == 3, 5)
            lines = (browser.execute_script(state) or {"lines": []})["lines"]

            def forget(place, left):
                """The row at `place` deleted, confirmed; waited for until `left` kept ones are on disk and listed."""
                if browser.find_elements(By.ID, f"minutes-forget-{place}"):
                    press(browser, f"minutes-forget-{place}")
                    wait_for(browser, lambda b: b.execute_script("return document.getElementById('ask-title')?.closest('dialog[open]')"), 3)
                    browser.execute_script("[...document.getElementById('ask-title').closest('dialog').querySelectorAll('button')]"
                                           ".find((b) => b.textContent.trim() === arguments[0]).click()", confirm)
                wait_for(None, lambda b: sorted(kept_versions(meeting, "minutes")) == sorted(texts[h] for h in left), 10)
                # This delete's own sentence: the one before it is still there until the list is drawn again, and the
                # focus moves with this one, in the same task.
                wait_for(browser, lambda b: (b.execute_script(state) or {}).get("said") == said.format(lines[place])
                         and len(b.execute_script(state)["lines"]) == len(left), 5)
                return browser.execute_script(state), sorted(kept_versions(meeting, "minutes")) == sorted(texts[h] for h in left)

            # The live region is in the accessibility tree before its first change, empty: one added or unhidden with its
            # text is not reliably announced (MDN's ARIA live regions; Orca, VoiceOver).
            opened = browser.execute_script(state) or {}
            check(f"{short}: before any delete, the status line is drawn in the dialog, empty, neither hidden nor display:none,"
                  " role=status and aria-live=polite (D194)",
                  opened.get("region") == {"hidden": False, "shown": True, "text": "", "inDialog": True}
                  and opened.get("live") == ["status", "polite"] and opened.get("said") is None,
                  {"region": opened.get("region"), "live": opened.get("live")})
            # Newest first: place 0 at 16 h, 1 at 15 h, 2 at 14 h. The middle one first.
            middle, on_disk = forget(1, (14, 16))
            check(f"{short}: three kept, the middle one deleted: the dialog open without its row, its status line saying which, announced,"
                  " the focus on the next row's first button; on disk, the other two kept (D194)",
                  len(lines) == 3 and on_disk and middle and middle["lines"] == [lines[0], lines[2]] and middle["said"] == said.format(lines[1])
                  and middle["live"] == ["status", "polite"] and middle["focused"] == "minutes-seen-2",
                  {"lines": lines, "after": middle, "on_disk": on_disk})
            was = browser.execute_script("return document.documentElement.getAttribute('data-theme')")
            found = {}
            for theme in ("light", "dark"):
                browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
                found[theme] = axe_violations(browser)
            browser.execute_script("const r = document.documentElement; if (arguments[0] === null) r.removeAttribute('data-theme');"
                                   " else r.setAttribute('data-theme', arguments[0])", was)
            check(f"{short}: the dialog after a delete, light and dark: no violation of axe's WCAG 2.2 A and AA rules (D194)",
                  found == {"light": [], "dark": []}, found)
            last, on_disk = forget(2, (16,))
            check(f"{short}: the last row deleted: the focus on the previous row's first button; on disk, one kept (D194)",
                  on_disk and last and last["lines"] == [lines[0]] and last["said"] == said.format(lines[2]) and last["focused"] == "minutes-seen-0",
                  {"after": last, "on_disk": on_disk})
            none, on_disk = forget(0, ())
            check(f"{short}: none left: the focus on « Fermer », the summary untouched on disk (D194)",
                  on_disk and none and none["lines"] == [] and none["said"] == said.format(lines[0]) and none["focused"] == "versions-close"
                  and (meeting / "minutes.md").read_text() == made(17),
                  {"after": none, "on_disk": on_disk})
            press(browser, "versions-close")
            closed = wait_for(browser, lambda b: b.execute_script(state) is None and b.execute_script("return document.activeElement?.id") == "minutes-redo", 5)
            check(f"{short}: « Fermer »: the dialog closed, the focus on the card's « Refaire… », its « Versions » gone with the last kept (D160)",
                  closed and not browser.find_elements(By.ID, "minutes-versions"),
                  [browser.execute_script(state), browser.execute_script("return document.activeElement?.id")])


def previous_transcript_back(now: dt.datetime) -> None:
    """CK. D113, D189, the transcript: made again, the one it replaced stays in the meeting's `versions/`, which no step
    reads, in place of going to the trash, whatever the number kept before; « Refaire ▾ › Versions » offers each with its
    time and model (D121 4a); made current, the one shown is kept in its place. An older meeting's
    `transcript-previous.jsonl` is one of its kept versions. In French."""
    print("CK. a transcript made again keeps the one it replaced, the page offering it back with its time and model; going back swaps them (D113)")
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)")
    meetings = WORK / "previous-transcript"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    first = ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-tiny-first","language":"fr","context":null}\n'
             '{"type":"segment","speaker":"me","track":"local","start":0.5,"end":1.5,"text":"La première version."}\n'
             '{"type":"complete","duration":2.0,"made":"2026-10-18T13:00:00+02:00"}\n')
    current = meeting / "transcript.jsonl"
    current.write_text(first)
    data = WORK / "data-previous-transcript"
    models = data / "kitokey" / "models"
    models.mkdir(parents=True)
    a, b = models / "ggml-tiny-a.bin", models / "ggml-tiny-b.bin"
    for model in (a, b):
        model.write_bytes(b"\0" * 16)
    # No summary follows: the transcript's version alone is judged here; CJ judges the summary's.
    window = Window(meetings, "fr_FR.UTF-8", f'after = "nothing"\nreminder = false\nmodel = "{a}"\n')
    window.env.update(XDG_DATA_HOME=str(data))
    previous = meeting / "transcript-previous.jsonl"
    kept = lambda: kept_versions(meeting, "transcript")
    # A state of its own for a sequence: no version in versions/, an older meeting's files written by hand.
    unkept = lambda: shutil.rmtree(meeting / "versions", ignore_errors=True)
    asides = lambda: sorted(p.name for p in meeting.iterdir() if p.name.startswith("transcript") and p.name not in ("transcript.jsonl", "transcript-previous.jsonl"))
    held = lambda path: path.read_text() if path.is_file() else "the file absent"
    redo = lambda browser, model: browser.execute_script(
        "window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})", meeting.name, str(model))
    with window as browser:
        page = lambda: (browser.execute_script("location.hash = '#/'"),
                        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}"),
                        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .lines") and b.execute_script(idle), 15))
        page()
        check("no version replaced yet: nothing offered back (D113)", version_kept(browser, "transcript") is None, version_kept(browser, "transcript"))
        redo(browser, a)
        made = wait_for(browser, lambda b: "Refait avec ggml-tiny-a." in held(current) and b.execute_script(idle), 15)
        second = held(current)
        check("made again: the one replaced kept in versions/, nothing else set aside (D113, D189)",
              made and kept() == [first] and asides() == [], [len(kept()), asides()])
        page()
        offered = wait_for(browser, lambda b: version_kept(b, "transcript"), 10)
        got = version_kept(browser, "transcript") or ""
        check("the card’s « Versions » offers the kept one, with its time and model (D113, D121 4a)",
              offered and "18 oct." in got and "first" in got.lower(), got)
        # Pressed when it is there; absent, the rows below fail saying so, never raise.
        if offered:
            version_back(browser, "transcript")
        swapped = offered and wait_for(None, lambda b: held(current) == first and kept() == [second], 10)
        shown = wait_for(browser, lambda b: "La première version." in b.execute_script(
            "return document.querySelector('#meeting .lines')?.textContent ?? ''"), 10)
        named = wait_for(browser, lambda b: "tiny a" in (version_kept(b, "transcript") or "").lower(), 10)
        check("pressed: the one kept made current, the one shown kept in its place, the page offering it (D113, D189)",
              swapped and shown and named, [version_kept(browser, "transcript") or "the button absent", asides()])
        redo(browser, b)
        again = wait_for(browser, lambda b_: "Refait avec ggml-tiny-b." in held(current) and b_.execute_script(idle), 15)
        check("the next redo: both earlier ones kept in versions/, nothing else set aside (D189)",
              again and kept() == sorted([first, second]) and asides() == [], [len(kept()), asides()])
        # ines' rows of #1070. T7: a person's correction stays with its version, back and then forward.
        browser.execute_script("return window.__TAURI__.core.invoke('transcript_corrected', {name: arguments[0], track: 'local', start: 0.0,"
                               " text: 'Corrigé à la main.'})", meeting.name)
        corrected = wait_for(None, lambda b_: "Corrigé à la main." in held(current), 5)
        mine = held(current)
        swaps = []
        for _ in range(2):
            page()
            if wait_for(browser, lambda b_: version_kept(b_, "transcript"), 10):
                version_back(browser, "transcript")
            # The newest kept made current: the one made before it, then the corrected one again.
            swaps.append(wait_for(None, lambda b_: held(current) == (second if not swaps else mine), 10))
        check("a correction stays with its version, back and then forward (#1070, T7)",
              corrected and swaps == [True, True] and kept() == sorted([first, second]), [corrected, swaps, held(current)[-160:]])
        # T8: a redo that fails, or is cancelled, leaves both versions as they were, nothing set aside nor trashed.
        trash = data / "Trash" / "files"
        binned = lambda: sorted(p.name for p in trash.iterdir()) if trash.exists() else []
        before = (held(current), kept(), binned())
        (WORK / "fail-hearing").touch()
        try:
            redo(browser, a)
            failed = wait_for(browser, lambda b_: b_.execute_script(idle), 15)
        finally:
            (WORK / "fail-hearing").unlink(missing_ok=True)
        after_failure = (held(current), kept(), binned())
        (WORK / "hold-hearing").touch()
        try:
            redo(browser, a)
            holding = wait_for(None, lambda b_: (WORK / "held-hearing").exists(), 15)
            browser.execute_script("return window.__TAURI__.core.invoke('making_cancelled', {name: arguments[0]})", meeting.name)
            cancelled = wait_for(browser, lambda b_: b_.execute_script(idle), 15)
        finally:
            (WORK / "hold-hearing").unlink(missing_ok=True)
            (WORK / "held-hearing").unlink(missing_ok=True)
        after_cancel = (held(current), kept(), binned())
        check("a redo that fails or is cancelled leaves both versions as they were, nothing set aside, nothing in the trash (#1070, T8)",
              failed and holding and cancelled and after_failure == before and after_cancel == before and asides() == [],
              [failed, holding, cancelled, after_failure == before, after_cancel == before, asides()])
        # T9 starts from versions of its own: what T8 leaves is T8's to judge, never carried into T9 (a failed redo taken as
        # written, `fail`, would otherwise redden T9 too).
        current.write_text(second)
        unkept()
        previous.write_text(first)
        # T9: a versions/ that refuses (D189) — the one replaced cannot join it — keeps the one set aside where it is, the
        # older meeting's kept one untouched, and says so.
        (meeting / "versions").mkdir()
        notified = WORK / "notified-previous-transcript"
        monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                                   stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
        (meeting / "versions").chmod(0o500)
        try:
            time.sleep(0.5)
            redo(browser, b)
            redone = wait_for(browser, lambda b_: b_.execute_script(idle) and "Refait avec ggml-tiny-b." in held(current), 15)
            said = wait_for(None, lambda b_: "Ancienne transcription conservée" in notified.read_text(), 10)
        finally:
            (meeting / "versions").chmod(0o700)
            monitor.terminate()
        kept_aside = asides()
        check("a versions/ that refuses: the older meeting's transcript-previous.jsonl stays, the one replaced set aside beside it, and it is said (#1070, T9, D189)",
              redone and said and held(previous) == first and len(kept_aside) == 1 and kept_aside[0] in notified.read_text(),
              [redone, said, held(previous)[:60], kept_aside])
        for name in kept_aside:
            (meeting / name).unlink()
        # T10 (the coordinator's decision, 2026-11-21): a transcript and the summary made from it are one version.
        stamp = lambda at, text: ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-' + text + '","language":"fr","context":null}\n'
                                  '{"type":"segment","speaker":"me","track":"local","start":0.5,"end":1.5,"text":"' + text + '."}\n'
                                  '{"type":"complete","duration":2.0,"made":"' + at + '"}\n')
        summary = lambda at, said_: ('---\ncontract: minutes/v4\nmade: ' + at + '\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n'
                                     '## Points saillants\n\n' + said_ + '\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n')
        minutes_now, minutes_kept = meeting / "minutes.md", meeting / "minutes-previous.md"
        unkept()
        current.write_text(stamp("2026-10-18T15:00:00+02:00", "deuxieme"))
        previous.write_text(stamp("2026-10-18T13:00:00+02:00", "premiere"))
        minutes_now.write_text(summary("2026-10-18T15:05:00+02:00", "Sur la deuxième."))
        minutes_kept.write_text(summary("2026-10-18T13:05:00+02:00", "Sur la première."))
        page()
        if wait_for(browser, lambda b_: version_kept(b_, "transcript"), 10):
            version_back(browser, "transcript")
        paired = wait_for(None, lambda b_: "premiere" in held(current) and "Sur la première." in held(minutes_now)
                          and "deuxieme" in "".join(kept()) and "Sur la deuxième." in "".join(kept_versions(meeting, "minutes")), 10)
        check("an older meeting's kept transcript made current brings its summary back with it, the two shown kept as one version (#1070, T10, D189)",
              paired, [held(current)[-80:], held(minutes_now)[-120:]])
        other = ("const m = document.getElementById('making');"
                 " return m && m.getClientRects().length ? document.getElementById('making-step').textContent : null")
        unkept()
        minutes_kept.unlink(missing_ok=True)
        current.write_text(stamp("2026-10-18T15:00:00+02:00", "deuxieme"))
        previous.write_text(stamp("2026-10-18T13:00:00+02:00", "premiere"))
        minutes_now.write_text(summary("2026-10-18T15:05:00+02:00", "Sur la deuxième."))
        page()
        alone = browser.execute_script(other) is None
        if wait_for(browser, lambda b_: version_kept(b_, "transcript"), 10):
            version_back(browser, "transcript")
        page()
        # « Versions » is the transcript's card's (D160): the summary's tab chosen again, as a person would to read it.
        show_tab(browser, "minutes")
        said_other = wait_for(browser, lambda b_: b_.execute_script(other), 10)
        check("no previous summary: once back, the page says the summary was made on the other version, never as this one's (#1070, T10)",
              alone and said_other and browser.execute_script(other) == "Le compte rendu a été fait sur une autre version de la transcription." and "Sur la deuxième." in held(minutes_now),
              [alone, browser.execute_script(other)])
        # Kept, it is the meeting's: in its text's weight, and in the trash with it. Weighed with it and without it — set
        # outside the folder a moment, then back —: the difference is its size exactly (ines, #1225: « at least the two
        # transcripts » held whatever was counted, the summaries and session.json covering the gap).
        weight = lambda: browser.execute_script("return window.__TAURI__.core.invoke('listed')"
                                                ".then((l) => l.sessions.filter((s) => s.folder.endsWith(arguments[0])).map((s) => s.text))", meeting.name)
        kept_file = next(iter(sorted((meeting / "versions").glob("transcript-*.jsonl"))), None)
        kept_size = kept_file.stat().st_size if kept_file else None
        with_it = weight()
        outside = WORK / f"{meeting.name}-transcript-kept.jsonl"
        if kept_file:
            kept_file.rename(outside)
        try:
            without_it = weight()
        finally:
            if outside.is_file():
                outside.rename(kept_file)
        check("a kept transcript counts in the meeting's text weight, its size exactly (D113, D189)",
              kept_size is not None and len(with_it) == 1 and len(without_it) == 1 and with_it[0] - without_it[0] == kept_size,
              [with_it, without_it, kept_size])
        browser.execute_script("window.__TAURI__.core.invoke('freed', {names: [arguments[0]], whole: true})", meeting.name)
        # Its trash is under the data folder this scenario names for its models.
        trashed = data / "Trash" / "files" / meeting.name
        gone = wait_for(None, lambda b_: not meeting.exists(), 10)
        check("the meeting moved to the trash takes its kept transcripts with it (D113, D189)",
              gone and len(kept_versions(trashed, "transcript")) == 1, [meeting.exists(), sorted(p.name for p in trashed.iterdir()) if trashed.exists() else None])
