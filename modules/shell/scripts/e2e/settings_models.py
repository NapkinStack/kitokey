"""The window's e2e: the minutes' model chosen in two steps (D224)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import json
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, shot, shot_themed
from e2e.page import choose, model_said, press, readings_held, readings_released, typed
from e2e.report import check
from e2e.standins import LLM_MODEL, MINUTES_MODELS, OTHER_MODEL, REGISTRY, SMALLER_MODEL, WORK, own_engine
from e2e.window import Window, wait_for

DIALOG = """
    const d = document.querySelector('dialog.model-choice[open]'); if (!d) return null;
    const seen = (e) => !!e && e.checkVisibility();
    const text = (e) => (seen(e) ? e.innerText.replace(/\\s+/g, ' ').trim() : null);
    const rows = [...d.querySelectorAll('.models > *')], group = d.querySelector('[role=radiogroup]');
    return { named: [document.getElementById(d.getAttribute('aria-labelledby'))?.innerText, group.ariaLabel, ...[...d.querySelectorAll('.steps [aria-current=step]')].map(text)],
      scrolls: group.scrollHeight > group.clientHeight && group.clientHeight <= innerHeight / 2 + 1, title: text(d.querySelector('h2')), steps: text(d.querySelector('.steps')), focus: document.activeElement?.value ?? document.activeElement?.id,
      ids: rows.map((r) => r.querySelector('input').value), names: rows.map((r) => (r.querySelector('.title') ?? r.querySelector('.name')).firstChild.textContent.trim()),
      checked: rows.filter((r) => r.querySelector('input').checked).map((r) => r.querySelector('input').value),
      facts: rows.map((r) => [...r.querySelectorAll('.facts > .says')].map(text)), chips: rows.map((r) => [...r.querySelectorAll('.chip')].map(text)),
      buttons: [...d.querySelectorAll('.actions button')].filter(seen).map(text), use: !d.querySelector('#model-choice-use').disabled, said: text(d) };"""


def minutes_model_cards(now: dt.datetime) -> None:
    """DZ. D224, « Changer de modèle » in the minutes' block, as D218 drew it (screens 2 and 3): the place's curated models,
    a card each with its size, its speed, its quality and one « Recommandé », then « Autres modèles », a list of what else
    the engine offers, none made for code; a server of one's own has the list alone, the one in use checked. Nothing is
    saved before « Utiliser ce modèle »."""
    print("DZ. Settings › Moteurs: the minutes' model chosen in two steps, cards then a list, none made for code (D224)")
    good = "sk-stand-in-good"
    curated = [model["id"] for model in REGISTRY["services"]["OpenRouter"]]
    largest, weights = OTHER_MODEL, b"GGUF" * 500_000
    code = ["qwen/qwen3-coder", "openai/gpt-5-codex", "mistralai/codestral-2508"]
    # Two that read the same once their date is left out.
    rest = [*(f"maker/model-{letter}" for letter in "abcdefghijkl"), "openai/gpt-4o", "openai/gpt-4o-2024-08-06"]
    twenty = [*curated, *code, *rest]
    down, broken = [], []  # The service refuses its list; the model's download fails.
    lists = []  # What the service lists instead, when there is one: for code alone, or nothing.

    class Service(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            key = (self.headers.get("authorization") or "").removeprefix("Bearer ")
            if self.path.startswith("/api/") and key != good:
                status, body = 401, {"error": {"message": "Invalid credentials"}}
            elif self.path.endswith("/models") and down:
                status, body = 503, {}
            elif self.path.endswith("/key"):
                status, body = 200, {"data": {"label": "stand-in"}}
            elif self.path.endswith("/models"):
                status, body = 200, {"data": [{"id": name} for name in (lists[-1] if lists else twenty if self.path.startswith("/api/") else ["own-large", "own-small", "own-coder"])]}
            else:
                status, body = (200, None) if self.path == f"/{largest}" and not broken else (404, {})
            raw = weights if body is None else json.dumps(body).encode()
            self.send_response(status)
            self.send_header("content-length", str(len(raw)))
            self.end_headers()
            self.wfile.write(raw)

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Service)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    host = f"http://127.0.0.1:{server.server_address[1]}"
    meetings = WORK / "minutes-model-cards"
    meetings.mkdir()
    data = WORK / "data-minutes-model-cards"
    engine = own_engine(data)
    other = SMALLER_MODEL
    (data / "kitokey" / "models" / other).write_bytes(b"GGUF")
    dialog = lambda browser: browser.execute_script(DIALOG) or {}
    opened = lambda browser: (press(browser, "minutes-change"), wait_for(browser, lambda b: dialog(b).get("ids"), 10), dialog(browser))[-1]
    closed = lambda browser: wait_for(browser, lambda b: not dialog(b), 3)
    take = lambda browser, model: browser.execute_script(
        "const r = [...document.querySelectorAll('dialog.model-choice input')].find((i) => i.value === arguments[0]); r?.click(); return !!r", model)
    listening = lambda browser: (browser.execute_script("location.hash = '#/settings/listening'"),
                                 wait_for(browser, lambda b: b.find_elements(By.ID, "engine-cards-write"), 10))
    try:
        window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n", env={**engine, "KITOKEY_ONLINE": f"{host}/api/v1",
                        "KITOKEY_LLM_PUBLISHED": ";".join(f"{host}/{model} {len(weights)} {hashlib.sha256(weights).hexdigest()}" for model in (largest, other))})
        written = lambda: window.file.read_text() if window.file.exists() else ""
        with window as browser:
            browser.set_window_size(1440, 900)
            listening(browser)
            got = opened(browser)
            check("on this computer: « Modèle du compte rendu », 3 to 5 cards, the recommended one in use checked and focused",
                  got.get("title") == "Modèle du compte rendu" and 3 <= len(got.get("ids", [])) <= 5 and len(got["checked"]) == 1 and got["focus"] == got["checked"][0], got)
            check("each card says its size, its speed and its quality; « Recommandé » on one alone",
                  bool(got.get("facts")) and all(len(f) >= 3 and f[0].endswith("Go") and f[1].startswith("Vitesse : ") and f[2].startswith("Qualité : ") for f in got["facts"])
                  and sum("Recommandé" in chips for chips in got["chips"]) == 1, got)
            check("this computer's models in the list's order, one made for a graphics card alone saying which (D226)",
                  [f[3:] for f in got.get("facts", [])] == [[f"Pour une carte graphique de {model['graphics']} Go"] if "graphics" in model else [] for model in MINUTES_MODELS.values()]
                  and got["ids"] == list(MINUTES_MODELS), got)
            check("a model here « Sur le disque », another « À télécharger » with its size",
                  sum("Sur le disque" in chips for chips in got.get("chips", [])) == 2 and any(c.startswith("À télécharger · ") for chips in got.get("chips", []) for c in chips), got)
            loose = browser.execute_script(
                "return [...document.querySelectorAll('dialog.model-choice .said > .chip')].map((c) => { const r = document.createRange(); r.selectNodeContents(c);"
                " return Math.round(c.getBoundingClientRect().right - r.getBoundingClientRect().right); })")
            check("each card's state is a chip as wide as its words, as D218 drew it", len(loose) == len(MINUTES_MODELS) and all(0 <= gap <= 13 for gap in loose), loose)
            check("nothing else on this computer: no « Autres modèles », no step said", got.get("buttons") == ["Annuler", "Utiliser ce modèle"] and got.get("steps") is None, got)
            check("no file's name in the dialog", ".gguf" not in (got.get("said") or ".gguf"), got)
            found = axe_violations(browser)
            check("fr, light: the cards' step, no violation of axe's WCAG 2.2 A and AA rules", bool(got) and found == [], found)
            shot(browser, "d224-cards-here-fr-light")
            before = written()
            take(browser, other)
            browser.switch_to.active_element.send_keys(Keys.ESCAPE)
            check("Escape: closed, nothing saved, the focus back on « Changer de modèle »",
                  closed(browser) and written() == before and browser.execute_script("return document.activeElement?.id") == "minutes-change", written())
            opened(browser)
            # At its foot, outside its words: the whole card is the target.
            whole = browser.execute_script("return [...document.querySelectorAll('dialog.model-choice .model-card')].find((c) => c.querySelector('input').value === arguments[0])", other)
            ActionChains(browser).move_to_element_with_offset(whole, 0, whole.size["height"] // 2 - 6).click().perform()
            check("a card clicked at its foot, beside its words: chosen", wait_for(browser, lambda b: dialog(b).get("checked") == [other], 3), dialog(browser))
            press(browser, "model-choice-use")
            said = "return document.querySelector('#engine-cards-write [data-where=here] .model b')?.textContent"
            kept = wait_for(browser, lambda b: f'minutes_model = "{other}"' in written() and b.execute_script(said) == model_said(b, other), 5)
            check("another model used: saved, and named on this computer's card", kept, [written(), browser.execute_script(said)])
            # « Annuler » after another choice keeps nothing; the recommended one names no model: it goes on following this computer (D226).
            before = written()
            opened(browser)
            take(browser, largest)
            press(browser, "model-choice-cancel")
            check("« Annuler » after another choice: closed, nothing saved", closed(browser) and written() == before, written())
            opened(browser)
            take(browser, LLM_MODEL)
            press(browser, "model-choice-use")
            check("the recommended model used again: no model named in settings.toml (D226)",
                  wait_for(browser, lambda b: "minutes_model" not in written() and "minutes_provider" not in written() and b.execute_script(said) == model_said(b, LLM_MODEL), 5),
                  [written(), browser.execute_script(said)])
            # One not on this computer: chosen, its own download offered in place, and fetched under its own name.
            opened(browser)
            take(browser, largest)
            press(browser, "model-choice-use")
            card = "const c = document.querySelector('#engine-cards-write [data-where=here]'); return [c?.dataset.state, c?.querySelector('.model b')?.textContent, [...document.querySelectorAll('#minutes-offered .fetch-size')].find((e) => e.checkVisibility())?.textContent ?? null]"
            offered = wait_for(browser, lambda b: b.execute_script(card)[:2] == ["download", model_said(b, largest)] and b.execute_script(card)[2], 5)
            check("a model not here used: its card « À télécharger », its download beside with its own size", offered and browser.execute_script(card)[2].startswith("2"), browser.execute_script(card))
            shot(browser, "d224-chosen-to-download-fr-light")
            got = opened(browser)
            check("a model not here, « Changer de modèle » still opens the cards, that one checked: another can be chosen without its download",
                  got.get("checked") == [largest], got)
            press(browser, "model-choice-cancel")
            closed(browser)
            # Its download fails: said for it alone, never for another model not here.
            models = data / "kitokey" / "models"
            row = lambda b: b.execute_script("return document.getElementById('minutes-offered')?.innerText ?? ''")
            broken.append(True)
            press(browser, "offered-llm")
            failed = wait_for(browser, lambda b: "Réessayer" in row(b), 15)
            broken.clear()
            (models / other).unlink()
            for model in (other, largest):
                opened(browser)
                take(browser, model)
                press(browser, "model-choice-use")
                wait_for(browser, lambda b: f'minutes_model = "{model}"' in written() and b.execute_script(card)[1] == model_said(b, model), 5)
                again = model == largest
                check(f"a download that failed, then {model} chosen: {'its failure still said, « Réessayer »' if again else 'its own download offered, no failure said'}",
                      failed and wait_for(browser, lambda b: ("Réessayer" in row(b)) is again and (b.execute_script(card)[2] is None) is again, 5), [failed, row(browser)])
            (models / other).write_bytes(b"GGUF")
            press(browser, "offered-llm")
            whole = wait_for(browser, lambda b: (models / largest).is_file() and (models / largest).read_bytes() == weights, 15)
            check("downloaded: under its own name, the two others as they were",
                  whole and (models / LLM_MODEL).read_bytes() == b"GGUF" and (models / other).read_bytes() == b"GGUF", sorted(p.name for p in models.iterdir()))
            check("downloaded: its card says « Prêt », no download left", wait_for(browser, lambda b: b.execute_script(card) == ["ready", model_said(b, largest), None], 10), browser.execute_script(card))
            # D222's deletion, on a model's card: asked, done, the dialog kept open and the focus on that model.
            opened(browser)
            browser.find_element(By.ID, f"delete-{other}").click()  # Its dot is a class to press's selector.
            asked = wait_for(browser, lambda b: b.execute_script("return document.activeElement?.dataset.role") == "cancel", 5)
            asks = lambda b: b.execute_script("return document.activeElement?.closest('dialog')?.innerText ?? ''")
            unused = asks(browser)
            ActionChains(browser).send_keys(Keys.TAB).send_keys(Keys.ENTER).perform()
            state = lambda b: dict(zip(dialog(b).get("ids", []), dialog(b).get("chips", []))).get(other, [])
            gone = wait_for(browser, lambda b: not (models / other).exists() and any(c.startswith("À télécharger · ") for c in state(b)), 5)
            time.sleep(1)
            check("a model deleted from its card: asked first, its file gone, its card « À télécharger », the focus on it, nothing chosen in its place",
                  asked and gone and dialog(browser).get("focus") == other and f'minutes_model = "{largest}"' in written(), [asked, dialog(browser)])
            # The one in use: what waits for it said, and the page behind drawn again before the dialog closes.
            browser.find_element(By.ID, f"delete-{largest}").click()
            wait_for(browser, lambda b: b.execute_script("return document.activeElement?.dataset.role") == "cancel", 5)
            used, after = asks(browser), "Les comptes rendus écrits sur cet ordinateur en ont besoin."
            ActionChains(browser).send_keys(Keys.TAB).send_keys(Keys.ENTER).perform()
            behind = wait_for(browser, lambda b: b.execute_script(card)[0] == "download" and dialog(b), 5)
            check("the model in use deleted: what follows said for it alone, its card behind « À télécharger » at once",
                  behind and after in used and unused and after not in unused, [behind, unused, used, browser.execute_script(card)])
            press(browser, "model-choice-cancel")
            check("the dialog closed after a deletion: the focus back on « Changer de modèle », the page drawn again behind",
                  closed(browser) and browser.execute_script("return document.activeElement?.id") == "minutes-change", browser.execute_script("return document.activeElement?.id"))
            # Come between two readings of what is being made, its download seen by none: every reading held until it has
            # ended, the race made certain.
            readings_held(browser, "makings")
            press(browser, "offered-llm")
            ended = wait_for(browser, lambda b: b.execute_async_script(
                "const done = arguments[1]; window.__real('makings').then((m) => done(m.model_fetching === null && m.llm_files.includes(arguments[0])))", largest), 15)
            readings_released(browser)
            check("downloaded between two readings, seen coming by none: its card says « Prêt » all the same, no download left",
                  ended and wait_for(browser, lambda b: b.execute_script(card) == ["ready", model_said(b, largest), None], 5), [ended, browser.execute_script(card)])
            # The service set up, its key kept: its models as cards, then the rest.
            press(browser, "minutes-online")
            choose(browser, "minutes-service", "0")
            if not typed(browser, "minutes-key", good):
                return
            press(browser, "minutes-key-test")
            wait_for(browser, lambda b: b.find_element(By.ID, "minutes-models").is_displayed(), 10)
            choose(browser, "minutes-models", curated[1])
            press(browser, "minutes-online-save")
            # The file is written before the page is drawn again: until then the button of before is there, on the other card.
            at = "return document.getElementById('minutes-change')?.closest('[data-where]')?.dataset.where"
            kept = wait_for(browser, lambda b: f'minutes_model = "{curated[1]}"' in written() and b.execute_script(at) == "online", 5)
            check("a service saved: « Changer de modèle » on its card, never left on this computer's", kept, [written(), browser.execute_script(at)])
            got = opened(browser)
            check("a service listing twenty models: its three curated ones as cards, the one in use checked, « Autres modèles (14) »",
                  got.get("ids") == curated and got["checked"] == [curated[1]] and got["buttons"] == ["Autres modèles (14)", "Annuler", "Utiliser ce modèle"], got)
            check("the dialog, its group and its step each named (WCAG 4.1.2, 1.3.1)", got.get("named") == ["Modèle du compte rendu", "Suggérés", "1 · Suggérés"], got.get("named"))
            check("a service's card: its size said in a word, no download", all(f[0].startswith("Taille : ") for f in got.get("facts", [[""]]))
                  and not any("télécharger" in c for chips in got.get("chips", []) for c in chips), got)
            press(browser, "model-choice-others")
            wait_for(browser, lambda b: dialog(b).get("ids") == rest, 3)
            got = dialog(browser)
            check("« Autres modèles »: the fourteen others, none of the three made for code, none chosen, nothing to use yet",
                  got.get("ids") == rest and got["checked"] == [] and not got["use"] and got["buttons"] == ["Retour", "Annuler", "Utiliser ce modèle"], got)
            check("the list: its group and its step named, and it scrolls inside the dialog",
                  got.get("named") == ["Modèle du compte rendu", "Autres modèles", "2 · Autres modèles"] and got["scrolls"], [got.get("named"), got.get("scrolls")])

            # The list's radios are one stop of Tab: the checked one, or the first when none is (WAI-ARIA APG).
            def tabbed(back: bool) -> str:
                keys = ActionChains(browser)
                (keys.key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT) if back else keys.send_keys(Keys.TAB)).perform()
                return browser.execute_script("const e = document.activeElement; return e.type === 'radio' ? e.value : e.id || e.tagName")
            went = [browser.execute_script("return document.activeElement.value"), tabbed(True), tabbed(False)]
            check("the list, none chosen: Shift+Tab from its first model to the last button, Tab back to it, never on the dialog itself (APG, WCAG 2.4.3)",
                  went == [rest[0], "model-choice-cancel", rest[0]], went)
            labels = browser.execute_script("return [...document.querySelectorAll('dialog.model-choice .models label')].map((l) => l.innerText.replace(/\\s+/g, ' ').trim())")
            check("two models that read the same without their date: told apart by their id, each line its own (WCAG 2.4.6)",
                  len(set(labels)) == 14 and "openai/gpt-4o-2024-08-06" in labels[-1] and "/" not in labels[0], labels)
            found = axe_violations(browser)
            check("fr, light: the list's step, no violation of axe's WCAG 2.2 A and AA rules", bool(got) and found == [], found)
            take(browser, rest[1])
            shot(browser, "d224-others-fr-light")
            press(browser, "model-choice-back")
            press(browser, "model-choice-others")
            check("back to the cards, then the list again: the choice made there kept", wait_for(browser, lambda b: dialog(b).get("checked") == [rest[1]] and dialog(b)["use"], 3), dialog(browser))
            press(browser, "model-choice-use")
            said = "return document.querySelector('#engine-cards-write [data-where=online] .model b')?.textContent"
            kept = wait_for(browser, lambda b: f'minutes_model = "{rest[1]}"' in written() and b.execute_script(said) == "Model B", 5)
            check("a model of the list used: saved with its service", kept, [written(), browser.execute_script(said)])
            got = opened(browser)
            check("a model of the list in use: the dialog opens on the list, that one checked and focused",
                  got.get("ids") == rest and got["checked"] == [rest[1]] and got["focus"] == rest[1], got)
            went = [tabbed(True), tabbed(False)]
            check("the list, its second model chosen: Shift+Tab from it to the last button, Tab back to it, never on the dialog itself (APG, WCAG 2.4.3)",
                  went == ["model-choice-use", rest[1]], went)
            press(browser, "model-choice-cancel")
            closed(browser)
            # The service refuses its list: why, in place; then lists again, one curated model gone from it.
            why = lambda b: b.execute_script("return document.getElementById('minutes-change-said')?.textContent")
            down.append(True)
            press(browser, "minutes-change")
            refused = wait_for(browser, why, 10) and not dialog(browser)
            told = why(browser)
            down.clear()
            twenty.remove(curated[2])
            opened(browser)
            check("a service refusing its list: said in place, no dialog; asked again, the dialog, the refusal no longer said",
                  refused and dialog(browser) and why(browser) == "", [refused, told, why(browser)])
            press(browser, "model-choice-back")
            check("a curated model the service no longer lists: no card for it", wait_for(browser, lambda b: dialog(b).get("ids") == curated[:2], 3), dialog(browser))
            press(browser, "model-choice-cancel")
            closed(browser)
            # A list with none for the minutes: said where it was asked, never an empty dialog nor a silence (D224).
            none = "Rien à choisir pour les comptes rendus"
            for named, listed in (("models for code alone", code), ("nothing", [])):
                lists[:] = [listed]
                browser.execute_script("document.getElementById('minutes-change-said').textContent = ''")
                press(browser, "minutes-change")
                wait_for(browser, lambda b: none in (why(b) or "") or dialog(b), 10)
                check(f"a service listing {named}, « Changer de modèle »: said in place, no empty dialog",
                      none in (why(browser) or "") and not dialog(browser), [why(browser), dialog(browser)])
                if dialog(browser):
                    press(browser, "model-choice-cancel")
                    closed(browser)
            press(browser, "minutes-key-test")
            key_said = lambda b: b.find_element(By.ID, "minutes-key-said").text
            check("the same list, « Vérifier la clé »: said under the key, never a silence", wait_for(browser, lambda b: none in key_said(b), 10), key_said(browser))
            lists.clear()
            # An arrow checks this computer and saves nothing yet (#1592): the button follows, and a press on it, heard
            # before that choice is saved, opens this computer's models.
            before = written()
            browser.execute_script("document.getElementById('minutes-online').focus()")
            browser.switch_to.active_element.send_keys(Keys.ARROW_LEFT)
            moved = wait_for(browser, lambda b: b.execute_script(at) == "here", 3) and written() == before
            got = opened(browser)
            check("this computer checked, not saved yet: « Changer de modèle » on its card, and it opens this computer's models, never the service's",
                  moved and got.get("ids") == list(MINUTES_MODELS), [moved, got])
            press(browser, "model-choice-cancel")
        # A server of one's own, on this computer, nothing of it curated.
        window = Window(meetings, "en_GB.UTF-8", f'reminder = false\nminutes_provider = "{host}/own/v1"\nminutes_model = "own-small"\n', env=engine)
        with window as browser:
            browser.set_window_size(1440, 900)
            listening(browser)
            got = opened(browser)
            check("a server of one's own: its models a list alone, the one in use checked, none made for code",
                  got.get("ids") == ["own-large", "own-small"] and got["checked"] == ["own-small"] and got["steps"] is None
                  and got["buttons"] == ["Cancel", "Use this model"], got)
            shot_themed(browser, "d224-own-server-en-dark", "dark")
    finally:
        server.shutdown()
