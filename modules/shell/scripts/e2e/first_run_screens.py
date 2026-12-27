"""The window's e2e: first_run_screens (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import os
import re
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from e2e.look import axe_themed, rings_off, shot_themed
from e2e.page import face_plain, press, real_keys
from e2e.report import check
from e2e.standins import LLM_MODEL, WORK
from e2e.window import Window, wait_for


def first_run_screens(now: dt.datetime) -> None:
    """CV. D227, the first run as D218's accepted screens 5, 6 and 7, in French and in English, shot in both themes.
    (1) The promise (shot 5): recording already works, said in positive words; « Download (x GB) » says the default
    models' total size and nothing is asked of the network before it is pressed (D221, App Store Review Guidelines
    4.2.3(ii)); pressed, it becomes « Continue » where it is, focused and said, how far they came shown, and leaves the
    screen with the download still going; « Skip » goes on with nothing fetched, Settings offering it. (2) The sound (shot 6): the microphone and the
    call's sound, each « Heard » once its meter moved; both heard, the check done with no button pressed, « Continue »
    the next; one silent, it says which and lets the person go on; « Skip » leaves it with its meters still; « Back »
    to (1). (3) The window, ready (shot 7). No screen asks an engine, a confidentiality, a sharing or an
    after-a-recording question, nor shows a host, an address or a model's id. Settings' « Run setup again » opens it.
    The first start's own checks, scenario Y's until D126 (their names kept): the full window opens on it, with
    --window or without, no sidebar beside it, welcomed written as soon as it is shown, the small window kept as the
    one reopened, never shown again once welcomed, nothing written when it is left midway."""
    print("CV. the first run: D218's three screens, each left at once, the downloads asked for by the first's button (D227, D221)")
    served, model = WORK / "served-first", os.urandom(1_200_000)
    served.mkdir()
    # The default models, 1.5 MB in all: the transcription's, the summary's and the voices' two files (D221).
    others = {LLM_MODEL: os.urandom(200_000), "seg.onnx": os.urandom(50_000), "emb.onnx": os.urandom(50_000)}
    for name, body in {"model.bin": model, **others}.items():
        (served / name).write_bytes(body)
    asked = []
    # Asked for on screen (1), served slowly (about 12 s): its coming is seen there, and it still comes when
    # (1) is left.
    flowing = threading.Event()

    class Slow(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(served), **kwargs)

        def log_message(self, *_):
            asked.append(self.path)

        def copyfile(self, source, sink):
            flowing.wait(120)
            while chunk := source.read(30_000):
                sink.write(chunk)
                sink.flush()
                time.sleep(0.3)

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Slow)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    named = {name: f"http://127.0.0.1:{server.server_address[1]}/{name} {len(body)} {hashlib.sha256(body).hexdigest()}"
             for name, body in {"model.bin": model, **others}.items()}
    title = "const h = document.querySelector('#first-promise h1'); return h && h.offsetParent ? h.textContent.trim() : null"
    title2 = "const h = document.querySelector('#first-sound h1'); return h && h.offsetParent ? h.textContent.trim() : null"
    welcome = "return !document.getElementById('welcome').hidden && document.getElementById('welcome').innerText || ''"
    rows = ("return [...document.querySelectorAll('#first-sound .first-row')].map((r) => [r.dataset.side, r.dataset.heard === 'true',"
            " r.querySelector('.first-meter')?.lastElementChild?.style.height ?? ''])")
    shown = lambda browser, element_id: browser.execute_script(
        "const e = document.getElementById(arguments[0]); return !!e && !!e.offsetParent && !e.hidden", element_id)
    progress = ("const p = document.getElementById('first-progress'); return p ? [p.getAttribute('role'),"
                " document.getElementById('first-progress-said')?.textContent.replace(/\\s/g, ' ') ?? '', p.hasAttribute('aria-valuenow')] : null")
    size = r"\d[\d,.]*\s?(ko|Mo|Go|kB|MB|GB)"
    listening = "return window.__TAURI__.core.invoke('sound_check_now').then((n) => n.open, () => null)"
    silent = WORK / "listen-silent"
    # What no screen of it asks or shows (criterion 1): a question's controls, a host, an address, a model's id.
    asks = ("return [document.querySelectorAll('#welcome input, #welcome select, #welcome fieldset').length,"
            " document.getElementById('welcome').innerText]")
    forbidden = re.compile(r"127\.0\.0\.1|huggingface|https?:|r2\.dev|ggml|\.bin\b|" + re.escape(LLM_MODEL), re.I)

    def started(name: str, locale: str, args: list[str]) -> "Window":
        meetings = WORK / f"first-screens-{name}"
        meetings.mkdir()
        window = Window(meetings, locale, small=True, welcomed=False, args=args)
        window.env.update(XDG_DATA_HOME=str(WORK / f"data-first-screens-{name}"), KITOKEY_SPEECH=str(WORK / "nowhere"),
                          KITOKEY_MODEL_PUBLISHED=named["model.bin"], KITOKEY_LLM_PUBLISHED=named[LLM_MODEL],
                          KITOKEY_VOICES_PUBLISHED=f"{named['seg.onnx']};{named['emb.onnx']}")
        return window

    def nothing_asked(browser, lang: str, screen: str) -> None:
        count, text = browser.execute_script(asks)
        check(f"{lang}: {screen} asks no engine, confidentiality, sharing or after-a-recording question, shows no host, address or model's id",
              count == 0 and not forbidden.search(text), (count, text))

    def looked(browser, lang: str, screen: str, name: str) -> None:
        for theme in ("light", "dark"):
            violations = axe_themed(browser, theme)
            check(f"{lang}, {theme}: {screen} no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
        rings = rings_off(browser, "#welcome")
        check(f"{lang}: {screen} every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
              rings["focused"] > 0 and rings["off"] == [], rings)
        face_plain(browser, "#welcome", f"{lang}: {screen}")
        # D218's boards 5 and 6: one column centred on the window's ground, no card around it; its blocks — the progress, the
        # sound's lines — hold their content inside their padding, nothing on or against their edge (ines's F4 on #1788).
        column = browser.execute_script(
            "const c = document.querySelector('#welcome > .first-run'); if (!c) return null; const s = getComputedStyle(c), r = c.getBoundingClientRect();"
            " return [s.backgroundColor, s.borderTopWidth, s.boxShadow, Math.round((r.left + r.right - document.documentElement.clientWidth) / 2)]")
        check(f"{lang}: {screen} on the window's ground, no card around it, centred (D218)",
              column is not None and column[:3] == ["rgba(0, 0, 0, 0)", "0px", "none"] and abs(column[3]) <= 1, column)
        blocks = browser.execute_script(
            "return [...document.querySelectorAll('#welcome .progress, #welcome .first-row')].filter((b) => b.checkVisibility()).map((b) => {"
            "   const r = b.getBoundingClientRect(), in_ = [...b.children].filter((e) => e.getClientRects().length).map((e) => e.getBoundingClientRect());"
            "   return [Math.round(Math.min(...in_.map((e) => Math.min(e.left - r.left, r.right - e.right)))),"
            "     Math.round(Math.min(...in_.map((e) => Math.min(e.top - r.top, r.bottom - e.bottom))))]; })")
        check(f"{lang}: {screen} its blocks' content 16 px at least from their sides, 12 px from their top and bottom (ines's F4)",
              len(blocks) == (1 if name in ("offer", "promise") else 2) and all(side >= 16 and over >= 12 for side, over in blocks), blocks)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d227-{name}-{lang}-{theme}", theme)
        wide = browser.get_window_size()
        browser.set_window_size(420, 860)
        time.sleep(0.5)
        fits = browser.execute_script("const e = document.documentElement; return [innerWidth, e.scrollWidth <= e.clientWidth]")
        check(f"{lang}: {screen} at the window's {fits[0]} px, nothing wider than the window", fits[0] <= 420 and fits[1], fits)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d227-{name}-{lang}-small-{theme}", theme)
        browser.set_window_size(wide["width"], wide["height"])
        time.sleep(0.5)

    try:
        # D218's words, in French; the English ones are the same keys' (words.rs).
        for locale, lang, words, words2 in (("fr_FR.UTF-8", "fr", "Vos réunions restent sur cet ordinateur.", "Vérifions le son."),
                                            ("en_US.UTF-8", "en", "Your meetings stay on this computer.", "Let’s check the sound.")):
            asked.clear()
            flowing.clear()
            silent.unlink(missing_ok=True)
            window = started(lang, locale, [])
            with window as browser:
                drawn = wait_for(browser, lambda b: b.execute_script(title) is not None, 10)
                focused = browser.execute_script("const a = document.activeElement; return [a.id, a.tagName, a.textContent.trim()]")
                check(f"{lang}: (1) drawn, the focus on its heading", focused[0] == "welcome-heading" and focused[1] == "H1", focused)
                if lang == "fr":
                    check("started without --window, not welcomed, no meeting: the full window opens on the assistant",
                          drawn and not browser.find_elements(By.ID, "small-record"), browser.execute_script(welcome))
                    check("no sidebar of the meetings while it is answered", not browser.find_element(By.ID, "sidebar").is_displayed())
                    marked = wait_for(browser, lambda b: "welcomed = true" in window.file.read_text(), 5)
                    check("welcomed is written as soon as it is shown, nothing else", marked and "minutes_provider" not in window.file.read_text(), window.file.read_text())
                check(f"{lang}: (1) D218's title, shot 5's", browser.execute_script(title) == words, browser.execute_script(title))
                # D228, criterion 2: « Direction 1 »'s motion ends within 5 s (WCAG 2.2 SC 2.2.2), read from its computed
                # timing, never from when it is looked at; nothing else of the screen moves on arrival but the progress.
                timed = browser.execute_script(
                    "const p = document.getElementById('first-promise'), s = p?.querySelector('svg.empty-picture'); if (!s) return null;"
                    " const ms = (v) => v.split(',').map((t) => parseFloat(t) * (t.trim().endsWith('ms') ? 1 : 1000));"
                    " const ends = [...s.querySelectorAll('*')].map((e) => getComputedStyle(e)).filter((c) => c.animationName !== 'none')"
                    "   .map((c) => { const d = ms(c.animationDuration), w = ms(c.animationDelay), n = c.animationIterationCount.split(',');"
                    "     return Math.max(...d.map((x, i) => (w[i] ?? w[0]) + x * (n[i] === 'infinite' ? Infinity : parseFloat(n[i] ?? n[0])))); });"
                    " const others = [...p.querySelectorAll('*')].filter((e) => !s.contains(e) && e !== s && !e.closest('[role=progressbar]')"
                    "   && getComputedStyle(e).animationName !== 'none').map((e) => e.id || e.getAttribute('class'));"
                    " return [ends.length > 0, Math.max(...ends), others]")
                check(f"{lang}: (1) « Direction 1 » moves, then rests within 5 s; nothing else of the screen moves on arrival (D228 2)",
                      bool(timed) and timed[0] and timed[1] <= 5000 and timed[2] == [], timed)
                # D218's board 5: the document marked with the K in its upper left corner, three lines under it, a dotted
                # line from the voices to it.
                board = browser.execute_script(
                    "const s = document.querySelector('#first-promise svg.empty-picture'), at = (q) => s?.querySelector(q)?.getBBox();"
                    " const p = at('.page'), k = at('.k'), l = at('.link'), v = at('.es-col:nth-of-type(12) .you'); if (!p || !k || !l || !v) return null;"
                    " return [k.x > p.x && k.y > p.y && k.x + k.width < p.x + p.width / 2 + 8 && k.y + k.height < p.y + p.height / 2,"
                    "   [...s.querySelectorAll('.ln')].filter((n) => n.getBBox().y > k.y + k.height).length, l.x > v.x + v.width && l.x + l.width < p.x,"
                    "   getComputedStyle(s.querySelector('.link')).strokeDasharray !== 'none', !!s.querySelector('.k-mark .arms')]")
                check(f"{lang}: (1) « Direction 1 » as the board draws it: the K in the document, three lines, a dotted line to it (D218 5)",
                      board == [True, 3, True, True, True], board)
                offer = "return [...document.querySelectorAll('#first-promise button')].map((b) => [b.id, b.textContent.replace(/\\s/g, ' ').trim(), b.classList.contains('primary')])"
                offered = browser.execute_script(offer)
                total = "Télécharger (1,5 Mo)" if lang == "fr" else "Download (1.5 MB)"
                check(f"{lang}: (1) « Download » says the default models' total size, « Skip » beside it (D221)",
                      offered == [["first-skip", "Passer" if lang == "fr" else "Skip", False], ["first-next", total, True]], offered)
                nothing_asked(browser, lang, "(1) before the download")
                looked(browser, lang, "(1) before the download", "offer")
                check(f"{lang}: (1) nothing asked of the network before « Download » is pressed (D221)",
                      asked == [] and browser.execute_script(progress) is None, asked)
                # From the keyboard, as whoever cannot see the change: the focus stays on the button, its new name said.
                browser.execute_script("document.getElementById('first-next').focus()")
                real_keys("ff0d")
                fetching = wait_for(browser, lambda b: "/model.bin" in asked, 5)
                check(f"{lang}: (1) « Download » pressed: the default models asked for (D221)", fetching, asked)
                changed = browser.execute_script("const a = document.activeElement, s = document.querySelector('#first-promise [role=status]');"
                                                 " return [a.id, a.textContent.trim(), s?.textContent ?? '']")
                go_on = "Continuer" if lang == "fr" else "Continue"
                check(f"{lang}: (1) the button becomes « Continue » where it is, still focused, the change said by a status (WCAG 4.1.3)",
                      changed[:2] == ["first-next", go_on] and go_on in changed[2], changed)
                flowing.set()
                said = wait_for(browser, lambda b: (p := b.execute_script(progress)) and len(re.findall(size, p[1])) >= 2, 8)
                got = browser.execute_script(progress)
                check(f"{lang}: (1) how far the engines came, a progress with its size come and in all",
                      bool(said) and got[0] == "progressbar" and got[2], got)
                record = browser.execute_script("return document.getElementById('first-can-record')?.textContent.trim() ?? ''")
                check(f"{lang}: (1) recording already works, said in positive words",
                      record and not re.search(r"\b(not|cannot|can’t|pas|ne)\b", record) and re.search(r"record|enregistrer", record, re.I), record)
                steps = browser.execute_script("const s = document.getElementById('first-steps'); return s ? [s.getAttribute('aria-label'), [...s.children].map((i) => i.classList.contains('on'))] : null")
                check(f"{lang}: (1) its steps « 1 of 3 »", steps is not None and steps[1] == [True, False, False] and (lang != "fr" or steps[0] == "Étape 1 sur 3"), steps)
                buttons = browser.execute_script("return [...document.querySelectorAll('#first-promise button')].map((b) => [b.id, b.textContent.trim(), b.classList.contains('primary')])")
                check(f"{lang}: (1) once asked for, « Continue » alone, the primary", buttons == [["first-next", "Continuer" if lang == "fr" else "Continue", True]], buttons)
                nothing_asked(browser, lang, "(1)")
                looked(browser, lang, "(1)", "promise")
                # Left at once: the download still going (criterion 3, screen by screen).
                press(browser, "first-next")
                on_two = wait_for(browser, lambda b: b.execute_script(title2) is not None, 10)
                going = browser.execute_script("return window.__TAURI__.core.invoke('makings').then((m) => !!m.model_fetching)")
                check(f"{lang}: (1) « Continue »: screen (2) at once, the download still going", on_two and going, [browser.execute_script(title2), going])
                check(f"{lang}: (2) D218's title, shot 6's", browser.execute_script(title2) == words2, browser.execute_script(title2))
                check(f"{lang}: (2) the microphone and the call listened to while it shows", browser.execute_script(listening) is True, browser.execute_script(listening))
                # The stand-in hears 40 % on the microphone and 5 % on the call: both heard, the check done, no button pressed.
                heard = wait_for(browser, lambda b: [r[:2] for r in b.execute_script(rows)] == [["near", True], ["far", True]], 5)
                check(f"{lang}: (2) each line « Heard » once its meter moved", heard, browser.execute_script(rows))
                done = browser.execute_script("return [document.getElementById('first-sound').dataset.checked, document.querySelector('#first-sound .primary')?.id,"
                                              " document.querySelector('#first-sound .primary')?.textContent.trim()]")
                check(f"{lang}: (2) both heard: the check done with no button pressed, « Continue » the next",
                      done == ["true", "first-next", "Continuer" if lang == "fr" else "Continue"], done)
                # D218's board (l. 334-335): a line heard wears « Heard » where the test sound was; the sound is offered while the call is not.
                swapped = browser.execute_script("const p = document.getElementById('first-play'), r = document.querySelector('.first-row[data-side=\"far\"]');"
                                                 " return [!!p && r?.contains(p), !!p && p.getClientRects().length > 0, !!r?.querySelector('.chip.success:not([hidden])')]")
                check(f"{lang}: (2) the call heard: « Heard » in its line where the test sound (D88) was", swapped == [True, False, True], swapped)
                steps = browser.execute_script("const s = document.getElementById('first-steps'); return s ? [...s.children].map((i) => i.classList.contains('on')) : null")
                check(f"{lang}: (2) its steps « 2 of 3 »", steps == [False, True, False], steps)
                nothing_asked(browser, lang, "(2)")
                looked(browser, lang, "(2)", "sound")
                if lang == "fr":
                    press(browser, "first-back")
                    back = wait_for(browser, lambda b: b.execute_script(title) is not None and b.execute_script(title2) is None, 5)
                    check("(2) « Retour »: screen (1) again, its heading focused, the sound no longer listened to",
                          back and browser.execute_script("return document.activeElement.id") == "welcome-heading"
                          and wait_for(browser, lambda b: b.execute_script(listening) is False, 3), browser.execute_script(title))
                    press(browser, "first-next")
                    wait_for(browser, lambda b: b.execute_script(title2) is not None, 10)
                    # The window hidden: the sound no longer listened to; shown again, listened to again.
                    seen = "Object.defineProperty(document, 'visibilityState', {configurable: true, get: () => arguments[0]}); document.dispatchEvent(new Event('visibilitychange'))"
                    browser.execute_script(seen, "hidden")
                    hushed = wait_for(browser, lambda b: b.execute_script(listening) is False, 3)
                    browser.execute_script(seen, "visible")
                    browser.execute_script("delete document.visibilityState")
                    again = wait_for(browser, lambda b: b.execute_script(title2) is not None and b.execute_script(listening) is True, 5)
                    check("(2) the window hidden, the sound no longer listened to; shown again, listened to again",
                          hushed and again, [hushed, browser.execute_script(listening)])
                    wait_for(browser, lambda b: [r[:2] for r in b.execute_script(rows)] == [["near", True], ["far", True]], 5)
                press(browser, "first-next")
                ready = wait_for(browser, lambda b: b.find_element(By.ID, "none").is_displayed()
                                 and b.find_element(By.ID, "none").text in ("Prêt. Enregistrez votre premier appel.", "Ready. Record your first call."), 10)
                text = window.file.read_text()
                check(f"{lang}: (2) « Continue »: screen (3), the window said ready, nothing written for who writes",
                      ready and "minutes_provider" not in text and "minutes_model" not in text, (browser.find_element(By.ID, "none").text, text))
                check(f"{lang}: (2) left, the sound no longer listened to", wait_for(browser, lambda b: b.execute_script(listening) is False, 3), browser.execute_script(listening))
                if lang == "fr":
                    folder = WORK / "data-first-screens-fr" / "kitokey" / "models"
                    whole = lambda: all((folder / name).is_file() and (folder / name).read_bytes() == body for name, body in others.items())
                    came = wait_for(browser, lambda _: whole(), 30)
                    check("one press: the summary's model and the voices' files fetched after the transcription's, each once, whole (D221)",
                          came and sorted(asked) == sorted(f"/{name}" for name in named), (asked, sorted(p.name for p in folder.iterdir())))
                    check("the window left is not changed: the small one stays the one reopened (D35)", "window =" not in text, text)
                    # Settings offer to run it again: « Run setup again » opens screen (1).
                    browser.execute_script("location.hash = '#/settings/general'")
                    wait_for(browser, lambda b: b.find_elements(By.ID, "welcome-again"), 5)
                    browser.execute_script("const d = document.getElementById('welcome-again').closest('details'); if (d) d.open = true")
                    # Held while Settings are read again, as the press that brings the window back does (#1442).
                    browser.execute_script("document.getElementById('welcome-again').scrollIntoView({ block: 'center' });"
                                           " window.addEventListener('mousedown', () => setTimeout(() => window.dispatchEvent(new Event('focus')), 200), { capture: true, once: true })")
                    time.sleep(0.3)
                    ActionChains(browser).move_to_element(browser.find_element(By.ID, "welcome-again")).click_and_hold().pause(1.2).release().perform()
                    redone = wait_for(browser, lambda b: b.execute_script(title) == words, 5)
                    check("Settings › General: « Refaire la configuration », pressed while the page is read again, opens the first run's screen (1)", redone, browser.execute_script(welcome))
            if lang == "fr":
                window.args = ["--window"]
                with window as browser:
                    time.sleep(1)
                    check("welcomed, it never comes back at a start", browser.execute_script(welcome) == "" and browser.find_elements(By.ID, "small-record"))

        # From the applications' menu, not welcomed: the first run all the same. The call silent: said by name, the
        # person let go on; « Skip » leaves screen (2) with its meters still, the window ready.
        silent.write_text("")
        asked.clear()
        window = started("menu", "fr_FR.UTF-8", ["--window"])
        with window as browser:
            drawn = wait_for(browser, lambda b: b.execute_script(title) is not None, 10)
            check("started with --window, not welcomed, no meeting: the full window opens on the assistant",
                  drawn and not browser.find_elements(By.ID, "small-record") and len(browser.window_handles) == 1,
                  (browser.window_handles, browser.execute_script(welcome)))
            wait_for(browser, lambda b: "welcomed = true" in window.file.read_text(), 5)
            before = window.file.read_text()
            press(browser, "first-skip")
            wait_for(browser, lambda b: b.execute_script(title2) is not None and b.execute_script(listening) is True, 10)
            said = wait_for(browser, lambda b: shown(b, "first-silent"), 12)
            line = browser.execute_script("return document.getElementById('first-silent')?.textContent.trim() ?? ''")
            state = browser.execute_script(rows)
            check("(2) the call silent: it says which, the microphone heard, and lets the person go on with « Continuer »",
                  said and "appel" in line and [r[:2] for r in state] == [["near", True], ["far", False]] and shown(browser, "first-next"), (line, state))
            check("(2) the call silent: its line offers the test sound, Settings' own (D88)",
                  browser.execute_script("const p = document.getElementById('first-play'); return !!p && !!p.closest('.first-row[data-side=\"far\"]') && p.getClientRects().length > 0"),
                  browser.execute_script(rows))
            # ines's F3 on #1788: the status's sentence is written when it changes, never again every 100 ms (a reader may say it again).
            rewritten = browser.execute_async_script(
                "const done = arguments[arguments.length - 1], s = document.getElementById('first-silent'); let n = 0;"
                " const o = new MutationObserver((m) => (n += m.length)); o.observe(s, { childList: true, characterData: true, subtree: true });"
                " setTimeout(() => (o.disconnect(), done(n)), 1000)")
            check("(2) the call silent: its status not written again while its sentence stays (ines's F3)", rewritten == 0, rewritten)
            # ines's F2 (WCAG 4.1.3): « Heard » appears in a polite live region, so a screen reader says the check done.
            live = browser.execute_script("const c = document.querySelector('#first-sound .first-row .chip.success'); return c?.closest('[aria-live]')?.getAttribute('aria-live') ?? null")
            check("(2) « Entendu » is said by a screen reader: its lines a polite live region (ines's F2, WCAG 4.1.3)", live == "polite", live)
            # The call staying silent (WCAG 2.4.3): the test sound pressed from the keyboard keeps the focus while it plays, held
            # back, and once over, offered again. The page notes each state itself: `real_keys` returns 0.45 s after the key,
            # too late to read a sound of 0.65 s from here.
            pressed = ("const p = document.getElementById('first-play'); return [document.activeElement === p, p.disabled, p.getAttribute('aria-disabled')]")
            wait_for(browser, lambda b: b.execute_script(pressed)[1:] == [False, None], 5)
            browser.execute_script(
                "const p = document.getElementById('first-play'), seen = window.playSeen = []; p.focus();"
                " new MutationObserver(() => { const now = [document.activeElement === p, p.disabled, p.getAttribute('aria-disabled')];"
                "   if (JSON.stringify(seen.at(-1)) !== JSON.stringify(now)) seen.push(now); })"
                "   .observe(p, { attributes: true, attributeFilter: ['disabled', 'aria-disabled'] })")
            browser.execute_script(
                "const p = document.getElementById('first-play'), at = window.playHeld = [];"
                " new MutationObserver(() => { const on = p.getAttribute('aria-disabled') === 'true'; if (on === (at.length === 0) && at.length < 2) at.push(performance.now()); })"
                "   .observe(p, { attributes: true, attributeFilter: ['aria-disabled'] })")
            real_keys("ff0d")
            wait_for(browser, lambda b: b.execute_script("return window.playSeen.length") >= 2, 5)
            time.sleep(0.3)
            played, over = browser.execute_script("return window.playSeen"), browser.execute_script(pressed)
            check("(2) the call silent, the test sound pressed by the keyboard: held back while it plays, then offered again, the focus on it throughout (WCAG 2.4.3)",
                  played == [[True, False, "true"], [True, False, None]] and over == [True, False, None], [played, over])
            # Held back to the sound's end (0.65 s), not until the next reading of the meters, 0.1 s later.
            held = browser.execute_script("const at = window.playHeld; return at.length === 2 ? Math.round(at[1] - at[0]) : null")
            check("(2) the test sound held back as long as it plays, 0.6 s at least", held is not None and held >= 600, held)
            # ines's F1 (WCAG 2.4.3): the test sound pressed from the keyboard, the call then heard, the button gone: the focus
            # goes to « Continuer », never to the page's body.
            browser.execute_script("document.getElementById('first-play').focus()")
            real_keys("ff0d")
            silent.unlink(missing_ok=True)
            heard_far = wait_for(browser, lambda b: [r[:2] for r in b.execute_script(rows)] == [["near", True], ["far", True]], 5)
            time.sleep(0.3)
            kept = browser.execute_script("return [document.activeElement?.id ?? null, document.activeElement === document.body]")
            check("(2) the test sound pressed by the keyboard, the call heard: the focus on « Continuer », never lost to the body (ines's F1, WCAG 2.4.3)",
                  heard_far and kept == ["first-next", False], [heard_far, kept])
            check("(2) « Passer » offered beside it", browser.execute_script("return document.getElementById('first-skip')?.textContent.trim()") == "Passer")
            press(browser, "first-skip")
            ready = wait_for(browser, lambda b: b.find_element(By.ID, "none").is_displayed()
                             and b.find_element(By.ID, "none").text == "Prêt. Enregistrez votre premier appel.", 10)
            check("(2) « Passer »: the window opens ready", ready, browser.find_element(By.ID, "none").text)
            check("(2) skipped, the sound no longer listened to", wait_for(browser, lambda b: b.execute_script(listening) is False, 3))
            # Both screens skipped: nothing fetched, and Settings say the model missing and offer it (D36); a meeting's
            # page does too (models_catalogue).
            browser.execute_script("location.hash = '#/settings/listening'")
            missing = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#model-state button#model-fetch:not(:disabled)"), 5)
            check("(1) « Passer »: nothing asked of the network, the model still offered by Settings (D221)",
                  missing and asked == [], (asked, browser.execute_script("return document.getElementById('model-state')?.textContent ?? null")))
            browser.execute_script("location.hash = '#/welcome/again'")
            wait_for(browser, lambda b: b.execute_script(title) is not None, 5)
            press(browser, "first-skip")
            on_two = wait_for(browser, lambda b: b.execute_script(title2) is not None and b.execute_script(listening) is True, 10)
            browser.execute_script("location.hash = '#/settings'")
            left = wait_for(browser, lambda b: b.execute_script(listening) is False, 3)
            check("(2) left for another page, the sound no longer listened to", on_two and left, browser.execute_script(listening))
        check("left midway, nothing of its answers is written", window.file.read_text() == before, window.file.read_text())
    finally:
        silent.unlink(missing_ok=True)
        flowing.set()
        server.shutdown()
