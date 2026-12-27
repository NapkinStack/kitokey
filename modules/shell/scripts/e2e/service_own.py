"""The window's e2e: a server of one's own, the one asked and the one shown, for the three steps (D294)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import threading
import time
from selenium.webdriver.common.by import By
from e2e.page import choose, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, wait_for

# The steps' programs played here: each trial kept beside it, with the address it was given and the key.
PROGRAM, TRIALS = WORK / "kitokey-own-tried", WORK / "own-tried.jsonl"
PROGRAM.write_text(
    f"""#!/usr/bin/env python3
import json, os, sys
from pathlib import Path
args = sys.argv[1:]
if "--test" in args:
    with open(Path(sys.argv[0]).parent / "{TRIALS.name}", "a") as trials:
        trials.write(json.dumps([args[args.index("--provider") + 1], os.environ.get("KITOKEY_PROVIDER_KEY")]) + "\\n")
"""
)
PROGRAM.chmod(0o755)
NAMED = ("OpenRouter", "OpenAI", "Mistral")
# By step: the field of the address, the one of the model, the button that checks.
FORMS = {
    "transcription": ("transcription-provider", "transcription-model", "transcription-key-test"),
    "voices": ("voices-provider", "voices-model", "voices-check"),
    "minutes": ("minutes-address", "minutes-model", "minutes-key-test"),
}
CHOSEN = "return document.getElementById(`${arguments[0]}-service`)?.selectedOptions[0]?.textContent ?? null"
SHOWN = "const f = document.getElementById(arguments[0]); return f?.checkVisibility() ? f.value : null"


def service_of_ones_own(now: dt.datetime) -> None:
    """D294. A key kept for the service named OpenRouter, then an address of one's own typed: checked, for the
    transcript, the voices and the minutes, that address alone is asked, no named service hears of it, and the key kept
    for OpenRouter does not leave for it. Saved, Settings opened again show that address in each form, and never a named
    service as the one in use. A stand-in for each service."""
    print("D294. Settings: a server of one's own is the one asked, and the one shown")
    heard: list[list[str | None]] = []

    def stand_in(name: str):
        class Service(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                heard.append([name, (self.headers.get("authorization") or "").removeprefix("Bearer ") or None])
                raw = json.dumps({"data": [{"id": "vendor/model"}]}).encode()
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
    trials = lambda: [json.loads(line) for line in TRIALS.read_text().splitlines()] if TRIALS.is_file() else []
    meetings = WORK / "own-service"
    meetings.mkdir(exist_ok=True)
    kept_key, own_key = "sk-kept-for-openrouter", "sk-typed-for-own"

    def opened(browser) -> None:
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-voices") and b.find_elements(By.ID, "minutes-online"), 10)

    def typed(browser, element_id: str, text: str) -> None:
        browser.execute_script("const f = document.getElementById(arguments[0]); f.value = arguments[1]; f.dispatchEvent(new Event('input'))", element_id, text)

    try:
        with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', env=env) as browser:
            opened(browser)
            for step, address in known.items():
                failed = browser.execute_async_script(
                    "const [command, asked, done] = arguments; window.__TAURI__.core.invoke(command, asked).then(done, (why) => done(String(why)))",
                    f"{step}_saved", {"provider": address, "model": "vendor/model", "key": kept_key, "agreed": True})
                check(f"{step}: OpenRouter's stand-in saved with its key", failed is None, failed)
            browser.execute_script("window.__old = document.getElementById('minutes-service'); refresh()")
            wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById('minutes-service')"), 10)
            for step, (address, model, button) in FORMS.items():
                named = browser.execute_script(CHOSEN, step)
                if browser.execute_script("return !!document.querySelector(`#${arguments[0]}-service option[value=own]`)", step):
                    choose(browser, f"{step}-service", "own")
                else:
                    press(browser, f"{step}-advanced")
                wait_for(browser, lambda b: b.find_element(By.ID, address).is_displayed(), 5)
                typed(browser, address, own)
                typed(browser, model, "own-model")
                typed(browser, f"{step}-key", own_key)
                time.sleep(0.5)  # What opening the form asks is heard before the press.
                heard.clear()
                TRIALS.unlink(missing_ok=True)
                press(browser, button)
                wait_for(browser, lambda b: heard or trials(), 10)
                time.sleep(1)
                got = {"at first": named, "heard": heard[:], "tried": trials()}
                told = [who == "own" for who, _ in heard] + [who == own for who, _ in trials()]
                keys = [key for _, key in heard + trials()]
                check(f"{step}: OpenRouter's key kept, an address of one's own typed: checked, that address alone is asked, with the key typed for it (D294)",
                      named == "OpenRouter" and told != [] and all(told) and set(keys) == {own_key}, got)
        saved = "".join(f'{step}_provider = "{own}"\n{step}_model = "own-model"\n' for step in FORMS)
        with Window(meetings, "en_US.UTF-8", f'after = "nothing"\nreminder = false\nengine = "service"\n{saved}', env=env) as browser:
            opened(browser)
            for step, (address, *_) in FORMS.items():
                got = [browser.execute_script(CHOSEN, step), browser.execute_script(SHOWN, address)]
                check(f"{step}: an address of one's own saved, Settings opened again: no named service shown as the one in use, that address shown (D294)",
                      got[0] is not None and not any(name in got[0] for name in NAMED) and got[1] == own, got)
    finally:
        for server in servers:
            server.shutdown()
