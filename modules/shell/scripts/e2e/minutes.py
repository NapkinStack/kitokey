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
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, axe_violations, shot, shot_themed
from e2e.page import TOAST_WATCH, press, said_in_place, show_tab, toast_now, toast_said
from e2e.report import LINES, check, lines_seen
from e2e.standins import WORK, own_engine
from e2e.window import Window, playable, session, stop_from_small, wait_for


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
        "---\ncontract: minutes/v3\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi [01:15]\n\n## 3.\n\n- Rien\n")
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
        check("clicked: the same as rich text in one copy, its three headings and its list item, its time as the page writes it, no front matter (D109, #1578)",
              html.count("<h2") == 3 and '<li>Envoyer le devis — Inès — vendredi <time data-second="75">1:15</time></li>' in html and "Points saillants" in html and "contract:" not in html,
              html if len(copied) == 1 else copied)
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
              told and lines == [{"text/plain": "[0:00] Vous\u00a0: Bonjour.\n[1:15] Voix 2\u00a0: Le devis part vendredi.\n"}]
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
                # Not written for having taken too long, as the shell then says it: told of its time, not of the folder (#1884).
                late = {"fr": "Le compte rendu a mis trop longtemps à s’écrire dans le dossier d’export. Exportez-le depuis «\u00a0Partager\u00a0».",
                        "en": "The summary took too long to write to the export folder. Export it from “Share”."}[short]
                browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: async (asked, ...rest) => {"
                                       " const got = await real.invoke(asked, ...rest); if (asked === 'makings') for (const name in got.not_exported) got.not_exported[name] = true; return got; }};"
                                       " window.restore = () => { window.__TAURI__.core = real; };")
                told = wait_for(browser, lambda b: b.execute_script(said) == late, 5)
                check(f"{short}: an export that took too long says so on the meeting's page, not another folder (#1884)", told, browser.execute_script(said))
                browser.execute_script("window.restore()")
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
                  got[0] == ["Marc", "Mettre à jour le planning 1:40", "aujourd’hui"]
                  and got[1] == ["non précisé", "Couper un serveur", "non précisé"]
                  and got[2] == ["Relancer le fournisseur — Paul 1:50"], got)
            check(f"{short}: an item that does not split in three keeps its time in its place",
                  browser.execute_script("return document.querySelector('#meeting table.actions td.written button.line-time')?.textContent") == "1:50", got)
            got = browser.execute_script(labels)
            check(f"{short}: each time a link that says what it does; a time out of bounds stays the item's text",
                  got == [[at, listen.format(at)] for at in ("1:40", "1:50", "1:10")]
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
            check(f"{short}: the focus stays on the link", browser.execute_script("return document.activeElement.textContent") == "1:10",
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
                      got == [[at, passage.format(at)] for at in ("1:40", "1:50", "1:10")], got)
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
                  and times == [["1:40", True, -1], ["1:50", True, -1], ["1:10", True, -1]], times)
            got = browser.execute_script(row_text)
            check(f"{short}: and its row keeps its three cells", got[0] == ["Marc", "Mettre à jour le planning 1:40", "aujourd’hui"], got)
            # A transcript that holds no line: nothing to open, no link; the time as the page writes it.
            open_(browser, hollow)
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .minutes .body time"), 5)
            times = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes .body time')].map(t => t.textContent)")
            check(f"{short}: a transcript with no line: no link, and past the hour the time reads as the transcript writes it",
                  browser.execute_script(labels) == [] and times == ["1:05:00"], times)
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


def minutes_beside_transcript(now) -> None:
    """One meeting: its minutes beside its transcript, searched."""
    meetings = WORK / "meetings"
    session(meetings / "m", now - dt.timedelta(hours=3), 16, {})
    # Its sound plays (D121 criterion 5: no player's card otherwise), both tracks, each 3998 bytes (659 frames and its
    # header); the header says how long, never how heavy (D145).
    playable(meetings / "m", ("local", "remote"), 659)
    lines = [
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
        {"type": "segment", "speaker": "others", "track": "remote", "voice": None, "start": 8.0, "end": 11.5, "text": "Bonjour Claire, on peut commencer."},
        {"type": "segment", "speaker": "me", "track": "local", "voice": "1", "start": 1.0, "end": 7.2, "text": "Bonjour à tous, merci d’être là."},
        {"type": "segment", "speaker": "me", "track": "local", "voice": "2", "start": 15.0, "end": 19.0, "text": "La version de test sera prête le 12 novembre."},
        {"type": "complete", "duration": 960.0},
    ]
    (meetings / "m" / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines))
    (meetings / "m" / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-10-13T12:21:00+02:00\nprovider: openrouter.ai\nmodel: claude-sonnet\ncontext: null\n---\n\n"
        # Numbered, as a small local model writes them (#261): the page names them.
        "## 1.\n\nL’ouverture est fixée au lundi 16 novembre.\n\n"
        "## 2.\n\n- Mettre à jour le planning — Marc — aujourd’hui\n- Couper deux serveurs de test — Julien — avant vendredi\n\n"
        "## 3.\n\n- Un serveur est gardé pour la démonstration du 20.\n"
    )
    session(meetings / "n", now - dt.timedelta(days=1), 5, {"local.wav": 100})
    (meetings / "n" / "minutes.md").write_text("Not minutes.\n")
    (meetings / "n" / "transcript.jsonl").write_text(
        json.dumps(lines[0]) + "\n" + json.dumps({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 1.0, "end": 2.0, "text": "Une autre réunion."}) + "\n"
    )
    with Window(meetings, "fr_FR.UTF-8") as browser:
        # The newest meeting's shape, read by `#/` beside the list (D61), kept before it is forgotten below (D158).
        check("the meeting drawn beside the list has its shape read (D61, D158)",
              wait_for(browser, lambda b: b.execute_script("return peaksRead.size") > 0))
        # Who spoke is drawn from the transcript until the sound's shape is read, and for good when no track reads
        # (#1201): that read answered « none » by a double of invoke (CZ's pattern, #1400), so #1077's turns are read
        # on a meeting whose sound plays, not raced by its waveform. #1201's shape stays held by store_shots_microsoft.
        browser.execute_script(
            "const t = window.__TAURI__, core = t.core;"
            " const held = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
            "   asked === 'peaks_of' ? Promise.resolve(null) : core.invoke(asked, rest, options) });"
            " const top = Object.assign({}, t, { core: held }); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });"
            # `#/` drew the newest meeting, this one, beside the list (D61) before the double, and its shape is read
            # once for the page's life (D158): forgotten, so the meeting opened below reads it through the double.
            " peaksRead.clear();")
        browser.find_element(By.TAG_NAME, "body").send_keys(Keys.TAB, Keys.TAB)
        focused = browser.execute_script("return document.activeElement.id")
        check("Tab reaches the sidebar's gesture after the button that folds it (D61)", focused == "record", focused)
        browser.find_element(By.ID, "record").send_keys(Keys.TAB)
        focused = browser.execute_script("return document.activeElement.id")
        check("then the search of the meetings", focused == "find", focused)
        browser.find_element(By.ID, "find").send_keys(Keys.TAB)
        focused = browser.execute_script("return document.activeElement.className")
        check("then the first meeting", "session" in focused, focused)
        check("settings readable, meetings listed: no banner (#770)", browser.execute_script("return document.getElementById('settings-banner-live').childElementCount") == 0)
        browser.execute_script("[...document.querySelectorAll('#groups .session')].at(-1).focus()")
        browser.switch_to.active_element.send_keys(Keys.TAB)
        focused = browser.execute_script("return document.activeElement.id")
        check("after the meetings, Réglages, first of the foot (D246)", focused == "settings-link", focused)
        # The whole of the sidebar's order, exactly (D89): no stop added, moved or skipped.
        browser.execute_script("document.getElementById('fold').focus()")
        order = ["fold"]
        for _ in range(16):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            stop = browser.execute_script("const e = document.activeElement; return document.getElementById('sidebar').contains(e) ? (e.classList.contains('session') ? 'meeting' : e.id) : null")
            if stop is None:
                break
            order.append(stop)
        # The list is one stop however many meetings it holds (D147 K4, roving tabindex): ↑ ↓ J K move inside it.
        meetings_listed = len(browser.find_elements(By.CSS_SELECTOR, "#groups .session"))
        check("Tab through the sidebar: fold, record, find, the list once (of several meetings), Réglages, freeing space, the recording bar — exactly",
              meetings_listed > 1 and order == ["fold", "record", "find", "meeting", "settings-link", "free-link", "small-link"], (meetings_listed, order))
        drawn = browser.execute_script("return [...document.querySelectorAll('#groups .session')].map(s => [...s.querySelectorAll('.mark')].map(m => m.getAttribute('aria-label')))")
        check("a meeting with its minutes and transcript marks both, at its row's end (D89)", ["Compte rendu", "Transcription"] in drawn, drawn)
        shot(browser, "1-sessions-drawn")
        browser.find_elements(By.CSS_SELECTOR, ".session")[0].click()
        shown = wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed() and b.find_elements(By.CSS_SELECTOR, ".lines li"))
        check("a click on a meeting opens it, marked in the list (D61)", shown
              and browser.find_elements(By.CSS_SELECTOR, ".session")[0].get_attribute("aria-current") == "page")
        heard_here = lines_seen(browser, "#meeting .made .maker")
        check("a meeting heard here says so, by the model's name", heard_here == ["Transcrit par Whisper large v3 turbo, sur cet ordinateur"], heard_here)
        shot(browser, "2-session")
        minutes = browser.find_element(By.CSS_SELECTOR, ".minutes")
        titles = [h.text for h in minutes.find_elements(By.CSS_SELECTOR, ".body h2")]
        check("the minutes' three sections, named by the page whatever the model titled them", titles == ["Points saillants", "Actions", "Points clés"], titles)
        items = [li.text for li in minutes.find_elements(By.CSS_SELECTOR, ".body li")]
        actions = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes table.actions tbody tr')].map(r => [...r.cells].map(c => c.textContent))")
        check(
            "the minutes as written: each action a row, Qui · Quoi · Pour quand (D46), each key point",
            actions == [["Marc", "Mettre à jour le planning", "aujourd’hui"], ["Julien", "Couper deux serveurs de test", "avant vendredi"]]
            and items == ["Un serveur est gardé pour la démonstration du 20."],
            (actions, items),
        )
        drawn = browser.execute_script(
            "const s = document.querySelector('#meeting .relief'); return [s.getAttribute('aria-label'),"
            " ...['local', 'remote'].map(t => [...s.querySelectorAll('rect.' + t)].map(r => ['x', 'width', 'y', 'height'].map(a => +r.getAttribute(a))))]"
        )
        label, here, remote = drawn
        # Each segment a bar on its side's lane (#1077): here above the middle, remote below; speech in the first
        # sixtieth of the meeting on each side, none of here's in its last.
        check(
            "who spoke is drawn over the meeting, each segment a bar: here on the upper lane, remote on the lower (#1077)",
            label.startswith("Temps de parole") and here and remote
            and all(y + height <= 44 for _, _, y, height in here) and all(y >= 44 for _, _, y, _ in remote)
            and min(x for x, *_ in here) < 1100 / 60 and min(x for x, *_ in remote) < 1100 / 60
            and max(x + width for x, width, *_ in here) < 1100 * 59 / 60,
            drawn,
        )
        maker = lines_seen(browser, "#meeting .minutes .maker")[0]
        check(
            "when the minutes were made, then who wrote them and where (D93) — the model as people say it, the day without its year",
            maker.startswith("Compte rendu du 13 oct. à ") and maker.endswith(" · Claude Sonnet, via openrouter.ai") and "2026" not in maker,
            maker,
        )
        named = browser.execute_script(
            "return ['anthropic/claude-sonnet-4-5', 'mistral:7b-instruct-q4_K_M', 'llama3.1:8b-fp16', 'org/model/', 'gpt-4o-mini',"
            " 'claude-sonnet-4-5-20250929', 'openai/gpt-4o-2024-08-06', 'llama3.1:latest', 'model-q4_K_M.gguf', 'q4_K_M', 'qwen3:14b-q8_0'].map(modelSaid)"
        )
        check(
            "a model as people say it: a version with its point, no date, tag, file or quantisation, a name even after a last slash",
            named == ["Claude Sonnet 4.5", "Mistral 7b Instruct", "Llama3.1 8b", "Model", "GPT 4o Mini", "Claude Sonnet 4.5", "GPT 4o", "Llama3.1", "Model", "q4_K_M", "Qwen3 14b"],
            named,
        )
        said = browser.execute_script(
            "return [...document.querySelectorAll('.lines li')].map(li => [li.querySelector('.at'), li.querySelector('.who'), li.querySelector('.text')].map(c => c.textContent).join(' | '))"
        )
        check(
            "the transcript in the meeting's order, each line with its side and voice",
            said
            == [
                "0:01 | Vous · voix 1 | Bonjour à tous, merci d’être là.",
                "0:08 | Les autres | Bonjour Claire, on peut commencer.",
                "0:15 | Vous · voix 2 | La version de test sera prête le 12 novembre.",
            ],
            said,
        )
        show_tab(browser, "transcript")
        search = browser.find_element(By.ID, "search")
        search.send_keys("ETRE")
        visible = browser.execute_script(
            "return [...document.querySelectorAll('.lines li')].filter(li => !li.hidden).map(li => li.querySelector('.text').textContent)"
        )
        check("a search finds what was said, whatever its accents and case", visible == ["Bonjour à tous, merci d’être là."], visible)
        search.clear()
        search.send_keys("zzz")
        none = [p.text for p in browser.find_elements(By.CSS_SELECTOR, ".transcript .none") if p.is_displayed()]
        check("a search that finds nothing says so", none == ["Aucun résultat."], none)
        search.clear()
        search.send_keys("voix")
        none = [p.text for p in browser.find_elements(By.CSS_SELECTOR, ".transcript .none") if p.is_displayed()]
        check("a search looks at what was said, not at who or when", none == ["Aucun résultat."], none)
        check("the folder can be opened from the meeting, in « Détails » (D121 4b)", browser.execute_script(
            "const f = document.getElementById('open-folder'); return f && f.closest('#meeting-details') ? f.textContent : null") == "Ouvrir le dossier")
        # D89: the meeting's header — its title at 24 px (D152), its actions on its right; each card's actions icons, each with its tooltip and its name.
        head = browser.execute_script(
            "const h = document.querySelector('#meeting h1'), o = document.getElementById('meeting-actions');"
            " return [parseFloat(getComputedStyle(h).fontSize), o.getBoundingClientRect().top < h.getBoundingClientRect().bottom && o.getBoundingClientRect().bottom > h.getBoundingClientRect().top && o.getBoundingClientRect().left > h.getBoundingClientRect().right]")
        check("the meeting's title is 24 px, its bar of actions on the same line, at its right (D89, D121, D152)", head == [24, True], head)
        bar = browser.execute_script(
            TOKEN_COLOUR + "const b = document.querySelector('#meeting .meeting-head'), h = document.querySelector('#meeting h1'), l = document.querySelector('#meeting .lasts'), s = getComputedStyle(b);"
            " const line = token('--line');"
            " const on = b.querySelector('.named .on'), gap = parseFloat(getComputedStyle(b.querySelector('.meeting-title')).rowGap);"
            " const r = document.createRange(); r.selectNodeContents(h); const tops = [...new Set([...r.getClientRects()].map(x => Math.round(x.top)))];"
            " const hr = h.getBoundingClientRect(), lr = l.getBoundingClientRect(), lines = tops.length, each = hr.height / lines;"
            " const rs = [...r.getClientRects()], last = rs[rs.length - 1];"
            " const beside = lr.left > last.right && Math.abs(lr.bottom - hr.bottom) < 6;"
            " const under = !beside && lr.top >= hr.bottom - 1 && lr.top - hr.bottom <= gap + 1 && Math.abs(lr.left - hr.left) < 2;"
            " const most = 56 + (on ? on.getBoundingClientRect().height + gap : 0) + (lines - 1) * each + (under ? lr.height + gap : 0);"
            " const height = b.getBoundingClientRect().height;"
            " return [on ? height <= most + 0.5 : height === 56, s.borderBottomColor === line && s.borderBottomWidth === '1px', [...l.children].map(c => c.textContent),"
            " beside || under, [...b.querySelectorAll('.chip')].filter(c => !c.hidden).map(c => c.textContent), height, most, lines, beside]")
        # D89's 56 px when the date is the title. A title — the user's or Kitokey's (D127, criterion 3) — has the date's
        # line above it and may wrap: the bar then grows by that line, the title's further lines (measured) and, when
        # they no longer fit beside its last line, the line of its length — just under the title, at its
        # left, nothing between (the coordinator's rule for #1418: 60fb99ff's layout, no CSS change).
        check("the header: a bar of 56 px over its divider — grown only by the date's line, a wrapped title's lines and its length's —, that beside the title's last line or just under it, no file size, no chip at rest (D89, D127, D145, board 4)",
              bar[:5] == [True, True, ["16 min"], True, []], bar)
        # D160, criterion 1: one way to redo — each card's header exactly one « Refaire… », an icon button of 32 px with
        # its name and tooltip; the header's bar none.
        on_cards = browser.execute_script(
            "return ['minutes', 'transcript'].map((kind) => { const c = document.querySelector(`#meeting .card.${kind}`); if (!c) return null;"
            " const named = [...c.querySelectorAll('button')].filter((b) => (b.getAttribute('aria-label') ?? b.textContent.trim()) === 'Refaire…');"
            " const b = named[0], r = b?.getBoundingClientRect();"
            " return {count: named.length, top: !!b && !!b.closest('.top') && b.closest('.card') === c, icon: !!b?.querySelector('svg'), words: b?.textContent.trim() ?? null,"
            " tip: b?.hasAttribute('title') ? 'native' : ((e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/\\s+/g, ' ').trim() : null; })(b), size: r && r.width ? [Math.round(r.width), Math.round(r.height)] : null}; })")
        bar_redo = browser.execute_script("const b = document.getElementById('meeting-actions');"
                                          " return [!!document.getElementById('redo-open'), [...(b?.querySelectorAll('button') ?? [])].filter((e) => /^Refaire/.test(e.getAttribute('aria-label') ?? e.textContent.trim())).length]")
        check("each card's header exactly one « Refaire… », an icon button named and its tooltip, 32 px where shown; the bar none (D160)",
              all(c and c["count"] == 1 and c["top"] and c["icon"] and c["words"] == "" and c["tip"] == "Refaire…" for c in on_cards)
              and any(c["size"] == [32, 32] for c in on_cards) and bar_redo == [False, 0], [on_cards, bar_redo])
        actions = browser.execute_script(
            "const tip = (e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/\\s+/g, ' ').trim() : null; }; return ['copy-minutes', 'copy-transcript'].map(id => document.getElementById(id)).map(e => [e.id, e.textContent.trim(), e.getAttribute('aria-label'), e.hasAttribute('title') ? 'native' : tip(e),"
            " e.classList.contains('icon-button') && e.querySelectorAll('svg.glyph').length === 1])")
        searched = browser.execute_script("return !!document.getElementById('search').previousElementSibling?.matches('svg.glyph')")
        check("the transcript's search holds its icon, as the sidebar's (D89)", searched)
        # Its tooltip also says its shortcut (D128a, as CX checks); its name stays the action alone.
        check("each secondary action of a card: an icon button, its tooltip and its name (D89, D128a)", actions == [
            ["copy-minutes", "", "Copier le compte rendu", "Copier le compte rendu Ctrl+Maj+C", True],
            ["copy-transcript", "", "Copier la transcription", "Copier la transcription", True]], actions)
        # D89, board 4: the meeting's settings in one row of 32 px controls, in « Détails » (D121 4b); the context opened from it.
        row = browser.execute_script(
            "const r = document.querySelector('#meeting .settings-row'); if (!r) return null;"
            " return [...r.children].map(e => [e.id || e.querySelector('select, input')?.id, Math.round(e.getBoundingClientRect().top), Math.round(e.getBoundingClientRect().height)])")
        tops = {top for _, top, _ in row or []}
        check("the meeting's settings: context, spoken language, the folder, on one row of 32 px (D89), in « Détails » (D121 4b, v5)",
              row is not None and [id_ for id_, _, _ in row] == ["context-toggle", "meeting-language", "open-folder"]
              and len(tops) == 1 and {height for _, _, height in row} == {32}, row)
        # « Confidentielle »: a toggle pill of the header (D121 4b, mock-up v5), what it means read with it (D89).
        drawn = browser.execute_script(
            "const b = document.getElementById('confidential-switch'), d = document.getElementById(b.getAttribute('aria-describedby'));"
            " return [b.tagName, b.getAttribute('aria-pressed'), b.textContent.trim(), d?.textContent, !!d && !b.contains(d)]")
        check("« Confidentielle »: a toggle pill, named by its word, « Cette réunion reste sur cet ordinateur » its description (D89, D121 4b)",
              drawn == ["BUTTON", "false", "Confidentielle", "Cette réunion reste sur cet ordinateur", True], drawn)
        listed = browser.execute_script(
            "const p = document.getElementById('meeting-language'), s = getComputedStyle(p);"
            " return [s.webkitAppearance || s.appearance, !!p.nextElementSibling?.matches('svg.glyph.chevron')]")
        check("the spoken language: its value and a chevron, the system's box not drawn (D89, board 4)", listed == ["none", True], listed)
        toggle = browser.find_element(By.ID, "context-toggle")
        closed = toggle.get_attribute("aria-expanded") == "false" and not browser.find_element(By.ID, "context-text").is_displayed()
        toggle.click()
        opened = wait_for(browser, lambda b: b.find_element(By.ID, "context-text").is_displayed(), 2)
        check("the context closed in its row, opened by it, the focus in its field (D89)",
              closed and opened and toggle.get_attribute("aria-expanded") == "true" and browser.execute_script("return document.activeElement.id") == "context-text",
              (closed, toggle.get_attribute("aria-expanded")))
        # « Plus »: a menu button, its words and its icon (D121) — Enter opens it on its first item, Escape closes it, the focus back on it.
        more = browser.find_element(By.ID, "more-open")
        # Its words shown, it needs no tooltip (D121): the attribute itself read, Selenium's `title` being the property, "" when none.
        labelled = browser.execute_script("return ['aria-label', 'title', 'aria-haspopup', 'aria-expanded'].map((a) => arguments[0].getAttribute(a))", more)
        browser.execute_script("arguments[0].focus()", more)
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        menu = wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 2)
        expanded = more.get_attribute("aria-expanded")
        items = browser.execute_script("return [...document.querySelectorAll('#more-menu [role=menuitem]')].map(e => e.textContent)")
        first = browser.execute_script("return [document.activeElement.getAttribute('role'), document.activeElement.textContent, document.getElementById('more-menu').getAttribute('role')]")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        back = wait_for(browser, lambda b: not b.find_element(By.ID, "more-menu").is_displayed(), 2)
        check("« Plus »: a menu of the rarer actions, named « Plus d’actions », opened by Enter on its first, Escape closes it, the focus back on its button (D89, D121)",
              labelled == ["Plus d’actions", None, "menu", "false"] and menu and items == ["Renommer cette réunion", "Mettre à la corbeille"]
              and first == ["menuitem", "Renommer cette réunion", "menu"] and back and browser.execute_script("return document.activeElement.id") == "more-open"
              and more.get_attribute("aria-expanded") == "false" and expanded == "true", (labelled, items, first, expanded))
        more.click()
        wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 2)
        browser.find_element(By.CSS_SELECTOR, "#more-menu [role=menuitem]").click()
        naming = wait_for(browser, lambda b: b.execute_script("return document.activeElement.id") == "naming", 2)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        check("its « Renommer cette réunion » opens the name's field, Escape leaves it as it was (D89)",
              naming and wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 2) and not browser.find_element(By.ID, "more-menu").is_displayed())
        browser.find_elements(By.CSS_SELECTOR, ".session")[1].click()
        wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed() and b.find_elements(By.CSS_SELECTOR, ".minutes .none"))
        kept = browser.execute_script("return document.getElementById('search') && document.getElementById('search').value")
        check("another meeting opens without the last one's search", not kept, kept)
        notes = [p.text for p in browser.find_elements(By.CSS_SELECTOR, "#meeting .none") if p.is_displayed()]
        check("minutes that cannot be read are said so", notes == ["Cette version de Kitokey ne sait pas lire ce fichier."], notes)
        chips = browser.find_element(By.CSS_SELECTOR, "#meeting .meeting-head").text
        check("minutes that cannot be read claim nothing in the header: their card says them (D89)", "Compte rendu" not in chips, chips)
        show_tab(browser, "transcript")  # unreadable minutes open on their own tab (D121 4b)
        being = [p.text for p in browser.find_elements(By.CSS_SELECTOR, ".transcript .note")]
        check("a transcript without its end says it is being written", being == ["Transcription en cours : la suite arrive."], being)  # U+00A0 read as a space

        browser.execute_script("location.hash = '#/meeting/' + encodeURIComponent('gone')")
        listed = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/")
        drawn = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == "m", 5)
        check("a meeting that is not there goes back to the list, the last meeting beside it (D61)", listed and drawn,
              browser.execute_script("return document.getElementById('meeting').dataset.name"))


def after_offered_under_first_summary(now: dt.datetime) -> None:
    """DY. D227, criterion 4 (PDR-0013 decision 2): « Change what happens after a recording » is offered once, under the
    first summary — the oldest meeting that has one —, never on a later summary's page nor on a meeting without one; it
    opens Settings at « After a recording », a tab of its own (D246). French light, English dark; axe on the page."""
    print("DY. Under the first summary, once: « Change what happens after a recording », to Settings at that section (D227)")
    meetings = WORK / "after-offered"
    first = meetings / "2026-11-20_10-00"
    later = meetings / "2026-11-24_10-00"
    bare = meetings / "2026-11-26_09-00"
    session(first, now - dt.timedelta(days=3), 20, {"local.wav": 1000})
    session(later, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    session(bare, now - dt.timedelta(hours=6), 20, {"local.wav": 1000})
    for folder in (first, later):
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v3\nmade: 2026-11-25T10:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe devis est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    offers = ("return [...document.querySelectorAll('#meeting #after-offer')].filter((o) => o.getClientRects().length)"
              ".map((o) => [o.textContent.trim(), o.getAttribute('href'), !!o.closest('#meeting .minutes')])")
    for language, theme, said in (("fr_FR.UTF-8", "light", "Modifier ce qui se passe après un enregistrement"),
                                  ("en_US.UTF-8", "dark", "Change what happens after a recording")):
        short = language[:2]
        window = Window(meetings, language, "reminder = false\n")
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            browser.set_window_size(1100, 800)
            seen = {}
            for folder in (later, bare, first):
                browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
                wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == folder.name
                         and b.find_elements(By.ID, "share-open"), 10)
                time.sleep(0.6)
                seen[folder.name] = browser.execute_script(offers)
            check(f"{short}: « {said} » under the first summary alone, once; none under a later summary nor on a meeting without one",
                  seen == {later.name: [], bare.name: [], first.name: [[said, "#/settings/after", True]]}, seen)
            found = axe_violations(browser)
            check(f"{short}, {theme}: the first summary's page with its offer, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            if not seen[first.name]:
                continue
            press(browser, "after-offer")
            opened = wait_for(browser, lambda b: b.execute_script(
                "const h = document.getElementById('after-title'), r = h?.getBoundingClientRect();"
                " return location.hash === '#/settings/after' && !!r && r.height > 0 && r.top >= 0 && r.bottom <= innerHeight"
                " && document.activeElement?.closest('[aria-labelledby=after-title]') !== null"), 5)
            check(f"{short}: « {said} » opens Settings at « After a recording », its heading in view, the focus on its choice",
                  opened, browser.execute_script("const h = document.getElementById('after-title'); return [location.hash, h ? h.getBoundingClientRect().top : null, innerHeight]"))
