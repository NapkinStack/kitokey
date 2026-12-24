"""The window's e2e: models_catalogue (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import json
import os
import subprocess
import threading
import time
import wave
from selenium.webdriver.common.by import By
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.select import Select
from e2e.look import axe_themed, buttons_fit, fetch_measured, measured_where_asked, shot_themed
from e2e.page import TOAST_WATCH, choose, face_plain, press, readings_held, readings_released, toast_said
from e2e.report import check
from e2e.standins import TEST_CAUSES, WORK, ListServed, list_served, transcribing
from e2e.window import Window, session, tray_labels, wait_for

# The state on this computer's card for the transcription (D223).
HEARING_STATE = "return document.querySelector('#engine-cards-transcribe .engine-card[data-where=here] .state')?.innerText.trim() ?? null"


def fetched_by_tray(browser, at: str) -> list:
    """D165: the model's offer `at` (a CSS selector) focused, its fetch started by the tray's entry, not by the button —
    the page's own reading draws its progress, then the offer again once the file is refused. The focus read each time:
    [on the progress, back on the button] (WCAG 2.2 SC 2.4.3, D101; ines on #1572)."""
    focused = "const a = document.activeElement; return a ? [a.id, a.tagName.toLowerCase(), a.getAttribute('role')] : null"
    browser.execute_script("document.querySelector(arguments[0]).focus()", at)
    # The tray's « Télécharger le modèle » runs the same fetch as `model_fetch` (main.rs, "download").
    browser.execute_script("window.__TAURI__.core.invoke('model_fetch')")
    wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, f"{at}[role=progressbar]"), 5)
    on = browser.execute_script(focused)
    wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, f"button{at.split()[-1]}"), 15)
    return [on, browser.execute_script(focused)]


def model_offered(now: dt.datetime) -> None:
    """T. The default model missing: the window offers the tray's own fetch where it says so (D36)."""
    print("T. the transcription model missing: offered in the window too, where it says so (D36)")
    served, right = WORK / "served", os.urandom(300_000)
    served.mkdir()
    (served / "model.bin").write_bytes(os.urandom(300_000))  # served first: not the published file
    asked = []
    # Its last bytes kept while its progress is measured, until its value was read twice.
    whole = threading.Event()
    whole.set()

    # Served slowly — 30 kB every 0.3 s, three seconds a fetch — so that its coming is seen.
    class Slow(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(served), **kwargs)

        def log_message(self, *_):
            asked.append(self.path)

        def copyfile(self, source, sink):
            while chunk := source.read(30_000):
                if source.tell() == 300_000:
                    whole.wait(10)
                sink.write(chunk)
                sink.flush()
                time.sleep(0.3)

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Slow)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    host = f"127.0.0.1:{server.server_address[1]}"
    meetings, data = WORK / "fetching", WORK / "data-fetching"
    session(meetings / "2026-10-25_10-00", now - dt.timedelta(hours=1), 5, {})
    # Its sound playable, as a meeting just recorded has it (#1134): the page offers its player before any transcript.
    waiting = meetings / "2026-10-25_10-00"
    record = json.loads((waiting / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (waiting / "session.json").write_text(json.dumps(record))
    with wave.open(str(waiting / "local.wav"), "wb") as made:
        made.setnchannels(1)
        made.setsampwidth(2)
        made.setframerate(48000)
        made.writeframes(bytes(2 * 48000 * 2))
    (waiting / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    heard = meetings / "2026-10-25_10-00" / "transcript.jsonl"
    fetched = data / "kitokey" / "models" / "ggml-large-v3-turbo-q8_0.bin"
    window = Window(meetings, "fr_FR.UTF-8")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_MODEL_PUBLISHED=f"http://{host}/model.bin 300000 {hashlib.sha256(right).hexdigest()}")
    said = "return document.getElementById('model-state')?.innerText || ''"
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "model-fetch"))
        label = browser.find_element(By.ID, "model-fetch").text if offered else ""
        caption = browser.execute_script("return document.getElementById('model-fetch-from')?.textContent ?? null")
        check("Settings offer the missing model: « Télécharger », 28 characters at most, its size alone beside it, no host (D165, D222)",
              offered and label == "Télécharger" and caption == "300 ko", (label, caption))
        check("nothing is fetched before the click", asked == [], asked)
        face_plain(browser, "#model-state", "Settings, the model offered")
        face_plain(browser, "#settings fieldset.engine-cards", "Settings' engine cards")
        # D165: the caption now under the button; at 420 px it holds in its card (ines on #1572).
        wide = browser.get_window_size()
        browser.set_window_size(420, wide["height"])
        buttons_fit(browser, "#model-state", "Settings, the model offered (D165)")
        browser.set_window_size(wide["width"], wide["height"])
        # Coming back to the window draws it anew, by design: the window's focus waited for first —
        # the desktop being in use, it may come late (#510).
        wait_for(browser, lambda b: b.execute_script("return document.hasFocus()"), 5)
        time.sleep(0.5)
        button = browser.find_element(By.ID, "model-fetch")
        time.sleep(3.5)
        check("in Settings too, the offer is not drawn again while nothing changes", not staleness_of(button)(browser))
        kept = fetched_by_tray(browser, "#model-state #model-fetch")
        check("in Settings, the offer focused and its fetch started by the tray: the focus on its progress, then on the offer again once refused, never on the page's start (D101, D165)",
              kept == [["model-fetch", "div", "progressbar"], ["model-fetch", "button", None]], kept)
        whole.clear()
        measured = fetch_measured(browser, "#model-state #model-fetch", risen=whole.set)
        check("pressed, the button's own box becomes its progress: a progressbar named by its task, its value rising, the bytes beside (D165)",
              measured_where_asked(measured, "Préparation de la transcription"), measured)
        coming = wait_for(browser, lambda b: "Téléchargement en cours" in b.execute_script(said) and not b.find_elements(By.CSS_SELECTOR, "button#model-fetch"), 3)
        check("once clicked, it is said coming, and not offered again", coming or measured["seen"], browser.execute_script(said))
        again = wait_for(browser, lambda b: b.find_elements(By.ID, "model-fetch"), 15)
        check("a file that is not the published one: nothing kept, offered again", again and not fetched.exists() and asked != [], asked)
        # Its progress gone under the focus, the focus on what takes its place, the offer again (WCAG 2.4.3, D101; ines on #1572).
        held = browser.execute_script("const a = document.activeElement; return [a.id, a.tagName.toLowerCase()]")
        check("in Settings, its fetch refused: the focus that was on its progress on the offer again, never on the page's start (D101, D165)",
              held == ["model-fetch", "button"], held)
        (served / "model.bin").write_bytes(right)
        press(browser, "model-fetch")
        ready = wait_for(browser, lambda b: b.execute_script(HEARING_STATE) == "Prêt", 15)
        check("fetched from Settings, the model is ready there, said on its card", ready and fetched.read_bytes() == right, browser.execute_script(HEARING_STATE))
        time.sleep(1)
        check("with none in line, no transcript is made", not heard.exists())
        # The model gone again, a meeting waits for it: offered on its page, where it waits.
        fetched.unlink()
        browser.execute_script("location.hash = '#/meeting/2026-10-25_10-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-transcript"))
        press(browser, "make-transcript")
        waits = "return document.getElementById('transcript-state')?.innerText || ''"
        offered = wait_for(browser, lambda b: "En attente du modèle de transcription" in b.execute_script(waits) and b.find_elements(By.CSS_SELECTOR, "#transcript-state #model-fetch"))
        check("a meeting waiting for the model offers it on its page", offered, browser.execute_script(waits))
        face_plain(browser, "#transcript-state", "a meeting waiting for the model")
        # #933: the offer names what follows it, the transcript (as D113's Refaire… names what it starts).
        fetch_said = browser.execute_script("return document.querySelector('#transcript-state #model-fetch')?.textContent ?? null")
        check("on a meeting's page, the model's offer names what follows, the transcription, never its host (#933, D145)",
              fetch_said == "Préparer la transcription", fetch_said)
        # D165, D222: its size alone beside it, never in its label nor a host; at 420 px it holds in its card.
        beside = browser.execute_script("return document.querySelector('#transcript-state #model-fetch-from')?.textContent ?? null")
        check("on a meeting's page, the size alone beside the offer, never in its label, no host (D165, D222)", beside == "300 ko", beside)
        wide = browser.get_window_size()
        browser.set_window_size(420, wide["height"])
        buttons_fit(browser, "#transcript-state", "a meeting waiting for the model, its offer (D165)")
        browser.set_window_size(wide["width"], wide["height"])
        # Said once (#775): what it waits for, never « Pas encore de transcription » beside it.
        nones = browser.execute_script("return [...document.querySelectorAll('#meeting .transcript .none')].filter(e => e.offsetParent !== null).map(e => e.textContent)")
        check("a transcript waiting for its model says that alone, not also that there is none (#775)", nones == [], nones)
        # #1116 (the decider, 2026-11-21 ~19h): no transcript yet, the who-spoke area keeps no blank height — one line says
        # when it will appear (an empty state says what will come, NN/g), in the soft colour. #1134: the line stands in the
        # who-spoke card, never in the drawing, which is the player's slider once the sound plays.
        later = ("const c = document.querySelector('#meeting .drawn'), d = document.querySelector('#meeting .drawing'),"
                 " p = document.getElementById('who-spoke-later'); if (!c || !p) return null;"
                 " return {text: p.textContent, card: c.contains(p), drawing: d ? Math.round(d.getBoundingClientRect().height) : 0}")
        no_blank = browser.execute_script(later)
        check("no transcript yet: one line says when who spoke will appear, in the who-spoke card, no blank canvas (#1116, #1134)",
              no_blank is not None and no_blank["text"] == "Le temps de parole s’affichera après la transcription." and no_blank["card"]
              and no_blank["drawing"] <= 24, no_blank)
        # #1134: its sound playable, the player is offered, its slider a bare track: a slider's children are presentational
        # (WAI-ARIA 1.2), so the line said outside it, and a press on the line no seek.
        # Its target and its rail read each on its own element (2.5.8): the slider's box, at least 24 px; the rail drawn in it,
        # its ::before, 4 to 8 px — a rail not drawn reads 0 (cc98fad: a 6 px height eaten by border-box padding, i-v1138ok).
        bare = ("const s = document.querySelector('#meeting [role=slider]'), p = document.getElementById('who-spoke-later');"
                " return {slider: !!s, play: !!document.getElementById('play'), line_in: !!(s && p && s.contains(p)),"
                " text: s ? s.textContent.trim() : null, height: s ? Math.round(s.getBoundingClientRect().height) : 0,"
                " rail: s ? Math.round(parseFloat(getComputedStyle(s, '::before').height) || 0) : 0,"
                " width: s ? Math.round(s.getBoundingClientRect().width) : 0}")
        track = browser.execute_script(bare)
        check("no transcript yet, its sound playable: the player offered, its slider a bare rail of 4 to 8 px in a 24 px target, the line outside it (#1134)",
              track["slider"] and track["play"] and not track["line_in"] and track["text"] == "" and track["height"] >= 24 and 4 <= track["rail"] <= 8 and track["width"] >= 200, track)
        # A legend names and scales what is drawn: nothing drawn yet, no legend — the header says the meeting's length (#1134).
        legends = browser.execute_script("return [...document.querySelectorAll('#meeting .legend')].filter(e => e.getClientRects().length).map(e => e.textContent)")
        check("no transcript yet: no legend, nothing drawn to name or to scale (#1134)", legends == [], legends)
        size = browser.get_window_size()
        for width in (420, 1100):
            browser.set_window_size(width, 800)
            time.sleep(0.5)
            browser.execute_script("scrollTo(0, 0)")
            if width == 420:
                buttons_fit(browser, "body", "a meeting waiting for the model, its offer shown")
            for theme in ("light", "dark"):
                shot_themed(browser, f"d1116-untranscribed-{width}-{theme}", theme)
        browser.set_window_size(size["width"], size["height"])
        time.sleep(0.3)
        # The tray's entry that fetches it follows the language chosen, at once (D64).
        speak = lambda code: browser.execute_script("return window.__TAURI__.core.invoke('settings_saved', {change: {language: arguments[0]}})", code)
        tray = lambda b, said: any(label.startswith(said) for label in tray_labels())
        offered = wait_for(browser, lambda b: tray(b, "Télécharger le modèle ("), 5)
        speak("en")
        english = wait_for(browser, lambda b: tray(b, "Download the model ("), 5)
        speak("")
        check("the tray's entry that fetches it speaks the language chosen, at once", offered and english
              and wait_for(browser, lambda b: tray(b, "Télécharger le modèle"), 5), tray_labels())
        # Its size said as the window says it, « 300 ko », a no-break space before the unit (#1480).
        check("the tray's entry says the model's size in French units, as the window does (#1480)",
              f"Télécharger le modèle (300\u00a0ko, {host})" in tray_labels(), tray_labels())
        # Offered, it stays the same button across the page's readings: a focus on it is kept.
        button = browser.find_element(By.ID, "model-fetch")
        time.sleep(3.5)
        check("the offer is not drawn again while nothing changes", not staleness_of(button)(browser))
        (served / "model.bin").write_bytes(os.urandom(300_000))  # refused this time: the offer comes back
        kept = fetched_by_tray(browser, "#transcript-state #model-fetch")
        (served / "model.bin").write_bytes(right)
        check("on a meeting's page, the offer focused and its fetch started by the tray: the focus on its progress, then on the offer again once refused, never on the page's start (D101, D165)",
              kept == [["model-fetch", "div", "progressbar"], ["model-fetch", "button", None]], kept)
        whole.clear()
        measured = fetch_measured(browser, "#transcript-state #model-fetch", risen=whole.set)
        check("pressed on a meeting's page, the offer's own box becomes its progress, named by its task, the bytes beside (D165)",
              measured_where_asked(measured, "Préparation de la transcription"), measured)
        coming = wait_for(browser, lambda b: "téléchargement en cours" in b.execute_script(waits) and not b.find_elements(By.CSS_SELECTOR, "button#model-fetch"), 3)
        check("while it comes, the meeting says so and offers it no more", coming or measured["seen"], browser.execute_script(waits))
        made = wait_for(browser, lambda b: heard.exists(), 15)
        check("fetched from the meeting, its transcript is made", made and fetched.read_bytes() == right)
        # Its progress gone under the focus, the transcript being made: the focus left in the page, never on its start (ines on #1572).
        held = browser.execute_script("const a = document.activeElement; return !a || a === document.body ? 'body' : [a.id, !!a.closest('#meeting')]")
        check("on a meeting's page, its fetch done: the focus that was on its progress kept in the page, never on its start (WCAG 2.4.3, D101, D165)",
              held != "body" and held[1], held)
    # A model the user named, not on this computer: theirs, nothing offered.
    named = Window(meetings, "fr_FR.UTF-8", f'model = "{WORK / "mine.bin"}"\n')
    named.env.update(XDG_DATA_HOME=str(WORK / "data-named"), KITOKEY_MODEL_PUBLISHED=window.env["KITOKEY_MODEL_PUBLISHED"])
    with named as browser:
        browser.find_element(By.ID, "settings-link").click()
        drawn = wait_for(browser, lambda b: "Introuvable sur cet ordinateur" in b.execute_script(said))
        time.sleep(1)
        check("a model the user named is not offered: theirs", drawn and not browser.find_elements(By.ID, "model-fetch")
              and "proposé" not in browser.execute_script(said), browser.execute_script(said))
        before = len(asked)
        browser.execute_script("window.__TAURI__.core.invoke('model_fetch')")
        time.sleep(1.5)
        check("asked all the same, nothing is fetched for it", len(asked) == before and not (WORK / "data-named" / "kitokey" / "models").exists(), asked)
    server.shutdown()


def models_listed(now: dt.datetime) -> None:
    """U. Settings offer a short list of models to download, each said by what it is good for (D37)."""
    print("U. Settings: a short list of models to download, each said by what it is good for (D37)")
    served, turbo, small = WORK / "served-list", os.urandom(200_000), os.urandom(100_000)
    served.mkdir()
    (served / "turbo.bin").write_bytes(turbo)
    (served / "small.bin").write_bytes(os.urandom(100_000))  # served first: not the published file
    asked = []

    # Served slowly — 20 kB every 0.3 s — so that how far it is can be read.
    class Slow(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(served), **kwargs)

        def log_message(self, *_):
            asked.append(self.path)

        def copyfile(self, source, sink):
            while chunk := source.read(20_000):
                sink.write(chunk)
                sink.flush()
                time.sleep(0.3)

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Slow)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    at = f"http://127.0.0.1:{server.server_address[1]}"
    meetings, data = WORK / "listing", WORK / "data-listing"
    session(meetings / "2026-10-25_11-00", now - dt.timedelta(hours=1), 5, {"local.wav": 2000})
    heard = meetings / "2026-10-25_11-00" / "transcript.jsonl"
    models = data / "kitokey" / "models"
    window = Window(meetings, "fr_FR.UTF-8")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_MODEL_PUBLISHED=";".join([
        f"{at}/turbo.bin 200000 {hashlib.sha256(turbo).hexdigest()}",
        f"{at}/small.bin 100000 {hashlib.sha256(small).hexdigest()}",
    ]))
    row = "return document.querySelector('[data-offered=\"{}\"]')?.innerText || ''"
    turbo_row, small_row = row.format("ggml-large-v3-turbo-q8_0.bin"), row.format("ggml-small-q8_0.bin")
    # A fetch's « Annuler » (D222) offers no fetch.
    offers = "return [...document.querySelectorAll('#offered button:not([id$=\"-cancel\"]), #model-fetch')].filter(b => !b.disabled).length"
    # On disk, its row holds its deletion (D222).
    kept = "return !!document.querySelector('[data-offered=\"{}\"] .delete')"
    turbo_kept, small_kept = kept.format("ggml-large-v3-turbo-q8_0.bin"), kept.format("ggml-small-q8_0.bin")
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        listed = wait_for(browser, lambda b: b.execute_script(turbo_row) and b.execute_script(small_row))
        said = (browser.execute_script(turbo_row), browser.execute_script(small_row))
        check("Settings list Whisper large v3 turbo and Whisper small, each with its size and what it is good for, no host (D222)",
              listed and "Whisper large v3 turbo" in said[0] and "200 ko" in said[0] and "Recommandé" in said[0]
              and "Whisper small" in said[1] and "ordinateur plus ancien" in said[1]
              and not any(at.split("/")[2] in line or "127.0.0.1" in line for line in said), said)
        check("each not on this computer is offered", "Télécharger" in said[0] and "Télécharger" in said[1], said)
        check("nothing is fetched before a click", asked == [], asked)
        chosen = browser.execute_script("return document.getElementById('model').selectedOptions[0]?.text || ''")
        check("the model chosen and missing is said so in the choice, not shown as another", "pas encore" in chosen, chosen)
        # A meeting waiting for the model chosen, the small one coming: its offer waits too.
        browser.execute_script("location.hash = '#/meeting/2026-10-25_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-transcript"))
        press(browser, "make-transcript")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#transcript-state #model-fetch"))
        browser.execute_script("window.__TAURI__.core.invoke('model_offered_fetch', {file: 'ggml-small-q8_0.bin'})")
        waits = wait_for(browser, lambda b: b.execute_script("return document.getElementById('model-fetch')?.disabled === true"), 5)
        check("another model coming, a meeting waiting for the chosen one offers it greyed", waits)
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('model-fetch')?.disabled === false"), 15)
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.execute_script(small_row) and "Télécharger" in b.execute_script(small_row))
        # Clickable once the fetch before it has let go — greyed until then, a click on it is none.
        wait_for(browser, lambda b: b.execute_script("return document.querySelector('[data-offered=\"ggml-small-q8_0.bin\"] button')?.disabled === false"), 10)
        # Reached as a person reaches it: the list unfolded, its row's button shown (D37).
        if browser.execute_script("return document.getElementById('offered')?.hidden === true"):
            press(browser, "offered-toggle")
        wait_for(browser, lambda b: b.execute_script("return document.querySelector('[data-offered=\"ggml-small-q8_0.bin\"] .state .fetch > .button')?.getClientRects().length > 0"), 3)
        measured = fetch_measured(browser, "[data-offered=\"ggml-small-q8_0.bin\"] .state .fetch > .button", 1)
        # 100 ko come in a second: its value read once at least, rising or not (D165).
        check("pressed in Settings' list, the row's button becomes its progress in the same box, named by its task, the bytes beside (D165)",
              measured_where_asked(measured, "Préparation de la transcription", rising=False), measured)
        far = wait_for(browser, lambda b: "%" in b.execute_script(small_row), 5)
        check("being downloaded, how far is said on its row", far or measured["seen"], browser.execute_script(small_row))
        check("one fetch at a time: nothing else is offered meanwhile", browser.execute_script(offers) == 0, browser.execute_script(offers))
        again = wait_for(browser, lambda b: "Télécharger" in b.execute_script(small_row) and "%" not in b.execute_script(small_row), 15)
        check("a file that is not the published one: nothing kept, offered again", again and not (models / "ggml-small-q8_0.bin").exists())
        held = browser.execute_script("const a = document.activeElement; return [a.tagName.toLowerCase(), !!a.closest('[data-offered=\"ggml-small-q8_0.bin\"]')]")
        check("in Settings' list, its fetch refused: the focus that was on its progress on the row's offer again, never on the page's start (D101, D165)",
              held == ["button", True], held)
        (served / "small.bin").write_bytes(small)
        notified = WORK / "notified-small"
        monitor = subprocess.Popen(
            ["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
            stdout=open(notified, "w"), stderr=subprocess.DEVNULL,
        )
        try:
            time.sleep(0.5)
            browser.execute_script("document.querySelector('[data-offered=\"ggml-small-q8_0.bin\"] button').click()")
            here = wait_for(browser, lambda b: b.execute_script(small_kept), 15)
            check("fetched, its row holds it on this computer: its deletion offered, no download (D222)", here and "Télécharger" not in browser.execute_script(small_row) and (models / "ggml-small-q8_0.bin").read_bytes() == small, browser.execute_script(small_row))
            told = wait_for(browser, lambda b: "Choisissez-le" in notified.read_text(), 5)
        finally:
            monitor.terminate()
            monitor.wait(timeout=10)
        check("its notice says to choose it, never that a transcript begins",
              told and "La transcription démarre" not in notified.read_text() and not heard.exists(), notified.read_text()[-400:])
        names = [o.text for o in browser.find_elements(By.CSS_SELECTOR, "#model option")]
        check("it is offered among the models to choose", any(name.startswith("Whisper small") for name in names), names)
        check("the choice stays the user's", "ggml-small" not in window.file.read_text()
              and "pas encore" in browser.execute_script("return document.getElementById('model').selectedOptions[0]?.text || ''"))
        # The turbo's row and D36's offer are the same fetch.
        browser.execute_script("document.querySelector('[data-offered=\"ggml-large-v3-turbo-q8_0.bin\"] button').click()")
        both = wait_for(browser, lambda b: "%" in b.execute_script(turbo_row) and not b.find_elements(By.CSS_SELECTOR, "button#model-fetch"), 5)
        check("the turbo's row and the missing model's offer are one fetch", both, browser.execute_script(turbo_row))
        ready = wait_for(browser, lambda b: b.execute_script(turbo_kept) and b.execute_script(HEARING_STATE) == "Prêt", 20)
        check("fetched, the model chosen is ready", ready and (models / "ggml-large-v3-turbo-q8_0.bin").read_bytes() == turbo)
        # D222 c2: another model than the recommended one in use, deleted: the dialog says what takes its place, and it does.
        choose(browser, "model", str(models / "ggml-small-q8_0.bin"))
        used = "return !!document.querySelector('[data-offered=\"{}\"] .chip')"
        wait_for(browser, lambda b: "ggml-small" in window.file.read_text() and b.execute_script(used.format("ggml-small-q8_0.bin")), 10)
        says = "return document.querySelector('dialog[open] p')?.textContent ?? ''"
        # A file of the same name chosen in another folder is the one in use, not the list's.
        elsewhere = WORK / "elsewhere" / "ggml-small-q8_0.bin"
        elsewhere.parent.mkdir(exist_ok=True)
        elsewhere.write_bytes(small)
        saved = window.file.read_text()
        window.file.write_text(saved.replace(str(models / "ggml-small-q8_0.bin"), str(elsewhere)))
        browser.execute_script("refresh()")
        other = wait_for(browser, lambda b: b.execute_script("return document.getElementById('model').value") == str(elsewhere), 10)
        chip = browser.execute_script(used.format("ggml-small-q8_0.bin"))
        browser.find_element(By.CSS_SELECTOR, '[data-offered="ggml-small-q8_0.bin"] .delete').click()
        wait_for(browser, lambda b: b.execute_script(says), 5)
        asked_so = browser.execute_script(says)
        check("a model of the same name in use from another folder: the list's is not « Utilisé », its deletion names no « Recommandé » (D222 2)",
              other and not chip and "Cela libère" in asked_so and "Recommandé" not in asked_so, (other, chip, asked_so))
        browser.find_element(By.CSS_SELECTOR, "dialog[open] [data-role=cancel]").click()
        window.file.write_text(saved)
        browser.execute_script("refresh()")
        wait_for(browser, lambda b: b.execute_script(used.format("ggml-small-q8_0.bin")), 10)
        # The recommended one not on this computer: it takes the place once downloaded, and the dialog says so.
        aside = (models / "ggml-large-v3-turbo-q8_0.bin").rename(models / "aside")
        browser.execute_script("refresh()")
        wait_for(browser, lambda b: b.execute_script(turbo_row) and not b.execute_script(turbo_kept), 10)
        browser.find_element(By.CSS_SELECTOR, '[data-offered="ggml-small-q8_0.bin"] .delete').click()
        later = wait_for(browser, lambda b: "prendra sa place une fois téléchargé" in b.execute_script(says), 5)
        check("the model in use to be deleted, « Recommandé » not on this computer: said to take its place once downloaded (D222 2)", later, browser.execute_script(says))
        browser.find_element(By.CSS_SELECTOR, "dialog[open] [data-role=cancel]").click()
        aside.rename(models / "ggml-large-v3-turbo-q8_0.bin")
        browser.execute_script("refresh()")
        wait_for(browser, lambda b: b.execute_script(turbo_kept), 10)
        browser.find_element(By.CSS_SELECTOR, '[data-offered="ggml-small-q8_0.bin"] .delete').click()
        warned = wait_for(browser, lambda b: "Recommandé" in b.execute_script(says) and "prend sa place." in b.execute_script(says) and "attendront" not in b.execute_script(says), 5)
        browser.find_element(By.CSS_SELECTOR, "dialog[open] .actions .destructive").click()
        instead = wait_for(browser, lambda b: b.execute_script(used.format("ggml-large-v3-turbo-q8_0.bin")), 10)
        check("the model in use deleted: « Recommandé » said to take its place, then in use, the file gone from the disk and the settings (D222 2)",
              warned and instead and not (models / "ggml-small-q8_0.bin").exists() and "ggml-small" not in window.file.read_text(), window.file.read_text())
        # Come between two readings of what is being made, its download seen by none (D225).
        fetch = "[data-offered='ggml-small-q8_0.bin'] .fetch > button"
        wait_for(browser, lambda b: b.execute_script("return document.querySelector(arguments[0])?.disabled === false", fetch), 10)
        readings_held(browser, "makings")
        browser.execute_script("document.querySelector(arguments[0]).click()", fetch)
        ended = wait_for(browser, lambda b: (models / "ggml-small-q8_0.bin").exists() and b.execute_async_script(
            "const done = arguments[0]; window.__real('makings').then((m) => done(m.model_fetching === null))"), 15)
        readings_released(browser)
        check("a transcription model downloaded between two readings, seen coming by none: its row holds it all the same, its deletion offered, no download left",
              ended and wait_for(browser, lambda b: b.execute_script(small_kept) and "Télécharger" not in b.execute_script(small_row), 5), [ended, browser.execute_script(small_row)])
    server.shutdown()


def list_refreshed(now: dt.datetime) -> None:
    """W. The list of models is read again as Settings open, only signed by the decider's key, built in (D40, D56, D221)."""
    print("W. Settings: the list of models read again as they open, no button; refused, said once (D40, D56, D221)")
    # Served here: the list on main, with the decider's signature of it (registry/models.json.minisig),
    # none, or the list changed after it was signed. A key a test made is the shell's tests' only
    # (tests/registry_fetch.rs): no window holds one.
    served = ListServed()
    shipped, signature, asked = served.list, served.signature, served.asked
    meetings = WORK / "refreshed"
    meetings.mkdir()
    said = "return document.getElementById('offered-refreshed')?.innerText || ''"
    with Window(meetings, "fr_FR.UTF-8", env={"KITOKEY_REGISTRY": served.address}) as browser:
        check("nothing asked before Settings open", asked == [], asked)

        def opened(what: str, list_: bytes, signature: bytes | None) -> str:
            """The list served as `what` says, Settings opened from the list of meetings: what they say."""
            served.list, served.signature = list_, signature
            asked.clear()
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.find_element(By.ID, "settings").get_attribute("hidden") is not None, 10)
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: len(asked) == 2 and b.find_elements(By.ID, "offered-refreshed"), 10)
            time.sleep(0.5)
            return browser.execute_script(said)

        refusal = opened("unsigned", shipped, None)
        check("Settings opened: the list read again with no button, refused, said, the models shipped still offered",
              "Impossible d’actualiser la liste" in refusal and "restent disponibles" in refusal
              and asked == ["/models.json", "/models.json.minisig"] and not browser.find_elements(By.ID, "offered-refresh")
              and browser.find_elements(By.CSS_SELECTOR, '[data-offered="ggml-small-q8_0.bin"]'), (refusal, asked))
        asked.clear()
        browser.find_element(By.ID, "settings-tab-listening").click()
        time.sleep(1)
        check("another tab of Settings: nothing read again", asked == [], asked)
        for what, list_, signature_ in [("changed after the decider signed it", shipped.replace(b'"version": 1', b'"version":  1', 1), signature),
                                        ("its signature none", shipped, b"<html>")]:
            again = opened(what, list_, signature_)
            check(f"Settings opened again, a list {what}: read, refused, said no more, the models shipped still offered",
                  "Impossible d’actualiser" not in again and asked == ["/models.json", "/models.json.minisig"]
                  and browser.find_elements(By.CSS_SELECTOR, '[data-offered="ggml-small-q8_0.bin"]'), (again, asked))
        taken = opened("the decider's", shipped, signature)
        check("the list the decider signed, the one held: read, nothing said against it, its models offered",
              "Impossible d’actualiser" not in taken and asked == ["/models.json", "/models.json.minisig"]
              and browser.find_elements(By.CSS_SELECTOR, '[data-offered="ggml-small-q8_0.bin"]'), (taken, asked))
    served.shutdown()
    # Any other scenario's window, its address left as Window gives it (#1816).
    list_served().asked.clear()
    with Window(meetings, "fr_FR.UTF-8") as browser:
        browser.find_element(By.ID, "settings-link").click()
        read = wait_for(browser, lambda b: len(list_served().asked) == 2, 10)
        check("a window whose scenario names no list: Settings read the one served by the run, never the published one (#1816)",
              read and list_served().asked == ["/models.json", "/models.json.minisig"], list_served().asked)


def speech_offered(now: dt.datetime) -> None:
    """X. On a Mac, Apple's SpeechAnalyzer is offered among who hears, its model fetched on the click (D42)."""
    print("X. Settings: Apple's SpeechAnalyzer offered where this Mac offers it, its model fetched on the click (D42)")
    # A program in place of kitokey-speech: this Mac offers it, Apple's model not here yet.
    program, asked = WORK / "kitokey-speech", WORK / "speech-asked"
    program.write_text(f"""#!/bin/sh
echo "$@" >> '{asked}'
case "$1" in
  status) echo '{{"available":true,"installed":false,"supported":true}}' ;;
  install) sleep 1; echo '{{"installed":true}}' ;;
esac
""")
    program.chmod(0o755)
    meetings = WORK / "speech"
    meetings.mkdir()
    pick = "return [...document.querySelectorAll('#model option')].map(o => o.value + '=' + o.text).join('|')"
    window = Window(meetings, "fr_FR.UTF-8")
    window.env.update(KITOKEY_SPEECH=str(program))
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        offered = wait_for(browser, lambda b: "speechanalyzer=" in b.execute_script(pick), 10)
        check("SpeechAnalyzer is offered among who hears, its model said not on this Mac yet",
              offered and "SpeechAnalyzer d’Apple, sur ce Mac (modèle d’Apple pas encore téléchargé)" in browser.execute_script(pick),
              browser.execute_script(pick))
        check("its model is not fetched when Settings open", asked.read_text().split() == ["status", "fr-FR"], asked.read_text())
        Select(browser.find_element(By.ID, "model")).select_by_value("speechanalyzer")
        shown = wait_for(browser, lambda b: b.find_element(By.ID, "speech-fetch").is_displayed(), 5)
        check("chosen, it is not who hears yet: the download is offered, macOS fetching it from Apple",
              shown and "engine" not in window.file.read_text() and "install" not in asked.read_text()
              and "depuis Apple" in browser.find_element(By.ID, "speech-fetch").text, window.file.read_text())
        browser.find_element(By.ID, "speech-fetch").click()
        chosen = wait_for(browser, lambda b: 'engine = "speechanalyzer"' in window.file.read_text(), 10)
        check("on the click, macOS fetches it; then SpeechAnalyzer is who hears",
              chosen and "install fr-FR" in asked.read_text(), (asked.read_text(), window.file.read_text()))
    # Where no kitokey-speech answers — Linux, an older Mac — nothing is offered.
    window = Window(WORK / "speech", "fr_FR.UTF-8")
    window.env.update(KITOKEY_SPEECH=str(WORK / "nowhere"))
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "model"))
        time.sleep(1)
        check("where SpeechAnalyzer does not answer, it is not offered", "speechanalyzer" not in browser.execute_script(pick),
              browser.execute_script(pick))


def models_guided(now: dt.datetime) -> None:
    """BJ. D95, criterion 2. The summary set up in « Modèles » as one guided path: here or a service; a
    service named, its key tested at once against a stand-in made for the run — refused, said with
    its cause; taken, its models listed as people say them —; no address typed but under « Avancé »."""
    print("BJ. Settings: the summary set up in a few guided steps, a service's key tested at once (D95)")
    good, false = "sk-stand-in-good", "sk-stand-in-false"
    asked = []
    # Set, the stand-in answers the good key with no model at all (ines' V5 of #971).
    empty = []

    # The named services' stand-in (OpenRouter's routes): its key route, then its models — the false
    # key refused on both, as the services do (401).
    class Service(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            key = (self.headers.get("authorization") or "").removeprefix("Bearer ")
            asked.append([self.path, key])
            if key != good:
                status, body = 401, {"error": {"message": "Invalid credentials, HTTP 401 from the stand-in", "code": 401}}
            elif self.path.endswith("/key"):
                status, body = 200, {"data": {"label": "stand-in"}}
            elif self.path.endswith("/models"):
                status, body = 200, {"data": [] if empty else [{"id": "anthropic/claude-sonnet-4-5"}, {"id": "openai/gpt-4o-mini"}, {"id": "mistralai/mistral-7b-instruct:free"}]}
            else:
                status, body = 404, {}
            raw = json.dumps(body).encode()
            self.send_response(status)
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *_):
            pass

    servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) for handler in (Service,)]
    for server in servers:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    stand = f"http://127.0.0.1:{servers[0].server_address[1]}/api/v1"
    guided = WORK / "guided"
    guided.mkdir()
    window = Window(guided, "fr_FR.UTF-8")
    window.env.update(KITOKEY_ONLINE=stand)
    said = "return document.getElementById('minutes-key-said')?.textContent || ''"
    options = "return [...document.querySelectorAll(`#${arguments[0]} option`)].filter(o => !o.disabled).map(o => o.textContent)"
    # What a field of the common case shows: no address, nothing a machine reads (E5).
    addresses = "return [...document.querySelectorAll('#settings input[type=url]')].filter(i => i.getClientRects().length > 0).map(i => i.id)"
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-write"), 5)
        group = browser.execute_script("const g = document.getElementById('engine-cards-write'); return [g.tagName, [...g.querySelectorAll('input[type=radio]')].map(r => r.id)]")
        check("the summary, first step: on this computer or a service, one choice of two cards (D95, D223)",
              group == ["FIELDSET", ["minutes-here", "minutes-online"]], group)
        # Their tab, the lookups above read whichever is open.
        browser.execute_script("location.hash = '#/settings/listening'")
        # On this computer: Kitokey's own engine, its model not downloaded here — said on its card, its line under it, nothing to pick or save (D219).
        engine = ("const c = document.querySelector('#engine-cards-write [data-where=here]'), o = document.getElementById('minutes-offered');"
                  " return [document.getElementById('minutes-here')?.checked ?? null, c?.dataset.state ?? null, !!o && o.checkVisibility(), o?.querySelectorAll('select, input').length ?? null,"
                  " !!document.getElementById('minutes-save')]")
        here = wait_for(browser, lambda b: b.execute_script(engine) == [True, "download", True, 0, False], 5)
        check("on this computer: Kitokey's own engine alone, its model not here said on its card, its line shown, no list, nothing to save (D219, D223)",
              here, browser.execute_script(engine))
        press(browser, "minutes-online")
        named = wait_for(browser, lambda b: b.execute_script(options, "minutes-service") == ["OpenRouter", "OpenAI", "Mistral"], 5)
        check("a service: OpenRouter, OpenAI, Mistral, by name", named, browser.execute_script(options, "minutes-service"))
        check("a service, the common case: no address asked, « Avancé » folded (E5)",
              browser.execute_script(addresses) == [] and browser.find_element(By.ID, "minutes-advanced").get_attribute("aria-expanded") == "false",
              browser.execute_script(addresses))
        check("a service, before its key: no model offered", not browser.find_element(By.ID, "minutes-models").is_displayed())
        # Nothing to save before a model is listed: its « Enregistrer » not offered (#968, ines' V4).
        check("a service, before its key: its « Enregistrer » not offered, nothing to save", not browser.find_element(By.ID, "minutes-online-save").is_displayed())
        # A false key: refused at once, its cause said in a sentence, nothing of the service's own words (E4).
        choose(browser, "minutes-service", "0")
        browser.find_element(By.ID, "minutes-key").send_keys(false)
        press(browser, "minutes-key-test")
        refused = wait_for(browser, lambda b: b.execute_script(said) == TEST_CAUSES[0][1], 10)
        told = browser.execute_script(said)
        check("a false key: refused at once, said with its cause — no HTTP, no raw word of the service's (E4)",
              refused and "401" not in told and "HTTP" not in told and "Invalid" not in told and not browser.find_element(By.ID, "minutes-models").is_displayed(), told)
        check("the false key asked of OpenRouter's key route, its models not asked", ["/api/v1/key", false] in asked and ["/api/v1/models", false] not in asked, asked)
        # Drawn again with no gesture — a model come, the window crossing 840 px —: the refusal stays (ux.md).
        drawn_again = "window.__old = document.getElementById('minutes-key-said'); refresh()"
        anew = "return !window.__old.isConnected && document.getElementById('minutes-key-said') !== null"
        browser.execute_script(drawn_again)
        wait_for(browser, lambda b: b.execute_script(anew), 5)
        check("drawn again by itself: the refusal still said, until the key is tried again", browser.execute_script(said) == TEST_CAUSES[0][1], browser.execute_script(said))
        # A key taken by a service that lists no model: nothing to save, its « Enregistrer » not offered (#968, ines' V5).
        empty.append(True)
        key = browser.find_element(By.ID, "minutes-key")
        key.clear()
        key.send_keys(good)
        del asked[:]
        press(browser, "minutes-key-test")
        answered = wait_for(browser, lambda b: ["/api/v1/models", good] in asked, 10)
        time.sleep(1)
        bare = [browser.find_element(By.ID, i).is_displayed() for i in ("minutes-models", "minutes-online-save")]
        check("a key taken, no model listed by the service: no list, its « Enregistrer » not offered", answered and bare == [False, False], [answered, bare])
        empty.clear()
        # The good one: taken, the service's models listed as people say them.
        key = browser.find_element(By.ID, "minutes-key")
        key.clear()
        key.send_keys(good)
        press(browser, "minutes-key-test")
        listed = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-models").is_displayed(), 10)
        offered = browser.execute_script(options, "minutes-models")
        check("the good key: the models listed, each as people say it (E4)",
              listed and offered == ["Claude Sonnet 4.5", "GPT 4o Mini", "Mistral 7b Instruct Free"], [offered, browser.execute_script(said)])
        check("no raw identifier in the list: no « : », no « / » (E4)", offered != [] and not any(":" in o or "/" in o for o in offered), offered)
        browser.execute_script(drawn_again)
        wait_for(browser, lambda b: b.execute_script(anew), 5)
        check("drawn again by itself: the models listed with the key still offered",
              browser.find_element(By.ID, "minutes-models").is_displayed() and browser.execute_script(options, "minutes-models") == offered, browser.execute_script(options, "minutes-models"))
        # Another model chosen, then drawn anew before « Enregistrer »: it stays chosen (#948).
        choose(browser, "minutes-models", "openai/gpt-4o-mini")
        browser.execute_script("window.__old = document.getElementById('minutes-models'); refresh()")
        wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById('minutes-models')"), 5)
        check("drawn anew before « Enregistrer »: the summary's model chosen in the service's list still chosen (#948)",
              browser.execute_script("return document.getElementById('minutes-models').value") == "openai/gpt-4o-mini",
              browser.execute_script("return document.getElementById('minutes-models').value"))
        choose(browser, "minutes-models", "anthropic/claude-sonnet-4-5")
        press(browser, "minutes-online-save")
        saved = wait_for(browser, lambda b: 'minutes_model = "anthropic/claude-sonnet-4-5"' in window.file.read_text(), 5)
        text = window.file.read_text()
        check("saved: the service's address and the model chosen, never the key", saved and f'minutes_provider = "{stand}"' in text and "sk-stand-in" not in text, text)
        logged = [str(f) for f in (WORK / "state").rglob("*") if f.is_file() and "sk-stand-in" in f.read_text(errors="ignore")]
        check("the key never logged", logged == [], logged)
        # Drawn again: the service and its model said as chosen, no address shown.
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script("location.hash = '#/settings/listening'")
        again = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-online").is_selected() and b.find_element(By.ID, "minutes-service").get_attribute("value") == "0", 5)
        check("drawn again: a service chosen, OpenRouter, no address shown", again and browser.execute_script(addresses) == [], browser.execute_script(addresses))
        # The user's own address, under « Avancé » alone (E5).
        press(browser, "minutes-advanced")
        unfolded = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-address").is_displayed(), 3)
        check("« Avancé » unfolded: an address of one's own, and a model named by hand", unfolded and browser.find_element(By.ID, "minutes-model").is_displayed())
        # One « Enregistrer » at a time, as the transcription's (#860): unfolded, its own alone (#968).
        saves = "return ['minutes-online-save', 'minutes-own-save'].map(id => { const s = document.getElementById(id); return !!s && s.getClientRects().length > 0; })"
        check("« Avancé » unfolded: its own « Enregistrer » alone, the service's no longer offered (#968)",
              browser.execute_script(saves) == [False, True], browser.execute_script(saves))
        shot_themed(browser, "d95-models-service-light", "light")
        shot_themed(browser, "d95-models-service-dark", "dark")
        # A model the service does not list — a new release, an id of its own —: typed by hand under
        # « Avancé », the address left empty, saved with the service chosen above, and read again.
        check("« Avancé », its address left empty: the service chosen above shown standing in",
              browser.find_element(By.ID, "minutes-address").get_attribute("placeholder") == stand, browser.find_element(By.ID, "minutes-address").get_attribute("placeholder"))
        browser.find_element(By.ID, "minutes-model").send_keys("vendor/new-model")
        press(browser, "minutes-own-save")
        typed = wait_for(browser, lambda b: 'minutes_model = "vendor/new-model"' in window.file.read_text(), 5)
        text = window.file.read_text()
        check("a model typed by hand for the service chosen: saved with its address", typed and f'minutes_provider = "{stand}"' in text, text)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script("location.hash = '#/settings/listening'")
        reread = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-online").is_selected()
                          and b.find_element(By.ID, "minutes-service").get_attribute("value") == "0"
                          and b.execute_script(options, "minutes-models") == ["New Model"], 5)
        check("read again: that service, the model typed said as people say it", reread, browser.execute_script(options, "minutes-models"))
        check("« Avancé » folded: the service's « Enregistrer » alone (#968)", browser.execute_script(saves) == [True, False], browser.execute_script(saves))
    for server in servers:
        server.shutdown()


def transcription_guided(now: dt.datetime) -> None:
    """BG. D95, criterion 2. The transcription set up in « Modèles » as the summary is (BJ): here or a
    service; a service named, its key tested at once against a stand-in made for the run — refused,
    said with its cause; taken, its transcription models listed as people say them —; saved; no
    address typed but under « Avancé ». The stand-in is on this computer: D43's agreement, owed to a
    host elsewhere, is held by tests/transcription.rs."""
    print("BG. Settings: the transcription set up in a few guided steps, a service's key tested at once (D95)")
    # This computer's Whisper models, as K writes them in main(): BG's own, so that it reads the same
    # alone (KITOKEY_E2E_ONLY) as in the whole run; K's, when it ran, left as they are.
    models = WORK / "data" / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    for name in ("ggml-large-v3-turbo-q8_0.bin", "ggml-small.bin"):
        if not (models / name).exists():
            (models / name).write_bytes(b"x" * 1000)
    good, false = "sk-stand-in-good", "sk-stand-in-false"
    asked = []

    # OpenRouter's stand-in: its key route, then its transcription models — the false key refused (401).
    class Service(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            key = (self.headers.get("authorization") or "").removeprefix("Bearer ")
            asked.append([self.path, key])
            if self.path.endswith("/key") and key != good:
                status, body = 401, {"error": {"message": "Invalid credentials, HTTP 401 from the stand-in", "code": 401}}
            elif self.path.endswith("/key"):
                status, body = 200, {"data": {"label": "stand-in"}}
            elif self.path.endswith("/audio/transcriptions/models"):
                status, body = 200, transcribing("openai/whisper-large-v3-turbo", "openai/whisper-large-v3")
            elif self.path.endswith("/mistral/v1/models"):
                status, body = (200, {"data": [{"id": "mistral-large"}]}) if key == good else (401, {"message": "Unauthorized"})
            else:
                status, body = 404, {}
            raw = json.dumps(body).encode()
            self.send_response(status)
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    stand = f"http://127.0.0.1:{server.server_address[1]}/api/v1"
    guided = WORK / "guided-hearing"
    guided.mkdir()
    window = Window(guided, "fr_FR.UTF-8")
    mistral = stand.replace("/api/v1", "/mistral/v1")
    window.env.update(KITOKEY_HEARING=stand, KITOKEY_HEARING_MISTRAL=mistral)
    said = "return document.getElementById('transcription-key-said')?.textContent || ''"
    options = "return [...document.querySelectorAll(`#${arguments[0]} option`)].filter(o => !o.disabled).map(o => o.textContent)"
    addresses = "return [...document.querySelectorAll('#settings input[type=url]')].filter(i => i.getClientRects().length > 0).map(i => i.id)"
    try:
        with window as browser:
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-transcribe"), 5)
            group = browser.execute_script("const g = document.getElementById('engine-cards-transcribe'); return [g.tagName, [...g.querySelectorAll('input[type=radio]')].map(r => r.id)]")
            check("the transcription, first step: on this computer or a service, one choice (D95, D223)",
                  group == ["FIELDSET", ["transcription-here", "transcription-online"]], group)
            press(browser, "transcription-here")
            here = wait_for(browser, lambda b: b.find_element(By.ID, "model").is_displayed(), 5)
            local = browser.execute_script(options, "model")
            check("on this computer: the models said by name — no file, no path, no service among them",
                  here and local != [] and not any("/" in o or ".bin" in o or "ggml" in o or o in ("OpenRouter", "OpenAI") for o in local), local)
            press(browser, "transcription-online")
            named = wait_for(browser, lambda b: b.execute_script(options, "transcription-service") == ["OpenRouter", "Mistral"], 5)
            check("a service: OpenRouter or Mistral, by name (D251)", named, browser.execute_script(options, "transcription-service"))
            check("a service, the common case: no address asked, « Avancé » folded (E5)",
                  browser.execute_script(addresses) == [] and browser.find_element(By.ID, "transcription-advanced").get_attribute("aria-expanded") == "false",
                  browser.execute_script(addresses))
            check("a service, before its key: no model offered", not browser.find_element(By.ID, "transcription-models").is_displayed())
            # A false key: refused at once, its cause said in a sentence, nothing of the service's own words (E4).
            choose(browser, "transcription-service", "0")
            browser.find_element(By.ID, "transcription-key").send_keys(false)
            press(browser, "transcription-key-test")
            refused = wait_for(browser, lambda b: b.execute_script(said) == TEST_CAUSES[0][1], 10)
            told = browser.execute_script(said)
            check("a false key: refused at once, said with its cause — no HTTP, no raw word of the service's (E4)",
                  refused and "401" not in told and "HTTP" not in told and "Invalid" not in told and not browser.find_element(By.ID, "transcription-models").is_displayed(), told)
            check("the false key asked of OpenRouter's key route, its models not asked",
                  ["/api/v1/key", false] in asked and not any("models" in path for path, _ in asked), asked)
            drawn_again = "window.__old = document.getElementById('transcription-key-said'); refresh()"
            anew = "return !window.__old.isConnected && document.getElementById('transcription-key-said') !== null"
            browser.execute_script(drawn_again)
            wait_for(browser, lambda b: b.execute_script(anew), 5)
            check("drawn again by itself: the refusal still said, until the key is tried again", browser.execute_script(said) == TEST_CAUSES[0][1], browser.execute_script(said))
            # The good one: taken, the service's transcription models listed as people say them.
            key = browser.find_element(By.ID, "transcription-key")
            key.clear()
            key.send_keys(good)
            press(browser, "transcription-key-test")
            listed = wait_for(browser, lambda b: b.find_element(By.ID, "transcription-models").is_displayed(), 10)
            offered = browser.execute_script(options, "transcription-models")
            check("the good key: its transcription models listed, each as people say it (E4)",
                  listed and offered == ["Whisper Large V3 Turbo", "Whisper Large V3"], [offered, browser.execute_script(said)])
            check("no raw identifier in the list: no « : », no « / » (E4)", offered != [] and not any(":" in o or "/" in o for o in offered), offered)
            browser.execute_script(drawn_again)
            wait_for(browser, lambda b: b.execute_script(anew), 5)
            check("drawn again by itself: the models listed with the key still offered",
                  browser.find_element(By.ID, "transcription-models").is_displayed() and browser.execute_script(options, "transcription-models") == offered,
                  browser.execute_script(options, "transcription-models"))
            # Saved. The stand-in is on this computer, where nothing of a meeting leaves it: no agreement is
            # owed nor recorded (ADR-0013). D43, a host elsewhere refused until agreed to, is held where an
            # address elsewhere can be named without being asked: tests/transcription.rs,
            # a_service_is_saved_only_once_its_host_elsewhere_is_agreed_to.
            choose(browser, "transcription-models", "openai/whisper-large-v3-turbo")
            # No agreement asked where none is owed: the address is this computer's (#859).
            agreement_shown = browser.execute_script("const a = document.getElementById('transcription-agreed'); return !!a && a.getClientRects().length > 0")
            check("the service on this computer: no agreement to send the sound asked (#859)", not agreement_shown, agreement_shown)
            browser.execute_script(TOAST_WATCH)
            press(browser, "transcription-save")
            saved = wait_for(browser, lambda b: 'transcription_model = "openai/whisper-large-v3-turbo"' in window.file.read_text(), 5)
            text = window.file.read_text()
            check("saved: who hears is the service, its address, the model chosen; its host this computer's, no agreement recorded; never the key",
                  saved and 'engine = "service"' in text and f'transcription_provider = "{stand}"' in text and "transcription_agreed" not in text
                  and "sk-stand-in" not in text, text)
            host = stand.split("/")[2]
            time.sleep(1)
            told = browser.execute_script("return document.getElementById('transcription-said')?.textContent || ''")
            check("saved on this computer: nothing said in place nor by the toast, never an address and a port (#1487, #775)",
                  told == "" and toast_said(browser) == [] and host not in told, [told, toast_said(browser)])
            logged = [str(f) for f in (WORK / "state").rglob("*") if f.is_file() and "sk-stand-in" in f.read_text(errors="ignore")]
            check("the key never logged", logged == [], logged)
            # Drawn again: the service and its model said as chosen, no address shown.
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
            browser.execute_script("location.hash = '#/settings/listening'")
            again = wait_for(browser, lambda b: b.find_element(By.ID, "transcription-online").is_selected()
                             and b.find_element(By.ID, "transcription-service").get_attribute("value") == "0", 5)
            check("drawn again: a service chosen, OpenRouter, no address shown", again and browser.execute_script(addresses) == [], browser.execute_script(addresses))
            # The user's own address, under « Avancé » alone (E5).
            press(browser, "transcription-advanced")
            unfolded = wait_for(browser, lambda b: b.find_element(By.ID, "transcription-provider").is_displayed(), 3)
            check("« Avancé » unfolded: an address of one's own, and a model named by hand", unfolded and browser.find_element(By.ID, "transcription-model").is_displayed())
            # One's own address: an agreement asked for a host elsewhere, none for this computer (#859).
            own_agreement = "const a = document.getElementById('transcription-own-agreed'); return !!a && a.getClientRects().length > 0"
            own = browser.find_element(By.ID, "transcription-provider")
            own.clear()
            own.send_keys("http://localhost:8000/v1")
            here_none = wait_for(browser, lambda b: not b.execute_script(own_agreement), 3)
            own.clear()
            own.send_keys("https://hears.example/v1")
            away_asked = wait_for(browser, lambda b: b.execute_script(own_agreement), 3)
            check("one's own address: no agreement for this computer, one for a host elsewhere (#859)", here_none and away_asked, [here_none, away_asked])
            both = browser.execute_script("return ['transcription-agreed', 'transcription-own-agreed'].filter((id) => { const e = document.getElementById(id); return !!e && e.getClientRects().length > 0; })")
            check("a host elsewhere typed under « Avancé »: one agreement shown, its own (#860)", both == ["transcription-own-agreed"], both)
            own.clear()
            browser.execute_script("document.getElementById('engine-cards-transcribe').scrollIntoView({block: 'start'})")
            shot_themed(browser, "d95-transcription-service-light", "light")
            shot_themed(browser, "d95-transcription-service-dark", "dark")
            # Mistral (D251): its key tried before it is kept, then the two models it names.
            press(browser, "transcription-advanced")
            choose(browser, "transcription-service", "1")
            before = window.file.read_text()
            key = browser.find_element(By.ID, "transcription-key")
            key.send_keys(false)
            press(browser, "transcription-key-test")
            refused = wait_for(browser, lambda b: b.execute_script(said) == TEST_CAUSES[0][1], 10)
            check("Mistral, a false key: refused with its cause, no model offered, nothing saved",
                  refused and ["/mistral/v1/models", false] in asked and not browser.find_element(By.ID, "transcription-models").is_displayed()
                  and window.file.read_text() == before, [browser.execute_script(said), asked[-1:]])
            key.clear()
            key.send_keys(good)
            press(browser, "transcription-key-test")
            wait_for(browser, lambda b: b.find_element(By.ID, "transcription-models").is_displayed(), 10)
            offered = browser.execute_script(options, "transcription-models")
            check("Mistral, the good key: its two models that give times, as people say them", offered == ["Voxtral Mini Transcribe 3", "Voxtral Small Transcribe 3"], offered)
            press(browser, "transcription-save")
            saved = wait_for(browser, lambda b: f'transcription_provider = "{mistral}"' in window.file.read_text(), 5)
            check("Mistral saved: its address and its model, the key in no file of Settings",
                  saved and 'transcription_model = "voxtral-mini-transcribe-3"' in window.file.read_text() and "sk-stand-in" not in window.file.read_text(), window.file.read_text())
            # A model chosen before, no longer offered (D251): said and another proposed, nothing replaced without a press.
            old = window.file.read_text().replace(mistral, stand).replace("voxtral-mini-transcribe-3", "openai/whisper-1")
            window.file.write_text(old)
            del asked[:]
            browser.execute_script("refresh()")
            told = "return document.querySelector('#transcription-gone [role=status]')?.textContent ?? null"
            says = "Whisper 1 n’est plus proposé par OpenRouter\u00a0: Whisper Large V3 Turbo peut prendre sa place."
            wait_for(browser, lambda b: b.execute_script(told) == says, 10)
            check("the model chosen no longer offered: said, another proposed; its service's public list alone read, with no key; the file as it was",
                  browser.execute_script(told) == says and asked == [["/api/v1/audio/transcriptions/models", ""]] and window.file.read_text() == old,
                  [browser.execute_script(told), asked, window.file.read_text()])
            for theme in ("light", "dark"):
                browser.execute_script("document.getElementById('transcription-gone').scrollIntoView({block: 'center'})")
                shot_themed(browser, f"d251-gone-fr-{theme}", theme)
                found = axe_themed(browser, theme)
                check(f"{theme}: Settings with a model no longer offered, axe's WCAG 2.2 A and AA rules: no violation", found == [], found)
            choose(browser, "transcription-service", "0")  # the form still shows Mistral, the last one picked in it
            press(browser, "transcription-key-test")
            wait_for(browser, lambda b: len(b.execute_script(options, "transcription-models")) == 2, 10)
            shown = browser.execute_script("const p = document.getElementById('transcription-models'), o = p.selectedOptions[0]; return [p.value, o?.disabled, p.options.length]")
            check("the service's list read: the model saved still the one shown, not to be chosen again, never another in its place", shown == ["openai/whisper-1", True, 3], shown)
            press(browser, "transcription-gone-seen")
            taken = wait_for(browser, lambda b: 'transcription_model = "openai/whisper-large-v3-turbo"' in window.file.read_text() and not b.execute_script(told), 10)
            focus = browser.execute_script("return document.activeElement?.id")
            check("« Choisir … » pressed: the model proposed saved at its service, said no more, the focus on the service's card",
                  taken and focus == "transcription-online" and f'transcription_provider = "{stand}"' in window.file.read_text(), [browser.execute_script(told), focus, window.file.read_text()])
    finally:
        server.shutdown()
