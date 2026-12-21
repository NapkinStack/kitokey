"""The window's e2e: focus (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import re
import shutil
import threading
import time
from selenium.common.exceptions import WebDriverException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import shot, shot_themed
from e2e.page import TOAST_WATCH, open_details, press, toast_said
from e2e.report import check
from e2e.standins import LLM_MARKER, WORK, own_engine
from e2e.window import REVEAL, Window, session, wait_for


def focus_kept(now: dt.datetime) -> None:
    """BS. D101: a choice changed on a meeting's page or in Settings, by the keyboard or the mouse, keeps the
    focus on that control once saved and the page drawn again, the page not scrolled; a control the change
    removes leaves the focus near what took its place, never on the page's start. Every control of both
    pages has an id of its own, so that it can be found again once drawn anew. A control waiting for its
    answer is never disabled, so never loses the focus (#886): « confidentielle » clicked twice while its
    save runs keeps the first click's state, and while it waits a click, Space or Enter changes nothing."""
    print("BS. a choice changed on a meeting's page or in Settings: the focus stays on it, the page where it was — keyboard and mouse (D101)")
    meetings = WORK / "focus-kept"
    folder = meetings / "2026-10-29_10-00"
    session(folder, now - dt.timedelta(days=1), 30, {"local.wav": 4000})
    (folder / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in [
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-small", "language": "fr", "context": None},
        *({"type": "segment", "speaker": "me", "track": "local", "start": 4.0 * i, "end": 4.0 * i + 3.0,
           "text": "Une phrase de la réunion, assez longue pour que la page défile sous la fenêtre."} for i in range(40)),
        {"type": "complete", "duration": 1800.0}]))
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-10-29T11:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
    # Where the focus is, and how far the page is scrolled: an element's id, or what it is when it has none.
    where = ("const a = document.activeElement;"
             " return [!a || a === document.body ? 'body' : a.id || ('no id: ' + a.tagName.toLowerCase() + '.' + a.className), Math.round(scrollY),"
             # What explains a scroll, when one is seen: how far the page can scroll, whether « Enregistré » is said.
             " Math.round(document.scrollingElement.scrollHeight - innerHeight), !!document.getElementById('toast')?.textContent.trim()]")
    # The controls a user reaches on the page shown, and those of them with no id.
    nameless = ("const page = document.getElementById(arguments[0]);"
                " return [...page.querySelectorAll('button, select, input, textarea, a[href], summary, [tabindex]:not([tabindex=\"-1\"])')]"
                ".filter(c => c.getClientRects().length && !c.id).map(c => c.tagName.toLowerCase() + '.' + c.className + ' « ' + (c.textContent || c.value || '').trim().slice(0, 30) + ' »')")

    def keys(browser, *pressed) -> None:
        ActionChains(browser).send_keys(*pressed).perform()

    # Who takes the focus, and when (D101's diagnostic, the coordinator's word, 2026-11-17): each focus
    # moved, click and change, with what is focused, whether the window has the system's focus and is
    # shown; each drawing; #model-fetch gone or back.
    trace = """
        if (!window.__trace) {
          window.__trace = [];
          const named = (e) => !e ? null : e === document.body ? 'body' : (e.id || e.tagName.toLowerCase()) + (e.type ? ':' + e.type : '');
          const note = (what, target) => window.__trace.push([Math.round(performance.now()), what, named(target), named(document.activeElement),
                                                              document.hasFocus(), document.visibilityState]);
          for (const type of ['focusin', 'focusout', 'click', 'change']) document.addEventListener(type, (e) => note(type, e.target), true);
          const drawn = window.refresh;
          window.refresh = async (...asked) => { note('refresh', null); try { return await drawn(...asked); } finally { note('drawn', null); } };
          // #886: `disabled` put on the control holding the focus, as the mutation lands — never, on any step.
          window.__disabledFocused = [];
          new MutationObserver((changes) => { for (const c of changes) if (c.target === document.activeElement && c.target.disabled)
            window.__disabledFocused.push(named(c.target)); }).observe(document.documentElement, { attributes: true, attributeFilter: ['disabled'], subtree: true });
          let there = !!document.getElementById('model-fetch');
          new MutationObserver(() => { const now = !!document.getElementById('model-fetch'); if (now !== there) { there = now; note(now ? 'fetch back' : 'fetch gone', null); } })
            .observe(document.body, { childList: true, subtree: true });
        }"""
    traced = lambda b: b.execute_script("return (window.__trace || []).slice(-30)")

    def kept(browser, what: str, target: str, act, saved, mouse: bool = False) -> None:
        """`target` in the middle of the window, focused (or, for the mouse, nothing focused); `act` changes it;
        once `saved` holds and the page is drawn again — the control a new node —, where the focus and the page are."""
        found = wait_for(browser, lambda b: b.find_elements(By.ID, target) and b.find_element(By.ID, target).is_displayed(), 5)
        if not found:
            check(f"{what}: #{target} shown, to be changed (D101)", False, browser.execute_script(where))
            return
        browser.execute_script("const t = document.getElementById(arguments[0]); t.scrollIntoView({block: 'center'});"
                               " if (arguments[1]) document.activeElement?.blur(); else t.focus(); window.__was = t;", target, mouse)
        time.sleep(0.4)
        browser.execute_script("window.__disabledFocused = []")
        before = browser.execute_script(where)
        act(browser)
        done = wait_for(None, lambda _: saved(), 5)
        # Drawn again: the control is a new node — or, never drawn again, the same one.
        wait_for(browser, lambda b: b.execute_script("return document.getElementById(arguments[0]) !== window.__was", target), 3)
        time.sleep(0.5)
        after = browser.execute_script(where)
        lost = browser.execute_script("return window.__disabledFocused || []")
        check(f"{what}: once saved and drawn again, the focus on #{target}, the page where it was, never disabled while focused (D101, #886)",
              done and after[0] == target and abs(after[1] - before[1]) <= 1 and lost == [],
              {"saved": done, "before": before, "after": after, "disabled while focused": lost, "trace": traced(browser)})

    # This computer's Whisper models, as BG and K write them: two, so that one can be chosen in Settings; Kitokey's own
    # engine's model beside them (D219).
    data = WORK / "data-focus-kept-engine"
    engine = own_engine(data)
    models = data / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    for name in ("ggml-large-v3-turbo-q8_0.bin", "ggml-small.bin"):
        if not (models / name).exists():
            (models / name).write_bytes(b"x" * 1000)

    # Settings' minutes by the person's own server, so that « Sur cet ordinateur » can be chosen and saved.
    base = "http://127.0.0.1:9"
    window = Window(meetings, "fr_FR.UTF-8", f'after = "nothing"\nreminder = false\nmodel = "{models / 'ggml-small.bin'}"\nminutes_provider = "{base}/v1"\nminutes_model = "qwen3:14b"\n')
    window.env.update(KITOKEY_MODEL_PUBLISHED="http://127.0.0.1:9/model.bin 300000 " + "0" * 64, **engine)
    with window as browser:
        browser.set_window_size(1100, 700)
        settings = lambda: window.file.read_text()
        # A meeting's page.
        browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meeting-language"), 10)
        open_details(browser)  # the language is in « Détails » (D121 4b)
        browser.execute_script(trace)
        missing = browser.execute_script(nameless, "meeting")
        check("a meeting's page: every control a user reaches has an id of its own (D101)", missing == [], missing)
        kept(browser, "a meeting's page, its language chosen by the arrows", "meeting-language",
             lambda b: keys(b, Keys.ARROW_DOWN), lambda: (folder / "language").is_file())
        kept(browser, "a meeting's page, said confidential by a click", "confidential-switch",
             lambda b: ActionChains(b).click(b.find_element(By.ID, "confidential-switch")).perform(), lambda: (folder / "confidential").exists(), mouse=True)
        # ines's probe (#886, T10): a box clicked twice while its save runs keeps the first click's state.
        # Two clicks in one script: the first's change handler marks it waiting before it awaits, so the
        # second meets the guard whatever the IPC's speed.
        twice = browser.execute_script("""const b = document.getElementById('confidential-switch');
          b.click(); const between = [b.getAttribute('aria-pressed') === 'true', b.getAttribute('aria-disabled')];
          b.click(); return [between, [b.getAttribute('aria-pressed') === 'true', b.getAttribute('aria-disabled')]];""")
        settled = wait_for(browser, lambda b: not (folder / "confidential").exists() and b.execute_script(
            "const b = document.getElementById('confidential-switch'); return !!b && b.getAttribute('aria-disabled') !== 'true'"), 10)
        time.sleep(1)
        after = browser.execute_script("const b = document.getElementById('confidential-switch'); return [b.getAttribute('aria-pressed') === 'true', b.getAttribute('aria-disabled')]")
        check("probe: « confidentielle » clicked twice in one go: the second held, the first's state saved and kept",
              twice == [[False, "true"], [False, "true"]] and settled and after == [False, None] and not (folder / "confidential").exists(),
              {"twice": twice, "settled": settled, "after": after, "file": (folder / "confidential").exists()})
        # The guard by itself, mouse and keyboard: waiting set by hand, a real click and a real Space.
        browser.execute_script("const b = document.getElementById('confidential-switch'); b.focus(); b.setAttribute('aria-disabled', 'true')")
        ActionChains(browser).click(browser.find_element(By.ID, "confidential-switch")).perform()
        keys(browser, Keys.SPACE)
        keys(browser, Keys.ENTER)
        time.sleep(1)
        held = browser.execute_script("const b = document.getElementById('confidential-switch'); return [b.getAttribute('aria-pressed') === 'true', document.activeElement && document.activeElement.id]")
        check("probe: waiting, a click, Space and Enter change nothing, the focus kept",
              held == [False, "confidential-switch"] and not (folder / "confidential").exists(), {"held": held, "file": (folder / "confidential").exists()})
        browser.execute_script("document.getElementById('confidential-switch').removeAttribute('aria-disabled')")
        if browser.execute_script("const p = document.getElementById('context-panel'); return !!p && p.hidden"):
            press(browser, "context-toggle")
        kept(browser, "a meeting's page, its context typed", "context-text",
             lambda b: keys(b, "Point budget"), lambda: (folder / "context.txt").is_file() and "Point budget" in (folder / "context.txt").read_text())
        # Settings.
        browser.execute_script("location.hash = '#/settings/listening'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "meetings-language"), 10)
        missing = browser.execute_script(nameless, "settings")
        check("Settings: every control a user reaches has an id of its own (D101)", missing == [], missing)
        kept(browser, "Settings, the meetings' language chosen by the arrows", "meetings-language",
             lambda b: keys(b, Keys.ARROW_DOWN), lambda: "meeting_language =" in settings())
        kept(browser, "Settings, the reminder turned by Space", "reminder",
             lambda b: keys(b, Keys.SPACE), lambda: "reminder = true" in settings())
        # The reminder turned by Space says nothing: its switch is what says it (#1472). Where the toast goes when it
        # does speak — a copy's « Diagnostic copié » said with the focus on the reminder —: over neither the reminder's
        # name nor its switch, the focus kept and seen, the page not moved, at full width and at 420×400 (D101, D120).
        clear = ("const t = document.getElementById('toast'); if (!t || !t.textContent.trim()) return null; const r = document.getElementById('reminder').closest('.saying');"
                 " const box = (e) => e && e.getBoundingClientRect(); const meet = (a, b) => !!a && !!b && a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;"
                 " const said = box(t); return {words: t.textContent.trim(), overName: meet(said, box(r?.querySelector('.name'))), overControl: meet(said, box(document.getElementById('reminder'))),"
                 " inside: said.left >= 0 && said.top >= 0 && said.right <= innerWidth && said.bottom <= innerHeight,"
                 # No control of the page hidden under it for its five seconds (#1329's audit): it goes up instead.
                 # A tab panel (focusable by WAI-ARIA APG's pattern, D123) holds the controls; it is none itself.
                 " under: [...document.querySelectorAll('button, a[href], input, select, textarea, summary, [tabindex]:not([tabindex=\"-1\"]):not([role=tabpanel])')]"
                 ".filter((c) => !t.contains(c) && c.getClientRects().length && getComputedStyle(c).visibility !== 'hidden' && meet(said, box(c))).map((c) => c.id || c.tagName.toLowerCase())}")
        for size in ((1100, 700), (420, 400)):
            browser.set_window_size(*size)
            wait_for(browser, lambda b: b.execute_script(clear) is None, 8)
            browser.execute_script("const t = document.getElementById('reminder'); t.scrollIntoView({block: 'center'}); t.focus();")
            time.sleep(0.4)
            before = browser.execute_script(where)
            browser.execute_script(TOAST_WATCH)
            was = settings()
            keys(browser, Keys.SPACE)
            written = wait_for(browser, lambda b: settings() != was, 5)
            time.sleep(1)
            after = browser.execute_script(where)
            shot(browser, f"i1472-setting-written-{size[0]}")
            check(f"{size[0]}×{size[1]}: the reminder turned by Space, written, says nothing — no toast —, the focus and the page where they were (#1472, D101)",
                  written and toast_said(browser) == [] and after[:2] == before[:2], {"said": toast_said(browser), "before": before, "after": after})
            browser.execute_script("say('Diagnostic copié')")
            shown = wait_for(browser, lambda b: b.execute_script(clear) is not None, 5)
            got = browser.execute_script(clear)
            # The toast in the other theme too, as #1329's audit asked to see it (D120).
            shot_themed(browser, f"d120-toast-{size[0]}-dark", "dark")
            after = browser.execute_script(where)
            check(f"{size[0]}×{size[1]}: a copy said by the toast, over neither the reminder's name nor its switch, the page not moved (D101, D120)",
                  shown and got is not None and {k: got[k] for k in ("words", "overName", "overControl", "inside")} == {"words": "Diagnostic copié", "overName": False, "overControl": False, "inside": True}
                  and after[:2] == before[:2], {"said": got, "before": before, "after": after})
            # D161 amends #1329's « it goes up instead »: the toast lies over the content (AdwToastOverlay); a control
            # that takes the focus under it, by Tab, is scrolled above it, 8 px clear (WCAG 2.4.11, C43).
            target = got["under"][0] if got and got["under"] else None
            if target:
                browser.execute_script(
                    "const t = document.getElementById('toast'), to = document.getElementById(arguments[0]);"
                    " const all = [...document.querySelectorAll('button, a[href], input, select, textarea, summary, [tabindex]:not([tabindex=\"-1\"])')]"
                    ".filter((c) => !t.contains(c) && c.getClientRects().length && !c.disabled && c.tabIndex >= 0 && !c.closest('[hidden], [inert]'));"
                    " all[all.indexOf(to) - 1]?.focus({preventScroll: true})", target)
                ActionChains(browser).send_keys(Keys.TAB).perform()
                time.sleep(0.3)
            clear_of = browser.execute_script(
                "const t = document.getElementById('toast'), a = document.activeElement; if (t.hidden) return null;"
                " const s = t.getBoundingClientRect(), r = a.getBoundingClientRect();"
                " return [a.id || a.tagName.toLowerCase(), Math.round(s.top - r.bottom), r.left < s.right && s.left < r.right]")
            check(f"{size[0]}×{size[1]}: a control reached by Tab under the toast is scrolled above it, 8 px clear (D161 criterion 1, amending #1329's audit; WCAG 2.4.11)",
                  shown and (target is not None or size[0] != 420) and (target is None or (clear_of is not None and clear_of[0] == target and clear_of[1] >= 7)),
                  {"under": got["under"] if got else None, "focus": clear_of})
        browser.set_window_size(1100, 700)
        # #906: a drawing already under way when the user moves the focus — its page read, then held —
        # gives it back, once it ends, to the control the user went to, never to the one left. `listed`,
        # the drawing's first ask, is held in the page until released: the race made certain.
        browser.execute_script(
            "if (!window.__held) { const t = window.__TAURI__, core = t.core, real = core.invoke.bind(core);"
            " const held = Object.assign(Object.create(Object.getPrototypeOf(core)), core, {invoke: (c, a, o) =>"
            " c === 'listed' && window.__hold ? window.__hold.then(() => real(c, a, o)) : real(c, a, o)});"
            " const top = Object.assign({}, t, {core: held}); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', {configurable: true, writable: true, value: top});"
            " window.__held = true; }"
            " const r = document.getElementById('reminder'); r.scrollIntoView({block: 'center'}); r.focus();")
        time.sleep(0.4)
        browser.execute_script("window.__hold = new Promise((r) => { window.__release = r; }); window.__drawnAgain = false;"
                               " refresh().then(() => { window.__drawnAgain = true; })")
        time.sleep(0.3)
        keys(browser, Keys.TAB)
        moved = browser.execute_script(where)
        browser.execute_script("window.__release(); window.__hold = null")
        ended = wait_for(browser, lambda b: b.execute_script("return window.__drawnAgain"), 5)
        time.sleep(0.5)
        after = browser.execute_script(where)
        check("Settings, a drawing under way as the focus moves by Tab: once drawn, the focus where the user moved it, not back on the one left (#906)",
              ended and moved[0] not in ("reminder", "body") and after[0] == moved[0],
              {"moved to": moved, "after": after, "trace": traced(browser)})
        # The same, the focus moved out of the page — to the sidebar's search, which no drawing of Settings
        # replaces, and which the page's focus listener does not follow: still, once drawn, it stays where the
        # user put it, never taken back to Settings (ines's P5 on #951, D101).
        browser.execute_script("const r = document.getElementById('reminder'); r.scrollIntoView({block: 'center'}); r.focus();")
        time.sleep(0.4)
        browser.execute_script("window.__hold = new Promise((r) => { window.__release = r; }); window.__drawnAgain = false;"
                               " refresh().then(() => { window.__drawnAgain = true; })")
        time.sleep(0.3)
        browser.execute_script("document.getElementById('find').focus()")
        moved = browser.execute_script("const a = document.activeElement; return a ? a.id : null")
        browser.execute_script("window.__release(); window.__hold = null")
        ended = wait_for(browser, lambda b: b.execute_script("return window.__drawnAgain"), 5)
        time.sleep(0.5)
        after = browser.execute_script(where)
        check("Settings, a drawing under way as the focus moves to the sidebar's search: once drawn, the focus still there, not taken back (#951, D101)",
              ended and moved == "find" and after[0] == "find", {"moved to": moved, "after": after, "trace": traced(browser)})
        kept(browser, "Settings, what is kept of the audio chosen by the arrows", "keep",
             lambda b: keys(b, Keys.ARROW_DOWN), lambda: "keep" in settings())
        if browser.execute_script("const p = document.getElementById('general-advanced-panel'); return !!p && p.hidden"):
            press(browser, "general-advanced")
        # The toast closed first, as a user would before clicking under it (D161: it lies over the content).
        browser.execute_script("document.querySelector('#toast .toast-close')?.click()")
        kept(browser, "Settings, the developer mode turned by a click", "developer",
             lambda b: ActionChains(b).click(b.find_element(By.ID, "developer")).perform(), lambda: "developer = true" in settings(), mouse=True)
        kept(browser, "Settings, the logs' level chosen by the arrows", "log-level",
             lambda b: keys(b, Keys.ARROW_DOWN), lambda: "log = " in settings())
        kept(browser, "Settings, Kitokey's language chosen by the arrows", "app-language",
             lambda b: keys(b, Keys.ARROW_DOWN), lambda: re.search(r"^language = ", settings(), re.M) is not None)
        # The model changed (the decider: « dans les réglages durant le changement de modèle »): the
        # transcription's, saved at once; the minutes' on this computer, saved by its « Enregistrer ».
        kept(browser, "Settings, the transcription's model chosen by the arrows", "model",
             lambda b: keys(b, Keys.ARROW_UP if b.execute_script("return document.getElementById('model').selectedIndex") > 0 else Keys.ARROW_DOWN),
             lambda: "ggml-large-v3-turbo-q8_0" in settings())
        if wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-here"), 5):
            press(browser, "minutes-here")
            wait_for(browser, lambda b: b.find_elements(By.ID, "minutes-save") and b.find_element(By.ID, "minutes-save").is_displayed(), 5)
            browser.execute_script("const t = document.getElementById('minutes-save'); t.scrollIntoView({block: 'center'}); t.focus();")
            time.sleep(0.4)
            # Where the user is as they press « Enregistrer ».
            before = browser.execute_script(where)
            keys(browser, Keys.ENTER)
            done = wait_for(None, lambda _: f'minutes_provider = "{LLM_MARKER}"' in settings(), 5)
            time.sleep(1)
            after = browser.execute_script(where)
            check("Settings, the minutes on this computer chosen and saved by Enter: the focus on its choice or its « Enregistrer », the page where it was (D101, D219)",
                  done and after[0] in ("minutes-here", "minutes-save")
                  # Saved here, « Tester » below it leaves (D143: Kitokey's own engine is checked at each start): the page
                  # shorter, its scroll held where it was, or pulled up by its new end alone.
                  and (abs(after[1] - before[1]) <= 1 or (after[1] == after[2] < before[1])), {"saved": done, "before": before, "after": after})
        else:
            check("Settings offer the minutes on this computer, to be chosen (D101, D219)", False, browser.execute_script(where))
        # Another page asked from Settings scrolled down: it opens at its start (D101). Settings are emptied as
        # they are left, before the drawing reads its place: this holds the behaviour, not the place's address
        # — the narrow list below holds that.
        browser.execute_script("window.scrollTo(0, document.scrollingElement.scrollHeight)")
        time.sleep(0.4)
        down = browser.execute_script("return Math.round(scrollY)")
        browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
        opened = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == folder.name
                          and b.find_elements(By.ID, "meeting-language"), 10)
        time.sleep(1)
        top = browser.execute_script("return Math.round(scrollY)")
        check("Settings scrolled down, then a meeting's page asked: it opens at its start (D101)",
              down > 0 and opened and top == 0, {"Settings' scroll": down, "opened": opened, "the page's scroll": top})
    # A control the change removes, on a Kitokey with no model, which offers to fetch it: served slowly, so
    # that the model is coming while the check reads — a refused host leaves the button there, disabled.
    class Slow(http.server.BaseHTTPRequestHandler):
        def do_GET(self):
            try:
                self.send_response(200)
                self.send_header("content-length", "300000")
                self.end_headers()
                for _ in range(100):
                    self.wfile.write(b"x" * 3000)
                    self.wfile.flush()
                    time.sleep(0.2)
            except OSError:
                pass

        def log_message(self, *_):
            pass

    slow = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Slow)
    threading.Thread(target=slow.serve_forever, daemon=True).start()
    bare = Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n')
    bare.env.update(XDG_DATA_HOME=str(WORK / "data-focus-kept"),
                    KITOKEY_MODEL_PUBLISHED=f"http://127.0.0.1:{slow.server_address[1]}/model.bin 300000 " + "0" * 64)
    with bare as browser:
        browser.set_window_size(1100, 700)
        browser.execute_script("location.hash = '#/settings/listening'")
        browser.execute_script(trace)
        # A control the change removes: « Télécharger le modèle » pressed by Enter goes while the model comes —
        # the focus near what took its place, in its card, never the page's start.
        # Pressed only once shown and focused, found again until it is: found while Settings were not yet shown, it
        # stayed under its folded « Avancé », and focus() on it did nothing (#1395's attest at 78758415). Not so: why.
        ready = ("const t = document.getElementById('model-fetch'); if (!t) return 'absent';"
                 " if (!t.getClientRects().length) return document.getElementById('settings').hidden ? 'Settings hidden'"
                 " : t.closest('.engine-advanced[hidden]') ? 'folded under « Avancé »' : 'not shown';"
                 " t.scrollIntoView({block: 'center'}); t.focus(); return document.activeElement === t ? 'focused' : 'not focused'")
        if not wait_for(browser, lambda b: b.find_elements(By.ID, "model-fetch") and b.execute_script(ready) == "focused", 5):
            check("Settings, « Télécharger le modèle » shown and focused, to be pressed (D101)", False,
                  {"why": browser.execute_script(ready), "where": browser.execute_script(where), "trace": traced(browser)})
        else:
            time.sleep(0.4)
            browser.execute_script("window.__disabledFocused = []")
            before = browser.execute_script(where)
            keys(browser, Keys.ENTER)
            # The button gone: its progress keeps its id, the focus found again on it (D165).
            gone = wait_for(browser, lambda b: not b.find_elements(By.CSS_SELECTOR, "button#model-fetch"), 3)
            time.sleep(0.5)
            after = browser.execute_script(where)
            inside = browser.execute_script("const a = document.activeElement; return !!a && a !== document.body && !!a.closest('#settings')")
            lost = browser.execute_script("return window.__disabledFocused || []")
            check("Settings, « Télécharger le modèle » gone once pressed: the focus in Settings, not the page's start; the page where it was; never disabled while focused (D101, #886)",
                  gone and inside and abs(after[1] - before[1]) <= 1 and lost == [],
                  {"before": before, "after": after, "disabled while focused": lost, "trace": traced(browser)})
    slow.shutdown()
    # The place a drawing gives back is its own page's, at its own address: a list scrolled down — narrow, the list
    # scrolls the page, and leaving it empties nothing — then a meeting asked: the meeting opens at its start, never
    # at the list's scroll (ines's P6 on #951, D101).
    listed = WORK / "focus-kept-list"
    for day in range(16):
        session(listed / f"2026-10-{day + 1:02d}_10-00", now - dt.timedelta(days=30 - day), 30, {"local.wav": 4000})
    # The meeting asked, as long as BS's: a page taller than the window, or a scroll carried over would not show.
    shutil.copy(folder / "transcript.jsonl", listed / "2026-10-01_10-00" / "transcript.jsonl")
    narrow = Window(listed, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n')
    with narrow as browser:
        browser.set_window_size(420, 500)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#list a.session")) >= 16, 10)
        time.sleep(0.5)
        browser.execute_script("window.scrollTo(0, document.scrollingElement.scrollHeight)")
        time.sleep(0.4)
        down = browser.execute_script("return [Math.round(scrollY), Math.round(document.scrollingElement.scrollHeight), innerHeight]")
        first = "2026-10-01_10-00"
        browser.execute_script(f"location.hash = '#/meeting/{first}'")
        opened = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == first
                          and b.find_elements(By.ID, "meeting-language"), 10)
        time.sleep(1)
        top = browser.execute_script("return [Math.round(scrollY), Math.round(document.scrollingElement.scrollHeight)]")
        check("narrow, the list scrolled down, then a meeting asked: it opens at its start, not at the list's scroll (#951, D101)",
              down[0] > 0 and opened and top[1] > down[2] + down[0] and top[0] == 0,
              {"the list's scroll, height, window": down, "opened": opened, "the page's scroll and height": top})


def focus_swept_fr(now: dt.datetime) -> None:
    """BY, in French: half of the sweep, a scenario of its own so the shards place each apart (#1413)."""
    focus_swept(now, "fr_FR.UTF-8")


def focus_swept_en(now: dt.datetime) -> None:
    """BY, in English: the other half (#1413)."""
    focus_swept(now, "en_US.UTF-8")


def focus_swept(now: dt.datetime, *languages: str) -> None:
    """BY. #944, D101 swept: in Settings, every enabled control a user can change — a list, a box, a radio
    group, a field —, changed by the keyboard and then by a click, in French and then in English, keeps the
    focus on it (a radio: on the one now checked) and the page where it was, once saved and every drawing
    after it over. The controls are read from the page as drawn, after each change — never a list written
    here —, the disclosures opened first. A field is changed by the keyboard alone: a click changes none."""
    print("BY. Settings swept: each control changed by the keyboard and by a click, in both languages, keeps the focus and the page where it was (#944, D101)")
    meetings = WORK / f"focus-swept-{languages[0][:2]}"
    session(meetings / "2026-10-29_10-00", now - dt.timedelta(days=1), 30, {"local.wav": 4000})
    # This computer's Whisper models, as BS writes them: two, so that the list offers a choice.
    models = WORK / "data" / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    for name in ("ggml-large-v3-turbo-q8_0.bin", "ggml-small.bin"):
        if not (models / name).exists():
            (models / name).write_bytes(b"x" * 1000)

    # Settings' minutes by the person's own server on this computer: nothing answers there.
    base = "http://127.0.0.1:9"
    # Where the focus is and how far the page is scrolled, as BS reads them; and how far it can be scrolled,
    # which says whether a move is the page cut shorter under the window.
    where = ("const a = document.activeElement;"
             " return [!a || a === document.body ? 'body' : a.id || ('no id: ' + a.tagName.toLowerCase() + '.' + a.className), Math.round(scrollY),"
             " Math.round(document.scrollingElement.scrollHeight - innerHeight)]")
    # Every control of Settings a user can change now: shown, enabled, with an id (BS holds that each has one).
    listing = ("return [...document.querySelectorAll('#settings select, #settings input')].filter((c) => c.id && c.getClientRects().length"
               " && !c.disabled && c.getAttribute('aria-disabled') !== 'true' && !c.readOnly"
               " && !['button', 'hidden', 'file', 'submit', 'reset', 'image'].includes(c.type))"
               ".map((c) => ({id: c.id, kind: c.tagName === 'SELECT' ? 'list' : c.type === 'checkbox' ? 'box' : c.type === 'radio' ? 'radio' : 'field',"
               " group: c.type === 'radio' ? (c.name || c.id) : null, options: c.tagName === 'SELECT' ? c.options.length : 0,"
               " index: c.tagName === 'SELECT' ? c.selectedIndex : -1}))")
    # A radio group's radios, shown: which is checked, which are not.
    radios = ("return [...document.querySelectorAll('#settings input[type=radio]')].filter((r) => (r.name || r.id) === arguments[0]"
              " && r.getClientRects().length && !r.disabled).map((r) => [r.id, r.checked])")
    # Any change to the page — a drawing by `refresh()` or by any other path — restarts the quiet; and each
    # move of the focus, for the FAIL's detail.
    watch = ("if (!window.__swept) { window.__swept = true; window.__quiet = performance.now();"
             " new MutationObserver(() => { window.__quiet = performance.now(); }).observe(document.body,"
             " {childList: true, subtree: true, attributes: true, characterData: true});"
             " window.__moves = []; window.__drawn = 0; const drawn = window.refresh;"
             " window.refresh = async (...asked) => { window.__drawn++; return drawn(...asked); };"
             " document.addEventListener('focusin', (e) => window.__moves.push(e.target.id || e.target.tagName.toLowerCase()), true);"
             " document.addEventListener('focusout', (e) => { if (!e.relatedTarget) window.__moves.push('left ' + (e.target.id || e.target.tagName.toLowerCase())); }, true); }")
    opened = ("let n = 0; for (const b of document.querySelectorAll('#settings button[aria-expanded=false]'))"
              " if (b.getClientRects().length && !b.disabled) { b.click(); n++; } return n")

    def settle(browser) -> bool:
        """Once the change has had time to be saved, every drawing it brings over: 5 s at least — the answers
        a real Kitokey waits for come later than a stand-in's (#944, lead 1) —, then the page still for 1.2 s."""
        time.sleep(5)
        return wait_for(browser, lambda b: b.execute_script("return performance.now() - window.__quiet") > 1200, 8)

    def click(browser, element_id: str, elsewhere: bool = False) -> None:
        """A click as WebKit gives it to a box or a radio: the value turned, its click, input and change sent,
        the focus given to none — the driver's own click focuses it, which hid the decider's #autostart (#944).
        Moved from nothing, or (`elsewhere`) from another control the focus stays on: Settings' first list."""
        browser.execute_script("const [id, elsewhere] = arguments; const c = document.getElementById(id);"
                               " if (elsewhere) [...document.querySelectorAll('#settings select:not([disabled])')].find((s) => s !== c"
                               " && s.getClientRects().length)?.focus({preventScroll: true}); else document.activeElement?.blur(); c.click()",
                               element_id, elsewhere)

    # A list chosen by the mouse opens GTK's own menu, a window of its own, which the driver never opens: the
    # list focused by the click, then left for the menu — the focus nowhere in the page, Kitokey's window
    # without the system's —, the value set, the window's focus given back; its change, before or after that
    # focus, both played (#944: the decider's gesture, the coordinator's reading of it).
    menu = ("const [s, at, changeFirst] = arguments; const changed = () => { s.dispatchEvent(new Event('input', {bubbles: true}));"
            " s.dispatchEvent(new Event('change', {bubbles: true})); };"
            " s.focus(); s.blur(); window.dispatchEvent(new FocusEvent('blur')); s.selectedIndex = at;"
            " if (changeFirst) { changed(); window.dispatchEvent(new FocusEvent('focus')); }"
            " else { window.dispatchEvent(new FocusEvent('focus')); setTimeout(changed, 500); }")

    def act(browser, control: dict, mouse: bool, change_first: bool = False, elsewhere: bool = False) -> str | None:
        """The control changed by a key or a click; the id the focus should be on after, None when it cannot change."""
        cid, kind = control["id"], control["kind"]
        if kind == "radio":
            group = browser.execute_script(radios, control["group"])
            if len(group) < 2:
                return None
            checked = next((rid for rid, on in group if on), group[0][0])
            if mouse:
                other = next(rid for rid, on in group if rid != checked)
                click(browser, other, elsewhere)
                return other
            browser.execute_script("document.getElementById(arguments[0]).focus()", checked)
            # The last radio checked: ↑ to the one before it, as a list's last option (↓ there moved nothing, d122b1 at f0d3f42).
            last = checked == group[-1][0]
            ActionChains(browser).send_keys(Keys.ARROW_UP if last else Keys.ARROW_DOWN).perform()
            return "radio"
        if kind == "list":
            if control["options"] < 2:
                return None
            other = control["index"] - 1 if control["index"] == control["options"] - 1 else control["index"] + 1
            if mouse:
                browser.execute_script(menu, browser.find_element(By.ID, cid), other, change_first)
            else:
                browser.execute_script("document.getElementById(arguments[0]).focus()", cid)
                ActionChains(browser).send_keys(Keys.ARROW_UP if other < control["index"] else Keys.ARROW_DOWN).perform()
            return cid
        if kind == "box":
            if mouse:
                click(browser, cid, elsewhere)
            else:
                browser.execute_script("document.getElementById(arguments[0]).focus()", cid)
                ActionChains(browser).send_keys(Keys.SPACE).perform()
            return cid
        # A field: a character typed, taken back once read.
        if mouse:
            return None
        browser.execute_script("document.getElementById(arguments[0]).focus()", cid)
        ActionChains(browser).send_keys("1").perform()
        return cid

    for language in languages:
        short = language[:2]
        window = Window(meetings, language, f'after = "nothing"\nreminder = false\nmodel = "{models / "ggml-small.bin"}"\n'
                        f'minutes_provider = "{base}/v1"\nminutes_model = "qwen3:14b"\ndeveloper = true\n')
        window.env.update(KITOKEY_MODEL_PUBLISHED="http://127.0.0.1:9/model.bin 300000 " + "0" * 64)
        with window as browser:
            browser.set_window_size(1100, 700)
            browser.execute_script("location.hash = '#/settings/general'")
            if not wait_for(browser, lambda b: b.execute_script(listing), 10):
                check(f"{short}: Settings drawn, its controls to be swept (#944)", False, browser.execute_script(where))
                continue
            browser.execute_script(watch)
            for _ in range(3):
                if browser.execute_script(opened) == 0:
                    break
                settle(browser)
            for how in ("the keyboard", "a click, the window's focus back before the change", "a click, the change before the window's focus",
                        "a click, another control keeping the focus"):
                mouse = how != "the keyboard"
                change_first = how.endswith("window's focus")
                # The decider's #autostart: the focus « remonte, mais pas tout en haut » — a click in WebKit moves
                # no focus, and the one left on a control above stays there (#944).
                elsewhere = how.endswith("keeping the focus")
                done: set[str] = set()
                swept = 0
                # Settings in tabs (D123): each tab chosen in turn, its folds opened, its controls swept.
                for tab in ("recording", "listening", "sharing", "storage", "general"):
                    browser.execute_script("document.getElementById(arguments[0])?.click()", f"settings-tab-{tab}")
                    time.sleep(0.4)
                    # Listening on this computer at each sweep's start, its model's list shown (D149: Auto's way
                    # shows none); the list swept before the way, met first from the page's end.
                    if tab == "listening":
                        browser.execute_script(SET_WAY, "transcription-here")
                        settle(browser)
                    for _ in range(3):
                        if browser.execute_script(opened) == 0:
                            break
                        settle(browser)
                    while swept < 60:
                        todo = [c for c in browser.execute_script(listing) if (c["group"] or c["id"]) not in done]
                        if not todo:
                            break
                        # From the page's end: the logs' level is met while the developer mode still shows it, the
                        # mode turned after it — off by the keyboard, on again by a click, which shows it anew.
                        control = todo[-1]
                        key = control["group"] or control["id"]
                        done.add(key)
                        if mouse and control["kind"] == "field" or change_first and control["kind"] != "list" \
                                or elsewhere and control["kind"] not in ("box", "radio"):
                            continue
                        browser.execute_script("document.getElementById(arguments[0]).scrollIntoView({block: 'center'}); window.__moves = []; window.__drawn = 0", control["id"])
                        time.sleep(0.4)
                        before = browser.execute_script(where)
                        # Where the control is in the window: what « the page where it was » means to whoever uses it. A
                        # change can redraw the page in another length — Kitokey's language, every sentence above in
                        # the other one —, and WebKit keeps the control where it was by scrolling: its place, not the
                        # page's scroll, is held (#974's probe: [334, 334] while the scroll moved by 10).
                        top = "const c = document.getElementById(arguments[0]); return c ? Math.round(c.getBoundingClientRect().top) : null"
                        top_before = browser.execute_script(top, control["id"])
                        # What the change is to leave, read from the page drawn again — what was saved: never a
                        # focus kept over a choice lost (the coordinator, #944).
                        if control["kind"] == "list" and control["options"] > 1:
                            at = control["index"] - 1 if control["index"] == control["options"] - 1 else control["index"] + 1
                            wanted = browser.execute_script("return document.getElementById(arguments[0]).options[arguments[1]].value", control["id"], at)
                        elif control["kind"] == "box":
                            wanted = not browser.execute_script("return document.getElementById(arguments[0]).checked", control["id"])
                        else:
                            wanted = None
                        try:
                            expected = act(browser, control, mouse, change_first, elsewhere)
                        except WebDriverException as why:
                            check(f"{short}, {how}: #{key} ({control['kind']}) changed (#944)", False, str(why).splitlines()[0])
                            continue
                        if expected is None:
                            continue
                        swept += 1
                        quiet = settle(browser)
                        after = browser.execute_script(where)
                        if expected == "radio":
                            expected = next((rid for rid, on in browser.execute_script(radios, key) if on), "a radio of " + key)
                        # The page cut shorter under the window by the change itself (the developer mode turned off, the
                        # logs' rows gone): the browser brings it to its new end — as far as it can still be, no further.
                        cut = before[1] > after[2] and abs(after[1] - after[2]) <= 1
                        top_after = browser.execute_script(top, control["id"])
                        placed = top_before is not None and top_after is not None and abs(top_after - top_before) <= 1
                        shown = browser.execute_script("const c = document.getElementById(arguments[0]);"
                                                       " return !c ? null : c.type === 'checkbox' ? c.checked : c.value", control["id"])
                        kept = wanted is None or shown == wanted
                        check(f"{short}, {how}: #{key} ({control['kind']}) changed and the choice kept, the focus on #{expected}, the page where it was (#944, D101)",
                              after[0] == expected and (placed or cut) and kept,
                              {"before": before, "after": after, "control's top before, after": [top_before, top_after], "still": quiet,
                               "focus moves": browser.execute_script("return window.__moves"),
                               "drawn": browser.execute_script("return window.__drawn"), "chosen": wanted, "shown": shown})
                        if control["kind"] == "field":
                            browser.execute_script("document.getElementById(arguments[0])?.focus()", control["id"])
                            ActionChains(browser).send_keys(Keys.BACK_SPACE).perform()
                            browser.execute_script("document.activeElement?.blur()")
                            settle(browser)
                check(f"{short}, {how}: Settings swept, Kitokey's language, the logs' level and the transcription's model among the controls changed (#944)",
                      {"app-language", "log-level", "model"} <= done, sorted(done))
            # The window's return, drawn anew or not, read on a mark a drawing would take away: what tells a
            # list's menu from a real coming back (ines's survivors Q1, Q3, Q4 on #951).
            marked = ("const m = document.getElementById(arguments[0]); if (m) m.dataset.probe = 'kept';"
                      " return !!m")
            kept_mark = lambda b, cid: b.execute_script("return document.getElementById(arguments[0])?.dataset.probe === 'kept'", cid)
            away = "window.dispatchEvent(new FocusEvent('blur'))"
            back = "window.dispatchEvent(new FocusEvent('focus'))"
            settle(browser)
            # Nothing being chosen, as a return to the window draws anew only then (D149): the sweeps leave the minutes'
            # way on a service not saved; Auto writes, and listening on this computer shows the model and the downloads.
            for way in ("minutes-auto", "transcription-here"):
                browser.execute_script(REVEAL, way)
                browser.execute_script(SET_WAY, way)
                settle(browser)
            # Q4: the menu open while the list keeps the page's focus — no s.blur(): its return draws nothing,
            # the list left as it is under the choice.
            browser.execute_script(REVEAL, "meetings-language")  # its tab chosen (D123)
            time.sleep(0.4)
            browser.execute_script(marked, "meetings-language")
            browser.execute_script("const s = document.getElementById('meetings-language'); s.focus(); " + away
                                   + "; s.selectedIndex = s.selectedIndex === s.options.length - 1 ? 0 : s.selectedIndex + 1; " + back)
            time.sleep(1.5)
            menu_kept = kept_mark(browser, "meetings-language")
            browser.execute_script("document.getElementById('meetings-language').dispatchEvent(new Event('change', {bubbles: true}))")
            settle(browser)
            check(f"{short}: a list's menu opened while the list keeps the page's focus — back from it, nothing drawn anew (#944, Q4)",
                  menu_kept, browser.execute_script(where))
            # Q1: a list left for another control, then the window left and come back to within a second: no menu,
            # a real return — drawn anew.
            time.sleep(1.2)
            # Another control of the list's own tab (D123), and no list, as « Rappel » was: a list's focus is a menu's
            # look (#944) — « Modèles à télécharger », in « Écoute et rédaction » beside it.
            browser.execute_script(marked, "offered-toggle")
            browser.execute_script("document.getElementById('meetings-language').focus(); document.getElementById('offered-toggle').focus(); "
                                   + away + "; " + back)
            time.sleep(1.5)
            check(f"{short}: a list left for another control, then the window left and come back to: drawn anew (#944, Q1)",
                  not kept_mark(browser, "offered-toggle"), browser.execute_script(where))
            settle(browser)
            # Q3: a menu, then later a real return without one: drawn anew — the menu read once, not for good.
            time.sleep(1.2)
            browser.execute_script("const s = document.getElementById('meetings-language'); s.focus(); s.blur(); " + away + "; " + back)
            time.sleep(1.5)
            # The return from a control that is no list, as Q1's: a list's focus is a menu's look (#944). #model was
            # folded under « Avancé » until D149, its focus() taken by nothing; the language's disclosure, a button.
            browser.execute_script(marked, "meetings-language-toggle")
            browser.execute_script("document.getElementById('meetings-language-toggle').focus(); " + away + "; " + back)
            time.sleep(1.5)
            check(f"{short}: after a list's menu, a real return to the window: drawn anew (#944, Q3)",
                  not kept_mark(browser, "meetings-language-toggle"), browser.execute_script(where))
            settle(browser)
            # P3 (ines, #951): a field left with the page's focus on nothing — « Garder … jours » typed, then Enter,
            # which leaves it by itself — is found again by its change alone: once saved and drawn anew, the focus
            # on it or, gone, on its list beside it; never the page's body (D101).
            browser.execute_script(REVEAL, "keep")  # its tab chosen (D123)
            time.sleep(0.4)
            browser.execute_script("const k = document.getElementById('keep'); k.scrollIntoView({block: 'center'});"
                                   " k.value = 'other'; k.dispatchEvent(new Event('change', {bubbles: true}))")
            if wait_for(browser, lambda b: b.execute_script("const o = document.getElementById('keep-other');"
                                                            " return !!o && !o.hidden && document.activeElement === o"), 5):
                browser.execute_script("document.getElementById('keep-other').value = ''")
                time.sleep(0.4)
                before = browser.execute_script(where)
                ActionChains(browser).send_keys("45", Keys.ENTER).perform()
                days = wait_for(None, lambda _: re.search(r"^keep_audio = 45$", window.file.read_text(), re.M) is not None, 5)
                settle(browser)
                after = browser.execute_script(where)
                check(f"{short}: « Garder … jours » typed and left by Enter: saved, the focus on it or its list, the page where it was (#944, P3)",
                      days and after[0] in ("keep-other", "keep") and abs(after[1] - before[1]) <= 1,
                      {"saved": days, "before": before, "after": after, "settings": [l for l in window.file.read_text().splitlines() if "keep" in l]})
            else:
                check(f"{short}: « Garder … jours » shown and focused once « Autre » is chosen (#944, P3)", False, browser.execute_script(where))


# What a person reads of « Écoute et rédaction » at rest (D149, from D123's oracle on #1397): the visible text of the
# tab shown — a list's chosen option alone, a field's value —, each element drawn and not under a closed fold
# (checkVisibility: WebKitGTK gives a closed <details>' content boxes).
# A way chosen as its radio's click does, if not chosen yet (D149): its segment or its card.
SET_WAY = "const r = document.getElementById(arguments[0]); if (r && !r.checked) r.click()"
