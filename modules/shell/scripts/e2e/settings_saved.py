"""The window's e2e: settings_saved (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import os
import shutil
import time
from selenium.common.exceptions import StaleElementReferenceException
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.select import Select
from selenium.webdriver.support.wait import WebDriverWait
from e2e.look import shot, shot_themed
from e2e.page import advanced_unfolded, choose, free, press, tester_click, to_settings
from e2e.report import check
from e2e.standins import LLM_MARKER, LLM_MODEL, TEST_CAUSES, WORK, own_engine
from e2e.window import Window, read, session, wait_for


def settings_saved_at_once(now) -> None:
    """Each choice saved at once, the user's file kept."""
    models = WORK / "data" / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    for name in ("ggml-large-v3-turbo-q8_0.bin", "ggml-small.bin"):
        (models / name).write_bytes(b"x" * 1000)
    chosen = WORK / "chosen"
    chosen.mkdir()
    window = Window(chosen, "fr_FR.UTF-8", "# mine\n")
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed() and b.find_elements(By.ID, "model"))
        check("the settings open from the sidebar's foot, an icon named Réglages", browser.find_element(By.ID, "settings-link").get_attribute("aria-label") == "Réglages")
        shot(browser, "4-settings")
        browser.execute_script("window.scrollTo(0, document.body.scrollHeight)")
        shot(browser, "4-settings-end")
        browser.execute_script("window.scrollTo(0, 0)")
        checked = browser.execute_script("return document.querySelector('input[name=after]:checked').value")
        check("out of the box, the transcript follows", checked == "transcript", checked)
        offered = [o.text for o in browser.find_elements(By.CSS_SELECTOR, "#model option")]
        names = [text.split(" (")[0] for text in offered]
        # The services are no longer in this list: « Un service », a step of its own (D95, BG).
        check("the models on this computer are offered, by the names people say", names == ["Whisper large v3 turbo", "Whisper small"], names)
        # Its state and size after it, in brackets, never after a « — » (D124): each file here is 1000 bytes.
        check("each model's option says it installed and its size in brackets, no « — » (D124)",
              offered == ["Whisper large v3 turbo (installé, 1 ko)", "Whisper small (installé, 1 ko)"], offered)
        ready = browser.find_element(By.ID, "model-state").text
        check("the transcription model's state is said at the page's end", "Prêt" in ready and "hors connexion" in ready, ready)
        # Each change is saved, then the page is drawn again: the next acts on the new one.
        # The page drawn again under the driver — the window coming back to the front draws it anew,
        # the desktop being in use —: the gesture made again on the new one.
        def changed(act):
            for _ in range(5):
                # The page's mark, taken without choosing its tab (D123): « reminder » is in « Enregistrement », and a
                # lookup that chose it would hide the field `act` was given (« keep-other », in « Confidentialité »).
                before = browser.execute_script("return document.getElementById('reminder')")
                try:
                    act()
                    break
                except StaleElementReferenceException:
                    time.sleep(0.2)
            WebDriverWait(browser, 5).until(staleness_of(before))

        # A refusal is said on the page drawn after the save: waited for, never read too soon.
        def not_saved():
            wait_for(browser, lambda b: b.find_elements(By.ID, "not-saved") and b.find_element(By.ID, "not-saved").text, 5)
            return browser.find_element(By.ID, "not-saved").text

        changed(lambda: browser.find_element(By.CSS_SELECTOR, "input[name=after][value=nothing]").click())
        changed(lambda: Select(browser.find_element(By.ID, "keep")).select_by_value("30"))
        changed(lambda: Select(browser.find_element(By.ID, "model")).select_by_visible_text(
            next(o.text for o in browser.find_elements(By.CSS_SELECTOR, "#model option") if o.text.startswith("Whisper small"))
        ))
        # The user changes the file by hand while Kitokey runs: the next save keeps it.
        window.file.write_text(window.file.read_text().replace("keep_audio = 30", "keep_audio = 90 # by hand"))
        changed(lambda: browser.find_element(By.ID, "reminder").click())
        changed(lambda: advanced_unfolded(browser).click())
        # Drawn again by the switch: « Avancé » still unfolded — read, never pressed (D95).
        unfolded = read(browser, lambda b: b.find_element(By.ID, "general-advanced").get_attribute("aria-expanded"))
        check("the developer mode turned on: Settings drawn again, « Avancé » still unfolded (D95)", unfolded == "true", unfolded)
        # When an application takes the microphone (D30, board 4): offer to record by default;
        # nothing chosen here, then the offer again, each written.
        offer_on = read(browser, lambda b: Select(b.find_element(By.ID, "offer")).first_selected_option.get_attribute("value")) == "offer"
        changed(lambda: Select(browser.find_element(By.ID, "offer")).select_by_value("nothing"))
        offer_off = "offer = false" in window.file.read_text()
        changed(lambda: Select(browser.find_element(By.ID, "offer")).select_by_value("offer"))
        offer_again = "offer = true" in window.file.read_text()
        changed(lambda: Select(browser.find_element(By.ID, "offer")).select_by_value("nothing"))
        # Started with the user's session (D32): on from the first start, the desktop's own entry;
        # off, then turned off by the desktop's tools, then on again, each read from the entry.
        entry = window.file.parent.parent / "autostart" / "com.napkinstack.Kitokey.desktop"
        switch = lambda: browser.find_element(By.ID, "autostart")
        start_on = read(browser, lambda b: switch().is_selected()) and entry.is_file() and "Exec=kitokey\n" in entry.read_text()
        changed(lambda: switch().click())
        start_off = not read(browser, lambda b: switch().is_selected()) and not entry.exists() and "autostart = false" in window.file.read_text()
        entry.write_text("[Desktop Entry]\nType=Application\nExec=kitokey\nX-GNOME-Autostart-enabled=false\n")
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        to_settings(browser)
        tools_off = not read(browser, lambda b: switch().is_selected())
        changed(lambda: switch().click())
        start_again = read(browser, lambda b: switch().is_selected()) and "TryExec=kitokey\n" in entry.read_text() and "autostart = true" in window.file.read_text()
        check("the session starts Kitokey from its first start; turned off here or by the desktop's tools, on again",
              start_on and start_off and tools_off and start_again, (start_on, start_off, tools_off, start_again))
        text = window.file.read_text()
        check(
            "each choice is in the settings file, the user's lines kept, a change by hand too",
            'after = "nothing"' in text
            and "reminder = false" in text
            and "developer = true" in text
            and offer_on and offer_off and offer_again and "offer = false" in text
            and "keep_audio = 90 # by hand" in text
            and f'model = "{models / "ggml-small.bin"}"' in text
            and text.startswith(f'sessions = "{chosen}"\n')
            and "# mine" in text,
            text,
        )
        # On, the developer mode offers the logs' level and their folder (D29).
        check("the developer mode offers the logs' level and their folder",
              browser.find_elements(By.ID, "log-level") and browser.find_elements(By.ID, "open-logs"))
        changed(lambda: Select(browser.find_element(By.ID, "log-level")).select_by_value("debug"))
        check("the logs' level chosen is in the file", 'log = "debug"' in window.file.read_text(), window.file.read_text())
        changed(lambda: Select(browser.find_element(By.ID, "log-level")).select_by_value("info"))
        check("the usual level chosen again is in the file", 'log = "info"' in window.file.read_text(), window.file.read_text())
        changed(lambda: advanced_unfolded(browser).click())
        check("the developer mode turned off again is said so in the file, and hides its rows",
              "developer = false" in window.file.read_text() and not browser.find_elements(By.ID, "log-level"), window.file.read_text())
        failed = browser.find_element(By.ID, "not-saved").is_displayed()
        check("nothing said failed", not failed)
        # Any number of days, when the list has not the one wanted.
        choose(browser, "keep", "other")
        typed = browser.find_element(By.ID, "keep-other")
        changed(lambda: (typed.send_keys("45"), typed.send_keys(Keys.ENTER)))
        kept = window.file.read_text()
        offered = read(browser, lambda b: [o.text for o in b.find_elements(By.CSS_SELECTOR, "#keep option")])
        check("any number of days can be typed, and is offered after", "keep_audio = 45" in kept and "45 jours" in offered, (kept, offered))
        choose(browser, "keep", "other")
        typed_days = browser.find_element(By.ID, "keep-other")
        typed_days.send_keys("0", Keys.ENTER)
        refused = wait_for(browser, lambda b: b.find_element(By.ID, "not-saved").is_displayed(), 5)
        check(
            "a number that is no number of days is said, nothing saved",
            refused and "« 0 » n’est pas un nombre de jours" in browser.find_element(By.ID, "not-saved").text and "keep_audio = 45" in window.file.read_text(),  # U+00A0 read as a space
            browser.find_element(By.ID, "not-saved").text,
        )
        # The shortcut: the keys the desktop granted, or that it granted none; its keyboard
        # settings offered where they can be opened — never opened here.
        keys = browser.find_element(By.ID, "shortcut").text
        offered = bool(browser.find_elements(By.ID, "shortcut-settings"))
        gnome = "gnome" in os.environ.get("XDG_CURRENT_DESKTOP", "").lower().split(":")
        seen = "none granted" if keys == "Aucun raccourci défini" else "keys granted"
        check(
            f"the shortcut is shown as the desktop granted it ({seen} here), and where it changes",
            keys != "" and offered == (gnome and shutil.which("gnome-control-center") is not None),
            f"{keys!r}, settings offered: {offered}",
        )
        # The sessions' folder: typed, made when it is not there, and what the list reads.
        elsewhere = WORK / "elsewhere" / "Kitokey"
        # Its name as heard, the whole path (#1232); what is drawn may be cut in its middle.
        spoken = browser.execute_script("return document.getElementById('sessions-shown-path')?.textContent ?? null")
        # In the home folder, from it: its word, then the folder.
        check("the sessions' folder is shown as people say it", spoken == "Dossier personnel / chosen", spoken)

        def folder_field():
            # A click on the folder as said makes it a path to type.
            browser.find_element(By.ID, "sessions-shown").click()
            return browser.find_element(By.ID, "sessions")

        typed = lambda field, text: (browser.execute_script("arguments[0].select()", field), field.send_keys(text, Keys.ENTER))  # noqa: E731
        folder = folder_field()
        # The path to type said from the home, « ~ » then the folder, as the shell reads it back (`settings::from_home`, #1232, #1304).
        check("a click makes it the path, to type, from the home", folder.get_attribute("value") == "~" + "/" + chosen.relative_to(WORK).as_posix(), folder.get_attribute("value"))
        changed(lambda: typed(folder, str(elsewhere)))
        text = window.file.read_text()
        check("a folder typed is made, and in the settings file", elsewhere.is_dir() and f'sessions = "{elsewhere}"' in text, text)
        folder = folder_field()
        changed(lambda: typed(folder, "Kitokey"))
        said = not_saved()
        check("a folder that is not a whole path is said, and nothing changes", said.startswith("Non enregistré") and window.file.read_text() == text, said)
        # One that is there and lets nobody write (#1758: what the Mac's sandbox does of a path typed).
        closed = WORK / "closed"
        closed.mkdir(exist_ok=True)
        closed.chmod(0o555)
        folder = folder_field()
        changed(lambda: typed(folder, str(closed)))
        said = not_saved()
        check("a folder Kitokey cannot write in is said, and nothing changes",
              said == "Non enregistré : impossible d’écrire dans ce dossier. Vérifiez que vous avez le droit d’y écrire."
              and window.file.read_text() == text, said)
        browser.execute_script("location.hash = '#/'")
        # The pane names no folder (D150): a meeting put in the folder chosen is what the list shows.
        session(elsewhere / "2026-10-20_09-00", now - dt.timedelta(days=1), 5, {"local.wav": 1000})
        browser.execute_script("return refresh()")
        hrefs = "return [...document.querySelectorAll('#groups .session')].map((r) => r.getAttribute('href'))"
        listed = wait_for(browser, lambda b: any(h.endswith("/2026-10-20_09-00") for h in b.execute_script(hrefs)), 5)
        check("the list reads the folder chosen: a meeting put there is listed", listed, browser.execute_script(hrefs))
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "reminder"))
        browser.execute_script("location.hash = '#/'")
        to_settings(browser)
        # A file broken by hand is never written over: the change is said not saved.
        # Developer mode off, the sentences alone, read whole; on, the raw text under each, without
        # the file's path (D47).
        held = window.file.read_text()
        lines = [line for line in held.splitlines() if not line.startswith("keep_audio")] + ["keep_audio = 0"]
        broken = "\n".join(lines) + "\n"
        # Which setting, on which line, and what to do (#783) — never settings.rs's own sentence.
        # WebDriver's `.text` reads U+00A0 as a space.
        which = lambda line: f"Ligne {line} : « keep_audio » vaut « always » ou un nombre de jours, de 1 à 36\u202f500. Corrigez-le."  # noqa: E731
        refused = f"Non enregistré : le fichier de réglages est illisible. {which(len(lines))}"
        locked_said = f"Le fichier de réglages est illisible : Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {which(len(lines))}"
        unreadable = lambda: browser.find_element(By.ID, "settings-unreadable").text  # noqa: E731
        window.file.write_text(broken)
        changed(lambda: browser.find_element(By.ID, "reminder").click())
        said = not_saved()
        check("a file that cannot be read is not written over", said == refused and window.file.read_text() == broken, said)
        check("developer mode off, a settings file that cannot be read is said in a sentence, no raw text", unreadable() == locked_said, unreadable())
        window.file.write_text(held)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        wait_for(browser, lambda b: not b.find_element(By.ID, "reminder").get_attribute("disabled"), 5)
        changed(lambda: advanced_unfolded(browser).click())
        check("developer mode on again, to read a failure", "developer = true" in window.file.read_text(), window.file.read_text())
        held = window.file.read_text()
        lines = [line for line in held.splitlines() if not line.startswith("keep_audio")] + ["keep_audio = 0"]
        window.file.write_text("\n".join(lines) + "\n")
        raw = f'settings.toml, line {len(lines)}: keep_audio is "always" or a number of days'
        # The file's line has moved with developer mode written: the sentences name the new one.
        refused = f"Non enregistré : le fichier de réglages est illisible. {which(len(lines))}"
        locked_said = f"Le fichier de réglages est illisible : Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {which(len(lines))}"
        changed(lambda: browser.find_element(By.ID, "reminder").click())
        said = not_saved()
        check("developer mode on, the raw text is under the sentence of the command that failed, without its path", said == f"{refused}\n{raw}", said)
        check("developer mode on, the raw text is under the settings file's sentence too", unreadable() == f"{locked_said}\n{raw}", unreadable())
        # Started with that file unreadable (#770): the folder it names is not known, so its meetings
        # are not listed — a banner says so on every page but Réglages, and leads there; the list
        # never says « Aucune réunion ». The file fixed, the banner goes and the meeting is listed.
        session(elsewhere / "kept", now - dt.timedelta(hours=1), 10, {"transcript.jsonl": 100})
        window.__exit__()
        browser = window.__enter__()  # noqa: PLW2901 — Kitokey quit and started again: its window reopened on purpose
        banner = ("const b = document.getElementById('settings-banner');"
                  "return b && b.getClientRects().length > 0 ? [document.getElementById('settings-banner-said').textContent,"
                  " document.getElementById('settings-banner-link').textContent, document.getElementById('settings-banner-link').getAttribute('href')] : null")
        empty_said = "const e = document.getElementById('empty'); return e.getClientRects().length > 0 ? e.textContent : null"
        shown = wait_for(browser, lambda b: b.execute_script(banner) is not None, 10)
        check("started with the settings unreadable: a banner says the meetings are not shown, and leads to Réglages",
              shown and browser.execute_script(banner)
              == ["Les réglages ne peuvent pas être lus : vos réunions ne sont pas affichées.", "Réglages", "#/settings"],
              browser.execute_script(banner))
        check("started with the settings unreadable: the list never says no meeting", browser.execute_script(empty_said) is None,
              browser.execute_script(empty_said))
        browser.execute_script("window.bannerBefore = document.getElementById('settings-banner')")
        said_before = browser.execute_script(banner)
        browser.find_element(By.ID, "settings-banner-link").click()
        there = wait_for(browser, lambda b: b.find_elements(By.ID, "settings-unreadable") and b.find_element(By.ID, "settings-unreadable").is_displayed(), 5)
        check("the banner's link opens Réglages, which says why; the banner is not shown twice there",
              there and browser.execute_script(banner) is None, browser.execute_script(banner))
        browser.execute_script("location.hash = '#/'")
        kept_shown = wait_for(browser, lambda b: b.execute_script(banner) is not None, 5)
        check("back on the list: the banner still there", kept_shown, browser.execute_script(banner))
        same = browser.execute_script("const b = document.getElementById('settings-banner');"
                                      " return b === window.bannerBefore && b.parentElement.id === 'settings-banner-live'")
        check("back from Réglages: the same node, the same words — not put in anew, so not said again (T10)",
              same and browser.execute_script(banner) == said_before, [same, browser.execute_script(banner), said_before])
        window.file.write_text(held)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        gone = wait_for(browser, lambda b: b.execute_script(banner) is None and "kept" in b.execute_script(
            "return [...document.querySelectorAll('#groups a')].map(a => a.getAttribute('href')).join(' ')"), 5)
        check("the file fixed: the banner gone, the meeting listed", gone,
              [browser.execute_script(banner), browser.execute_script("return document.getElementById('groups').textContent")])
        # Broken while the window is open: the banner comes into a live region already there, empty —
        # what a screen reader announces (ARIA APG, MDN « ARIA live regions »); a region filled before
        # it is shown is not. Listed again, the same banner: never put in anew, never said again.
        region = ("const l = document.getElementById('settings-banner-live');"
                  "return l && [l.getAttribute('role'), getComputedStyle(l).display !== 'none', l.childElementCount]")
        check("the file read: the banner's live region there, rendered, empty", browser.execute_script(region) == ["status", True, 0],
              browser.execute_script(region))
        # On a meeting's page when it breaks: the banner there too.
        browser.execute_script("location.hash = '#/meeting/kept'")
        wait_for(browser, lambda b: not b.find_element(By.ID, "meeting").get_attribute("hidden"), 5)
        window.file.write_text(held + 'keep_audio = "x"\n')
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        came = wait_for(browser, lambda b: b.execute_script(banner) is not None, 5)
        inside = browser.execute_script("const b = document.getElementById('settings-banner'); window.firstBanner = b;"
                                        " return b && b.parentElement.id === 'settings-banner-live'")
        check("broken while a meeting's page is open: the banner comes, inside its live region", came and inside,
              [browser.execute_script(banner), inside, browser.execute_script("return location.hash")])
        # Read before, the last settings read are held: the meetings stay listed, and the banner says so —
        # never « not shown » then (#770, ines).
        listed_still = browser.execute_script("return [...document.querySelectorAll('#groups a')].some(a => (a.getAttribute('href') || '').endsWith('/kept'))")
        kept_said = ("Les réglages ne peuvent pas être lus\u00a0: les derniers lus restent en usage, et aucun changement n’est enregistré"
                     " tant que le fichier n’est pas corrigé.")
        check("broken while the window is open: the meetings still listed, the banner says the last settings read stay in use",
              listed_still and (browser.execute_script(banner) or [None])[0] == kept_said, [listed_still, browser.execute_script(banner)])
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script(banner) is not None, 5)
        # Under 840 px, at the list: above the list, inside the window, nothing cut (`#pane-said`'s rule).
        browser.set_window_size(420, 760)
        time.sleep(0.4)
        narrow = browser.execute_script("const b = document.getElementById('settings-banner').getBoundingClientRect();"
                                        " const l = document.getElementById('list').getBoundingClientRect();"
                                        " const k = document.getElementById('settings-banner-link').getBoundingClientRect();"
                                        " return {above: b.bottom <= l.top + 0.5, inside: b.left >= -0.5 && b.right <= innerWidth + 0.5, link: k.right <= b.right + 0.5 && k.width > 0}")
        shot_themed(browser, "settings-banner-420-light", "light")
        shot_themed(browser, "settings-banner-420-dark", "dark")
        check("under 840 px: the banner above the list, inside the window, its link whole", narrow == {"above": True, "inside": True, "link": True}, narrow)
        browser.set_window_size(1100, 800)
        time.sleep(0.4)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        time.sleep(1)
        same = browser.execute_script("return document.getElementById('settings-banner') === window.firstBanner")
        check("listed again, still unreadable: the same banner, not put in anew", same, same)
        # A file it may not read — another path than a file that does not parse (`settings::read`).
        window.file.write_text(held)
        window.file.chmod(0)
        try:
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            check("a settings file it may not read: the same banner, still there",
                  wait_for(browser, lambda b: b.execute_script("return document.getElementById('settings-banner') === window.firstBanner"), 5))
        finally:
            window.file.chmod(0o644)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        check("fixed again: the banner goes, its live region left empty",
              wait_for(browser, lambda b: b.execute_script(region) == ["status", True, 0], 5), browser.execute_script(region))
        # No settings file at all — a first start —: nothing unreadable, no banner.
        window.file.unlink()
        window.__exit__()
        browser = window.__enter__()  # noqa: PLW2901 — Kitokey quit and started again: its window reopened on purpose
        first = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('listed').then(l => l.settings_unread)") is False, 10)
        time.sleep(0.5)
        check("no settings file, a first start: not said unreadable, no banner", first and browser.execute_script(region) == ["status", True, 0],
              browser.execute_script(region))
    # Who writes the minutes: Kitokey's own engine here (D219), an online service, an address of the user's. A
    # key goes to the scenario's own keyring, which lives as long as the program.
    engine_data = WORK / "data-writers"
    writers = WORK / "writers"
    writers.mkdir()
    window = Window(writers, "fr_FR.UTF-8", env=own_engine(engine_data))
    with window as browser:
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-here"))
        press(browser, "minutes-here")
        offered = browser.execute_script("return [!!document.getElementById('minutes'), [...document.querySelectorAll('#minutes-service option')].map(o => o.textContent)]")
        check(
            "who can write the minutes: Kitokey's own engine here, no list of another engine's models; the online services by name (D219)",
            offered == [False, ["OpenRouter", "OpenAI", "Mistral"]] and browser.find_element(By.ID, "minutes-save").is_displayed(),
            offered,
        )
        # Chosen, never saved by itself: what is chosen is saved on the word (D25).
        time.sleep(1)
        unsaid = browser.find_element(By.ID, "minutes-unsaved")
        browser.execute_script("document.getElementById('minutes-save').scrollIntoView({block: 'center'})")
        shot(browser, "8-minutes-unsaved")
        # D157, S8: reached by Tab from just under the window's edge, « Enregistrer » comes into view with its ring whole
        # (WCAG 2.4.11) — the focused control's scroll margin, not the browser's least scroll.
        # D149: the cards' « Détails » come between the way and the list, in the reading order (WCAG 2.4.3);
        # the last, the service's card's, is the stop before « Enregistrer ».
        # S8 holds for every stop: each is reached by Tab from its own stop before, put just under the window's edge.
        ring_whole = ("const e = document.activeElement, r = e.getBoundingClientRect(), s = getComputedStyle(e);"
                      " const reach = (parseFloat(s.outlineWidth) || 0) + (parseFloat(s.outlineOffset) || 0);"
                      " return [e.id, Math.round(r.top - reach), Math.round(r.bottom + reach), innerHeight]")

        def tabbed_from_under(before: str, target: str) -> list:
            browser.execute_script("const e = document.getElementById(arguments[1]); document.activeElement.blur();"
                                   " scrollBy(0, e.getBoundingClientRect().bottom - innerHeight - 6);"
                                   " document.getElementById(arguments[0]).focus({preventScroll: true})", before, target)
            browser.switch_to.active_element.send_keys(Keys.TAB)
            time.sleep(0.5)
            return browser.execute_script(ring_whole)

        got = tabbed_from_under("engine-write-2-details", "minutes-save")
        check("by Tab from under the window's edge, « Enregistrer » comes into view with its ring whole (D157, S8)",
              got[0] == "minutes-save" and got[1] >= 0 and got[2] <= got[3], got)
        got = tabbed_from_under("minutes-here", "engine-write-1-details")
        check("by Tab from under the window's edge, the card's « Détails » comes into view with its ring whole (D157, S8; D149)",
              got[0] == "engine-write-1-details" and got[1] >= 0 and got[2] <= got[3], got)
        check(
            "Kitokey's own engine chosen is not saved by itself; who still writes them is said",
            "minutes_" not in window.file.read_text() and unsaid.is_displayed() and unsaid.text == "Non enregistré : aucun compte rendu ne sera rédigé d’ici là.",  # U+00A0 read as a space
            (window.file.read_text(), unsaid.text),
        )
        before = browser.find_element(By.ID, "minutes-save")
        before.click()
        WebDriverWait(browser, 5).until(staleness_of(before))
        local = wait_for(browser, lambda b: LLM_MODEL in window.file.read_text(), 5)
        check(
            "Kitokey's own engine is saved on the word, by its marker, nothing left unsaid (D219)",
            local and f'minutes_provider = "{LLM_MARKER}"' in window.file.read_text() and not browser.find_element(By.ID, "minutes-unsaved").is_displayed(),
            window.file.read_text(),
        )
        # A server of the person's own on this computer: Tester asks kitokey-summary about it, no key sent.
        saved = window.file.read_text()
        window.file.write_text(saved.replace(f'minutes_provider = "{LLM_MARKER}"', 'minutes_provider = "http://127.0.0.1:9/v1"')
                               .replace(f'minutes_model = "{LLM_MODEL}"', 'minutes_model = "mistral:7b"'))
        # The page drawn anew from the file just written: its last drawing waited out, so that the
        # old Tester, hidden, is never the one pressed (as #302 found of the agreement page).
        browser.execute_script("location.hash = '#/'")
        to_settings(browser)
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-test"), 5)
        press(browser, "minutes-test")
        answered = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-tested").text == "Ça fonctionne : le modèle répond.", 10)  # U+00A0 read as a space
        check(
            "Tester says the model answers, asking kitokey-summary with the choice saved",
            answered
            and (WORK / "summary-args").read_text().split() == ["--test", "--provider", "http://127.0.0.1:9/v1", "--model", "mistral:7b"]
            and (WORK / "summary-key").read_text() == "none",
            browser.find_element(By.ID, "minutes-tested").text,
        )
        # OpenRouter's own address, typed under « Avancé » here: no service of the run is asked (D95) —
        # every ask of a service's models counted, none made.
        browser.execute_script("const real = window.__TAURI__.core; window.modelsAsked = 0; window.__TAURI__.core = { ...real,"
                               " invoke: (asked, ...rest) => { if (asked === 'minutes_models') window.modelsAsked += 1; return real.invoke(asked, ...rest); } }")
        press(browser, "minutes-online")
        key = browser.find_element(By.ID, "minutes-key")
        check("a key is typed where it is not shown, and never filled in", key.get_attribute("type") == "password" and key.get_attribute("value") == "")
        # The address of the person's own saved just above opens « Avancé », its fields filled with it (D219: no
        # longer Ollama's, so no longer « on this computer »): pressed only if closed, each field typed anew.
        if browser.find_element(By.ID, "minutes-advanced").get_attribute("aria-expanded") != "true":
            press(browser, "minutes-advanced")
        for field, typed in (("minutes-address", "https://openrouter.ai/api/v1"), ("minutes-model", "anthropic/claude-sonnet")):
            browser.find_element(By.ID, field).clear()
            browser.find_element(By.ID, field).send_keys(typed)
        key.send_keys("sk-scenario")
        before = browser.find_element(By.ID, "minutes-here")
        browser.find_element(By.ID, "minutes-own-save").click()
        # Saved, the page is drawn again: what follows acts on the new one.
        WebDriverWait(browser, 5).until(staleness_of(before))
        online = wait_for(browser, lambda b: "openrouter.ai" in window.file.read_text(), 5)
        text = window.file.read_text()
        check(
            "an online service, with its address and the model named",
            online and 'minutes_provider = "https://openrouter.ai/api/v1"' in text and 'minutes_model = "anthropic/claude-sonnet"' in text,
            text,
        )
        check("saved under « Avancé »: no key test, nothing asked of openrouter.ai", browser.execute_script("return window.modelsAsked") == 0,
              browser.execute_script("return window.modelsAsked"))
        kept = browser.find_element(By.ID, "minutes-key")
        browser.execute_script("arguments[0].scrollIntoView({block: 'center'})", kept)
        shot(browser, "4-settings-online")
        check(
            "the key is kept, said so, and never shown back nor written in the settings",
            kept.get_attribute("value") == "" and kept.get_attribute("placeholder").startswith("Clé enregistrée") and "sk-scenario" not in text,
            kept.get_attribute("placeholder"),
        )
        # Each cause its own sentence (D72).
        code = WORK / "test-code"
        try:
            for cause, sentence in TEST_CAUSES:
                free(browser, "minutes-test", f"the minutes, {cause}")
                code.write_text(cause)
                tester_click(browser, "minutes-test", f"the minutes, {cause}")
                held = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-tested").get_attribute("textContent") == sentence, 10)
                check(f"Tester of the minutes, {cause}: its own sentence, what to do, no raw text", held, browser.find_element(By.ID, "minutes-tested").get_attribute("textContent"))
                # A second test in flight once the sentence is read: the next case waits for it (#799).
                tester_click(browser, "minutes-test", f"the minutes, {cause} again")
            # In developer mode, the sentence and the program's last line, its name off.
            changed(lambda: advanced_unfolded(browser).click())
            free(browser, "minutes-test", "the minutes in developer mode")
            tester_click(browser, "minutes-test", "the minutes in developer mode")
            raw = wait_for(browser, lambda b: "raw words of the provider" in b.find_element(By.ID, "minutes-tested").get_attribute("textContent"), 10)
            told = browser.find_element(By.ID, "minutes-tested").get_attribute("textContent")
            check("Tester in developer mode: the cause, then the raw line alone", raw and told.startswith(TEST_CAUSES[-1][1]) and "kitokey-summary:" not in told and "earlier line" not in told, told)
            changed(lambda: advanced_unfolded(browser).click())
            text = window.file.read_text()
        finally:
            code.unlink(missing_ok=True)
        free(browser, "minutes-test", "the minutes refused")
        tester_click(browser, "minutes-test", "the minutes refused")
        refused = wait_for(browser, lambda b: b.find_element(By.ID, "minutes-tested").text.startswith("Le modèle ne répond pas"), 10)
        said = browser.find_element(By.ID, "minutes-tested").text
        check(
            "a model that does not answer is said in one sentence; the key goes by the environment, never the arguments",
            refused
            and said.endswith("vérifiez l’adresse, le nom du modèle et la clé, puis réessayez.")
            and "openrouter.ai" not in said
            and (WORK / "summary-key").read_text() == "sk-scenario"
            and "sk-scenario" not in (WORK / "summary-args").read_text(),
            said,
        )
        if browser.find_element(By.ID, "minutes-advanced").get_attribute("aria-expanded") != "true":
            press(browser, "minutes-advanced")
        browser.find_element(By.ID, "minutes-address").send_keys("not an address")
        browser.find_element(By.ID, "minutes-model").send_keys("m")
        before = browser.find_element(By.ID, "minutes-here")
        browser.find_element(By.ID, "minutes-own-save").click()
        # Refused, the page is drawn again too, the refusal said on the new one.
        WebDriverWait(browser, 5).until(staleness_of(before))
        said = wait_for(browser, lambda b: b.find_element(By.ID, "not-saved").is_displayed(), 5)
        check("an address that is none is said, and nothing changes", said and window.file.read_text() == text, browser.find_element(By.ID, "not-saved").text)
        check("to its end, no service asked its models: no request for openrouter.ai left the run", browser.execute_script("return window.modelsAsked") == 0,
              browser.execute_script("return window.modelsAsked"))
    broken = WORK / "broken"
    broken.mkdir()
    # No window named: a file that cannot be read opens the full one, where it is said (D35).
    window = Window(broken, "fr_FR.UTF-8", "keep_audio = 0\n", small=True)
    with window as browser:
        check("a settings file that cannot be read opens the full window, not the small one", not browser.find_elements(By.ID, "small-record") and browser.find_element(By.ID, "settings-link").is_displayed())
        browser.find_element(By.ID, "settings-link").click()
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#settings .warn"))
        warned = browser.find_element(By.CSS_SELECTOR, "#settings .warn").text
        locked = browser.execute_script("return [...document.querySelectorAll('#settings input, #settings select')].every(e => e.disabled)")
        which = "Ligne 3 : « keep_audio » vaut « always » ou un nombre de jours, de 1 à 36\u202f500. Corrigez-le."  # U+00A0 read as a space
        check("a settings file that cannot be read is said so, which setting and what to do, and nothing can be changed", warned == f"Le fichier de réglages est illisible : Kitokey n’y touchera pas tant qu’il n’est pas corrigé. {which}" and locked, warned)
        check("it is left as it was", window.file.read_text() == f'sessions = "{broken}"\nwelcomed = true\nkeep_audio = 0\n')
        # The shell itself refuses, not only the page.
        refused = browser.execute_async_script(
            "const done = arguments[0]; window.__TAURI__.core.invoke('settings_saved', {change: {reminder: false}})"
            ".then(() => done('saved'), why => done('refused: ' + why))"
        )
        check("the shell refuses a change while the file cannot be read", refused.startswith("refused"), refused)
        # Corrected by hand, the page opens again when the window comes forward.
        window.file.write_text(f'sessions = "{broken}"\nkeep_audio = 7\n')
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        open_again = wait_for(browser, lambda b: not b.find_element(By.ID, "reminder").get_attribute("disabled"), 5)
        check("a file corrected by hand opens the page again", open_again and not browser.find_elements(By.CSS_SELECTOR, "#settings .warn:not([hidden])")[1:],
              browser.execute_script("return [document.getElementById('reminder')?.disabled, [...document.querySelectorAll('#settings .warn:not([hidden])')].map(e => e.textContent), [...document.querySelectorAll('#settings:not([hidden]) .fields input')].filter(i => i.value !== i.defaultValue).map(i => i.id)]"))
