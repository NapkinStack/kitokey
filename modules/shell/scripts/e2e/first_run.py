"""The window's e2e: first_run (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import http.server
import os
import re
import shutil
import subprocess
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import GROUND, LESS_MOTION, axe_violations, empty_led, rings_in, shot, shot_themed, tokens
from e2e.page import press
from e2e.report import check
from e2e.standins import LLM_MARKER, LLM_MODEL, PICTURE, WORK, picture
from e2e.window import Window, asking_less_motion, session, wait_for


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


# Under less motion asked (SC 2.3.3), the three pictures drawn by the window's own `firstPicture`: nothing of them
# moves, each line drawn to its end, the ring at its rest. Expected: [[], [], [], '0px', '62px'].
STILL_PICTURES = ("const made = [1, 2, 3].map((n) => firstPicture(n, { here: 'a', remote: 'b' }));"
                  " const box = document.createElement('div'); box.append(...made); document.body.append(box);"
                  " const moving = made.map((m) => [...m.querySelectorAll('*')].filter((e) => getComputedStyle(e).animationName !== 'none')"
                  ".map((e) => e.getAttribute('class')).concat(m.getAnimations({ subtree: true }).map((a) => a.animationName)));"
                  " const read = [...moving, getComputedStyle(made[0].querySelector('.w')).strokeDashoffset,"
                  " getComputedStyle(made[1].querySelector('.ring')).strokeDashoffset]; box.remove(); return read")


def first_run_ready(now: dt.datetime) -> None:
    """CU. D126, the first run's third screen (mock-up 1c): once the assistant is answered, the window's empty
    pane says « Prêt. Enregistrez votre premier appel. » and what Kitokey does in one sentence, beside the
    shortcut, « Enregistrer » and « Essayer sur un exemple », the sidebar's record button the window's one primary
    action — its sidebar there, so that nothing is a
    dead end. Each gesture does what it says: the example opens its meeting, « Enregistrer » records. Started
    again later, the empty pane says what it said before. In both languages and themes, axe clean. Its
    picture before « Prêt », as the other two screens have theirs (D126 3c)."""
    print("CU. the first run ends on « Prêt. Enregistrez votre premier appel. », record or try the example (D126)")
    pane = ("return document.getElementById('empty').hidden ? null : [document.getElementById('none').textContent,"
            " document.getElementById('none-do').textContent, document.getElementById('empty-record').textContent,"
            " document.getElementById('empty-example').textContent,"
            " [...document.querySelectorAll('#empty .button.primary')].filter((b) => b.offsetParent).length]")
    # No disk path in a published shot (the decider, 2026-11-27): the bench's folder shown by its name alone.
    neutral = ("const f = document.getElementById('empty-folder');"
               " if (f) f.textContent = f.textContent.replace(/(dans|in) .*$/, '$1 Kitokey.')")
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
            asked = wait_for(browser, lambda b: b.find_elements(By.ID, "first-later") and b.find_element(By.ID, "first-later").is_displayed(), 10)
            check(f"{short}: not welcomed, the first run opens on its first question", asked)
            press(browser, "first-later")
            # Screen (2), the sound checked, then « Ça marche » (CV holds it).
            wait_for(browser, lambda b: b.find_elements(By.ID, "first-works") and b.find_element(By.ID, "first-works").is_displayed(), 10)
            rings = rings_in(browser, "#welcome")
            check(f"{short}: (2) every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            press(browser, "first-works")
            shown = wait_for(browser, lambda b: b.execute_script(pane) == texts, 10)
            check(f"{short}: answered, the first run ends on its third screen: ready, what Kitokey does, « Enregistrer », the example; one primary action in the pane (D150)",
                  shown, browser.execute_script(pane))
            empty_led(browser, f"{short}: (3) the first run's end")
            rings = rings_in(browser, "#empty")
            check(f"{short}: (3) every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            drawn = browser.execute_script(PICTURE, "#empty")
            check(f"{short}: (3) v5's picture of the recording bar into a summary, before « Prêt », hidden from a screen reader, its tokens' colours, its motion over within 5 s",
                  drawn == picture(3), drawn)
            check(f"{short}: (3) the ready pane keeps the first run's picture, not the empty pane's (D163, D126 3c)",
                  browser.execute_script("return document.querySelector('#empty svg.empty-picture') === null"))
            # The same node after the list is drawn again: its motion is not started over (nora, #1372).
            browser.execute_script("document.querySelector('#empty svg.illus').dataset.mark = 'kept'; return refresh()")
            kept = browser.execute_script("return document.querySelector('#empty svg.illus')?.dataset.mark ?? null")
            check(f"{short}: (3) the list drawn again, the same picture kept, its motion not started over", kept == "kept", kept)
            check(f"{short}: the third screen keeps the sidebar: nothing is a dead end",
                  browser.find_element(By.ID, "sidebar").is_displayed() and browser.find_element(By.ID, "settings-link").is_displayed())
            # axe in each theme, its colours put on the page where the desktop shows the other one (as shot_themed does).
            for theme in ("light", "dark"):
                forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
                if forced:
                    browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                    time.sleep(0.3)
                violations = axe_violations(browser)
                check(f"{short}, {theme}: the third screen has no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
                browser.execute_script(neutral)
                shot(browser, f"d126-ready-{short}-{theme}")
                if forced:
                    browser.execute_script("document.documentElement.style.cssText = ''")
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
                gone = browser.execute_script("return document.querySelector('#empty svg.illus') === null")
                check("no longer ready: screen (3)'s picture gone from the empty pane", gone)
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
                wait_for(browser, lambda b: b.find_elements(By.ID, "first-later") and b.find_element(By.ID, "first-later").is_displayed(), 10)
                press(browser, "first-later")
                wait_for(browser, lambda b: b.find_elements(By.ID, "first-works") and b.find_element(By.ID, "first-works").is_displayed(), 10)
                press(browser, "first-works")
                shown = wait_for(browser, lambda b: b.execute_script(pane) == texts, 10)
                check(f"{short}, less motion asked: the same third screen", shown and browser.execute_script(LESS_MOTION),
                      (browser.execute_script(pane), browser.execute_script(LESS_MOTION)))
                still_pictures = browser.execute_script(STILL_PICTURES)
                check(f"{short}, less motion asked: the three pictures still, their lines drawn, the ring at rest (WCAG 2.2 SC 2.3.3)",
                      still_pictures == [[], [], [], "0px", "62px"], still_pictures)
                for theme in ("light", "dark"):
                    browser.execute_script(neutral)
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
                      drawn and said[0] != texts[0] and said[2] != texts[2], said)
    # « Service en ligne », then « Continuer »: Settings, at the services, where its key is asked; back from them, the
    # first run ends on screen (3) all the same (lina's reading of #1307).
    online = WORK / "ready-online"
    online.mkdir()
    window = Window(online, "fr_FR.UTF-8", small=True, welcomed=False, args=())
    window.env.update(XDG_DATA_HOME=str(WORK / "data-ready-online"), KITOKEY_SPEECH=str(WORK / "nowhere"))
    with window as browser:
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#welcome .engine-card[data-engine=online] input"), 10)
        browser.execute_script("document.querySelector('#welcome .engine-card[data-engine=online] input').click()")
        press(browser, "first-next")
        at_settings = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/settings/listening", 10)
        browser.execute_script("location.hash = '#/'")
        ready = wait_for(browser, lambda b: (b.execute_script(pane) or [None])[0] == "Prêt. Enregistrez votre premier appel.", 10)
        check("« Service en ligne », then « Continuer »: Settings, at the services; back from them, screen (3) says ready",
              at_settings and ready, [browser.execute_script("return location.hash"), browser.execute_script(pane)])


def first_run(now: dt.datetime) -> None:
    """Y. « Refaire la configuration » (D58): one question, then the setting said plainly. The first start's own
    assistant until D126; the first run's own checks are scenario CV's since (their names kept)."""
    print("Y. « Refaire la configuration »: one question, the setting said plainly, private by default (D58)")
    welcome = "return !document.getElementById('welcome').hidden && document.getElementById('welcome').innerText || ''"
    focused = "return [document.activeElement.tagName, document.activeElement.name || document.activeElement.id, document.activeElement.value || ''].join(':')"
    picked = "return [...document.querySelectorAll('#welcome input[type=radio]:checked')].map(i => i.value).join(',')"
    summary = "return document.getElementById('welcome-summary')?.innerText || ''"
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()

    def started(name: str, language: str = "fr_FR.UTF-8", dark: bool = False) -> "Window":
        meetings = WORK / f"welcome-{name}"
        meetings.mkdir()
        # Welcomed, the full window opened: the assistant is « Refaire la configuration »'s (D126 took the first start).
        window = Window(meetings, language)
        window.env.update(XDG_DATA_HOME=str(WORK / f"data-welcome-{name}"), KITOKEY_SPEECH=str(WORK / "nowhere"))
        # The dark theme asked of GTK, whatever the desktop shows; the light one cannot be asked
        # of a dark desktop without changing the user's setting — its colours are put on the page
        # for its screenshots instead, below.
        if dark:
            window.env.update(GTK_THEME="Adwaita:dark")
        return window

    def seen(browser, name: str) -> None:
        time.sleep(0.4)  # the card's arrival, 180 ms, ended
        shot_themed(browser, name, "light" if "light" in name.split("-") else "dark")

    def until_question(browser) -> bool:
        browser.execute_script("if (location.hash !== '#/welcome/again') location.hash = '#/welcome/again'")
        return wait_for(browser, lambda b: "Vos réunions abordent-elles" in b.execute_script(welcome) or "Do your meetings" in b.execute_script(welcome), 10)

    # 1. Skipped: everything on this computer, the meetings opened.
    window = started("skip")
    with window as browser:
        until_question(browser)
        said = browser.execute_script(welcome)
        check("one question, its three answers in plain words, its sentence typeset as French has it",
              "Configurons Kitokey en une question." in said and "Vos réunions abordent-elles des sujets confidentiels ?" in said
              and all(a in said for a in ("Oui, souvent", "Rarement ou jamais", "Je ne sais pas", "Annuler", "Suivant")), said)
        check("nothing is chosen for the user", browser.execute_script(picked) == "", browser.execute_script(picked))
        check("each answer is a radio of one group, named by the question",
              browser.execute_script("const g = document.querySelector('#welcome [role=radiogroup]'); return !!g && !!g.getAttribute('aria-labelledby') && g.querySelectorAll('input[type=radio][name=private]').length === 3"))
        check("no sidebar of the meetings while it is answered", not browser.find_element(By.ID, "sidebar").is_displayed())
        before = window.file.read_text()
        browser.set_window_size(420, 400)
        time.sleep(0.5)
        wide = browser.execute_script("return document.documentElement.scrollWidth <= document.documentElement.clientWidth")
        check("at the window's smallest size nothing overflows sideways", wide)
        seen(browser, "d58-1-question-light-small")
        browser.set_window_size(1100, 800)
        time.sleep(0.3)
        card = browser.execute_script("const c = document.querySelector('#welcome .welcome'), s = getComputedStyle(c); return [c.getBoundingClientRect().width / document.documentElement.clientWidth, parseFloat(s.paddingLeft)]")
        check("at the window's opening size the card takes two thirds of it, its margin 20 px at most", 0.6 <= card[0] <= 0.7 and card[1] <= 20, card)
        seen(browser, "d58-1-question-light")
        # Annuler, by the keyboard: Tab from the question reaches it after the answers.
        keys(browser, Keys.TAB)
        first = browser.execute_script(focused)
        keys(browser, Keys.TAB)
        skip = browser.execute_script(focused)
        check("Tab reaches the answers, then Annuler", first.startswith("INPUT:private") and skip == "BUTTON:welcome-skip:", (first, skip))
        # Drawn once the window has the system's focus: waited for, the desktop being in use (#510).
        # Asked for, then waited for: another window of the desktop may hold the system's focus.
        browser.switch_to.window(browser.current_window_handle)
        ring = wait_for(browser, lambda b: b.execute_script("const s = getComputedStyle(document.activeElement); return s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0"), 10)
        check("the focus is seen", ring)
        keys(browser, Keys.ENTER)
        back = wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 10)
        check("Annuler, by the keyboard: back to Settings, nothing written", back and window.file.read_text() == before, window.file.read_text())

    # 2. Private, by the keyboard: the summary, then Plus tard.
    window = started("private")
    with window as browser:
        until_question(browser)
        keys(browser, Keys.TAB, Keys.SPACE)
        check("Space chooses the answer focused", browser.execute_script(picked) == "often", browser.execute_script(picked))
        keys(browser, Keys.ARROW_DOWN)
        keys(browser, Keys.ARROW_DOWN)
        check("the arrows go through the answers", browser.execute_script(picked) == "unsure", browser.execute_script(picked))
        keys(browser, Keys.TAB, Keys.TAB, Keys.ENTER)
        shown = wait_for(browser, lambda b: "Mode privé" in b.execute_script(summary), 5)
        said = browser.execute_script(summary)
        check("« Je ne sais pas »: the private mode, who transcribes, who writes, the reminder, each said plainly",
              shown and "Vos réunions ne quittent pas cet ordinateur." in said and "Transcription" in said and "Whisper large v3 turbo" in said
              and "Compte rendu" in said and "Rappel" in said and "ggml" not in said, said)
        check("its own engine's model not here: the minutes said to wait for it, where it is downloaded, never its name nor its host (D145, D219)",
              "Le moteur de rédaction n’est pas encore téléchargé" in said and not any(w in said.lower() for w in ("ollama", "qwen", "127.0.0.1")), said)
        first_read_said(browser, ("welcome-later",), ["Plus tard (vos réunions attendront le modèle)"],
                        [browser.find_element(By.ID, "welcome-later").text])
        # Once the card is past its fade's first frame (#965).
        wait_for(browser, lambda b: b.find_element(By.ID, "welcome-later").text != "", 5)
        later = browser.find_element(By.ID, "welcome-later").text
        check("the model missing: « Plus tard » says the meetings will wait for it (#781)",
              later == "Plus tard (vos réunions attendront le modèle)", later)
        fetch_label = browser.find_element(By.ID, "welcome-go").text
        check("the default models missing: « Télécharger » with their total size, no host, no « modèle » (D145, D221)",
              re.fullmatch(r"Télécharger \(\d+(,\d+)?\s?Go\)", fetch_label) and "huggingface.co" not in said and "modèle" not in fetch_label, (fetch_label, said))
        check("nothing is saved before the last screen", "minutes_provider" not in window.file.read_text(), window.file.read_text())
        seen(browser, "d58-3-summary-private-light")
        press(browser, "welcome-later")
        listed = wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        check("Plus tard: private, « Auto » kept for the minutes — Kitokey's own engine, nothing saved for them —, the meetings opened, the model left unfetched (D219)",
              listed and "minutes_provider" not in window.file.read_text() and not (WORK / "data-welcome-private" / "kitokey" / "models").exists(),
              window.file.read_text())

    # 3. Rarely, then a service: connected, chosen in Settings.
    window = started("service")
    with window as browser:
        until_question(browser)
        keys(browser, Keys.TAB, Keys.ARROW_DOWN)
        check("the arrows choose « Rarement ou jamais »", browser.execute_script(picked) == "rarely", browser.execute_script(picked))
        keys(browser, Keys.TAB, Keys.TAB, Keys.ENTER)
        asked = wait_for(browser, lambda b: "Qui rédige le compte rendu ?" in b.execute_script(welcome), 5)
        said = browser.execute_script(welcome)
        check("then who writes the minutes, its two answers, no address nor key asked",
              asked and "Cet ordinateur" in said and "Un service en ligne" in said and not browser.find_elements(By.CSS_SELECTOR, "#welcome input:not([type=radio])"), said)
        seen(browser, "d58-2-writer-light")
        keys(browser, Keys.TAB, Keys.ARROW_DOWN)
        check("« Un service en ligne » chosen by the keyboard", browser.execute_script(picked) == "service", browser.execute_script(picked))
        keys(browser, Keys.TAB, Keys.TAB, Keys.ENTER)
        shown = wait_for(browser, lambda b: "Mode connecté" in b.execute_script(summary), 5)
        said = browser.execute_script(summary)
        check("the connected mode: the minutes online, the transcription on this computer",
              shown and "la transcription reste sur cet ordinateur" in said and "Choisir mon service" in said, said)
        seen(browser, "d58-3-summary-connected-light")
        press(browser, "welcome-go")
        opened = wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed()
                          and b.execute_script("return document.activeElement.id") == "minutes-service", 10)
        check("Choisir mon service opens Settings at the minutes' services, nothing saved for them yet",
              opened and "minutes_provider" not in window.file.read_text(), (browser.execute_script("return document.activeElement.id"), window.file.read_text()))
        # Refaire le réglage: Annuler changes nothing; confirmed, it is saved.
        before = window.file.read_text()
        press(browser, "welcome-again")
        again = until_question(browser)
        check("Refaire la configuration opens the assistant, with Annuler", again and "Annuler" in browser.execute_script(welcome) and "Passer" not in browser.execute_script(welcome))
        press(browser, "welcome-skip")
        back = wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 5)
        check("Annuler: back to Settings, nothing changed", back and window.file.read_text() == before, window.file.read_text())
        press(browser, "welcome-again")
        until_question(browser)
        browser.execute_script("document.querySelector('#welcome input[value=often]').click()")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Mode privé" in b.execute_script(summary), 5)
        check("nothing changes before the last screen is confirmed", window.file.read_text() == before, window.file.read_text())
        press(browser, "welcome-later")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        check("confirmed private from « Auto »: « Auto » kept, nothing saved for the minutes (D219)", "minutes_provider" not in window.file.read_text(), window.file.read_text())
        check("and the reminder left on, as it was", "reminder = false" not in window.file.read_text(), window.file.read_text())
        # Private changes who transcribes and who writes, and nothing else: from a service that
        # hears, with the reminder off, a model and a folder of the user's, confirmed private.
        lines = [line for line in window.file.read_text().splitlines()
                 if not line.startswith(("engine", "transcription_", "reminder", "model ="))]
        mine = window.file.parent / "my-model.bin"
        window.file.write_text("\n".join(lines + [
            'minutes_provider = "https://api.mistral.ai/v1"', 'minutes_model = "mistral-small-latest"',
            'engine = "service"', 'transcription_provider = "http://127.0.0.1:9/v1"',
            'transcription_model = "a-model"', 'transcription_agreed = "127.0.0.1:9"',
            "reminder = false", f'model = "{mine}"']) + "\n")
        kept = [line for line in window.file.read_text().splitlines()
                if line.startswith(("transcription_", "reminder", "model =", "sessions"))]
        # Refaire, confirmed connected, from a setting that saving private would change — a service
        # that hears: Settings at the minutes, nothing changed by itself.
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_elements(By.ID, "welcome-again") and b.find_element(By.ID, "welcome-again").is_displayed(), 10)
        press(browser, "welcome-again")
        until_question(browser)
        browser.execute_script("document.querySelector('#welcome input[value=rarely]').click()")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#welcome input[name=writer]"), 5)
        browser.execute_script("document.querySelector('#welcome input[value=service]').click()")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Mode connecté" in b.execute_script(summary), 5)
        staged = window.file.read_text()
        press(browser, "welcome-go")
        opened = wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed()
                          and b.execute_script("return document.activeElement.id") == "minutes-service", 10)
        check("Refaire, confirmed connected: Settings at the minutes, nothing changed by itself",
              opened and window.file.read_text() == staged, window.file.read_text())
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_elements(By.ID, "welcome-again") and b.find_element(By.ID, "welcome-again").is_displayed(), 10)
        press(browser, "welcome-again")
        until_question(browser)
        browser.execute_script("document.querySelector('#welcome input[value=often]').click()")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Mode privé" in b.execute_script(summary), 5)
        press(browser, "welcome-later")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        after = window.file.read_text()
        check("private from a service: the engine back to this computer, the minutes to Kitokey's own engine (D219)",
              'engine = "whisper"' in after and f'minutes_provider = "{LLM_MARKER}"' in after and f'minutes_model = "{LLM_MODEL}"' in after, after)
        check("and nothing else: the service's fields, the reminder, the model and the folder as they were",
              all(line in after.splitlines() for line in kept), (kept, after))

    # 4. The dark theme, in English.
    window = started("dark", "en_GB.UTF-8", dark=True)
    with window as browser:
        until_question(browser)
        dark = browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
        check("the system's dark theme is the page's", dark and browser.execute_script("return getComputedStyle(document.body).backgroundColor") == GROUND["dark"])
        said = browser.execute_script(welcome)
        check("in English", "Do your meetings cover confidential topics?" in said and "Cancel" in said, said)
        seen(browser, "d58-1-question-dark")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Private mode" in b.execute_script(summary), 5)
        check("Next with nothing chosen is private", "Private mode" in browser.execute_script(summary), browser.execute_script(summary))
        later_en = ["Later (your meetings will wait for the model)"]
        buttons = lambda b: [b.find_element(By.ID, i).text for i in ("welcome-later",)]
        first_read_said(browser, ("welcome-later",), later_en, buttons(browser))
        # Once the card is past its fade's first frame, where `.text` is '' (#965).
        wait_for(browser, lambda b: buttons(b) == later_en, 5)
        english = buttons(browser)
        check("in English: « Later » says what waits (#781)", english == later_en, english)
        seen(browser, "d58-3-summary-private-dark")
        press(browser, "welcome-back")
        until_question(browser)
        browser.execute_script("document.querySelector('#welcome input[value=rarely]').click()")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#welcome input[name=writer]"), 5)
        seen(browser, "d58-2-writer-dark")
        browser.execute_script("document.querySelector('#welcome input[value=service]').click()")
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Connected mode" in b.execute_script(summary), 5)
        seen(browser, "d58-3-summary-connected-dark")

    # At the window's smallest size: the view 420 px at most, nothing wider than it.
    wide = lambda b: b.execute_script("const e = document.documentElement; return window.innerWidth <= 420 && e.scrollWidth <= e.clientWidth")

    # 5. Left midway, its answers are not kept.
    window = started("menu")
    with window as browser:
        until_question(browser)
        before = window.file.read_text()
        browser.set_window_size(420, 400)
        browser.execute_script("document.querySelector('#welcome input[value=rarely]').click()")
        press(browser, "welcome-next")
        reached = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#welcome input[name=writer]"), 5)
        time.sleep(0.5)
        check("its second question at the window's smallest size: nothing overflows sideways", reached and wide(browser))
        browser.execute_script("document.querySelector('#welcome input[value=service]').click()")
        press(browser, "welcome-next")
        reached = wait_for(browser, lambda b: "Mode connecté" in b.execute_script(summary), 5)
        time.sleep(0.5)
        check("its last screen, connected, at the smallest size: nothing overflows sideways", reached and wide(browser))
    check("left midway, nothing of its answers is written", window.file.read_text() == before, window.file.read_text())

    # 6. The model here already: Terminer, nothing to fetch.
    window = started("here")
    models = WORK / "data-welcome-here" / "kitokey" / "models"
    models.mkdir(parents=True)
    (models / "ggml-large-v3-turbo-q8_0.bin").write_bytes(b"\0" * 16)
    with window as browser:
        until_question(browser)
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Mode privé" in b.execute_script(summary), 5)
        said = browser.execute_script(summary)
        # Read once the card has arrived (180 ms from transparent): `.text` is the text seen.
        wait_for(browser, lambda b: b.find_element(By.ID, "welcome-go").text != "", 2)
        done = browser.find_element(By.ID, "welcome-go").text
        check("the model here: Terminer, no fetch offered", done == "Terminer" and "Télécharger" not in said, (done, said))
        later = browser.find_element(By.ID, "welcome-later").text
        check("the model here: « Plus tard » alone, nothing said to wait for it (#781)", later == "Plus tard", later)
        browser.set_window_size(420, 400)
        time.sleep(0.5)
        check("its last screen, private, at the smallest size: nothing overflows sideways", done == "Terminer" and wide(browser))
        browser.set_window_size(1100, 800)
        press(browser, "welcome-go")
        listed = wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        check("Terminer: private, « Auto » kept for the minutes, the meetings opened, nothing fetched (D219)",
              listed and "minutes_provider" not in window.file.read_text() and [m.name for m in models.iterdir()] == ["ggml-large-v3-turbo-q8_0.bin"],
              (window.file.read_text(), list(models.iterdir())))

    # 7. The model missing, Kitokey's own engine's model and the voices' files too: « Télécharger (total) » fetches
    # them all as Settings do, the window at the meetings meanwhile — the transcription's refused, cut, then whole (D221).
    right, ways, asked = os.urandom(300_000), ["refused", "cut", "whole"], []
    others = {"/llm.gguf": os.urandom(100_000), "/seg.onnx": os.urandom(50_000), "/emb.onnx": os.urandom(50_000)}
    others_asked = []

    class Model(http.server.BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.0"

        def do_GET(self):
            if self.path in others:
                others_asked.append(self.path)
                self.send_response(200)
                self.send_header("content-length", str(len(others[self.path])))
                self.end_headers()
                self.wfile.write(others[self.path])
                return
            way = ways.pop(0)
            asked.append(way)
            sent = os.urandom(len(right)) if way == "refused" else right
            self.send_response(200)
            self.send_header("content-length", str(len(right)))
            self.end_headers()
            for at in range(0, len(right), 30_000):
                if way == "cut" and at == 150_000:
                    return
                self.wfile.write(sent[at:at + 30_000])
                self.wfile.flush()
                time.sleep(0.3)

        def log_message(self, *_):
            pass

    servers = [http.server.ThreadingHTTPServer(("127.0.0.1", 0), Model)]
    for server in servers:
        threading.Thread(target=server.serve_forever, daemon=True).start()
    host = f"127.0.0.1:{servers[0].server_address[1]}"
    fetched = WORK / "data-welcome-fetch" / "kitokey" / "models" / "ggml-large-v3-turbo-q8_0.bin"
    state = "return document.getElementById('model-state')?.innerText || ''"
    notified = WORK / "notified-welcome"
    monitor = subprocess.Popen(
        ["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
        stdout=open(notified, "w"), stderr=subprocess.DEVNULL,
    )

    def last_screen(browser) -> str:
        """From Settings, Refaire le réglage gone through to its last screen, private."""
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_elements(By.ID, "welcome-again") and b.find_element(By.ID, "welcome-again").is_displayed(), 10)
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "model-fetch"), 5)
        press(browser, "welcome-again")
        until_question(browser)
        press(browser, "welcome-next")
        wait_for(browser, lambda b: "Mode privé" in b.execute_script(summary), 5)
        return offered

    try:
        window = started("fetch")
        named = {path: f"http://{host}{path} {len(body)} {hashlib.sha256(body).hexdigest()}" for path, body in others.items()}
        window.env.update(KITOKEY_MODEL_PUBLISHED=f"http://{host}/model.bin {len(right)} {hashlib.sha256(right).hexdigest()}",
                          KITOKEY_LLM_PUBLISHED=named["/llm.gguf"], KITOKEY_VOICES_PUBLISHED=f"{named['/seg.onnx']};{named['/emb.onnx']}")
        with window as browser:
            until_question(browser)
            press(browser, "welcome-next")
            wait_for(browser, lambda b: "Mode privé" in b.execute_script(summary), 5)
            wait_for(browser, lambda b: b.find_element(By.ID, "welcome-go").text != "", 2)
            said, label = browser.execute_script(summary), browser.find_element(By.ID, "welcome-go").text
            check("its own engine's model not here: the minutes wait for it, Settings fetch it — no engine's name nor its id (D145, D219)",
                  "Le moteur de rédaction n’est pas encore téléchargé" in said and not any(w in said.lower() for w in ("ollama", "qwen")), said)
            check("the default models missing: « Télécharger » with their total size, asked before anything is fetched, no host shown (D221, App Store 4.2.3(ii))",
                  label == "Télécharger (500 ko)" and host not in said and asked == [] and others_asked == [], (label, said, asked, others_asked))
            for round_, way in enumerate(("refused", "cut", "whole")):
                if round_:
                    offered = last_screen(browser)
                    check(f"before the {way} one: Settings offer it again, as after their own", offered)
                    wait_for(browser, lambda b: b.find_element(By.ID, "welcome-go").text != "", 2)
                # What is told after the click: each notice is seen twice on the bus, sent and relayed.
                mark = len(notified.read_text())
                press(browser, "welcome-go")
                away = wait_for(browser, lambda b: b.execute_script("return location.hash") in ("#/", "") and b.find_element(By.ID, "list").is_displayed() and asked == ["refused", "cut", "whole"][:round_ + 1], 5)
                check(f"{way}: the click fetches it, the window at the meetings while it comes",
                      away and not fetched.exists() and "téléchargement du modèle" not in notified.read_text()[mark:], (asked, notified.read_text()[mark:]))
                if way != "whole":
                    told = wait_for(browser, lambda b: "Échec du téléchargement du modèle" in notified.read_text()[mark:], 15)
                    check(f"{way}: said as Settings say it, the model not put in its place", told and not fetched.exists(), notified.read_text()[mark:][-300:])
            models_here = fetched.parent
            check("one click: Kitokey's own engine's model and the voices' files fetched too, each once, whole (D221)",
                  sorted(others_asked) == sorted(others) and (models_here / "Qwen3-8B-Q4_K_M.gguf").read_bytes() == others["/llm.gguf"]
                  and (models_here / "seg.onnx").read_bytes() == others["/seg.onnx"] and (models_here / "emb.onnx").read_bytes() == others["/emb.onnx"],
                  (others_asked, sorted(p.name for p in models_here.iterdir())))
            text = window.file.read_text()
            check("private before it is fetched: « Auto » kept for the minutes, nothing saved for them (D219)", "minutes_provider" not in text, text)
            press(browser, "settings-link")
            coming = wait_for(browser, lambda b: "Téléchargement en cours" in b.execute_script(state), 5)
            # Refaire le réglage answered while it comes: the model come, the page read again
            # meanwhile, the answer stays the user's.
            press(browser, "welcome-again")
            until_question(browser)
            browser.execute_script("document.querySelector('#welcome input[value=rarely]').click()")
            # Come; the page read again, as a model come or a fetch ended does: its drawing then
            # given a second to end. Settings left, nothing of them is there to ask for it.
            came = wait_for(browser, lambda b: fetched.exists(), 15)
            browser.execute_script("refresh()")
            time.sleep(1)
            check("the model come while the assistant is answered: the answer chosen stays, never drawn over",
                  came and browser.execute_script(picked) == "rarely", browser.execute_script(picked))
            press(browser, "welcome-skip")
            ready = wait_for(browser, lambda b: "Prêt" in b.execute_script(state), 15)
            check("whole: said coming in Settings, then ready there, checked against its fingerprint",
                  coming and ready and fetched.read_bytes() == right and wait_for(browser, lambda b: "Modèle prêt" in notified.read_text(), 5),
                  browser.execute_script(state))

        # 8. Connected, no service chosen afterwards: the first meeting's minutes say none is chosen,
        # and open Settings.
        window = started("unchosen")
        with window as browser:
            until_question(browser)
            browser.execute_script("document.querySelector('#welcome input[value=rarely]').click()")
            press(browser, "welcome-next")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#welcome input[name=writer]"), 5)
            browser.execute_script("document.querySelector('#welcome input[value=service]').click()")
            press(browser, "welcome-next")
            wait_for(browser, lambda b: "Mode connecté" in b.execute_script(summary), 5)
            press(browser, "welcome-go")
            wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 10)
            first = WORK / "welcome-unchosen" / "2026-10-28_09-00"
            session(first, now - dt.timedelta(hours=1), 3, {"local.wav": 1000})
            (first / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n'
            )
            browser.execute_script(f"location.hash = '#/meeting/{first.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"), 10)
            press(browser, "make-minutes")
            # Asked from its page in front: Settings opened say it, never a notification (D25, D92).
            opened = wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 10)
            time.sleep(1)
            told = "Aucun modèle choisi pour les comptes rendus" in notified.read_text()
            check("connected, no service chosen after: the first meeting's minutes open Settings, nothing notified from its page in front (D92)",
                  not told and opened and not (first / "minutes.md").exists() and "minutes_provider" not in window.file.read_text(),
                  (notified.read_text()[-300:], window.file.read_text()))
    finally:
        monitor.terminate()
        monitor.wait(timeout=10)
        for server in servers:
            server.shutdown()
