"""The window's e2e: microphone (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import shot_themed
from e2e.page import BAR_H, BAR_W, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, stop_from_small, wait_for


def microphone_chosen(now: dt.datetime) -> None:
    """AO. The microphone chosen by hand beside Auto, in the bar's options at rest (D74, D90)."""
    print("AO. Auto and the system's microphones, keyboard alone, either theme, inside the bar opened; kept, for the next recording; none offered where capture lists none; a new device opens nothing (D74)")
    listed = WORK / "microphones"
    unread = WORK / "microphones-unread"
    slow = WORK / "microphones-slow"
    args = WORK / "recorder-args"
    def lines(*pairs) -> str:
        return "".join(json.dumps({"event": "microphone", "name": name, "description": said}) + "\n" for name, said in pairs)
    long_name = "Ryzen HD Audio Controller Digital Microphone with a very long name indeed that goes on and on"
    two = [("alsa_laptop", "Digital Microphone"), ("bluez_input.AA_BB", long_name)]
    choices = "return [...document.querySelectorAll('#small-microphones .choice')].map(c => [c.querySelector('.name').textContent, c.querySelector('input').value, c.querySelector('input').checked])"
    state = ("const b = document.getElementById('small-microphone'); const p = document.getElementById('small-microphones'); const a = document.activeElement;"
             "return {shown: !!b && b.getClientRects().length > 0, open: !!b && b.getAttribute('aria-expanded') === 'true', panel: !!p && !p.hidden, name: b && b.textContent, active: a.id,"
             " value: a.matches('#small-microphones input') ? a.value : null}")
    # The row the keyboard is on lies inside the list, whole.
    whole = ("const a = document.activeElement.closest('.choice'); const r = document.getElementById('small-microphones').getBoundingClientRect();"
             "if (!a) return null; const b = a.getBoundingClientRect(); return [b.top >= r.top - 0.5 && b.bottom <= r.bottom + 0.5, b.top, b.bottom, r.top, r.bottom]")
    fits = ("const e = document.scrollingElement; const p = document.getElementById('small-microphones'); const r = p.getBoundingClientRect();"
            "const inside = r.left >= -0.5 && r.right <= innerWidth + 0.5 && r.top >= -0.5 && r.bottom <= innerHeight + 0.5;"
            "const cut = [...p.querySelectorAll('.name, .says')].filter(x => x.scrollWidth > x.clientWidth + 1 || x.getBoundingClientRect().right > r.right + 0.5).map(x => x.textContent);"
            "return {scroll: [e.scrollHeight, e.clientHeight, e.scrollWidth, e.clientWidth], inside, cut, wide: [p.scrollWidth, p.clientWidth], size: [" + BAR_W + ", " + BAR_H + "], rect: [r.left, r.top, r.right, r.bottom]}")
    def fit(browser, what: str) -> None:
        holds = lambda got: got["scroll"][0] <= got["scroll"][1] and got["scroll"][2] <= got["scroll"][3] and got["inside"] and not got["cut"] and got["wide"][0] <= got["wide"][1]
        # The bar grows to hold the list.
        wait_for(browser, lambda b: holds(b.execute_script(fits)), 3)
        got = browser.execute_script(fits)
        ok = holds(got)
        check(f"{what}: nothing overflows or is cut, at {got['size']}", ok, got)
    def keys(browser, *pressed) -> None:
        ActionChains(browser).send_keys(*pressed).perform()
        time.sleep(0.2)
    def options(browser) -> None:
        """The bar's options opened (D90): the microphone is there."""
        wait_for(browser, lambda b: b.find_element(By.ID, "small-more").is_displayed(), 8)
        if browser.find_element(By.ID, "small-more").get_attribute("aria-expanded") != "true":
            press(browser, "small-more")
        wait_for(browser, lambda b: b.execute_script(state)["shown"], 8)
    # The bar as tall as it shows, and so over two frames: bar_fit's resize has landed (#1398).
    bar_settled = ("const done = arguments[0]; const size = () => { const e = document.scrollingElement; return [e.scrollHeight, innerHeight]; };"
                   " const a = size(); requestAnimationFrame(() => requestAnimationFrame(() => { const b = size();"
                   " done(a[0] === b[0] && a[1] === b[1] && b[0] <= b[1]); }));")
    # What the page held at the next press: the bar not yet as tall as it shows, the element pressed was scrolled
    # under the press and moved before its release, a press with no click (#1398).
    pressed_on = ("window.pressedOn = null; document.addEventListener('mousedown', () => {"
                  " const e = document.scrollingElement; window.pressedOn = [e.scrollHeight, innerHeight]; }, { capture: true, once: true });")
    def pick(browser) -> None:
        options(browser)
        # Pressed as a person can press it: once the bar has grown to show it, never while it is still 48 high.
        wait_for(browser, lambda b: b.execute_async_script(bar_settled), 5)
        browser.execute_script(pressed_on)
        press(browser, "small-microphone")
        pressed = browser.execute_script("return window.pressedOn")
        check("the name pressed on a bar as tall as it shows (#1398)", bool(pressed) and pressed[0] <= pressed[1], pressed)
    def row(browser, index: int) -> None:
        """A row of the open list clicked, as the name is pressed: the list opening grows the bar too (#1398)."""
        wait_for(browser, lambda b: b.execute_async_script(bar_settled), 5)
        browser.execute_script(pressed_on)
        browser.find_elements(By.CSS_SELECTOR, "#small-microphones .choice")[index].click()
        pressed = browser.execute_script("return window.pressedOn")
        check("a row of the list pressed on a bar as tall as it shows (#1398)", bool(pressed) and pressed[0] <= pressed[1], pressed)
    def to_the_name(browser) -> None:
        """By Tab alone, from where the window opened: the recording's gesture."""
        for _ in range(6):
            if browser.execute_script("return document.activeElement.id") == "small-microphone":
                return
            keys(browser, Keys.TAB)
    for language, (short, auto, title, gone, waits) in {
        "fr_FR.UTF-8": ("fr", "Micro\u00a0: Auto", "Micro\u00a0: Digital Microphone", "Le micro choisi est débranché\u00a0: Auto prend le relais.", "Votre micro n’est pas enregistré pour l’instant."),
        "en_US.UTF-8": ("en", "Microphone: Auto", "Microphone: Digital Microphone", "The microphone you chose is unplugged. Auto takes over.", "Your microphone isn’t being recorded right now."),
    }.items():
        for theme in ("light", "dark"):
            listed.write_text(lines(*two))
            args.unlink(missing_ok=True)
            taping = WORK / f"microphones-{short}-{theme}"
            taping.mkdir()
            window = Window(taping, language, 'after = "nothing"\n', small=True)
            if theme == "dark":
                window.env.update(GTK_THEME="Adwaita:dark")
            with window as browser:
                wait_for(browser, lambda b: b.find_element(By.ID, "small-more").is_displayed(), 8)
                # Read once the bar settled, bounded: « Plus d’options » shows before bar_fit has made it 48 high (#755).
                wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48, 3)
                closed = browser.execute_script("return [" + BAR_W + ", " + BAR_H + ", document.getElementById('small-more').getAttribute('aria-label')]")
                options(browser)
                opened = wait_for(browser, lambda b: b.execute_script("return " + BAR_H) > 48, 3)
                got = browser.execute_script(state)
                check(f"{short} {theme}: closed, 440 × 48; « {closed[2]} » opens the options under the row, the bar growing", closed[:2] == [440, 48] and opened
                      and browser.find_element(By.ID, "small-more").get_attribute("aria-expanded") == "true", [closed, browser.execute_script("return " + BAR_H)])
                check(f"{short} {theme}: at rest the name says Auto, closed", auto in got["name"] and not got["panel"], got)
                to_the_name(browser)
                keys(browser, Keys.ENTER)
                wait_for(browser, lambda b: len(b.execute_script(choices)) == 3, 5)
                got = browser.execute_script(state)
                shown = browser.execute_script(choices)
                check(f"{short} {theme}: Enter opens Auto and the system's microphones, Auto checked and focused",
                      got["open"] and got["panel"] and [c[1] for c in shown] == ["", "alsa_laptop", "bluez_input.AA_BB"] and shown[0][0] == "Auto" and shown[0][2] and got["value"] == "", [got, shown])
                check(f"{short} {theme}: the focus is Auto's own row, not the name", browser.execute_script("return document.activeElement === document.querySelector('#small-microphones input[value=\\'\\']')"))
                fit(browser, f"{short} {theme}: the list open")
                shot_themed(browser, f"d74-list-{short}-{theme}", theme)
                keys(browser, Keys.ARROW_DOWN)
                check(f"{short} {theme}: an arrow moves to the next", browser.execute_script(state)["value"] == "alsa_laptop", browser.execute_script(state))
                keys(browser, Keys.ENTER)
                got = browser.execute_script(state)
                check(f"{short} {theme}: Enter closes, the focus back on the name, which says the choice",
                      not got["panel"] and got["active"] == "small-microphone" and title in got["name"], got)
                wait_for(browser, lambda b: 'microphone = "alsa_laptop"' in window.file.read_text(), 3)
                check(f"{short} {theme}: the choice is kept in the settings", 'microphone_description = "Digital Microphone"' in window.file.read_text(), window.file.read_text())
                # Escape leaves as it was; opened again, the choice is the one checked.
                keys(browser, Keys.ENTER)
                wait_for(browser, lambda b: b.execute_script(state)["panel"], 3)
                check(f"{short} {theme}: opened again, the one kept is checked", browser.execute_script(state)["value"] == "alsa_laptop", browser.execute_script(state))
                # Arrows only move: Escape after them keeps the choice as it was.
                keys(browser, Keys.ARROW_UP)
                check(f"{short} {theme}: an arrow moves back to Auto", browser.execute_script(state)["value"] == "", browser.execute_script(state))
                keys(browser, Keys.ESCAPE)
                got = browser.execute_script(state)
                check(f"{short} {theme}: Escape closes, the focus back on the name", not got["panel"] and got["active"] == "small-microphone", got)
                time.sleep(0.5)
                check(f"{short} {theme}: arrows then Escape leave the choice as it was", 'microphone = "alsa_laptop"' in window.file.read_text() and title in browser.execute_script(state)["name"], window.file.read_text())
                # Home and End move alone; Space chooses, keeps and closes, as Enter does.
                keys(browser, Keys.ENTER)
                check(f"{short} {theme}: opened for Home and End", wait_for(browser, lambda b: b.execute_script(state)["panel"], 3))
                keys(browser, Keys.END)
                check(f"{short} {theme}: End reaches the last row", browser.execute_script(state)["value"] == "bluez_input.AA_BB", browser.execute_script(state))
                keys(browser, Keys.HOME)
                check(f"{short} {theme}: Home reaches Auto", browser.execute_script(state)["value"] == "", browser.execute_script(state))
                time.sleep(0.5)
                check(f"{short} {theme}: Home and End choose nothing", 'microphone = "alsa_laptop"' in window.file.read_text() and browser.execute_script(state)["panel"], window.file.read_text())
                keys(browser, Keys.END, Keys.SPACE)
                got = browser.execute_script(state)
                check(f"{short} {theme}: Space chooses the row and closes, the focus on the name", not got["panel"] and got["active"] == "small-microphone" and long_name[:20] in got["name"], got)
                check(f"{short} {theme}: what Space chose is kept", wait_for(browser, lambda b: 'microphone = "bluez_input.AA_BB"' in window.file.read_text(), 3), window.file.read_text())
                keys(browser, Keys.ENTER)
                wait_for(browser, lambda b: b.execute_script(state)["panel"], 3)
                keys(browser, Keys.HOME, Keys.ARROW_DOWN, Keys.SPACE)
                check(f"{short} {theme}: Space chooses again the first microphone", wait_for(browser, lambda b: 'microphone = "alsa_laptop"' in window.file.read_text(), 3), window.file.read_text())
                # So many that they scroll: each row the keyboard reaches is seen whole, short names and long.
                for count, length in ((14, 0), (20, 100)):
                    many = [(f"m{n}", f"Microphone {n} " + "x" * max(0, length - 14)) for n in range(count)]
                    listed.write_text(lines(*two, *many))
                    keys(browser, Keys.ENTER)
                    check(f"{short} {theme}: {count} more listed", wait_for(browser, lambda b: len(b.execute_script(choices)) == count + 3, 5), browser.execute_script(choices))
                    cut = []
                    for _ in range(count + 2):
                        keys(browser, Keys.ARROW_DOWN)
                        seen = browser.execute_script(whole)
                        if not seen or not seen[0]:
                            cut.append([browser.execute_script(state)["value"], seen])
                    check(f"{short} {theme}: {count} names of {length or 'a few'} characters: each row reached by the keyboard is seen whole", not cut and browser.execute_script(state)["value"] == f"m{count - 1}", cut)
                    keys(browser, Keys.ESCAPE)
                    time.sleep(0.5)
                    check(f"{short} {theme}: {count} names gone through, Escape leaves the choice as it was", 'microphone = "alsa_laptop"' in window.file.read_text(), window.file.read_text())
                listed.write_text(lines(*two))
                # Escape in the options, the list closed: they close, the bar back to its row, the focus on its chevron.
                to_the_name(browser)
                keys(browser, Keys.ESCAPE)
                folded = wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48, 3)
                check(f"{short} {theme}: Escape closes the options, 48 high again, the focus on « Plus d’options »",
                      folded and browser.execute_script("return [document.activeElement.id, document.activeElement.getAttribute('aria-expanded')]") == ["small-more", "false"],
                      browser.execute_script("return [innerHeight, document.activeElement.id]"))
                # The next recording takes it; capture says it gone: said, inside the window, the context open.
                press(browser, "small-record")
                wait_for(browser, lambda b: b.execute_script("return !document.querySelector('.small-live').hidden"), 8)
                check(f"{short} {theme}: the next recording names it", "--microphone alsa_laptop" in args.read_text(), args.read_text())
                (taping / "mic-gone").touch()
                press(browser, "small-more")
                said = "return document.querySelector('.check-says').textContent"
                wait_for(browser, lambda b: b.execute_script(said) != "", 5)
                check(f"{short} {theme}: gone, the small window says so", browser.execute_script(said) == gone, browser.execute_script(said))
                live = ("const e = document.scrollingElement; const out = [...document.querySelectorAll('.small-live > *')].filter(x => { const b = x.getBoundingClientRect(); return b.height > 0 && (b.right > innerWidth + 0.5 || b.bottom > innerHeight + 0.5); }).map(x => x.id || x.className);"
                        "return {scroll: [e.scrollHeight, e.clientHeight, e.scrollWidth, e.clientWidth], out}")
                # Settled, bounded: the bar grows to the sentence a moment after it is said (#755).
                settled = lambda got: got["scroll"][0] <= got["scroll"][1] and got["scroll"][2] <= got["scroll"][3] and not got["out"]
                wait_for(browser, lambda b: settled(b.execute_script(live)), 3)
                got = browser.execute_script(live)
                check(f"{short} {theme}: said with the context open, nothing overflows or is cut", got["scroll"][0] <= got["scroll"][1] and got["scroll"][2] <= got["scroll"][3] and not got["out"], got)
                shot_themed(browser, f"d74-gone-{short}-{theme}", theme)
                # Another of the same description is no return: the sentence stays, and it is true.
                (taping / "mic-same").write_text("Digital Microphone")
                time.sleep(0.6)
                check(f"{short} {theme}: a device of the same description is not the return", browser.execute_script(said) == gone, browser.execute_script(said))
                (taping / "mic-back").write_text("Digital Microphone")
                wait_for(browser, lambda b: b.execute_script(said) != gone, 5)
                check(f"{short} {theme}: back, it says so no more", browser.execute_script(said) == "", browser.execute_script(said))
                # A headset's, back with no call on it: not « not there », nor Auto: what is so.
                (taping / "mic-gone").touch()
                check(f"{short} {theme}: gone again, said again", wait_for(browser, lambda b: b.execute_script(said) == gone, 5), browser.execute_script(said))
                (taping / "mic-back-waits").touch()
                # Waited for what it says, not for « gone » to end: between the two the line is empty for a tick (#1327).
                check(f"{short} {theme}: back with no call, it says the microphone is not recorded for now",
                      wait_for(browser, lambda b: b.execute_script(said) == waits, 5), browser.execute_script(said))
                # Gone, and the recording ends so: the next one does not begin by saying it.
                (taping / "mic-gone").touch()
                check(f"{short} {theme}: gone a third time, said", wait_for(browser, lambda b: b.execute_script(said) == gone, 5), browser.execute_script(said))
                stop_from_small(browser)
                check(f"{short} {theme}: stopped, at rest", wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and not b.find_element(By.ID, "small-stop").is_displayed(), 8))
                # A press within half a second of the last is the same one, for the shell.
                time.sleep(0.8)
                press(browser, "small-record")
                check(f"{short} {theme}: the next recording runs", wait_for(browser, lambda b: b.execute_script("return !document.querySelector('.small-live').hidden"), 8))
                time.sleep(1)
                check(f"{short} {theme}: the next recording does not say the last one's gone", browser.execute_script(said) != gone, browser.execute_script(said))
                stop_from_small(browser)
                wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and not b.find_element(By.ID, "small-stop").is_displayed(), 8)
            # Kept for another start; Auto again takes the name away, from the file and the next start.
            with window as browser:
                options(browser)
                check(f"{short} {theme}: started again, the name says the choice kept", title in browser.execute_script(state)["name"], browser.execute_script(state))
                # A click chooses and closes, as a menu does — before the list read at the opening answers:
                # that answer, older than the choice, never takes it back.
                slow.touch()
                def click_row(index: int) -> None:
                    pick(browser)
                    wait_for(browser, lambda b: b.execute_script(state)["panel"], 3)
                    row(browser, index)
                    wait_for(browser, lambda b: not b.execute_script(state)["panel"], 3)
                    time.sleep(1.6)
                click_row(0)
                check(f"{short} {theme}: a click on Auto chooses it and closes, still Auto once the list has answered", auto in browser.execute_script(state)["name"], browser.execute_script(state))
                click_row(1)
                check(f"{short} {theme}: a click on a microphone before the list answers: still its name once it has", title in browser.execute_script(state)["name"], browser.execute_script(state))
                click_row(0)
                slow.unlink()
                check(f"{short} {theme}: Auto again, still Auto once the list has answered", auto in browser.execute_script(state)["name"], browser.execute_script(state))
                check(f"{short} {theme}: Auto takes the microphone out of the settings", wait_for(browser, lambda b: 'microphone = ' not in window.file.read_text(), 3), window.file.read_text())
                args.unlink(missing_ok=True)
                press(browser, "small-record")
                wait_for(browser, lambda b: args.exists(), 8)
                check(f"{short} {theme}: on Auto the recording names none", "--microphone" not in args.read_text(), args.read_text())
                wait_for(browser, lambda b: b.execute_script("return !document.querySelector('.small-live').hidden"), 8)
                stop_from_small(browser)
                wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and not b.find_element(By.ID, "small-stop").is_displayed(), 8)

    # What the fr light window above does not need twice: the other states, once.
    taping = WORK / "microphones-states"
    taping.mkdir()
    listed.write_text(lines(*two))
    with Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nmicrophone = "gone_one"\nmicrophone_description = "Casque parti"\n', small=True) as browser:
        pick(browser)
        wait_for(browser, lambda b: len(b.execute_script(choices)) == 4, 5)
        shown = browser.execute_script(choices)
        check("a choice no longer listed stays shown, checked, and says it is absent",
              shown[-1][:2] == ["Casque parti", "gone_one"] and shown[-1][2] and "Débranché" in browser.execute_script("return [...document.querySelectorAll('#small-microphones .choice')].at(-1).textContent"), shown)
        # A new device, the list open and closed: nothing opens, nothing moves; it is there next time.
        keys(browser, Keys.ESCAPE)
        handles = len(browser.window_handles)
        listed.write_text(lines(*two, ("usb_new", "USB Headset")))
        time.sleep(3)
        got = browser.execute_script(state)
        check("a new device arriving opens no window, no dialog, no list", len(browser.window_handles) == handles and not got["panel"] and not browser.find_elements(By.CSS_SELECTOR, "dialog, [role=dialog], [role=alertdialog]"), got)
        pick(browser)
        wait_for(browser, lambda b: any(c[1] == "usb_new" for c in b.execute_script(choices)), 5)
        check("the new device is there when the name is opened", any(c[1] == "usb_new" for c in browser.execute_script(choices)), browser.execute_script(choices))
        keys(browser, Keys.ESCAPE)
        # So many that they scroll inside the list, the last one reached by the keyboard.
        listed.write_text(lines(*[(f"mic{n}", f"Microphone {n}") for n in range(14)]))
        pick(browser)
        wait_for(browser, lambda b: len(b.execute_script(choices)) == 16, 5)
        fit(browser, "fifteen microphones")
        reach = "const p = document.getElementById('small-microphones'); return [p.scrollHeight > p.clientHeight, getComputedStyle(p).overflowY]"
        check("fifteen microphones scroll inside the list", browser.execute_script(reach) == [True, "auto"], browser.execute_script(reach))
        keys(browser, Keys.ESCAPE)
    # Settings that cannot be written (D82): the choice is said not kept, and the earlier one stays —
    # in the name, in the list opened again, and for the next recording.
    taping = WORK / "microphones-unwritten"
    taping.mkdir()
    listed.write_text(lines(*two))
    args.unlink(missing_ok=True)
    window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nmicrophone = "alsa_laptop"\nmicrophone_description = "Digital Microphone"\n', small=True)
    said = "return document.querySelector('.small-said').textContent"
    with window as browser:
        options(browser)
        kept = window.file.read_text()
        window.file.chmod(0o444)
        window.file.parent.chmod(0o555)
        try:
            pick(browser)
            wait_for(browser, lambda b: len(b.execute_script(choices)) == 3, 5)
            # The list read at the opening answered first: it never paints the name after the refusal.
            time.sleep(1.6)
            row(browser, 2)
            check("a choice the settings cannot keep is said not kept",
                  wait_for(browser, lambda b: "n’a pas été enregistré" in b.execute_script(said), 5), browser.execute_script(said))
            named = browser.execute_script(state)["name"]
            check("the name shows the earlier choice again", "Digital Microphone" in named and "Ryzen" not in named, named)
            if not browser.execute_script(state)["panel"]:
                pick(browser)
            wait_for(browser, lambda b: len(b.execute_script(choices)) == 3, 5)
            checked = [one[1] for one in browser.execute_script(choices) if one[2]]
            check("the list opened again checks the earlier choice", checked == ["alsa_laptop"], browser.execute_script(choices))
            keys(browser, Keys.ESCAPE)
            check("the settings are as they were", window.file.read_text() == kept, window.file.read_text())
            press(browser, "small-record")
            wait_for(browser, lambda b: args.exists(), 8)
            check("the next recording takes the earlier choice", "--microphone alsa_laptop" in args.read_text(), args.read_text())
            wait_for(browser, lambda b: b.execute_script("return !document.querySelector('.small-live').hidden"), 8)
            stop_from_small(browser)
            wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and not b.find_element(By.ID, "small-stop").is_displayed(), 8)
        finally:
            window.file.parent.chmod(0o755)
            window.file.chmod(0o644)
    # The list that cannot be read: said, Auto still there; none at all: nothing offered.
    taping = WORK / "microphones-unread-folder"
    taping.mkdir()
    unread.touch()
    with Window(taping, "fr_FR.UTF-8", 'after = "nothing"\n', small=True) as browser:
        pick(browser)
        # The sentence and the options are drawn together: both awaited, bounded, before either is read; a
        # list never opened is a FAIL naming what was there, never an exception that stops the shard (#896).
        drawn = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#small-microphones [role=status]") and b.execute_script(choices), 10)
        said = browser.execute_script("return document.querySelector('#small-microphones [role=status]')?.textContent ?? ''")
        shown = browser.execute_script(choices)
        check("a list that cannot be read is said, Auto still offered", drawn and "Auto" in shown[0][0] and "indisponible pour l’instant" in said,
              {"said": said, "options": shown, "state": browser.execute_script(state)})
        if drawn:
            fit(browser, "the list unread")
    unread.unlink()
    listed.unlink()
    taping = WORK / "microphones-none"
    taping.mkdir()
    args.unlink(missing_ok=True)
    with Window(taping, "fr_FR.UTF-8", 'after = "nothing"\n', small=True) as browser:
        time.sleep(1.5)
        check("where capture lists none — macOS, Windows —, no list is offered; the options still hold « Vérifier le son » (D90)",
              not browser.execute_script(state)["shown"] and browser.find_element(By.ID, "small-more").is_displayed(), browser.execute_script(state))
        press(browser, "small-record")
        wait_for(browser, lambda b: args.exists(), 8)
        check("and the recording names none", "--microphone" not in args.read_text(), args.read_text())
        wait_for(browser, lambda b: b.execute_script("return !document.querySelector('.small-live').hidden"), 8)
        press(browser, "small-more")
        opened = wait_for(browser, lambda b: b.find_element(By.ID, "small-context").is_displayed(), 3)
        check("recording, where capture lists none: no microphone in the options, nothing said of changing it (D90)",
              opened and not browser.find_element(By.ID, "small-microphone").is_displayed() and not browser.find_element(By.ID, "small-microphone-next").is_displayed())
        stop_from_small(browser)


def microphone_latest_answer(now: dt.datetime) -> None:
    """BK. The bar's microphone (#750): the list asked after a choice, before the shell has kept it, answers
    with the microphone as it was; that answer never brings it back. The choice's save is held in the
    page, the list opened again meanwhile — as the window's at-rest redraw can ask it, under a full run's load."""
    print("BK. the bar's microphone: a list read after a choice not yet kept never brings the microphone before back (#750)")
    captured = WORK / "microphones"
    left = captured.read_text() if captured.exists() else None
    captured.write_text("".join(json.dumps({"event": "microphone", "name": name, "description": said}) + "\n"
                                              for name, said in [("alsa_laptop", "Digital Microphone"), ("bluez_input.AA_BB", "USB Headset")]))
    (WORK / "microphones-slow").unlink(missing_ok=True)
    taping = WORK / "microphone-latest"
    taping.mkdir()
    name = "const b = document.getElementById('small-microphone'); return b ? b.textContent : ''"
    panel = "const p = document.getElementById('small-microphones'); return !!p && !p.hidden"
    # The choice's save held until released; each list read counted once answered.
    hold = ("const real = window.__TAURI__.core; let release; const held = new Promise((r) => { release = r; });"
            " window.releaseSave = release; window.listsAnswered = 0;"
            " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'microphone_chosen' ? held.then(() => real.invoke(asked, ...rest))"
            " : asked === 'microphones_listed' ? real.invoke(asked, ...rest).finally(() => { window.listsAnswered += 1; }) : real.invoke(asked, ...rest) };"
            " window.restoreCore = () => { window.__TAURI__.core = real; };")
    answered = lambda b: b.execute_script("return window.listsAnswered")
    window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nmicrophone = "alsa_laptop"\nmicrophone_description = "Digital Microphone"\n', small=True)
    with window as browser:
        wait_for(browser, lambda b: b.find_element(By.ID, "small-more").is_displayed(), 8)
        if browser.find_element(By.ID, "small-more").get_attribute("aria-expanded") != "true":
            press(browser, "small-more")
        shown = wait_for(browser, lambda b: "Digital Microphone" in b.execute_script(name), 8)
        check("the bar's options: the microphone kept is named", shown, browser.execute_script(name))
        browser.execute_script(hold)
        press(browser, "small-microphone")
        listed = wait_for(browser, lambda b: b.execute_script(panel) and answered(b) >= 1 and len(b.find_elements(By.CSS_SELECTOR, "#small-microphones .choice")) == 3, 5)
        browser.find_elements(By.CSS_SELECTOR, "#small-microphones .choice")[0].click()
        closed = wait_for(browser, lambda b: not b.execute_script(panel), 3)
        check("Auto clicked, its save held: the list closes, the name says Auto at once",
              listed and closed and "Auto" in browser.execute_script(name), browser.execute_script(name))
        # Asked after the choice, before the shell has it: the shell answers with the microphone before.
        before = answered(browser)
        press(browser, "small-microphone")
        read = wait_for(browser, lambda b: answered(b) > before, 5)
        time.sleep(0.3)
        check("the list read after the choice, its save still held: the name still says Auto (#750)",
              read and "Auto" in browser.execute_script(name), browser.execute_script(name))
        browser.execute_script("window.releaseSave()")
        kept = wait_for(None, lambda b: 'microphone = "alsa_laptop"' not in window.file.read_text(), 5)
        time.sleep(0.3)
        check("the save let through: Auto kept in the settings, and still named (#750)",
              kept and "Auto" in browser.execute_script(name), (window.file.read_text(), browser.execute_script(name)))
        browser.execute_script("window.restoreCore()")
    # What capture lists is left as the scenarios before had it.
    if left is None:
        captured.unlink()
    else:
        captured.write_text(left)


def microphone_rollback(now: dt.datetime) -> None:
    """BM. The bar's microphone (#839): a choice refused by the shell while a later one stands never puts the
    bar back. A then B chosen, both saves held in the page; A's refused, then B's let through: the bar names B
    throughout, the refusal is said while B waits, and B kept takes it away. First, one choice refused alone
    goes back to the microphone read from the shell at the start; then two choices both refused:
    the bar goes back to what the shell last kept, never to a choice it refused; last, the first of two
    quick choices kept and the second refused: back to the first."""
    print("BM. the bar's microphone: an earlier choice refused while a later one stands never puts the bar back (#839)")
    captured = WORK / "microphones"
    left = captured.read_text() if captured.exists() else None
    captured.write_text("".join(json.dumps({"event": "microphone", "name": name, "description": said}) + "\n"
                                for name, said in [("alsa_laptop", "Digital Microphone"), ("bluez_input.AA_BB", "USB Headset")]))
    (WORK / "microphones-slow").unlink(missing_ok=True)
    taping = WORK / "microphone-rollback"
    taping.mkdir()
    name = "const b = document.getElementById('small-microphone'); return b ? b.textContent : ''"
    panel = "const p = document.getElementById('small-microphones'); return !!p && !p.hidden"
    said = "const s = document.getElementById('small-said'); return s && !s.hidden ? s.textContent : ''"
    refused = "Votre choix de micro n’a pas été enregistré"
    # Each choice's save held in the page, in the order made, until let through or refused.
    hold = ("const real = window.__TAURI__.core; window.saves = [];"
            " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'microphone_chosen'"
            " ? new Promise((ok, no) => window.saves.push({ go: () => real.invoke(asked, ...rest).then(ok, no), refuse: () => no('REFUS') }))"
            " : real.invoke(asked, ...rest) };"
            " window.restoreCore = () => { window.__TAURI__.core = real; };")
    saves = lambda b: b.execute_script("return window.saves.length")

    def choose(browser, row: int) -> bool:
        press(browser, "small-microphone")
        listed = wait_for(browser, lambda b: b.execute_script(panel) and len(b.find_elements(By.CSS_SELECTOR, "#small-microphones .choice")) == 3, 10)
        if listed:
            browser.find_elements(By.CSS_SELECTOR, "#small-microphones .choice")[row].click()
        return listed and wait_for(browser, lambda b: not b.execute_script(panel), 10)

    def act(browser, n: int, how: str) -> bool:
        """The n-th save let through (`go`) or refused, once it is made: on a loaded machine a choice's save
        comes late (#858). Never made within 10 s, a FAIL says what was seen; the steps after it are not
        played — none of them could hold — and no exception ends the run."""
        made = wait_for(browser, lambda b: saves(b) > n, 10)
        if made:
            browser.execute_script(f"window.saves[{n}].{how}()")
        else:
            check(f"save {n + 1} made, to be {'let through' if how == 'go' else 'refused'} (#858)", False,
                  {"saves": saves(browser), "bar": browser.execute_script(name), "said": browser.execute_script(said)})
        return made

    window = Window(taping, "fr_FR.UTF-8", 'after = "nothing"\nmicrophone = "alsa_laptop"\nmicrophone_description = "Digital Microphone"\n', small=True)
    def played() -> None:
        with window as browser:
            wait_for(browser, lambda b: b.find_element(By.ID, "small-more").is_displayed(), 8)
            if browser.find_element(By.ID, "small-more").get_attribute("aria-expanded") != "true":
                press(browser, "small-more")
            shown = wait_for(browser, lambda b: "Digital Microphone" in b.execute_script(name), 8)
            check("the bar's options: the microphone kept is named", shown, browser.execute_script(name))
            browser.execute_script(hold)
            # The microphone read from the shell at the start, never chosen here, is what a lone refusal goes back to.
            chosen = choose(browser, 2) and wait_for(browser, lambda b: saves(b) == 1, 10)
            if not act(browser, 0, "refuse"):
                return
            told = wait_for(browser, lambda b: refused in b.execute_script(said), 3)
            time.sleep(0.3)
            check("the headset alone chosen and refused: the bar names Digital Microphone, read from the shell at the start, not Auto (#839)",
                  chosen and told and "Digital Microphone" in browser.execute_script(name), (chosen, browser.execute_script(name), browser.execute_script(said)))
            # A, the headset; then B, Auto: both saves held.
            chosen = choose(browser, 2) and choose(browser, 0) and wait_for(browser, lambda b: saves(b) == 3, 10)
            check("A then B chosen, both saves held: the bar names B", chosen and "Auto" in browser.execute_script(name),
                  (chosen, browser.execute_script(name)))
            if not act(browser, 1, "refuse"):
                return
            told = wait_for(browser, lambda b: refused in b.execute_script(said), 3)
            time.sleep(0.3)
            check("A's save refused while B stands: the refusal said, the bar still names B (#839)",
                  told and "Auto" in browser.execute_script(name), (browser.execute_script(said), browser.execute_script(name)))
            check("A refused: nothing of it in the settings", 'microphone = "alsa_laptop"' in window.file.read_text(), window.file.read_text())
            if not act(browser, 2, "go"):
                return
            kept = wait_for(None, lambda b: 'microphone = "alsa_laptop"' not in window.file.read_text(), 5)
            gone = wait_for(browser, lambda b: b.execute_script(said) == "", 3)
            check("B let through: Auto kept in the settings, the bar names it, nothing left said (#839)",
                  kept and gone and "Auto" in browser.execute_script(name),
                  (window.file.read_text(), browser.execute_script(name), browser.execute_script(said)))
            # Both refused, from Auto kept: the headset, then « Digital Microphone »; each refused in turn.
            # The bar goes back to what the shell last kept, Auto — never to the headset, never kept.
            chosen = choose(browser, 2) and choose(browser, 1) and wait_for(browser, lambda b: saves(b) == 5, 10)
            check("from Auto kept, the headset then Digital chosen, both saves held: the bar names Digital",
                  chosen and "Digital Microphone" in browser.execute_script(name), (chosen, browser.execute_script(name)))
            if not act(browser, 3, "refuse"):
                return
            wait_for(browser, lambda b: refused in b.execute_script(said), 3)
            if not act(browser, 4, "refuse"):
                return
            time.sleep(0.5)
            check("both refused: the bar names Auto, the microphone the shell kept, never the headset; the refusal said (#839)",
                  "Auto" in browser.execute_script(name) and refused in browser.execute_script(said) and 'microphone = ' not in window.file.read_text(),
                  (browser.execute_script(name), browser.execute_script(said), window.file.read_text()))
            # Two quick choices, the first kept, the second refused: the headset held, Digital chosen while it
            # waits — the list read on opening not taken —, the headset let through, Digital refused. The bar
            # goes back to the headset, the shell's last kept, not to what the list read before them.
            chosen = choose(browser, 2) and choose(browser, 1) and wait_for(browser, lambda b: saves(b) == 7, 10)
            if not act(browser, 5, "go"):
                return
            kept = wait_for(None, lambda b: 'microphone = "bluez_input.AA_BB"' in window.file.read_text(), 5)
            if not act(browser, 6, "refuse"):
                return
            told = wait_for(browser, lambda b: refused in b.execute_script(said), 3)
            time.sleep(0.3)
            check("the headset kept, then Digital refused: the bar names the headset, the shell's last kept (#839)",
                  chosen and kept and told and "USB Headset" in browser.execute_script(name),
                  (chosen, kept, browser.execute_script(name), browser.execute_script(said), window.file.read_text()))
            browser.execute_script("window.restoreCore()")

    try:
        played()
    finally:
        # What capture lists is left as the scenarios before had it.
        if left is None:
            captured.unlink()
        else:
            captured.write_text(left)
