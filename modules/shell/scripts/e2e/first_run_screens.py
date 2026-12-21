"""The window's e2e: first_run_screens (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import os
import re
import threading
import time
from selenium.webdriver.common.by import By
from e2e.look import axe_violations, contrast, rings_off, shot_themed, tokens
from e2e.page import face_plain, press
from e2e.report import check
from e2e.standins import LLM_MODEL, PICTURE, WORK, picture
from e2e.window import Window, wait_for


def first_run_screens(now: dt.datetime) -> None:
    """CV. D126, the first run's screen (1) (criterion 1 as #1280 amended it, mock-up v5's screen 1), in French and
    in English, shot in both themes: three cards by kind of engine, no list of models — « Auto », marked « Par défaut »,
    checked and saying what it resolves to, « Sur cet ordinateur », « Service en ligne », each with its facts; the
    download of what « Auto » needs to hear starts at once, before any click — Whisper's model; Kitokey's own engine's
    model not here, « Auto » to write says it is to download, and it waits for its own click (D219); « Je choisirai plus
    tard » keeps « Auto », nothing written for who writes, and goes on to screen (2): the sound checked inline, its two
    meters moving, under it a progress of what is prepared, its size come and in all and the time left; « Retour »
    back to (1); « Ça marche » ends on screen (3), the empty window said ready (CU), the sound no longer listened to.
    The first start's own checks,
    scenario Y's until D126 (their names kept): the full window opens on it, with --window or without, no sidebar
    beside it, welcomed written as soon as it is shown, the small window kept as the one reopened, never shown again
    once welcomed, nothing of its answers written when it is left midway."""
    print("CV. the first run: three engine cards, Auto's download at once, « Je choisirai plus tard » ends ready (D126)")
    served, model = WORK / "served-first", os.urandom(1_200_000)
    served.mkdir()
    (served / "model.bin").write_bytes(model)
    asked = []
    # Asked for at once on screen (1), its bytes held back until screen (2) shows, then served slowly (about 12 s):
    # its coming, its size and the time left are seen there, whatever screen (1)'s checks took.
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
    published = f"http://127.0.0.1:{server.server_address[1]}/model.bin {len(model)} {hashlib.sha256(model).hexdigest()}"
    cards = ("const f = document.querySelector('#welcome fieldset.engine-cards[data-job=write]'); return f && f.offsetParent ? "
             "[...f.querySelectorAll('.engine-card')].map((c) => [c.dataset.engine, c.querySelector('input').checked,"
             " c.querySelector('.default')?.textContent ?? null, c.querySelector('.facts')?.textContent.trim() ?? '',"
             " c.querySelector('.where')?.textContent.trim() ?? '']) : null")
    title = "const h = document.querySelector('#welcome h1'); return h && h.offsetParent ? h.textContent.trim() : null"
    title2 = "const h = document.querySelector('#first-sound h1'); return h && h.offsetParent ? h.textContent.trim() : null"
    welcome = "return !document.getElementById('welcome').hidden && document.getElementById('welcome').innerText || ''"
    meters = "return [...document.querySelectorAll('#first-sound .first-meter')].map((m) => [m.dataset.side, m.lastElementChild?.style.height ?? ''])"
    # Its role, its words, and its value: what a screen reader says of it.
    progress = ("const p = document.getElementById('first-progress'); return p ? [p.getAttribute('role'),"
                " document.getElementById('first-progress-said')?.textContent.replace(/\\s/g, ' ') ?? '', p.hasAttribute('aria-valuenow')] : null")
    size, left = r"\d[\d,.]*\s?(ko|Mo|Go|kB|MB|GB)", r"\d+\s?(s|min)\b"
    published_host = ("const o = document.querySelector('#first-sound .first-once');"
                      " if (o) o.textContent = o.textContent.replace(/127\\.0\\.0\\.1:\\d+/, 'huggingface.co')")

    def started(name: str, locale: str, args: list[str]) -> "Window":
        meetings = WORK / f"first-screens-{name}"
        meetings.mkdir()
        window = Window(meetings, locale, small=True, welcomed=False, args=args)
        window.env.update(XDG_DATA_HOME=str(WORK / f"data-first-screens-{name}"), KITOKEY_SPEECH=str(WORK / "nowhere"),
                          KITOKEY_MODEL_PUBLISHED=published)
        return window

    try:
        # The words of mock-up v5's screen 1, in French; the English ones are the same key's (words.rs).
        for locale, lang, words, words2 in (("fr_FR.UTF-8", "fr", "Deux questions, et c’est prêt.", "On vérifie le son pendant que tout se prépare."),
                                            ("en_US.UTF-8", "en", None, None)):
            asked.clear()
            flowing.clear()
            window = started(lang, locale, [])
            with window as browser:
                drawn = wait_for(browser, lambda b: b.execute_script(cards) is not None, 10)
                got = browser.execute_script(cards)
                # Where a screen reader starts: the screen's heading, focused when it is drawn (lina's reading of #1307).
                focused = browser.execute_script("const a = document.activeElement; return [a.id, a.tagName, a.textContent.trim()]")
                check(f"{lang}: (1) drawn, the focus on its heading", focused[0] == "welcome-heading" and focused[1] == "H1", focused)
                if lang == "fr":
                    check("started without --window, not welcomed, no meeting: the full window opens on the assistant",
                          drawn and not browser.find_elements(By.ID, "small-record"), browser.execute_script(welcome))
                    check("no sidebar of the meetings while it is answered", not browser.find_element(By.ID, "sidebar").is_displayed())
                    marked = wait_for(browser, lambda b: "welcomed = true" in window.file.read_text(), 5)
                    check("welcomed is written as soon as it is shown, nothing else", marked and "minutes_provider" not in window.file.read_text(), window.file.read_text())
                check(f"{lang}: (1) three cards by kind of engine, « Auto » first, marked as the default and checked, no list of models",
                      drawn and [c[0] for c in got] == ["auto", "local", "online"] and got[0][1] and got[0][2]
                      and (lang != "fr" or got[0][2] == "Par défaut")
                      and not any(c[1] for c in got[1:]) and not browser.find_elements(By.CSS_SELECTOR, "#welcome select"), got)
                check(f"{lang}: (1) each card with its facts, « Auto » saying what it resolves to, not only where it runs",
                      drawn and all(c[3] for c in got) and got[0][4] not in ("", got[1][4]), got)
                shown = browser.execute_script(title)
                check(f"{lang}: (1) its title, mock-up v5's", shown and (words is None or shown == words), shown)
                fetching = wait_for(browser, lambda b: "/model.bin" in asked, 5)
                check(f"{lang}: (1) the download of what « Auto » needs starts at once, before any click", fetching, asked)
                if lang == "fr":
                    # Kitokey's own engine's model not here: « Auto » to write says it is to download, and only what « Auto »
                    # needs to hear is fetched at once — the writing engine's model waits for its own click (D143, D219).
                    auto = browser.execute_script("return document.querySelector('#welcome fieldset[data-job=write] .engine-card[data-engine=auto]')?.dataset.state ?? null")
                    time.sleep(2)
                    models = WORK / f"data-first-screens-{lang}" / "kitokey" / "models"
                    fetched = sorted(p.name for p in models.glob(f"{LLM_MODEL}*")) if models.is_dir() else []
                    check("(1) its own engine's model not here: « Auto » to write says it is to download, only Whisper's model asked at once (D219)",
                          auto == "download" and set(asked) == {"/model.bin"} and fetched == [], (auto, asked, fetched))
                # Mock-up v5's screen 1 (the coordinator's audit of #1307): its card 760 px wide on a window that has room,
                # with its step indicator and its shadow, the page's two halos behind it; the three cards on one line;
                # no card saying twice where it runs; « Continuer » its chevron after its words.
                frame = browser.execute_script(
                    "const w = document.getElementById('welcome'), c = document.getElementById('first-choice'), s = document.getElementById('first-steps');"
                    " return {width: Math.round(c.getBoundingClientRect().width), shadow: getComputedStyle(c).boxShadow !== 'none',"
                    " halos: ['::before', '::after'].map((p) => getComputedStyle(w, p).content !== 'none' && getComputedStyle(w, p).content !== 'normal'),"
                    " steps: s ? [s.getAttribute('role'), s.getAttribute('aria-label'), s.children.length, [...s.children].map((i) => i.classList.contains('on'))] : null}")
                check(f"{lang}: (1) as v5 draws it: the card 760 px wide, its shadow, the two halos behind it, its steps « 1 of 3 »",
                      frame["width"] == 760 and frame["shadow"] and frame["halos"] == [True, True] and frame["steps"] is not None
                      and frame["steps"][0] == "img" and (lang != "fr" or frame["steps"][1] == "Étape 1 sur 3")
                      and frame["steps"][2:] == [3, [True, False, False]], frame)
                if lang == "fr":
                    # The halos as v5 dims them, 0.25 in light and 0.12 in dark: a token of each theme, as its colours are.
                    halo = {}
                    for theme in ("light", "dark"):
                        browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                        halo[theme] = browser.execute_script("const w = document.getElementById('welcome'); return ['::before', '::after'].map((p) => getComputedStyle(w, p).opacity)")
                    browser.execute_script("document.documentElement.style.cssText = ''")
                    # Each step's mark at 3:1 at least on the card, as WCAG 2.2 SC 1.4.11 asks of what a graphic says (lina, #1307):
                    # v5's inactive marks, --bg-sunken on the card, are at 1.1:1.
                    marks, rgb = {}, lambda text: [float(n) for n in re.findall(r"[\d.]+", text)[:3]]
                    for theme in ("light", "dark"):
                        browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                        read = browser.execute_script("const c = document.getElementById('first-choice'); return [getComputedStyle(c).backgroundColor,"
                                                      " [...document.querySelectorAll('#first-steps > i')].map((i) => getComputedStyle(i).backgroundColor)]")
                        marks[theme] = [round(contrast(rgb(m), rgb(read[0])), 2) for m in read[1]]
                    browser.execute_script("document.documentElement.style.cssText = ''")
                    check("(1) each step's mark, done or to come, at 3:1 at least on the card, light and dark (WCAG 2.2 SC 1.4.11)",
                          all(len(v) == 3 and min(v) >= 3.0 for v in marks.values()), marks)
                    check("(1) the halos dimmed as v5 dims them, 0.25 in light and 0.12 in dark, each theme its token",
                          halo == {"light": ["0.25", "0.25"], "dark": ["0.12", "0.12"]}, halo)
                placed = "return [...document.querySelectorAll('#welcome .engine-card')].map((c) => { const r = c.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.left)]; })"
                at = browser.execute_script(placed)
                check(f"{lang}: (1) at the window's {browser.execute_script('return innerWidth')} px, the three cards on one line, as v5 sets them",
                      len(at) == 3 and len({top for top, _ in at}) == 1, at)
                twice = browser.execute_script("return [...document.querySelectorAll('#welcome .engine-card')].map((c) => [c.querySelector('.name').textContent, c.querySelector('.where')?.textContent ?? null])")
                check(f"{lang}: (1) no card says twice where it runs: its line of place never its name again",
                      len(twice) == 3 and all(name != where for name, where in twice), twice)
                # Each card's lines in order under its name, none over another, and the same part at the same height on the
                # three cards (± 1 px): D157's aligned rows (accepted 2026-12-06) govern the packing this check held since
                # D126 (#1307, 2026-11-27); a part a card lacks leaves its row empty.
                parts = browser.execute_script(
                    "return [...document.querySelectorAll('#welcome .engine-card')].map((c) => { const top = c.getBoundingClientRect().top;"
                    " return ['label > .name', 'label > .where', 'label > .state', 'label > .facts', 'details > summary'].map((s) => c.querySelector(s))"
                    ".filter(Boolean).map((e) => { const r = e.getBoundingClientRect(); return [e.matches('summary') ? 'summary' : e.className.split(' ')[0], r.top - top, r.bottom - top]; }); })")
                ordered = all(all(later[1] >= earlier[2] - 0.5 for earlier, later in zip(card, card[1:])) for card in parts)
                tops: dict[str, list[float]] = {}
                for card in parts:
                    for part, top, _ in card:
                        tops.setdefault(part, []).append(top)
                aligned = all(max(at) - min(at) <= 1 for at in tops.values())
                check(f"{lang}: (1) each card's lines in order under its name, none over another, the same part at the same height on the three cards (D157)",
                      len(parts) == 3 and ordered and aligned, parts)
                go = browser.execute_script("const b = document.getElementById('first-next'); return [b.textContent.trim(), !!b.lastElementChild?.matches('svg.glyph[aria-hidden=true]')]")
                check(f"{lang}: (1) « Continuer » its chevron after its words, hidden from a screen reader (v5)",
                      go[1] and go[0] in ("Continuer", "Continue"), go)
                rings = rings_off(browser, "#welcome")
                check(f"{lang}: (1) every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                      rings["focused"] > 0 and rings["off"] == [], rings)
                drawn = browser.execute_script(PICTURE, "#first-choice")
                check(f"{lang}: (1) v5's picture of two voices into a page, before the title, hidden from a screen reader, its tokens' colours, its motion over within 5 s",
                      drawn == picture(1), drawn)
                voices = browser.execute_script("return ['.you', '.others'].map((c) => document.querySelector('#first-choice svg.illus ' + c)?.textContent)")
                check(f"{lang}: (1) the picture's two words, each its voice's, as the recording bar says them",
                      voices == (["Vous", "Les autres"] if lang == "fr" else ["You", "Others"]), voices)
                violations = axe_violations(browser)
                check(f"{lang}: (1) no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
                face_plain(browser, "#welcome", f"{lang}: (1) the first run's choice")
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d126-choice-{lang}-{theme}", theme)
                # A narrow window: one card a line, nothing wider than the window, shot in both themes.
                wide = browser.get_window_size()
                browser.set_window_size(420, 860)
                time.sleep(0.5)
                at = browser.execute_script(placed)
                fits = browser.execute_script("const e = document.documentElement; return [innerWidth, e.scrollWidth <= e.clientWidth]")
                check(f"{lang}: (1) at the window's {fits[0]} px, one card a line, nothing wider than the window",
                      fits[0] <= 420 and fits[1] and len(at) == 3 and len({left for _, left in at}) == 1 and len({top for top, _ in at}) == 3, (fits, at))
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d126-choice-{lang}-small-{theme}", theme)
                browser.set_window_size(wide["width"], wide["height"])
                time.sleep(0.5)
                press(browser, "first-later")
                sound = wait_for(browser, lambda b: b.execute_script(title2) is not None, 10)
                flowing.set()
                text = window.file.read_text()
                check(f"{lang}: (1) « Je choisirai plus tard » keeps « Auto »: nothing written for who writes, then screen (2)",
                      sound and "minutes_provider" not in text and "minutes_model" not in text, (browser.execute_script(welcome), text))
                shown = browser.execute_script(title2)
                check(f"{lang}: (2) its title, mock-up v5's", shown and (words2 is None or shown == words2), shown)
                step = browser.execute_script("const s = document.getElementById('first-steps'); return s ? [s.getAttribute('aria-label'), [...s.children].map((i) => i.classList.contains('on'))] : null")
                check(f"{lang}: (2) its steps « 2 of 3 »", step is not None and step[1] == [True, True, False] and (lang != "fr" or step[0] == "Étape 2 sur 3"), step)
                listening = "return window.__TAURI__.core.invoke('sound_check_now').then((n) => n.open, () => null)"
                check(f"{lang}: (2) the microphone and the call listened to while it shows", browser.execute_script(listening) is True, browser.execute_script(listening))
                # The capture stand-in hears 40 % on the microphone and 5 % on the call (scenario AZ's levels).
                moving = wait_for(browser, lambda b: b.execute_script(meters) == [["near", "40%"], ["far", "5%"]], 5)
                check(f"{lang}: (2) the sound checked inline: two meters, the microphone and the call, each moving with its level",
                      moving, browser.execute_script(meters))
                said = wait_for(browser, lambda b: (p := b.execute_script(progress)) and len(re.findall(size, p[1])) >= 2 and re.search(left, p[1]), 8)
                got = browser.execute_script(progress)
                check(f"{lang}: (2) under it, what is prepared: a progress, its size come and in all, and the time left",
                      bool(said) and got[0] == "progressbar" and got[2], got)
                # Heard as it reads (the coordinator's audit of #1325): its value said in words, « 150 ko sur 1,2 Mo, environ 11 s ».
                heard = browser.execute_script("const p = document.getElementById('first-progress'); return [p.getAttribute('aria-valuetext'), document.getElementById('first-progress-said').textContent]")
                check(f"{lang}: (2) the progress's value said in words to a screen reader, as its line says it",
                      bool(heard[0]) and len(re.findall(size, heard[0])) >= 2 and heard[0] == heard[1].replace(" · ", ", "), heard)
                # Where it comes from, in words, as v5 says it: the host the model is fetched from, and that it is checked.
                source = browser.execute_script("return document.querySelector('#first-sound .first-once')?.textContent ?? ''")
                host = browser.execute_script("return window.__TAURI__.core.invoke('makings').then((m) => m.model_offer_host)")
                check(f"{lang}: (2) where the engine comes from said in words, its host, and that it is checked (v5)",
                      bool(host) and host in source and (lang != "fr" or ("Une seule fois." in source and "vérifié" in source)), [source, host])
                # Its track seen on the card, 3:1 at least in both themes, as the steps' marks (WCAG 2.2 SC 1.4.11).
                if lang == "fr":
                    track, rgb = {}, lambda text: [float(n) for n in re.findall(r"[\d.]+", text)[:3]]
                    for theme in ("light", "dark"):
                        browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                        read = browser.execute_script("const p = getComputedStyle(document.getElementById('first-progress')), c = getComputedStyle(document.getElementById('first-sound'));"
                                                      " return [p.borderTopWidth, p.borderTopColor, c.backgroundColor]")
                        track[theme] = [read[0], round(contrast(rgb(read[1]), rgb(read[2])), 2)]
                    browser.execute_script("document.documentElement.style.cssText = ''")
                    check("(2) the progress's track edged on the card, 3:1 at least, light and dark (WCAG 2.2 SC 1.4.11)",
                          all(w == "1px" and r >= 3.0 for w, r in track.values()), track)
                drawn = browser.execute_script(PICTURE, "#first-sound")
                check(f"{lang}: (2) v5's picture of the two meters and the download, before the title, hidden from a screen reader, its tokens' colours, its motion over within 5 s",
                      drawn == picture(2), drawn)
                # Each side's disc tinted in its voice, as v5 draws it, never black (a paint WebKit drops is drawn black).
                tinted = browser.execute_script("return [...document.querySelectorAll('#first-sound svg.illus .tint')].map((c) => [getComputedStyle(c).fill, getComputedStyle(c).fillOpacity])")
                check(f"{lang}: (2) the picture's two discs tinted in their voice's colour at 16 %, never black",
                      len(tinted) == 2 and all(fill != "rgb(0, 0, 0)" and opacity == "0.16" for fill, opacity in tinted), tinted)
                violations = axe_violations(browser)
                check(f"{lang}: (2) no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
                # No machine's address in a published shot: the stand-in's host said as the published one is (huggingface.co).
                browser.execute_script(published_host)
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d126-sound-{lang}-{theme}", theme)
                # A narrow window: nothing wider than it, shot in both themes.
                wide = browser.get_window_size()
                browser.set_window_size(420, 860)
                time.sleep(0.5)
                fits = browser.execute_script("const e = document.documentElement; return [innerWidth, e.scrollWidth <= e.clientWidth]")
                check(f"{lang}: (2) at the window's {fits[0]} px, nothing wider than the window", fits[0] <= 420 and fits[1], fits)
                browser.execute_script(published_host)
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d126-sound-{lang}-small-{theme}", theme)
                browser.set_window_size(wide["width"], wide["height"])
                time.sleep(0.5)
                if lang == "fr":
                    # « Retour »: screen (1) again, its heading focused, nothing listened to; then on again.
                    press(browser, "first-back")
                    back = wait_for(browser, lambda b: b.execute_script(title) is not None and b.execute_script(title2) is None, 5)
                    focus = browser.execute_script("return document.activeElement.id")
                    check("(2) « Retour »: screen (1) again, its heading focused, the sound no longer listened to",
                          back and focus == "welcome-heading" and wait_for(browser, lambda b: b.execute_script(listening) is False, 3),
                          (browser.execute_script(title), focus, browser.execute_script(listening)))
                    # « Retour » keeps what was chosen on (1) (nora's reading of #1325): another card than « Auto », on to (2), back.
                    checked = "return document.querySelector('#welcome .engine-card input:checked')?.closest('.engine-card').dataset.engine ?? null"
                    browser.execute_script("document.querySelector('#welcome .engine-card[data-engine=local] input').click()")
                    press(browser, "first-later")
                    wait_for(browser, lambda b: b.execute_script(title2) is not None, 10)
                    press(browser, "first-back")
                    wait_for(browser, lambda b: b.execute_script(title2) is None, 5)
                    check("(2) « Retour »: screen (1) as it was left, the card chosen still chosen",
                          browser.execute_script(checked) == "local", browser.execute_script(checked))
                    browser.execute_script("document.querySelector('#welcome .engine-card[data-engine=auto] input').click()")
                    press(browser, "first-later")
                    wait_for(browser, lambda b: b.execute_script(title2) is not None, 10)
                    # The window hidden: the sound no longer listened to; shown again, screen (2) listens again and acts.
                    seen = "Object.defineProperty(document, 'visibilityState', {configurable: true, get: () => arguments[0]}); document.dispatchEvent(new Event('visibilitychange'))"
                    browser.execute_script(seen, "hidden")
                    hushed = wait_for(browser, lambda b: b.execute_script(listening) is False, 3)
                    browser.execute_script(seen, "visible")
                    browser.execute_script("delete document.visibilityState")
                    again = wait_for(browser, lambda b: b.execute_script(title2) is not None and b.execute_script(listening) is True, 5)
                    check("(2) the window hidden, the sound no longer listened to; shown again, listened to again",
                          hushed and again, [hushed, browser.execute_script(title2), browser.execute_script(listening)])
                    # The capture listening for real — its meters moving — before (2) is left again: a stop sent while the
                    # program still starts is not read before it does, and the shell kills it past D88's second (#1325's attest).
                    wait_for(browser, lambda b: b.execute_script(meters) == [["near", "40%"], ["far", "5%"]], 5)
                    # Hidden and shown again at once — another window glanced at —: shown while the sound still closes, screen (2)
                    # listens again all the same (the attest of #1325 at 6d38cdaf, under the load of the whole e2e).
                    browser.execute_script(seen, "hidden")
                    browser.execute_script(seen, "visible")
                    browser.execute_script("delete document.visibilityState")
                    quick = wait_for(browser, lambda b: b.execute_script(title2) is not None and b.execute_script(listening) is True, 5)
                    check("(2) hidden and shown again at once, listened to again", quick, [browser.execute_script(title2), browser.execute_script(listening)])
                    wait_for(browser, lambda b: b.execute_script(meters) == [["near", "40%"], ["far", "5%"]], 5)
                press(browser, "first-works")
                ready = wait_for(browser, lambda b: b.find_element(By.ID, "none").is_displayed()
                                 and b.find_element(By.ID, "none").text in ("Prêt. Enregistrez votre premier appel.", "Ready. Record your first call."), 10)
                text = window.file.read_text()
                check(f"{lang}: (2) « Ça marche »: nothing written for who writes, then screen (3), the empty window said ready (CU)",
                      ready and "minutes_provider" not in text and "minutes_model" not in text, (browser.find_element(By.ID, "none").text, text))
                # Listened to while screen (2) showed (above), and no longer once it is left.
                closed = wait_for(browser, lambda b: b.execute_script(listening) is False, 3)
                check(f"{lang}: (2) left, the sound no longer listened to", closed, browser.execute_script(listening))
                if lang == "fr":
                    check("the window left is not changed: the small one stays the one reopened (D35)", "window =" not in text, text)
            if lang == "fr":
                # Started again, welcomed: no first run.
                window.args = ["--window"]
                with window as browser:
                    time.sleep(1)
                    check("welcomed, it never comes back at a start", browser.execute_script(welcome) == "" and browser.find_elements(By.ID, "small-record"))

        # From the applications' menu, not welcomed: the first run all the same; left midway, its choice is not kept.
        window = started("menu", "fr_FR.UTF-8", ["--window"])
        with window as browser:
            drawn = wait_for(browser, lambda b: b.execute_script(cards) is not None, 10)
            check("started with --window, not welcomed, no meeting: the full window opens on the assistant",
                  drawn and not browser.find_elements(By.ID, "small-record") and len(browser.window_handles) == 1,
                  (browser.window_handles, browser.execute_script(welcome)))
            wait_for(browser, lambda b: "welcomed = true" in window.file.read_text(), 5)
            before = window.file.read_text()
            browser.execute_script("document.querySelector('#welcome .engine-card[data-engine=online] input').click()")
            # Screen (2) left by another address — Settings, from the address bar or a shortcut —: the sound no longer listened to.
            browser.execute_script("document.querySelector('#welcome .engine-card[data-engine=auto] input').click()")
            press(browser, "first-later")
            on_two = wait_for(browser, lambda b: b.execute_script(title2) is not None and b.execute_script(listening) is True, 10)
            wait_for(browser, lambda b: b.execute_script(meters) == [["near", "40%"], ["far", "5%"]], 5)
            browser.execute_script("location.hash = '#/settings'")
            left = wait_for(browser, lambda b: b.execute_script(listening) is False, 3)
            check("(2) left for another page, the sound no longer listened to", on_two and left, browser.execute_script(listening))
        check("left midway, nothing of its answers is written", window.file.read_text() == before, window.file.read_text())
    finally:
        flowing.set()
        server.shutdown()
