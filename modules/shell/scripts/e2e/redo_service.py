"""The window's e2e: a service chosen for one meeting alone, from its « Refaire… » (D250)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import threading
from pathlib import Path
from selenium.webdriver.common.by import By
from e2e.look import axe_themed, shot_themed
from e2e.page import PAGE_SETTLED, REDO_DIALOG, TOAST_WATCH, press, redo_choose, redo_closed, redo_open, redo_warned, toast_said, typed
from e2e.report import check
from e2e.standins import WORK, own_engine
from e2e.window import Window, session, wait_for


def redo_one_meeting_online(now: dt.datetime) -> None:
    """EK. D250, criteria 1 to 3. Settings keep every step on this computer: a service elsewhere, set up from one
    meeting's « Refaire… », is warned of before it is kept — declined, it is not, nor its key, and nothing was received —,
    then makes that meeting alone, Settings as they were and the next meeting made here; that one may choose it too, its
    own warning accepted; a confidential one never. The service stood in counts what it receives. Criterion 4: Settings list
    it, and forget it with its key once asked."""
    print("EK. Refaire: a service for one meeting alone, warned of before anything leaves (D250)")
    counted = {"write": 0, "hear": 0}

    class Counting(http.server.BaseHTTPRequestHandler):
        """The service: what the two programs, stood in, send it."""
        def answer(self):
            counted[self.path.strip("/")] = counted.get(self.path.strip("/"), 0) + 1
            self.send_response(200)
            self.send_header("content-length", "0")
            self.end_headers()
        do_GET = do_POST = answer

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Counting)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    model = WORK / "one-online-settings.bin"
    model.write_bytes(b"\0" * 16)
    meetings = WORK / "one-online"
    first, following, secret, declined = (meetings / f"2026-10-18_{hour}-00" for hour in (12, 13, 14, 15))
    for meeting in (first, following, secret, declined):
        session(meeting, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
        (meeting / "minutes.md").write_text("---\ncontract: minutes/v1\nmodel: m\ncontext: null\n---\n\n## A\n\n## B\n\n## C\n")
    (secret / "confidential").write_bytes(b"")
    # As the agreement's page leaves a meeting that declined it: the service named, nothing agreed.
    (declined / "models.json").write_text('{"minutes": {"provider": "https://writes.example/v1", "model": "gpt-4.1-mini"}}')
    window = Window(meetings, "fr_FR.UTF-8", f'after = "nothing"\nreminder = false\nmodel = "{model}"\n', env=own_engine(WORK / "data-one-online"))
    window.env.update(STANDIN=f"http://127.0.0.1:{server.server_port}")
    own = lambda meeting: json.loads((meeting / "models.json").read_text()) if (meeting / "models.json").is_file() else None
    choice = lambda: window.file.read_text().partition("[[meeting_services]]")[0].rstrip()
    said = lambda path: path.read_text() if path.is_file() else ""
    key_given = lambda: said(WORK / "summary-key")

    def shown(browser, meeting: Path, step: str) -> dict:
        """A step's « Refaire… » opened on a meeting's page: what its dialog shows."""
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == meeting.name, 10)
        return redo_open(browser, step) or {}

    def cancelled(browser) -> None:
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)

    def made(browser, args: str, by: str) -> bool:
        """« Refaire » pressed already: the step's program called with `by`, the page at rest again."""
        called = wait_for(browser, lambda b: by in said(WORK / args), 15)
        return bool(redo_closed(browser) and called and wait_for(browser, lambda b: b.execute_async_script(PAGE_SETTLED), 15))

    def form(browser, step: str, address: str, named: str) -> bool:
        """« Ajouter un service… » pressed, an address of one's own typed under « Avancé », and its model."""
        if not browser.find_elements(By.ID, "redo-add-service"):
            check(f"Refaire's dialog ({step}) offers « Ajouter un service… »", False, browser.execute_script(REDO_DIALOG))
            return False
        press(browser, "redo-add-service")
        wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == f"{step}-service", 10)
        press(browser, f"{step}-advanced")
        fields = ("minutes-address", "minutes-model") if step == "minutes" else ("transcription-provider", "transcription-model")
        return all(typed(browser, field, text) for field, text in zip(fields, (address, named)))

    back = lambda browser, meeting: bool(wait_for(
        browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{meeting.name}" and b.execute_script(REDO_DIALOG), 10))
    try:
        with window as browser:
            before = choice()
            # The minutes: the warning declined, then accepted with no key typed.
            shown(browser, first, "minutes")
            if not form(browser, "minutes", "https://writes.example/v1", "gpt-4.1-mini") or not typed(browser, "minutes-key", "sk-declined"):
                return
            press(browser, "minutes-own-save")
            # Drawn whole, not as it fades in.
            wait_for(browser, lambda b: b.execute_script("const d = document.getElementById('ask-title')?.closest('dialog[open]'); return !!d && !d.getAnimations().length"), 5)
            for theme in ("light", "dark"):
                shot_themed(browser, f"d250-warning-fr-{theme}", theme)
            asked = redo_warned(browser, accept=False)
            check("before a service elsewhere is kept, its warning: the address, what leaves, what Kitokey cannot promise, « Annuler » focused",
                  asked and asked["title"] == "Envoyer cette réunion à writes.example\u202f?" and asked["says"][0] == "Le texte et le contexte partent."
                  and "ne peut rien promettre" in asked["says"][1] and asked["buttons"] == ["Annuler", "Accepter et enregistrer"] and asked["focus"] == "Annuler", asked)
            check("declined: nothing kept, nothing received, Settings stay",
                  window.file.read_text().rstrip() == before and counted == {"write": 0, "hear": 0}
                  and browser.execute_script("return location.hash") == "#/settings/listening", [window.file.read_text(), counted])
            browser.execute_script("const k = document.getElementById('minutes-key'); k.value = ''; k.dispatchEvent(new Event('input'))")
            press(browser, "minutes-own-save")
            redo_warned(browser, accept=True)
            came = back(browser, first)
            got = browser.execute_script(REDO_DIALOG) or {}
            check("accepted: back at the meeting, the service checked, « Par défaut » still on this computer, what leaves said",
                  came and got.get("checked") == "online" and got["marked"] == ["here"] and got["says"]["online"] == "Le texte et le contexte partent.", got)
            check("kept, and nothing sent before « Refaire »: Settings' own choice as it was, the meeting's not written",
                  choice() == before and "writes.example" in window.file.read_text() and own(first) is None and counted["write"] == 0, [window.file.read_text(), counted])
            press(browser, "redo-dialog-do")
            again = redo_warned(browser, accept=False) if browser.find_elements(By.ID, "ask-title") else None
            done = made(browser, "summary-args", "--provider https://writes.example/v1 --model gpt-4.1-mini")
            check("« Refaire »: that meeting made by the service, once, not asked a second time",
                  done and again is None and counted["write"] == 1 and (own(first) or {}).get("minutes", {}).get("provider") == "https://writes.example/v1", [again, counted, own(first)])
            check("the key typed before the warning was declined was not kept", key_given() == "none", key_given())
            # The next meeting: made here, then by the service once its own warning is accepted.
            got = shown(browser, following, "minutes")
            check("the next meeting: this computer checked and « Par défaut »", got.get("checked") == "here" and got.get("marked") == ["here"], got)
            press(browser, "redo-dialog-do")
            done = made(browser, "summary-args", "--provider http://127.0.0.1")
            check("made on this computer: the service received nothing of it", done and counted["write"] == 1 and own(following) is None, [counted, said(WORK / "summary-args")])
            shown(browser, following, "minutes")
            redo_choose(browser, "online")
            press(browser, "redo-dialog-do")
            asked = redo_warned(browser, accept=False)
            check("the service chosen for the next meeting: its own warning; declined, the dialog stays, nothing kept nor received",
                  asked and asked["buttons"][1] == "Accepter et refaire" and browser.execute_script(REDO_DIALOG) is not None
                  and own(following) is None and counted["write"] == 1, [asked, own(following), counted])
            press(browser, "redo-dialog-do")
            redo_warned(browser, accept=True)
            done = made(browser, "summary-args", "--provider https://writes.example/v1")
            check("accepted: made by the service, Settings' own choice as it was", done and counted["write"] == 2 and choice() == before, [counted, window.file.read_text()])
            # No longer kept, as if forgotten: set up again, its key typed this time.
            window.file.write_text(before + "\n")
            shown(browser, first, "minutes")
            if not form(browser, "minutes", "https://writes.example/v1", "gpt-4.1-mini") or not typed(browser, "minutes-key", "sk-one-meeting"):
                return
            press(browser, "minutes-own-save")
            redo_warned(browser, accept=True)
            back(browser, first)
            press(browser, "redo-dialog-do")
            wait_for(browser, lambda b: key_given() == "sk-one-meeting", 15)
            made(browser, "summary-args", "--provider https://writes.example/v1")
            check("its key kept for its host, given to the program, and in no file of Settings nor of the meeting",
                  key_given() == "sk-one-meeting" and "sk-one-meeting" not in window.file.read_text()
                  and not any("sk-one-meeting" in path.read_text(errors="replace") for path in first.iterdir() if path.is_file()), key_given())
            # The transcription, as the minutes: the sound leaves.
            shown(browser, first, "transcription")
            if not form(browser, "transcription", "https://hears.example/v1", "whisper-1"):
                return
            press(browser, "transcription-own-save")
            asked = redo_warned(browser, accept=False)
            check("the transcription's warning: the sound leaves; declined, nothing kept nor received",
                  asked and asked["says"][0] == "Le son et le contexte de la réunion partent." and "hears.example" not in window.file.read_text() and counted["hear"] == 0, [asked, counted])
            press(browser, "transcription-own-save")
            redo_warned(browser, accept=True)
            back(browser, first)
            press(browser, "redo-dialog-do")
            done = made(browser, "hearing-args", "--provider https://hears.example/v1")
            check("accepted: that meeting heard by the service, Settings' own choice as it was", done and counted["hear"] == 1 and choice() == before, [counted, window.file.read_text()])
            got = shown(browser, following, "transcription")
            check("the next meeting's transcription: this computer checked and « Par défaut »", got.get("checked") == "here" and got.get("marked") == ["here"], got)
            cancelled(browser)
            # A meeting that declined that service, kept since for another: named in its models.json is no agreement.
            sent = counted["write"]
            invoked = "const done = arguments[1]; window.__TAURI__.core.invoke('minutes_redo', arguments[0]).then(() => done('asked'), (why) => done(String(why)))"
            shown(browser, declined, "minutes")
            cancelled(browser)
            browser.execute_async_script(invoked, {"name": declined.name, "provider": None, "model": None, "format": None})
            done = made(browser, "summary-args", "--provider http://127.0.0.1")
            check("a meeting that declined the service kept for another: made again whatever the page asks, on this computer, nothing sent",
                  done and counted["write"] == sent, [counted, said(WORK / "summary-args")])
            got = shown(browser, declined, "minutes")
            redo_choose(browser, "online")
            press(browser, "redo-dialog-do")
            asked = redo_warned(browser, accept=False)
            check("the service checked for it: its warning again; declined, nothing sent",
                  got.get("checked") == "here" and asked and asked["buttons"][1] == "Accepter et refaire" and counted["write"] == sent, [got, asked, counted])
            if browser.execute_script(REDO_DIALOG) is not None:
                press(browser, "redo-dialog-do")
                redo_warned(browser, accept=True)
            done = made(browser, "summary-args", "--provider https://writes.example/v1")
            check("accepted for it: made by the service, once", done and counted["write"] == sent + 1, counted)
            # Confidential: no service offered, kept nor chosen, whatever is asked.
            got = shown(browser, secret, "minutes")
            check("a confidential meeting: this computer alone, no service to choose nor to add",
                  got.get("free") == ["here"] and got["buttons"]["online"] is None and "Réunion confidentielle" in got["says"]["online"], got)
            cancelled(browser)
            kept = window.file.read_text()
            asks = ("const done = arguments[2]; window.__TAURI__.core.invoke(arguments[0], arguments[1]).then(() => done('kept'), () => done('refused'))")
            refused = [
                browser.execute_async_script(asks, "meeting_service_kept", {"name": secret.name, "step": "minutes", "provider": "https://other.example/v1", "model": "m", "key": None, "agreed": True}),
                browser.execute_async_script(asks, "meeting_models_chosen", {"name": secret.name, "chosen": {"minutes": {"provider": "https://writes.example/v1", "model": "m"}}, "agreed": True}),
                # And for any other, a service whose warning was not accepted.
                browser.execute_async_script(asks, "meeting_service_kept", {"name": first.name, "step": "minutes", "provider": "https://other.example/v1", "model": "m", "key": None, "agreed": False}),
                browser.execute_async_script(asks, "meeting_models_chosen", {"name": following.name, "chosen": {"transcription": {"engine": "service", "provider": "https://hears.example/v1", "model": "m"}}}),
            ]
            check("asked all the same: refused by the shell, nothing written",
                  refused == ["refused"] * 4 and window.file.read_text() == kept and own(secret) is None and "transcription" not in (own(following) or {}), [refused, own(secret), own(following)])
            # Forgotten in Settings: each step's own list, asked first; a failure said, the service still listed; then gone.
            lines = lambda b: b.execute_script(
                "return Object.fromEntries(['transcription', 'voices', 'minutes'].map((step) => [step,"
                " [...document.querySelectorAll(`[aria-labelledby=${step}-kept-title] li`)].map((one) => [one.querySelector('.name').textContent, one.querySelector('button').ariaLabel])]))")
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: lines(b)["minutes"], 10)
            check("Settings, Moteurs: under each step's cards, the service kept for its meetings and « Supprimer », named",
                  lines(browser) == {"transcription": [["hears.example", "Supprimer hears.example"]], "voices": [], "minutes": [["writes.example", "Supprimer writes.example"]]}, lines(browser))
            for theme in ("light", "dark"):
                browser.execute_script("document.querySelector('.services-kept:has(#minutes-kept-title)').scrollIntoView({ block: 'center' })")
                shot_themed(browser, f"d250-kept-fr-{theme}", theme)
                found = axe_themed(browser, theme)
                check(f"{theme}: Settings with the services kept, axe's WCAG 2.2 A and AA rules: no violation", found == [], found)
            size = browser.get_window_size()
            browser.set_window_size(420, 800)
            beside = ("const row = document.querySelector('[aria-labelledby=minutes-kept-title] li'), [mark, said] = [row.children[0], row.children[1]].map((e) => e.getBoundingClientRect());"
                      " return innerWidth < 500 && mark.right <= said.left && mark.bottom > said.top && mark.top < said.bottom")
            wait_for(browser, lambda b: b.execute_script(beside), 5)
            check("420 px wide: the service's mark beside its name, never alone above it", browser.execute_script(beside), browser.execute_script("return innerWidth"))
            browser.set_window_size(size["width"], size["height"])
            press(browser, "minutes-kept-forget-0")
            asked = redo_warned(browser, accept=False)
            check("« Supprimer »: asked first, its key said erased for good, « Annuler » focused; cancelled, nothing changes",
                  asked and asked["title"] == "Supprimer writes.example\u202f?" and asked["says"][0].startswith("Sa clé sera effacée de cet ordinateur")
                  and asked["buttons"] == ["Annuler", "Supprimer"] and asked["focus"] == "Annuler" and window.file.read_text() == kept, asked)
            press(browser, "minutes-kept-forget-0")
            window.file.write_text("meeting_services = [\n")
            redo_warned(browser, accept=True)
            why = lambda b: b.execute_script("return document.getElementById('minutes-kept-said')?.textContent ?? ''")
            wait_for(browser, why, 10)
            check("the settings not read as it is pressed: said under the list, the service still there",
                  why(browser).startswith("writes.example n’a pas été supprimé") and len(lines(browser)["minutes"]) == 1, [why(browser), lines(browser)])
            window.file.write_text(kept)
            # Drawn again from the file put back.
            browser.execute_script("location.hash = '#/settings/general'")
            wait_for(browser, lambda b: not lines(b)["minutes"], 10)
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('minutes-kept-forget-0')?.disabled") is False, 10)
            browser.execute_script(TOAST_WATCH)
            press(browser, "minutes-kept-forget-0")
            redo_warned(browser, accept=True)
            toasts = lambda b: [said for said, _ in toast_said(b)]
            wait_for(browser, lambda b: any("supprimé" in one for one in toasts(b)), 10)
            focus = browser.execute_script("const at = document.activeElement; return [at.type, at.closest('section')?.querySelector('h2')?.id]")
            check("confirmed: gone from the list and the file, the other step's kept, Settings' own choice as it was, the focus on the step's card",
                  not lines(browser)["minutes"] and len(lines(browser)["transcription"]) == 1 and "writes.example" not in window.file.read_text()
                  and "hears.example" in window.file.read_text() and choice() == before and focus == ["radio", "minutes-title"], [lines(browser), window.file.read_text(), focus])
            check("said once, by the toast: its key is erased", any("writes.example supprimé, sa clé est effacée." in one for one in toasts(browser)), toasts(browser))
            shown(browser, first, "minutes")
            if not form(browser, "minutes", "https://writes.example/v1", "gpt-4.1-mini"):
                return
            press(browser, "minutes-own-save")
            redo_warned(browser, accept=True)
            back(browser, first)
            press(browser, "redo-dialog-do")
            wait_for(browser, lambda b: key_given() == "none", 15)
            check("its key gone from the keyring: set up again with none typed, the program is given none", key_given() == "none", key_given())
            # Another service for the same meeting: added from the card that shows the first, which stays kept.
            for step, asked_of, first_one, args in (("minutes", "https://second.example/v1", "https://writes.example/v1", "summary-args"),
                                                    ("transcription", "https://other-ear.example/v1", "https://hears.example/v1", "hearing-args")):
                redo_closed(browser)
                got, chosen = shown(browser, first, step), own(first)
                if not form(browser, step, asked_of, "second-model"):
                    return
                press(browser, f"{step}-own-save")
                redo_warned(browser, accept=True)
                came = back(browser, first)
                after = browser.execute_script(REDO_DIALOG) or {}
                check(f"« Ajouter un service… » beside « Changer de modèle » ({step}): the second one checked, both kept",
                      got["buttons"]["online"] == "Changer de modèle" and came and after["checked"] == "online" and after["models"]["online"] == "Second Model"
                      and all(f'"{one}"' in window.file.read_text() for one in (asked_of, first_one)), [got, after, window.file.read_text()])
                press(browser, "redo-dialog-do")
                check(f"« Refaire »: made by the second one ({step})", made(browser, args, f"--provider {asked_of} --model second-model"), said(WORK / args))
                # The first one the meeting's choice again: « Refaire… » shows it, not the last one added.
                (first / "models.json").write_text(json.dumps(chosen))
                after = shown(browser, first, step)
                check(f"two services kept, the meeting's choice the first ({step}): the one its card shows",
                      after.get("checked") == "online" and after["models"]["online"] == got["models"]["online"] != "Second Model", [got, after])
                cancelled(browser)
            # Settings with two services kept for one step: both listed, each forgotten alone.
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: len(lines(b)["minutes"]) == 2, 10)
            both = lines(browser)
            check("Settings with two services kept for one step: both listed, each with its « Supprimer », named",
                  both == {"transcription": [[one, f"Supprimer {one}"] for one in ("hears.example", "other-ear.example")], "voices": [],
                           "minutes": [[one, f"Supprimer {one}"] for one in ("writes.example", "second.example")]}, both)
            for theme in ("light", "dark"):
                browser.execute_script("document.querySelector('.services-kept:has(#minutes-kept-title)').scrollIntoView({ block: 'center' })")
                shot_themed(browser, f"d250-kept-two-fr-{theme}", theme)
                found = axe_themed(browser, theme)
                check(f"{theme}: Settings with two services kept for one step, axe's WCAG 2.2 A and AA rules: no violation", found == [], found)
            press(browser, "minutes-kept-forget-1")
            redo_warned(browser, accept=True)
            wait_for(browser, lambda b: len(lines(b)["minutes"]) == 1, 10)
            check("the second one forgotten: the first still listed and kept, the other step's two too",
                  [one for one, _ in lines(browser)["minutes"]] == ["writes.example"] and len(lines(browser)["transcription"]) == 2
                  and "second.example" not in window.file.read_text() and "writes.example" in window.file.read_text(), [lines(browser), window.file.read_text()])
    finally:
        server.shutdown()
