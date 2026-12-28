"""The window's e2e: a server of one's own, the one asked and the one shown (D294), a choice of « Service » (D295), for the three steps."""
from __future__ import annotations
import contextlib
import datetime as dt
import http.server
import json
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.page import SERVICE_SAID, choose, own_server, press, redo_open, service_checked
from e2e.report import check
from e2e.standins import WORK, own_engine
from e2e.window import Window, session, wait_for

# The steps' programs played here: each trial kept beside it, with the address it was given and the key; one key refused.
REFUSED = "sk-refused-by-own"
PROGRAM, TRIALS = WORK / "kitokey-own-tried", WORK / "own-tried.jsonl"
PROGRAM.write_text(
    f"""#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
args = sys.argv[1:]
if "--test" in args:
    with open(Path(sys.argv[0]).parent / "{TRIALS.name}", "a") as trials:
        trials.write(json.dumps([args[args.index("--provider") + 1], os.environ.get("KITOKEY_PROVIDER_KEY")]) + "\\n")
    if os.environ.get("KITOKEY_PROVIDER_KEY") == "{REFUSED}":
        print(json.dumps({{"event": "failed", "code": "provider.refused_key"}}))
        sys.exit(1)
"""
)
PROGRAM.chmod(0o755)
NAMED = ("OpenRouter", "OpenAI", "Mistral")
STEPS = ("transcription", "voices", "minutes")
# A model that tells the voices, as OpenRouter's list says it: without one, the voices' form asks its list again.
TELLS = {"endpoints": [{"output_modalities": [{"type": "transcription", "supported_parameters": {"diarize": {"type": "boolean"}}}]}]}
CHOSEN = "return document.getElementById(`${arguments[0]}-service`)?.selectedOptions[0]?.textContent ?? null"
SHOWN = "const f = document.getElementById(arguments[0]); return f?.checkVisibility() ? f.value : null"


@contextlib.contextmanager
def stood_in(heard: list[list[str | None]]):
    """A stand-in for each service, and one for a server of one's own, each request noted in `heard` with its key: the
    address of OpenRouter's for each step, one's own, and the window's environment."""
    def stand_in(name: str):
        class Service(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                heard.append([name, (self.headers.get("authorization") or "").removeprefix("Bearer ") or None])
                raw = json.dumps({"data": [{"id": "vendor/model", **TELLS}]}).encode()
                self.send_response(200)
                self.send_header("content-length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

            def log_message(self, *_):
                pass
        return Service

    names = ("minutes' services", "transcript's OpenRouter", "transcript's Mistral", "voices' OpenRouter", "own")
    servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), stand_in(name)) for name in names]
    for server in servers:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    online, hearing, mistral, telling, own = (f"http://127.0.0.1:{server.server_address[1]}/v1" for server in servers)
    known = {"transcription": hearing, "voices": telling, "minutes": online}
    env = dict(KITOKEY_ONLINE=online, KITOKEY_HEARING=hearing, KITOKEY_HEARING_MISTRAL=mistral, KITOKEY_TELLING=telling,
               KITOKEY_TRANSCRIPTION=str(PROGRAM), KITOKEY_VOICES=str(PROGRAM), KITOKEY_SUMMARY=str(PROGRAM))
    try:
        yield known, own, env
    finally:
        for server in servers:
            server.shutdown()


def trials() -> list[list[str | None]]:
    """The trials the steps' programs were asked: the address and the key of each."""
    return [json.loads(line) for line in TRIALS.read_text().splitlines()] if TRIALS.is_file() else []


def opened(browser) -> None:
    """Settings' « Moteurs », its three steps drawn."""
    browser.execute_script("location.hash = '#/settings/listening'")
    wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-voices") and b.find_elements(By.ID, "minutes-online"), 10)


def openrouter_saved(browser, known: dict[str, str], key: str) -> None:
    """OpenRouter's stand-in saved for the three steps with its key, and Settings drawn anew."""
    for step, address in known.items():
        failed = browser.execute_async_script(
            "const [command, asked, done] = arguments; window.__TAURI__.core.invoke(command, asked).then(done, (why) => done(String(why)))",
            f"{step}_saved", {"provider": address, "model": "vendor/model", "key": key, "agreed": True})
        check(f"{step}: OpenRouter's stand-in saved with its key", failed is None, failed)
    browser.execute_script("window.__old = document.getElementById('minutes-service'); refresh()")
    wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById('minutes-service')"), 10)


def service_of_ones_own(now: dt.datetime) -> None:
    """D294. A key kept for the service named OpenRouter, then an address of one's own typed: checked, for the
    transcript, the voices and the minutes, that address alone is asked, no named service hears of it, and the key kept
    for OpenRouter does not leave for it. Saved, Settings opened again show that address in each form, and never a named
    service as the one in use. A stand-in for each service."""
    print("D294. Settings: a server of one's own is the one asked, and the one shown")
    meetings = WORK / "own-service"
    meetings.mkdir(exist_ok=True)
    kept_key, own_key = "sk-kept-for-openrouter", "sk-typed-for-own"

    def typed(browser, element_id: str, text: str) -> None:
        browser.execute_script("const f = document.getElementById(arguments[0]); f.value = arguments[1]; f.dispatchEvent(new Event('input'))", element_id, text)

    heard: list[list[str | None]] = []
    with stood_in(heard) as (known, own, env):
        with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', env=env) as browser:
            opened(browser)
            openrouter_saved(browser, known, kept_key)
            for step in STEPS:
                named = browser.execute_script(CHOSEN, step)
                own_server(browser, step, own, "own-model")
                typed(browser, f"{step}-key", own_key)
                time.sleep(0.5)  # What opening the form asks is heard before the press.
                heard.clear()
                TRIALS.unlink(missing_ok=True)
                press(browser, f"{step}-check")
                wait_for(browser, lambda b: heard or trials(), 10)
                time.sleep(1)
                got = {"at first": named, "heard": heard[:], "tried": trials()}
                told = [who == "own" for who, _ in heard] + [who == own for who, _ in trials()]
                keys = [key for _, key in heard + trials()]
                check(f"{step}: OpenRouter's key kept, an address of one's own typed: checked, that address alone is asked, with the key typed for it (D294)",
                      named == "OpenRouter" and told != [] and all(told) and set(keys) == {own_key}, got)
        heard.clear()
        saved = "".join(f'{step}_provider = "{own}"\n{step}_model = "own-model"\n' for step in STEPS)
        with Window(meetings, "en_US.UTF-8", f'after = "nothing"\nreminder = false\nengine = "service"\n{saved}', env=env) as browser:
            opened(browser)
            time.sleep(1)  # A list asked as the forms are drawn is heard by then.
            check("addresses of one's own saved, Settings opened again: no named service is asked anything (D294)",
                  all(who == "own" for who, _ in heard), heard[:])
            for step in STEPS:
                got = [browser.execute_script(CHOSEN, step), browser.execute_script(SHOWN, f"{step}-provider")]
                check(f"{step}: an address of one's own saved, Settings opened again: no named service shown as the one in use, that address shown (D294)",
                      got[0] is not None and not any(name in got[0] for name in NAMED) and got[1] == own, got)


# What a step's form asks, as it is shown: its fields and its two buttons, in the page's order.
ASKED = ("const p = arguments[0]; return ['provider', 'key', 'models', 'advanced', 'model', 'cancel', 'check'].map((id) => document.getElementById(`${p}-${id}`))"
         ".filter((e) => e?.checkVisibility()).sort((a, b) => (a.compareDocumentPosition(b) & 4 ? -1 : 1)).map((e) => e.id.slice(p.length + 1))")
OFFERED = "return [...document.getElementById(`${arguments[0]}-service`).options].map((o) => o.textContent)"
OWN_SAID = {"fr": ("Votre serveur", "Le service a refusé la clé d’API. Saisissez-la à nouveau dans les Réglages."),
            "en": ("Your own server", "The service rejected the API key. Enter it again in Settings.")}
IN_CLEAR = {"fr": "Non enregistré\u00a0: l’adresse doit commencer par https, sauf pour un serveur sur cet ordinateur.",
            "en": "Not saved: the address must start with https, except for a server on this computer."}


def own_server_offered(now: dt.datetime) -> None:
    """D295. « Service » offers a server of one's own last, after the services named: chosen, its address is asked beside
    its key, with its model, and « Avancé » is not there. By the keyboard, in both languages, for the three steps: a key
    refused is said and not kept, « Annuler » leaves the service that was there, one button checks and keeps."""
    print("D295. Settings: one's own server is the last choice of « Service », the three forms do the same, by the keyboard")
    heard: list[list[str | None]] = []
    with stood_in(heard) as (known, own, env):
        for locale, short in (("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")):
            label, refusal = OWN_SAID[short]
            meetings = WORK / f"own-offered-{short}"
            meetings.mkdir(exist_ok=True)
            window = Window(meetings, locale, 'after = "nothing"\nreminder = false\n', env=env)
            with window as browser:
                opened(browser)
                openrouter_saved(browser, known, "sk-kept-for-openrouter")
                for step in STEPS:
                    own_offered(browser, window, f"{short}, {step}", step, (label, refusal), (known[step], own))
                voices_in_clear(browser, window, short, own)


def voices_in_clear(browser, window: Window, short: str, own: str) -> None:
    """The voices take http from this computer alone: another's address is refused in the words of what they take."""
    kept = lambda address: f'voices_provider = "{address}"' in window.file.read_text()
    elsewhere = "http://192.168.1.5:8000/v1"
    TRIALS.unlink(missing_ok=True)
    own_server(browser, "voices", elsewhere, "own-model")
    said = service_checked(browser, "voices")
    check(f"{short}, voices: another computer's address in http: refused, saying https is needed but on this computer, nothing asked nor saved (D295)",
          said == IN_CLEAR[short] and trials() == [] and kept(own) and not kept(elsewhere), [said, trials()])
    own_server(browser, "voices", own, "own-model")
    said = service_checked(browser, "voices")
    check(f"{short}, voices: this computer's address in http: checked and kept (D295)",
          said == "" and [address for address, _ in trials()] == [own] and kept(own), [said, trials()])


def own_offered(browser, window: Window, name: str, step: str, said: tuple[str, str], addresses: tuple[str, str]) -> None:
    """One step's form in one language, its service saved OpenRouter's stand-in, then one's own server."""
    (label, refusal), (named, own) = said, addresses
    kept = lambda address: f'{step}_provider = "{address}"' in window.file.read_text()
    focused = lambda: (browser.execute_script("return document.activeElement?.id ?? ''")).removeprefix(f"{step}-")

    def filled(key: str) -> list[str]:
        """One's own server chosen, then its fields typed and its buttons reached by Tab alone: where the focus went."""
        choose(browser, f"{step}-service", "own")
        wait_for(browser, lambda b: b.find_element(By.ID, f"{step}-provider").is_displayed(), 5)
        browser.execute_script("document.getElementById(arguments[0]).focus()", f"{step}-service")
        went = []
        for text in (own, key, "own-model", "", ""):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            went.append(focused())
            if text:
                ActionChains(browser).send_keys(text).perform()
        return went

    before = browser.execute_script(ASKED, step)
    offered = browser.execute_script(OFFERED, step)
    check(f"{name}: one's own server is the last choice of « Service », after the services named, once (D295)",
          len(offered) > 1 and offered[-1] == label and offered.count(label) == 1 and offered[0] == "OpenRouter", offered)
    check(f"{name}: a service named asks no address, and keeps « Avancé » (D295)", "provider" not in before and "advanced" in before, before)
    TRIALS.unlink(missing_ok=True)
    went = filled(REFUSED)
    asked = browser.execute_script(ASKED, step)
    check(f"{name}: one's own server chosen: its address beside its key, then its model, no « Avancé » (D295)",
          asked == ["provider", "key", "model", "cancel", "check"], asked)
    check(f"{name}: Tab goes from the service to its address, its key, its model, « Annuler », then the button that checks (D295)", went == asked, went)
    ActionChains(browser).send_keys(Keys.ENTER).perform()
    told = wait_for(browser, lambda b: b.execute_script(SERVICE_SAID, step) == refusal, 10)
    check(f"{name}: a key refused: its reason is said, and nothing is saved (D295)",
          told and trials() == [[own, REFUSED]] and kept(named) and not kept(own), [browser.execute_script(SERVICE_SAID, step), trials()])
    # « Annuler », by the keyboard: from the button that checks, one Shift+Tab back.
    browser.execute_script("window.__old = document.getElementById(arguments[0])", f"{step}-check")
    ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
    at = focused()
    ActionChains(browser).send_keys(Keys.ENTER).perform()
    wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected"), 10)
    shown = [browser.execute_script(CHOSEN, step), browser.execute_script(SHOWN, f"{step}-key"), browser.execute_script(SERVICE_SAID, step)]
    check(f"{name}: « Annuler »: the service that was there is shown again, nothing typed left, nothing saved (D295)",
          at == "cancel" and shown == ["OpenRouter", "", ""] and kept(named) and not kept(own), [at, shown])
    # No key typed: the program is given none, so the one refused was kept nowhere.
    for key, given in (("", None), ("sk-typed-for-own", "sk-typed-for-own"), ("", "sk-typed-for-own")):
        TRIALS.unlink(missing_ok=True)
        browser.execute_script("window.__old = document.getElementById(arguments[0])", f"{step}-check")
        filled_again(browser, step)
        filled(key)
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected"), 10)
        what = {"": "no key typed" if given is None else "no key typed again"}.get(key, "a key typed")
        check(f"{name}: {what}: one press checks one's own server with {'none, the one refused was not kept' if given is None else 'that key'}, and keeps it (D295)",
              trials() == [[own, given]] and kept(own), [trials(), browser.execute_script(SERVICE_SAID, step)])
    check(f"{name}: saved, « Service » shows one's own server, its address and its model (D295)",
          [browser.execute_script(CHOSEN, step), browser.execute_script(SHOWN, f"{step}-provider"), browser.execute_script(SHOWN, f"{step}-model")] == [label, own, "own-model"],
          browser.execute_script(CHOSEN, step))


def filled_again(browser, step: str) -> None:
    """What the form's own server held taken out, for the keyboard to type it over."""
    browser.execute_script("for (const id of ['provider', 'model']) { const f = document.getElementById(`${arguments[0]}-${id}`);"
                           " f.value = ''; f.dispatchEvent(new Event('input', {bubbles: true})); }", step)


MODEL_ASKED = {"fr": "Choisissez dans la liste, puis vérifiez à nouveau.", "en": "Choose from the list, then check again."}


def model_shown_before_kept(now: dt.datetime) -> None:
    """D295. From a meeting's « Refaire… », a service named is added for the transcript and for the minutes: its models come
    with its key, so the first press shows them, one chosen, and keeps nothing; the second keeps the one shown."""
    print("D295. Refaire: a service added for one meeting keeps no model the person has not seen")
    with stood_in([]) as (_, _, env):
        for locale, short in (("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")):
            meetings = WORK / f"model-shown-{short}"
            meeting = meetings / "2026-10-18_12-00"
            session(meeting, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
            (meeting / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
            (meeting / "minutes.md").write_text("---\ncontract: minutes/v1\nmodel: m\ncontext: null\n---\n\n## A\n\n## B\n\n## C\n")
            hearing = WORK / f"model-shown-{short}.bin"
            hearing.write_bytes(b"\0" * 16)
            window = Window(meetings, locale, f'after = "nothing"\nreminder = false\nmodel = "{hearing}"\n', env=own_engine(WORK / f"data-model-shown-{short}") | env)
            with window as browser:
                for step in ("transcription", "minutes"):
                    model_shown(browser, window, f"{short}, {step}", step, (meeting.name, MODEL_ASKED[short]))


def model_shown(browser, window: Window, name: str, step: str, expected: tuple[str, str]) -> None:
    """One step's service added from the meeting's « Refaire… », its key typed, the button pressed twice."""
    meeting, asked = expected
    kept = lambda: window.file.read_text().partition("[[meeting_services]]")[2].count(f'step = "{step}"')
    at = lambda: browser.execute_script("return location.hash")
    browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting}")
    wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == meeting, 10)
    if redo_open(browser, step) is None or not browser.find_elements(By.ID, "redo-add-service"):
        return check(f"{name}: Refaire's dialog offers « Ajouter un service… »", False, at())
    press(browser, "redo-add-service")
    wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == f"{step}-service", 10)
    before = browser.execute_script(SHOWN, f"{step}-models")
    ActionChains(browser).send_keys(Keys.TAB).send_keys("sk-for-one-meeting").perform()
    press(browser, f"{step}-check")
    wait_for(browser, lambda b: at() != "#/settings/listening" or b.execute_script(SHOWN, f"{step}-models"), 10)
    time.sleep(0.5)  # What the press would still keep is kept by then.
    shown = [browser.execute_script(SHOWN, f"{step}-models"), browser.execute_script("return document.activeElement?.id"), browser.execute_script(SERVICE_SAID, step)]
    check(f"{name}: a service added from « Refaire… »: the first press shows its model chosen, the focus on it, and keeps nothing (D295)",
          before is None and shown[0] and shown[1:] == [f"{step}-models", asked] and at() == "#/settings/listening" and not kept(), [before, shown, at(), kept()])
    if at() != "#/settings/listening":
        # Kept unseen: the meeting's page and its dialog, closed for the next step.
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-cancel"), 5)
        return press(browser, "redo-dialog-cancel")
    press(browser, f"{step}-check")
    back = wait_for(browser, lambda b: at() == f"#/meeting/{meeting}", 10)
    check(f"{name}: pressed again, the model shown is kept for that meeting, and its page comes back (D295)",
          back and kept() == 1 and f'model = "{shown[0]}"' in window.file.read_text().partition("[[meeting_services]]")[2], [at(), shown[0], window.file.read_text()])
    wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-cancel"), 5)
    return press(browser, "redo-dialog-cancel")
