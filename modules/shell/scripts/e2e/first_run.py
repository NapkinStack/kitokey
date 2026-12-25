"""The window's e2e: first_run (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import os
import shutil
import subprocess
import threading
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import LESS_MOTION, TOKEN_COLOUR, axe_themed, empty_led, rings_in, shot, shot_themed
from e2e.page import press
from e2e.report import check
from e2e.standins import LLM_MODEL, WORK, own_engine
from e2e.window import Window, asking_less_motion, wait_for


def first_read_said(browser, ids, expected, got) -> None:
    """#965: the assistant's buttons read empty twice in 30 attests. Measured (s965de): the card at opacity exactly 0,
    its fade's first frame, where WebKitWebDriver's `.text` is '' though the text is there. A first read other than
    expected is said, with the page's state just after and a second read a second later, so that a cause other than
    that one would show; the check itself waits for the text, bounded, and judges what is then read."""
    if got == expected:
        return
    state = ("const w = document.getElementById('welcome'), c = document.querySelector('.welcome');"
             " const r = c ? c.getBoundingClientRect() : null;"
             " return {welcome_hidden: w ? w.hidden : 'absent', card: r ? [Math.round(r.width), Math.round(r.height)] : 'absent',"
             " opacity: c ? getComputedStyle(c).opacity : null, display: c ? getComputedStyle(c).display : null,"
             " buttons: arguments[0].map((id) => { const b = document.getElementById(id); return b ? [b.isConnected, b.textContent,"
             " b.getClientRects().length] : 'absent'; })}")
    now = browser.execute_script(state, list(ids))
    time.sleep(1)
    later = [browser.find_element(By.ID, i).text for i in ids]
    print(f"  #965  first read {got}, a second later {later}; the page just after the first read: {now}")


# Under less motion asked (SC 2.3.3), « Direction 1 » (`emptyPicture`, D228), screen (1)'s and the empty pane's: nothing of
# it moves. Expected: [].
STILL_PICTURE = ("const made = emptyPicture(); document.body.append(made);"
                 " const moving = [...made.querySelectorAll('*')].filter((e) => getComputedStyle(e).animationName !== 'none')"
                 ".map((e) => e.getAttribute('class')).concat(made.getAnimations({ subtree: true }).map((a) => a.animationName));"
                 " made.remove(); return moving")


# The third screen as D218's board 7 draws it: how far its words stand from the pane's centre, across and down; what its
# block wears of a card; the pictures but the buttons' glyphs; the two actions on one row, the shortcut under them.
READY_PLACED = ("const e = document.getElementById('empty'), c = document.getElementById('none').parentElement, s = getComputedStyle(c);"
                " const p = document.getElementById('pane').getBoundingClientRect(), r = c.getBoundingClientRect();"
                " const box = (id) => document.getElementById(id).getBoundingClientRect(), b = box('empty-record'), x = box('empty-example'), k = box('empty-keys');"
                " return {off: [(r.left + r.right - p.left - p.right) / 2, (r.top + r.bottom - p.top - p.bottom) / 2].map(Math.round),"
                " card: [s.backgroundColor, s.borderTopWidth, s.boxShadow], centred: s.textAlign,"
                " pictures: [...e.querySelectorAll('svg')].filter((g) => !g.closest('button')).length,"
                " row: Math.abs(b.top - x.top) <= 1 && x.left > b.right, keys: k.height > 0 && k.top >= b.bottom}")


def first_run_ready(now: dt.datetime) -> None:
    """CU. D126, the first run's third screen (mock-up 1c): once the assistant is answered, the window's empty
    pane says « Prêt. Enregistrez votre premier appel. » and what Kitokey does in one sentence, beside the
    shortcut, « Enregistrer » and « Essayer sur un exemple », the sidebar's record button the window's one primary
    action — its sidebar there, so that nothing is a
    dead end. Each gesture does what it says: the example opens its meeting, « Enregistrer » records. Started
    again later, the empty pane says what it said before. In both languages and themes, axe clean. Placed as
    D218's board 7: centred in the pane, no card, no picture (D227)."""
    print("CU. the first run ends on « Prêt. Enregistrez votre premier appel. », record or try the example (D126)")
    pane = ("return document.getElementById('empty').hidden ? null : [document.getElementById('none').textContent,"
            " document.getElementById('none-do').textContent, document.getElementById('empty-record').textContent,"
            " document.getElementById('empty-example').textContent,"
            " [...document.querySelectorAll('#empty .button.primary')].filter((b) => b.offsetParent).length]")
    for language, texts, example_opens in (
        ("fr_FR.UTF-8", ["Prêt. Enregistrez votre premier appel.",
                         "Kitokey écoute votre micro et le son de l’appel, puis écrit le compte rendu.",
                         "Enregistrer", "Essayer sur un exemple", 1], True),
        ("en_US.UTF-8", ["Ready. Record your first call.",
                         "Kitokey listens to your microphone and the call’s sound, then writes the summary.",
                         "Record", "Try it on an example", 1], False),
    ):
        short = language[:2]
        meetings = WORK / f"ready-{short}"
        meetings.mkdir()
        window = Window(meetings, language, small=True, welcomed=False, args=())
        window.env.update(XDG_DATA_HOME=str(WORK / f"data-ready-{short}"), KITOKEY_SPEECH=str(WORK / "nowhere"))
        with window as browser:
            asked = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
            check(f"{short}: not welcomed, the first run opens on its first screen", asked)
            # Screens (1) and (2) left with nothing fetched (CV holds them).
            press(browser, "first-skip")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-sound #first-next"), 10)
            press(browser, "first-next")
            shown = wait_for(browser, lambda b: b.execute_script(pane) == texts, 10)
            check(f"{short}: answered, the first run ends on its third screen: ready, what Kitokey does, « Enregistrer », the example; one primary action in the pane (D150)",
                  shown, browser.execute_script(pane))
            empty_led(browser, f"{short}: (3) the first run's end", ready=True)
            rings = rings_in(browser, "#empty")
            check(f"{short}: (3) every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            placed = browser.execute_script(READY_PLACED)
            check(f"{short}: (3) as D218's board 7: centred in the pane, no card, no picture, the two actions on a row, the shortcut under them",
                  max(map(abs, placed["off"])) <= 2 and placed["card"] == ["rgba(0, 0, 0, 0)", "0px", "none"] and placed["centred"] == "center"
                  and placed["pictures"] == 0 and placed["row"] and placed["keys"], placed)
            # Its sentence in the text's own weight, as the board's, and on two lines in the narrowest window, none of it cut.
            wide = browser.get_window_size()
            browser.set_window_size(420, 860)
            time.sleep(0.5)
            said = browser.execute_script(
                "const p = document.getElementById('none-do'), g = document.createRange(); g.selectNodeContents(p); const r = [...g.getClientRects()];"
                " return [getComputedStyle(p).fontWeight, new Set(r.map((l) => Math.round(l.top))).size,"
                "   r.every((l) => l.left >= 0 && l.right <= document.documentElement.clientWidth)]")
            check(f"{short}: (3) its sentence in the text's weight, wrapped inside a 420 px window (D218's board 7, WCAG 1.4.10)",
                  said[0] == "400" and said[1] >= 2 and said[2], said)
            shot(browser, f"d126-ready-{short}-420")
            browser.set_window_size(wide["width"], wide["height"])
            time.sleep(0.5)
            check(f"{short}: the third screen keeps the sidebar: nothing is a dead end",
                  browser.find_element(By.ID, "sidebar").is_displayed() and browser.find_element(By.ID, "settings-link").is_displayed())
            for theme in ("light", "dark"):
                violations = axe_themed(browser, theme)
                check(f"{short}, {theme}: the third screen has no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
                shot_themed(browser, f"d126-ready-{short}-{theme}", theme)
            if example_opens:
                # From « Enregistrer », Tab reaches the example, and Enter starts it (D171, criterion 2; WCAG 2.1.1, 2.4.3).
                browser.execute_script("document.getElementById('empty-record').focus()")
                ActionChains(browser).send_keys(Keys.TAB).perform()
                next_stop = browser.execute_script("return document.activeElement?.id")
                check("(3) Tab from « Enregistrer »: the example's button is the next stop (D171, criterion 2)", next_stop == "empty-example", next_stop)
                if next_stop == "empty-example":
                    ActionChains(browser).send_keys(Keys.ENTER).perform()
                else:
                    press(browser, "empty-example")
                opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/meeting/example-fr", 10)
                check("« Essayer sur un exemple », Enter pressed on it: the example placed, its meeting's page opened (D171, criterion 2)",
                      opened and (meetings / "example-fr" / "session.json").is_file(), browser.execute_script("return location.hash"))
                # A meeting there, then gone again in the same session: the first run is over, the ordinary words come back.
                wait_for(browser, lambda b: (meetings / "example-fr" / "minutes.md").is_file(), 20)
                shutil.rmtree(meetings / "example-fr")
                browser.execute_script("location.hash = '#/'; refresh()")
                plain = wait_for(browser, lambda b: (b.execute_script(pane) or [None])[0] not in (None, texts[0]), 10)
                check("a meeting there once, then gone in the same session: the empty window says its ordinary words, no longer ready",
                      plain, browser.execute_script(pane))
                back = browser.execute_script("const c = document.getElementById('none').parentElement;"
                                              " return [c.classList.contains('card'), !!c.querySelector('svg.empty-picture')]")
                check("no longer ready: the empty pane's card and its picture (D163) again", back == [True, True], back)
            else:
                press(browser, "empty-record")
                live = wait_for(browser, lambda b: b.execute_script("return document.getElementById('record').classList.contains('live')"), 10)
                check("« Record »: a recording starts", live)
        if example_opens:
            # Asking for less motion: the third screen the same, nothing of it moving (its shots, light and dark).
            still = meetings.parent / f"ready-{short}-still"
            still.mkdir()
            window = asking_less_motion(Window(still, language, small=True, welcomed=False, args=()))
            window.env.update(XDG_DATA_HOME=str(WORK / f"data-ready-{short}-still"), KITOKEY_SPEECH=str(WORK / "nowhere"))
            with window as browser:
                wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
                press(browser, "first-skip")
                wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-sound #first-next"), 10)
                press(browser, "first-next")
                shown = wait_for(browser, lambda b: b.execute_script(pane) == texts, 10)
                check(f"{short}, less motion asked: the same third screen", shown and browser.execute_script(LESS_MOTION),
                      (browser.execute_script(pane), browser.execute_script(LESS_MOTION)))
                moving = browser.execute_script(STILL_PICTURE)
                check(f"{short}, less motion asked: « Direction 1 » still (WCAG 2.2 SC 2.3.3)", moving == [], moving)
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d126-ready-{short}-still-{theme}", theme)
        if not example_opens:
            # Started again, welcomed, still no meeting: the empty pane says what it says outside a first run.
            (meetings / "ready").mkdir()
            window = Window(meetings / "ready", language)
            window.env.update(XDG_DATA_HOME=str(WORK / f"data-ready-{short}"), KITOKEY_SPEECH=str(WORK / "nowhere"))
            with window as browser:
                drawn = wait_for(browser, lambda b: b.execute_script(pane) is not None, 10)
                said = browser.execute_script(pane)
                check(f"{short}: started again, welcomed: the empty pane is the ordinary one, « Record » not said ready",
                      drawn and said[0] != texts[0] and said[1] != texts[1] and said[2] == texts[2], said)


def first_fetch_resumed(now: dt.datetime) -> None:
    """ED. The first screen's downloads across a quit (D221): a call is recorded while they come; Kitokey quit during
    one, the next start takes them all up with nothing pressed, the one cut from where it stopped. And only what was
    asked for: one model fetched from Settings and cut so brings that one back, no other."""
    print("ED. the downloads asked for, cut by quitting, taken up at the next start, and no other (D221)")
    bodies = {"model.bin": os.urandom(1_200_000), LLM_MODEL: os.urandom(200_000),
              "seg.onnx": os.urandom(50_000), "emb.onnx": os.urandom(50_000)}
    asked, pace = [], {"seconds": 0.8, "away": False}

    class Ranged(http.server.BaseHTTPRequestHandler):
        """Each file from where it is asked, 30 kB at a time."""

        def log_message(self, *_) -> None:
            pass

        def do_GET(self) -> None:
            name, taken_up = self.path.lstrip("/"), self.headers.get("Range")
            asked.append((name, taken_up))
            if pace["away"]:
                return self.send_error(503)
            start = int(taken_up.removeprefix("bytes=").rstrip("-")) if taken_up else 0
            rest = bodies[name][start:]
            self.send_response(206 if taken_up else 200)
            self.send_header("Content-Length", str(len(rest)))
            self.end_headers()
            try:
                for at in range(0, len(rest), 30_000):
                    self.wfile.write(rest[at:at + 30_000])
                    self.wfile.flush()
                    time.sleep(pace["seconds"])
            except OSError:
                pass  # Kitokey quit.

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Ranged)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    named = {name: f"http://127.0.0.1:{server.server_address[1]}/{name} {len(body)} {hashlib.sha256(body).hexdigest()}"
             for name, body in bodies.items()}
    kept = {"model.bin": "ggml-large-v3-turbo-q8_0.bin"}

    def started(name: str, welcomed: bool, more: str = "") -> tuple[Window, Path]:
        meetings = WORK / f"resumed-{name}"
        meetings.mkdir(exist_ok=True)
        window = Window(meetings, "fr_FR.UTF-8", more, welcomed=welcomed)
        data = WORK / f"data-resumed-{name}"
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_SPEECH=str(WORK / "nowhere"),
                          KITOKEY_MODEL_PUBLISHED=named["model.bin"], KITOKEY_LLM_PUBLISHED=named[LLM_MODEL],
                          KITOKEY_VOICES_PUBLISHED=f"{named['seg.onnx']};{named['emb.onnx']}")
        return window, data / "kitokey" / "models"

    def whole(folder: Path, names) -> bool:
        return all((folder / kept.get(name, name)).is_file() and (folder / kept.get(name, name)).read_bytes() == bodies[name] for name in names)

    def cut(folder: Path) -> int:
        """The bytes the model's download left, once Kitokey has quit."""
        part = folder / f"{kept['model.bin']}.part"
        return part.stat().st_size if part.is_file() else 0

    def asked_and_past(browser, folder: Path) -> None:
        """The models asked for on the first screen, the first one coming, then the window, its sidebar shown."""
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
        press(browser, "first-next")
        wait_for(browser, lambda b: cut(folder) > 0, 10)
        press(browser, "first-next")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-sound #first-next"), 10)
        press(browser, "first-next")

    window, folder = started("still", welcomed=False)
    with window as browser:
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
        press(browser, "first-next")
        wait_for(browser, lambda b: cut(folder) > 0, 10)
        # Each change of the page from the press on: where « Continue » is, and what the chip says.
        browser.execute_script(
            "window.tops = []; new MutationObserver(() => { const next = document.querySelector('#first-sound #first-next'), chip = document.getElementById('first-engines');"
            " if (next) window.tops.push([next.getBoundingClientRect().top, chip.hidden ? null : chip.textContent]) })"
            ".observe(document.getElementById('welcome'), { subtree: true, childList: true, characterData: true, attributes: true })")
        press(browser, "first-next")
        said = wait_for(browser, lambda b: b.execute_script("return new Set(window.tops.map(([, said]) => said)).size > 1"), 10)
        tops = browser.execute_script("return window.tops")
        check("the sound screen while the models come: « Continue » stays where it was drawn once the engines' chip says how far they came (#1818)",
              said and len({top for top, _ in tops}) == 1, [tops[:1], tops[-1:]])
    asked.clear()
    live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
    window, folder = started("all", welcomed=False)
    with window as browser:
        asked_and_past(browser, folder)
        wait_for(browser, lambda b: b.find_element(By.ID, "record").is_displayed(), 10)
        press(browser, "record")
        meeting = lambda: next(iter((WORK / "resumed-all").glob("*/session.json")), None)
        recording = wait_for(browser, lambda b: meeting() and live(b), 10)
        # A press within half a second is the same press (D68).
        time.sleep(0.6)
        press(browser, "record")
        over = wait_for(browser, lambda b: not live(b) and "stopped" in meeting().read_text(), 10)
        check("a call recorded, started then stopped, while the models come (D221 1)",
              recording and over and 0 < cut(folder) < len(bodies["model.bin"]) and len(asked) == 1, (recording, over, cut(folder), asked))
    held = cut(folder)
    check("Kitokey quit during the first download: what came is kept, no other begun",
          0 < held < len(bodies["model.bin"]) and [name for name, _ in asked] == ["model.bin"], (held, asked))
    asked.clear()
    pace["seconds"] = 0
    window, folder = started("all", welcomed=True)
    with window as browser:
        came = wait_for(browser, lambda _: whole(folder, bodies), 20)
        check("the next start, nothing pressed: the one cut taken up where it stopped, then the others asked for, each once, whole (D221 2)",
              came and asked == [("model.bin", f"bytes={held}-")] + [(name, None) for name in list(bodies)[1:]], (held, asked))
    asked.clear()
    pace["seconds"] = 0.3
    window, folder = started("one", welcomed=True)
    with window as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#model-state button#model-fetch:not(:disabled)"), 10)
        press(browser, "model-fetch")
        wait_for(browser, lambda _: cut(folder) > 0, 10)
    held = cut(folder)
    asked.clear()
    pace.update(seconds=0, away=True)
    notified = WORK / "notified-resumed"
    monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                               stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
    window, folder = started("one", welcomed=True)
    with window as browser:
        away = wait_for(browser, lambda _: asked, 10)
        # Time for a notification to follow, were it to.
        time.sleep(1)
    pace["away"] = False
    asked.clear()
    window, folder = started("one", welcomed=True)
    with window as browser:
        came = wait_for(browser, lambda _: whole(folder, ["model.bin"]), 20)
        # Time for another to be asked for, were it to be.
        time.sleep(2)
        check("one model asked for from Settings and cut by quitting: that one taken up, no other asked for (D221 1)",
              came and held > 0 and asked == [("model.bin", f"bytes={held}-")], (held, asked, sorted(p.name for p in folder.iterdir())))
        ready = wait_for(browser, lambda _: "Modèle prêt" in notified.read_text(), 5)
    monitor.terminate()
    monitor.wait(timeout=10)
    check("the server away at a start: what is taken up is asked for and its failure not notified, its end at the next start is (D221)",
          away and ready and "Échec" not in notified.read_text(), (away, ready, notified.read_text()[-600:]))
    asked.clear()
    window, folder = started("rest", welcomed=False, more="voices = false\n")
    folder.mkdir(parents=True)
    (folder / kept["model.bin"]).write_bytes(bodies["model.bin"])
    with window as browser:
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#first-promise #first-next"), 10)
        size = browser.execute_script("return document.getElementById('first-next').textContent.replace(/\\s/g, ' ')")
        press(browser, "first-next")
        came = wait_for(browser, lambda _: whole(folder, [LLM_MODEL]), 10)
        time.sleep(1)
        check("a model here already and the voices' step off: neither in the size said, neither asked for (D221 1)",
              came and size == "Télécharger (200 ko)" and asked == [(LLM_MODEL, None)], (size, asked))
    asked.clear()
    pace["seconds"] = 0.3
    told = WORK / "notified-cancelled"
    monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                               stdout=open(told, "w"), stderr=subprocess.DEVNULL)
    window, folder = started("cancelled", welcomed=False)
    with window as browser:
        asked_and_past(browser, folder)
        shown = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
        # By the keyboard, as whoever has no pointer: the focus is then to be on what takes the button's place (D101).
        on = lambda b: b.execute_script("return document.activeElement?.id ?? null")
        entered = lambda name: (browser.execute_script("document.getElementById(arguments[0])?.focus()", name),
                                ActionChains(browser).send_keys(Keys.ENTER).perform())
        entered("engines-cancel")
        stopped = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-resume"), 10)
        # Time for the next one to be asked for, were it to be.
        time.sleep(2)
        left = sorted(p.name for p in folder.iterdir())
        check("the sidebar's « Annuler » while others wait their turn: the one on stops, none after it starts, nothing is kept nor asked for (D222 3)",
              shown and stopped and asked == [("model.bin", None)] and left == [], (shown, stopped, asked, left))
        focus = [on(browser)]
        entered("engines-resume")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel"), 10)
        focus.append(on(browser))
        pace["seconds"] = 0
        again = wait_for(browser, lambda b: whole(folder, bodies) and not b.find_element(By.ID, "engines-arriving").is_displayed(), 20)
        focus.append(on(browser))
        check("the sidebar's « Annuler » then « Reprendre » pressed at the keyboard, then the download ended: the focus on what takes the button's place, "
              "then on the control after the line, never on the page's start (D222 3, WCAG 2.4.3)",
              focus == ["engines-resume", "engines-cancel", "settings-link"], focus)
        check("the models cancelled while they waited their turn, taken up by « Reprendre »: each comes whole, its cancel holds no more (D222 3, #1811)",
              again, asked)
    monitor.terminate()
    monitor.wait(timeout=10)
    check("a download the person cancelled is no failure: nothing notified (D222 1)", "Échec" not in told.read_text(), told.read_text()[-600:])
    line = ("return readMakings().then(() => { const s = document.getElementById('engines-arriving'); return s.offsetParent === null ? null"
            " : [s.innerText, Number(s.querySelector('.track')?.getAttribute('aria-valuenow') ?? -1)] })")

    def lines(browser, over) -> list:
        """What the sidebar's line said, each 0.2 s, until `over` and its share gone, at most 30 s; a share missing
        before that is said -1, so that a line that leaves between two models is seen."""
        said, start = [], time.monotonic()
        while time.monotonic() < start + 30:
            one = browser.execute_script(line) or ["", -1]
            if one[1] < 0 and over():
                break
            said.append(one)
            time.sleep(0.2)
        return said

    pace["seconds"] = 0.2
    window, folder = started("counted", welcomed=False)
    window.env.update(own_engine(WORK / "data-resumed-counted", here=False))
    with window as browser:
        asked_and_past(browser, folder)
        said = lines(browser, lambda: whole(folder, bodies))
        shares = [share for _, share in said]
        check("several models one after the other: the sidebar's share is of them all, it never goes back nor leaves between two (D222 3)",
              whole(folder, bodies) and len(set(shares)) > 5 and shares == sorted(shares) and max(shares) > 80, shares)
        saved = window.file.read_text() if window.file.exists() else ""
        check("the first run gone through, nothing chosen: no model named in settings.toml, so that « Recommandé » follows this computer (D226, D224)",
              "minutes_provider" not in saved and "minutes_model" not in saved, saved)
        # Each deleted at the keyboard: the focus stays in its row, on the download it offers again (D222 2, WCAG 2.4.3).
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_elements(By.ID, "transcription-here"), 10)
        press(browser, "transcription-here")
        press(browser, "offered-toggle")
        needs = "Les comptes rendus écrits sur cet ordinateur en ont besoin."
        waits = "attendront son téléchargement"

        def deleted(name: str, control: str, said: str, case: str) -> None:
            wait_for(browser, lambda b: b.execute_script("return document.getElementById(arguments[0])?.getClientRects().length > 0", f"delete-{name}"), 10)
            entered(f"delete-{name}")
            wait_for(browser, lambda b: b.execute_script("return document.activeElement?.dataset.role === 'cancel'"), 5)
            dialog = browser.execute_script("return document.activeElement?.closest('dialog')?.querySelector('p')?.textContent ?? ''")
            ActionChains(browser).send_keys(Keys.TAB).send_keys(Keys.ENTER).perform()
            gone = wait_for(browser, lambda _: not (folder / name).exists(), 5)
            wait_for(browser, lambda b: on(b) == control, 5)
            # Time for the page to be read and drawn again under the focus.
            time.sleep(2)
            check(f"{name} deleted at the keyboard, {case}: what follows said, the focus then on {control}, and it stays there (D222 2, WCAG 2.4.3)",
                  gone and on(browser) == control and said in dialog, (dialog, gone, on(browser)))

        # The minutes' model, on its card in « Changer de modèle » (D224): the focus stays in the dialog, on that model.
        press(browser, "minutes-change")
        deleted(LLM_MODEL, f"model-suggested-{LLM_MODEL}", needs, "in the models' dialog")
        press(browser, "model-choice-cancel")
        deleted(kept["model.bin"], f"fetch-{kept['model.bin']}", waits, "nothing else coming")
        # Another model coming, the row's download waits: the focus on the row itself, never on another's deletion.
        (folder / kept["model.bin"]).write_bytes(bodies["model.bin"])
        pace["seconds"] = 2
        browser.execute_script("refresh()")
        browser.execute_script("window.__TAURI__.core.invoke('llm_fetch', {file: arguments[0]})", LLM_MODEL)
        busy = wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => makings.model_fetching !== null)"), 10)
        deleted(kept["model.bin"], f"row-{kept['model.bin']}", waits, "another model coming")
        # The row is no stop of Tab, so RINGS does not reach it: its ring read here, the outside family's (D162).
        ring = browser.execute_script(TOKEN_COLOUR + "const e = document.activeElement, s = getComputedStyle(e);"
                                      " return [e.id, s.outlineStyle, s.outlineWidth, s.outlineOffset, s.outlineColor === token('--color-accent'), s.outlineColor]")
        check("the row that holds the focus ringed as the other controls, 2 px of the accent, 2 px out (D222 2, D162, WCAG 1.4.11)",
              ring[:5] == [f"row-{kept['model.bin']}", "solid", "2px", "2px", True], ring)
        check("the other model still coming then", busy and browser.execute_script("return readMakings().then(() => makings.model_fetching !== null)"))
    pace["seconds"] = 0.5
    window, folder = started("one-less", welcomed=False)
    with window as browser:
        asked_and_past(browser, folder)
        wait_for(browser, lambda b: b.execute_script(line), 10)
        browser.execute_script("window.__TAURI__.core.invoke('model_cancel', {all: false})")
        following = wait_for(browser, lambda b: b.execute_script(
            "return readMakings().then(() => makings.model_fetching?.file)") == LLM_MODEL, 10)
        first = browser.execute_script(line)
        shares = [share for _, share in lines(browser, lambda: whole(folder, list(bodies)[1:]))]
        # The others come, the one cancelled is offered again: « Reprendre » (D222 1).
        resume = wait_for(browser, lambda b: b.find_elements(By.ID, "engines-resume"), 5)
        check("one download cancelled while others wait: it leaves the sidebar's total, its share never counted as come, then « Reprendre » (D222 3)",
              following and first and first[1] < 50 and shares == sorted(shares) and max(shares) > 80 and resume, (first, shares, bool(resume)))
    asked.clear()
    pace["seconds"] = 0.3
    two = ["model.bin", LLM_MODEL]
    window, folder = started("both-back", welcomed=False, more="voices = false\n")
    with window as browser:
        asked_and_past(browser, folder)
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
        press(browser, "engines-cancel")
        stopped = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-resume"), 10)
        asked.clear()
        pace["seconds"] = 0
        press(browser, "engines-resume")
        came = wait_for(browser, lambda _: whole(folder, two), 10)
        # Time for another to be asked for, were it to be.
        time.sleep(1)
        check("two models stopped by the sidebar's « Annuler », then « Reprendre »: both come whole, in the order they were asked for, "
              "and none the person never asked for (#1811)",
              stopped and came and asked == [(name, None) for name in two], (bool(stopped), came, asked, sorted(p.name for p in folder.iterdir())))
    # Two asked for, one of them no default, and the other defaults never: what « Reprendre » takes up is what was
    # stopped, not what is missing.
    bodies["small.bin"], kept["small.bin"] = os.urandom(200_000), "ggml-small-q8_0.bin"
    chosen = ["small.bin", "model.bin"]
    pace["seconds"] = 0.5
    window, folder = started("chosen", welcomed=True)
    window.env["KITOKEY_MODEL_PUBLISHED"] += (f";http://127.0.0.1:{server.server_address[1]}/small.bin {len(bodies['small.bin'])}"
                                              f" {hashlib.sha256(bodies['small.bin']).hexdigest()}")
    with window as browser:
        over = []
        for name in chosen:
            browser.execute_script("window.__TAURI__.core.invoke('model_offered_fetch', {file: arguments[0]})", kept[name])
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
            press(browser, "engines-cancel")
            over.append(wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => makings.model_fetching === null)"), 10))
        resume = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-resume"), 10)
        begun = [name for name, _ in asked[-2:]]
        asked.clear()
        pace["seconds"] = 0
        press(browser, "engines-resume")
        came = wait_for(browser, lambda _: whole(folder, chosen), 10)
        # Time for another to be asked for, were it to be.
        time.sleep(1)
        check("two models asked for one by one and stopped, one of them no default: « Reprendre » takes up those two, "
              "and no default model never asked for (#1811)",
              all(over) and begun == chosen and resume and came and asked == [(name, None) for name in chosen],
              (over, begun, bool(resume), came, asked, sorted(p.name for p in folder.iterdir())))
    # Another chosen for the step whose model was cancelled: that one is wanted no more (#1828).
    window, folder = started("replaced", welcomed=True)
    window.env["KITOKEY_MODEL_PUBLISHED"] += (f";http://127.0.0.1:{server.server_address[1]}/small.bin {len(bodies['small.bin'])}"
                                              f" {hashlib.sha256(bodies['small.bin']).hexdigest()}")
    with window as browser:
        for step, command, wanted, choice, chosen_as in (
                ("transcription", "model_offered_fetch", kept["model.bin"], "settings_saved", {"change": {"model": str(folder / kept["small.bin"])}}),
                ("minutes", "llm_fetch", LLM_MODEL, "minutes_saved", {"provider": "http://127.0.0.1:9/v1", "model": "mistral", "key": None})):
            pace["seconds"] = 0.5
            browser.execute_script("window.__TAURI__.core.invoke(arguments[0], {file: arguments[1]})", command, wanted)
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
            press(browser, "engines-cancel")
            resume = bool(wait_for(browser, lambda b: b.find_elements(By.ID, "engines-resume"), 10))
            pace["seconds"] = 0
            if step == "transcription":
                browser.execute_script("window.__TAURI__.core.invoke('model_offered_fetch', {file: arguments[0]})", kept["small.bin"])
                wait_for(browser, lambda _: whole(folder, ["small.bin"]), 10)
                wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => makings.model_fetching === null)"), 10)
            before = browser.execute_script("return readMakings().then(() => makings.short_bytes > 0)")
            saved = browser.execute_async_script(
                "const done = arguments[2]; window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(() => done('saved'), (why) => done(JSON.stringify(why)))",
                choice, chosen_as)
            gone = wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => document.getElementById('engines-arriving').hidden)"), 10)
            check(f"the {step}'s model cancelled, then another chosen for it: « Reprendre » until then, and its line goes with the choice (#1828)",
                  resume and before and saved == "saved" and gone, (resume, before, saved, gone))
        # Neither of the two chosen, both stopped: a setting that is neither step's leaves them offered.
        wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => makings.model_fetching === null)"), 10)
        pace["seconds"] = 0.5
        aside = ["model.bin", LLM_MODEL]
        for command, name in (("model_offered_fetch", kept["model.bin"]), ("llm_fetch", LLM_MODEL)):
            browser.execute_script("window.__TAURI__.core.invoke(arguments[0], {file: arguments[1]})", command, name)
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
            press(browser, "engines-cancel")
            wait_for(browser, lambda b: b.find_elements(By.ID, "engines-resume"), 10)
        saved = browser.execute_async_script(
            "const done = arguments[0]; window.__TAURI__.core.invoke('settings_saved', { change: { reminder: true } }).then(() => done('saved'), (why) => done(JSON.stringify(why)))")
        stays = browser.execute_script("return readMakings().then(() => !!document.getElementById('engines-resume'))")
        pace["seconds"] = 0
        if stays:
            press(browser, "engines-resume")
        came = wait_for(browser, lambda _: whole(folder, aside), 10)
        check("two models stopped, neither the one chosen, then another setting saved: « Reprendre » stays, and brings both (#1828)",
              saved == "saved" and stays and came, (saved, stays, came))
    # A service was chosen before: back on this computer, the model it needs is the one stopped, still offered.
    window, folder = started("back-here", welcomed=True)
    with window as browser:
        for step, command, wanted, service, agreed, job in (
                ("transcription", "model_offered_fetch", kept["model.bin"], "transcription_saved", {"agreed": True}, "transcribe"),
                ("minutes", "llm_fetch", LLM_MODEL, "minutes_saved", {}, "write")):
            save = ("const done = arguments[2]; window.__TAURI__.core.invoke(arguments[0], arguments[1])"
                    ".then(() => done('saved'), (why) => done(JSON.stringify(why)))")
            away = browser.execute_async_script(save, service, {"provider": "http://127.0.0.1:9/v1", "model": "mistral", "key": None, **agreed})
            pace["seconds"] = 0.5
            browser.execute_script("window.__TAURI__.core.invoke(arguments[0], {file: arguments[1]})", command, wanted)
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
            press(browser, "engines-cancel")
            resume = bool(wait_for(browser, lambda b: b.find_elements(By.ID, "engines-resume"), 10))
            back = browser.execute_async_script(save, "settings_saved", {"change": {"here": job}})
            stays = browser.execute_script("return readMakings().then(() => !!document.getElementById('engines-resume'))")
            pace["seconds"] = 0
            if stays:
                press(browser, "engines-resume")
            came = wait_for(browser, lambda _: (folder / wanted).is_file(), 10)
            wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => makings.model_fetching === null)"), 10)
            check(f"the {step} by a service, its model here cancelled, then this computer chosen: « Reprendre » stays, and brings that model (#1828)",
                  away == back == "saved" and resume and stays and came, (away, resume, back, stays, came))
    pace["seconds"] = 0.1
    window, folder = started("another", welcomed=True)
    with window as browser:
        browser.execute_script("window.__TAURI__.core.invoke('llm_fetch', {file: arguments[0]})", LLM_MODEL)
        coming = wait_for(browser, lambda b: b.execute_script(line), 10)
        came = wait_for(browser, lambda _: whole(folder, [LLM_MODEL]), 20)
        # Time for its fetch to be over for the shell too.
        time.sleep(1)
        after = browser.execute_script(line)
        needed = browser.execute_script("return window.__TAURI__.core.invoke('makings').then(m => m.model_needed)")
        check("the minutes' model alone asked for and come, the transcription's never asked for: the sidebar's line goes, nothing said stopped (D222 3)",
              coming and came and needed and after is None, (coming, came, needed, after))
    # One fetch at a time: the transcription's model, asked for while the minutes' comes, waits for its end, then starts by itself.
    asked.clear()
    pace["seconds"] = 1
    window, folder = started("in-line", welcomed=True, more="voices = false\n")
    with window as browser:
        browser.execute_script("window.__TAURI__.core.invoke('llm_fetch', {file: arguments[0]})", LLM_MODEL)
        wait_for(browser, lambda _: asked, 10)
        browser.execute_script("window.__TAURI__.core.invoke('first_fetch')")
        # Time for it to be asked for, were it not to wait.
        time.sleep(1)
        waiting = [name for name, _ in asked]
        pace["seconds"] = 0
        came = wait_for(browser, lambda _: whole(folder, two), 10)
        check("the transcription's model asked for while the minutes' comes: nothing of it asked until that one ends, then it comes whole, each once (D221)",
              waiting == [LLM_MODEL] and came and asked == [(LLM_MODEL, None), ("model.bin", None)], (waiting, came, asked))
    # The transcription's model here already: whichever file stops, the sidebar says so and takes it up (#1828).
    minutes, voices = LLM_MODEL, ["seg.onnx", "emb.onnx"]
    for case, also, all_of_them in (("the minutes' model and the voices' files stopped by the sidebar's « Annuler »", voices, True),
                                    ("the minutes' model alone cancelled by its own « Annuler »", [], False)):
        others = [minutes, *also]
        pace["seconds"] = 0.3
        window, folder = started(f"others-{len(others)}", welcomed=True)
        folder.mkdir(parents=True)
        (folder / kept["model.bin"]).write_bytes(bodies["model.bin"])
        with window as browser:
            browser.execute_script("window.__TAURI__.core.invoke('llm_fetch', {file: arguments[0]})", minutes)
            coming = wait_for(browser, lambda b: b.execute_script("return readMakings().then(() => makings.model_fetching !== null)"), 10)
            if also:
                browser.execute_script("window.__TAURI__.core.invoke('voices_fetch')")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#engines-cancel:not(:disabled)"), 10)
            if all_of_them:
                press(browser, "engines-cancel")
            else:
                browser.execute_script("window.__TAURI__.core.invoke('model_cancel', {all: false})")
            resume = wait_for(browser, lambda b: b.find_elements(By.ID, "engines-resume"), 10)
            said = browser.execute_script(line)
            none = not any((folder / name).exists() for name in others)
            asked.clear()
            pace["seconds"] = 0
            if resume:
                press(browser, "engines-resume")
            came = wait_for(browser, lambda _: whole(folder, others), 10)
            gone = wait_for(browser, lambda b: b.execute_script(line) is None, 10)
            check(f"the transcription's model here, {case}: the sidebar says it stopped and offers « Reprendre », which brings them whole, "
                  "then its line goes (#1828)",
                  coming and resume and none and said and "Téléchargement arrêté" in said[0] and came and gone
                  and asked == [(name, None) for name in others], (coming, bool(resume), none, said, came, gone, asked))
    server.shutdown()
