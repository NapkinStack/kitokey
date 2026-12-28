"""The window's e2e: settings (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import http.server
import re
import subprocess
import threading
import time
from selenium.common.exceptions import NoSuchWindowException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.support.select import Select
from e2e.look import SETTINGS_OVERFLOW, axe_violations, shot, tabs_underlined
from e2e.page import TOAST_WATCH, away, service_checked, choose, chosen, press, said_in_place, toast_now, toast_said
from e2e.redo import ServiceAnswer
from e2e.report import check
from e2e.standins import BINARY, WORK, own_engine
from e2e.window import Window, session, tray_labels, wait_for


# Settings' groups (D95), in D123's tabs: the tabs' names, in order; the tab the transcription model's state is
# said in and the one that folds the developer mode, its switch folded; the tab of each line named arguments[0] —
# said once (#782).
SETTINGS_GROUPS = """const tab = (e) => { const p = e?.closest('#settings [role=tabpanel]'); return p ? document.getElementById(p.getAttribute('aria-labelledby'))?.textContent.trim() ?? null : null; };
return [[...document.querySelectorAll('#settings [role=tablist] [role=tab]')].map(t => t.textContent.trim()),
  tab(document.getElementById('model-state')),
  tab(document.getElementById('developer')),
  document.getElementById('developer')?.getClientRects().length ?? null,
  [...document.querySelectorAll('#settings .name')].filter(n => n.textContent === arguments[0]).map(n => tab(n))]"""


def meeting_language(now: dt.datetime) -> None:
    """AC. The language meetings are spoken in, and each meeting's own (D65)."""
    print("AC. the meetings' language in Settings, a meeting's own on its page, told to the transcription (D65)")
    meetings = WORK / "speaking"
    heard = meetings / "2026-10-27_14-00"
    session(heard, now - dt.timedelta(days=1), 0.1, {"local.wav": 1000})
    model = WORK / "speaking-model.bin"
    model.write_bytes(b"\0" * 16)
    window = Window(meetings, "fr_FR.UTF-8", f'reminder = false\nmodel = "{model}"\n')
    args = WORK / "hearing-args"
    told = lambda: args.read_text() if args.exists() else ""
    with window as browser:
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meetings-language"), 10)
        offered = [o.text for o in Select(browser.find_element(By.ID, "meetings-language")).options]
        label = browser.execute_script("return document.querySelector('label[for=meetings-language]')?.textContent")
        check("Settings offer the meetings' language, detected by default, French and English first, labelled",
              offered[:3] == ["Détection automatique", "Français", "English"] and label == "Langue des réunions"
              and Select(browser.find_element(By.ID, "meetings-language")).first_selected_option.text == "Détection automatique", (offered, label))
        choose(browser, "meetings-language", "en")
        saved = wait_for(browser, lambda b: 'meeting_language = "en"' in window.file.read_text(), 5)
        check("chosen, it is the settings' default", saved, window.file.read_text())
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-language"), 10)
        own = Select(browser.find_element(By.ID, "meeting-language"))
        check("a meeting's page offers its own language, the settings' by default — the language they name said",
              own.first_selected_option.text == "English, selon les Réglages" and not (heard / "language").exists(), own.first_selected_option.text)
        choose(browser, "meeting-language", "de")
        written = wait_for(browser, lambda b: (heard / "language").exists() and (heard / "language").read_text() == "de\n", 5)
        check("chosen on its page, the meeting's language file holds its code alone", written)
        args.unlink(missing_ok=True)
        press(browser, "make-transcript")
        made = wait_for(browser, lambda b: (heard / "transcript.jsonl").exists() and "--language" in told(), 15)
        check("its transcript is heard in the meeting's own language", made and "--language de" in told(), told())
        choose(browser, "meeting-language", "")
        removed = wait_for(browser, lambda b: not (heard / "language").exists(), 5)
        # Flaky once in five full runs, never alone (#735): a miss says what the page, the folder and
        # the shell's log said, so that its cause is read, not guessed.
        def said_then() -> dict:
            # Each part read on its own: one that raises — the file gone between two looks, a log cut
            # inside a character, a page that does not answer — says why, and never stops the run.
            def part(read):
                try:
                    return read()
                except Exception as why:  # noqa: BLE001 — a diagnostic never raises
                    return repr(why)
            return {
                "page": part(lambda: browser.execute_script(
                    "const p = document.getElementById('meeting-language'), s = document.getElementById('language-said');"
                    " return [p && p.value, s && s.textContent]")),
                "language": part(lambda: (heard / "language").read_text()),
                "makings": part(lambda: browser.execute_async_script(
                    "const done = arguments[arguments.length - 1];"
                    " window.__TAURI__.core.invoke('makings').then(done, (why) => done(String(why)))")),
                "log": part(lambda: [line for log in sorted((WORK / "state" / "kitokey" / "logs").glob("*.jsonl"))
                                     for line in log.read_text(errors="replace").splitlines()
                                     if any(word in line for word in ("language_set", "\"WARN\"", "\"ERROR\"", "panicked"))][-8:]),
            }
        check("« …, selon les Réglages »: the file removed", removed, None if removed else said_then())
        args.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})", heard.name, str(model))
        again = wait_for(browser, lambda b: "--language" in told(), 15)
        check("made again with none of its own: heard in the settings' language", again and "--language en" in told(), told())
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meetings-language"), 10)
        choose(browser, "meetings-language", "")
        wait_for(browser, lambda b: "meeting_language =" not in window.file.read_text(), 5)
        args.unlink(missing_ok=True)
        browser.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})", heard.name, str(model))
        detected = wait_for(browser, lambda b: told() != "", 15)
        check("« Détectée »: no language told, the engine detects it", detected and "--language" not in told() and "meeting_language =" not in window.file.read_text(), (told(), window.file.read_text()))
        refused = [browser.execute_script(
            "return window.__TAURI__.core.invoke('language_set', {name: arguments[0], language: arguments[1]}).then(() => 'kept', (why) => String(why))", heard.name, text)
            for text in ("Deutsch", "zz")]
        check("a text that is not a code of ISO 639-1 is refused, nothing written", "kept" not in refused and not (heard / "language").exists(), refused)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-language"), 10)
        # By script, in one step: the page may be drawn again between finding the list and reading it.
        said = browser.execute_script("const p = document.getElementById('meeting-language'); return p.options[p.selectedIndex].text")
        check("the settings detecting it, the page says « Détection automatique », the words Settings use (#1074)", said == "Détection automatique", said)
        # Refused on its page (the shell's refusal stood in for, each refusal its own words): said, and
        # still said once the page is drawn again; a second refusal says its own; a choice saved says
        # none; gone once the page is left (#841, the rule of #655's fix).
        refusing = ("const real = window.__TAURI__.core; let n = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                    " asked === 'language_set' ? Promise.reject(`refused ${++n}`) : real.invoke(asked, ...rest) };"
                    " window.restore = () => { window.__TAURI__.core = real; };")
        sentence = lambda b: b.execute_script("const s = document.getElementById('language-said'); return s ? s.textContent : ''")
        drawn_again = lambda: (browser.execute_async_script("const done = arguments[arguments.length - 1]; refresh().then(done)"), time.sleep(0.5))
        value = lambda: browser.execute_script("return document.getElementById('meeting-language').value")
        browser.execute_script(refusing)
        choose(browser, "meeting-language", "fr")
        refused_now = wait_for(browser, lambda b: "refused 1" in sentence(b), 5)
        drawn_again()
        kept = sentence(browser)
        check("a language refused on its page: said, still said once the page is drawn again, the list back",
              refused_now and "refused 1" in kept and not (heard / "language").exists() and value() == "", kept)
        choose(browser, "meeting-language", "de")
        wait_for(browser, lambda b: "refused 2" in sentence(b), 5)
        drawn_again()
        kept = sentence(browser)
        check("refused again: its own refusal said in place of the first, still after a redraw", "refused 2" in kept and "refused 1" not in kept, kept)
        browser.execute_script("window.restore()")
        # Left, then come back to (#1306): the list's address, then the meeting's again in the same tick, as a run under load
        # can go — the list's drawing overtaken by the page's before it reads its listing. The page's own drawing waited for.
        browser.execute_script("document.getElementById('meeting-language').dataset.before = ''")
        browser.execute_script(f"location.hash = '#/'; setTimeout(() => {{ location.hash = '#/meeting/{heard.name}'; }}, 0)")
        wait_for(browser, lambda b: b.execute_script(
            "const p = document.getElementById('meeting-language'); return document.body.dataset.at === 'page' && !!p && !('before' in p.dataset)"), 10)
        check("the page left and come back to: the refusal no longer said", sentence(browser) == "", sentence(browser))
        # Saved: the very language just refused, chosen again — the list put back must not keep it
        # from being heard as a change (#843).
        browser.execute_script(refusing)
        choose(browser, "meeting-language", "fr")
        wait_for(browser, lambda b: "refused 1" in sentence(b), 5)
        browser.execute_script("window.restore()")
        choose(browser, "meeting-language", "fr")
        saved = wait_for(browser, lambda b: (heard / "language").exists() and (heard / "language").read_text() == "fr\n", 5)
        drawn_again()
        try:
            language = (heard / "language").read_text(errors="replace")
        except OSError as why:
            language = repr(why)
        check("refused, then the same language chosen again: saved, no refusal said, after a redraw too (#843)", saved and sentence(browser) == "",
              {"saved": saved, "language": language, "list": value(), "said": sentence(browser)})
        choose(browser, "meeting-language", "")
        wait_for(browser, lambda b: not (heard / "language").exists(), 5)
    # SpeechAnalyzer hears (a program in its place, as X has it): it detects none, and hears French
    # and English alone — the system's when nothing names another (D64).
    program = WORK / "speaking-speech"
    program.write_text("#!/bin/sh\necho '{\"available\":true,\"installed\":true,\"supported\":true}'\n")
    program.chmod(0o755)
    window = Window(meetings, "fr_FR.UTF-8", f'reminder = false\nmodel = "{model}"\nengine = "speechanalyzer"\nmeeting_language = "de"\n')
    window.env.update(KITOKEY_SPEECH=str(program))
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-language"), 10)
        offered = [o.text for o in Select(browser.find_element(By.ID, "meeting-language")).options]
        check("SpeechAnalyzer hearing: the page says the system's language, never « Détection automatique », and offers French and English alone (#1074)",
              offered == ["Français, selon les Réglages", "Français", "English"], offered)
    with window as browser:
        press(browser, "settings-link")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meetings-language"), 10)
        chosen = browser.execute_script("const p = document.getElementById('meetings-language'); return p.selectedIndex < 0 ? '' : p.options[p.selectedIndex].text")
        check("Settings too: the meetings' language SpeechAnalyzer does not hear stays chosen, said as heard",
              chosen == "Deutsch (SpeechAnalyzer transcrit en celle du système)", chosen)
    # Its own language written while Whisper heard, one SpeechAnalyzer does not hear: said as heard.
    (heard / "language").write_text("de\n")
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-language"), 10)
        own = Select(browser.find_element(By.ID, "meeting-language")).first_selected_option.text
        check("a meeting's own language SpeechAnalyzer does not hear: kept, said with the one it hears", own == "Deutsch (SpeechAnalyzer transcrit en Français)", own)
    (heard / "language").unlink()


def app_language(now: dt.datetime) -> None:
    """AF. The language Kitokey speaks, chosen in Settings, the system's by default (D64)."""
    print("AF. the app's language chosen in Settings: spoken at once and after a restart, never the meetings' (D64)")
    meetings = WORK / "speaking-app"
    heard = meetings / "2026-10-28_09-00"
    session(heard, now - dt.timedelta(days=1), 0.1, {"local.wav": 1000})
    model = WORK / "speaking-app-model.bin"
    model.write_bytes(b"\0" * 16)
    # SpeechAnalyzer heard here as on a Mac with its model (as X has it): told a language, never detecting one.
    program, asked = WORK / "speaking-app-speech", WORK / "speaking-app-asked"
    program.write_text(f"""#!/bin/sh
echo "$@" >> '{asked}'
echo '{{"available":true,"installed":true,"supported":true}}'
""")
    program.chmod(0o755)
    window = Window(meetings, "fr_FR.UTF-8", f'reminder = false\nmodel = "{model}"\nengine = "speechanalyzer"\n')
    window.env.update(KITOKEY_SPEECH=str(program))
    args = WORK / "hearing-args"
    told = lambda: args.read_text() if args.exists() else ""
    french = ["Ouvrir Kitokey", "Démarrer un enregistrement", "Transcrire le dernier enregistrement",
              "Rédiger le compte rendu du dernier enregistrement", "Quitter Kitokey"]
    english = ["Open Kitokey", "Start recording", "Transcribe last recording", "Write summary of last recording", "Quit Kitokey"]
    sections = lambda b: b.execute_script("return [document.getElementById('settings-link').textContent, document.documentElement.lang]")
    redo = lambda b: b.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: arguments[0], model: arguments[1]})", heard.name, str(model))

    def by_settings(b, ready: str) -> str:
        """The transcript made again by whoever the settings name to hear (D59): what it was told."""
        args.unlink(missing_ok=True)
        count = notified.read_text().count(ready)
        away(b, lambda: (b.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", heard.name),
                         wait_for(b, lambda b: told() != "" and notified.read_text().count(ready) > count, 15)))
        return told()

    notified = WORK / "notified-language"
    monitor = subprocess.Popen(["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
                               stdout=open(notified, "w"), stderr=subprocess.DEVNULL)
    try:
        with window as browser:
            # The menu and the page, both: the window's first drawing can come after the tray's labels (#1131).
            spoken = wait_for(browser, lambda b: tray_labels() == french and sections(b) == ["Réglages", "fr"], 10)
            check("started in French, the system's: the window and the tray's menu speak it", spoken,
                  (tray_labels(), sections(browser)))
            press(browser, "settings-link")
            wait_for(browser, lambda b: b.find_elements(By.ID, "app-language"), 10)
            pick = Select(browser.find_element(By.ID, "app-language"))
            label = browser.execute_script("return document.querySelector('label[for=app-language] .name')?.textContent")
            check("Settings offer the language, the system's by default, each other in its own",
                  [o.text for o in pick.options] == ["Langue du système", "Français", "English"]
                  and pick.first_selected_option.get_attribute("value") == "" and label == "Langue de Kitokey",
                  ([o.text for o in pick.options], label))
            grouped = browser.execute_script(SETTINGS_GROUPS, "Modèle de transcription")
            fr_tabs = ["Enregistrement", "Moteurs", "Après un enregistrement", "Partage", "Confidentialité", "Général"]
            check("Settings in its six tabs, in order; the model's state said once, in « Moteurs » (#782);"
                  " « Avancé » folded in « Général » (D95, D123)",
                  grouped == [fr_tabs, fr_tabs[1], fr_tabs[5], 0, [fr_tabs[1]]], grouped)
            # The keyboard alone (WAI-ARIA APG, Disclosure): Tab from Settings' top to « Avancé », Enter
            # unfolds it, Tab reaches its switch; each stop's focus seen.
            browser.execute_script("document.querySelector('#settings input, #settings select, #settings button').focus()")
            # The focus seen, measured: its ring drawn — an outline or a shadow, or a field's border turned 2 px (D162) —,
            # on the element or on the choice that holds it; `:focus-visible` alone is true under `outline: none` (WCAG 2.4.7).
            stop = ("const ring = (n) => { if (!n) return false; const s = getComputedStyle(n);"
                    " return (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) || s.boxShadow !== 'none'"
                    " || (n.matches('input, select, textarea') && parseFloat(s.borderTopWidth) >= 2); };"
                    "const e = document.activeElement;"
                    "return [e.id || e.className || e.tagName, e.matches(':focus-visible') && (ring(e) || ring(e.closest('.choice')))]")
            stops = []
            for _ in range(80):
                ActionChains(browser).send_keys(Keys.TAB).perform()
                stops.append(browser.execute_script(stop))
                if stops[-1][0] == "general-advanced":
                    break
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            opened = browser.find_element(By.ID, "general-advanced").get_attribute("aria-expanded")
            # Unfolded, « Avancé » holds « Refaire la configuration » first, then the switch (D123).
            for _ in range(2):
                ActionChains(browser).send_keys(Keys.TAB).perform()
                stops.append(browser.execute_script(stop))
            print(f"        Settings' stops: {[name for name, _ in stops]}")
            check("by the keyboard alone: Tab reaches « Avancé », Enter unfolds it, Tab reaches « Refaire la configuration » then its switch;"
                  " the focus seen at each stop (D95, D123)",
                  stops[-3][0] == "general-advanced" and opened == "true" and [n_ for n_, _ in stops[-2:]] == ["welcome-again", "developer"]
                  and all(seen_ for _, seen_ in stops),
                  (opened, [s_ for s_ in stops if not s_[1]] or stops[-4:]))
            press(browser, "general-advanced")
            away(browser, lambda: (redo(browser), wait_for(browser, lambda b: "Transcription prête" in notified.read_text(), 15)))
            before = by_settings(browser, "Transcription prête")
            spoke = len(asked.read_text())
            choose(browser, "app-language", "en")
            saved = wait_for(browser, lambda b: 'language = "en"' in window.file.read_text(), 5)
            named = lambda b: b.execute_script("return document.querySelector('label[for=app-language] .name')?.textContent")
            # The page drawn again once SpeechAnalyzer has said what it offers: a moment after the sidebar.
            spoken = wait_for(browser, lambda b: sections(b) == ["Settings", "en"] and named(b) == "Kitokey language", 5)
            label = named(browser)
            check("English chosen: written, and the window speaks it at once — the choice keeps the focus",
                  saved and spoken and label == "Kitokey language"
                  and browser.execute_script("return document.activeElement.id") == "app-language",
                  (window.file.read_text(), sections(browser), label))
            grouped = browser.execute_script(SETTINGS_GROUPS, "Transcription model")
            en_tabs = ["Recording", "Engines", "After a recording", "Sharing", "Privacy", "General"]
            check("in English too: its six tabs, in order (D95, D123)",
                  grouped == [en_tabs, en_tabs[1], en_tabs[5], 0, [en_tabs[1]]], grouped)
            check("the tray's menu speaks it at once, with no restart", wait_for(browser, lambda b: tray_labels() == english, 5), tray_labels())
            mark = len(notified.read_text())
            after = by_settings(browser, "Transcript ready")
            check("a notification speaks it", "Transcript ready" in notified.read_text()[mark:] and "Transcription prête" not in notified.read_text()[mark:],
                  notified.read_text()[mark:][-300:])
            check("SpeechAnalyzer hears the meeting in the system's language, before and after: never the app's",
                  "--engine speechanalyzer --language fr" in before and after == before, (before, after))
            check("and is asked of the system's language alone", "status fr-FR" in asked.read_text()[spoke:] and "en-" not in asked.read_text(), asked.read_text())
            main = browser.current_window_handle
            browser.execute_script("document.getElementById('small-link').click()")
            wait_for(browser, lambda b: len(b.window_handles) == 2, 5)
            browser.switch_to.window([h for h in browser.window_handles if h != main][0])
            wait_for(browser, lambda b: b.find_elements(By.ID, "small-record"), 5)
            small = [browser.find_element(By.ID, "small-record").get_attribute("aria-label"), browser.execute_script("return document.documentElement.lang")]
            check("the bar speaks it", small == ["Record", "en"], small)
            try:
                browser.find_element(By.ID, "small-full").click()
            except NoSuchWindowException:
                pass  # the small window goes with the click
            browser.switch_to.window(main)
            wait_for(browser, lambda b: len(b.window_handles) == 1, 5)
            # The first run, opened again from Settings (D227): its words in the language chosen.
            browser.execute_script("location.hash = '#/welcome/again'")
            asking = "return document.getElementById('welcome-heading')?.textContent"
            asked_in = wait_for(browser, lambda b: b.execute_script(asking) == "Your meetings stay on this computer.", 5)
            check("the first run speaks it", asked_in, browser.execute_script(asking))
            browser.execute_script("location.hash = '#/'")
        # A service hears from now on, one on this computer: agreed, no key (D43).
        window.file.write_text(window.file.read_text().replace('engine = "speechanalyzer"', 'engine = "service"')
                               + 'transcription_provider = "http://127.0.0.1:9/v1"\ntranscription_model = "hears"\n')
        with window as browser:
            # The menu and the page, both: the window's first drawing can come after the tray's labels (#1131).
            spoken = wait_for(browser, lambda b: tray_labels() == english and sections(b) == ["Settings", "en"], 10)
            check("started again, the system still French: it speaks the one chosen", spoken, (tray_labels(), sections(browser)))
            press(browser, "settings-link")
            wait_for(browser, lambda b: b.find_elements(By.ID, "app-language"), 10)
            kept = Select(browser.find_element(By.ID, "app-language")).first_selected_option.text
            check("Settings say the one chosen", kept == "English", kept)
            before = by_settings(browser, "Transcript ready")
            choose(browser, "app-language", "")
            back = wait_for(browser, lambda b: "language" not in window.file.read_text() and sections(b) == ["Réglages", "fr"], 5)
            menu = wait_for(browser, lambda b: tray_labels() == french, 5)
            check("the system's again: the key gone, French at once in the window and the menu", back and menu,
                  (window.file.read_text(), sections(browser), tray_labels()))
            after = by_settings(browser, "Transcription prête")
            check("a service is told the same before and after: no language, the meetings' naming none",
                  "--provider http://127.0.0.1:9/v1" in before and after == before and "--language" not in after, (before, after))
            refused = browser.execute_script(
                "return window.__TAURI__.core.invoke('settings_saved', {change: {language: 'de'}}).then(() => 'kept', (why) => String(why))")
            check("a language it does not speak is refused, nothing written", refused != "kept" and "language" not in window.file.read_text(), refused)
    finally:
        monitor.terminate()
        monitor.wait(timeout=10)


def settings_tabbed(now: dt.datetime) -> None:
    """DA. D123, criterion 1: Settings in six tabs, WAI-ARIA's tabs pattern (the design system's, #1334) — « Enregistrement »,
    « Moteurs », « Après un enregistrement » (D246), « Partage », « Confidentialité », « Général » —; each setting of today in its tab,
    the channels in « Partage »; a tab its own address (`#/settings/<tab>`), followed without a step in the history;
    « Général » ending on « À propos »: the version, the licence and its source, the components' licences, the privacy
    policy — each a closed address the shell opens —, and how the updates come on this system."""
    print("DA. Settings in six tabs, each setting in its own, a tab its address, « À propos » last (D123)")
    meetings = WORK / "tabbed"
    meetings.mkdir(exist_ok=True)
    browsed = WORK / "browsed.txt"
    homes = {
        "recording": ["reminder", "check-sound-open", "offer", "shortcut"],
        "listening": ["transcription-title", "meetings-language", "minutes-online", "minutes-offered", "offered-toggle", "voices-told"],
        "after": ["after-title", "formats-title"],
        "sharing": ["destinations", "choose-export"],
        "storage": ["choose-sessions", "keep"],
        "general": ["app-language", "appearance", "single-keys", "general-advanced", "developer", "welcome-again", "app-version",
                    "about-source", "about-licences", "about-privacy"],
    }
    listed = ("const l = document.querySelector('#settings [role=tablist]'); if (!l) return null;"
              " const t = [...l.querySelectorAll('[role=tab]')];"
              " return {label: l.getAttribute('aria-label'), names: t.map((x) => x.textContent.trim()), keys: t.map((x) => x.dataset.key),"
              " chosen: t.map((x) => x.getAttribute('aria-selected') === 'true'),"
              " shown: t.map((x) => { const p = document.getElementById(x.getAttribute('aria-controls')); return !!p && !p.hidden; })}")
    home_of = ("return arguments[0].map((id) => { const e = document.getElementById(id); const p = e?.closest('[role=tabpanel]');"
               " const t = p ? document.getElementById(p.getAttribute('aria-labelledby')) : null; return [id, t?.dataset.key ?? null]; })")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\ndeveloper = true\n") as browser:
        browser.execute_script("location.hash = '#/settings'")
        drawn = wait_for(browser, lambda b: b.execute_script(listed) is not None, 10)
        at_first = browser.execute_script("return [history.length, location.hash]")
        seen = browser.execute_script(listed)
        heading = browser.execute_script("const h = document.querySelector('#settings h1'); return h ? [h.textContent, h.getClientRects().length > 0] : null")
        check("Settings say their title, « Réglages », as the page's heading (D151, the UX audit's m7)", heading == ["Réglages", True], heading)
        check("Settings open on six tabs in their order, the first chosen, a list named « Réglages » (D123)",
              drawn and seen["names"] == ["Enregistrement", "Moteurs", "Après un enregistrement", "Partage", "Confidentialité", "Général"]
              and seen["chosen"] == [True] + [False] * 5 and seen["shown"] == seen["chosen"] and seen["label"] == "Réglages", seen)
        # One column (D246; how it is laid out is EH's), in French, the longest, at the window's 1100 px: none cut off;
        # « Confidentialité »'s section keeps its full name as its heading.
        row = browser.execute_script(
            "const l = document.querySelector('#settings [role=tablist]'); const t = [...l.querySelectorAll('[role=tab]')];"
            " const p = document.getElementById(t[4].getAttribute('aria-controls'));"
            " return {width: innerWidth, lefts: new Set(t.map((x) => Math.round(x.getBoundingClientRect().left))).size,"
            " cut: l.scrollWidth > l.clientWidth + 1, heading: p?.querySelector('h2, h3')?.textContent.trim()}")
        check("Settings' tabs in one column in French at 1100 px, none cut off; « Confidentialité »'s heading « Stockage et confidentialité » (D123)",
              row["lefts"] == 1 and not row["cut"] and row["heading"] == "Stockage et confidentialité", row)
        # Narrower than its row (420 px, WCAG 1.4.10): a row that wraps, all six in sight, none scrolled; the rows in
        # the page's order, read as the arrows go; a tab chosen moves none (NN/g: rows that jump) — coordinator, 2026-11-29.
        size = browser.get_window_size()
        browser.set_window_size(420, 700)
        laid = ("const l = document.querySelector('#settings [role=tablist]'); const c = document.getElementById('settings');"
                " if (!l || !l.getClientRects().length) return null; const b = l.getBoundingClientRect(), w = c.getBoundingClientRect();"
                " const t = [...l.querySelectorAll('[role=tab]')].map((x) => { const r = x.getBoundingClientRect();"
                " return [x.dataset.key, Math.round(r.top), Math.round(r.left), r.left >= b.left - 0.5 && r.right <= b.right + 0.5 && r.left >= w.left - 0.5 && r.right <= w.right + 0.5]; });"
                " return {tabs: t, scrolled: l.scrollWidth > l.clientWidth + 1, rows: new Set(t.map((x) => x[1])).size}")
        wait_for(browser, lambda b: b.execute_script(laid) is not None, 5)
        narrow = browser.execute_script(laid)
        order = [key for key, *_ in sorted(narrow["tabs"], key=lambda t: (t[1], t[2]))] if narrow else None
        moved = []
        for key in homes:
            browser.execute_script("document.querySelector(`#settings [role=tab][data-key=${arguments[0]}]`)?.click()", key)
            again = browser.execute_script(laid)
            if again is None or [t[:3] for t in again["tabs"]] != [t[:3] for t in narrow["tabs"]]:
                moved.append([key, again and again["tabs"]])
        check("Settings' tabs at 420 px: wrapped, all six inside the page and its list, none scrolled; read in the arrows' order;"
              " a tab chosen moves none (D123, WCAG 1.4.10)",
              narrow is not None and all(t[3] for t in narrow["tabs"]) and not narrow["scrolled"] and narrow["rows"] > 1
              and order == list(homes) and moved == [], (narrow, order, moved))
        tabs_underlined(browser, "#settings", "420 px: Settings' tabs")
        browser.set_window_size(size["width"], size["height"])
        browser.execute_script("document.querySelector('#settings [role=tab][data-key=recording]')?.click()")
        everything = [id for ids in homes.values() for id in ids]
        found = dict(browser.execute_script(home_of, everything))
        misplaced = {id: found.get(id) for key, ids in homes.items() for id in ids if found.get(id) != key}
        check("each setting of today in its tab, the channels in « Partage », « Refaire la configuration » under « Général »'s « Avancé » (D123)",
              drawn and misplaced == {}, misplaced)
        # Each tab its address; a choice followed without a step in the history (sam, #1334).
        def chosen_key(b):
            got = b.execute_script(listed)
            return got["keys"][got["chosen"].index(True)] if got and True in got["chosen"] else None
        routed = []
        for key in homes:
            browser.execute_script("location.hash = arguments[0]", f"#/settings/{key}")
            wait_for(browser, lambda b, key=key: chosen_key(b) == key, 5)
            routed.append([key, chosen_key(browser)])
        check("#/settings/<tab> opens that tab (D123)", routed == [[key, key] for key in homes], routed)
        browser.execute_script("location.hash = '#/settings/recording'")
        wait_for(browser, lambda b: b.execute_script(listed) is not None, 5)
        before = browser.execute_script("return history.length")
        browser.execute_script("document.querySelector('#settings [role=tab][data-key=sharing]')?.click()")
        time.sleep(0.3)
        after = browser.execute_script("return [history.length, location.hash]")
        check("a tab chosen: its address in the bar, no step added to the history, Settings opened with none (D123)",
              after == [before, "#/settings/sharing"] and at_first[1] in ("#/settings", "#/settings/recording"), (at_first, before, after))
        # « À propos », last of « Général ».
        browser.execute_script("location.hash = '#/settings/general'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "about-source"), 5)
        about = browser.execute_script(
            "const a = document.getElementById('about'); if (!a) return null; const g = document.querySelector('#settings [role=tabpanel]:not([hidden])');"
            " return {last: !!g && a.closest('[role=tabpanel]') === g && g.lastElementChild.contains(a) && !a.nextElementSibling, text: a.textContent}")
        check("« À propos » last of « Général »: the version, « Logiciel libre sous GPL v3 », the updates by the system's package manager (Copr, PPA) on Linux (D123)",
              about is not None and about["last"] and "Version" in about["text"] and "Logiciel libre sous GPL v3" in about["text"]
              and "par le gestionnaire de paquets de votre système (Copr, PPA)" in about["text"], about)
        # Three buttons side by side: each apart from the next, as every row of buttons (--sp-2).
        gaps = browser.execute_script(
            "const r = ['about-source', 'about-licences', 'about-privacy'].map((id) => document.getElementById(id)?.getBoundingClientRect());"
            " return r.every(Boolean) ? r.slice(1).map((b, i) => Math.round(b.top >= r[i].bottom ? b.top - r[i].bottom : b.left - r[i].right)) : null")
        check("« À propos »'s three buttons apart, 8 px at least between two (D123)", gaps is not None and all(g >= 8 for g in gaps), gaps)
        browsed.unlink(missing_ok=True)
        for link in ("about-source", "about-licences", "about-privacy"):
            # Pressed when there: a link missing fails the check below, it does not stop the scenario.
            if browser.find_elements(By.ID, link):
                press(browser, link)
                time.sleep(0.4)
        handed = browsed.read_text().split() if browsed.exists() else []
        check("« Code source », « Licences des composants », « Politique de confidentialité »: each its closed address, opened by the shell (D123)",
              handed == ["https://github.com/NapkinStack/kitokey",
                         "https://github.com/NapkinStack/kitokey/blob/main/modules/shell/THIRD-PARTY-NOTICES.html",
                         "https://kitokey.com/fr/privacy/"], handed)
        # The page cannot hand the shell an address of its own.
        refused = browser.execute_async_script(
            "const done = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('about_open', { which: 'https://example.org' }).then(() => done('opened'), (why) => done('refused'))")
        check("an address of the page's own is refused (D123)", refused == "refused" and (browsed.read_text().split() if browsed.exists() else []) == handed, refused)
        # Installed, « Licences des composants » opens the notice its package laid beside the program, from the disk:
        # Windows' layout, the program's own folder; the others are the shell's tests' (D208).
        notice = BINARY.resolve().parent / "THIRD-PARTY-NOTICES-kitokey.html"
        browsed.unlink(missing_ok=True)
        notice.write_text("<p>The components' licences</p>")
        try:
            if browser.find_elements(By.ID, "about-licences"):
                press(browser, "about-licences")
                time.sleep(0.4)
        finally:
            notice.unlink(missing_ok=True)
        opened = browsed.read_text().split("\n")[:-1] if browsed.exists() else []
        check("« Licences des composants »: the notice laid beside the program, opened from the disk, not the forge (D208)",
              opened == [str(notice)], opened)
        for key in homes:
            browser.execute_script("location.hash = arguments[0]", f"#/settings/{key}")
            time.sleep(0.4)
            found = axe_violations(browser)
            check(f"« {key} »: no violation of axe's WCAG 2.2 A and AA rules (D123)", found == [], found)


def settings_folded(now: dt.datetime) -> None:
    """BN. Settings after D95, what the 0.2.5 audit still saw (#782): « Modèles à télécharger » folded, a
    disclosure (ARIA APG) that stays as the user left it when the page is drawn again; « Refaire le
    réglage » in « Général », not among the models."""
    print("BN. Settings: « Modèles à télécharger » folded, kept as left when drawn again; « Refaire le réglage » in « Général » (#782)")
    taping = WORK / "settings-folded"
    taping.mkdir()
    toggle = ("const t = document.getElementById('offered-toggle'), l = document.getElementById('offered');"
              " return {toggle: !!t, expanded: t && t.getAttribute('aria-expanded'), controls: t && t.getAttribute('aria-controls'),"
              " name: t && t.textContent.trim(), list: !!l && l.getClientRects().length > 0, rows: l ? l.querySelectorAll('li').length : 0}")
    card = ("const b = document.getElementById('welcome-again'); const c = b && b.closest('section.card');"
            " return c ? c.querySelector('h2').textContent : null")
    with Window(taping, "fr_FR.UTF-8", 'after = "nothing"\n') as browser:
        browser.execute_script("location.hash = '#/settings/listening'")
        drawn = wait_for(browser, lambda b: b.find_elements(By.ID, "model") and b.find_element(By.ID, "model").is_displayed(), 10)
        got = browser.execute_script(toggle)
        check("« Modèles à télécharger » folded at first: a disclosure, closed, its list not shown (#782)",
              drawn and got["toggle"] and got["expanded"] == "false" and got["controls"] == "offered" and got["name"] == "Modèles à télécharger"
              and not got["list"] and got["rows"] > 0, got)
        if got["toggle"]:
            press(browser, "offered-toggle")
        opened = wait_for(browser, lambda b: b.execute_script(toggle)["list"], 3)
        check("pressed: unfolded, the list shown (#782)", opened and browser.execute_script(toggle)["expanded"] == "true", browser.execute_script(toggle))
        browser.execute_async_script("const done = arguments[0]; refresh().then(() => done(true), () => done(false))")
        check("drawn again: still unfolded, as the user left it (#782)",
              browser.execute_script(toggle)["list"] and browser.execute_script(toggle)["expanded"] == "true", browser.execute_script(toggle))
        check("« Refaire le réglage » in « Général », not among the models (#782)", browser.execute_script(card) == "Général", browser.execute_script(card))


def settings_version(now: dt.datetime) -> None:
    """CJ. Settings' « Général » says Kitokey's version at its foot (#1089), as `--version` says it: « Version
    1.0.0 », secondary text a person can select and copy for support, in French and in English — in « À propos »,
    « Général »'s last part since D123."""
    print("CJ. Settings: « Général » says the version, as --version does, selectable (#1089)")
    said = subprocess.run([str(BINARY), "--version"], capture_output=True, text=True, timeout=30).stdout.strip()
    version = said.removeprefix("kitokey ")
    line = ("const v = document.getElementById('app-version'); const c = v && v.closest('section.card');"
            " return v ? {text: v.textContent, card: c ? c.querySelector('h2').textContent : null,"
            " select: getComputedStyle(v).userSelect, shown: v.getClientRects().length > 0,"
            " last: !!c && c.lastElementChild === v.closest('#about')} : null")
    for locale, card in (("fr_FR.UTF-8", "Général"), ("en_US.UTF-8", "General")):
        taping = WORK / f"settings-version-{locale[:2]}"
        taping.mkdir()
        with Window(taping, locale, 'after = "nothing"\n') as browser:
            browser.execute_script("location.hash = '#/settings/general'")
            wait_for(browser, lambda b: b.execute_script(line) is not None, 10)
            got = browser.execute_script(line)
            check(f"{locale[:2]}: « Version {version} » at the foot of « {card} », shown and selectable (#1089)",
                  bool(version) and got is not None and got["text"] == f"Version {version}" and got["card"] == card
                  and got["shown"] and got["last"] and got["select"] not in ("none",), (said, got))


def settings_narrow_without_model(now: dt.datetime) -> None:
    """BU. Settings at 420 px on a Kitokey with no model on this computer (#868): the guided step for the
    transcription — its way, the model's state and its offer — inside its card, nothing spilling; « Avancé »
    unfolds by a click where the user sees it. In French and in English."""
    print("BU. Settings at 420 px with no model on this computer: the guided step inside its card, « Avancé » unfolds by a click — French and English (#868)")
    # What spills, and the children past it: the box measured, then what goes beyond its right edge.
    past = ("const out = []; for (const e of document.querySelectorAll('#settings *')) {"
            " if (!e.getClientRects().length || ['INPUT', 'SELECT', 'TEXTAREA', 'OPTION'].includes(e.tagName) || e.scrollWidth <= e.clientWidth + 1) continue;"
            " const r = e.getBoundingClientRect(); out.push([e.id || e.className || e.tagName, Math.round(r.width), e.scrollWidth,"
            " [...e.children].filter(c => c.getBoundingClientRect().right > r.right + 0.5).map(c => [c.id || c.className || c.tagName, Math.round(c.getBoundingClientRect().width)])]) }"
            " return out.slice(0, 8)")
    for short, language in (("fr", "fr_FR.UTF-8"), ("en", "en_GB.UTF-8")):
        sessions = WORK / f"narrow-none-{short}"
        sessions.mkdir()
        window = Window(sessions, language)
        # A data folder of its own: no model on this computer, whatever another scenario left.
        window.env["XDG_DATA_HOME"] = str(WORK / f"narrow-none-data-{short}")
        with window as browser:
            browser.set_window_size(420, 900)
            browser.execute_script("location.hash = '#/settings/listening'")
            drawn = wait_for(browser, lambda b: b.find_elements(By.ID, "transcription-on-computer")
                             and b.find_element(By.ID, "transcription-on-computer").is_displayed(), 10)
            missing = browser.execute_script("return document.getElementById('model-state')?.dataset.missing ?? null")
            over = browser.execute_script(SETTINGS_OVERFLOW)
            # What the user sees of a spill: the page, or its pane, scrolled sideways (#868's bar under Settings).
            sideways_ = browser.execute_script(
                "return [document.scrollingElement, document.body, document.getElementById('pane'), document.getElementById('settings')]"
                ".filter((e) => e && e.scrollWidth > e.clientWidth + 1).map((e) => [e.id || e.tagName, e.clientWidth, e.scrollWidth])")
            check(f"{short}, 420 px, no model on this computer: nothing scrolls sideways, the guided step inside its card (#868)",
                  drawn and missing == "true" and sideways_ == [] and over == [],
                  {"missing": missing, "sideways": sideways_, "over": over, "past": browser.execute_script(past)})
            # The state cut in the list is never lost: the whole choice as its tooltip, and said under it.
            said = browser.execute_script(
                "const p = document.getElementById('model'); return [p.title, p.options[p.selectedIndex]?.text ?? null,"
                " document.querySelector('#model-state .says')?.textContent ?? null]")
            whole = {"fr": "pas encore téléchargé", "en": "not downloaded yet"}[short]
            check(f"{short}, 420 px, no model on this computer: the choice whole as the list's tooltip, the state said under it (#868)",
                  said[0] == said[1] and said[0] and said[0].endswith(whole + ")") and said[2] and whole.split()[0] in said[2].lower(), said)
            browser.execute_script("document.getElementById('model').scrollIntoView({block: 'center'})")
            # A short word in its tag stays on one line at 420 px (#1235): « intégré » broke as « intégr / é ».
            tags = browser.execute_script(
                "return [...document.querySelectorAll('#settings code.tag')].filter(t => t.offsetParent).map(t => [t.textContent, t.getClientRects().length,"
                " Math.round(t.getBoundingClientRect().height / (parseFloat(getComputedStyle(t).lineHeight) || 16))])")
            # D149: « Sur cet ordinateur » is said by the listening choice itself, so its « intégré » tag is no longer drawn
            # under it; any tag left (a service's host) still holds on one line.
            check(f"{short}, 420 px: each tag one line, never broken inside its word (#1235); no « intégré » tag under the listening choice (D149)",
                  all(rects == 1 and rows == 1 for _, rects, rows in tags) and not any(t in ("intégré", "built in") for t, _, _ in tags), tags)
            # D222 c1 (D218's control): the model's download its pictogram and verb, its size alone beside it — no host, no brand.
            hf = browser.execute_script("const b = document.getElementById('model-fetch'); return b ? [b.querySelector('img')?.getAttribute('src') ?? null, b.textContent,"
                                        " document.getElementById(b.getAttribute('aria-describedby') ?? '')?.textContent ?? null,"
                                        " !!b.querySelector('svg[data-icon=\"download\"]')] : null")
            check(f"{short}: the model's download its pictogram, its size alone beside it, no host nor brand (D222)",
                  hf and hf[0] is None and hf[3] and "huggingface" not in hf[1] and hf[2] and not re.search(r"[a-z]\.[a-z]", hf[2]), hf)
            shot(browser, f"868-settings-420-{short}")
            # « Avancé » as a person reaches it: scrolled to, then clicked where it shows.
            toggle = browser.find_element(By.ID, "general-advanced")
            browser.execute_script("arguments[0].scrollIntoView({block: 'center'})", toggle)
            try:
                ActionChains(browser).click(toggle).perform()
                clicked = None
            except Exception as why:  # noqa: BLE001 — the check says what stopped the click
                clicked = type(why).__name__
            opened = wait_for(browser, lambda b: b.find_element(By.ID, "general-advanced").get_attribute("aria-expanded") == "true"
                              and b.find_element(By.ID, "developer").is_displayed(), 5)
            check(f"{short}, 420 px, no model on this computer: « Avancé » unfolds by a click (#868)", clicked is None and opened,
                  {"click": clicked, "expanded": toggle.get_attribute("aria-expanded")})


def appearance_chosen(now: dt.datetime) -> None:
    """BP. D98: Settings' « Général » offers the appearance — « Système », « Clair », « Sombre » —; chosen,
    the window takes it at once, the other one than the system says — the system light, then dark —; kept across starts, the bar
    taking it too; « Système » by default, following the system as before."""
    print("BP. Settings: the appearance System, Light or Dark, taken at once, kept across starts, the bar too (D98)")
    ground = "return getComputedStyle(document.documentElement).getPropertyValue('--ground').trim().toUpperCase()"
    grounds = {"light": "#F2F4F7", "dark": "#15171C"}
    # Each choice against the system: « Sombre » while it is light, « Clair » while it is dark.
    for wanted in ("light", "dark"):
        taping = WORK / f"appearance-{wanted}"
        taping.mkdir()
        window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\n')
        # The system's look asked of GTK, as a desktop asks it: WebKitGTK's prefers-color-scheme follows it.
        window.env.update(GTK_THEME="Adwaita:dark" if wanted == "dark" else "Adwaita")
        with window as browser:
            browser.execute_script("location.hash = '#/settings/general'")
            offered = wait_for(browser, lambda b: b.find_elements(By.ID, "appearance"), 10)
            system = "dark" if browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches") else "light"
            other = "light" if system == "dark" else "dark"
            check(f"the system {wanted}: the window says so before any choice (D98)", system == wanted, system)
            pick = browser.find_elements(By.ID, "appearance")
            choices = [(o.get_attribute("value"), o.text) for o in Select(pick[0]).options] if pick else []
            check(f"the system {wanted}: « Général » offers the appearance, « Système » chosen by default (D98)",
                  offered and choices == [("system", "Système"), ("light", "Clair"), ("dark", "Sombre")]
                  and Select(pick[0]).first_selected_option.get_attribute("value") == "system"
                  and browser.execute_script(ground) == grounds[system], (choices, browser.execute_script(ground)))
            browser.execute_script(TOAST_WATCH)
            if pick:
                chosen(browser, "appearance", other)
            taken = wait_for(browser, lambda b: b.execute_script(ground) == grounds[other], 3)
            check(f"the system {wanted}: « {'Clair' if other == 'light' else 'Sombre'} » chosen while the system says the other: the window takes it at once, kept (D98)",
                  taken and f'appearance = "{other}"' in window.file.read_text(), (browser.execute_script(ground), window.file.read_text()))
            # Its own change is what says it (#1472; GNOME Settings, macOS System Settings): no toast, nothing in place.
            time.sleep(1)
            check(f"the system {wanted}: the appearance written says nothing, no toast, no « Enregistré » in place (#1472)",
                  toast_said(browser) == [] and not toast_now(browser)[2] and said_in_place(browser, "Enregistré") == [],
                  (toast_said(browser), toast_now(browser), said_in_place(browser, "Enregistré")))
            shot(browser, f"d98-settings-{other}")
            if pick:
                chosen(browser, "appearance", "system")
            back = wait_for(browser, lambda b: b.execute_script(ground) == grounds[system], 3)
            check(f"the system {wanted}: « Système » chosen again: the system's appearance followed, as before (D98)", back, browser.execute_script(ground))
            if pick:
                chosen(browser, "appearance", other)
            wait_for(browser, lambda b: b.execute_script(ground) == grounds[other], 3)
        # Started again, the bar alone: it takes the appearance kept.
        window.file.write_text(window.file.read_text().replace('window = "full"\n', ""))
        with window as browser:
            bar = wait_for(browser, lambda b: b.find_elements(By.ID, "small-record") and b.execute_script(ground) == grounds[other], 10)
            check(f"the system {wanted}: started again, the bar takes the appearance kept, not the system's (D98)", bar, browser.execute_script(ground))
            shot(browser, f"d98-bar-{other}")


def typed_kept(browser, window: Window, path: str, address: str, what: str) -> None:
    """#1843: a key, an address and a model typed in Settings' form of `path`, not saved, through each drawing that comes
    by itself — 1.2 s after « Record », a model's download ended, another setting saved — and through a save refused; then
    forgotten once saved, and once the form is closed. Its key is never printed: only whether each field holds what was typed."""
    fields = [f"{path}-key", address, f"{path}-model"]
    if not browser.execute_script("return document.getElementById(arguments[0]).checkVisibility()", address):
        press(browser, f"{path}-online")
        choose(browser, f"{path}-service", "own")
    wait_for(browser, lambda b: b.find_element(By.ID, address).is_displayed(), 5)
    download_ends = ("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'makings'"
                     " ? real.invoke(asked, ...rest).then((m) => ({ ...m, model_fetching: { file: 'typed-kept.gguf', held: 1, bytes: 2 } })) : real.invoke(asked, ...rest) };"
                     " readMakings().then(() => { window.__TAURI__.core = real; return readMakings(); });")
    holds = "return arguments[0].map((id, i) => document.getElementById(id)?.value === arguments[1][i])"
    at = "const e = document.activeElement; return [e?.id, e?.selectionStart, e?.selectionEnd]"

    def written(texts: list[str]) -> None:
        for one, text in ((address, texts[1]), (fields[0], texts[0]), (fields[2], texts[2])):  # the key is kept for its address
            browser.find_element(By.ID, one).clear()
            browser.find_element(By.ID, one).send_keys(text)

    def drawn(act: str, texts: list[str], caret: str) -> list:
        written(texts)
        browser.execute_script("const f = document.getElementById(arguments[0]); f.focus(); f.setSelectionRange(3, 3); f.dataset.typed = 'yes'", caret)
        before = browser.execute_script(holds, fields, texts)
        browser.execute_script(act)
        came = wait_for(browser, lambda b: b.execute_script("const f = document.getElementById(arguments[0]); return !!f && !f.dataset.typed", caret), 10)
        time.sleep(0.3)
        return [came, before, browser.execute_script(holds, fields, texts), browser.execute_script(at)]

    texts, whole = ["sk-essai", "https://moi.example/v1", "mon-modele"], [True] * 3
    # Pressed by script: the focus stays in the field.
    for cause, act in (("« Record » pressed", "document.getElementById('record').click()"), ("a model's download ended", download_ends)):
        for caret in fields[:2]:
            got = drawn(act, texts, caret)
            check(f"Settings, {what}: a key, an address and a model typed, not saved, the caret in #{caret}, then {cause}: drawn again, the three, the caret and the focus kept (#1843)",
                  got == [True, whole, whole, [caret, 3, 3]], got)
    reminder = re.search(r"reminder = \w+", window.file.read_text())[0]
    got = drawn("document.getElementById('reminder').click()", texts, address)
    check(f"Settings, {what}: the three typed, not saved, then another setting saved: drawn again, the three kept (#1843)",
          reminder not in window.file.read_text() and got[:3] == [True, whole, whole], got)
    # A save refused, then the page drawn again: nothing typed is lost with it.
    # Its refusal said first, then another drawing asked and waited for: none is left to come under the next gesture.
    refused = [texts[0], "not an address", texts[2]]
    written(refused)
    before = browser.execute_script(holds, fields, refused)
    said = "l’adresse doit commencer par" in service_checked(browser, path)
    browser.execute_script("window.__old = document.getElementById(arguments[0]); refresh()", address)
    again = wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById(arguments[0])", address), 5)
    got = [said and again, before, browser.execute_script(holds, fields, refused)]
    check(f"Settings, {what}: an address that is none, its save refused: drawn again, the three kept to be corrected (#1843)", got == [True, whole, whole], got)
    # Two keys typed, each for its own host: the service's once it is chosen, the address's back with one's own server.
    choose(browser, f"{path}-service", "0")
    browser.find_element(By.ID, fields[0]).send_keys("sk-service")
    two = [browser.execute_script(holds, fields[:1], ["sk-service"])]
    choose(browser, f"{path}-service", "own")
    two.append(browser.execute_script(holds, fields[:1], texts[:1]))
    # The form closed for this computer, then opened again; drawn again too: nothing of it is left.
    empty = []
    press(browser, f"{path}-here")
    for _ in range(2):
        press(browser, f"{path}-online")
        empty.append(browser.execute_script(holds, fields, [""] * 3))
        browser.execute_script("window.__old = document.getElementById(arguments[0]); refresh()", address)
        wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById(arguments[0])", address), 5)
    check(f"Settings, {what}: the three typed and a key for the service too, « Sur cet ordinateur » chosen: forgotten, the form opened again empty (#1843)",
          two == [[True], [True]] and empty == [whole, whole], [two, empty])
    # A model named by hand for the service above, saved: said in that service's list from then on, no longer in its field.
    # One's own server is still the choice of « Service »: the service named is chosen, its « Avancé » unfolded.
    choose(browser, f"{path}-service", "0")
    if not browser.execute_script("return document.getElementById(arguments[0]).checkVisibility()", fields[2]):
        press(browser, f"{path}-advanced")
    browser.find_element(By.ID, fields[2]).send_keys("vendor/typed-kept")
    service_checked(browser, path)
    saved = wait_for(browser, lambda b: f'{path}_model = "vendor/typed-kept"' in window.file.read_text(), 5)
    browser.execute_script("window.__old = document.getElementById(arguments[0]); refresh()", address)
    wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById(arguments[0])", address), 5)
    got = browser.execute_script(holds, fields, [""] * 3)
    check(f"Settings, {what}: a model typed, then saved: forgotten, its field empty at the next drawing (#1843)", saved and got == whole, [saved, got])


def open_kept(browser, window) -> None:
    """A folder's path or a number of days opened to be typed, then the page drawn again under it — the window come back to
    the front, a download ended —: still open, its text, its caret and the focus kept, nothing saved before « Enter »."""
    state = ("const e = document.activeElement, one = document.getElementById(arguments[0]);"
             " return [e?.id, one.value, one.getClientRects().length > 0, one.selectionStart]")
    drawn = "window.__top = document.querySelector('#settings .page-top'); {}"
    typed_folder, typed_export = WORK / "typed-open", WORK / "typed-export"
    for opener, field, text, saved in (
        ("sessions-shown", "sessions", str(typed_folder), f'sessions = "{typed_folder}"'),
        ("export-shown", "export-folder", str(typed_export), f'export = "{typed_export}"'),
        ("keep", "keep-other", "45", "keep_audio = 45"),
    ):
        if opener == "keep":
            choose(browser, "keep", "other")
        else:
            press(browser, opener)
        got = [browser.execute_script(state, field)]
        for act in ("window.dispatchEvent(new Event('focus'))", "refresh()"):
            browser.execute_script(drawn.format(act))
            came = wait_for(browser, lambda b: b.execute_script("return !window.__top.isConnected && !!document.querySelector('#settings .page-top')"), 5)
            time.sleep(0.3)
            got.append([came, browser.execute_script(state, field)])
            if act != "refresh()" and got[1][1] == got[0]:
                browser.execute_script("document.getElementById(arguments[0]).select()", field)
                browser.find_element(By.ID, field).send_keys(text)
                browser.execute_script("const f = document.getElementById(arguments[0]); if (f.type === 'text') f.setSelectionRange(3, 3)", field)
        caret = None if opener == "keep" else 3
        check(f"Settings: #{field} opened to be typed, the window come back to the front: drawn again, still open, the focus in it (#1843)",
              got[1] == [True, got[0]] and got[0][0] == field and got[0][2], got)
        unsaved = saved not in window.file.read_text()
        check(f"Settings: #{field} typed, not saved, the page drawn again: still open, its text, its caret and the focus kept, nothing saved (#1843)",
              unsaved and got[2] == [True, [field, text, True, caret]], [unsaved, got])
        # Chromium (WebView2) sends `blur` to a focused field taken out of the page, WebKit none: sent here as it would be, the
        # focus already gone. Then another window come forward: `blur` too, the field still the page's active element.
        browser.execute_script(
            "const real = Element.prototype.append; window.__blurs = 0;"
            " Element.prototype.append = function (...added) { const at = document.activeElement;"
            " const moved = at !== document.body && added.some((one) => one instanceof Node && one.isConnected && one.contains(at));"
            " real.apply(this, added); if (moved) { window.__blurs += 1; at.dispatchEvent(new FocusEvent('blur')); } };"
            " window.__blursEnd = () => { Element.prototype.append = real; };" + drawn.format("refresh().finally(window.__blursEnd)"))
        came = wait_for(browser, lambda b: b.execute_script("return !window.__top.isConnected && !!document.querySelector('#settings .page-top')"), 5)
        time.sleep(0.5)
        removed = [came, browser.execute_script("return window.__blurs"), saved not in window.file.read_text(), browser.execute_script(state, field)]
        check(f"Settings: #{field} typed, not saved, « blur » sent as the page is drawn again: nothing saved, still open (#1843)",
              removed == [True, 1, True, [field, text, True, caret]], removed)
        browser.execute_script("document.getElementById(arguments[0]).dispatchEvent(new FocusEvent('blur'))", field)
        time.sleep(0.5)
        behind = [saved not in window.file.read_text(), browser.execute_script(state, field)]
        check(f"Settings: #{field} typed, not saved, another window come forward: nothing saved, still open (#1843)",
              behind == [True, [field, text, True, caret]], behind)
        if got[2][1][0] == field:
            browser.find_element(By.ID, field).send_keys(Keys.ENTER)
        closed = wait_for(browser, lambda b: saved in window.file.read_text() and not b.execute_script(state, field)[2], 5)
        check(f"Settings: #{field} drawn again as it was typed, then « Enter »: saved, and closed (#1843)", closed, window.file.read_text())


def unsaved_choice_kept(now: dt.datetime) -> None:
    """CA. #948: a way chosen in Settings for the minutes and not yet saved — « Service en ligne ou votre serveur » waits
    for its form's « Vérifier et enregistrer » — stays chosen, nothing saved, when another control is saved and the page drawn anew."""
    print("CA. Settings: a way chosen and not yet saved, kept when another control is saved (#948)")
    # Settings' minutes by the person's own server on this computer; Kitokey's own engine, its model here (D219).
    own = "http://127.0.0.1:9"
    meetings = WORK / "unsaved-choice"
    meetings.mkdir(exist_ok=True)
    # The named services' stand-in, no key asked: a model named by hand is saved once its service answered.
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), type("Keyless", (ServiceAnswer,), {"accepted": ""}))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    stand = f"http://127.0.0.1:{server.server_address[1]}/api/v1"
    window = Window(meetings, "fr_FR.UTF-8", f'reminder = false\nminutes_provider = "{own}/v1"\nminutes_model = "qwen3:14b"\n',
                    env={**own_engine(WORK / "data-unsaved-choice"), "KITOKEY_HEARING": stand, "KITOKEY_ONLINE": stand})
    ways = "return ['minutes-here', 'minutes-online'].map((id) => document.getElementById(id)?.checked ?? null)"
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-here") and b.find_elements(By.ID, "reminder"), 10)
        # What the check sends and to whom, a server of this computer saved: said so, never its address (#1080).
        sends = browser.execute_script("return document.getElementById('minutes-test-sends')?.textContent ?? null")
        check("The minutes' form, a server of this computer saved: « … au moteur de cet ordinateur, rien de vos réunions. », no address nor name (#1080, D145)",
              sends == "Le test envoie un court exemple au moteur de cet ordinateur, rien de vos réunions.", sends)
        press(browser, "minutes-here")
        here = wait_for(browser, lambda b: "minutes_provider" not in window.file.read_text() and b.execute_script(ways) == [True, False], 5)
        check("Settings: « Sur cet ordinateur » chosen: saved at once, no server named (D223)", here, window.file.read_text())
        press(browser, "minutes-online")
        # The choice as it is, marked in the page: a reference the driver holds is refused once it is gone.
        browser.execute_script("window.__oldMinutes = document.getElementById('minutes-here')")
        # Another control, saved at once: the page is drawn anew from what the shell holds.
        browser.find_element(By.ID, "reminder").click()
        saved = wait_for(browser, lambda b: "reminder = true" in window.file.read_text(), 5)
        redrawn = wait_for(browser, lambda b: b.execute_script("return !window.__oldMinutes.isConnected && !!document.getElementById('minutes-here')"), 5)
        time.sleep(1)
        got = browser.execute_script(ways)
        check("Settings: a service chosen and not yet saved, another control saved meanwhile: still chosen, nothing saved (#948, D223)",
              saved and redrawn and got == [False, True] and "minutes_provider" not in window.file.read_text(), [saved, redrawn, got, window.file.read_text()])
        typed_kept(browser, window, "minutes", "minutes-provider", "the minutes")
        typed_kept(browser, window, "transcription", "transcription-provider", "the transcription")
        open_kept(browser, window)
    server.shutdown()


# Whatever of a page reaches past the window's sides: each shown element's box, its left and right in the window's width.
PAST_SIDES = """const width = document.documentElement.clientWidth, out = [];
for (const e of document.querySelectorAll('#frame *')) {
  if (e.tagName === 'OPTION' || !e.getClientRects().length) continue;
  const r = e.getBoundingClientRect();
  if (r.width > 0 && (r.left < -0.5 || r.right > width + 0.5)) out.push(`${e.id || e.className || e.tagName}: ${Math.round(r.left)}–${Math.round(r.right)} of ${width}`);
}
return out.slice(0, 12)"""


def zoomed_with_keys(now: dt.datetime) -> None:
    """ZK. The text grows with Ctrl + and Ctrl −, Ctrl 0 brings it back, the layout following (D146, WCAG 2.2 SC 1.4.4)."""
    print("ZK. Ctrl + twice zooms the window by 40 %: the narrow layout, nothing past its sides on the list, a meeting and Settings; Ctrl 0 brings it back (D146)")
    meetings = WORK / "zoomed"
    folder = meetings / "2026-10-28_14-00"
    session(folder, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v2\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\ntitle: \"Le budget de l'année\"\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
    zoom = lambda b, key: ActionChains(b).key_down(Keys.CONTROL).send_keys(key).key_up(Keys.CONTROL).perform()
    inner = lambda b: b.execute_script("return innerWidth")
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        wait_for(browser, lambda b: abs(inner(b) - 1100) <= 2, 5)
        at_rest = inner(browser)
        zoom(browser, "+")
        zoom(browser, "+")
        grown = wait_for(browser, lambda b: inner(b) <= 790, 5)
        width = inner(browser)
        check("Ctrl + pressed twice: the page zoomed by 40 % at least, its width 790 CSS px at most",
              abs(at_rest - 1100) <= 2 and grown, [at_rest, width])
        for page, hash_, shown in (("the list", "#/", "list"), ("a meeting", f"#/meeting/{folder.name}", "meeting"), ("Settings", "#/settings", "settings")):
            browser.execute_script(f"location.hash = '{hash_}'")
            wait_for(browser, lambda b: b.find_element(By.ID, shown).is_displayed(), 10)
            time.sleep(0.5)
            sides = browser.execute_script("const e = document.documentElement; return [innerWidth, e.scrollWidth, e.clientWidth]")
            past = browser.execute_script(PAST_SIDES)
            check(f"zoomed, {page}: no sideways scroll, nothing past the window's sides",
                  sides[0] <= 790 and sides[1] <= sides[2] + 1 and past == [], [sides, past])
            if shown == "meeting":
                narrow = browser.execute_script("return getComputedStyle(document.querySelector('.sidebar')).display")
                check("zoomed, a meeting: the narrow layout's rule applies (under 840 px the list gives the page its room)", narrow == "none", narrow)
        zoom(browser, "0")
        back = wait_for(browser, lambda b: abs(inner(b) - 1100) <= 2, 5)
        check("Ctrl 0: the page back to its size, its width 1100 CSS px", back, inner(browser))
        # The French AZERTY keyboard, our users' default (ines, #1551): its digit row's 0 key says « à » unshifted, its
        # « - » is the 6 key, its « = » the key right of « ) ». WebDriver cannot type them, so they are sent as the
        # keyboard sends them; on macOS the platform's ⌘ stands for Ctrl.
        azerty = lambda b, key, code, alt=False: b.execute_script(
            "const mac = /Mac/.test(navigator.platform);"
            "return (document.activeElement || document.body).dispatchEvent(new KeyboardEvent('keydown', "
            "{key: arguments[0], code: arguments[1], ctrlKey: !mac, metaKey: mac, altKey: arguments[2], bubbles: true, cancelable: true}))", key, code, alt)
        azerty(browser, "=", "Equal")
        azerty(browser, "=", "Equal")
        grown = wait_for(browser, lambda b: inner(b) <= 790, 5)
        check("AZERTY, Ctrl = pressed twice: the page zoomed by 40 % at least", grown, inner(browser))
        azerty(browser, "à", "Digit0")
        back = wait_for(browser, lambda b: abs(inner(b) - 1100) <= 2, 5)
        check("AZERTY, Ctrl à (the 0 key): the page back to its size, its width 1100 CSS px", back, inner(browser))
        azerty(browser, "-", "Digit6")
        shrunk = wait_for(browser, lambda b: inner(b) >= 1300, 5)
        check("AZERTY, Ctrl − (the 6 key): the page zoomed out by 20 %, its width 1375 CSS px", shrunk, inner(browser))
        azerty(browser, "à", "Digit0")
        back = wait_for(browser, lambda b: abs(inner(b) - 1100) <= 2, 5)
        check("AZERTY, Ctrl à after Ctrl −: the page back to its size", back, inner(browser))
        # Windows says AltGr as Ctrl and Alt: AltGr and the 0 key type « @ » on AZERTY, never a zoom (ines, #1551).
        typed = azerty(browser, "@", "Digit0", True)
        time.sleep(0.5)
        check("AZERTY, AltGr à (« @ », Ctrl and Alt on Windows): the page not zoomed, the key left to the field",
              typed and abs(inner(browser) - 1100) <= 2, [typed, inner(browser)])
        azerty(browser, "=", "Equal")
        wait_for(browser, lambda b: inner(b) <= 950, 5)
        typed = azerty(browser, "@", "Digit0", True)
        time.sleep(0.5)
        check("AZERTY, zoomed, AltGr à: the zoom kept", typed and inner(browser) <= 950, [typed, inner(browser)])
        azerty(browser, "à", "Digit0")
        wait_for(browser, lambda b: abs(inner(b) - 1100) <= 2, 5)


def text_size_kept(now: dt.datetime) -> None:
    """TK. D175: the window zoomed by Ctrl + twice then closed opens again at that zoom (innerWidth ± 2), Ctrl 0
    bringing it back unzoomed; GNOME's text scale (`text-scaling-factor` 1.25) followed at start, no zoom kept: the
    page drawn 1.25 times — its root font drawn 1.25 times the default, measured as innerWidth = unscaled / 1.25
    (± 1 %), since every size of the page is in px and a webview's zoom leaves the computed font size as it is —, and
    Ctrl 0 brings it back to that scale, not under it."""
    print("TK. the text size: a zoom kept across starts, Ctrl 0 back; GNOME's text scale followed at start (D175)")
    width = "return innerWidth"

    def keyed(browser, key):
        ActionChains(browser).key_down(Keys.CONTROL).send_keys(key).key_up(Keys.CONTROL).perform()

    folder = WORK / "text-size"
    folder.mkdir()
    window = Window(folder, "fr_FR.UTF-8", "reminder = false\n")
    with window as browser:
        browser.set_window_size(1100, 800)
        time.sleep(0.5)
        before = browser.execute_script(width)
        keyed(browser, "+")
        wait_for(browser, lambda b: b.execute_script(width) < before - 2, 3)
        keyed(browser, "+")
        zoomed = wait_for(browser, lambda b: b.execute_script(width) < before / 1.3, 3)
        kept = browser.execute_script(width)
        written = wait_for(browser, lambda b: "zoom = " in window.file.read_text(), 3)
        check("D175 c1: Ctrl + twice, the window drawn larger, the zoom written", zoomed and written, (before, kept, window.file.read_text()))
    with window as browser:
        browser.set_window_size(1100, 800)
        again = wait_for(browser, lambda b: abs(b.execute_script(width) - kept) <= 2, 5)
        check("D175 c1: closed and opened again, the window at the zoom left (innerWidth ± 2)", again, (kept, browser.execute_script(width)))
        keyed(browser, "0")
        back = wait_for(browser, lambda b: abs(b.execute_script(width) - before) <= 2, 3)
        check("D175 c1: Ctrl 0, the window back to its unzoomed width (± 2)", back, (before, browser.execute_script(width)))
    scale = ["gsettings", "set", "org.gnome.desktop.interface", "text-scaling-factor", "1.25"]
    scaled_folder = WORK / "text-scale"
    scaled_folder.mkdir()
    try:
        subprocess.run(scale, check=True, timeout=10)
        with Window(scaled_folder, "fr_FR.UTF-8", "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            scaled = wait_for(browser, lambda b: abs(b.execute_script(width) * 1.25 - before) <= before * 0.01, 5)
            check("D175 c2: GNOME's text scale 1.25 and no zoom kept, the page drawn 1.25 times at start (innerWidth = unscaled / 1.25 ± 1 %)",
                  scaled, (before, browser.execute_script(width)))
            keyed(browser, "+")
            wait_for(browser, lambda b: b.execute_script(width) * 1.25 < before - 2, 3)
            keyed(browser, "0")
            base = wait_for(browser, lambda b: abs(b.execute_script(width) * 1.25 - before) <= before * 0.01, 3)
            check("D175 c2: Ctrl + then Ctrl 0, back to GNOME's scale, not under it", base, (before, browser.execute_script(width)))
    finally:
        subprocess.run(["gsettings", "reset", "org.gnome.desktop.interface", "text-scaling-factor"], check=False, timeout=10)
