"""The window's e2e: the Mac App Store's trial and purchase, the store stood in (PDR-0010, D139)."""
from __future__ import annotations
import datetime as dt
import os
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_themed, shot_themed
from e2e.page import press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, playable, session, tray_click, wait_for

PRICE = "69,00\u00a0€"
SAID = "return [...document.querySelectorAll('#offer > h1, #offer > .says')].filter((e) => e.checkVisibility()).map((e) => e.textContent)"
BUTTONS = "return [...document.querySelectorAll('#offer button')].filter((e) => e.checkVisibility()).map((e) => [e.textContent, e.getAttribute('aria-disabled')])"
CARD = "return [...document.querySelectorAll('#trial-left .says, #trial-left button')].filter((e) => e.checkVisibility()).map((e) => e.textContent)"
# Read by script: the driver's own finder opens the tab that holds what it finds.
UNTOLD = ("return !document.getElementById('trial-left')"
          " && document.querySelector('#settings [role=tab][aria-selected=true]')?.dataset.key === 'general'")
FR = ["Essayez Kitokey gratuitement pendant 14 jours.", "Enregistrez toutes vos réunions, sans rien en moins.",
      "Après 14 jours, les nouveaux enregistrements s’arrêtent. Vos réunions restent à vous\u00a0: vous pouvez toujours les lire, les écouter et les exporter.",
      f"Pour continuer à enregistrer, achetez Kitokey une seule fois, à {PRICE}."]
EN = ["Try Kitokey free for 14 days.", "Record all your meetings, with nothing left out.",
      "After 14 days, new recordings stop. Your meetings stay yours: you can still read, play and export them.",
      f"To keep recording, buy Kitokey once for {PRICE}."]


def store_sold(now: dt.datetime) -> None:
    """EW. The Mac App Store's download, neither tried nor bought: the page before the trial says its 14 days, what
    stops, what stays and Apple's price; nothing records until the trial or the unlock, either at once and without a
    restart; every meeting still opens; over, it plays and is exported, and « Restore Purchases » is beside « Buy Kitokey »."""
    print("EW. the Mac's trial and purchase, the store stood in: said before it starts, started, bought, restored (D139)")
    asked = WORK / "recorder-args"
    meetings = WORK / "store-sold"
    name = "2026-10-18_12-00"
    session(meetings / name, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
    licence = WORK / "licence-store"
    begun = f"trial since {int((now - dt.timedelta(days=2, hours=1)).timestamp())}"
    over = f"trial since {int((now - dt.timedelta(days=15)).timestamp())}"

    def store(owned: str, price: str = PRICE, **answers: str) -> None:
        # Put in place whole: Kitokey reads it at any time.
        written = licence.with_suffix(".written")
        written.write_text("\n".join([owned, f"price {price}", *(f"{what} {answer}" for what, answer in answers.items())]) + "\n")
        os.replace(written, licence)

    def offered(browser, seconds: float = 5) -> bool:
        return wait_for(browser, lambda b: b.find_element(By.ID, "offer").is_displayed(), seconds)

    def gone(browser) -> bool:
        return wait_for(browser, lambda b: not b.find_elements(By.ID, "offer") and b.find_element(By.ID, "frame").is_displayed(), 5)

    def text(browser, element_id: str) -> str | None:
        return browser.execute_script("const e = document.getElementById(arguments[0]); return e?.checkVisibility() ? e.textContent : null", element_id)

    def records(browser) -> bool:
        asked.unlink(missing_ok=True)
        press(browser, "record")
        live = wait_for(browser, lambda b: "live" in b.find_element(By.ID, "record").get_attribute("class") and asked.exists(), 5)
        # A second press within half a second is the same one (D68).
        wait_for(browser, lambda b: False, 1)
        press(browser, "record")
        return live and wait_for(browser, lambda b: "live" not in b.find_element(By.ID, "record").get_attribute("class"), 5)

    def shots(browser, name: str) -> None:
        # The picture at rest, its motion run once.
        wait_for(browser, lambda b: b.execute_script("return document.getAnimations().every((a) => a.playState !== 'running')"), 3)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d139-{name}-{theme}", theme)

    def opened(locale: str) -> Window:
        window = Window(meetings, locale, 'reminder = false\nafter = "nothing"\n')
        window.env["KITOKEY_LICENCE"] = str(licence)
        return window

    asked.unlink(missing_ok=True)
    store("not bought", trial="cancelled", unlock="pending", restore="not bought")
    with opened("fr_FR.UTF-8") as browser:
        came = offered(browser)
        wait_for(browser, lambda b: PRICE in (text(b, "offer-price") or ""), 5)
        got = [browser.execute_script(SAID), browser.execute_script(BUTTONS)]
        check("neither tried nor bought: Kitokey opens on the trial's 14 days, what stops, what stays, and the price Apple says; to start, to buy, to restore, or later",
              came and got == [FR, [["Acheter Kitokey", None], ["Commencer l’essai", None], ["Restaurer les achats", None], ["Plus tard", None]]], got)
        check("its heading holds the focus, the window behind is not there",
              browser.execute_script("return document.activeElement.id") == "offer-heading" and not browser.find_element(By.ID, "frame").is_displayed())
        shots(browser, "offer-fr")
        for theme in ("light", "dark"):
            broken = axe_themed(browser, theme)
            check(f"the page before the trial, {theme}: no accessibility violation", broken == [], broken)
        reached = []
        for _ in range(4):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            reached.append(browser.execute_script("return document.activeElement.id"))
        check("by the keyboard, each button in turn", reached == ["offer-buy", "offer-start", "offer-restore", "offer-later"], reached)
        press(browser, "offer-start")
        wait_for(browser, lambda b: b.execute_script("return !storeAsked"), 5)
        check("Apple's dialog closed by the person: nothing said, the page as it was", text(browser, "offer-said") is None and offered(browser))
        press(browser, "offer-buy")
        said = "Votre achat attend une approbation. Kitokey se débloque dès qu’elle est donnée."
        check("a purchase waiting for an approval: said", wait_for(browser, lambda b: text(b, "offer-said") == said, 5), text(browser, "offer-said"))
        press(browser, "offer-restore")
        said = "Ce compte Apple n’a aucun achat à restaurer."
        check("nothing to restore: said", wait_for(browser, lambda b: text(b, "offer-said") == said, 5), text(browser, "offer-said"))
        # Apple asked, and not answering yet: a person reads its dialog, or no answer comes.
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " asked === 'store_asked' ? new Promise((done) => { window.answered = () => { window.__TAURI__.core = real; done({ said: 'failed', given: false, header: {} }); }; })"
                               " : real.invoke(asked, ...rest) }")
        press(browser, "offer-buy")
        held = browser.execute_script(BUTTONS)
        check("while Apple is asked: nothing else is asked of it, « Plus tard » stays",
              held == [["Acheter Kitokey", "true"], ["Commencer l’essai", "true"], ["Restaurer les achats", "true"], ["Plus tard", None]], held)
        press(browser, "offer-later")
        left = gone(browser)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
        check("« Plus tard » while Apple is asked: the window, a meeting opens",
              left and wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10))
        browser.execute_script("location.hash = '#/'; answered()")
        press(browser, "record")
        wait_for(browser, lambda b: PRICE in (text(b, "offer-price") or ""), 5)
        freed = browser.execute_script(BUTTONS)
        check("Apple answered since: the page back at the next recording, each button to press",
              freed == [["Acheter Kitokey", None], ["Commencer l’essai", None], ["Restaurer les achats", None], ["Plus tard", None]], freed)
        store("not bought", trial="unread")
        press(browser, "offer-start")
        said = "L’App Store n’a pas répondu. Vérifiez votre connexion, puis réessayez."
        check("Apple does not answer: said, the trial can be asked again", wait_for(browser, lambda b: text(b, "offer-said") == said, 5)
              and browser.execute_script(BUTTONS)[1] == ["Commencer l’essai", None], text(browser, "offer-said"))
        press(browser, "offer-later")
        check("« Plus tard »: the window, its meeting there to read", gone(browser)
              and wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#groups .session"), 5))
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
        check("a meeting still opens", wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10))
        # A press less than half a second after the last one is that one's double click (D68).
        time.sleep(0.5)
        press(browser, "record")
        check("a recording asked for from the window: nothing recorded, the page back", offered(browser) and not asked.exists(), asked.exists())
        press(browser, "offer-later")
        # Read once the page is gone, it hides the sidebar; for longer than the header takes to be asked again.
        check("« Plus tard » again: the sidebar never says the trial has ended", gone(browser)
              and not wait_for(browser, lambda b: text(b, "refused") is not None, 2), text(browser, "refused"))
        check("from the tray: nothing recorded, the page back", tray_click("Démarrer") and offered(browser) and not asked.exists(), asked.exists())
        store("not bought", trial=begun)
        press(browser, "offer-start")
        check("the trial started: the page gone, the next recording records, without a restart", gone(browser) and records(browser))
        # The trial's end reached while it records: judged at the next start alone, never cut.
        asked.unlink(missing_ok=True)
        wait_for(browser, lambda b: False, 1)
        press(browser, "record")
        live = lambda b: "live" in b.find_element(By.ID, "record").get_attribute("class")  # noqa: E731
        began = wait_for(browser, lambda b: live(b) and asked.exists(), 5)
        store(over)
        cut = wait_for(browser, lambda b: not live(b), 4)
        press(browser, "record")
        ended = wait_for(browser, lambda b: not live(b), 5)
        wait_for(browser, lambda b: False, 1)
        press(browser, "record")
        refused = wait_for(browser, lambda b: text(b, "refused") is not None, 5)
        check("the trial over during a recording: it goes on until stopped, the next one alone is refused",
              began and not cut and ended and refused, [began, cut, ended, refused])
        store(begun)
        press(browser, "record")
        wait_for(browser, live, 5)
        wait_for(browser, lambda b: False, 1)
        press(browser, "record")
        wait_for(browser, lambda b: not live(b), 5)
        browser.execute_script("location.hash = '#/settings/general'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "trial-left"), 10)
        got = browser.execute_script(CARD)
        check("Settings say the days left, with « Acheter Kitokey » and « Restaurer les achats »",
              got == ["Il reste 12 jours.", "Restaurer les achats", "Acheter Kitokey"], got)
        shots(browser, "settings-fr")
        store(begun, unlock="unread")
        press(browser, "trial-buy")
        check("bought from Settings, Apple silent: said there", wait_for(browser, lambda b: text(b, "trial-said") == said, 5), text(browser, "trial-said"))
        store(begun, unlock="bought")
        press(browser, "trial-buy")
        check("bought during the trial, from Settings: nothing more said of a trial, the same tab open", wait_for(browser, lambda b: b.execute_script(UNTOLD), 10))
        shots(browser, "bought-fr")
    store("not bought", price="unread", unlock="bought")
    with opened("fr_FR.UTF-8") as browser:
        offered(browser)
        unread = "L’App Store n’a pas donné le prix. Vérifiez votre connexion, puis réessayez."
        wait_for(browser, lambda b: text(b, "offer-price") == unread, 5)
        got = [text(browser, "offer-price"), browser.execute_script(BUTTONS)]
        check("the price not said: the trial cannot start before it, and it is asked again",
              got[0] == unread and ["Commencer l’essai", "true"] in got[1] and ["Réessayer", None] in got[1], got)
        shots(browser, "offer-unread-fr")
        store("not bought", unlock="bought")
        press(browser, "offer-again")
        check("asked again, said: the trial can start", wait_for(browser, lambda b: text(b, "offer-price") == FR[3], 5)
              and ["Commencer l’essai", None] in browser.execute_script(BUTTONS), browser.execute_script(BUTTONS))
        press(browser, "offer-buy")
        check("bought at once, no trial: the next recording records", gone(browser) and records(browser))
    playable(meetings / name)
    (meetings / name / "minutes.md").write_text(
        "---\ncontract: minutes/v3\nmade: 2026-10-18T12:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    store(over, unlock="cancelled", restore=over)
    with opened("fr_FR.UTF-8") as browser:
        check("the trial over: the window opens on the meetings, never on a trial already had", gone(browser))
        asked.unlink(missing_ok=True)
        press(browser, "record")
        wait_for(browser, lambda b: text(b, "buy"), 5)
        got = [text(browser, one) for one in ("buy", "restore", "store-said")]
        check("a recording asked for: nothing recorded, « Acheter Kitokey » and « Restaurer les achats »",
              got == ["Acheter Kitokey", "Restaurer les achats", None] and not asked.exists(), got)
        shots(browser, "over-fr")
        press(browser, "restore")
        nothing = "Ce compte Apple n’a aucun achat à restaurer."
        check("a trial over given back is nothing to record with: said", wait_for(browser, lambda b: text(b, "store-said") == nothing, 5), text(browser, "store-said"))
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
        wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.find_elements(By.ID, "share-open"), 10)
        press(browser, "play")
        played = wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('audio.track'); return !!a && a.currentTime > 0"), 10)
        written = WORK / "store-over.md"
        written.unlink(missing_ok=True)
        browser.execute_script("const real = window.__TAURI__.core, to = arguments[0]; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " asked === 'export_file_chosen' ? Promise.resolve(to) : real.invoke(asked, ...rest) }; window.restored = () => { window.__TAURI__.core = real; }", str(written))
        press(browser, "share-open")
        press(browser, "share-md")
        exported = wait_for(browser, lambda b: written.exists() and "Le devis est validé." in written.read_text(), 10)
        browser.execute_script("restored()")
        check("the trial over: a meeting already made plays, and its summary is exported", played and exported, [played, exported])
        store(over, restore="bought")
        press(browser, "restore")
        check("restored: the refusal gone, the next recording records",
              wait_for(browser, lambda b: text(b, "refused") is None and text(b, "restore") is None, 5) and records(browser))
    store("not bought", trial=begun)
    with opened("en_GB.UTF-8") as browser:
        offered(browser)
        wait_for(browser, lambda b: PRICE in (text(b, "offer-price") or ""), 5)
        got = [browser.execute_script(SAID), [one[0] for one in browser.execute_script(BUTTONS)]]
        check("in English: the same, before the trial", got == [EN, ["Buy Kitokey", "Start the trial", "Restore Purchases", "Later"]], got)
        shots(browser, "offer-en")
        press(browser, "offer-start")
        gone(browser)
        browser.execute_script("location.hash = '#/settings/general'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "trial-left"), 10)
        got = browser.execute_script(CARD)
        check("in English: the days left, in Settings", got == ["12 days left.", "Restore Purchases", "Buy Kitokey"], got)
        shots(browser, "settings-en")
        store(begun, unlock="bought")
        press(browser, "trial-buy")
        check("in English: bought, nothing more said of a trial, the same tab open", wait_for(browser, lambda b: b.execute_script(UNTOLD), 10))
        shots(browser, "bought-en")
    store("not bought", price="unread")
    with opened("en_GB.UTF-8") as browser:
        offered(browser)
        unread = "The App Store didn’t give the price. Check your connection, then try again."
        check("in English: the price not said", wait_for(browser, lambda b: text(b, "offer-price") == unread, 5), text(browser, "offer-price"))
        shots(browser, "offer-unread-en")
    store(over)
    with opened("en_GB.UTF-8") as browser:
        gone(browser)
        press(browser, "record")
        wait_for(browser, lambda b: text(b, "buy"), 5)
        got = [text(browser, one) for one in ("buy", "restore")]
        check("in English: the trial over, « Buy Kitokey » and « Restore Purchases »", got == ["Buy Kitokey", "Restore Purchases"], got)
        shots(browser, "over-en")
    # The store silent as Kitokey starts, until the window is drawn, 15 s at most.
    store("silent")
    answering = threading.Timer(15, store, ["not bought"])
    answering.start()
    with opened("fr_FR.UTF-8") as browser:
        before = (wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#groups .session") and b.find_element(By.ID, "frame").is_displayed(), 5)
                  and answering.is_alive() and not browser.find_elements(By.ID, "offer"))
        answering.cancel()
        store("not bought")
        check("the store silent as Kitokey starts: the window is drawn before its answer, the trial's page once it comes", before and offered(browser), before)
