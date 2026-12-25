"""The window's e2e: the voices' two files, downloaded only on their button (#1795)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import json
import os
import threading
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import press
from e2e.report import check
from e2e.standins import LLM_MODEL, WORK
from e2e.window import Window, playable, session, wait_for


# kitokey-voices played here: when it began and ended on which meeting, kept beside it, and one voice told on the
# transcript's call line, as voices/v1 says. Longer than the second Kitokey waits
# before each meeting, or a second one begun without waiting for the first would find it ended.
TELLER = WORK / "kitokey-voices-told"


TELLER.write_text(
    """#!/usr/bin/env python3
import json, sys, time
from pathlib import Path
folder, log = Path(sys.argv[1]), Path(sys.argv[0]).parent / "voices-runs.jsonl"
def said(what):
    with open(log, "a") as runs:
        runs.write(json.dumps({"what": what, "meeting": folder.name, "at": time.time()}) + "\\n")
said("began")
time.sleep(2.5)
lines = [json.loads(line) for line in (folder / "transcript.jsonl").read_text().splitlines()]
made = next(line["made"] for line in lines if line["type"] == "complete")
told = [{"track": "remote", "start": line["start"], "voice": "1"} for line in lines if line.get("track") == "remote"]
kept = json.loads((folder / "voices.json").read_text())
# Beside, then renamed, as the program does: never read half written.
(folder / "voices.json.part").write_text(json.dumps({"contract": "voices/v1", "hint": kept["hint"], "aligned_on": made, "engine": "e",
                                                     "model": "m", "made": made, "told": told}))
(folder / "voices.json.part").replace(folder / "voices.json")
said("ended")
"""
)


TELLER.chmod(0o755)


def voices_files_asked(now: dt.datetime) -> None:
    """EE. #1795: the voices' two files are downloaded on « Télécharger » alone, 330 ko said beside. The number of people given, or a
    transcript made again with one kept, asks nothing of the network: the number is kept, the call's lines keep « Les
    autres », the steps' card promises no voices. The offer is on the meeting's page, under the number given, never for
    one person. Pressed from the keyboard, its box becomes one progress for both files, the focus kept; each is fetched
    once, whole, and the voices step then runs with nothing more pressed on every meeting whose number is kept, one at a
    time — never during a recording, nor before a transcript being made. « Annuler » stops both files and no other model
    (D222). Behind another model, the page says it waits. Cut, the page says so and « Réessayer » takes it up. At a start,
    the files here, a meeting whose number is kept is told. Settings' voices card holds the same control (D223). Axe in French light and English dark, the layout audit (D157)."""
    print("EE. the voices' files downloaded on their button alone, then every meeting whose number is kept told (#1795)")
    bodies = {"seg.onnx": os.urandom(90_000), "emb.onnx": os.urandom(240_000)}
    others = {"model.bin": os.urandom(1_000), LLM_MODEL: os.urandom(120_000)}
    asked, serving = [], {"seconds": 0.0, "cut": False}
    # A file held after its first 30 kB until the scene lets it go: what the page says meanwhile is never a race.
    gates: dict[str, threading.Event] = {}

    class Host(http.server.BaseHTTPRequestHandler):
        """Every request counted, each file from where it is asked, 30 kB at a time; cut, it hangs up after the first."""

        def log_message(self, *_) -> None:
            pass

        def do_GET(self) -> None:
            name, taken_up = self.path.lstrip("/"), self.headers.get("Range")
            asked.append((name, taken_up))
            start = int(taken_up.removeprefix("bytes=").rstrip("-")) if taken_up else 0
            rest = (bodies | others)[name][start:]
            self.send_response(206 if taken_up else 200)
            self.send_header("Content-Length", str(len(rest)))
            self.end_headers()
            try:
                for at in range(0, len(rest), 30_000):
                    self.wfile.write(rest[at:at + 30_000])
                    self.wfile.flush()
                    if serving["cut"]:
                        self.close_connection = True
                        return
                    if at == 0 and name in gates:
                        gates[name].wait(60)
                    time.sleep(serving["seconds"])
            except OSError:
                pass  # Kitokey quit.

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Host)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    named = {name: f"http://127.0.0.1:{server.server_address[1]}/{name} {len(body)} {hashlib.sha256(body).hexdigest()}"
             for name, body in (bodies | others).items()}
    runs_kept = WORK / "voices-runs.jsonl"

    def runs() -> list[tuple[str, str, float]]:
        lines = runs_kept.read_text().splitlines() if runs_kept.is_file() else []
        return [(one["what"], one["meeting"], one["at"]) for one in map(json.loads, lines)]

    def started(name: str, hints: dict[str, int | None], language: str = "fr_FR.UTF-8", more: str = 'after = "nothing"\n') -> tuple[Window, Path, Path]:
        """A Kitokey of its own, no voices' file on its disk: each meeting a call heard, its number kept or not."""
        meetings, data = WORK / f"voices-files-{name}", WORK / f"data-voices-files-{name}"
        for at, (meeting, hint) in enumerate(hints.items()):
            folder = meetings / meeting
            session(folder, now - dt.timedelta(hours=len(hints) - at), 1, {}, form="v3")
            playable(folder)
            (folder / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":1.0,"text":"On commence."}\n'
                '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":1.5,"end":2.5,"text":"Les tests passent."}\n'
                '{"type":"complete","duration":3.0,"made":"2026-12-01T10:30:00+01:00"}\n')
            if hint is not None:
                (folder / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": hint}) + "\n")
        models = data / "kitokey" / "models"
        models.mkdir(parents=True)
        (models / "ggml-tiny-a.bin").write_bytes(b"\0" * 16)
        window = Window(meetings, language, f'reminder = false\nmodel = "{models / "ggml-tiny-a.bin"}"\n{more}')
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_SPEECH=str(WORK / "nowhere"), KITOKEY_VOICES=str(TELLER),
                          KITOKEY_MODEL_PUBLISHED=named["model.bin"], KITOKEY_LLM_PUBLISHED=named[LLM_MODEL],
                          KITOKEY_VOICES_PUBLISHED=f"{named['seg.onnx']};{named['emb.onnx']}")
        asked.clear()
        runs_kept.unlink(missing_ok=True)
        serving.update(seconds=0.0, cut=False)
        return window, meetings, models

    def hint(folder: Path) -> int | None:
        kept = folder / "voices.json"
        return json.loads(kept.read_text()).get("hint") if kept.is_file() else None

    def stopped(browser, models: Path) -> bool:
        """« Annuler » heard by Kitokey, neither file asked for any more; the first is let go only then."""
        def spared(_) -> bool:
            # Kitokey removes the file with its last name: gone, nothing is asked for.
            try:
                return not set(bodies) & set((models / "asked").read_text().split())
            except OSError:
                return True

        heard_ = wait_for(browser, spared, 5)
        gates.pop("seg.onnx").set()
        return heard_

    def whole(models: Path) -> bool:
        return all((models / name).is_file() and (models / name).read_bytes() == body for name, body in bodies.items())

    def heard(folder: Path) -> str:
        # Set aside while it is made again: absent for a moment, read as empty, never raised.
        try:
            return (folder / "transcript.jsonl").read_text()
        except OSError:
            return ""

    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map((w) => w.textContent.trim())"
    # What the question's region offers: its button or its progress, the same id, and all that the region says.
    offer = ("const r = document.getElementById('voices-asked'), b = r?.querySelector('#voices-fetch'); if (!b) return null;"
             " return {tag: b.tagName, role: b.getAttribute('role'), text: b.textContent.replace(/\\s+/g, ' ').trim(),"
             " name: b.getAttribute('aria-label'), now: b.getAttribute('aria-valuenow'), disabled: b.disabled === true,"
             " focused: document.activeElement === b, size: document.getElementById('voices-fetch-from')?.textContent.replace(/\\s+/g, ' ').trim() ?? null,"
             " cancel: document.getElementById('voices-fetch-cancel')?.getAttribute('aria-label') ?? null, x: Math.round(b.getBoundingClientRect().left),"
             " aligned: Math.abs(b.closest('.fetch')?.getBoundingClientRect().right - document.getElementById('voices-change').getBoundingClientRect().right) <= 1,"
             " said: r.querySelector('[role=status]')?.textContent.replace(/\\s+/g, ' ').trim() ?? null}")
    focused = "return document.activeElement?.id ?? null"
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.transcripts_waiting.length === 0)")

    def page(browser, meeting: str) -> bool:
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting}")
        return wait_for(browser, lambda b: len(b.execute_script(whos)) == 2, 15)

    def offered(browser, text: str) -> bool:
        return wait_for(browser, lambda b: (b.execute_script(offer) or {}).get("text") == text, 5)

    def entered(browser) -> bool:
        """Enter on the offer's button, as a keyboard does it; False when the page has none."""
        if (browser.execute_script(offer) or {}).get("tag") != "BUTTON":
            return False
        browser.execute_script("document.getElementById('voices-fetch').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        return True

    # A number given: kept, and nothing asked of the network.
    window, meetings, _ = started("answered", {"2026-12-01_10-00": None, "2026-12-01_11-00": None})
    called, single = (meetings / name for name in ("2026-12-01_10-00", "2026-12-01_11-00"))
    with window as browser:
        page(browser, called.name)
        wait_for(browser, lambda b: b.find_elements(By.ID, "voices-3"), 5)
        press(browser, "voices-3")
        kept = wait_for(browser, lambda _: hint(called) == 3, 5)
        # Time for a request to come, were it to.
        time.sleep(3)
        check("« 3 » answered, the voices' files not on this computer: the number kept, nothing asked of the network", kept and asked == [], [hint(called), asked])
        got = browser.execute_script(offer)
        check("under the number given, the page offers « Télécharger », 330 ko beside, their size said before anything is fetched",
              got is not None and got["tag"] == "BUTTON" and got["text"] == "Télécharger" and got["size"] == "330 ko" and not got["disabled"], got)
        check("the page's one status says the number, then what the download is for",
              got is not None and got["said"] == "3 personnes vous parlaient. Leurs voix se distinguent sur cet ordinateur. Téléchargez le moteur des voix une seule fois.", got)
        check("the control under the words, at the row's end as « Modifier » is", got is not None and got["aligned"], got)
        order = browser.execute_script(focused)
        ActionChains(browser).send_keys(Keys.TAB).perform()
        check("the focus on « Modifier » after the answer, the offer the next Tab stop", [order, browser.execute_script(focused)] == ["voices-change", "voices-fetch"],
              [order, browser.execute_script(focused)])
        check("not downloaded: the call's lines keep « Les autres »", browser.execute_script(whos) == ["Vous", "Les autres"], browser.execute_script(whos))
        if got is not None:
            violations = axe_violations(browser)
            check("axe: the download offered, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
            layout_audit(browser, "EE fr light, the voices' download offered")
            shot_themed(browser, "i1795-offered-fr-light", "light")
        page(browser, single.name)
        wait_for(browser, lambda b: b.find_elements(By.ID, "voices-1"), 5)
        press(browser, "voices-1")
        one = wait_for(browser, lambda b: hint(single) == 1 and b.find_elements(By.ID, "voices-change"), 5)
        time.sleep(1)
        check("« 1 » answered: one voice to tell from none, no download offered", one and got is not None and browser.execute_script(offer) is None,
              [hint(single), browser.execute_script(offer)])

    # A transcript made again, a number kept: nothing asked, no voices promised.
    window, meetings, _ = started("again", {"2026-12-01_10-00": 3})
    again = meetings / "2026-12-01_10-00"
    gate = WORK / "gate-hearing"
    try:
        (WORK / "call-hearing").touch()
        gate.touch()
        with window as browser:
            page(browser, again.name)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})",
                                   again.name, str(WORK / "data-voices-files-again" / "kitokey" / "models" / "ggml-tiny-a.bin"))
            steps = "return [...document.querySelectorAll('#making:not([hidden]) .steps [data-step]')].map((s) => [s.dataset.step, s.dataset.state])"
            making = wait_for(browser, lambda b: ["transcript", "running"] in b.execute_script(steps), 10)
            got = browser.execute_script(steps)
            check("made again, the voices' files not here: the steps' card promises no voices, to do and never next nor running (D263)",
                  making and dict(got).get("voices") == "todo", got)
            gate.unlink()
            made = wait_for(browser, lambda b: "On commence ?" in heard(again) and b.execute_script(idle), 20)
            time.sleep(3)
            check("a transcript made again, its number kept: nothing asked of the network", made and hint(again) == 3 and asked == [], [made, hint(again), asked])
    finally:
        gate.unlink(missing_ok=True)
        (WORK / "call-hearing").unlink(missing_ok=True)

    # The button pressed: both files, one progress, then each meeting whose number is kept, one at a time.
    names = ["2026-12-01_10-00", "2026-12-01_11-00", "2026-12-01_12-00"]
    window, meetings, models = started("pressed", {names[0]: 3, names[1]: 2, names[2]: None})
    serving["seconds"] = 0.4
    with window as browser:
        page(browser, names[0])
        offered(browser, "Télécharger")
        before, rest = list(asked), browser.execute_script(offer) or {}
        gates["seg.onnx"] = threading.Event()
        pressed = entered(browser)
        coming = pressed and wait_for(browser, lambda b: (b.execute_script(offer) or {}).get("role") == "progressbar", 5)
        got = browser.execute_script(offer)
        check("a number kept, the page opened asks nothing; Enter on the button: its box is the progress, never moved, named, the focus kept, « Annuler » after it",
              before == [] and coming and got is not None and got["name"] == "Téléchargement du moteur des voix" and got["focused"]
              and got["x"] == rest.get("x") and got["cancel"] == "Annuler", [before, pressed, rest, got])
        if coming:
            violations = axe_violations(browser)
            check("axe: the download on its way, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
            shot_themed(browser, "i1795-coming-fr-light", "light")
        # « Annuler », from the keyboard: both files stopped, though the first alone was on.
        cancelled = coming and wait_for(browser, lambda b: b.execute_script("const x = document.getElementById('voices-fetch-cancel'); x?.focus(); return !!x"), 5)
        if cancelled:
            ActionChains(browser).send_keys(Keys.ENTER).perform()
        back = stopped(browser, models) and cancelled and offered(browser, "Télécharger")
        # Time for the second file to be asked, were it to.
        time.sleep(2)
        got, left = browser.execute_script(offer) or {}, sorted(one.name for one in models.iterdir() if one.name.startswith(("seg", "emb")))
        check("« Annuler »: both files stopped, the second never asked, nothing kept; the same button back, focused, no failure said",
              back and [name for name, _ in asked] == ["seg.onnx"] and left == [] and got.get("tag") == "BUTTON" and got["size"] == "330 ko" and got["focused"]
              and got["said"].endswith("une seule fois."), [cancelled, asked, left, got])
        asked.clear()
        pressed = entered(browser)
        # One total for both: past the first file, the share never goes back.
        shares = []

        def seen(b) -> bool:
            now_ = (b.execute_script(offer) or {}).get("now")
            if now_ is not None:
                shares.append(int(now_))
            return whole(models)

        came = pressed and wait_for(browser, seen, 20)
        check("each file asked once, kept whole, one progress for both that never goes back",
              came and asked == [("seg.onnx", None), ("emb.onnx", None)] and len(set(shares)) > 2 and shares == sorted(shares), [asked, shares])
        ended = pressed and wait_for(browser, lambda _: [what for what, *_ in runs()].count("ended") == 2, 15)
        time.sleep(1.5)
        got = runs()
        check("the files here, nothing more pressed: the voices told for each meeting whose number is kept, and those alone, one at a time",
              ended and [what for what, *_ in got] == ["began", "ended", "began", "ended"] and sorted({meeting for _, meeting, _ in got}) == names[:2], got)
        told = pressed and wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Voix 1"], 5)
        check("the page says the voice with no reload, the offer gone, the focus on « Modifier », never the page's start",
              told and browser.execute_script(offer) is None and browser.execute_script(focused) == "voices-change",
              [browser.execute_script(whos), browser.execute_script(offer), browser.execute_script(focused)])

    # The files come while a call is recorded, then its transcript is made: the voices wait for both.
    window, meetings, models = started("recording", {names[0]: 3}, more='after = "transcript"\n')
    serving["seconds"] = 0.4
    live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
    recorded = lambda: next(iter(meetings.glob("2026-10-18*/session.json")), None)
    try:
        (WORK / "call-hearing").touch()
        gate.touch()
        with window as browser:
            page(browser, names[0])
            offered(browser, "Télécharger")
            pressed = entered(browser)
            press(browser, "record")
            recording = wait_for(browser, lambda b: recorded() is not None and live(b), 10)
            came = pressed and wait_for(browser, lambda _: whole(models), 20)
            time.sleep(2)
            check("the files come during a recording: no voices step runs beside it", recording and came and live(browser) and runs() == [],
                  [recording, came, runs()])
            press(browser, "record")
            hearing = wait_for(browser, lambda b: not live(b) and b.execute_script("return window.__TAURI__.core.invoke('makings').then(m => m.transcript !== null)"), 15)
            time.sleep(2)
            check("recorded, its transcript being made: the voices still wait", came and hearing and runs() == [], [came, hearing, runs()])
            gate.unlink()
            ended = came and wait_for(browser, lambda _: [what for what, *_ in runs()].count("ended") == 1, 20)
            check("the transcript made: the voices told, with nothing pressed", ended and {meeting for _, meeting, _ in runs()} == {names[0]}, runs())
    finally:
        gate.unlink(missing_ok=True)
        (WORK / "call-hearing").unlink(missing_ok=True)

    # Another model asked for too: spared by the voices' « Annuler », then ahead of them.
    llm = LLM_MODEL
    window, meetings, models = started("behind", {names[0]: 3})
    serving["seconds"] = 0.5
    every = "window.__TAURI__.core.invoke('first_fetch')"
    with window as browser:
        page(browser, names[0])
        offered(browser, "Télécharger")
        gates["seg.onnx"] = threading.Event()
        coming = entered(browser) and wait_for(browser, lambda b: (b.execute_script(offer) or {}).get("cancel"), 5)
        browser.execute_script(every)
        if coming:
            press(browser, "voices-fetch-cancel")
        spared = stopped(browser, models) and coming and wait_for(browser, lambda _: (models / llm).is_file(), 15) and offered(browser, "Télécharger")
        check("« Annuler » on the voices, another model in line: that one still comes, the voices' second file never asked",
              spared and [name for name, _ in asked] == ["seg.onnx", llm], [coming, asked])
        (models / llm).unlink(missing_ok=True)
        gates[llm] = threading.Event()
        browser.execute_script(every)
        waits = offered(browser, "En attente d’un autre téléchargement.")
        got = browser.execute_script(offer) or {}
        check("asked for behind another model: the page says the voices wait for it, never that they come", waits and got["role"] is None, got)
        if waits:
            shot_themed(browser, "i1795-waiting-fr-light", "light")
        gates.pop(llm).set()
        came = waits and wait_for(browser, lambda _: whole(models), 20)
        check("their turn come, both files whole with nothing more pressed", came, asked)

    # At a start, both files here and a number kept: told with nothing pressed, nothing fetched.
    window, meetings, models = started("start", {names[0]: 3, names[1]: None})
    for name, body in bodies.items():
        (models / name).write_bytes(body)
    with window as browser:
        ended = wait_for(browser, lambda _: [what for what, *_ in runs()].count("ended") == 1, 15)
        time.sleep(1.5)
        check("Kitokey started, the files here: the voices told for the meeting whose number is kept, that one alone, nothing asked of the network",
              ended and {meeting for _, meeting, _ in runs()} == {names[0]} and len(runs()) == 2 and asked == [], [runs(), asked])

    # From Settings (D223): the same control on the voices' card, no meeting needed; what failed said under the card.
    card = ("const c = document.querySelector('#engine-cards-voices .engine-card'), b = c?.querySelector('#voices-fetch'); if (!c) return null;"
            " return {state: c.dataset.state, text: b?.textContent.replace(/\\s+/g, ' ').trim() ?? null, role: b?.getAttribute('role') ?? null,"
            " size: c.querySelector('#voices-fetch-from')?.textContent.replace(/\\s+/g, ' ').trim() ?? null, focused: !!b && document.activeElement === b,"
            " said: document.getElementById('voices-fetch-said')?.textContent ?? null, lost: document.activeElement === document.body}")
    shown = lambda browser: browser.execute_script(card) or {}
    asks = lambda browser: ActionChains(browser).send_keys(Keys.ENTER).perform()
    window, meetings, models = started("settings", {names[0]: None})
    serving["cut"] = True
    with window as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        ready = wait_for(browser, lambda b: shown(b).get("text") == "Télécharger", 10)
        got = shown(browser)
        check("Settings › Moteurs, the voices' card: « Télécharger », 330 ko beside, nothing asked of the network before it is pressed",
              ready and got["size"] == "330 ko" and got["state"] == "download" and asked == [], [got, asked])
        # At 1100 px, two cards side by side at their narrowest: nothing past the card's padding, the size on one line.
        before = browser.get_window_size()
        browser.set_window_size(1100, 800)
        fits = ("return [...document.querySelectorAll('#settings .engine-card')].filter(c => c.getClientRects().length).map(c => {"
                " const s = getComputedStyle(c), r = c.getBoundingClientRect(), edge = r.right - parseFloat(s.borderRightWidth) - parseFloat(s.paddingRight);"
                " const size = c.querySelector('.fetch-size'), range = document.createRange(); if (size) range.selectNodeContents(size);"
                " return [c.dataset.job, Math.round(r.width), Math.max(...[...c.querySelectorAll('label > *, .model *')].map(e => e.getBoundingClientRect().right)) - edge,"
                " size ? new Set([...range.getClientRects()].map(b => Math.round(b.top))).size : 1]; })")
        read = lambda b: b.execute_script(fits)
        fitted = wait_for(browser, lambda b: read(b) and all(past <= 0.5 and lines == 1 for _, _, past, lines in read(b)), 5)
        check("at 1100 px, each engine card holds what it says: « Par défaut » within its edge, a size on one line", fitted, read(browser))
        shot_themed(browser, "voices-card-1100-fr-light", "light")
        browser.set_window_size(before["width"], before["height"])
        browser.execute_script("document.getElementById('voices-fetch')?.focus()")
        asks(browser)
        failed = ready and wait_for(browser, lambda b: shown(b).get("text") == "Réessayer", 10)
        got = shown(browser)
        check("cut: said under the card, that it failed and what to do, « Réessayer » in the button's place, focused",
              failed and (got["said"] or "").startswith("Le moteur des voix n’a pas été téléchargé. ") and got["focused"], got)
        if failed:
            violations = axe_violations(browser)
            check("axe: Settings, the voices' download cut, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
            shot_themed(browser, "d223-voices-cut-fr-light", "light")
        serving["cut"] = False
        gates["emb.onnx"] = threading.Event()
        asks(browser)
        coming = failed and wait_for(browser, lambda b: shown(b).get("role") == "progressbar" and any(name == "emb.onnx" for name, _ in asked), 10)
        got = shown(browser)
        check("« Réessayer »: one progress for both files, still on its way at the second, the focus kept, the failure said no more",
              coming and got["focused"] and got["said"] == "", [got, asked])
        # Cut again with nothing pressed, « Annuler » holding the focus: the card drawn anew never drops it.
        held = coming and browser.execute_script("const x = document.getElementById('voices-fetch-cancel'); x?.focus(); return !!x && document.activeElement === x")
        serving["cut"] = True
        gates.pop("emb.onnx").set()
        failed = held and wait_for(browser, lambda b: shown(b).get("text") == "Réessayer", 10)
        got = shown(browser)
        check("cut while « Annuler » holds the focus, nothing pressed: the focus on « Réessayer », which takes its place",
              failed and got["focused"], [held, got, asked])
        serving["cut"] = False
        asks(browser)
        done = failed and wait_for(browser, lambda b: whole(models) and shown(b).get("state") == "ready", 20)
        got = shown(browser)
        check("both files whole: the card « Prêt », its control gone, the focus on the page's controls still",
              done and got["text"] is None and not got["lost"], [got, asked])

    # A download quicker than the page's reading, every second and a half: the files here, none seen on its way.
    window, meetings, models = started("settings-between", {names[0]: None})
    with window as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        ready = wait_for(browser, lambda b: shown(b).get("text") == "Télécharger", 10)
        browser.execute_script("document.getElementById('voices-fetch')?.focus()")
        for name, body in bodies.items():
            (models / name).write_bytes(body)
        came = ready and wait_for(browser, lambda b: shown(b).get("state") == "ready", 10)
        got = shown(browser)
        check("the files come between two readings, no download seen: the card « Prêt », its control gone, the focus on the page's controls still",
              came and got["text"] is None and not got["lost"] and asked == [], [got, asked])

    # The network cut: said where it was asked, and taken up.
    window, meetings, models = started("cut", {names[0]: 3}, "en_US.UTF-8", 'after = "nothing"\nappearance = "dark"\n')
    serving["cut"] = True
    with window as browser:
        page(browser, names[0])
        offered(browser, "Download")
        pressed = entered(browser)
        failed = pressed and offered(browser, "Try again")
        got = browser.execute_script(offer)
        check("in English, the network cut: said on the page by its status, that it failed and what to do, and « Try again » in the button's place, focused",
              failed and got is not None and (got["said"] or "").endswith("The voices engine was not downloaded. Try again: the download resumes where it stopped.") and got["focused"], [pressed, got, asked])
        if failed:
            violations = axe_violations(browser)
            check("axe: the download cut, English dark, WCAG 2.2 A and AA, no violation", violations == [], violations)
            layout_audit(browser, "EE en dark, the voices' download cut")
            shot_themed(browser, "i1795-cut-en-dark", "dark")
        # Taken up, then cancelled: the failure is over, never said again.
        serving["cut"] = False
        gates["seg.onnx"] = threading.Event()
        coming = failed and entered(browser) and wait_for(browser, lambda b: (b.execute_script(offer) or {}).get("cancel"), 5)
        if coming:
            press(browser, "voices-fetch-cancel")
        back = stopped(browser, models) and coming and offered(browser, "Download")
        got = browser.execute_script(offer) or {}
        check("cut, « Try again », then « Cancel »: the offer as before, the failure not said again",
              back and got["said"].endswith("Download the voices engine once."), [coming, got])
        # The same from the sidebar's « Resume »: whichever button asks again, the failure is over.
        serving["cut"] = True
        failed = back and entered(browser) and offered(browser, "Try again")
        serving["cut"] = False
        gates["seg.onnx"] = threading.Event()
        if failed:
            browser.execute_script("window.__TAURI__.core.invoke('models_resume')")
        coming = failed and wait_for(browser, lambda b: (b.execute_script(offer) or {}).get("cancel"), 5)
        if coming:
            press(browser, "voices-fetch-cancel")
        back = stopped(browser, models) and coming and offered(browser, "Download")
        got = browser.execute_script(offer) or {}
        check("cut, the sidebar's « Resume », then « Cancel »: the offer as before, the failure not said again (#1811)",
              back and got["said"].endswith("Download the voices engine once."), [failed, coming, got])
        serving["cut"] = True
        failed = back and entered(browser) and offered(browser, "Try again")
        serving["cut"] = False
        asked.clear()
        taken_up = failed and entered(browser) and wait_for(browser, lambda _: whole(models), 20)
        check("« Try again »: taken up where it stopped, both files whole", taken_up and ("seg.onnx", "bytes=30000-") in asked, asked)
        ended = taken_up and wait_for(browser, lambda _: [what for what, *_ in runs()].count("ended") == 1, 15)
        check("and the voices then told", ended, runs())
    # Told on another transcript (D263): « Refaire » leads to the download, which asks for that meeting's voices alone.
    window, meetings, models = started("stale", {names[0]: 3, names[1]: 2})
    for name, number in ((names[0], 3), (names[1], 2)):
        (meetings / name / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": number, "aligned_on": "2026-11-30T10:00:00+01:00", "engine": "e",
                                                                 "model": "m", "made": "2026-11-30T10:00:00+01:00", "told": [{"track": "remote", "start": 1.5, "voice": "1"}]}) + "\n")
    with window as browser:
        aligned = lambda name: json.loads((meetings / name / "voices.json").read_text())["aligned_on"][:10]
        page(browser, names[0])
        led = wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-voices") and b.execute_script(offer), 5)
        if led:
            press(browser, "step-again-voices")
        led = led and wait_for(browser, lambda b: b.execute_script(focused) == "voices-fetch", 5)
        pressed = led and entered(browser)
        told = pressed and wait_for(browser, lambda _: ("ended", names[0]) in [(what, name) for what, name, _ in runs()], 25)
        time.sleep(3)
        got = [sorted({name for _, name, _ in runs()}), aligned(names[0]), aligned(names[1])]
        check("voices told on another transcript, « Refaire » then the download pressed: told again on that meeting, the others wait for their own press (D263)",
              told and got == [[names[0]], "2026-12-01", "2026-11-30"], [led, pressed, told, got])
    server.shutdown()
