"""The window's e2e: sending (moved from e2e_window.py, D234)."""
from __future__ import annotations
import json
import subprocess
import time
from selenium.common.exceptions import StaleElementReferenceException
from selenium.webdriver.common.by import By
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.wait import WebDriverWait
from e2e.look import buttons_fit, shot
from e2e.page import REDO_DIALOG, TAB_OF, TOAST_WATCH, advanced_unfolded, kept_versions, press, redo_choose, redo_open, said_in_place, show_tab, to_settings, toast_now
from e2e.report import LINES, check, lines_seen
from e2e.standins import BY_OWN_ENGINE, LLM_MARKER, LLM_MODEL, WORK, own_engine
from e2e.window import Window, wait_for


def sent_on_the_word(now) -> None:
    """Before a meeting first leaves for a host: what leaves, to whom."""
    agreeing = WORK / "agreeing"
    asked = agreeing / "2026-10-18_11-00"
    asked.mkdir(parents=True)
    (asked / "session.json").write_text('{"contract":"session-audio/v2","started":"2026-10-18T11:00:00+02:00","stopped":"2026-10-18T11:20:00+02:00","tracks":{}}')
    (asked / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"others","track":"remote","start":0.0,"end":2.0,"text":"Le budget est validé."}\n'
        '{"type":"segment","speaker":"me","track":"local","start":2.0,"end":4.0,"text":"Je préviens Alexandre."}\n'
        '{"type":"complete","duration":1200.0}\n'
    )
    (asked / "context.txt").write_text("Réunion budget, trois personnes.\n")
    # A second meeting, its minutes asked while the first one's are written (D25).
    other = agreeing / "2026-10-18_14-00"
    other.mkdir()
    for name in ("session.json", "transcript.jsonl"):
        (other / name).write_text((asked / name).read_text().replace("T11:", "T14:"))
    (WORK / "summary-args").unlink(missing_ok=True)
    online = 'minutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n'
    # Kitokey's own engine, its model in the run's data folder for this section alone (D219): taken away after it.
    own_model = WORK / "data" / "kitokey" / "models" / LLM_MODEL
    window = Window(agreeing, "fr_FR.UTF-8", online, env=own_engine(WORK / "data"))
    with window as browser:
        # To the agreement page: its last drawing stays in the hidden page until the new one
        # replaces it — waited for, so that nothing is clicked on the old one (as #302 found).
        def to_agree(ready):
            # Read while the page replaces it — after `#/` — the drawing cannot be held: read
            # again, as `press` does (#309).
            for _ in range(10):
                try:
                    old = browser.find_elements(By.CSS_SELECTOR, "#agree > *")
                    break
                except StaleElementReferenceException:
                    time.sleep(0.1)
            else:
                old = browser.find_elements(By.CSS_SELECTOR, "#agree > *")
            browser.execute_script("location.hash = '#/agree/2026-10-18_11-00'")
            if old:
                WebDriverWait(browser, 5).until(staleness_of(old[0]))
            wait_for(browser, lambda b: b.find_elements(By.ID, ready))

        to_agree("agree-send")
        shot(browser, "agreement")
        page = browser.find_element(By.ID, "agree").text
        check(
            "what leaves is said — the transcript, its length and words, the context —, what stays, to whom",
            "Le texte de «" in page and "» va quitter votre ordinateur" in page
            and "20 minutes, environ 7 mots" in page and "Environ 4 mots" in page
            and "Reste ici : l’audio" in page and "openrouter.ai" in page and "a-model" in page,
            page,
        )
        check("nothing has left before the word", not (WORK / "summary-args").exists())
        check("not asking again is the user's tick, unticked", not browser.find_element(By.ID, "agree-remember").is_selected())
        # The provider changed in the file while the page asks: the word was not for that one.
        window.file.write_text(window.file.read_text().replace("https://openrouter.ai/api/v1", "https://api.mistral.ai/v1"))
        press(browser, "agree-send")
        refused = wait_for(browser, lambda b: any(said.is_displayed() for said in b.find_elements(By.ID, "not-saved")), 5)
        check(
            "the word is for the host shown: chosen otherwise meanwhile, nothing is sent",
            refused and not (WORK / "summary-args").exists() and "minutes_agreed" not in window.file.read_text(),
            [said.text for said in browser.find_elements(By.ID, "not-saved")],
        )
        window.file.write_text(window.file.read_text().replace("https://api.mistral.ai/v1", "https://openrouter.ai/api/v1"))
        browser.execute_script("location.hash = '#/'")
        to_agree("agree-send")
        press(browser, "agree-send")
        sent = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
        check(
            "on the word, this meeting is sent — once: the host is not kept",
            sent and "minutes_agreed" not in window.file.read_text()
            and (WORK / "summary-args").read_text().split() == [str(asked), "--provider", "https://openrouter.ai/api/v1", "--model", "a-model"],
            window.file.read_text(),
        )
        check("then the meeting is shown", wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/meeting/2026-10-18_11-00", 5))
        # Ticked: this meeting and the next ones go to that service without asking.
        (asked / "minutes.md").unlink()
        to_agree("agree-remember")
        press(browser, "agree-remember")
        press(browser, "agree-send")
        kept = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
        check("ticked, the host is kept for the next ones", kept and 'minutes_agreed = "openrouter.ai"' in window.file.read_text(), window.file.read_text())
        # On this computer instead: nothing goes to the host, nothing is agreed.
        (asked / "minutes.md").unlink()
        (WORK / "summary-args").unlink()
        window.file.write_text(window.file.read_text().replace('minutes_agreed = "openrouter.ai"\n', ""))
        to_agree("agree-local-open")
        # A ghost button is as wide as its words, never stretched by its column (#1544, the v5 audit's B2).
        ghost = browser.execute_script(
            "const b = document.getElementById('agree-local-open'); if (!b) return null; const words = document.createRange(); words.selectNodeContents(b);"
            " const s = getComputedStyle(b), edges = ['paddingLeft', 'paddingRight', 'borderLeftWidth', 'borderRightWidth'].reduce((n, k) => n + parseFloat(s[k]), 0);"
            " return {box: Math.round(b.getBoundingClientRect().width), words: Math.round(words.getBoundingClientRect().width + edges)}")
        check("the agreement's « Rédiger plutôt… » is as wide as its words, never the card's width (#1544, v5 audit B2)",
              ghost is not None and ghost["box"] <= ghost["words"] + 1, ghost)
        size = browser.get_window_size()
        browser.set_window_size(420, 800)
        time.sleep(0.5)
        buttons_fit(browser, "#agree", "the agreement")
        browser.set_window_size(size["width"], size["height"])
        time.sleep(0.3)
        press(browser, "agree-local-open")
        here = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
        text = window.file.read_text()
        check(
            "or written on this computer by Kitokey's own engine, chosen for the next ones too, no model named, nothing agreed (D219, D226)",
            here and "minutes_provider" not in text and "minutes_model" not in text and "minutes_agreed" not in text and BY_OWN_ENGINE.search((WORK / "summary-args").read_text()) is not None
            and (WORK / "summary-args").read_text().split()[-2:] == ["--model", LLM_MODEL],
            text,
        )
        # A meeting without its minutes offers them on its page, made on the word — once the ones
        # before are ended: while they are made, it is not offered.
        idle = lambda b: b.execute_async_script("window.__TAURI__.core.invoke('makings').then(m => arguments[arguments.length - 1](m.minutes === null))")
        wait_for(browser, idle, 10)
        (asked / "minutes.md").unlink()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        # Offered once what was being made for it is read as ended. Without a summary, the page opens on the transcript
        # (D121 4b): its maker read there, then the summary's tab chosen, where the offer is.
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes") and b.find_elements(By.CSS_SELECTOR, "#meeting .made .maker"))
        heard = lines_seen(browser, "#meeting .made .maker")[0]
        check("the meeting's page says where its transcript was made, on its card (D89)", heard.endswith("sur cet ordinateur"), heard)
        show_tab(browser, "minutes")
        wait_for(browser, lambda b: b.find_element(By.ID, "make-minutes").is_displayed(), 5)
        (WORK / "slow-minutes").touch()
        press(browser, "make-minutes")
        state = lambda b: b.find_element(By.ID, "minutes-state").text if b.find_elements(By.ID, "minutes-state") else ""
        # Being made: said by the page's one bar, the step and what makes it, its card silent (D92, #938).
        bar = ("const m = document.getElementById('making'); return m && m.getClientRects().length"
               " ? m.querySelector('.task').textContent : ''")
        # Failed: said by that row too, what the program said under it in developer mode (D263).
        unmade = lambda b: b.execute_script("const m = document.getElementById('making'); return m?.getClientRects().length ? m.innerText : ''")
        shown = wait_for(browser, lambda b: "Rédaction du compte rendu" in b.execute_script(bar), 3)
        said = browser.execute_script(bar)
        check("while they are written, the page says so, never by which model (D153, D232)",
              shown and "qwen" not in said.lower(), said)
        # Asked meanwhile for another meeting: it waits its turn, said on its page and in the list.
        browser.execute_script("location.hash = '#/meeting/2026-10-18_14-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "make-minutes"))
        press(browser, "make-minutes")  # its tab chosen first: a meeting without minutes opens on its transcript (D121 4b)
        waits = wait_for(browser, lambda b: "En attente · 1 avant" in state(b), 3)
        check("one asked while another is written waits its turn, said on its page", waits, state(browser))
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: len([c for c in b.find_elements(By.CSS_SELECTOR, "#groups .chip.making") if c.is_displayed()]) == 2, 3)
        # Each row's mark by its name: the making a ring, its words its label alone (D159, amended 2026-12-08).
        rowed = sorted(c.get_attribute("aria-label") or "" for c in browser.find_elements(By.CSS_SELECTOR, "#groups .chip.making") if c.is_displayed())
        check("the list says it too, on each meeting's row", rowed == ["Compte rendu en cours", "En attente"], rowed)
        # While its minutes are written, the meeting is busy: shown, never offered to be freed.
        browser.execute_script("location.hash = '#/free'")
        held = wait_for(browser, lambda b: [r.text for r in b.find_elements(By.CSS_SELECTOR, "#free .freeable.busy")], 3)
        busy = [r.text for r in browser.find_elements(By.CSS_SELECTOR, "#free .freeable.busy")]
        check("while its minutes are written, the meeting is busy on the page that frees space", held and "en cours de traitement" in " ".join(busy), busy)
        # Elsewhere when they are written — the settings, being changed —: that page is left alone.
        browser.execute_script("location.hash = '#/settings'")
        # Waited for by script: a lookup would choose « minutes »'s tab and write its address (D123).
        wait_for(browser, lambda b: b.execute_script("return !!document.getElementById('minutes')"), 5)
        browser.execute_script("window.__kept = document.getElementById('settings').firstElementChild")
        made = wait_for(browser, lambda b: (asked / "minutes.md").exists(), 10)
        check("what a meeting lacks is offered, and made on the word", made)
        time.sleep(2)
        left = browser.execute_script("return [document.getElementById('settings').firstElementChild === window.__kept, location.hash]")
        check("written while another page is shown, that page is not drawn again under the user", left == [True, "#/settings"], left)
        # The one waiting, now being written, shown: written, its page shows them by itself.
        browser.execute_script("location.hash = '#/meeting/2026-10-18_14-00'")
        turn = wait_for(browser, lambda b: (other / "minutes.md").exists(), 10)
        (WORK / "slow-minutes").unlink()
        check("then the one waiting is made in its turn, never dropped", turn)
        show_tab(browser, "minutes")
        # Shown on the minutes' own tab: a state in a tab not chosen is hidden for nothing (D121 4b).
        drawn = wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes") and b.execute_script(TAB_OF, "copy-minutes") is None
                         and not b.find_element(By.ID, "minutes-state").is_displayed(), 5)
        check("written, the page shows them by itself, the state gone", drawn,
              (state(browser), bool(browser.find_elements(By.ID, "copy-minutes")), browser.execute_async_script("window.__TAURI__.core.invoke('makings').then(arguments[arguments.length - 1])")))
        # The line never waits on an agreement: set aside, said on its page, the next one made.
        invoke = lambda command, args: browser.execute_script("window.__TAURI__.core.invoke(arguments[0], arguments[1])", command, args)
        makings = lambda: browser.execute_async_script("window.__TAURI__.core.invoke('makings').then(arguments[arguments.length - 1])")
        settled = window.file.read_text()
        unchosen = "\n".join(l for l in settled.splitlines() if not l.startswith(("minutes_provider", "minutes_model", "minutes_agreed"))) + "\n"
        (WORK / "slow-minutes").touch()
        invoke("minutes_redo", {"name": "2026-10-18_11-00", "provider": None, "model": None})
        wait_for(browser, lambda b: (makings()["minutes"] or {}).get("name") == "2026-10-18_11-00", 3)
        invoke("minutes_asked", {"name": "2026-10-18_11-00"})
        time.sleep(1)
        check("asked again for the one being written, without a Refaire…: not made a second time", makings()["minutes_waiting"] == [], makings())
        window.file.write_text(unchosen + 'minutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n')
        invoke("minutes_redo", {"name": "2026-10-18_11-00", "provider": None, "model": None})
        line = wait_for(browser, lambda b: makings()["minutes_waiting"] == ["2026-10-18_11-00"], 3)
        check("a Refaire… with the settings' model while being written: it waits its turn, never dropped", line, makings())
        invoke("minutes_redo", {"name": "2026-10-18_14-00", "provider": LLM_MARKER, "model": LLM_MODEL})
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        (WORK / "slow-minutes").unlink()
        passed = wait_for(browser, lambda b: makings()["minutes"] is None and not makings()["minutes_waiting"], 15)
        aside_ = wait_for(browser, lambda b: "En attente de votre accord pour l’envoi à openrouter.ai" in state(b) and b.find_elements(By.ID, "minutes-agree"), 5)
        check(
            "one needing the user's agreement is set aside, said on its page with the way to give it; the next one made",
            passed and aside_ and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL
            and browser.execute_script("return location.hash") == "#/meeting/2026-10-18_11-00",
            (makings(), state(browser), (WORK / "summary-args").read_text()),
        )
        browser.execute_script("location.hash = '#/'")
        chip_ = wait_for(browser, lambda b: "Accord requis" in [c.text for c in b.find_elements(By.CSS_SELECTOR, "#groups .chip.making") if c.is_displayed()], 3)
        check("the list says it, on the meeting's row", chip_)
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-agree"), 5)
        press(browser, "minutes-agree")
        wait_for(browser, lambda b: b.find_elements(By.ID, "agree-not"))
        press(browser, "agree-not")
        kept_ = wait_for(browser, lambda b: makings()["awaiting"] == {"2026-10-18_11-00": "openrouter.ai"}, 3)
        check("not now: still waiting for the word, nothing sent", kept_ and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL, makings())
        # The settings changed to this computer meanwhile — a server of the person's own there —: looked at again, made, no word needed.
        invoke("minutes_saved", {"provider": "http://127.0.0.1:9/v1", "model": "qwen3:14b", "key": None})
        again_ = wait_for(browser, lambda b: (WORK / "summary-args").read_text().split()[-1] == "qwen3:14b" and not makings()["awaiting"] and makings()["minutes"] is None, 10)
        check("set aside, then the settings changed: looked at again and made", again_, (makings(), (WORK / "summary-args").read_text()))
        # Taken from the line with no one chosen any more: said on its page, no window over the user.
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        (WORK / "slow-minutes").touch()
        invoke("minutes_redo", {"name": "2026-10-18_14-00", "provider": LLM_MARKER, "model": LLM_MODEL})
        wait_for(browser, lambda b: makings()["minutes"] is not None, 3)
        window.file.write_text(unchosen)
        # No one chosen, and « Auto » not ready — Kitokey's own engine's model not here (D122, D219).
        own_model.unlink()
        invoke("minutes_asked", {"name": "2026-10-18_11-00"})
        wait_for(browser, lambda b: makings()["minutes_waiting"] == ["2026-10-18_11-00"], 3)
        (WORK / "slow-minutes").unlink()
        unsaid = wait_for(browser, lambda b: "2026-10-18_11-00" in makings()["failed"], 15)
        time.sleep(1)
        check("taken from the line with no one chosen: said on its page, no settings window opened over the user",
              unsaid and browser.execute_script("return location.hash") == "#/meeting/2026-10-18_11-00", (makings(), browser.execute_script("return location.hash")))
        # No one chosen, Kitokey's own engine's model here again: « Auto » writes with it; nothing written to the
        # settings (D122, D219).
        own_model.write_bytes(b"GGUF")
        invoke("minutes_asked", {"name": "2026-10-18_11-00"})
        auto_ = wait_for(browser, lambda b: makings()["minutes"] is None and not makings()["minutes_waiting"] and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL, 15)
        check("no one chosen, Kitokey's own engine's model here: « Auto » writes with it here, Settings left as they were (D122, D219)",
              auto_ and BY_OWN_ENGINE.search((WORK / "summary-args").read_text()) is not None and "minutes_provider" not in window.file.read_text(),
              (makings(), (WORK / "summary-args").read_text(), window.file.read_text()))
        # Settings name a server of the person's own on this computer, so that Refaire's dialog offers two engines here.
        settled = unchosen + 'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "qwen3:14b"\n'
        window.file.write_text(settled)
        # The trash emptied of these, as the user would: the next check counts its own.
        for made_before in (WORK / "data" / "Trash" / "files").glob("minutes-before-*.md"):
            made_before.unlink()
            (WORK / "data" / "Trash" / "info" / f"{made_before.name}.trashinfo").unlink(missing_ok=True)
        # Refaire's dialog: another engine checked, kept for this meeting (D91, D121); the minutes there go to the trash once replaced.
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "minutes")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        browser.execute_script("document.querySelector('dialog.redo-dialog[open] fieldset')?.scrollIntoView({block: 'center'})")
        shot(browser, "6-redo")
        offered = browser.execute_script(REDO_DIALOG) or {}
        check(
            "Refaire's dialog offers the two places, Settings' server checked and « Par défaut », Kitokey's own engine beside it (D225, D219)",
            offered.get("marked") == ["online"] and offered.get("checked") == "online" and offered.get("free") == ["here", "online"],
            offered,
        )
        before = (asked / "minutes.md").read_text()
        kept_before = len(kept_versions(asked, "minutes"))
        redo_choose(browser, "here")
        browser.find_element(By.ID, "redo-dialog-do").click()
        def aside(folder):
            return sorted(folder.glob("minutes-before-*.md")) if folder.exists() else []

        # The minutes replaced kept in versions/, never in the trash (D113, D189). Waited for by their count, until
        # nothing is left set aside: the stand-in writes the same minutes each time, so an earlier kept one already
        # equals them, and the new one is moved there only once the making has ended — after « minutes_written »
        # (the attest at a6a17c4 read it in between).
        redone = wait_for(browser, lambda b: len(kept_versions(asked, "minutes")) == kept_before + 1
                          and before in kept_versions(asked, "minutes") and not aside(asked), 10)
        check(
            "made again with the model chosen, kept for this meeting, Settings unchanged; the minutes there kept in versions/ (D113, D189)",
            redone
            and json.loads((asked / "models.json").read_text()).get("minutes", {}).get("model") == LLM_MODEL
            and (WORK / "summary-args").read_text().split()[-1] == LLM_MODEL
            and 'minutes_model = "qwen3:14b"' in window.file.read_text()
            and not aside(asked),
            ((WORK / "summary-args").read_text(), len(kept_versions(asked, "minutes")), kept_before, before[:60], aside(asked)),
        )
        # Made again and failing — on this computer, then online through the agreement: the minutes
        # there stay, and the notice says a redo, not a first making.
        (WORK / "fail-minutes").touch()
        heard = WORK / "notified-redo"
        monitor = subprocess.Popen(
            ["dbus-monitor", "--session", "interface='org.freedesktop.Notifications',member='Notify'"],
            stdout=open(heard, "w"), stderr=subprocess.DEVNULL,
        )
        time.sleep(0.5)
        before = (asked / "minutes.md").read_text()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "minutes")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        redo_choose(browser, "here")
        browser.find_element(By.ID, "redo-dialog-do").click()
        # Made from its page, Kitokey's window in front: its end told there, never by a notification (D92).
        failed = wait_for(browser, lambda b: "Le dernier Refaire a échoué" in unmade(b) and b.find_elements(By.ID, "step-again-minutes"), 10)
        time.sleep(1)
        check("minutes made again that fail, from their page in front: the ones there stay, nothing notified (D92)",
              failed and (asked / "minutes.md").read_text() == before and "member=Notify" not in heard.read_text(), heard.read_text()[-400:])
        # The minutes kept, the failure is the redo's (#772): never « non fait » beside them, on the page nor in the list.
        chips = [c.text for c in browser.find_elements(By.CSS_SELECTOR, ".chip.making") if c.is_displayed()]
        check("minutes kept after a redo that failed: their chip says the last redo failed, never that none were made (#772)",
              failed and "Refaire échoué" in chips and "Échec compte rendu" not in chips and "pas pu être rédigé" not in unmade(browser), (chips, unmade(browser)))
        check("the failure said on the meeting's page too, in plain words, with a way to try again — never what the program said",
              failed and "not minutes" not in unmade(browser) and "not minutes" not in heard.read_text(), (unmade(browser), heard.read_text()[-400:]))
        # Its cause named by the program, its gesture said, on the page and in the notice (D29).
        check("the cause the program named is said with its gesture, on the page",
              "produit de compte rendu" in unmade(browser),
              (unmade(browser), heard.read_text()[-400:]))
        # The developer mode shows what the program said, under the sentence; never in a notice (D29).
        to_settings(browser)
        advanced_unfolded(browser)
        press(browser, "developer")
        wait_for(browser, lambda b: "developer = true" in window.file.read_text(), 5)
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        detailed = wait_for(browser, lambda b: "the provider's answer is not minutes" in unmade(b) and "Le dernier Refaire a échoué" in unmade(b), 5)
        check("in developer mode, what the program said is under the sentence", detailed, unmade(browser))
        # And the meeting's diagnostic: its makings' lines, every program's — nothing of a path of the run.
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "copy-diagnostic"), 5)
        lines = browser.execute_async_script(
            "window.__TAURI__.core.invoke('diagnostic', {name: '2026-10-18_11-00'}).then(arguments[arguments.length - 1])"
        )
        check("in developer mode, the meeting offers its diagnostic: its failed minutes, no path of the run",
              offered and '"shell.minutes_failed"' in lines and str(WORK) not in lines, lines[-600:])
        check("and each track's level, after the logs: one line a track, numbers only",
              lines.count('"type":"levels"') == 2 and lines.rstrip().endswith("}") and '"track":"remote"' in lines.splitlines()[-1], lines[-400:])
        # Copied, the window's toast says it, nothing in place (D120, criterion 4).
        browser.execute_script("window.__diagnostic = null; Object.defineProperty(navigator, 'clipboard', {configurable: true,"
                               " value: {writeText: async (t) => { window.__diagnostic = t; }}})")
        browser.execute_script(TOAST_WATCH)
        # In « Plus », the meeting page's menu since D121 (#1301): clicked once the menu has opened, as CY does.
        press(browser, "more-open")
        wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 3)
        wait_for(browser, lambda b: b.execute_script(
            "const e = document.getElementById('copy-diagnostic'); if (!e || !e.getClientRects().length) return false;"
            " const r = e.getBoundingClientRect(); return document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)?.closest('#copy-diagnostic') === e"), 5)
        press(browser, "copy-diagnostic")
        told = wait_for(browser, lambda b: toast_now(b) == ["status", "Diagnostic copié", True, True], 5)
        check("« Copier le diagnostic »: its lines on the clipboard, « Diagnostic copié » said by the window's toast, nothing in place (D120)",
              told and '"shell.minutes_failed"' in (browser.execute_script("return window.__diagnostic") or "")
              and said_in_place(browser, "Diagnostic copié") == [], (toast_now(browser), said_in_place(browser, "Diagnostic copié")))
        browser.execute_script("delete navigator.clipboard")
        to_settings(browser)
        advanced_unfolded(browser)
        press(browser, "developer")
        wait_for(browser, lambda b: "developer = false" in window.file.read_text(), 5)
        settled = window.file.read_text()
        window.file.write_text(
            "\n".join(line for line in settled.splitlines() if not line.startswith(("minutes_provider", "minutes_model", "minutes_agreed")))
            + '\nminutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n'
        )
        # This time a failure no code names: the earlier cause is not said again (D29).
        (WORK / "fail-minutes").unlink()
        (WORK / "fail-plainly").touch()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "minutes")
        redo_choose(browser, "online")
        time.sleep(1)
        since = len(heard.read_text())
        browser.find_element(By.ID, "redo-dialog-do").click()
        wait_for(browser, lambda b: b.find_elements(By.ID, "agree-send"))
        press(browser, "agree-send")
        # Only what is said after this gesture: a notice may show its title more than once.
        # Its page in front: the failure said there (below), never by a notification (D92).
        ended = wait_for(browser, lambda b: "member=Notify" in heard.read_text()[since:] or b.find_elements(By.ID, "step-again-minutes"), 10)
        time.sleep(1)
        said = heard.read_text()[since:]
        monitor.terminate()
        (WORK / "fail-plainly").unlink()
        check("asked through the agreement, still a redo, its page in front: the ones there stay, nothing notified (D92)",
              ended and "member=Notify" not in said and (asked / "minutes.md").read_text() == before, said[-400:])
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        plain = wait_for(browser, lambda b: "Le dernier Refaire a échoué" in unmade(b), 5)
        check("a later failure that names no cause does not show the earlier one's",
              plain and "produit de compte rendu" not in unmade(browser) and "produit de compte rendu" not in said, (unmade(browser), said[-300:]))
        time.sleep(3)
        left = sorted(p.name for p in asked.glob("minutes*"))
        # The versions the redos before kept stay (D113, D189); no copy of the failed one.
        check("nothing else is made after, no copy left beside", (asked / "minutes.md").read_text() == before and left == ["minutes.md"]
              and len(kept_versions(asked, "minutes")) == kept_before + 1, (left, (asked / "minutes.md").read_text()[:80], (WORK / "summary-args").read_text()))
        window.file.write_text(settled)
        # A versions/ that refuses (D189): the minutes replaced stay beside the new ones, never deleted.
        (asked / "versions").chmod(0o500)
        before = (asked / "minutes.md").read_text()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "minutes")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        browser.find_element(By.ID, "redo-dialog-do").click()
        # The new minutes written — they name their model —, then a moment for what follows them.
        written = wait_for(browser, lambda b: "model: qwen3:14b" in (asked / "minutes.md").read_text(), 10)
        time.sleep(2)
        kept = [path.read_text() for path in aside(asked)]
        check("a versions/ that refuses keeps the minutes replaced beside the new ones", written and kept == [before], kept)
        # Made again while versions/ still refuses: the copy kept is never written over.
        second = (asked / "minutes.md").read_text()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "minutes")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        redo_choose(browser, "here")
        browser.find_element(By.ID, "redo-dialog-do").click()
        written = wait_for(browser, lambda b: f"model: {LLM_MODEL}" in (asked / "minutes.md").read_text(), 10)
        time.sleep(2)
        kept = sorted(path.read_text() for path in aside(asked))
        check("made again, the copies kept are all there, none written over", written and kept == sorted([before, second]), kept)
        for path in aside(asked):
            path.unlink()
        # Minutes that cannot be set aside are not made over: nothing runs, they stay as they are.
        (asked / "minutes.md").chmod(0o000)
        (WORK / "summary-args").unlink()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes") or b.find_elements(By.ID, "make-minutes"))
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: '2026-10-18_11-00', provider: null, model: null})")
        time.sleep(3)
        (asked / "minutes.md").chmod(0o644)
        check(
            "minutes that cannot be set aside are not made over",
            not (WORK / "summary-args").exists() and f"model: {LLM_MODEL}" in (asked / "minutes.md").read_text() and not aside(asked),
            (WORK / "summary-args").exists(),
        )
        (asked / "versions").chmod(0o700)
        # Refaire… on the transcript: another model of this computer; the transcript there kept beside (D113).
        heard = (asked / "transcript.jsonl").read_text()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "transcription")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        offered = browser.execute_script(REDO_DIALOG) or {}
        check("Refaire's dialog: Settings' model on this computer checked, « Par défaut », another to choose, no service set up (D225)",
              offered.get("checked") == "here" and offered.get("marked") == ["here"] and offered["models"]["here"] == "Whisper large v3 turbo"
              and offered["buttons"] == {"here": "Changer de modèle", "online": "Ajouter un service…"}, offered)
        redo_choose(browser, "here", "ggml-small.bin")
        browser.find_element(By.ID, "redo-dialog-do").click()
        redone = wait_for(browser, lambda b: kept_versions(asked, "transcript") == [heard], 10)
        check(
            "the transcript made again with the model picked; the one there kept in versions/ (D113, D189)",
            redone
            and "Refait avec ggml-small." in (asked / "transcript.jsonl").read_text()
            and not sorted(asked.glob("transcript-before-*")),
            (asked / "transcript.jsonl").read_text(),
        )
        # A new transcript that fails: the one there comes back, nothing left aside.
        heard = (asked / "transcript.jsonl").read_text()
        (WORK / "fail-hearing").write_text("")
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "transcription")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        browser.find_element(By.ID, "redo-dialog-do").click()
        time.sleep(3)
        (WORK / "fail-hearing").unlink()
        check(
            "a new transcript that fails gives the one there back, nothing left aside",
            (asked / "transcript.jsonl").read_text() == heard and not sorted(asked.glob("transcript-before-*")),
            (asked / "transcript.jsonl").read_text(),
        )
        # Read on the transcript's tab, chosen again if the page drew itself anew (D121 4b).
        heard_state = lambda b: (show_tab(b, "transcript"), b.find_element(By.ID, "transcript-state").text)[1] if b.find_elements(By.ID, "transcript-state") else ""
        unheard = wait_for(browser, lambda b: "La transcription n’a pas pu être faite" in unmade(b) and b.find_elements(By.ID, "step-again-transcript"), 5)
        shot(browser, "9-transcript-failed")
        # Each tab's makers read with that tab shown (D121 4b): the minutes' and the transcript's.
        makers = []
        for key in ("minutes", "transcript"):
            show_tab(browser, key)
            makers.append(browser.find_element(By.ID, "meeting").text)
        check("what is not known of who wrote the minutes is left unsaid (#312)",
              all("— · —" not in text and "via —" not in text for text in makers),
              browser.execute_script(LINES, "#meeting .maker"))
        check("a transcript not made says so on its page in plain words, with a way to try again", unheard and "engine stopped" not in unmade(browser), unmade(browser))
        # Tried again as it was asked: made again with the meeting's own model, kept by the Refaire…, not resumed.
        # Made again — the one there kept in versions/ beside the earlier ones (D113, D189) —, never resumed from it.
        kept_before = len(kept_versions(asked, "transcript"))
        press(browser, "step-again-transcript")
        tried = wait_for(browser, lambda b: len(kept_versions(asked, "transcript")) == kept_before + 1, 10)
        check("Try again after a Refaire… makes it again with the meeting's own model it kept", tried and "Refait avec ggml-small" in (asked / "transcript.jsonl").read_text(), (asked / "transcript.jsonl").read_text() if (asked / "transcript.jsonl").exists() else "")
        back_ = wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.execute_script(REDO_DIALOG) is None, 5)
        check("Refaire is offered again once asked, the dialog gone", back_)
        # Being made: said on its card, by which model, for how long; a Refaire… meanwhile waits its
        # turn — the one being made too —, then is made, and the card shows it by itself.
        (WORK / "slow-hearing").touch()
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = '#/meeting/2026-10-18_11-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"))
        redo_open(browser, "transcription")
        wait_for(browser, lambda b: b.find_elements(By.ID, "redo-dialog-do"))
        paths = [browser.execute_script("return window.__TAURI__.core.invoke('settings_shown').then(s => s.model)")]
        redo_choose(browser, "here", "ggml-small.bin")
        browser.find_element(By.ID, "redo-dialog-do").click()
        # Being made: said by the page's one bar, the step and what makes it, its card silent (D92, #938).
        bar = ("const m = document.getElementById('making'); return m && m.getClientRects().length"
               " ? m.querySelector('.task').textContent : ''")
        making_ = wait_for(browser, lambda b: "Transcription en cours" in b.execute_script(bar), 3)
        shot(browser, "7-transcript-making")
        check("while it is made, the page's card says so, never by which model (D92, D153, D232)",
              making_ and "whisper" not in browser.execute_script(bar).lower()
              and not browser.find_elements(By.ID, "step-again-transcript"), browser.execute_script(bar))
        browser.execute_script("window.__TAURI__.core.invoke('transcript_redo', {name: '2026-10-18_11-00', model: arguments[0]})", paths[0])
        lined = lambda b: b.execute_async_script("window.__TAURI__.core.invoke('makings').then(m => arguments[arguments.length - 1](m.transcripts_waiting))")
        queued = wait_for(browser, lambda b: lined(b) == ["2026-10-18_11-00"], 3)
        check("a Refaire… while one is made waits its turn, never refused", queued, lined(browser))
        (WORK / "slow-hearing").unlink()
        said_ = lambda: (asked / "transcript.jsonl").read_text() if (asked / "transcript.jsonl").exists() else ""
        turned = wait_for(browser, lambda b: "Refait avec ggml-large" in said_() and (show_tab(b, "transcript"), "Refait avec ggml-large" in b.find_element(By.ID, "meeting").text)[1]
                          and b.execute_script(TAB_OF, "transcript-state") is None and not b.find_element(By.ID, "transcript-state").is_displayed(), 15)
        check("then made in its turn, and the card shows it by itself", turned, (said_(), heard_state(browser)))
    own_model.unlink(missing_ok=True)
