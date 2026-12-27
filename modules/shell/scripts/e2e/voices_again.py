"""The window's e2e: a meeting's voices told again from its page, and why they cannot be (D254)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import threading
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import REDO_DIALOG, choose, press, redo_closed, redo_warned, show_tab, typed
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, playable, session, wait_for

HOST = "voices.example"
MADE = "2026-12-04T10:30:00+01:00"
# kitokey-voices played here: the call's lines told in turn as many voices as the number kept; each run is kept beside it, and
# one told by a service sends it the meeting's name with its key, where STANDIN says it is.
TELLER, RUNS = WORK / "kitokey-voices-again", WORK / "voices-again-runs.jsonl"
TELLER.write_text(
    f"""#!/usr/bin/env python3
import json, os, sys, urllib.request
from datetime import datetime
from pathlib import Path
if sys.argv[1] == "--test":
    sys.exit(0)
folder, online = Path(sys.argv[1]), "--provider" in sys.argv
kept = json.loads((folder / "voices.json").read_text())
with open(Path(sys.argv[0]).parent / "{RUNS.name}", "a") as runs:
    runs.write(json.dumps([folder.name, kept["hint"], online]) + "\\n")
if online and "STANDIN" in os.environ:
    urllib.request.urlopen(urllib.request.Request(os.environ["STANDIN"] + "/" + folder.name, data=b"",
        headers={{"authorization": os.environ.get("KITOKEY_PROVIDER_KEY", "none")}})).read()
lines = [json.loads(line) for line in (folder / "transcript.jsonl").read_text().splitlines()]
starts = [line["start"] for line in lines if line.get("track") == "remote"]
told = [{{"track": "remote", "start": start, "voice": str(at % kept["hint"] + 1)}} for at, start in enumerate(starts)]
(folder / "voices.json").write_text(json.dumps({{"contract": "voices/v1", "hint": kept["hint"], "aligned_on": "{MADE}",
    "engine": "{HOST}" if online else "sherpa-onnx", "model": "m", "made": datetime.now().astimezone().isoformat(), "told": told}}))
"""
)
TELLER.chmod(0o755)


def voices_told_again(now: dt.datetime) -> None:
    """EN. D254, D247's boards 1 to 4: « Refaire les voix » on the transcript's card, by keyboard: the number kept is
    chosen and changeable, the engine shown as everywhere else; pressed, the voices alone are made again — the
    transcript the same byte for byte, the name a person gave a line kept —, the focus back on the button. « 5+ » takes
    the exact number, one out of 5 to 20 refused in place. When the voices cannot be told — nobody else speaks, a
    transcript of an older version, the step off in Settings —, the same button says which in one sentence, and the
    button that settles it when one can. A service chosen in Settings is the card chosen; « Sur cet ordinateur » is
    for this meeting alone. No number given yet, the button does nothing; « 1 » says there is nothing to tell apart; with
    no service, the online card leads to Settings; a service added there is for this meeting alone, as D250's are: its warning
    read first, declined it leaves nothing, accepted the dialog is back with it chosen, Settings' own choice as it was and
    the next meeting told here; a confidential meeting has it locked. Refused, the dialog says why and can be pressed again. Axe in French light and English dark, the layout audit (D157)."""
    print("EN. the voices told again from the meeting's page, or the one reason why not (D254)")
    meetings, data = WORK / "voices-again", WORK / "data-voices-again"
    told, old, alone, fresh, following = (f"2026-12-04_{hour}-00" for hour in range(10, 15))
    for at, (name, tracks, dated) in enumerate(((told, ("local", "remote", "remote", "remote"), True), (old, ("local", "remote"), False),
                                                (alone, ("local", "local"), True), (fresh, ("local", "remote", "remote"), True),
                                                (following, ("local", "remote", "remote"), True))):
        folder = meetings / name
        session(folder, now - dt.timedelta(hours=5 - at), 1, {}, form="v3")
        playable(folder)
        segments = [{"type": "segment", "speaker": "others" if track == "remote" else "me", "track": track, "voice": None,
                     "start": 1.0 * index, "end": index + 0.8, "text": f"Phrase {index + 1}."} for index, track in enumerate(tracks)]
        if name == told:
            segments[1].update(voice="#1", given=MADE)
            (folder / "speakers.json").write_text(json.dumps({"voices": {"remote/#1": "Maya"}}))
            (folder / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 3, "aligned_on": MADE, "engine": "sherpa-onnx", "model": "m",
                "made": MADE, "told": [{"track": "remote", "start": 1.0 + index, "voice": str(index + 1)} for index in range(3)]}))
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            + "".join(json.dumps(one) + "\n" for one in segments)
            + json.dumps({"type": "complete", "duration": 4.0, **({"made": MADE} if dated else {})}) + "\n")
    models = data / "kitokey" / "models"
    models.mkdir(parents=True)
    for file in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
        (models / file).write_bytes(b"\0" * 16)
    transcript = (meetings / told / "transcript.jsonl").read_bytes()
    names = (meetings / told / "speakers.json").read_bytes()

    runs = lambda: [tuple(json.loads(line)) for line in RUNS.read_text().splitlines()] if RUNS.is_file() else []
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map((w) => w.textContent.trim())"
    focused = "return document.activeElement?.id ?? null"
    dialog = ("const d = document.querySelector('dialog[open]'); if (!d) return null; const of = (s) => [...d.querySelectorAll(s)];"
              " return {title: document.getElementById(d.getAttribute('aria-labelledby'))?.textContent ?? null,"
              " says: document.getElementById(d.getAttribute('aria-describedby') ?? '')?.textContent.trim() ?? null,"
              " number: d.querySelector('input[name=redo-voices-number]:checked')?.value ?? null,"
              " place: d.querySelector('input[name=redo-voices-engine-where]:checked')?.value ?? null,"
              " note: document.getElementById('redo-voices-note')?.textContent ?? null,"
              " wrong: document.getElementById('redo-voices-wrong')?.textContent ?? null,"
              " does: of('.actions button').map((b) => b.textContent.trim())}")

    def keys(browser, *pressed: str) -> None:
        for key in pressed:
            ActionChains(browser).send_keys(key).perform()

    def page(browser, meeting: str) -> None:
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting}")
        wait_for(browser, lambda b: b.execute_script("const p = document.getElementById('meeting');"
                 " return p?.dataset.name === arguments[0] && p.querySelectorAll('.transcript .lines .who').length > 0", meeting), 15)
        show_tab(browser, "transcript")

    def opened(browser) -> dict:
        # By keyboard, from the button itself.
        browser.execute_script("document.getElementById('voices-redo')?.focus()")
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script(dialog) is not None, 5)
        return browser.execute_script(dialog) or {}

    def tabbed(browser, to: str) -> bool:
        for _ in range(12):
            if browser.execute_script(focused) == to:
                return True
            keys(browser, Keys.TAB)
        return False

    def seen(browser, what: str, name: str, theme: str) -> None:
        violations = axe_violations(browser)
        check(f"axe: {what}, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, f"EN {what}")
        shot_themed(browser, name, theme)

    received: list[tuple[str, str]] = []

    class Service(http.server.BaseHTTPRequestHandler):
        """The service: the meetings the stand-in sends it, and the key it came with."""
        def do_POST(self):
            received.append((self.path.strip("/"), self.headers["authorization"]))
            self.send_response(200)
            self.send_header("content-length", "0")
            self.end_headers()

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    RUNS.unlink(missing_ok=True)
    window = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n')
    # Settings' form asks its list of models at once: of nobody, nothing answers there.
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(TELLER), KITOKEY_TELLING="http://127.0.0.1:9/v1",
                      STANDIN=f"http://127.0.0.1:{server.server_port}")
    with window as browser:
        page(browser, told)
        before = browser.execute_script(whos)
        named = browser.execute_script("return document.getElementById('voices-redo')?.getAttribute('aria-label') ?? null")
        got = opened(browser)
        check("« Refaire les voix » on the transcript's card, opened with Enter: the number kept chosen and focused, this computer's"
              " engine, what changes and what does not (D247's board 1)",
              named == "Refaire les voix" and before == ["Vous", "Maya", "Voix 2", "Voix 3"] and got.get("title") == "Refaire les voix"
              and got["number"] == "3" and got["place"] == "here" and browser.execute_script(focused) == "redo-voices-3"
              and got["note"] == "La transcription ne change pas. Les lignes que vous avez nommées gardent leur nom."
              and got["does"] == ["Annuler", "Refaire les voix"], [named, before, got, browser.execute_script(focused)])
        seen(browser, "the voices to redo, French light", "d254-redo-voices-fr-light", "light")
        keys(browser, Keys.ARROW_LEFT)
        reached = tabbed(browser, "redo-voices-do")
        check("the arrows change the number and start nothing; Tab reaches « Refaire les voix »", reached and runs() == []
              and (browser.execute_script(dialog) or {}).get("number") == "2", [browser.execute_script(focused), runs(), browser.execute_script(dialog)])
        keys(browser, Keys.ENTER)
        again = wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Maya", "Voix 2", "Voix 1"], 15)
        check("pressed, the voices alone are made again with that number, once, on this computer; the name given a line is kept",
              again and runs() == [(told, 2, False)], [browser.execute_script(whos), runs()])
        check("the transcript is the same byte for byte, and so are the names",
              (meetings / told / "transcript.jsonl").read_bytes() == transcript and (meetings / told / "speakers.json").read_bytes() == names,
              [(meetings / told / "transcript.jsonl").read_text(), (meetings / told / "speakers.json").read_text()])
        check("the dialog gone, the focus is back on its button", redo_closed(browser) and browser.execute_script(focused) == "voices-redo",
              browser.execute_script(focused))

        opened(browser)
        press(browser, "redo-voices-5")
        exact = browser.execute_script("const f = document.getElementById('redo-voices-exact'); f.value = '4'; return getComputedStyle(f).visibility")
        press(browser, "redo-voices-do")
        got = [exact, browser.execute_script(dialog), browser.execute_script(focused), runs()]
        check("« 5+ » shows the exact number's field; 4 is refused in place, the field focused, nothing started", exact == "visible"
              and got[1] is not None and got[1]["wrong"] == "Saisissez un nombre de 5 à 20." and got[2] == "redo-voices-exact" and len(got[3]) == 1, got)
        browser.execute_script("document.getElementById('redo-voices-exact').value = '7'")
        press(browser, "redo-voices-do")
        check("7 is taken", wait_for(browser, lambda b: runs()[1:] == [(told, 7, False)], 10), runs())

        page(browser, old)
        got = opened(browser)
        check("a transcript with no date of its making: said, with the button that makes it again (board 3)",
              got.get("title") == "Refaire les voix" and got["does"] == ["Annuler", "Refaire la transcription"]
              and got["says"] == "Cette transcription vient d’une ancienne version de Kitokey. Refaites-la d’abord, les voix suivront.", got)
        seen(browser, "an old transcript, French light", "d254-old-fr-light", "light")
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"), 10)
        got = browser.execute_script(dialog)
        check("its button, focused, opens « Refaire la transcription »", got is not None and got["title"] == "Refaire la transcription", got)
        keys(browser, Keys.ESCAPE)
        check("closed, the focus is on the page's button it began from", redo_closed(browser) and browser.execute_script(focused) == "voices-redo",
              browser.execute_script(focused))

        page(browser, alone)
        got = opened(browser)
        check("nobody but the person speaks: said, with nothing to press but « Fermer » (board 4)",
              got.get("says") == "Personne d’autre que vous ne parle dans cette réunion." and got["does"] == ["Fermer"], got)
        seen(browser, "nobody else, French light", "d254-alone-fr-light", "light")
        keys(browser, Keys.ESCAPE)
        check("the reasons shown started nothing", redo_closed(browser) and len(runs()) == 2, runs())

        page(browser, fresh)
        got, inert = opened(browser), "return document.getElementById('redo-voices-do')?.getAttribute('aria-disabled') ?? null"
        first = [browser.execute_script(focused), browser.execute_script(inert)]
        press(browser, "redo-voices-do")
        check("no number given yet: none chosen, the first focused; the button is inert, pressed it starts nothing", got.get("number", "") is None
              and first == ["redo-voices-1", "true"] and browser.execute_script(dialog) is not None and len(runs()) == 2
              and not (meetings / fresh / "voices.json").exists(), [got, first, runs()])
        cards = browser.execute_script(REDO_DIALOG) or {}
        check("no service in Settings: this computer alone can be chosen, the other card offers to add one",
              cards.get("free") == ["here"] and cards["checked"] == "here" and cards["buttons"]["online"] == "Ajouter un service…", cards)
        seen(browser, "no number given yet, French light", "d254-no-number-fr-light", "light")
        press(browser, "redo-voices-1")
        got = [browser.execute_script(dialog), browser.execute_script(inert)]
        check("« 1 » chosen: there is nothing to tell apart, said; the button can be pressed",
              (got[0] or {}).get("note") == "Avec une seule personne, il n’y a pas de voix à distinguer." and got[1] is None, got)
        press(browser, "redo-voices-2")
        # Refused by the shell: its folder gone while the dialog is open, then back.
        away = meetings.with_name("voices-again-away")
        (meetings / fresh).rename(away)
        press(browser, "redo-voices-do")
        said = wait_for(browser, lambda b: (b.execute_script(dialog) or {}).get("wrong"), 5)
        got = [browser.execute_script(dialog), browser.execute_script(focused),
               browser.execute_script("return [...document.querySelectorAll('dialog[open] .actions button')].map((b) => b.disabled)")]
        away.rename(meetings / fresh)
        check("refused: why is said in the dialog, both buttons given back, the focus on the one pressed", said and got[0]["wrong"]
              == "Pas refait\u00a0: cette réunion n’est plus dans le dossier des réunions. Revenez à la liste."
              and got[1:] == ["redo-voices-do", [False, False]] and len(runs()) == 2, [got, runs()])
        press(browser, "redo-voices-do")
        check("pressed again, the meeting back: told with the number chosen",
              wait_for(browser, lambda b: runs()[2:] == [(fresh, 2, False)], 10) and redo_closed(browser), runs())
        page(browser, fresh)
        opened(browser)
        press(browser, "redo-voices-add")
        there = wait_for(browser, lambda b: b.execute_script("return location.hash === '#/settings/listening'"
                         " && document.getElementById('voices-online')?.checked === true"), 10)
        check("« Ajouter un service… » opens Settings on the voices' service", there and redo_closed(browser), browser.execute_script("return location.hash"))
        there = wait_for(browser, lambda b: b.execute_script(focused) == "voices-service", 5)
        check("the focus is on its form's first field", there, browser.execute_script(focused))
        # Its service, for this meeting alone (D250): the warning declined, then accepted.
        key, choice = "sk-one-voices", lambda: window.file.read_text().partition("[[meeting_services]]")[0].rstrip()
        before = window.file.read_text().rstrip()
        got = browser.execute_script("const f = document.getElementById('voices-service');"
                                     " return document.getElementById(f?.getAttribute('aria-describedby') ?? '')?.textContent ?? null")
        check("the form says whom the service is for: this meeting alone",
              got == "Ce service sert à cette réunion seulement. Les autres suivent les Réglages.", got)
        choose(browser, "voices-service", "own")
        typed(browser, "voices-provider", f"https://{HOST}/v1")
        typed(browser, "voices-model", "m-diarize")
        typed(browser, "voices-key", key)
        press(browser, "voices-check")
        asked = redo_warned(browser, accept=False)
        check("before it is kept, its warning: the address, the sound that leaves, what Kitokey cannot promise, « Annuler » focused",
              asked and asked["title"] == f"Envoyer le son de l’appel à {HOST}\u202f?" and "les voix des autres participants" in asked["says"][0]
              and "ne peut rien promettre" in asked["says"][-1] and asked["focus"] == "Annuler", asked)
        check("declined: nothing sent, nothing kept, the form still there", received == [] and window.file.read_text().rstrip() == before
              and browser.execute_script("return location.hash") == "#/settings/listening", [received, window.file.read_text()])
        press(browser, "voices-check")
        redo_warned(browser, accept=True)
        back = wait_for(browser, lambda b: b.execute_script(dialog) is not None, 10)
        got = [browser.execute_script("return location.hash"), browser.execute_script(dialog) or {}, runs()[3:], received]
        check("accepted: back to the meeting, « Refaire les voix » open again, the service chosen over this computer that told"
              " them before, nothing sent", back and got[0] == f"#/meeting/{fresh}" and got[1].get("title") == "Refaire les voix"
              and got[1]["place"] == "online" and got[1]["number"] == "2" and got[2] == [] and got[3] == [], got)
        marked = (browser.execute_script(REDO_DIALOG) or {}).get("marked")
        check("Settings' own choice is the same, « Par défaut » still on this computer", choice() == before and marked == ["here"], [window.file.read_text(), marked])
        seen(browser, "a service kept for the meeting, French light", "d254-kept-fr-light", "light")
        press(browser, "redo-voices-do")
        sent = wait_for(browser, lambda b: runs()[3:] == [(fresh, 2, True)], 10)
        again = redo_warned(browser, accept=False) if browser.find_elements(By.ID, "ask-title") else None
        check("pressed: the service receives this meeting, once, with its key, not asked a second time; Settings' own choice as it was",
              sent and again is None and redo_closed(browser) and received == [(fresh, key)] and choice() == before, [runs(), received, again])
        check("the key is in no file of Settings nor of the meeting", key not in window.file.read_text()
              and not any(key in path.read_text(errors="replace") for path in (meetings / fresh).iterdir() if path.is_file()), window.file.read_text())
        page(browser, following)
        got = opened(browser)
        press(browser, "redo-voices-2")
        press(browser, "redo-voices-do")
        here = wait_for(browser, lambda b: runs()[4:] == [(following, 2, False)], 10)
        check("the next meeting, nothing chosen for it before: this computer chosen, its voices told here, the service received nothing of it",
              got.get("place") == "here" and here and redo_closed(browser) and len(received) == 1, [got, runs(), received])
        opened(browser)
        browser.execute_script("document.getElementById('redo-voices-engine-online')?.click()")
        press(browser, "redo-voices-do")
        asked = redo_warned(browser, accept=False)
        check("the service chosen for it: its own warning; declined, the dialog stays, nothing sent nor kept",
              asked and asked["buttons"][1] == "Accepter et refaire" and browser.execute_script(dialog) is not None
              and len(received) == 1 and following not in window.file.read_text(), [asked, received, window.file.read_text()])
        press(browser, "redo-voices-do")
        redo_warned(browser, accept=True)
        sent = wait_for(browser, lambda b: received[1:] == [(following, key)], 10)
        check("accepted: told by the service, Settings' own choice as it was", sent and redo_closed(browser) and choice() == before, [received, window.file.read_text()])
        (meetings / fresh / "confidential").write_bytes(b"")
        page(browser, fresh)
        opened(browser)
        cards = browser.execute_script(REDO_DIALOG) or {}
        refused = browser.execute_async_script(
            "const done = arguments[2]; window.__TAURI__.core.invoke('voices_given', {name: arguments[0], hint: 2, here: false, kept: arguments[1], agreed: true})"
            ".then(() => done('told'), () => done('refused'))", fresh, f"https://{HOST}/v1")
        check("said confidential: no service can be chosen, and one asked for all the same is refused, nothing sent",
              cards.get("free") == ["here"] and refused == "refused" and len(received) == 2, [cards, refused, received])
        keys(browser, Keys.ESCAPE)
        redo_closed(browser)
        browser.execute_script("location.hash = '#/settings/listening'")
        listed = wait_for(browser, lambda b: b.find_elements(By.ID, "voices-kept-forget-0"), 10)
        if listed:
            press(browser, "voices-kept-forget-0")
            redo_warned(browser, accept=True)
        gone = wait_for(browser, lambda b: window.file.read_text().rstrip() == before, 5)
        check("Settings list it under the voices, and forget it once asked", listed and gone, window.file.read_text())
    server.shutdown()

    # In English and dark, a service chosen in Settings, two kept beside it for a meeting; then the step off.
    RUNS.unlink(missing_ok=True)
    its, last = (f"https://{name}.example/v1" for name in ("its-own", "kept-last"))
    kept = ", ".join(f'{{step = "voices", address = "{address}", model = "{model}", meetings = ["{following}"]}}'
                     for address, model in ((its, "m-its-own"), (last, "m-kept-last")))
    window = Window(meetings, "en_US.UTF-8", 'after = "nothing"\nreminder = false\nappearance = "dark"\n'
                    f'voices_provider = "https://{HOST}/v1"\nvoices_model = "m-diarize"\nvoices_agreed = "{HOST}"\n'
                    f"meeting_services = [{kept}]\n")
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(TELLER))
    with window as browser:
        settings_before = window.file.read_text()
        page(browser, told)
        got = opened(browser)
        check("a service chosen in Settings: its card is the one chosen", got.get("place") == "online" and got["title"] == "Tell the voices apart again", got)
        named = "return modelSaid(arguments[0])"
        got = [(browser.execute_script(REDO_DIALOG) or {}).get("models"), browser.execute_script(named, "m-diarize")]
        check("two services kept for another meeting beside it: the card names Settings' own", (got[0] or {}).get("online") == got[1], got)
        seen(browser, "the voices to redo, English dark", "d254-redo-voices-en-dark", "dark")
        press(browser, "redo-voices-engine-here")
        press(browser, "redo-voices-do")
        here = wait_for(browser, lambda b: runs() == [(told, 7, False)], 10)
        check("« On this computer » chosen: told here, nothing sent, Settings unchanged", here and window.file.read_text() == settings_before, runs())
        redo_closed(browser)
        got = opened(browser)
        press(browser, "redo-voices-engine-online")
        press(browser, "redo-voices-do")
        sent = wait_for(browser, lambda b: runs()[1:] == [(told, 7, True)], 10)
        check("opened again, this meeting's own choice is shown; the service chosen, it is asked once", got.get("place") == "here" and sent, [got, runs()])
        (meetings / fresh / "confidential").write_bytes(b"")
        page(browser, fresh)
        opened(browser)
        cards = browser.execute_script(REDO_DIALOG) or {}
        check("a confidential meeting: the service's card is locked and says why, this computer's is chosen", cards.get("free") == ["here"]
              and cards["checked"] == "here" and cards["says"]["online"] == "Confidential meeting: it stays on this computer.", cards)
        seen(browser, "a confidential meeting, English dark", "d254-confidential-en-dark", "dark")
        press(browser, "redo-voices-do")
        check("pressed, it is told here", wait_for(browser, lambda b: runs()[2:] == [(fresh, 2, False)], 10) and redo_closed(browser), runs())
        # Told by one kept for it, another kept since and Settings having theirs.
        page(browser, following)
        asked = browser.execute_async_script(
            "const done = arguments[2]; window.__TAURI__.core.invoke('voices_given', {name: arguments[0], hint: 2, here: false, kept: arguments[1], agreed: false})"
            ".then(() => done('told'), (why) => done(JSON.stringify(why)))", following, its)
        sent = wait_for(browser, lambda b: runs()[3:] == [(following, 2, True)], 10)
        page(browser, following)
        place = opened(browser).get("place")
        got = [(browser.execute_script(REDO_DIALOG) or {}).get("models"), browser.execute_script(named, "m-its-own")]
        check("a meeting told by a service kept for it, opened again: the card names that one, neither the last kept nor Settings'",
              asked == "told" and sent and place == "online" and (got[0] or {}).get("online") == got[1], [asked, runs(), place, got])
        keys(browser, Keys.ESCAPE)
        redo_closed(browser)
        # Asked straight of the shell for a meeting that never accepted its warning.
        written, ran = window.file.read_text(), runs()
        refused = browser.execute_async_script(
            "const done = arguments[2]; window.__TAURI__.core.invoke('voices_given', {name: arguments[0], hint: 2, here: false, kept: arguments[1], agreed: false})"
            ".then(() => done('told'), () => done('refused'))", told, its)
        check("a kept service whose warning this meeting never accepted is refused: nothing sent, nothing written for it in Settings",
              refused == "refused" and window.file.read_text() == written and told not in written and runs() == ran, [refused, window.file.read_text(), runs()])
        browser.execute_script("window.__TAURI__.core.invoke('settings_saved', {change: {voices: false}})")
        wait_for(browser, lambda b: "voices = false" in window.file.read_text(), 5)
        page(browser, told)
        got = opened(browser)
        check("the step off in Settings: said, with the button that opens them (board 2)",
              got.get("says") == "Kitokey isn’t telling voices apart: this is off in Settings." and got["does"] == ["Cancel", "Open Settings"], got)
        seen(browser, "the step off, English dark", "d254-off-en-dark", "dark")
        keys(browser, Keys.ENTER)
        there = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/settings/listening" and b.find_elements(By.ID, "voices-told"), 10)
        check("its button, focused, opens Settings where the choice is", there and redo_closed(browser), browser.execute_script("return location.hash"))
