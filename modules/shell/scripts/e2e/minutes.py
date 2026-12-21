"""The window's e2e: minutes (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import re
import subprocess
import threading
import time
import wave
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, shot_themed
from e2e.page import TOAST_WATCH, press, said_in_place, show_tab, toast_now, toast_said
from e2e.report import LINES, check
from e2e.standins import WORK, own_engine
from e2e.window import Window, session, stop_from_small, wait_for


def minutes_copied(now: dt.datetime) -> None:
    """AJ. A meeting's minutes copied in one click, ready to paste where the user writes (D45)."""
    print("AJ. the minutes copied in one click: their Markdown, titled as the page names them, « Copié » said in place (D45)")
    meetings = WORK / "copying"
    written, none_, broken = (meetings / name for name in ("2026-10-28_09-00", "2026-10-28_10-00", "2026-10-28_11-00"))
    for folder in (written, none_, broken):
        session(folder, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    (written / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
    (broken / "minutes.md").write_text("pas un compte rendu\n")
    # Two lines, two speakers: the page's own words for each, a voice told in the second (D109).
    (written / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":"2","start":75.0,"end":77.0,"text":"Le devis part vendredi."}\n'
        '{"type":"complete","duration":77.0}\n')
    expected = ("## Points saillants\n\nLe budget est validé.\n\n## Actions\n\n- Envoyer le devis — Inès — vendredi\n\n"
                "## Points clés\n\n- Rien\n")
    # The clipboard stood in: what the page writes is kept on the page, never the user's own clipboard —
    # each item by its types and their text (D109: rich text and Markdown together).
    stand_in = ("window.__copied = []; const refuse = arguments[0];"
                "Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {"
                " writeText: (text) => refuse ? Promise.reject(new Error('refused')) : (window.__copied.push({'text/plain': text}), Promise.resolve()),"
                " write: async (items) => { if (refuse) throw new Error('refused');"
                "  for (const item of items) window.__copied.push(Object.fromEntries(await Promise.all("
                "   item.types.map(async (type) => [type, await (await item.getType(type)).text()])))); }}})")
    status = "return document.getElementById('minutes-copied')?.textContent ?? null"
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.execute_script(f"location.hash = '#/meeting/{written.name}'")
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes"), 10)
        # D121, criterion 3 (part 3b): Refaire is the bar's alone — the card keeps no « Refaire… » beside its copy.
        beside = browser.execute_script(
            "const c = document.getElementById('copy-minutes'); return c && [c.nextElementSibling?.id ?? null, !!document.querySelector('.minutes [id^=redo-]')]")
        check("a meeting with minutes offers « Copier le compte rendu », and no « Refaire… » on its card (D121)",
              offered and beside == [beside[0], False] and beside[0] != "redo-minutes"
              and browser.find_element(By.ID, "copy-minutes").get_attribute("aria-label") == "Copier le compte rendu", beside)
        browser.execute_script(stand_in, False)
        browser.execute_script(TOAST_WATCH)
        press(browser, "copy-minutes")
        said = wait_for(browser, lambda b: toast_now(b) == ["status", "Copié", True, True], 3)
        if said:
            for theme in ("light", "dark"):
                shot_themed(browser, f"d120-toast-copied-{theme}", theme)
        copied = browser.execute_script("return window.__copied")
        check("clicked: their Markdown copied, without the front matter, titled as the page names them; « Copié » said by the window's toast, nothing in place (D120)",
              said and len(copied) == 1 and copied[0].get("text/plain") == expected and said_in_place(browser, "Copié") == [],
              (copied, toast_now(browser), said_in_place(browser, "Copié")))
        # With it, the same as rich text, its headings and lists kept where it is pasted (D109).
        html = copied[0].get("text/html", "") if len(copied) == 1 else ""
        check("clicked: the same as rich text in one copy, its three headings and its list item, no front matter (D109)",
              html.count("<h2") == 3 and "<li>Envoyer le devis — Inès — vendredi</li>" in html and "Points saillants" in html and "contract:" not in html,
              sorted(copied[0]) if len(copied) == 1 else copied)
        gone = wait_for(browser, lambda b: toast_said(b)[:1] and toast_said(b)[0][1] is not None, 8)
        check("« Copié » said for five seconds, then gone (D120)", gone and toast_said(browser)[:1] and 4500 <= toast_said(browser)[0][1] <= 6000, toast_said(browser))
        browser.execute_script(stand_in, True)
        press(browser, "copy-minutes")
        refused = wait_for(browser, lambda b: b.execute_script(status) == "Impossible de copier le compte rendu.", 3)
        check("the clipboard refused: one sentence says so, the minutes as they were",
              refused and browser.find_elements(By.CSS_SELECTOR, "#meeting .minutes .body h2"), browser.execute_script(status))
        # The transcript copied too, each line with when and who said it, as the page names them (D109).
        browser.execute_script(stand_in, False)
        browser.execute_script(TOAST_WATCH)
        press(browser, "copy-transcript")
        told = wait_for(browser, lambda b: toast_now(b) == ["status", "Copié", True, True], 3)
        lines = browser.execute_script("return window.__copied")
        check("« Copier la transcription »: each line with its time and who said it, as the page names them; « Copié » said by the window's toast, nothing in place (D109, D120)",
              told and lines == [{"text/plain": "[00:00] Vous\u00a0: Bonjour.\n[01:15] Voix 2\u00a0: Le devis part vendredi.\n"}]
              and said_in_place(browser, "Copié") == [], (lines, toast_now(browser), said_in_place(browser, "Copié")))
        browser.execute_script(stand_in, True)
        press(browser, "copy-transcript")
        said_back = "return document.getElementById('transcript-copied')?.textContent"
        refused = wait_for(browser, lambda b: b.execute_script(said_back) == "Impossible de copier la transcription.", 3)
        check("the clipboard refused the transcript: one sentence says so (D109)", refused, browser.execute_script(said_back))
        # The real clipboard, the run's own private session's (WAYLAND_DISPLAY, never the user's): what a
        # paste elsewhere reads, its two types (D109, the harness proved to read them).
        browser.execute_script("delete navigator.clipboard")
        press(browser, "copy-minutes")
        wait_for(browser, lambda b: toast_now(b)[1] == "Copié", 3)
        # Each read as bytes, said in UTF-8 as an application asks for it: GTK offers the text in UTF-8 under
        # `text/plain;charset=utf-8`, and under the bare `text/plain` in its legacy Latin-1 (s109ok).
        pasted = lambda *how: subprocess.run(["wl-paste", "--no-newline", *how], capture_output=True, timeout=5)
        said = lambda run: run.stdout.decode("utf-8", errors="replace")
        types = said(pasted("--list-types")).split()
        rich, plain = said(pasted("--type", "text/html")), said(pasted("--type", "text/plain;charset=utf-8"))
        check("the session's clipboard, read as a paste reads it: text/html with its headings, text/plain its Markdown (D109)",
              "text/html" in types and "text/plain;charset=utf-8" in types and rich.count("<h2") == 3 and plain.strip() == expected.strip(),
              [types, rich[:80], plain[:80]])
        for folder, why in ((none_, "without minutes"), (broken, "with minutes that do not read")):
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == folder.name
                     and b.find_elements(By.CSS_SELECTOR, "#meeting .minutes .none"), 10)
            check(f"a meeting {why} offers no copy", not browser.find_elements(By.ID, "copy-minutes"))


def summaries_to_a_folder(now: dt.datetime) -> None:
    """CF. D109, criterion 3: a folder chosen in Settings for « Exporter chaque compte rendu »; each
    summary written from then on is written there too, in Markdown, named by the meeting's date and
    time, through `kitokey-export` as exporting/v1 starts it; a confidential meeting never (D60), its
    page saying so; a folder that cannot be written said on the meeting's page, the summary kept in the
    meeting; « Ne plus exporter » ends it. In French and in English."""
    print("CF. every new summary written to the folder chosen, in Markdown, named by its meeting; never a confidential one; a refusal said (D109)")
    words_of = {
        "fr": {"none": "Aucun dossier", "help": "Chaque nouveau compte rendu est aussi écrit dans ce dossier, en Markdown, nommé par la date et l’heure de la réunion. Refaire un compte rendu remplace son fichier dans le dossier.",
               "confidential": "Confidentielle\u00a0: pas exportée.",
               "failed": "Impossible d’écrire le compte rendu dans le dossier d’export. Choisissez un autre dossier dans les Réglages."},
        "en": {"none": "No folder", "help": "Each new summary is also written to this folder, in Markdown, named by the meeting’s date and time. Redoing a summary replaces its file in the folder.",
               "confidential": "Confidential: not exported.",
               "failed": "Kitokey could not write the summary to the export folder. Choose another folder in Settings."},
    }
    settings = 'after = "nothing"\nreminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.minutes === null)"
    said = "const s = document.getElementById('export-said'); return s && s.getClientRects().length ? s.textContent : ''"
    shown = lambda b, id_: bool(b.find_elements(By.ID, id_)) and b.find_element(By.ID, id_).is_displayed()
    for language, short in (("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")):
        said_here = words_of[short]
        meetings = WORK / f"to-folder-{short}"
        plain, secret = meetings / "2026-10-18_12-00", meetings / "2026-10-18_13-00"
        for folder in (plain, secret):
            session(folder, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
            (folder / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
        (secret / "confidential").touch()
        out = WORK / f"exported-{short}"
        out.mkdir()
        window = Window(meetings, language, settings)
        kept = lambda: window.file.read_text()
        try:
            with window as browser:
                # Settings: no folder yet; the help says what goes there, how it is named, and that a redo replaces.
                browser.execute_script("location.hash = '#/settings/sharing'")
                offered = wait_for(browser, lambda b: shown(b, "export-shown"), 10)
                got = [browser.find_element(By.ID, "export-shown").text if offered else None,
                       browser.find_element(By.ID, "export-help").text if shown(browser, "export-help") else None, shown(browser, "export-stop")]
                check(f"{short}: Settings offer « Exporter chaque compte rendu », no folder yet, its help said (D109)",
                      got == [said_here["none"], said_here["help"], False], got)
                # A folder typed where its path shows, as the meetings' folder is: kept by the settings.
                if offered:
                    browser.find_element(By.ID, "export-shown").click()
                    field = wait_for(browser, lambda b: shown(b, "export-folder"), 5) and browser.find_element(By.ID, "export-folder")
                    if field:
                        field.send_keys(str(out), Keys.ENTER)
                chosen = wait_for(browser, lambda b: f'export = "{out}"' in kept() and shown(b, "export-stop"), 5)
                check(f"{short}: the folder typed is kept by the settings, « Ne plus exporter » offered (D109)", chosen, kept())
                # A summary written: written to the folder too, named by its meeting, through kitokey-export.
                (WORK / "export-args").unlink(missing_ok=True)
                browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", plain.name)
                target = out / f"{plain.name}.md"
                # Read as a file there or not: a mutant that writes nothing fails the rows, never raises.
                held = lambda path: path.read_text() if path.is_file() else "the file absent"
                written = wait_for(browser, lambda b: target.is_file() and b.execute_script(idle), 15)
                args = (WORK / "export-args").read_text().strip() if (WORK / "export-args").exists() else ""
                given = json.loads((WORK / "export-input").read_text()) if written else {}
                check(f"{short}: the summary written is written to the folder too, named by its meeting, its Markdown the minutes' (D109)",
                      written and held(target) == held(plain / "minutes.md"), sorted(p.name for p in out.iterdir()))
                check(f"{short}: through kitokey-export as exporting/v1 starts it: md, the language, the summary alone; where to write on its input (D109)",
                      args == f"{plain} --format md --lang {short} --without-transcript" and given.get("to") == str(target)
                      and all(given.get(key) for key in ("name", "transcript", "me", "others", "time", "speaker", "text")), [args, given])
                # A confidential meeting: its summary written in it, never to the folder; its page says so.
                browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", secret.name)
                made = wait_for(browser, lambda b: (secret / "minutes.md").is_file() and b.execute_script(idle), 15)
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{secret.name}")
                told = wait_for(browser, lambda b: b.execute_script(said) == said_here["confidential"], 10)
                check(f"{short}: a confidential meeting's summary never goes to the folder, its page says so (D60, D109)",
                      made and told and not (out / f"{secret.name}.md").exists(), [browser.execute_script(said), sorted(p.name for p in out.iterdir())])
                # A folder that cannot be written: said on the meeting's page, the summary kept in the meeting.
                (WORK / "export-refuse").touch()
                before = held(target)
                browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", plain.name)
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{plain.name}")
                refused = wait_for(browser, lambda b: b.execute_script(said) == said_here["failed"], 15)
                check(f"{short}: a folder that cannot be written is said on the meeting's page, never skipped silently; the summary kept (D109)",
                      refused and (plain / "minutes.md").is_file() and held(target) == before, browser.execute_script(said))
                (WORK / "export-refuse").unlink()
                # « Ne plus exporter »: the folder forgotten, a summary written after it written nowhere else.
                browser.execute_script("location.hash = '#/settings/sharing'")
                stop = wait_for(browser, lambda b: shown(b, "export-stop"), 10) and browser.find_element(By.ID, "export-stop")
                if stop:
                    stop.click()
                forgot = wait_for(browser, lambda b: "export =" not in kept() and b.find_element(By.ID, "export-shown").text == said_here["none"], 5)
                (WORK / "export-args").unlink(missing_ok=True)
                browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", plain.name)
                again = wait_for(browser, lambda b: b.execute_script(idle) and (plain / "minutes.md").is_file(), 15)
                time.sleep(1)
                check(f"{short}: « Ne plus exporter » forgets the folder; a summary written after it goes nowhere else (D109)",
                      forgot and again and not (WORK / "export-args").exists(), kept())
        finally:
            (WORK / "export-refuse").unlink(missing_ok=True)


def minutes_checked(now: dt.datetime) -> None:
    """AU. Minutes of `minutes/v3`: what the call cost on the maker's line alone (D51), and a line's
    time that opens its passage and plays its second (D75); Copy without the times."""
    print("AU. minutes/v3: the cost on the maker's line, nowhere else (D51); a time opens its passage and plays its second, keyboard too; none copied (D75)")
    meetings = WORK / "checking"
    played, freed, unplayable, bare, older, unpriced, secret, dear, early, hollow = (
        meetings / f"2026-10-2{n}_09-00" for n in range(10))
    head = '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
    # A long meeting: a line every two seconds, its passages far below the fold; one that starts within its second.
    said = "".join(
        json.dumps({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": n * 2 + (0.6 if n == 55 else 0.0),
                    "end": n * 2 + 1.5, "text": f"Ligne numéro {n}, inventée pour cet essai."}, ensure_ascii=False) + "\n"
        for n in range(60))
    transcript = head + said + '{"type":"complete","duration":120.0}\n'
    front = ("---\ncontract: minutes/{version}\nmade: 2026-10-13T12:21:00+02:00\nprovider: openrouter.ai\nmodel: anthropic/claude-sonnet\ncontext: null\n{more}---\n\n")
    body = ("## 1.\n\nLe budget est validé.\n\n"
            "## 2.\n\n- Mettre à jour le planning — Marc — aujourd’hui [01:40]\n- Couper un serveur — non précisé — non précisé\n- Relancer le fournisseur — Paul [01:50]\n\n"
            "## 3.\n\n- Un serveur est gardé. [01:10]\n- La salle reste à trouver [12:75]\n")
    priced = "cost: 0.01234\ncurrency: USD\n"
    for folder in (played, unplayable, freed, bare, older, unpriced, secret, dear, early, hollow):
        session(folder, now - dt.timedelta(days=2), 2, {})
    for folder in (played, unpriced, secret):
        with wave.open(str(folder / "local.wav"), "wb") as made:
            made.setnchannels(2)
            made.setsampwidth(3)
            made.setframerate(48000)
            made.writeframes(bytes(6 * 48000 * 120))
        (folder / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
        record = json.loads((folder / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}}
        (folder / "session.json").write_text(json.dumps(record))
    # A track the window cannot play: there, and not playable.
    (unplayable / "local.wav").write_bytes(b"not a sound")
    for folder in (played, freed, unplayable, older, unpriced, secret):
        (folder / "transcript.jsonl").write_text(transcript)
    (secret / "confidential").write_bytes(b"")
    for folder in (played, freed, unplayable, bare, secret):
        (folder / "minutes.md").write_text(front.format(version="v3", more=priced) + body)
    (unpriced / "minutes.md").write_text(front.format(version="v3", more="cost: -1\ncurrency: USD\n") + body)
    (older / "minutes.md").write_text(front.format(version="v2", more=priced) + body)
    (dear / "minutes.md").write_text(front.format(version="v3", more="cost: 1e30\ncurrency: EUR\n") + body)
    # A time before the first line, that line already in view; nothing heard, and a time past the hour.
    (early / "transcript.jsonl").write_text(head + "".join(line for line in said.splitlines(True)[5:]) + '{"type":"complete","duration":120.0}\n')
    (early / "minutes.md").write_text(front.format(version="v3", more="") + "## 1.\n\nRien.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Un début [00:05]\n- Un milieu [01:10]\n")
    (hollow / "transcript.jsonl").write_text(head + '{"type":"complete","duration":0.0}\n')
    (hollow / "minutes.md").write_text(front.format(version="v3", more="") + "## 1.\n\nRien.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Le long [65:00]\n")
    open_ = lambda b, folder: (b.execute_script(f"location.hash = '#/meeting/{folder.name}'"), wait_for(
        b, lambda c: c.execute_script("return document.getElementById('meeting').dataset.name") == folder.name
        and c.find_elements(By.CSS_SELECTOR, "#meeting .minutes .body h2"), 10))
    maker = "return " + LINES.removeprefix("return ").replace("arguments[0]", "'#meeting .minutes .maker'") + "[0]"
    links = "return [...document.querySelectorAll('#meeting .minutes button.line-time')]"
    labels = ("return [...document.querySelectorAll('#meeting .minutes button.line-time')].map(l => [l.textContent, l.getAttribute('aria-label')])")
    row_text = "return [...document.querySelectorAll('#meeting .minutes table.actions tbody tr')].map(r => [...r.cells].map(c => c.textContent.trim()))"
    audio = "const a = document.querySelector('audio.track'); return a ? [a.currentTime, a.paused] : null"
    in_view = ("const l = [...document.querySelectorAll('#meeting .lines li')].find(l => l.textContent.includes(`numéro ${arguments[0]},`));"
               "const r = l.getBoundingClientRect(); return !l.hidden && r.height > 0 && r.top >= 0 && r.bottom <= innerHeight")
    marked = "return document.querySelector('#meeting .lines li.now')?.textContent ?? ''"
    # Where the page stands, whichever element of it scrolls.
    scrolled = "return [...document.querySelectorAll('*')].reduce((sum, e) => sum + e.scrollTop, 0)"
    away = "[...document.querySelectorAll('*')].forEach(e => e.scrollTop = 0)"
    stand_in = ("window.__copied = [];Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {writeText: (text) =>"
                " (window.__copied.push(text), Promise.resolve())}})")
    overflows = ("const wide = [...document.querySelectorAll('#meeting .minutes, #meeting .minutes *')].filter(e => {"
                 "const r = e.getBoundingClientRect(); return !e.closest('th') && r.width > 0 && r.right > innerWidth + 0.5}).map(e => e.tagName + '.' + e.className);"
                 "const page = document.scrollingElement; return [page.scrollWidth - page.clientWidth, wide]")

    for language, short, cost, listen, passage, sections in (
        ("fr_FR.UTF-8", "fr", "0,012 $US", "Écouter à partir de {}", "Voir le passage à {}", ("Points saillants", "Actions", "Points clés")),
        ("en_US.UTF-8", "en", "$0.012", "Play from {}", "Go to {} in the transcript", ("Highlights", "Actions", "Key points")),
    ):
        with Window(meetings, language, "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            open_(browser, played)
            wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
            got = browser.execute_script(maker)
            check(f"{short}: the maker's line ends with the cost, in the window's language, its currency, two significant digits", got.endswith(f" · {cost}"), got)
            # D93, as the decider confirmed it: when first, then the model via its service, then the cost (D51).
            parts = got.split(" · ")
            check(f"{short}: when the minutes were made, then the model via its service, then the cost — none lost (D93)",
                  len(parts) == 3 and re.fullmatch({"fr": r"Compte rendu du 13 oct\. à \d\d:\d\d", "en": r"Summary of Oct 13 at \d\d:\d\d [AP]M"}[short], parts[0])
                  and parts[1].endswith(", via openrouter.ai") and parts[2] == cost, parts)
            colours = browser.execute_script(
                TOKEN_COLOUR + "return [getComputedStyle(document.querySelector('#meeting .minutes .maker')).color, token('--soft')]")
            check(f"{short}: in the soft colour", colours[0] == colours[1], colours)
            got = browser.execute_script(row_text)
            check(f"{short}: an action's row keeps its three cells, the time beside what, out of by when (D46)",
                  got[0] == ["Marc", "Mettre à jour le planning 01:40", "aujourd’hui"]
                  and got[1] == ["non précisé", "Couper un serveur", "non précisé"]
                  and got[2] == ["Relancer le fournisseur — Paul 01:50"], got)
            check(f"{short}: an item that does not split in three keeps its time in its place",
                  browser.execute_script("return document.querySelector('#meeting table.actions td.written button.line-time')?.textContent") == "01:50", got)
            got = browser.execute_script(labels)
            check(f"{short}: each time a link that says what it does; a time out of bounds stays the item's text",
                  got == [[at, listen.format(at)] for at in ("01:40", "01:50", "01:10")]
                  and "[12:75]" in browser.find_element(By.CSS_SELECTOR, "#meeting .minutes .body").text
                  and "[01:" not in browser.find_element(By.CSS_SELECTOR, "#meeting .minutes .body").text, got)
            told = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes button.line-time')].map(l => l.title === l.getAttribute('aria-label') && l.title !== '')")
            check(f"{short}: its words also said to a pointer resting on it", told == [True, True, True], told)
            quiet = browser.execute_script(
                "const l = document.querySelector('#meeting .minutes button.line-time'), s = getComputedStyle(l),"
                " b = getComputedStyle(document.querySelector('#meeting .minutes .body li')); return [parseFloat(s.fontSize) < parseFloat(b.fontSize), s.textDecorationLine, s.backgroundColor]")
            check(f"{short}: small, quiet, and a link by more than its colour", quiet[0] and quiet[1] == "underline" and quiet[2] == "rgba(0, 0, 0, 0)", quiet)
            # D75's link side by side, as it was; under 1400 px it opens the transcript's tab (DE, D121 4b).
            browser.set_window_size(1920, 800)
            wait_for(browser, lambda b: b.execute_script("return !document.querySelector('#meeting [role=tabpanel]')"), 5)
            check(f"{short}: the passages are below the fold before a click", not browser.execute_script(in_view, 50))
            browser.execute_script(links)[0].click()
            shown = wait_for(browser, lambda b: b.execute_script(in_view, 50), 3)
            playing = wait_for(browser, lambda b: (a := b.execute_script(audio)) and not a[1] and 100.0 <= a[0] < 102.0, 8)
            check(f"{short}: a click brings its passage into view and plays from that second", shown and playing, browser.execute_script(audio))
            check(f"{short}: the line being said is marked", "numéro 50," in browser.execute_script(marked) or "numéro 51," in browser.execute_script(marked), browser.execute_script(marked))
            # D26: left where the user puts it, while it plays on across lines.
            browser.execute_script(away)
            at = browser.execute_script(scrolled)
            time.sleep(2.5)
            check(f"{short}: the page does not follow what plays (D26)", browser.execute_script(scrolled) == at and not browser.execute_script(audio)[1],
                  (at, browser.execute_script(scrolled)))
            # By the keyboard alone: Enter, then Space, the focus staying on the link.
            third = browser.execute_script(links)[2]
            browser.execute_script("arguments[0].focus()", third)
            browser.switch_to.active_element.send_keys(Keys.ENTER)
            keyed = wait_for(browser, lambda b: b.execute_script(in_view, 35) and (a := b.execute_script(audio)) and 70.0 <= a[0] < 72.0 and not a[1], 8)
            check(f"{short}: Enter on a time does the same", keyed, browser.execute_script(audio))
            check(f"{short}: the focus stays on the link", browser.execute_script("return document.activeElement.textContent") == "01:10",
                  browser.execute_script("return document.activeElement.outerHTML"))
            outline = browser.execute_script("const a = document.activeElement; return [a.matches(':focus-visible'), getComputedStyle(a).outlineStyle]")
            check(f"{short}: reached by the keyboard, it shows its focus", outline == [True, "solid"], outline)
            # A failure said earlier is not left beside a sound that now plays.
            browser.execute_script("document.getElementById('not-played').textContent = 'dit plus tôt'")
            browser.execute_script(links)[1].send_keys(" ")
            spaced = wait_for(browser, lambda b: b.execute_script(in_view, 55) and (a := b.execute_script(audio)) and 110.0 <= a[0] < 112.0 and not a[1], 8)
            check(f"{short}: Space too, without pausing what plays; a line starting within that second is its passage", spaced, browser.execute_script(audio))
            check(f"{short}: what a failure said before is gone",
                  browser.execute_script("return document.getElementById('not-played').textContent") == "", browser.execute_script("return document.getElementById('not-played').textContent"))
            stop = browser.execute_script("return document.querySelector('#meeting .lines li:has(> .at[tabindex=\"0\"])').textContent")
            check(f"{short}: Tab goes on from its passage, the line starting at 110.6 s for a time of 110", "numéro 55," in stop, stop)
            # A search that hides the passage gives way to it.
            show_tab(browser, "transcript")
            search = browser.find_element(By.ID, "search")
            browser.execute_script("arguments[0].scrollIntoView({block: 'nearest'})", search)
            search.send_keys("numéro 3,")
            wait_for(browser, lambda b: not b.execute_script(in_view, 50))
            # Each line the search keeps marks the words it found (#1078): the transcript's own marks, read nowhere else
            # since the Store's search shot gave way to the recording's (#1126).
            kept = ("return [...document.querySelectorAll('#meeting .transcript .lines li')].filter(l => l.offsetParent)"
                    ".map(l => [...l.querySelectorAll('mark')].map(m => m.textContent))")
            wait_for(browser, lambda b: (lines := b.execute_script(kept)) and all(lines), 3)
            lines = browser.execute_script(kept)
            check(f"{short}: a search marks the words it found in each line it keeps (#1078)",
                  bool(lines) and all(marks and all(m.lower() == "numéro 3," for m in marks) for marks in lines), lines)
            browser.execute_script(links)[0].click()
            check(f"{short}: a passage a search hid is shown, the search given up",
                  wait_for(browser, lambda b: b.execute_script(in_view, 50), 3) and browser.find_element(By.ID, "search").get_attribute("value") == "",
                  browser.find_element(By.ID, "search").get_attribute("value"))
            browser.execute_script("document.querySelector('audio.track').pause()")
            # Copy: D45's body, the times out, every other bracket as written.
            browser.execute_script(stand_in)
            press(browser, "copy-minutes")
            wait_for(browser, lambda b: b.execute_script("return window.__copied.length") == 1, 3)
            expected = (f"## {sections[0]}\n\nLe budget est validé.\n\n## {sections[1]}\n\n- Mettre à jour le planning — Marc — aujourd’hui\n"
                        f"- Couper un serveur — non précisé — non précisé\n- Relancer le fournisseur — Paul\n\n## {sections[2]}\n\n- Un serveur est gardé.\n- La salle reste à trouver [12:75]\n")
            copied = browser.execute_script("return window.__copied")
            check(f"{short}: Copy leaves the times out, D45's body otherwise as it was", copied == [expected], copied)
            # Both widths, both themes: nothing overflows, nothing cut.
            for width, height in ((420, 800), (1100, 800)):
                browser.set_window_size(width, height)
                time.sleep(0.4)
                got = browser.execute_script(overflows)
                check(f"{short}: at {width} px nothing overflows", got[0] <= 0 and got[1] == [], got)
                for theme in ("light", "dark"):
                    browser.execute_script("document.querySelector('#meeting .minutes').scrollIntoView()")
                    shot_themed(browser, f"d75-{short}-{width}-{theme}", theme)

            # The audio freed: the transcript still answers; what is said never promises a sound.
            for folder, why, note in ((freed, "freed", True), (unplayable, "not playable", True)):
                open_(browser, folder)
                wait_for(browser, lambda b: b.find_elements(By.ID, "no-player") and b.find_elements(By.CSS_SELECTOR, "#meeting .lines li"), 10)
                got = browser.execute_script(labels)
                check(f"{short}: its audio {why}: a time brings its passage into view, and says that alone",
                      got == [[at, passage.format(at)] for at in ("01:40", "01:50", "01:10")], got)
                browser.execute_script(away)
                show_tab(browser, "minutes")  # each time from the summary: under 1400 px a time opens the transcript's tab (D121 4b)
                browser.execute_script(links)[0].click()
                shown = wait_for(browser, lambda b: b.execute_script(in_view, 50), 3)
                check(f"{short}: its audio {why}: the passage shown and marked, nothing plays, the page's own sentence kept",
                      shown and "numéro 50," in browser.execute_script(marked) and browser.execute_script(audio) is None
                      and browser.find_element(By.ID, "no-player").is_displayed(), browser.execute_script(marked))
                show_tab(browser, "minutes")  # each time from the summary: under 1400 px a time opens the transcript's tab (D121 4b)
                browser.execute_script(links)[2].click()
                wait_for(browser, lambda b: b.execute_script(in_view, 35), 3)
                check(f"{short}: one passage marked at a time", browser.execute_script(
                    "return document.querySelectorAll('#meeting .lines li.now').length") == 1 and "numéro 35," in browser.execute_script(marked), browser.execute_script(marked))
                show_tab(browser, "minutes")  # each time from the summary: under 1400 px a time opens the transcript's tab (D121 4b)
                browser.execute_script(links)[1].click()
                check(f"{short}: its audio {why}: a time of 110 marks the line starting at 110.6 s, not the one before",
                      wait_for(browser, lambda b: "numéro 55," in b.execute_script(marked), 3), browser.execute_script(marked))
            shot_themed(browser, f"d75-{short}-freed", "dark")
            # Nothing to play, nothing to open: the time as plain text, no link that leads nowhere.
            open_(browser, bare)
            times = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes .body time')].map(t => [t.textContent, t.closest('button') === null, t.tabIndex])")
            check(f"{short}: no audio, no transcript: each time is quiet text, no link", browser.execute_script(labels) == []
                  and times == [["01:40", True, -1], ["01:50", True, -1], ["01:10", True, -1]], times)
            got = browser.execute_script(row_text)
            check(f"{short}: and its row keeps its three cells", got[0] == ["Marc", "Mettre à jour le planning 01:40", "aujourd’hui"], got)
            # A transcript that holds no line: nothing to open, no link; the time as the page writes it.
            open_(browser, hollow)
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .minutes .body time"), 5)
            times = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes .body time')].map(t => t.textContent)")
            check(f"{short}: a transcript with no line: no link, and past the hour the time reads as the transcript writes it",
                  browser.execute_script(labels) == [] and times == ["01:05:00"], times)
            # Side by side (under 1400 px a time opens the transcript's tab: DE, D121 4b), the size before it given back.
            before_size = browser.get_window_size()
            browser.set_window_size(1920, 800)
            try:
                open_(browser, early)
                wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .lines li"), 10)
                # A time before the first line: that line is its passage.
                browser.execute_script("arguments[0].click()", browser.execute_script(links)[0])
                check(f"{short}: a time before the first line opens that line", wait_for(browser, lambda b: "numéro 5," in b.execute_script(marked), 3),
                      browser.execute_script(marked))
                # In view already, the page stays: the line of the time clicked, in the middle of the transcript, brought into
                # view off the centre of a pane that has scrolled to it (a scroll to the centre or the start would move it);
                # then its time clicked, nothing moves.
                browser.execute_script(away)
                centred = browser.execute_script(
                    "const l = [...document.querySelectorAll('#meeting .lines li')].find(l => l.textContent.includes('numéro 35,'));"
                    " if (!l) return 'no line'; l.scrollIntoView({block: 'end'});"
                    " const pane = [...document.querySelectorAll('*')].find(e => e.scrollTop > 0 && e.contains(document.getElementById('meeting')));"
                    " if (pane) pane.scrollTop += 40; return !!pane")
                check(f"{short}: precondition: the pane has scrolled (scrollTop > 0) to the line of 01:10", centred is True,
                      "the example's transcript is too short for this case" if centred is False else centred)
                check(f"{short}: precondition: that line in view before the click", browser.execute_script(in_view, 35))
                off = browser.execute_script(
                    "const l = [...document.querySelectorAll('#meeting .lines li')].find(l => l.textContent.includes('numéro 35,'));"
                    " const pane = [...document.querySelectorAll('*')].find(e => e.scrollTop > 0 && e.contains(document.getElementById('meeting')));"
                    " if (!l || !pane) return null; const r = l.getBoundingClientRect(), p = pane.getBoundingClientRect();"
                    " const top = Math.max(p.top, 0), bottom = Math.min(p.bottom, innerHeight);"
                    " return Math.round(Math.abs((r.top + r.bottom) / 2 - (top + bottom) / 2))")
                check(f"{short}: precondition: that line in view and more than 60 px from the pane's centre", off is not None and off > 60, off)
                if centred is True:
                    at = browser.execute_script(scrolled)
                    browser.execute_script("arguments[0].click()", browser.execute_script(links)[1])
                    reached = wait_for(browser, lambda b: "numéro 35," in b.execute_script(marked), 3)
                    time.sleep(0.5)
                    check(f"{short}: its time clicked, its line in view already: the line marked, the page stays where it is",
                          reached and browser.execute_script(scrolled) == at, (browser.execute_script(marked), at, browser.execute_script(scrolled)))
            finally:
                browser.set_window_size(before_size["width"], before_size["height"])
            # Older minutes: exactly as today.
            open_(browser, older)
            wait_for(browser, lambda b: b.find_elements(By.ID, "play") or b.find_elements(By.ID, "no-player"), 10)
            got = browser.execute_script(maker)
            check(f"{short}: minutes/v2 with the same keys: no cost, no time, their brackets their text",
                  not got.endswith(cost) and " · " in got and browser.execute_script(labels) == []
                  and not browser.find_elements(By.CSS_SELECTOR, "#meeting .minutes .body time")
                  and "[01:10]" in browser.find_element(By.CSS_SELECTOR, "#meeting .minutes .body").text, got)
            # A cost out of the contract's bounds: the line as it is without one, the times still links.
            open_(browser, unpriced)
            wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
            got = browser.execute_script(maker)
            check(f"{short}: a cost out of bounds: the line as it is without one", got.count(" · ") == 1, got)
            # Any number the contract allows stays inside the card, whatever its length.
            open_(browser, dear)
            browser.set_window_size(420, 800)
            time.sleep(0.4)
            got = browser.execute_script(overflows)
            check(f"{short}: a cost of thirty digits at 420 px: nothing overflows", got[0] <= 0 and got[1] == [], got)
            browser.set_window_size(1100, 800)
            # Said confidential: the same page; nothing here sends anything.
            open_(browser, secret)
            wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
            browser.execute_script(links)[0].click()
            plays = wait_for(browser, lambda b: (a := b.execute_script(audio)) and not a[1] and 100.0 <= a[0] < 102.0, 8)
            check(f"{short}: a meeting said confidential: its time plays here too, its lock still said",
                  plays and browser.execute_script("return document.getElementById('confidential-switch').getAttribute('aria-pressed')") == "true", browser.execute_script(audio))
            browser.execute_script("document.querySelector('audio.track').pause()")

    # Said confidential, services named in the settings: a time played and the minutes copied send nothing.
    counted = {"hear": 0, "write": 0}

    class Service(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"

        def do_POST(self):
            counted[self.path.strip("/")] += 1
            self.rfile.read(int(self.headers.get("content-length") or 0))
            self.send_response(200)
            self.send_header("content-length", "0")
            self.end_headers()

        def log_message(self, *_):
            pass

    # Kitokey's own engine, its model here (D219): a step started here on this page's account would run, and be seen.
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    services = ('reminder = false\nengine = "service"\ntranscription_provider = "https://hears.example/v1"\ntranscription_model = "whisper-1"\n'
                'transcription_agreed = "hears.example"\nminutes_provider = "https://writes.example/v1"\nminutes_model = "gpt-4.1-mini"\nminutes_agreed = "writes.example"\n')
    hearing, writing = WORK / "hearing-args", WORK / "summary-args"
    hearing.unlink(missing_ok=True)
    writing.unlink(missing_ok=True)
    before = {name: (secret / name).read_bytes() for name in ("minutes.md", "transcript.jsonl")}
    try:
        window = Window(meetings, "fr_FR.UTF-8", services, env=own_engine(WORK / "data-minutes-checked"))
        window.env.update(STANDIN=f"http://127.0.0.1:{server.server_port}")
        with window as browser:
            browser.set_window_size(1100, 800)
            open_(browser, secret)
            wait_for(browser, lambda b: b.find_elements(By.ID, "play"), 10)
            browser.execute_script(links)[0].click()
            plays = wait_for(browser, lambda b: (a := b.execute_script(audio)) and not a[1] and 100.0 <= a[0] < 102.0, 8)
            browser.execute_script(stand_in)
            press(browser, "copy-minutes")
            # Probe (#1389 AU, red 2 in 6): where the page stands just after the press — the tab chosen, the
            # button pressed still the one drawn, the stand-in still in place —, to name a race, never to wait it out.
            probe = browser.execute_script(
                "const b = document.getElementById('copy-minutes'); return {tab: document.querySelector('#meeting [role=tab][aria-selected=true]')?.dataset.key ?? null,"
                " shown: !!b && b.getClientRects().length > 0, copied: window.__copied?.length ?? 'gone', stood: navigator.clipboard?.writeText?.toString().includes('__copied') ?? false}")
            copied = wait_for(browser, lambda b: b.execute_script("return window.__copied.length") == 1, 3)
            time.sleep(2)
            check("a meeting said confidential: its time plays, its minutes copy, and nothing is sent: no service asked, neither step started, its files as they were",
                  plays and copied and counted == {"hear": 0, "write": 0} and not hearing.exists() and not writing.exists()
                  and all((secret / name).read_bytes() == kept for name, kept in before.items()), (plays, copied, probe, counted, hearing.exists(), writing.exists()))
    finally:
        server.shutdown()

    # D51's fourth: neither the agreement nor the small window says a price.
    priced_words = ("return /0[,.]01|\\$|\\bUSD\\b|coût|\\bcost\\b|\\bprix\\b|\\bprice\\b/i.test(document.getElementById(arguments[0]).innerText)")
    online = 'reminder = false\nafter = "nothing"\nminutes_provider = "https://writes.example/v1"\nminutes_model = "gpt-4.1-mini"\n'
    with Window(meetings, "fr_FR.UTF-8", online) as browser:
        browser.execute_script(f"location.hash = '#/agree/{played.name}'")
        asked = wait_for(browser, lambda b: b.find_elements(By.ID, "agree-send"), 10)
        check("the agreement before a first sending shows no price", asked and not browser.execute_script(priced_words, "agree"),
              browser.find_element(By.ID, "agree").text)
        send_said = browser.execute_script("return document.getElementById('agree-send')?.textContent ?? null")
        # One line (sam's T5 probe: the long label wrapped at 1100 px): the verbs alone, the page above saying what leaves and
        # what is written (Microsoft's Writing Style, Apple's HIG).
        check("the agreement's button names what it does, in a few words: « Envoyer et rédiger » (#933)", send_said == "Envoyer et rédiger", send_said)
        # #1114 (the decider, 2026-11-21 ~19h): what stays shows a lock — the glyph of « Confidentielle », one meaning
        # everywhere: it stays on this computer —, never a × that reads as cancel; in the text's colour, the size of the →.
        stays = ("const s = document.querySelector('#agree .stays .sign svg'), l = document.querySelector('#agree .leaves .sign svg');"
                 " const ink = getComputedStyle(document.body).color;"
                 " return s && l ? {lock: s.innerHTML === icon('lock').innerHTML, colour: getComputedStyle(s).color === ink,"
                 " size: Math.round(s.getBoundingClientRect().width) === Math.round(l.getBoundingClientRect().width)} : null")
        locked = browser.execute_script(stays)
        check("what stays shows Confidentielle's lock, in the ink, the size of the arrow (#1114)",
              locked == {"lock": True, "colour": True, "size": True}, locked)
        for width in (420, 1100):
            browser.set_window_size(width, 800)
            time.sleep(0.5)
            for theme in ("light", "dark"):
                shot_themed(browser, f"d1114-agreement-{width}-{theme}", theme)
    with Window(meetings, "fr_FR.UTF-8", online, small=True) as browser:
        check("the bar at rest shows no price",
              browser.find_elements(By.ID, "small-record") and not browser.execute_script(priced_words, "small"), browser.find_element(By.ID, "small").text)
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        check("nor while recording, no running count", not browser.execute_script(priced_words, "small"), browser.find_element(By.ID, "small").text)
        stop_from_small(browser)
