"""The window's e2e: services (moved from e2e_window.py, D234)."""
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
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.select import Select
from selenium.webdriver.support.wait import WebDriverWait
from e2e.look import shot, shot_themed
from e2e.page import TOAST_WATCH, advanced_unfolded, choose, free, press, tester_click, toast_said
from e2e.report import check, lines_seen
from e2e.standins import HEARING_CAUSES, TEST_CAUSES, WORK, transcribing
from e2e.window import Window, session, wait_for


def service_named(now: dt.datetime) -> None:
    """Z. Who hears chosen as the minutes' (D43): a service named, its host agreed to first, tested."""
    print("Z. Settings: a service named to hear, its host agreed to before anything is sent (D43)")
    meetings = WORK / "service"
    meetings.mkdir()
    # A meeting a service heard: its header names the service's host as the engine.
    session(meetings / "heard", dt.datetime.now().astimezone() - dt.timedelta(hours=1), 2, {"local.wav": 1000})
    (meetings / "heard" / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"api.groq.com","model":"whisper-large-v3","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n'
    )
    # OpenRouter's stand-in: it lists its transcription models, by what they do (D63).
    listed = []

    class Listing(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            listed.append(self.path)
            body = json.dumps(transcribing("openai/whisper-large-v3-turbo", "vendor/scribe")).encode()
            self.send_response(200)
            self.send_header("content-length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Listing)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    stand = f"http://127.0.0.1:{server.server_address[1]}/api/v1"
    window = Window(meetings, "fr_FR.UTF-8")
    window.env.update(KITOKEY_HEARING=stand)
    said = "return document.getElementById('transcription-said')?.innerText || ''"
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "model"))
        # Read in the page: the harness's find_element shows a job's setup by choosing its way (REVEAL, D149).
        check("the service's fields are hidden until it is chosen",
              browser.execute_script("return !document.getElementById('transcription-away').checkVisibility()"),
              [browser.execute_script("const a = document.getElementById('transcription-away'); return [a.hidden, a.checkVisibility(),"
                                      " document.querySelector('#engine-cards-transcribe :checked')?.id]"),
               window.file.read_text() if window.file.exists() else "no settings.toml"])
        press(browser, "transcription-online")
        shown = wait_for(browser, lambda b: b.find_element(By.ID, "transcription-away").is_displayed(), 5)
        check("chosen, a service named and its key are asked", shown and browser.find_element(By.ID, "transcription-key").is_displayed())
        # An address of one's own, under « Avancé » (D95): one that is none, or a name that only
        # starts as this computer's: said, nothing saved.
        press(browser, "transcription-advanced")
        wait_for(browser, lambda b: b.find_element(By.ID, "transcription-provider").is_displayed(), 3)
        browser.find_element(By.ID, "transcription-provider").send_keys("hears.example/v1")
        browser.find_element(By.ID, "transcription-own-save").click()
        bad = wait_for(browser, lambda b: "l’adresse doit commencer par https ou http" in b.execute_script(said), 5)
        browser.find_element(By.ID, "transcription-provider").clear()
        browser.find_element(By.ID, "transcription-provider").send_keys("https://localhost.hears.example/v1")
        browser.find_element(By.ID, "transcription-model").send_keys("whisper-1")
        browser.find_element(By.ID, "transcription-own-save").click()
        elsewhere = wait_for(browser, lambda b: "cochez d’abord" in b.execute_script(said), 5)
        check("an address that is none, or a host that only starts as this computer's, is said and not saved",
              bad and elsewhere and "transcription_provider" not in window.file.read_text(), browser.execute_script(said))
        browser.find_element(By.ID, "transcription-provider").clear()
        browser.find_element(By.ID, "transcription-model").clear()
        # A host elsewhere, not agreed to: nothing saved, the agreement asked.
        browser.find_element(By.ID, "transcription-provider").send_keys("https://hears.example/v1")
        browser.find_element(By.ID, "transcription-model").send_keys("whisper-1")
        agreement = browser.find_element(By.ID, "transcription-own-agreed").find_element(By.XPATH, "..").text
        browser.find_element(By.ID, "transcription-own-save").click()
        refused = wait_for(browser, lambda b: "cochez d’abord" in b.execute_script(said), 5)
        check("a host elsewhere is not saved before the user agreed, the host named in the agreement",
              refused and "hears.example" in agreement and "transcription_provider" not in window.file.read_text(), (agreement, browser.execute_script(said)))
        # Agreed: saved, and who hears is that service.
        browser.find_element(By.ID, "transcription-own-agreed").click()
        browser.execute_script(TOAST_WATCH)
        browser.find_element(By.ID, "transcription-own-save").click()
        saved = wait_for(browser, lambda b: 'engine = "service"' in window.file.read_text(), 5)
        check("agreed, the service is saved as who hears, its host kept as agreed",
              saved and 'transcription_agreed = "hears.example"' in window.file.read_text() and "whisper-1" in window.file.read_text(), window.file.read_text())
        # A setting: it applies at once and says nothing — neither beside its « Enregistrer », where the refusal before
        # it is gone, nor by the toast (#1487, #1472's rule).
        time.sleep(1)
        check("the service saved: nothing said in place, the refusal before it gone, nothing said by the toast (#1487)",
              saved and browser.execute_script(said) == "" and toast_said(browser) == [], [browser.execute_script(said), toast_said(browser)])
        browser.execute_script("document.getElementById('transcription-own-save').scrollIntoView({block: 'center'})")
        shot(browser, "i1487-service-saved-light")
        # Saved, the model no longer needed: Settings are drawn anew at the next reading of the makings,
        # perhaps between finding the button and clicking it. Clicked in the page, as it is now.
        browser.execute_script("document.getElementById('transcription-test').click()")
        tested = wait_for(browser, lambda b: b.execute_script(said).startswith("Ça fonctionne\u00a0: un extrait audio de test a été transcrit"), 10)
        check("Tester says in one sentence what the service answered: it hears, with each segment's times", tested, browser.execute_script(said))
        # The page drawn anew under a slow answer, as a model come or the window back do: nothing lost, no second ask.
        browser.execute_script("const real = window.__TAURI__.core; window.answer = null; window.asked = 0; window.answered = 0; window.held = window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => { if (asked !== 'transcription_tested') return real.invoke(asked, ...rest); window.asked += 1; return new Promise((resolve) => { window.answer = () => real.invoke(asked, ...rest).then((told) => { resolve(told); setTimeout(() => { window.answered += 1; }); }); }); } }; window.restore = () => { window.__TAURI__.core = real; };")
        browser.execute_script("window.__old = document.getElementById('transcription-said'); document.getElementById('transcription-test').click()")
        wait_for(browser, lambda b: b.execute_script("return window.answer !== null"), 5)
        browser.execute_script("refresh()")
        drawn = wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && document.getElementById('transcription-said') !== null"), 5)
        check("drawn anew while it asks: Tester stays disabled", drawn and browser.execute_script("const t = document.getElementById('transcription-test'); return t.disabled || t.getAttribute('aria-disabled') === 'true'"))
        # Waiting, said by aria-disabled: the pointer over it « not-allowed », as over a disabled button (D170, criterion 2; the audit's V5).
        cursor = browser.execute_script("const t = document.getElementById('transcription-test'); return [t.getAttribute('aria-disabled'), getComputedStyle(t).cursor]")
        check("drawn anew while it asks: Tester, aria-disabled, shows the cursor not-allowed (D170, criterion 2)", cursor == ["true", "not-allowed"], cursor)
        browser.execute_script("window.answer()")
        kept = wait_for(browser, lambda b: b.execute_script(said).startswith("Ça fonctionne\u00a0: un extrait audio de test a été transcrit"), 10)
        check("drawn anew while it asks: the answer is said on the page as it is", kept and not browser.execute_script("const t = document.getElementById('transcription-test'); return t.disabled || t.getAttribute('aria-disabled') === 'true'") and browser.execute_script("return window.asked") == 1, browser.execute_script(said))
        browser.execute_script("window.restore(); window.__old = document.getElementById('transcription-said'); refresh()")
        wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && document.getElementById('transcription-said') !== null"), 5)
        hears = "Ça fonctionne\u00a0: un extrait audio de test a été transcrit"
        # Waiting, said by aria-disabled — never `disabled`, which lets the focus go (#886).
        testing = "const t = document.getElementById('transcription-test'); return t.disabled || t.getAttribute('aria-disabled') === 'true'"
        check("drawn anew after it answered: the answer stays", browser.execute_script(said).startswith(hears), browser.execute_script(said))
        check("drawn anew after it answered: Tester can be asked again", not browser.execute_script(testing))
        # Enregistrer while Tester asks: saved, nothing said (#1487), then the answer; the button given back. Each save
        # counted as it reaches the shell: a save says nothing, so nothing else tells it done.
        counted = ("const held = window.held; window.saves = 0; window.__TAURI__.core = { ...held, invoke: (asked, ...rest) =>"
                   " { if (asked === 'transcription_saved') window.saves += 1; return held.invoke(asked, ...rest); } }")
        browser.execute_script("window.answer = null; " + counted + "; document.getElementById('transcription-test').click()")
        wait_for(browser, lambda b: b.execute_script("return window.answer !== null"), 5)
        browser.execute_script("document.getElementById('transcription-own-save').click()")
        saved_said = wait_for(browser, lambda b: b.execute_script("return window.saves") == 1, 5)
        time.sleep(0.5)
        check("Enregistrer while Tester asks: saved, nothing said (#1487), Tester still disabled",
              saved_said and browser.execute_script(said) == "" and browser.execute_script(testing), browser.execute_script(said))
        browser.execute_script("window.answer()")
        check("then Tester's answer is said, and it can be asked again", wait_for(browser, lambda b: b.execute_script(said).startswith(hears) and not b.execute_script(testing), 10), browser.execute_script(said))
        browser.execute_script("window.restore()")
        # Saved again, Tester's answer before it no longer said — not of a save it did not test —, nor said back when
        # drawn anew (#1487).
        browser.execute_script("window.saves = 0; const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " { if (asked === 'transcription_saved') window.saves += 1; return real.invoke(asked, ...rest); } }; window.restore = () => { window.__TAURI__.core = real; };"
                               " document.getElementById('transcription-own-save').click()")
        wait_for(browser, lambda b: b.execute_script("return window.saves") == 1, 5)
        time.sleep(0.5)
        browser.execute_script("window.restore(); window.__old = document.getElementById('transcription-said'); refresh()")
        wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && document.getElementById('transcription-said') !== null"), 5)
        check("saved again: nothing said, nor when drawn anew (#1487)", browser.execute_script(said) == "", browser.execute_script(said))
        # Another address saved while Tester asks about the first: its answer is not said of the second.
        address_to = "const a = document.getElementById('transcription-provider'); a.value = arguments[0]; a.dispatchEvent(new Event('input')); document.getElementById('transcription-own-agreed').click(); document.getElementById('transcription-own-save').click()"
        browser.execute_script("window.answer = null; window.__TAURI__.core = window.held; document.getElementById('transcription-test').click()")
        wait_for(browser, lambda b: b.execute_script("return window.answer !== null"), 5)
        browser.execute_script(address_to, "https://other.example/v1")
        moved = wait_for(browser, lambda b: 'transcription_agreed = "other.example"' in window.file.read_text(), 5)
        browser.execute_script("window.answer()")
        back = wait_for(browser, lambda b: not b.execute_script(testing), 10)
        check("another service saved while Tester asks: the answer is not said, the button given back",
              moved and back and browser.execute_script(said) == "", browser.execute_script(said))
        browser.execute_script("window.restore()")
        browser.execute_script(address_to, "https://hears.example/v1")
        wait_for(browser, lambda b: 'transcription_agreed = "hears.example"' in window.file.read_text(), 5)
        # Another model saved while Tester asks about the first: the same.
        model_to = "const m = document.getElementById('transcription-model'); m.value = arguments[0]; m.dispatchEvent(new Event('input')); document.getElementById('transcription-own-save').click()"
        browser.execute_script("window.answer = null; window.__TAURI__.core = window.held; document.getElementById('transcription-test').click()")
        wait_for(browser, lambda b: b.execute_script("return window.answer !== null"), 5)
        browser.execute_script(model_to, "whisper-2")
        moved = wait_for(browser, lambda b: 'transcription_model = "whisper-2"' in window.file.read_text(), 5)
        browser.execute_script("window.answer()")
        back = wait_for(browser, lambda b: not b.execute_script(testing), 10)
        check("another model saved while Tester asks: the answer is not said, the button given back",
              moved and back and not browser.execute_script(said).startswith(hears), browser.execute_script(said))
        browser.execute_script("window.restore()")
        # Its end awaited in the page, not its file's writing: ended later, it would clear what Tester said meanwhile (#1487).
        browser.execute_script("const real = window.__TAURI__.core; window.saves = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " asked === 'transcription_saved' ? real.invoke(asked, ...rest).finally(() => { window.saves += 1; }) : real.invoke(asked, ...rest) };"
                               " window.restore = () => { window.__TAURI__.core = real; }; " + model_to, "whisper-1")
        saved = wait_for(browser, lambda b: b.execute_script("return window.saves") == 1, 5)
        browser.execute_script("window.restore()")
        # What was saved cannot be read to bind the answer: said, the button given back.
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'settings_shown' ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; }; document.getElementById('transcription-test').click()")
        told = wait_for(browser, lambda b: b.execute_script(said) == "REFUS" and not b.execute_script(testing), 5)
        browser.execute_script("window.restore()")
        check("what was saved not read: said, the button given back", saved and told, browser.execute_script(said))
        # Who heard a meeting, said where it is read: the service's host, never « sur cet ordinateur ».
        browser.execute_script("location.hash = '#/meeting/heard'")
        makers = lambda b: lines_seen(b, "#meeting .maker")
        named = wait_for(browser, lambda b: "Rédigé par whisper-large-v3, via api.groq.com" in makers(b), 5)
        check("a meeting a service heard names the service, never this computer", named and not any("sur cet ordinateur" in m for m in makers(browser)), makers(browser))
        browser.execute_script("location.hash = '#/settings/listening'")
        # On the service's card (D223, D225): the note under both blocks says where a key is kept, and that alone.
        leaves = "return document.querySelector('#engine-cards-transcribe [data-where=online] .where')?.innerText ?? null"
        told = wait_for(browser, lambda b: b.execute_script(leaves) == "Le son et le contexte de la réunion partent.", 5)
        check("Settings say on its card that a transcription service receives the meeting's sound and context", told, browser.execute_script(leaves))
        check("another address and back: the last answer is gone", browser.execute_script(said) == "", browser.execute_script(said))
        # Offered by name, as the minutes' services are (D63).
        offered = lambda b, id_: b.execute_script("return [...document.querySelectorAll(arguments[0])].map(o => [o.value, o.textContent])", f"#{id_} option")
        names = [said_ for _, said_ in offered(browser, "transcription-service")]
        check("the service that hears is offered by name, as the minutes' are: OpenRouter and Mistral, never OpenAI (#1802, D251)", names == ["OpenRouter", "Mistral"], names)
        # The service chosen shows its mark beside the list (#1238): OpenRouter's glyph as given — Ink on light.
        mark = browser.execute_script("return document.getElementById('transcription-service')?.parentElement.querySelector('.service-mark img')?.getAttribute('src') ?? null")
        check("the service chosen shows its mark beside its list: OpenRouter's glyph (#1238)", mark == "brands/openrouter-glyph-ink.svg", mark)
        listed.clear()
        press(browser, "transcription-advanced")
        wait_for(browser, lambda b: not b.find_element(By.ID, "transcription-provider").is_displayed(), 3)
        browser.find_element(By.ID, "transcription-key").send_keys("sk-stand-in-not-a-key")
        press(browser, "transcription-key-test")
        models = wait_for(browser, lambda b: [s for _, s in offered(b, "transcription-models")] == ["Whisper Large V3 Turbo", "Scribe"], 5)
        check("OpenRouter chosen, its key taken: its transcription models listed from it, by name, its address filled and not asked",
              models and listed == ["/api/v1/key", "/api/v1/audio/transcriptions/models"] and not browser.find_element(By.ID, "transcription-provider").is_displayed(),
              (offered(browser, "transcription-models"), listed))
        Select(browser.find_element(By.ID, "transcription-models")).select_by_value("vendor/scribe")
        # Drawn anew before « Enregistrer » — another control saved, say —: the model chosen stays chosen (#948).
        browser.execute_script("window.__old = document.getElementById('transcription-models'); refresh()")
        wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById('transcription-models')"), 5)
        check("drawn anew before « Enregistrer »: the transcription model chosen in the service's list still chosen (#948)",
              browser.execute_script("return document.getElementById('transcription-models').value") == "vendor/scribe",
              browser.execute_script("return document.getElementById('transcription-models').value"))
        # « Avancé », folded by the user above, stays folded: the service's « Enregistrer » still there to save it (#948).
        folded = browser.execute_script("const t = document.getElementById('transcription-advanced'), s = document.getElementById('transcription-save');"
                                        " return [t.getAttribute('aria-expanded'), !!s && s.getClientRects().length > 0]")
        check("drawn anew before « Enregistrer »: « Avancé » left folded as the user folded it, the service's « Enregistrer » offered (#948)",
              folded == ["false", True], folded)
        # The key typed, not yet saved, still there to be saved with it (#948).
        typed = browser.execute_script("return document.getElementById('transcription-key').value")
        check("drawn anew before « Enregistrer »: the key typed still in its field", typed == "sk-stand-in-not-a-key", len(typed))
        # The stand-in is on this computer: no agreement asked, and it saves without one (#859); a host
        # elsewhere is agreed to above, under « Avancé ».
        asked = browser.execute_script("const a = document.getElementById('transcription-agreed'); return !!a && a.getClientRects().length > 0")
        check("OpenRouter's stand-in on this computer: no agreement asked to send the sound (#859)", not asked, asked)
        press(browser, "transcription-save")
        # A forge's machine held every program for seconds here, the save written 6.5 s after the press (#1931).
        saved = wait_for(browser, lambda b: f'transcription_provider = "{stand}"' in window.file.read_text(), 20)
        text = window.file.read_text()
        check("saved: OpenRouter's address, the model chosen in its list, the key never in the settings",
              saved and 'transcription_model = "vendor/scribe"' in text and "sk-stand-in" not in text, text)
        (WORK / "hearing-key").unlink(missing_ok=True)
        press(browser, "transcription-test")
        tested = wait_for(browser, lambda b: b.execute_script(said).startswith("Ça fonctionne\u00a0: un extrait audio de test a été transcrit"), 10)
        check("Tester, on the service chosen from the list, says it hears with each segment's times — the key the keyring kept given to it",
              tested and (WORK / "hearing-key").exists() and (WORK / "hearing-key").read_text() == "sk-stand-in-not-a-key", browser.execute_script(said))
        # Each cause its own sentence (D72); the raw text never, outside developer mode.
        code = WORK / "test-code"
        try:
            for cause, sentence in TEST_CAUSES + HEARING_CAUSES:
                free(browser, "transcription-test", f"a service, {cause}")
                code.write_text(cause)
                tester_click(browser, "transcription-test", f"a service, {cause}")
                held = wait_for(browser, lambda b: b.execute_script(said) == sentence, 10)
                check(f"Tester of a service, {cause}: its own sentence, what to do, no raw text", held, browser.execute_script(said))
                # A second test in flight once the sentence is read: the next case waits for it (#799).
                tester_click(browser, "transcription-test", f"a service, {cause} again")
            free(browser, "transcription-test", "a service, a code unknown")
            code.write_text("provider.of_a_later_version")
            tester_click(browser, "transcription-test", "a service, a code unknown")
            unknown = wait_for(browser, lambda b: b.execute_script(said).startswith("Le modèle ne répond pas"), 10)
            check("a code unknown is read as no code: today's sentence", unknown and "vérifiez l’adresse, le nom du modèle et la clé" in browser.execute_script(said), browser.execute_script(said))
        finally:
            code.unlink(missing_ok=True)
        # The same service failing a meeting (D283): refused, what to change is said; failing, to try later.
        failing = WORK / "fail-hearing"
        row = "return document.getElementById('making-step')?.textContent || ''"
        try:
            for at, (cause, sentence) in enumerate(HEARING_CAUSES):
                name = f"asked-{at}"
                session(meetings / name, now - dt.timedelta(hours=2 + at), 2, {"local.wav": 1000})
                failing.write_text(cause)
                browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
                wait_for(browser, lambda b, name=name: b.execute_script("return document.getElementById('meeting').dataset.name") == name, 10)
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", name)
                wanted = f"La transcription n’a pas pu être faite. L’audio est intact. {sentence}"
                told = wait_for(browser, lambda b, wanted=wanted: b.execute_script(row) == wanted, 15)
                check(f"a meeting its service fails, {cause}: the row says why and what to do (D283)", told, browser.execute_script(row))
                shot(browser, f"d283-{at}")
        finally:
            failing.unlink(missing_ok=True)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script("location.hash = '#/settings/listening'")
        kept = wait_for(browser, lambda b: b.find_elements(By.ID, "transcription-online") and b.find_element(By.ID, "transcription-online").is_selected()
                        and b.find_element(By.ID, "transcription-service").get_attribute("value") == "0"
                        and b.find_element(By.ID, "transcription-models").get_attribute("value") == "vendor/scribe", 5)
        check("drawn again: OpenRouter chosen, its model in its list", kept)
        # A model the service does not list — a new release, an id of its own —: typed by hand under
        # « Avancé », the address left empty, saved with the service chosen above, and read again.
        press(browser, "transcription-advanced")
        wait_for(browser, lambda b: b.find_element(By.ID, "transcription-model").is_displayed(), 3)
        # One save per setting (#860), as macOS's and GNOME's settings have it: « Avancé » unfolded shows one
        # « Enregistrer » and one agreement at most, and that one saves what the page shows — the address
        # left empty, the model typed or else the one chosen in the list.
        shown_of = ("return arguments[0].filter((id) => { const e = document.getElementById(id); return !!e && e.getClientRects().length > 0; })")
        saves, agreements = ["transcription-save", "transcription-own-save"], ["transcription-agreed", "transcription-own-agreed"]
        one = browser.execute_script(shown_of, saves)
        check("« Avancé » unfolded: one « Enregistrer » shown, one agreement at most (#860)",
              len(one) == 1 and len(browser.execute_script(shown_of, agreements)) <= 1, [one, browser.execute_script(shown_of, agreements)])
        if one:
            press(browser, one[0])
        kept = wait_for(browser, lambda b: 'transcription_model = "vendor/scribe"' in window.file.read_text(), 5)
        check("nothing typed under « Avancé »: that « Enregistrer » saves the service chosen above, the model chosen in its list (#860)",
              kept and 'transcription_model = "vendor/scribe"' in window.file.read_text() and f'transcription_provider = "{stand}"' in window.file.read_text(),
              (browser.execute_script(said), window.file.read_text()))
        check("« Avancé », its address left empty: the service chosen above shown standing in",
              browser.find_element(By.ID, "transcription-provider").get_attribute("placeholder") == stand,
              browser.find_element(By.ID, "transcription-provider").get_attribute("placeholder"))
        browser.find_element(By.ID, "transcription-model").send_keys("vendor/new-scribe")
        press(browser, "transcription-own-save")
        typed = wait_for(browser, lambda b: 'transcription_model = "vendor/new-scribe"' in window.file.read_text(), 5)
        text = window.file.read_text()
        check("a model typed by hand for the service chosen: saved with its address", typed and f'transcription_provider = "{stand}"' in text, text)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script("location.hash = '#/settings/listening'")
        reread = wait_for(browser, lambda b: b.find_elements(By.ID, "transcription-online") and b.find_element(By.ID, "transcription-online").is_selected()
                          and b.find_element(By.ID, "transcription-service").get_attribute("value") == "0"
                          and [s for _, s in offered(b, "transcription-models")] == ["New Scribe"], 5)
        check("read again: that service, the model typed said as people say it", reread, offered(browser, "transcription-models"))
        # In developer mode, the sentence and the program's last line, its name off.
        code.write_text(TEST_CAUSES[-1][0])
        try:
            before = browser.find_element(By.ID, "transcription-said")
            advanced_unfolded(browser)
            press(browser, "developer")
            WebDriverWait(browser, 5).until(staleness_of(before))
            free(browser, "transcription-test", "a service in developer mode")
            tester_click(browser, "transcription-test", "a service in developer mode")
            raw = wait_for(browser, lambda b: "raw words of the service" in b.execute_script(said), 10)
            told = browser.execute_script(said)
            check("Tester of a service in developer mode: the cause, then the raw line alone",
                  raw and told.startswith(TEST_CAUSES[-1][1]) and "kitokey-transcription:" not in told and "earlier line" not in told, told)
        finally:
            code.unlink(missing_ok=True)
        # This computer chosen back in Settings (D223): each step's service leaves the file, nothing else does.
        browser.execute_async_script("const done = arguments[arguments.length - 1];"
                                     " window.__TAURI__.core.invoke('minutes_saved', {provider: arguments[0], model: 'writer', key: null}).then(done, done)", stand)
        back = [browser.execute_async_script("const done = arguments[arguments.length - 1];"
                                              " window.__TAURI__.core.invoke('settings_saved', {change: {here: arguments[0]}}).then(() => done('saved'), (why) => done(String(why)))", job)
                 for job in ("transcribe", "write")]
        text = window.file.read_text()
        keys = {line.split("=")[0].strip() for line in text.splitlines() if "=" in line}
        check("this computer for both steps: no service nor its model left in the file; the rest left as it was",
              back == ["saved", "saved"] and 'engine = "service"' not in text and not keys & {"transcription_provider", "transcription_model", "minutes_provider", "minutes_model"}
              and {"sessions", "developer"} <= keys, [back, text])
    server.shutdown()


def example_tried(now: dt.datetime) -> None:
    """CR. D126: « Essayer sur un exemple » from the empty window. The example of the window's language, bundled
    with Kitokey, is placed as a meeting of its own — its two tracks, its title saying it is an example — and runs
    through the transcription and the minutes as any meeting does, its minutes following whatever Settings say
    follows a recording. Sent nowhere, a destination set up."""
    print("CR. an example tried from the empty window: placed, heard, written, sent nowhere (D126)")
    calls = WORK / "send-calls.jsonl"
    meetings = WORK / "example"
    meetings.mkdir()
    model = WORK / "example-model.bin"
    model.write_bytes(b"made up")
    exported = WORK / "example-export"
    exported.mkdir()
    # After a recording, the transcript alone: the example's minutes follow all the same. Written on this computer.
    # Each summary exported to a folder chosen: the example's never is.
    window = Window(meetings, "fr_FR.UTF-8", f'after = "transcript"\nmodel = "{model}"\nexport = "{exported}"\n'
                    'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "qwen3:8b"\n')
    with window as browser:
        # A destination set up, as a person does: the example is sent there all the same never.
        browser.execute_script("location.hash = '#/settings/sharing'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "destination-open"), 10)
        press(browser, "destination-open")
        browser.execute_script("document.getElementById('destination-kind-webhook').click()")
        for field, value in (("destination-name", "#équipe"), ("destination-address", "https://hook.example/made-up-9c21")):
            element = browser.find_element(By.ID, field)
            element.clear()
            element.send_keys(value)
        press(browser, "destination-add")
        set_up = wait_for(browser, lambda b: b.execute_script("return document.querySelectorAll('#destinations li').length") == 1, 10)
        check("one destination set up for this scenario", set_up)
        calls.unlink(missing_ok=True)
        browser.execute_script("location.hash = '#/'")
        shown = wait_for(browser, lambda b: b.find_element(By.ID, "empty-example").is_displayed(), 10)
        said = browser.execute_script("return document.getElementById('empty-example')?.textContent")
        check("no meeting yet: « Essayer sur un exemple » beside the button that records", shown and said == "Essayer sur un exemple", said)
        press(browser, "empty-example")
        opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/meeting/example-fr", 10)
        check("tried, its meeting's page opens", opened, browser.execute_script("return location.hash"))
        folder = meetings / "example-fr"
        placed = sorted(path.name for path in folder.iterdir()) if folder.is_dir() else []
        check("placed as a meeting of its own: its two tracks, its clock, its language, its title",
              {"session.json", "clock.jsonl", "local.flac", "remote.flac", "language", "title.txt"} <= set(placed), placed)
        written = wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('.card.minutes')")
                           and (folder / "minutes.md").is_file(), 20)
        check("heard, then written as any meeting — its minutes made though Settings say the transcript alone",
              written and (folder / "transcript.jsonl").is_file(),
              sorted(path.name for path in folder.iterdir()) if folder.is_dir() else [])
        heard = (WORK / "hearing-args").read_text() if (WORK / "hearing-args").exists() else ""
        check("its own folder heard, by the real step's program", str(folder) in heard, heard)
        # Read from the row, as a title is: the sidebar's narrow `.day` clips it from WebDriver's visible text.
        row_title = ("const r = [...document.querySelectorAll('#groups .session')].find(r => r.getAttribute('href').endsWith('/example-fr'));"
                     " return r ? r.querySelector('.day').textContent : null")
        listed = wait_for(browser, lambda b: b.execute_script(row_title) == "Exemple : point sur la version 2", 10)
        check("listed by its title, which says it is an example", listed, browser.execute_script(row_title))
        time.sleep(1)
        check("sent nowhere, a destination set up (D126)", not calls.exists(),
              calls.read_text() if calls.exists() else "")
        check("exported nowhere, a folder chosen for each summary: the example is no meeting of the user's (D126)",
              not any(exported.iterdir()), sorted(path.name for path in exported.iterdir()))
        # Its folder names no day: a date its actions name is read against the day it was tried (#1877).
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-11-20T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — demain\n\n## 3.\n\n- Rien\n")
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_element(By.ID, "meeting").is_displayed(), 5)
        browser.execute_script("location.hash = '#/meeting/example-fr'")
        offers = "const b = document.getElementById('dates-open'); return b && !b.hidden ? b.querySelector('.count')?.textContent : null"
        offered = wait_for(browser, lambda b: b.execute_script(offers) == "1", 10)
        check("its actions name one date: « Agenda 1 » in its bar (#1877)", offered, browser.execute_script(offers))
        if offered:
            press(browser, "dates-open")
            tried = json.loads((folder / "session.json").read_text())["started"][:10]
            against = "return document.getElementById('dates-day')?.value ?? null"
            read = wait_for(browser, lambda b: b.execute_script(against) == tried, 5)
            check("the date read against the day the example was tried (#1877)", read, [tried, browser.execute_script(against)])


def summary_sent(now: dt.datetime) -> None:
    """CL. D110, PDR-0007 §2–§6, posting/v1: a meeting's summary sent to a destination set up in Settings, on the
    user's gesture each time. No « Envoyer… » without a destination or without a summary; a confidential meeting's
    sends are CN's (D119). Before a destination's first send the page says what leaves and where — its name, never its address —;
    the next goes at once. kitokey-send is started with the meeting's folder and the destination's kind, the address
    and the meeting's name on its input only. Each outcome is said on the page with what to do; the address appears
    nowhere. A send is recorded and listed, kept when the meeting is renamed; marked confidential after, the switch
    says where the summary already went. Addresses here are made up; kitokey-send is played (it refuses this
    computer's addresses by design: its own tests post to a local server)."""
    print("CL. a summary sent to a destination on the user's gesture: offered only when it may be, what leaves said first, each outcome said (D110)")
    calls = WORK / "send-calls.jsonl"
    calls.unlink(missing_ok=True)
    meetings = WORK / "sending"
    written, secret_one, unwritten = (meetings / name for name in ("2026-11-20_09-00", "2026-11-20_10-00", "2026-11-20_11-00"))
    for folder in (written, secret_one, unwritten):
        session(folder, now - dt.timedelta(days=3), 30, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    for folder in (written, secret_one):
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-11-20T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
    (secret_one / "confidential").write_text("")
    secret = "made-up-secret-9c21"
    destinations = [("discord", "#équipe", f"https://discord.example/api/webhooks/1/{secret}"),
                    ("webhook", "#parti", f"https://gone.example/hook/{secret}"),
                    ("slack", "#occupé", f"https://busy.example/services/T0/B0/{secret}"),
                    ("webhook", "#horsligne", f"https://offline.example/hook/{secret}"),
                    ("webhook", "#muet", f"https://silent.example/hook/{secret}"),
                    ("webhook", "#saturé", f"https://later.example/hook/{secret}")]
    offered = "return !!document.getElementById('send-open')"
    window = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\n')
    with window as browser:
        def page(folder):
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            return wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed()
                            and b.execute_script("return !!document.querySelector('.card.minutes')"), 10)
        page(written)
        check("no destination set up: the summary offers no « Envoyer… » (PDR-0007 §2)",
              not browser.execute_script(offered), browser.execute_script(offered))
        # The destinations, set up as a person does: in Settings, each address judged then kept in the keyring.
        browser.execute_script("location.hash = '#/settings/sharing'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "destination-open"), 10)
        press(browser, "destination-open")
        rows = "return document.querySelectorAll('#destinations li').length"
        for kind, name, address in destinations:
            browser.execute_script("document.getElementById(arguments[0]).click()", f"destination-kind-{kind}")
            for field, value in (("destination-name", name), ("destination-address", address)):
                element = browser.find_element(By.ID, field)
                element.clear()
                element.send_keys(value)
            had = browser.execute_script(rows)
            press(browser, "destination-add")
            wait_for(browser, lambda b: b.execute_script(rows) == had + 1, 10)
        check("six destinations set up for this scenario", browser.execute_script(rows) == 6, browser.execute_script(rows))
        kept_marks = browser.execute_script("return [...document.querySelectorAll('#destinations li')].map(e => e.querySelector('img')?.getAttribute('src') ?? (e.querySelector('svg') ? 'icon' : null))")
        check("Settings list each destination with its kind's mark: Discord's own, the others an icon of the page's (#1238)",
              kept_marks == ["brands/discord-symbol.svg", "icon", "icon", "icon", "icon", "icon"], kept_marks)
        calls.unlink(missing_ok=True)
        page(secret_one)
        check("a confidential meeting offers « Envoyer… » too, each send asked again (PDR-0007 §4 amended, D119; CN)", browser.execute_script(offered), browser.execute_script(offered))
        page(unwritten)
        check("a meeting without its summary offers no send", not browser.execute_script(offered), browser.execute_script(offered))
        page(written)
        check("a summary, destinations set up, not confidential: « Envoyer… » among its actions",
              browser.execute_script(offered) and browser.execute_script(
                  "return !!document.getElementById('send-open').closest('.minutes-actions')"), browser.execute_script(offered))
        # Several destinations: « Envoyer… » names none of them (#1239, marc) — the panel does; a name only when there is one.
        several = browser.execute_script("const tip = (e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/[ \\t\\n\\r]+/g, ' ').trim() : null; }; const b = document.getElementById('send-open'); return b ? [b.getAttribute('aria-label'), tip(b), b.hasAttribute('title')] : null")
        check("six destinations: « Envoyer… » keeps its name and tooltip, naming none of them (#1239)", several == ["Envoyer…", "Envoyer…", False], several)
        # By keyboard alone: the button reached and pressed by Enter, the panel's first destination focused.
        browser.execute_script("document.getElementById('send-open').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        listed = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#send-panel button.send-to"), 5)
        names = browser.execute_script("return [...document.querySelectorAll('#send-panel button.send-to')].map(b => b.textContent)") if listed else []
        # Each destination with its kind's mark (#1238): Discord's own, the others an icon of the page's — in the panel and in Settings.
        marks = "return [...document.querySelectorAll(arguments[0])].map(e => e.querySelector('img')?.getAttribute('src') ?? (e.querySelector('svg') ? 'icon' : null))"
        check("the panel shows each destination's mark: Discord's own, the others an icon of the page's (#1238)",
              listed and browser.execute_script(marks, "#send-panel button.send-to") == ["brands/discord-symbol.svg", "icon", "icon", "icon", "icon", "icon"],
              browser.execute_script(marks, "#send-panel button.send-to") if listed else None)
        check("the panel offers each destination by its name, « Envoyer à « #équipe » », by keyboard alone",
              names[:1] == ["Envoyer à «\xa0#équipe\xa0»"] and len(names) == 6
              and browser.execute_script("return document.activeElement.classList.contains('send-to')"), names)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        closed = wait_for(browser, lambda b: not b.find_elements(By.ID, "send-panel"), 5)
        check("Escape closes the panel, nothing sent, the focus back on « Envoyer… »",
              closed and not calls.exists() and browser.execute_script("return document.activeElement.id") == "send-open",
              browser.execute_script("return document.activeElement.id"))

        described = []

        def send(name, confirm=True):
            press(browser, "send-open")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#send-panel button.send-to"), 5)
            browser.execute_script("[...document.querySelectorAll('#send-panel button.send-to')].find(b => b.dataset.destination === arguments[0]).click()", name)
            said_now = "return document.getElementById('send-said')?.textContent ?? ''"
            wait_for(browser, lambda b: b.find_elements(By.ID, "send-notice") or b.execute_script(said_now), 5)
            shown = browser.find_element(By.ID, "send-notice").text if browser.find_elements(By.ID, "send-notice") else None
            if shown is not None:
                described.append(browser.execute_script("const c = document.getElementById('send-confirm');"
                                                        " return [c.getAttribute('aria-describedby'), document.getElementById(c.getAttribute('aria-describedby'))?.textContent]"))
            if shown is not None and confirm:
                press(browser, "send-confirm")
            if confirm:
                # Its outcome, not « Envoi vers … », which is said while kitokey-send runs.
                wait_for(browser, lambda b: b.execute_script(said_now) and not b.execute_script(said_now).endswith("…"), 15)
            return shown

        first = send("#équipe")
        check("before a destination's first send, the page says what leaves and where: its name, never its address (PDR-0007 §3)",
              first is not None and "#équipe" in first and "compte rendu" in first and "transcription" in first and "son" in first
              and secret not in first and "discord.example" not in first, first)
        check("and that a summary sent cannot be taken back (PDR-0007, expected behaviour, step 3)",
              first is not None and "ne peut pas être repris" in first, first)
        check("« Envoyer » is described by the notice: a screen reader says what leaves before it is pressed",
              described[:1] and described[0][0] == "send-notice" and "ne peut pas être repris" in (described[0][1] or ""), described)
        # Selenium's text gives U+00A0 as a space: each read below compares with spaces.
        # Said once (#1252): the send listed under the summary is the line the eye reads; the outcome still told to a
        # screen reader by its status, never shown a second time above that same line.
        said = browser.execute_script("return document.getElementById('send-said')?.textContent ?? ''")
        check("sent: told to a screen reader by its status, the destination by its name", said.replace("\xa0", " ").startswith("Envoyé à « #équipe »"), said)
        # innerText keeps a line clipped for screen readers alone (.unseen): that one is not shown, and is set aside.
        shown_lines = browser.execute_script(
            "const card = document.querySelector('#meeting .card.minutes'); if (!card) return null;"
            "const unseen = [...card.querySelectorAll('.unseen')].map(e => e.textContent);"
            "return card.innerText.split('\\n').filter(l => { const at = unseen.indexOf(l); if (at < 0) return true; unseen.splice(at, 1); return false; })"
            ".filter(l => l.replace(/\\u00a0/g, ' ').startsWith('Envoyé à « #équipe »'))")
        check("sent and listed: the send shown once, its line in the list — never its notice above it too (#1252)", len(shown_lines) == 1, shown_lines)
        made = [json.loads(line) for line in calls.read_text().splitlines()] if calls.exists() else []
        check("kitokey-send started with the meeting's folder and --kind discord; the address and the name on its input only (posting/v1)",
              len(made) == 1 and made[0]["args"][0].endswith(written.name) and made[0]["args"][1:] == ["--kind", "discord"]
              and json.loads(made[0]["input"]).get("address", "").endswith(secret) and "name" in json.loads(made[0]["input"])
              and all(secret not in arg for arg in made[0]["args"]), made)
        again = send("#équipe")
        check("the next send to that destination goes at once, its gesture still asked: no notice again",
              again is None and len(calls.read_text().splitlines()) == 2, again)
        for name, words_said in (("#parti", "configurez"), ("#occupé", "30 s"), ("#saturé", "Réessayez plus tard"),
                                 ("#horsligne", "connexion"), ("#muet", "regardez dans le canal")):
            send(name)
            said = browser.find_element(By.ID, "send-said").text
            check(f"{name}: the outcome said with what to do (posting/v1)", words_said in said.replace("\xa0", " ") and secret not in said, said)
        saturated = browser.execute_script("return [...document.querySelectorAll('#send-last p')].map(p => p.textContent).find(s => s.includes('#saturé')) ?? ''")
        check("busy with no delay given: no delay made up", "plus tard" in saturated and " s." not in saturated.replace("\xa0", " "), saturated)
        # The page drawn again — as when the window comes back after a look in the channel: each failure still said,
        # from the record, « perhaps arrived » first of all.
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "send-said"), 10)
        page(written)
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('send-last')?.childElementCount") == 5, 10)
        again_said = [s.replace("\xa0", " ") for s in browser.execute_script("return [...document.querySelectorAll('#send-last p')].map(p => p.textContent)")]
        check("drawn again, each destination's last failed send still said, from the record: « #muet » may have arrived",
              len(again_said) == 5 and any("« #muet »" in s and "regardez dans le canal" in s for s in again_said)
              and any("« #saturé »" in s and "Réessayez plus tard" in s for s in again_said)
              and not any("#équipe" in s for s in again_said), again_said)
        # The record made unwritable (its file written beside first: a folder there): a send that left is said sent
        # all the same, never « could not leave », which would have it sent twice. Not recorded, so not listed.
        record = Path(window.env["XDG_CONFIG_HOME"]) / "kitokey" / "sends.json"
        beside = record.with_suffix(".json.part")
        beside.mkdir()
        try:
            send("#équipe")
            said = browser.find_element(By.ID, "send-said").text.replace("\xa0", " ")
            check("the record unwritable: a send that left is still said sent, never « n'a pas pu partir »",
                  said.startswith("Envoyé à « #équipe »") and len(calls.read_text().splitlines()) == 8, said)
        finally:
            beside.rmdir()
        page_text = browser.execute_script("return document.body.innerText")
        check("the address appears nowhere on the page", secret not in page_text, "")
        listed = "return [...document.querySelectorAll('#sends li')].map(li => li.textContent)"
        sends = browser.execute_script(listed)
        check("each send recorded and listed on the page: « Envoyé à « #équipe » », twice; a failure not listed",
              len(sends) == 2 and all("#équipe" in s for s in sends), sends)
        # Renamed: the folder keeps its name, so the record stays (title.txt, session-audio).
        browser.execute_script("return window.__TAURI__.core.invoke('title_saved', {name: arguments[0], title: 'Point budget'})", written.name)
        page(written)
        check("renamed, the meeting keeps its sends", len(browser.execute_script(listed)) == 2, browser.execute_script(listed))
        # Removed, then set up again under its name with another address: what was agreed to was the first address (#1161).
        browser.execute_script("window.__TAURI__.core.invoke('destination_forgotten', {name: '#équipe'})"
                               ".then(() => window.__TAURI__.core.invoke('destination_added', {kind: 'discord', name: '#équipe', address: arguments[0]}))"
                               ".then(() => { window.set_up_again = true; })", f"https://discord.example/api/webhooks/2/{secret}")
        wait_for(browser, lambda b: b.execute_script("return window.set_up_again === true"), 10)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "send-open"), 10)
        page(written)
        anew = send("#équipe")
        check("a destination set up again under the same name with another address: its first send says what leaves and where, again (#1161)",
              anew is not None and "#équipe" in anew, anew)
        after = send("#équipe")
        check("sent to once, the next goes at once (#1161)", after is None, after)
        # Marked confidential after: the switch says where the summary already went; no send offered.
        browser.find_element(By.ID, "confidential-switch").click()
        tip = "return document.getElementById('confidential-left-tip')?.textContent ?? ''"
        wait_for(browser, lambda b: "#équipe" in b.execute_script(tip), 10)
        left = browser.execute_script(tip)
        check("marked confidential after a send: the switch says where the summary already went (PDR-0007 §4)",
              "le compte rendu à « #équipe »" in left.replace("\xa0", " "), left)
        check("and still offers « Envoyer… », its sends asked again (D119; CN)", wait_for(browser, lambda b: b.execute_script(offered), 5), browser.execute_script(offered))
    logged = [str(f) for f in (WORK / "state").rglob("*") if f.is_file() and secret in f.read_text(errors="ignore")]
    check("the address in no log nor state file of Kitokey (ADR-0007, PDR-0007 §1)", logged == [], logged)


def destinations_kept(now: dt.datetime) -> None:
    """CK. D110, PDR-0007 §1 and §6: Settings keeps the destinations a summary can be sent to — a kind, a
    name, the address pasted. The address is judged by kitokey-send --check, given on its input and never
    as an argument; refused (not https:, or this computer), it is said and nothing is kept; checked, it
    goes to the keyring and is never shown whole again — its host and the end of its path — nor written
    in the settings' file. Forgotten, the destination is gone. Addresses here are made up."""
    print("CK. Settings: a destination added, its address judged then kept in the keyring, never shown whole; forgotten (D110)")
    calls = WORK / "send-calls.jsonl"
    calls.unlink(missing_ok=True)
    meetings = WORK / "destinations"
    meetings.mkdir(exist_ok=True)
    secret = "made-up-secret-7f3a"
    good = f"https://hooks.example/services/T00/B00/{secret}"
    window = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\n')
    with window as browser:
        browser.execute_script("location.hash = '#/settings/sharing'")
        drawn = wait_for(browser, lambda b: b.find_elements(By.ID, "destination-open"), 10)
        # A part of « Partage », its tab: the channels moved there (D123, criterion 1).
        card = ("const b = document.getElementById('destination-open'); const p = b && b.closest('.sending'); const c = b && b.closest('section.card');"
                " return p && c ? [c.querySelector('h2').textContent, p.querySelector('h3').textContent] : null")
        check("Settings offer, in « Partage », a part where a destination is added (D110, D123)",
              drawn and browser.execute_script(card) == ["Partage", "Envoi des comptes rendus"],
              browser.execute_script(card) if drawn else None)
        # Folded at first, no address asked (E5); unfolded by its button (ARIA APG Disclosure), the focus in its first field.
        folded = ("const o = document.getElementById('destination-open'), a = document.getElementById('destination-address');"
                  " return [o.getAttribute('aria-expanded'), o.getAttribute('aria-controls'), a.getClientRects().length > 0, document.activeElement.id]")
        before = browser.execute_script(folded) if drawn else None
        if drawn:
            # For an eye (lina's): the part as first seen, folded — the group's heading, the rule, its own
            # heading, the list and the closed button — at the two widths, in both looks.
            group = "document.getElementById('destination-open').closest('section.card')"
            # At 420 px the group is taller than 800 px: a taller window, for the heading and the button in one image.
            for width, height in ((1100, 800), (420, 1040)):
                browser.set_window_size(width, height)
                browser.execute_script(f"{group}.scrollIntoView({{block: 'start'}})")
                print("        folded part, its group's box and the button's (top, bottom) at", width, "px:",
                      browser.execute_script(f"const g = {group}.getBoundingClientRect(), o = document.getElementById('destination-open').getBoundingClientRect();"
                                             " return [[Math.round(g.top), Math.round(g.bottom)], [Math.round(o.top), Math.round(o.bottom)], innerHeight]"))
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d110-destinations-folded-fr-{width}-{theme}", theme)
            browser.set_window_size(1100, 800)
            # Back across 840 px the page is drawn again (#777): pressed during that drawing, a click starts nothing.
            wait_for(browser, lambda b: b.execute_script("return placesPending.size === 0 && !!document.getElementById('destination-open')"), 10)
            press(browser, "destination-open")
        opened = drawn and wait_for(browser, lambda b: b.execute_script(folded)[0] == "true", 5)
        after = browser.execute_script(folded) if drawn else None
        check("folded at first, no address shown; « Ajouter une destination » unfolds it, the focus in its first field (E5, ARIA APG)",
              before is not None and before[:3] == ["false", "destination-adding", False]
              and opened and after == ["true", "destination-adding", True, "destination-kind-webhook"], (before, after))
        # The kind a tile each (#1238), as the desktop's choices of a kind are: Discord its own mark, unaltered; Webhook and
        # Slack an icon of the page's, Slack's mark not cleared for an app (its Brand Terms) — its name in words.
        tiles = browser.execute_script(
            "return [...document.querySelectorAll('#destination-adding [role=radiogroup] .tile')].map(t => [t.querySelector('input')?.value,"
            " t.textContent.trim(), t.querySelector('img')?.getAttribute('src') ?? null, !!t.querySelector('svg')])") if drawn else None
        check("the kind of a destination three tiles: Webhook and Slack with an icon of the page's, Discord with its own mark (#1238)",
              tiles == [["webhook", "Webhook", None, True], ["discord", "Discord", "brands/discord-symbol.svg", False], ["slack", "Slack", None, True]], tiles)
        rows = "return [...document.querySelectorAll('#destinations li')].map(li => li.innerText)"
        check("none yet: the card says so", drawn and browser.execute_script(rows) == []
              and "Aucune destination" in browser.find_element(By.ID, "destinations-said").text, browser.execute_script(rows) if drawn else None)

        def add(kind, name, address):
            browser.execute_script("document.getElementById(arguments[0]).click()", f"destination-kind-{kind}")
            for field, value in (("destination-name", name), ("destination-address", address)):
                element = browser.find_element(By.ID, field)
                element.clear()
                element.send_keys(value)
            press(browser, "destination-add")

        if drawn:
            add("webhook", "#équipe", "http://hooks.example/plain")
            said = wait_for(browser, lambda b: "https" in b.find_element(By.ID, "destination-said").text, 10)
            check("an address not https: is refused, said why, nothing kept (PDR-0007 §6)",
                  said and browser.execute_script(rows) == [], browser.find_element(By.ID, "destination-said").text)
            add("slack", "#équipe", good)
            kept = wait_for(browser, lambda b: len(b.execute_script(rows)) == 1, 10)
            row = browser.execute_script(rows)[0] if kept else ""
            check("checked, the destination is listed: its name, its kind, its address as its host and the end of its path",
                  kept and "#équipe" in row and "Slack" in row and "hooks.example" in row and secret not in row and secret[-4:] in row, row)
            check("the address field is emptied once kept", browser.find_element(By.ID, "destination-address").get_attribute("value") == "")
            # Said once the page is drawn again, by its name, never its address (#1333's rewrite of the announcement, nora's m10).
            added = wait_for(browser, lambda b: b.execute_script("return document.getElementById('destination-said')?.textContent") == "Destination #équipe ajoutée.", 5)
            check("kept: « Destination #équipe ajoutée. » said under the form, never the address",
                  added and secret not in browser.execute_script("return document.getElementById('destination-said')?.textContent ?? ''"),
                  browser.execute_script("return document.getElementById('destination-said')?.textContent"))
            # For an eye (lina's): the card with one destination, at the two widths, in both looks.
            for width in (1100, 420):
                browser.set_window_size(width, 800)
                browser.execute_script("document.getElementById('destination-add').scrollIntoView({block: 'center'})")
                for theme in ("light", "dark"):
                    shot_themed(browser, f"d110-destinations-fr-{width}-{theme}", theme)
            browser.set_window_size(1100, 800)
            check("the address is never written in the settings' file (PDR-0007 §1)",
                  window.file.exists() and secret not in window.file.read_text() and "#équipe" in window.file.read_text())
            judged = [json.loads(line) for line in calls.read_text().splitlines()] if calls.exists() else []
            check("each address judged by kitokey-send --check, the address on its input, never among its arguments",
                  len(judged) == 2 and all(call["args"] == ["--check"] and secret not in " ".join(call["args"]) for call in judged)
                  and json.loads(judged[1]["input"])["address"] == good, [call["args"] for call in judged])
            # A second destination under a name already kept: said, and refused before any address is judged.
            # Back across 840 px the page is drawn again (#777): the form is filled once that drawing is done.
            wait_for(browser, lambda b: b.execute_script("return placesPending.size === 0 && !!document.getElementById('destination-kind-webhook')"), 10)
            add("discord", "#équipe", good.replace("T00", "T01"))
            # Read by script: a destination kept by mistake draws the card again, and a node held would be stale.
            said_now = "return document.getElementById('destination-said')?.textContent ?? null"
            taken = wait_for(browser, lambda b: "déjà ce nom" in (b.execute_script(said_now) or ""), 10)
            judged_again = len(calls.read_text().splitlines()) if calls.exists() else 0
            check("a name already kept is refused, said, nothing judged nor kept",
                  taken and len(browser.execute_script(rows)) == 1 and judged_again == 2,
                  (browser.execute_script(said_now), browser.execute_script(rows), judged_again))
            # Back across 840 px, the page is drawn again (#777): pressed while that drawing runs, the
            # click lands on a button being replaced and starts nothing (the run at b4321a4) — waited for.
            settled = wait_for(browser, lambda b: b.execute_script("return placesPending.size === 0 && !!document.getElementById('destination-forget-0')"), 10)
            forgetting = browser.execute_script("const b = document.getElementById('destination-forget-0'); return b ? [b.textContent, b.disabled] : null"), settled
            press(browser, "destination-forget-0")
            gone = wait_for(browser, lambda b: b.execute_script(rows) == [], 10)
            check("forgotten, the destination is gone from the page", gone, (forgetting, browser.execute_script(rows), browser.find_element(By.ID, "destinations-said").text))
            check("forgotten, the destination is gone from the settings' file", "#équipe" not in window.file.read_text(),
                  [line for line in window.file.read_text().splitlines() if "destination" in line or "équipe" in line])


def key_kept_to_its_host(now: dt.datetime) -> None:
    """CB. #964: a key typed in Settings leaves only for what it was typed for. Typed for a service,
    another service chosen, or under « Avancé » an address on another host: its field is empty and
    nothing asks or saves with it there; back to the service, the key typed for it is back. Saved, it
    is no longer kept in the page (#963). Values never printed: what is checked says only whether."""
    print("CB. Settings: a key typed for a service never leaves for another service or another host (#964)")
    zero, hears, own = "sk-typed-for-zero", "sk-hears-for-zero", "sk-typed-for-b"
    asked = []

    # Two stand-ins, two hosts (their ports): A stands in for every service, B is an address of one's own.
    def stand_in(name):
        class Service(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                asked.append([name, (self.headers.get("authorization") or "").removeprefix("Bearer ")])
                body = {"data": [{"id": "vendor/model"}]} if "models" in self.path else {"data": {"label": "stand-in"}}
                raw = json.dumps(body).encode()
                self.send_response(200)
                self.send_header("content-length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

            def log_message(self, *_):
                pass
        return Service

    servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), stand_in(name)) for name in ("A", "B")]
    for server in servers:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    a, b = (f"http://127.0.0.1:{server.server_address[1]}/api/v1" for server in servers)
    meetings = WORK / "key-host"
    meetings.mkdir(exist_ok=True)
    window = Window(meetings, "fr_FR.UTF-8")
    window.env.update(KITOKEY_ONLINE=a, KITOKEY_HEARING=a)
    # Each key the page hands the shell, by the command that takes it: compared in the page, never printed.
    spied = ("const real = window.__TAURI__.core; window.keysSent = [];"
             " window.__TAURI__.core = { ...real, invoke: (cmd, args, ...rest) => {"
             " if (['minutes_models', 'minutes_saved', 'transcription_models', 'transcription_saved'].includes(cmd)) window.keysSent.push([cmd, args?.key ?? null]);"
             " return real.invoke(cmd, args, ...rest); } }")
    sent = "return window.keysSent.filter(([cmd, key]) => cmd === arguments[0]).map(([cmd, key]) => key === arguments[1])"
    value = "return document.getElementById(arguments[0]).value === arguments[1]"
    address_to = "const a = document.getElementById(arguments[0]); a.value = arguments[1]; a.dispatchEvent(new Event('input'))"
    try:
        with window as browser:
            browser.find_element(By.ID, "settings-link").click()
            wait_for(browser, lambda b_: b_.find_elements(By.ID, "engine-cards-write") and b_.find_elements(By.ID, "transcription-online"), 10)
            browser.execute_script(spied)
            # (1) The summary: typed for service 0, service 1 chosen.
            press(browser, "minutes-online")
            wait_for(browser, lambda b_: b_.find_element(By.ID, "minutes-key").is_displayed(), 5)
            choose(browser, "minutes-service", "0")
            browser.find_element(By.ID, "minutes-key").send_keys(zero)
            choose(browser, "minutes-service", "1")
            empty = browser.execute_script(value, "minutes-key", "")
            del asked[:]
            press(browser, "minutes-key-test")
            heard = wait_for(browser, lambda b_: len(asked) > 0, 10)
            check("the summary: a key typed for one service, another chosen: its field empty, « Vérifier la clé » sends it nothing typed for the first (#964)",
                  empty and heard and not any(key == zero for _, key in asked) and browser.execute_script(sent, "minutes_models", zero) == [False],
                  [empty, heard, [key == zero for _, key in asked]])
            choose(browser, "minutes-service", "0")
            check("the summary: back to the first service, the key typed for it is back (#964)", browser.execute_script(value, "minutes-key", zero))
            # (3) « Avancé »: an address of one's own on another host. Each sequence reads its own gestures alone.
            browser.execute_script("window.keysSent = []")
            press(browser, "minutes-advanced")
            wait_for(browser, lambda b_: b_.find_element(By.ID, "minutes-address").is_displayed(), 3)
            browser.execute_script(address_to, "minutes-address", b)
            other = browser.execute_script(value, "minutes-key", "")
            # A key typed for B, « Avancé » unfolded: « Vérifier la clé » asks the service, with the service's key alone (#964).
            browser.find_element(By.ID, "minutes-key").send_keys(own)
            del asked[:]
            press(browser, "minutes-key-test")
            heard = wait_for(browser, lambda b_: len(asked) > 0, 10)
            check("the summary's « Avancé » on another host, a key typed for it: « Vérifier la clé » sends the service nothing typed for that host (#964)",
                  heard and not any(key == own for _, key in asked) and browser.execute_script(sent, "minutes_models", own) == [False],
                  [heard, [key == own for _, key in asked]])
            browser.execute_script(address_to, "minutes-address", "")
            back = browser.execute_script(value, "minutes-key", zero)
            browser.execute_script(address_to, "minutes-address", a.replace("/api/v1", "/v1"))
            same = browser.execute_script(value, "minutes-key", zero)
            check("the summary's « Avancé »: an address on another host, its key field empty; empty again, or on the service's host, the key typed for it back (#964)",
                  other and back and same, [other, back, same])
            browser.execute_script(address_to, "minutes-address", b)
            browser.find_element(By.ID, "minutes-model").send_keys("vendor/model")
            browser.execute_script("window.__old = document.getElementById('minutes-key'); document.getElementById('minutes-own-save').click()")
            saved = wait_for(browser, lambda b_: f'minutes_provider = "{b}"' in window.file.read_text(), 5)
            check("the summary's « Avancé », saved for another host: no key typed for the service handed with it (#964)",
                  saved and browser.execute_script(sent, "minutes_saved", zero) == [False] and zero not in window.file.read_text(),
                  [saved, browser.execute_script(sent, "minutes_saved", zero)])
            # « Avancé » folded over the address saved on B: the field is the service's, its key back (#963).
            wait_for(browser, lambda b_: b_.execute_script("return !window.__old.isConnected && !!document.getElementById('minutes-key')"), 5)
            choose(browser, "minutes-service", "0")
            press(browser, "minutes-advanced")
            wait_for(browser, lambda b_: not b_.find_element(By.ID, "minutes-address").is_displayed(), 3)
            folded = browser.execute_script("return [document.getElementById('minutes-address').value === arguments[0], document.getElementById('minutes-key').value === arguments[1]]", b, zero)
            check("the summary's « Avancé » folded over an address saved on another host: the key field is the service's, its key typed back (#963)",
                  folded == [True, True], folded)
            # Saved for the service: no longer kept in the page; the field says a key is kept (#963).
            press(browser, "minutes-key-test")
            listed = wait_for(browser, lambda b_: b_.find_element(By.ID, "minutes-models").is_displayed(), 10)
            # Unfolded again on B, a key typed for B: the service's « Enregistrer » is not offered there (#968);
            # folded, it saves the service's key alone (#964).
            press(browser, "minutes-advanced")
            wait_for(browser, lambda b_: b_.find_element(By.ID, "minutes-address").is_displayed(), 3)
            browser.find_element(By.ID, "minutes-key").send_keys(own)
            offered = browser.execute_script("const s = document.getElementById('minutes-online-save'); return s.getClientRects().length > 0")
            check("the summary's « Avancé » unfolded on another host: the service's « Enregistrer » not offered (#968)", not offered)
            press(browser, "minutes-advanced")
            wait_for(browser, lambda b_: not b_.find_element(By.ID, "minutes-address").is_displayed(), 3)
            browser.execute_script("window.__old = document.getElementById('minutes-key')")
            press(browser, "minutes-online-save")
            wait_for(browser, lambda b_: f'minutes_provider = "{a}"' in window.file.read_text(), 5)
            handed = browser.execute_script(sent, "minutes_saved", zero)[-1:] == [True] and browser.execute_script(sent, "minutes_saved", own)[-1:] == [False]
            check("the summary's service saved, « Avancé » unfolded on another host with a key typed for it: the service's key handed, nothing typed for that host (#964)",
                  handed and own not in window.file.read_text(), handed)
            wait_for(browser, lambda b_: b_.execute_script("return !window.__old.isConnected && !!document.getElementById('minutes-key')"), 5)
            forgotten = browser.execute_script(value, "minutes-key", "")
            check("the summary, saved with its key: drawn anew, the key no longer in its field (#963)",
                  listed and forgotten and browser.execute_script(sent, "minutes_saved", zero)[-1:] == [True], [listed, forgotten])
            # (2) The transcription: a key typed for its service.
            press(browser, "transcription-online")
            wait_for(browser, lambda b_: b_.find_element(By.ID, "transcription-key").is_displayed(), 5)
            browser.find_element(By.ID, "transcription-key").send_keys(hears)
            # Saved for the service with its key, then drawn anew: no longer kept in the page (#963, ines' S7).
            press(browser, "transcription-key-test")
            wait_for(browser, lambda b_: b_.find_element(By.ID, "transcription-models").is_displayed(), 10)
            press(browser, "transcription-save")
            saved = wait_for(browser, lambda b_: f'transcription_provider = "{a}"' in window.file.read_text(), 5)
            browser.execute_script("window.__old = document.getElementById('transcription-key'); refresh()")
            wait_for(browser, lambda b_: b_.execute_script("return !window.__old.isConnected && !!document.getElementById('transcription-key')"), 5)
            forgotten = browser.execute_script(value, "transcription-key", "")
            check("the transcription, saved with its key: drawn anew, the key no longer in its field (#963)",
                  saved and forgotten and browser.execute_script(sent, "transcription_saved", hears) == [True] and hears not in window.file.read_text(),
                  [saved, forgotten])
            # Its « Avancé »: an address of one's own on another host, saved there: nothing typed for the service handed with it.
            # A key typed for the service again, not saved: the one that could leave for the other host (ines' S5).
            browser.execute_script("window.keysSent = []")
            browser.find_element(By.ID, "transcription-key").send_keys(hears)
            press(browser, "transcription-advanced")
            wait_for(browser, lambda b_: b_.find_element(By.ID, "transcription-provider").is_displayed(), 3)
            browser.execute_script(address_to, "transcription-provider", b)
            other = browser.execute_script(value, "transcription-key", "")
            browser.find_element(By.ID, "transcription-key").send_keys(own)
            del asked[:]
            press(browser, "transcription-key-test")
            heard = wait_for(browser, lambda b_: len(asked) > 0, 10)
            check("the transcription's « Avancé » on another host, a key typed for it: « Vérifier la clé » sends the service nothing typed for that host (#964)",
                  heard and not any(key == own for _, key in asked) and browser.execute_script(sent, "transcription_models", own) == [False],
                  [heard, [key == own for _, key in asked]])
            browser.find_element(By.ID, "transcription-model").send_keys("whisper-1")
            browser.execute_script("document.getElementById('transcription-own-save').click()")
            saved = wait_for(browser, lambda b_: f'transcription_provider = "{b}"' in window.file.read_text(), 5)
            check("the transcription's « Avancé », an address on another host: its key field empty, saved with no key typed for the service (#964)",
                  other and saved and browser.execute_script(sent, "transcription_saved", hears) == [False] and hears not in window.file.read_text(),
                  [other, saved, browser.execute_script(sent, "transcription_saved", hears)])
    finally:
        for server in servers:
            server.shutdown()
