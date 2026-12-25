"""The window's e2e: pointer (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import time
from selenium.common.exceptions import WebDriverException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.page import context_opened
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def press_on_the_page_left(now: dt.datetime) -> None:
    """BL. Another page asked for: the page left is gone at once, nothing of it to press; a drawing
    that fails is said, with a way out and a way to try again; what is agreed to names its meeting."""
    print("BL. the page left goes at once: nothing to press, nothing sent; a failed drawing has a way out; the agreement names its meeting")
    meetings = WORK / "pressed"
    minutes = ("---\ncontract: minutes/v2\nmade: 2026-10-28T10:00:00+01:00\nprovider: writes.example\nmodel: m\ncontext: null\n{}---\n\n"
               "## 1.\n\nLe budget.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    left, asked, third = meetings / "2026-10-26_09-00", meetings / "2026-10-26_11-00", meetings / "2026-10-26_13-00"
    for folder, named in ((left, 'title: "Le budget inventé"\n'), (asked, ""), (third, "")):
        session(folder, now - dt.timedelta(days=3), 0.1, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.4,"end":1.2,"text":"Le budget.","edited":"2026-10-29T09:00:00+01:00"}\n'
            '{"type":"complete","duration":1.0}\n')
        (folder / "minutes.md").write_text(minutes.format(named))
    written = (left / "minutes.md").read_text()
    args = WORK / "summary-args"
    service = 'reminder = false\nminutes_provider = "https://writes.example/v1"\nminutes_model = "m"\n'
    # `opened` answers 800 ms late; `listed` refused by `refusing` calls from now, each `after` ms late.
    late = ("const real = window.__TAURI__.core; window.refusing = arguments[0] ?? 0; const after = arguments[1] ?? 0; window.__TAURI__.core = { ...real, invoke: async (asked, ...rest) => {"
            " if (asked === 'opened') await new Promise((r) => setTimeout(r, 800));"
            " if (asked === 'listed' && window.refusing > 0) { window.refusing -= 1; await new Promise((r) => setTimeout(r, after)); window.threw = true; throw Object.assign(new Error('REFUS'), { name: 'ScenarioBL' }); }"
            " return real.invoke(asked, ...rest); } }; window.restore = () => { window.__TAURI__.core = real; };")
    page_of = "return document.getElementById('meeting').hidden ? null : document.getElementById('minutes-state')?.dataset.name ?? null"
    said = "const p = document.getElementById('pane-said'); return p.hidden ? '' : p.textContent"
    not_shown = "Impossible d’afficher cette page. Réessayez."
    # Anything of the pages left, sampled until the page asked for is drawn.
    watching = ("const target = arguments[0]; window.seen = 0; window.addEventListener('hashchange', () => { window.watch = setInterval(() => { const m = document.getElementById('meeting');"
                " if (m.querySelector('#minutes-state')?.dataset.name === target) clearInterval(window.watch);"
                " else if (m.querySelector('button, a, input, textarea, select') || document.getElementById('agree').childElementCount) window.seen += 1; }, 10); }, { once: true });")
    def at_page(browser, folder):
        browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
        wait_for(browser, lambda b: b.execute_script(page_of) == folder.name, 10)
    def pressed(browser, element, key):
        # As a pointer does, at its place on the screen, or the key to what holds the focus.
        try:
            if key is None:
                element.click()
            else:
                ActionChains(browser).send_keys(key).perform()
        except WebDriverException:
            pass
    def nothing_sent():
        return not args.exists() and (left / "minutes.md").read_text() == written and not (left / "confidential").exists()
    with Window(meetings, "fr_FR.UTF-8", service + 'minutes_agreed = "writes.example"\n') as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.execute_script(page_of) is not None, 10)
        for kind, keys in (("minutes-redo", (None, Keys.ENTER, Keys.SPACE)), ("step-again-minutes", (None, Keys.ENTER, Keys.SPACE)), ("confidential-switch", (None, Keys.SPACE))):
            for key in keys:
                at_page(browser, left)
                args.unlink(missing_ok=True)
                found = browser.find_element(By.ID, kind)
                browser.execute_script("arguments[0].focus()", found)
                browser.execute_script(late)
                browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
                pressed(browser, found, key)
                during = browser.execute_script("return [document.getElementById('meeting').childElementCount, !!document.querySelector('dialog.redo-dialog')]")
                drawn = wait_for(browser, lambda b: b.execute_script(page_of) == asked.name, 5)
                browser.execute_script("window.restore()")
                check(f"{kind} ({'pointer' if key is None else 'key'}) while another meeting is asked for: nothing to press, nothing started, nothing sent",
                      drawn and during == [0, False] and nothing_sent(), (during, args.read_text() if args.exists() else ""))
        # Two addresses fast: nothing of either page left until the last is drawn, the first's refusal says nothing.
        at_page(browser, left)
        browser.execute_script(watching, third.name)
        browser.execute_script("window.threw = false")
        browser.execute_script(late, 1, 300)
        browser.execute_script(f"location.hash = '#/meeting/{asked.name}'; setTimeout(() => {{ location.hash = '#/meeting/{third.name}'; }}, 50);")
        wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{third.name}", 2)
        wait_for(browser, lambda b: b.execute_script("return window.threw === true"), 2)
        quiet = browser.execute_script(said)
        drawn = wait_for(browser, lambda b: b.execute_script(page_of) == third.name, 5)
        browser.execute_script("window.restore()")
        check("two addresses fast: nothing of the page left, the first's refusal says nothing, the last is drawn",
              drawn and browser.execute_script("return window.seen") == 0 and quiet == "" and browser.execute_script(said) == "", (browser.execute_script("return window.seen"), quiet))
        # The same meeting at its own address: kept, with what is typed and the focus.
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script("return ['', '#/'].includes(location.hash)") and b.execute_script(page_of) is not None, 5)
        beside = browser.execute_script(page_of)
        context_opened(browser)
        browser.execute_script("window.__kept = document.getElementById('context-text'); window.__kept.focus()")
        browser.execute_script(f"location.hash = '#/meeting/{beside}'")
        same = wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{beside}" and b.execute_script("return document.getElementById('meeting').dataset.at === location.hash"), 5)
        check("its own address: the page kept, its field and the focus with it",
              same and browser.execute_script("return window.__kept.isConnected && document.activeElement === window.__kept"), browser.execute_script("return document.activeElement.id"))
        # Away and straight back: the page left is drawn anew, never left empty as if kept.
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script("return ['', '#/'].includes(location.hash)") and b.execute_script(page_of) == beside, 5)
        other = left.name if beside != left.name else asked.name
        browser.execute_script(late)
        browser.execute_script(f"location.hash = '#/meeting/{other}'; setTimeout(() => {{ location.hash = '#/meeting/{beside}'; }}, 50);")
        wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{beside}", 2)
        wait_for(browser, lambda b: b.execute_script(page_of) == beside, 5)
        browser.execute_script("window.restore()")
        check("away and straight back: the page is there", browser.execute_script(page_of) == beside, browser.execute_script("return document.getElementById('meeting').childElementCount"))
        # A page come after one left arrives; drawn again where it stands, it does not.
        # Its fade seen as it starts, not read after: once over, the page no longer arrives (#1357).
        browser.execute_script("window.__arrives = 0; document.addEventListener('animationstart', (e) => {"
                               " if (e.animationName === 'page-arrives' && e.target === document.getElementById('meeting').firstElementChild) window.__arrives++; }, true)")
        at_page(browser, asked)
        moved = "return getComputedStyle(document.getElementById('meeting').firstElementChild).animationName"
        check("a page come after one left arrives, once", wait_for(browser, lambda b: b.execute_script("return window.__arrives") == 1, 5),
              browser.execute_script("return window.__arrives"))
        # A part of the arrived page shown again — as its banner, #page-said, is —: it does not fade again from 0.4
        # (#1357: a flicker for the user, and axe measuring the page mid-fade).
        time.sleep(0.3)
        again = ("const part = document.getElementById('meeting').firstElementChild; part.hidden = true; void part.offsetWidth;"
                 " part.hidden = false; void part.offsetWidth; return getComputedStyle(part).animationName")
        check("a part of the arrived page shown again: it does not fade again (#1357)", browser.execute_script(again) == "none", browser.execute_script(again))
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        check("drawn again where it stands: it does not", wait_for(browser, lambda b: b.execute_script(moved) == "none", 5), browser.execute_script(moved))
        browser.execute_script(f"location.hash = '#/meeting/{beside}'")
        wait_for(browser, lambda b: b.execute_script(page_of) == beside, 5)
        # A focus's drawing that fails on the page asked for: it stays; said.
        browser.execute_script("window.stopped = false; player = { name: arguments[0], stop() { window.stopped = true; } }", beside)
        browser.execute_script(late, 1, 0)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        told = wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
        check("a drawing that fails on the page shown: said, the page stays, what plays plays on", told and browser.execute_script(page_of) == beside and browser.execute_script("return window.stopped") is False, browser.execute_script(page_of))
        browser.execute_script("player = null")
        browser.execute_script("window.restore()")
        # A throw in the drawing: nothing of the page left, said; tried again, drawn; logged.
        at_page(browser, left)
        browser.execute_script("window.logged = []; const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => { if (asked === 'page_failed') window.logged.push(rest[0]); return real.invoke(asked, ...rest); } }; window.restore = () => { window.__TAURI__.core = real; };"
                               "window.__drawn = showMeeting; showMeeting = () => { throw Object.assign(new Error('REFUS'), { name: 'ScenarioBL' }); };")
        browser.execute_script("player = { name: arguments[0], stop() { window.stopped = true; } }", asked.name)
        browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
        told = wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
        check("a throw in the drawing: said, nothing of the page left, what played stopped",
              told and browser.execute_script("return document.getElementById('meeting').querySelector('button, a, input, textarea, select') === null && window.stopped === true"), browser.execute_script("return [window.stopped, document.getElementById('meeting').textContent.slice(0, 80)]"))
        logged = browser.execute_script("return window.logged")
        check("a throw in the drawing: logged, with its kind", bool(logged) and logged[0]["kind"] == "ScenarioBL", logged)
        browser.execute_script("showMeeting = window.__drawn; window.restore()")
        again = browser.find_element(By.ID, "pane-again")
        check("tried again: offered, its words", again.is_displayed() and again.text == "Réessayer", again.text)
        again.click()
        check("tried again: drawn, the sentence and the button gone", wait_for(browser, lambda b: b.execute_script(page_of) == asked.name and b.execute_script(said) == "" and not b.find_element(By.ID, "pane-again").is_displayed(), 5))
        # The list refusing: a way out and a working retry, at each width.
        for size_, narrow in (((1100, 800), False), ((420, 400), True)):
            browser.set_window_size(*size_)
            wait_for(browser, lambda b: b.execute_script("return innerWidth < 840") == narrow, 5)
            at_page(browser, left)
            browser.execute_script(late, 99, 0)
            browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
            told = wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
            place = "const r = document.getElementById('pane-again').getBoundingClientRect(); return r.width > 0 && r.top >= 0 && r.bottom <= innerHeight"
            out = "#pane-back" if narrow else "#groups .session"
            check(f"`listed` refused at {size_[0]}: said, retry in sight, a way out, nothing of the page left",
                  told and browser.execute_script(place) and browser.find_element(By.CSS_SELECTOR, out).is_displayed() and browser.execute_script("return document.getElementById('meeting').childElementCount") == 0)
            # The list's own address, still refused: the sentence, retry in sight; the retry reads the list once it reads.
            browser.execute_script("location.hash = '#/'")
            told = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/" and b.execute_script(said) == not_shown, 5)
            check(f"`#/` with `listed` refused at {size_[0]}: said, retry in sight", told and browser.execute_script(place), browser.execute_script(said))
            browser.execute_script("window.refusing = 0; window.restore()")
            browser.find_element(By.ID, "pane-again").click()
            check(f"retried at {size_[0]}: the list and no sentence", wait_for(browser, lambda b: b.execute_script(said) == "" and b.find_elements(By.CSS_SELECTOR, "#groups .session")[0].is_displayed(), 5))
            if narrow:
                # On the list itself, shown: a drawing that fails there says so above it.
                browser.execute_script(late, 1, 0)
                browser.execute_script("window.dispatchEvent(new Event('focus'))")
                wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
                above = ("const y = (e) => e.getBoundingClientRect(); const p = y(document.getElementById('pane-said')), a = y(document.getElementById('pane-again')), r = y(document.querySelector('#groups .session'));"
                         " return [p.top >= 0, p.bottom <= a.top, a.bottom <= r.top, r.height > 0]")
                check("at 420, on the list: the sentence, its retry, then the list", browser.execute_script(above) == [True, True, True, True], browser.execute_script(above))
                browser.execute_script("window.restore()")
                browser.find_element(By.ID, "pane-again").click()
                wait_for(browser, lambda b: b.execute_script(said) == "", 5)
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.execute_script("return innerWidth >= 840"), 5)
        # That sentence no longer the last word: a meeting then gone keeps its own, its retry gone.
        at_page(browser, left)
        browser.execute_script(late, 1, 0)
        browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
        wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
        browser.execute_script("window.restore()")
        browser.execute_script("location.hash = '#/meeting/gone'")
        wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/" and b.execute_script(page_of) is not None, 5)
        check("then a meeting gone: its own sentence, said and kept, no retry", browser.execute_script(said).startswith("Impossible d’ouvrir cette réunion") and not browser.find_element(By.ID, "pane-again").is_displayed(), browser.execute_script(said))
        # A failure's row and link: nothing marked for a page no longer shown.
        at_page(browser, left)
        browser.execute_script(late, 1, 0)
        browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
        wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
        browser.execute_script("window.restore()")
        check("a failure: no row left marked", browser.execute_script("return document.querySelectorAll('#groups .session[aria-current]').length") == 0)
        browser.execute_script("location.hash = '#/settings/storage'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "sessions"), 5)
        browser.execute_script(late, 1, 0)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
        browser.execute_script("window.restore()")
        check("a failure: Réglages no longer marked", browser.execute_script("return document.getElementById('settings-link').getAttribute('aria-current')") != "page")
        browser.find_element(By.ID, "pane-again").click()
        wait_for(browser, lambda b: b.execute_script(said) == "", 5)
        # An address that is none: the page goes, the drawing's failure says so.
        at_page(browser, left)
        browser.execute_script("location.hash = '#/meeting/%E0%A4%A'")
        told = wait_for(browser, lambda b: b.execute_script(said) == not_shown, 5)
        check("an address that does not decode: the page gone, said", told and browser.execute_script("return document.getElementById('meeting').childElementCount") == 0, browser.execute_script(said))
        # Settings: a link to where it is draws nothing, what is typed stays; left and back, nothing kept, as ever.
        browser.execute_script("location.hash = '#/settings/storage'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "sessions"), 5)
        browser.execute_script("const f = document.getElementById('sessions'); f.value = '/typed'; f.dispatchEvent(new Event('input'))")
        browser.execute_script("const real = window.__TAURI__.core; window.drawn = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => { if (asked === 'settings_shown') window.drawn += 1; return real.invoke(asked, ...rest); } }; window.restore = () => { window.__TAURI__.core = real; };")
        browser.find_element(By.ID, "settings-link").click()
        # Nothing to wait for if it holds: a drawing, had it come, comes within this.
        wait_for(browser, lambda b: b.execute_script("return window.drawn") > 0, 0.7)
        drawing_ = browser.execute_script("return [window.drawn, document.getElementById('sessions').value]")
        browser.execute_script("window.restore()")
        check("Réglages clicked again: nothing drawn, what is typed stays", drawing_ == [0, "/typed"], drawing_)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script(page_of) is not None, 5)
        browser.execute_script("location.hash = '#/settings/storage'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "sessions"), 5)
        check("left and back: what was typed and not saved is gone, as ever", browser.execute_script("return document.getElementById('sessions').value") != "/typed")
    # The agreement page: Envoyer is a send.
    for key in (None, Keys.ENTER, Keys.SPACE):
        window = Window(meetings, "fr_FR.UTF-8", service)
        with window as browser:
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: b.execute_script(page_of) is not None, 10)
            browser.execute_script(f"location.hash = '#/agree/{left.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "agree-send"), 10)
            args.unlink(missing_ok=True)
            found = browser.find_element(By.ID, "agree-send")
            browser.execute_script("arguments[0].focus()", found)
            browser.execute_script(late)
            browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
            pressed(browser, found, key)
            drawn = wait_for(browser, lambda b: b.execute_script(page_of) == asked.name, 5)
            browser.execute_script("window.restore()")
            check(f"Envoyer ({'pointer' if key is None else 'key'}) while another meeting is asked for: nothing sent, nothing agreed to",
                  drawn and nothing_sent() and "minutes_agreed" not in window.file.read_text(), window.file.read_text())
    # Pages that act on no meeting act all the same: a press on them while `listed` holds the way out.
    held = ("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: async (asked, ...rest) => {"
            " if (asked === 'listed') await new Promise((r) => setTimeout(r, 1000)); return real.invoke(asked, ...rest); } }; window.restore = () => { window.__TAURI__.core = real; };")
    for key in (None, Keys.ENTER):
        window = Window(meetings, "fr_FR.UTF-8", service)
        with window as browser:
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: b.execute_script(page_of) is not None, 10)
            browser.execute_script("location.hash = '#/free'")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#free .freeable input"), 10)
            browser.execute_script("document.querySelector('#free .freeable input').click()")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('free-do')?.disabled === false"), 5)
            files = sorted(meetings.glob("*/local.wav"))
            found = browser.find_element(By.ID, "free-do")
            browser.execute_script("arguments[0].focus()", found)
            browser.execute_script(held)
            browser.execute_script("location.hash = '#/'")
            pressed(browser, found, key)
            during = browser.execute_script("return document.getElementById('free').childElementCount")
            settled = wait_for(browser, lambda b: b.execute_script(page_of) is not None, 5)
            browser.execute_script("window.restore()")
            check(f"Libérer ({'pointer' if key is None else 'key'}) while another page is asked for: the file still there",
                  settled and during == 0 and all(file.exists() for file in files), (during, [file.parent.name for file in files if not file.exists()]))
            browser.execute_script("location.hash = '#/settings'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "reminder"), 10)
            before = window.file.read_text()
            found = browser.find_element(By.ID, "reminder")
            browser.execute_script("arguments[0].focus()", found)
            browser.execute_script(held)
            browser.execute_script("location.hash = '#/'")
            pressed(browser, found, Keys.SPACE if key else None)
            during = browser.execute_script("return document.getElementById('settings').childElementCount")
            settled = wait_for(browser, lambda b: b.execute_script(page_of) is not None, 5)
            browser.execute_script("window.restore()")
            check(f"a setting ({'pointer' if key is None else 'key'}) while another page is asked for: not changed",
                  settled and during == 0 and window.file.read_text() == before, during)
            # Coming back: each is drawn again.
            browser.execute_script("location.hash = '#/free'")
            free_back = wait_for(browser, lambda b: b.find_elements(By.ID, "free-do"), 5)
            browser.execute_script("location.hash = '#/settings'")
            check("left, then back: Libérer and Réglages are drawn again", free_back and wait_for(browser, lambda b: b.find_elements(By.ID, "reminder"), 5))
    # A name that needs encoding, at its own address as its row writes it: kept all the same.
    accented = WORK / "pressed-accented"
    named_so = "Réunion d'été (1) été"
    session(accented / named_so, now - dt.timedelta(days=1), 0.1, {"local.wav": 1000})
    with Window(accented, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == named_so and b.find_elements(By.ID, "context-text"), 10)
        written_so = browser.execute_script("return document.querySelector('#groups .session').getAttribute('href')")
        context_opened(browser)
        browser.execute_script("window.__kept = document.getElementById('context-text'); window.__kept.focus(); location.hash = arguments[0]", written_so)
        same = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.at === location.hash"), 5)
        check("a name that needs encoding, at its own address: the page kept, its field and the focus with it",
              same and written_so != f"#/meeting/{named_so}" and browser.execute_script("return window.__kept.isConnected && document.activeElement === window.__kept"), (written_so, browser.execute_script("return location.hash")))
    # What is agreed to names its meeting, as its page and the list do.
    for language, says, sentence in (("fr_FR.UTF-8", "Le texte de « {} » va quitter votre ordinateur", not_shown), ("en_US.UTF-8", "The text of “{}” is about to leave your computer", "Couldn’t show this page. Try again.")):
        with Window(meetings, language, service) as browser:
            browser.set_window_size(1100, 800)
            for folder in (left, asked):
                at_page(browser, folder)
                named = browser.find_element(By.ID, "rename").text
                browser.execute_script(f"location.hash = '#/agree/{folder.name}'")
                wait_for(browser, lambda b: b.execute_script("return document.querySelector('#agree h1')?.textContent") == says.format(named), 10)
                title = browser.execute_script("return document.querySelector('#agree h1').textContent")
                check(f"the agreement names its meeting: {'its title' if folder == left else 'its date'} ({language})", title == says.format(named) and named != "", title)
            at_page(browser, left)
            browser.execute_script(late, 1, 0)
            browser.execute_script(f"location.hash = '#/meeting/{asked.name}'")
            check(f"a page not shown: said ({language})", wait_for(browser, lambda b: b.execute_script(said) == sentence, 5), browser.execute_script(said))
            browser.execute_script("window.restore()")
            # A folder the list does not hold: named by its folder, never by nothing.
            odd = meetings / "hors-liste"
            odd.mkdir(exist_ok=True)
            (odd / "session.json").write_text('{"contract":"another/v1"}')
            (odd / "transcript.jsonl").write_text((left / "transcript.jsonl").read_text())
            browser.execute_script("location.hash = '#/agree/hors-liste'")
            wait_for(browser, lambda b: b.execute_script("return document.querySelector('#agree h1')?.textContent") == says.format("hors-liste"), 10)
            title = browser.execute_script("return document.querySelector('#agree h1').textContent")
            check(f"a folder the list does not hold: named by its folder ({language})", title == says.format("hors-liste"), title)
