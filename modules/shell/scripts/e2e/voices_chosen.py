"""The window's e2e: a service chosen for the voices in Settings, tried, its warning read first (D239)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import threading
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import choose, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, playable, session, wait_for

HOST, KEY = "voices.example", "sk-stand-in-voices"
# kitokey-voices played here: each start kept beside it — tried or on a meeting, by whom, whether the key came, by its
# environment alone —; a trial answers what `chosen-answer` asks: a failure's code, or nothing: it passed.
TELLER = WORK / "kitokey-voices-chosen"
RUNS, ANSWER = WORK / "voices-chosen-runs.jsonl", WORK / "chosen-answer"
TELLER.write_text(
    f"""#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
beside, args = Path(sys.argv[0]).parent, sys.argv[1:]
after = lambda name: args[args.index(name) + 1] if name in args else None
key = os.environ.get("KITOKEY_PROVIDER_KEY")
with open(beside / "{RUNS.name}", "a") as runs:
    runs.write(json.dumps([args[0] if args[0] == "--test" else Path(args[0]).name, after("--provider"), after("--model"), key]) + "\\n")
answer = (beside / "{ANSWER.name}").read_text()
if args[0] == "--test" and answer:
    print("the service failed", file=sys.stderr)
    print(json.dumps({{"event": "failed", "code": answer}}), flush=True)
    sys.exit(1)
"""
)
TELLER.chmod(0o755)


def voices_service_chosen(now: dt.datetime) -> None:
    """EI. D239, D218's boards 1 and 10: the voices' second card, « À configurer », opens its form in place: OpenRouter's
    models that tell voices, Mistral's two, or an address and a model under « Avancé ». « Vérifier et enregistrer » tries
    the service first: failed, its reason is in the form and nothing is kept. Passed, and its host not agreed to: a warning
    names the address and what leaves; declined, nothing is kept and the focus is back on the button; accepted, the choice
    is kept, its key in the keyring alone. Nothing of a meeting is sent. This computer chosen back tells what waited.
    Axe in French light and English dark, the layout audit (D157)."""
    print("EI. Settings: a service for the voices, tried, its warning read, then kept (D239)")
    asked: list[list[str | None]] = []
    tells = {"endpoints": [{"output_modalities": [{"type": "transcription", "supported_parameters": {"diarize": {"type": "boolean"}}}]}]}

    class Service(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            asked.append([self.path, self.headers.get("authorization")])
            raw = json.dumps({"data": [{"id": "elevenlabs/scribe-v3", **tells}, {"id": "openai/whisper-1", "endpoints": []},
                                       {"id": "deepgram/nova-3", **tells}]}).encode()
            self.send_response(200)
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    runs = lambda: [json.loads(line) for line in RUNS.read_text().splitlines()] if RUNS.is_file() else []
    said = "return document.getElementById('voices-service-said')?.textContent ?? null"
    seen = ("return ['voices-service', 'voices-key', 'voices-models', 'voices-provider', 'voices-model', 'voices-cancel', 'voices-check']"
            ".filter((id) => document.getElementById(id)?.checkVisibility())")
    card = ("const c = document.querySelector('#engine-cards-voices [data-where=online]'); return c && [c.dataset.state, c.querySelector('input').checked,"
            " c.querySelector('.where').textContent, c.querySelector('.model b')?.textContent ?? null]")
    options = "return [...document.querySelectorAll(`#${arguments[0]} option`)].map((o) => o.textContent)"
    warning = ("const d = document.querySelector('dialog[open]'); return d && { title: d.querySelector('h2').textContent,"
               " says: [...d.querySelectorAll('p')].map((p) => p.textContent), within: d.contains(document.activeElement),"
               " apart: [...d.querySelectorAll('p')].slice(1).map((p) => Math.round(p.getBoundingClientRect().top - p.previousElementSibling.getBoundingClientRect().bottom)),"
               " described: document.getElementById(d.getAttribute('aria-describedby'))?.textContent ?? null }")
    focused = "return document.activeElement?.id ?? null"
    kept, tried = "2026-12-04_10-00", lambda: [run for run in runs() if run[0] == "--test"]

    def started(name: str, language: str, telling: str, more: str = "") -> tuple[Window, Path]:
        meetings, data = WORK / f"voices-chosen-{name}", WORK / f"data-voices-chosen-{name}"
        folder = meetings / kept
        session(folder, now - dt.timedelta(hours=1), 1, {}, form="v3")
        playable(folder)
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":0.0,"end":0.8,"text":"Une phrase."}\n'
            '{"type":"complete","duration":1.0,"made":"2026-12-04T10:30:00+01:00"}\n')
        (folder / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 2}) + "\n")
        models = data / "kitokey" / "models"
        models.mkdir(parents=True)
        window = Window(meetings, language, 'after = "nothing"\nreminder = false\n' + more)
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(TELLER), KITOKEY_TELLING=telling)
        RUNS.unlink(missing_ok=True)
        ANSWER.write_text("")
        return window, models

    def typed(browser, element_id: str, text: str) -> None:
        field = browser.find_element(By.ID, element_id)
        field.clear()
        field.send_keys(text)

    window, models = started("fr", "fr_FR.UTF-8", f"http://127.0.0.1:{server.server_address[1]}/api/v1")
    try:
        with window as browser:
            text = lambda: window.file.read_text() if window.file.exists() else ""
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: b.execute_script(card), 10)
            got = [browser.execute_script(card), browser.execute_script(seen), browser.find_element(By.ID, "voices-here").is_selected(), list(asked)]
            check("no service kept: this computer checked, the second card « À configurer », its form folded, no list asked",
                  got == [["setup", False, "Seul le son de l’appel part, jamais celui de votre micro.", None], [], True, []], got)
            press(browser, "voices-setup")
            listed = wait_for(browser, lambda b: b.execute_script(options, "voices-models"), 10)
            got = [browser.execute_script(focused), browser.execute_script(options, "voices-service"), browser.execute_script(options, "voices-models"),
                   browser.execute_script(seen), asked[:]]
            check("« Configurer… »: the form in place, the focus on its first field; OpenRouter's models that tell voices alone, asked"
                  " once with no key; no address nor name to type outside « Avancé »",
                  listed and got[0] == "voices-service" and got[1] == ["OpenRouter", "Mistral", "Votre serveur"] and got[2] == ["Scribe V3", "Nova 3"]
                  and got[3] == ["voices-service", "voices-key", "voices-models", "voices-cancel", "voices-check"]
                  and got[4] == [["/api/v1/audio/transcriptions/models", None]], got)
            violations = axe_violations(browser)
            check("axe: the form, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
            browser.execute_script("document.getElementById('engine-cards-voices').scrollIntoView({block: 'start'})")
            layout_audit(browser, "EI fr light, the form")
            shot_themed(browser, "d239-form-fr-light", "light")

            # The trial failed: its reason in the form, nothing kept.
            ANSWER.write_text("provider.no_voices")
            browser.find_element(By.ID, "voices-key").send_keys(KEY)
            press(browser, "voices-check")
            failed = wait_for(browser, lambda b: "Ce modèle ne distingue pas les voix" in (b.execute_script(said) or ""), 10)
            got = [browser.execute_script(said), browser.execute_script(focused), tried(), "voices_provider" in text()]
            check("the trial failed: « this model tells no voices, choose another » said in the form, the focus kept, nothing saved",
                  failed and got[1] == "voices-check" and [run[2:] for run in got[2]] == [["elevenlabs/scribe-v3", KEY]] and not got[3], got)

            choose(browser, "voices-service", "1")
            got = [browser.execute_script(options, "voices-models"), browser.execute_script(said), browser.find_element(By.ID, "voices-key").get_attribute("value")]
            check("Mistral: its two models named here; what was said of the last service gone, and its key not shown for another",
                  len(got[0]) == 2 and all("Voxtral" in name for name in got[0]) and got[1:] == ["", ""], got)

            # An address of one's own, in the clear elsewhere: refused before anything is sent to it.
            choose(browser, "voices-service", "own")
            before = len(tried())
            typed(browser, "voices-provider", f"http://{HOST}/v1")
            typed(browser, "voices-model", "m-diarize")
            press(browser, "voices-check")
            refused = wait_for(browser, lambda b: "https" in (b.execute_script(said) or ""), 10)
            check("an address elsewhere without https: refused in the form, nothing sent to it", refused and len(tried()) == before, browser.execute_script(said))

            # In https: the trial, then the warning, declined by Escape.
            ANSWER.write_text("")
            typed(browser, "voices-provider", f"https://{HOST}/v1")
            typed(browser, "voices-key", KEY)
            press(browser, "voices-check")
            wait_for(browser, lambda b: b.execute_script(warning), 10)
            got = browser.execute_script(warning) or {}
            check("the trial passed, its host not agreed to: the warning names the address, whose voices, what never leaves and"
                  " what Kitokey cannot promise, the focus in it",
                  HOST in got.get("title", "") and got.get("within") is True and len(got.get("says", [])) == 2
                  and all(part in (got.get("described") or "") for part in ("voix des autres participants", "nombre de voix", "micro", "conservation", "pays", "entraîner")), got)
            check("the warning's paragraphs are apart, as a dialog's rows are", got.get("apart") == [16], got.get("apart"))
            violations = axe_violations(browser)
            check("axe: the warning, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
            shot_themed(browser, "d239-warning-fr-light", "light")
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            closed = wait_for(browser, lambda b: b.execute_script(warning) is None, 5)
            got = [browser.execute_script(focused), "voices_provider" in text(), browser.execute_script(card)[0]]
            check("declined: nothing kept, the card still « À configurer », the focus back on « Vérifier et enregistrer »",
                  closed and got == ["voices-check", False, "setup"], got)

            # Accepted, by keyboard alone.
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            wait_for(browser, lambda b: b.execute_script(warning), 10)
            ActionChains(browser).send_keys(Keys.TAB, Keys.ENTER).perform()
            saved = wait_for(browser, lambda b: b.execute_script(card)[0] == "ready", 10)
            time.sleep(3)  # A catching up begins after a second free: three show that the choice started none.
            got = [browser.execute_script(card), text(), [run for run in runs() if run[0] != "--test"]]
            check("accepted: the card « Prêt » with its model, the address, the model and the host agreed to kept; the key not in the"
                  " file; nothing of the meeting whose number is kept was sent",
                  saved and got[0][1] is True and all(line in got[1] for line in (f'voices_provider = "https://{HOST}/v1"', 'voices_model = "m-diarize"',
                                                                                  f'voices_agreed = "{HOST}"')) and KEY not in got[1] and got[2] == [], got)
            logged = [str(file) for file in (WORK / "state").rglob("*") if file.is_file() and KEY in file.read_text(errors="ignore")]
            check("the key never logged", logged == [], logged)

            # The same host again: its key read from the keyring, no warning.
            before = len(tried())
            press(browser, "voices-check")
            again = wait_for(browser, lambda b: len(tried()) == before + 1 and b.execute_script(said) == "", 10)
            time.sleep(0.5)
            check("the same address tried again: the key kept is used, the warning not asked twice",
                  again and tried()[-1][3] == KEY and browser.execute_script(warning) is None, [tried()[-1:], browser.execute_script(warning)])

            # This computer, once the voices' files are here: told here, the agreement kept.
            for file in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
                (models / file).write_bytes(b"\0" * 16)
            press(browser, "voices-here")
            back = wait_for(browser, lambda b: "voices_provider" not in text(), 10)
            told = wait_for(browser, lambda b: [run[:2] for run in runs() if run[0] != "--test"] == [[kept, None]], 10)
            check("« Sur cet ordinateur » chosen back: no service named, the agreement kept, the voices that waited told here",
                  back and told and f'voices_agreed = "{HOST}"' in text(), [text(), runs()])

        # In English and dark, OpenRouter elsewhere and not answering: its list's failure, a model named by hand, its warning.
        window, _ = started("en", "en_US.UTF-8", "https://openrouter.invalid/api/v1", 'appearance = "dark"\n')
        with window as browser:
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: b.execute_script(card), 10)
            press(browser, "voices-setup")
            unread = wait_for(browser, lambda b: b.execute_script("const s = document.getElementById('voices-list-said')?.textContent ?? ''; return s && !s.includes('reading')"), 15)
            check("the list not read: its reason said, no empty list shown", unread and "voices-models" not in browser.execute_script(seen),
                  [browser.execute_script("return document.getElementById('voices-list-said')?.textContent"), browser.execute_script(seen)])
            press(browser, "voices-advanced")
            typed(browser, "voices-model", "elevenlabs/scribe-v3")
            press(browser, "voices-check")
            wait_for(browser, lambda b: b.execute_script(warning), 10)
            got = browser.execute_script(warning) or {}
            check("OpenRouter: the warning says that it passes the sound on to the company that tells the voices apart",
                  "openrouter.invalid" in got.get("title", "") and len(got.get("says", [])) == 3 and "the company that tells the voices apart" in got["says"][1], got)
            violations = axe_violations(browser)
            check("axe: the warning, English dark, WCAG 2.2 A and AA, no violation", violations == [], violations)
            layout_audit(browser, "EI en dark, the warning")
            shot_themed(browser, "d239-warning-en-dark", "dark")
            ActionChains(browser).send_keys(Keys.ENTER).perform()  # « Cancel » has the focus: the safe answer first.
            wait_for(browser, lambda b: b.execute_script(warning) is None, 5)
            violations = axe_violations(browser)
            check("axe: the form, English dark, WCAG 2.2 A and AA, no violation", violations == [], violations)
            browser.execute_script("document.getElementById('engine-cards-voices').scrollIntoView({block: 'start'})")
            layout_audit(browser, "EI en dark, the form")
            shot_themed(browser, "d239-form-en-dark", "dark")
            press(browser, "voices-cancel")
            closed = wait_for(browser, lambda b: b.execute_script(seen) == [], 5)
            got = [browser.execute_script(focused), browser.execute_script(card), window.file.read_text().count("voices_provider")]
            check("« Cancel »: the form closed, this computer checked with the focus, nothing kept", closed and got[0] == "voices-here" and got[1][0] == "setup" and got[2] == 0, got)
    finally:
        server.shutdown()
