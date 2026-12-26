"""The window's e2e: palette (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, shot, shot_themed
from e2e.page import TOAST_WATCH, dialog_rounded, press, toast_said
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def palette_used(now: dt.datetime) -> None:
    """CZ. D128b, the command palette: Ctrl+K opens it, a modal dialog holding WAI-ARIA APG's combobox, its list of
    options grouped « Actions » and « Réunions ». A word typed keeps the actions that match — « Démarrer un
    enregistrement », the meeting's « Partager » and « Refaire » items, a section of Settings — and the meetings whose
    title holds it, accents and case aside; the arrows move the active option, Entrée acts, Échap closes and gives the
    focus back. Nothing matching is said. Not taken from a field; axe clean. D127's search joins it (criterion 2): a word
    said in a meeting lists that meeting under « Réunions », its passage beneath, and Entrée opens it at that line."""
    print("CZ. the command palette: Ctrl+K, an APG combobox, actions and meetings that match, the arrows, Entrée, Échap (D128b)")
    meetings = WORK / "palette"
    titled = {"2026-11-25_10-00": "Revue produit de la semaine", "2026-11-24_10-00": "Comité budget"}
    for at, (name, title) in enumerate(titled.items()):
        folder = meetings / name
        session(folder, now - dt.timedelta(days=2 + at), 10, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n'
            + ('{"type":"segment","speaker":"me","track":"local","start":4.5,"end":5.5,"text":"On renvoie le devis vendredi."}\n' if at == 0 else "")
            + '{"type":"complete","duration":6.0}\n')
        (folder / "minutes.md").write_text(
            f"---\ncontract: minutes/v2\nmade: 2026-11-25T10:30:00+01:00\nprovider: local\nmodel: m\ncontext: null\ntitle: {json.dumps(title)}\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    stand_in = ("window.__copied = []; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {"
                " writeText: (text) => (window.__copied.push(text), Promise.resolve()),"
                " write: async (items) => { for (const item of items) window.__copied.push(await (await item.getType('text/plain')).text()); }}})")
    # The palette as a screen reader and the eye meet it: its dialog, its combobox, the options in their groups.
    seen = ("const d = document.getElementById('palette'); if (!d || !d.open) return null;"
            " const c = d.querySelector('[role=combobox]'), l = c && document.getElementById(c.getAttribute('aria-controls'));"
            " const a = c && c.getAttribute('aria-activedescendant');"
            " return {modal: d.matches(':modal'), named: d.getAttribute('aria-label'), focused: document.activeElement === c, tag: c?.tagName,"
            " label: c?.getAttribute('aria-label'), expanded: c?.getAttribute('aria-expanded'), auto: c?.getAttribute('aria-autocomplete'),"
            " list: l?.getAttribute('role'), groups: l ? [...l.querySelectorAll('[role=group]')].map((g) => [document.getElementById(g.getAttribute('aria-labelledby'))?.textContent,"
            "   [...g.querySelectorAll('[role=option]')].map((o) => o.textContent.replace(/\\s+/g, ' ').trim())]) : [],"
            " active: a && document.getElementById(a)?.textContent.trim(), selected: l ? [...l.querySelectorAll('[role=option][aria-selected=true]')].map((o) => o.id) : [],"
            " activeId: a, said: d.querySelector('[role=status]')?.textContent ?? null}")

    def chord(browser, *keys: str) -> None:
        actions = ActionChains(browser)
        for key in keys[:-1]:
            actions.key_down(key)
        actions.send_keys(keys[-1])
        for key in reversed(keys[:-1]):
            actions.key_up(key)
        actions.perform()
        time.sleep(0.3)

    def typed(browser, text: str) -> dict:
        """The field emptied, then the word typed as a person types it."""
        browser.execute_script("const c = document.querySelector('#palette [role=combobox]'); c.value = ''; c.dispatchEvent(new Event('input', {bubbles: true}))")
        ActionChains(browser).send_keys(text).perform()
        time.sleep(0.3)
        return browser.execute_script(seen) or {}

    def opened(browser) -> dict:
        chord(browser, Keys.CONTROL, "k")
        wait_for(browser, lambda b: b.execute_script(seen) is not None, 3)
        return browser.execute_script(seen) or {}

    def options(got: dict, group: str) -> list:
        return next((found for name, found in got.get("groups", []) if name == group), [])

    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    with window as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 2, 10)
        rows = browser.execute_script("return [...document.querySelectorAll('#groups .session')].map((r) => r.getAttribute('href'))")
        # Said where a search is looked for: the sidebar's field says Ctrl+K in its tooltip (criterion 1), never as its own key.
        hint = browser.execute_script("const f = document.getElementById('find'); return [f.title, f.getAttribute('aria-keyshortcuts')]")
        check("the sidebar's « Chercher une réunion » says Ctrl+K and the palette in its tooltip, not as its own aria-keyshortcuts",
              hint == ["Rechercher une action ou une réunion (Ctrl+K)", None], hint)
        # From a field, Ctrl+K opens the palette all the same (D147, superseding D128b's criterion 1: a Ctrl key is the
        # window's, as VS Code's and Linear's); Échap closes it.
        browser.find_element(By.ID, "find").click()
        chord(browser, Keys.CONTROL, "k")
        from_field = wait_for(browser, lambda b: b.execute_script(seen) is not None, 3)
        chord(browser, Keys.ESCAPE)
        closed = wait_for(browser, lambda b: b.execute_script(seen) is None, 3)
        check("in a field, Ctrl+K opens the palette; Échap closes it (D147)", from_field and closed, [from_field, closed])
        # Opened from a real element, the meeting's row, so that Échap has a place to give the focus back to.
        browser.execute_script("const r = document.querySelector('#groups .session'); r.dataset.paletteFrom = 'yes'; r.focus()")
        got = opened(browser)
        check("Ctrl+K: the palette, a modal dialog named, its combobox focused (APG: aria-expanded, aria-autocomplete list, aria-controls a listbox)",
              got.get("modal") and got.get("named") == "Rechercher une action ou une réunion" and got.get("focused") and got.get("tag") == "INPUT"
              and got.get("label") == got.get("named") and got.get("expanded") == "true" and got.get("auto") == "list" and got.get("list") == "listbox", got)
        check("nothing typed: the actions and the meetings, each in its group",
              "Enregistrer" in options(got, "Actions") and options(got, "Réunions") == list(titled.values()), got.get("groups"))
        # A word: the meetings whose title holds it, accents and case aside; the first option active, and the only one selected.
        got = typed(browser, "REVUE")
        check("« REVUE »: the meeting « Revue produit de la semaine » alone, active and selected",
              options(got, "Réunions") == ["Revue produit de la semaine"] and got.get("active") == "Revue produit de la semaine"
              and got.get("selected") == [got.get("activeId")], got)
        got = typed(browser, "reglages")
        sections = options(got, "Actions")
        check("« reglages », accents aside: each tab of Settings, « Réglages » then its name",
              all(f"Réglages {name}" in sections for name in ("Enregistrement", "Moteurs", "Après un enregistrement", "Partage", "Confidentialité", "Général"))
              and not options(got, "Réunions"), got.get("groups"))
        # A path's chevron is hidden from a screen reader: the option is named with its parts apart, as a path is read.
        named = browser.execute_script(
            "return [...document.querySelectorAll('#palette [role=option]')].map((o) => o.getAttribute('aria-label'))")
        check("each tab's option named « Réglages, » then its name, not « Réglages Général » run together",
              all(f"Réglages, {name}" in named for name in ("Enregistrement", "Moteurs", "Après un enregistrement", "Partage", "Confidentialité", "Général")),
              named)
        # The arrows move the active option, the focus staying in the field (APG); Entrée acts on it.
        got = typed(browser, "e")
        first = got.get("activeId")
        chord(browser, Keys.ARROW_DOWN)
        down = browser.execute_script(seen) or {}
        chord(browser, Keys.ARROW_UP)
        up = browser.execute_script(seen) or {}
        check("↓ the next option active, ↑ back to the first; the focus kept in the field, one option selected",
              first and down.get("activeId") not in (None, first) and down.get("selected") == [down.get("activeId")] and down.get("focused")
              and up.get("activeId") == first, [first, down.get("activeId"), up.get("activeId"), down.get("focused")])
        # A meeting found by its name and by its text is listed once, by its name; one found by its text alone after it.
        typed(browser, "budget")
        both = wait_for(browser, lambda b: len(options(b.execute_script(seen) or {}, "Réunions")) >= 2, 5)
        time.sleep(0.3)
        got = browser.execute_script(seen) or {}
        check("« budget », the name of one meeting and in both summaries: « Comité budget » once, by its name, then « Revue… » by its summary",
              both and options(got, "Réunions") == ["Comité budget", "Revue produit de la semaine Le budget est validé."], got.get("groups"))
        # While the shell reads, nothing is said yet: « Rien ne correspond » only once it has answered (WCAG 4.1.3).
        # Each `searched` answered late, « d »'s the latest: only the last words' answer is drawn, never an older one.
        browser.execute_script(
            "const t = window.__TAURI__, core = t.core; window.__tauri = t; window.__late = 0;"
            " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
            "   asked === 'searched'"
            "   ? new Promise((done) => setTimeout(() => (window.__late++, done(core.invoke(asked, rest, options))), rest.typed === 'd' ? 1200 : 600))"
            "   : core.invoke(asked, rest, options) });"
            " const top = Object.assign({}, t, { core: late }); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });")
        got = typed(browser, "devis")
        check("« devis » typed, the shell not answered yet: nothing said, no « Rien ne correspond »",
              got.get("said") == "" and options(got, "Réunions") == [], [got.get("said"), got.get("groups")])
        late = wait_for(browser, lambda b: options(b.execute_script(seen) or {}, "Réunions") != [], 5)
        time.sleep(1.5)
        got = browser.execute_script(seen) or {}
        check("« d »'s answer coming after « devis »'s: « devis »'s alone is drawn, and stays",
              late and browser.execute_script("return window.__late") >= 2
              and options(got, "Réunions") == ["Revue produit de la semaine 00:04 On renvoie le devis vendredi."],
              [browser.execute_script("return window.__late"), got.get("groups"), got.get("said")])
        browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")
        # D127 c2: the shell answers in parts. A double of `searched` — for « devis » alone, the « d », « de »… typed key by
        # key going to the shell — answers « devis » with nothing found yet and not
        # complete, then — held until let go — with the meeting it found, complete: the palette asks again, says
        # nothing meanwhile (never « Rien ne correspond » before the end), and lists the meeting of the later part.
        said_in = str(meetings / "2026-11-25_10-00")
        browser.execute_script(
            "const t = window.__TAURI__, core = t.core; window.__tauri = t; window.__answers = arguments[0]; window.__go = false;"
            " window.__asked = 0;"
            " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) => {"
            "   if (asked !== 'searched' || rest?.typed !== 'devis') return core.invoke(asked, rest, options);"
            "   window.__asked++; const one = window.__answers.shift(); if (!one) return Promise.resolve(null);"
            "   const wait = (done) => (!one.hold || window.__go) ? done(one) : setTimeout(() => wait(done), 10);"
            "   return new Promise(wait); } });"
            " const top = Object.assign({}, t, { core: late }); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });",
            [{"typed": "devis", "titles": [], "minutes": [], "transcripts": [], "complete": False},
             {"hold": True, "typed": "devis", "titles": [], "minutes": [],
              "transcripts": [{"folder": said_in, "passage": "On renvoie le devis vendredi.", "start": 4.5}], "complete": True}])
        got = typed(browser, "devis")
        asked_again = wait_for(browser, lambda b: b.execute_script("return window.__asked") == 2, 5)
        got = browser.execute_script(seen) or {}
        check("the shell's first part complete false, nothing in it: the palette asks again, says nothing, no « Rien ne correspond »",
              asked_again and got.get("said") == "" and options(got, "Réunions") == [],
              [browser.execute_script("return window.__asked"), got.get("said"), got.get("groups")])
        browser.execute_script("window.__go = true")
        listed = wait_for(browser, lambda b: options(b.execute_script(seen) or {}, "Réunions") != [], 5)
        got = browser.execute_script(seen) or {}
        check("the later part, complete: the meeting it found listed under « Réunions », its passage beneath, nothing said",
              listed and options(got, "Réunions") == ["Revue produit de la semaine 00:04 On renvoie le devis vendredi."] and got.get("said") == ""
              and browser.execute_script("return window.__asked") == 2,
              [got.get("groups"), got.get("said"), browser.execute_script("return window.__asked")])
        browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")
        # D127's search (criterion 2): « devis », said in « Revue produit de la semaine » alone, in no title, lists that
        # meeting under « Réunions », its passage beneath, the word marked, once the shell has answered.
        typed(browser, "devis")
        found = wait_for(browser, lambda b: options(b.execute_script(seen) or {}, "Réunions") != [], 5)
        got = browser.execute_script(seen) or {}
        marks = browser.execute_script("return [...document.querySelectorAll('#palette [role=option] mark')].map((m) => m.textContent)")
        check("« devis », said in a meeting: that meeting under « Réunions », its passage and time beneath, the word marked, the list expanded, nothing said",
              found and options(got, "Réunions") == ["Revue produit de la semaine 00:04 On renvoie le devis vendredi."] and marks == ["devis"]
              and got.get("said") == "" and got.get("expanded") == "true",
              [got.get("groups"), marks, got.get("said"), got.get("expanded")])
        violations = axe_violations(browser)
        check("the palette, a meeting found by what was said: no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
        for theme in ("light", "dark"):
            shot_themed(browser, f"cz-palette-said-fr-{theme}", theme)
        chord(browser, Keys.ENTER)
        at_line = ("const l = document.querySelector('#meeting .lines li[data-start=\"4.5\"]');"
                   " return [location.hash, !!l && (l === document.activeElement || l.contains(document.activeElement)"
                   " || l.closest('[role=tabpanel]') === document.activeElement), document.getElementById('meeting-tabs-tab-transcript')?.getAttribute('aria-selected') ?? null]")
        reached = wait_for(browser, lambda b: b.execute_script(at_line) == [rows[0], True, "true"], 10)
        check("Entrée on it: the palette closed, the meeting opened on « Transcription », the focus at that line",
              reached and browser.execute_script(seen) is None, [browser.execute_script(at_line), browser.execute_script(seen)])
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').hidden"), 5)
        browser.execute_script("const r = document.querySelector('#groups .session'); r.focus()")
        opened(browser)
        got = typed(browser, "comité")
        chord(browser, Keys.ENTER)
        went = wait_for(browser, lambda b: b.execute_script("return location.hash") == rows[1], 5)
        check("Entrée on « Comité budget »: the palette closed, that meeting opened",
              went and browser.execute_script(seen) is None, [browser.execute_script("return location.hash"), browser.execute_script(seen)])
        # On a meeting: its own actions, as its menus hold them; Entrée does what the item does.
        wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes"), 10)
        browser.execute_script(stand_in)
        browser.execute_script("document.activeElement?.blur()")
        opened(browser)
        got = typed(browser, "partager")
        # No channel set up here: « Partager »'s send is « Ajouter un canal » (D121, #1333), as its menu holds it.
        check("on a meeting with no channel, « partager »: « Partager » and its items listed (« Ajouter un canal », no « Envoyer… »)",
              any("Ajouter un canal" in o for o in options(got, "Actions")) and not any("Envoyer…" in o for o in options(got, "Actions")), got.get("groups"))
        got = typed(browser, "refaire")
        check("« refaire »: each card's « Refaire… » listed, the summary's and the transcript's (D160)",
              any("Refaire" in o and "Compte rendu" in o for o in options(got, "Actions"))
              and any("Refaire" in o and "Transcription" in o for o in options(got, "Actions")), got.get("groups"))
        got = typed(browser, "copier le compte")
        chord(browser, Keys.ENTER)
        copied = wait_for(browser, lambda b: b.execute_script("return window.__copied.length") == 1, 3)
        check("Entrée on « Copier le compte rendu »: the summary copied, as its item copies it",
              copied and "Le budget est validé." in browser.execute_script("return window.__copied[0]"), browser.execute_script("return window.__copied"))
        # Nothing matches: said, the list closed (aria-expanded false), never an empty box with nothing said.
        browser.execute_script("document.activeElement?.blur()")
        opened(browser)
        got = typed(browser, "zzzz")
        check("« zzzz »: « Rien ne correspond à « zzzz » » said, no option, aria-expanded false",
              got.get("said") == "Rien ne correspond à «\u00a0zzzz\u00a0»" and not any(found for _, found in got.get("groups", [])) and got.get("expanded") == "false", got)
        # Entrée with nothing to act on does nothing; Échap closes.
        chord(browser, Keys.ENTER)
        check("Entrée with no option: the palette stays, nothing done", browser.execute_script(seen) is not None and browser.execute_script("return location.hash") == rows[1])
        got = typed(browser, "revue")
        violations = axe_violations(browser)
        check("the palette, an option active: no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
        for theme in ("light", "dark"):
            shot_themed(browser, f"cz-palette-fr-{theme}", theme)
        chord(browser, Keys.ESCAPE)
        check("Échap closes the palette", wait_for(browser, lambda b: b.execute_script(seen) is None, 3), browser.execute_script(seen))
        # Échap gives the focus back where Ctrl+K was pressed (APG modal dialog).
        browser.execute_script("location.hash = '#/'")
        browser.set_window_size(800, 800)
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').hidden"), 5)
        browser.execute_script("const r = document.querySelector('#groups .session'); r.dataset.paletteFrom = 'yes'; r.focus()")
        opened(browser)
        chord(browser, Keys.ESCAPE)
        wait_for(browser, lambda b: b.execute_script(seen) is None, 3)
        back = browser.execute_script("return document.activeElement?.dataset.paletteFrom ?? null")
        check("opened from a meeting's row: Échap gives the focus back to that row", back == "yes", back)
        # A tab of Settings: its address (#1354), the focus on that tab, selected (APG's Tabs).
        opened(browser)
        typed(browser, "réglages général")
        chord(browser, Keys.ENTER)
        # Read frame by frame in the page: the moment the tab has the focus, the focus is put elsewhere by hand, well inside
        # the second the palette watches Settings' redraw for, and must be left there (never taken from elsewhere).
        reached = browser.execute_async_script(
            "const done = arguments[arguments.length - 1], began = performance.now();"
            " const look = () => { const t = document.activeElement;"
            "  if (location.hash === '#/settings/general' && t?.getAttribute('role') === 'tab' && t.getAttribute('aria-selected') === 'true'"
            "      && t.textContent === 'Général') {"
            "   const other = document.querySelector('#settings [role=tab][data-key=sharing]'); other.dataset.focusMoved = 'yes'; other.focus();"
            "   return done({hash: location.hash, tab: t.textContent}); }"
            "  if (performance.now() - began > 5000) return done({hash: location.hash, focus: t?.outerHTML.slice(0, 80) ?? null});"
            "  requestAnimationFrame(look); }; requestAnimationFrame(look);")
        check("Entrée on « Réglages, Général »: #/settings/general, the focus on its tab « Général », selected",
              reached == {"hash": "#/settings/general", "tab": "Général"}, reached)
        time.sleep(1.5)
        left = browser.execute_script("const t = document.activeElement; return [t?.dataset.focusMoved ?? null, t?.textContent ?? null]")
        check("the focus put on another tab within the second after: left there, not taken back to « Général »",
              left[0] == "yes", left)
        browser.set_window_size(1100, 800)


def dates_mentioned(now: dt.datetime) -> None:
    """CM. « Dates mentionnées » (D115): each action's by when read against the meeting's day; ticked, to Google Calendar."""
    print("CM. « Dates mentionnées »: the dates an action names, in full, its passage beside it, nothing ticked; the day changed, read again; "
          "nothing leaves before a tick and a destination; none offered without a date; a confidential meeting's link only once confirmed again (D115, PDR-0007 §4)")
    meetings = WORK / "dating"
    # Tuesday 24 November 2026, started at 23:30 local time: its day is the 24th, whatever UTC says.
    folder = meetings / "2026-11-24_23-30"
    session(folder, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    (folder / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":3.0,"text":"Bonjour."}\n'
        '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"Inès, tu envoies le devis jeudi ?"}\n'
        '{"type":"segment","speaker":"others","track":"remote","start":7.0,"end":9.0,"text":"Oui, jeudi."}\n'
        '{"type":"segment","speaker":"me","track":"local","start":10.0,"end":13.0,"text":"Marc rappelle Jiří le 12 décembre."}\n'
        '{"type":"complete","duration":20.0}\n')
    written_first = (
        "---\ncontract: minutes/v3\nmade: 2026-11-24T23:55:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis part.\n\n## 2.\n\n- Envoyer le devis — Inès — jeudi [00:04]\n- Réserver la salle — non précisé — fin du mois\n"
        "- Rappeler Jiří — Marc — 12 décembre [00:10]\n\n## 3.\n\n- Rien\n")
    # The same meeting's summary made again a week later (#1860): another action takes the first one's row.
    made_again = (
        "---\ncontract: minutes/v3\nmade: 2026-12-01T09:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis part.\n\n## 2.\n\n- Relire le contrat — Marc — mardi prochain\n- Envoyer le devis — Inès — jeudi [00:04]\n\n## 3.\n\n- Rien\n")
    said_in = (folder / "transcript.jsonl").read_text()
    (folder / "minutes.md").write_text(written_first)
    none = meetings / "2026-11-23_10-00"
    session(none, now - dt.timedelta(days=2), 10, {"local.wav": 1000})
    (none / "transcript.jsonl").write_text((folder / "transcript.jsonl").read_text())
    (none / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-11-23T11:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nRien.\n\n## 2.\n\n- Réserver la salle — Paul — bientôt\n\n## 3.\n\n- Rien\n")
    browsed = WORK / "browsed.txt"
    browsed.unlink(missing_ok=True)
    panel = ("const d = document.getElementById('dates'); if (!d || !d.open) return null;"
             " return {day: document.getElementById('dates-day').value, text: d.textContent,"
             " items: [...d.querySelectorAll('.dates-item')].map(i => [i.querySelector('.dates-when').textContent.replace(/, $/, ''),"
             " [i.querySelector('.dates-text > b'), i.querySelector('.person > span')].filter(Boolean).map(e => e.textContent).join(' — '),"
             " i.querySelector('.dates-passage')?.textContent ?? null, i.querySelector('input').checked]),"
             " google: [document.getElementById('dates-google').hidden, document.getElementById('dates-google').disabled]}")
    offered = "const b = document.getElementById('dates-open'); return b ? !b.hidden : false"
    for language, opens, thursday, december, later in (
        ("fr_FR.UTF-8", "Dates mentionnées", "jeudi 26 novembre 2026", "samedi 12 décembre 2026", "jeudi 3 décembre 2026"),
        ("en_US.UTF-8", "Dates mentioned", "Thursday, November 26, 2026", "Saturday, December 12, 2026", "Thursday, December 3, 2026"),
    ):
        browsed.unlink(missing_ok=True)
        (folder / "confidential").unlink(missing_ok=True)
        (folder / "minutes.md").write_text(written_first)
        with Window(meetings, language, "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            shown = wait_for(browser, lambda b: b.execute_script(offered), 10)
            # In the meeting's bar of actions (D121, after #1213 and #1239): « Agenda », a calendar and its count « 2 », before
            # « Plus » (D160); its name begins with its words and says the count (WCAG 2.5.3), its tooltip the count.
            form = browser.execute_script(
                "const b = document.getElementById('dates-open'), bar = b?.closest('#meeting-actions'), redo = document.getElementById('more-open');"
                " return b ? {bar: !!bar, before: !!redo && !!(b.compareDocumentPosition(redo) & Node.DOCUMENT_POSITION_FOLLOWING),"
                " words: b.querySelector('.words')?.textContent ?? '', count: b.querySelector('.count')?.textContent ?? '',"
                " name: b.getAttribute('aria-label'), tip: b.title, calendar: !!b.querySelector('svg rect') && b.querySelectorAll('svg path').length === 3} : null")
            counted = {"Dates mentionnées": "2 dates mentionnées", "Dates mentioned": "2 dates mentioned"}[opens]
            label = {"Dates mentionnées": "Agenda", "Dates mentioned": "Calendar"}[opens]
            named = f"{label} 2, {opens.lower()}"
            check(f"{language}: in the bar of actions, « {label} 2 », a calendar and its count, before « Plus », named « {named} », its tooltip « {counted} » (D121, #1239, WCAG 2.5.3)",
                  shown and form == {"bar": True, "before": True, "words": label, "count": "2", "name": named, "tip": counted, "calendar": True}, form)
            if language.startswith("fr"):
                browser.execute_script("document.querySelector('#meeting .card.minutes').scrollIntoView({block: 'start'})")
                shot(browser, "cm-dates-offered-light")
            # Opened with nothing focused, as a mouse click leaves it in WebKit: the focus back on « Agenda »
            # once the .ics is saved is then the window's own, not the dialog's restoring what it found (#1487).
            browser.execute_script("document.activeElement?.blur(); document.getElementById('dates-open').click()")
            wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("items"), 5)
            got = browser.execute_script(panel)
            check(f"{language}: each date in full, the action's words, its passage; the month's end not offered; nothing ticked; "
                  "the meeting's day shown, the 24th though it started at 23:30; no « échéance »",
                  got["day"] == "2026-11-24" and got["items"] == [[thursday, "Envoyer le devis — Inès", "Inès, tu envoies le devis jeudi ?\nOui, jeudi.", False],
                                                                  [december, "Rappeler Jiří — Marc", "Marc rappelle Jiří le 12 décembre.", False]]
                  and "échéance" not in got["text"].lower() and got["google"] == [False, True], got)
            browser.execute_script("const d = document.getElementById('dates-day'); d.value = '2026-11-27'; d.dispatchEvent(new Event('change'))")
            moved = wait_for(browser, lambda b: ((b.execute_script(panel) or {}).get("items") or [[None]])[0][0] == later, 5)
            check(f"{language}: the day changed to Friday the 27th, read again: « jeudi » the next Thursday", moved, browser.execute_script(panel))
            check(f"{language}: nothing handed to the browser before a tick and a destination", not browsed.exists(), browsed.exists())
            browser.execute_script("document.querySelector('#dates .dates-item input').click()")
            dialog_rounded(browser, "dates", ["dates-close", "dates-day", "dates-all", "dates-box-0", "SUMMARY 1", "dates-box-1", "SUMMARY 2", "dates-ics", "dates-google"], f"{language}: « {opens} », a date ticked")
            press(browser, "dates-google")
            handed = wait_for(browser, lambda b: browsed.exists() and browsed.read_text().strip() != "", 5)
            address = browsed.read_text().strip() if browsed.exists() else ""
            check(f"{language}: the ticked date alone handed to the browser: Google Calendar's screen, all day from the 3rd to the 4th",
                  handed and address.count("\n") == 0 and address.startswith("https://calendar.google.com/calendar/render?action=TEMPLATE&text=Envoyer%20le%20devis%20%E2%80%94%20In%C3%A8s&dates=20261203/20261204&details="), address)
            # The same date saved as an .ics (D117's writer), ticked again — opened, its tick is off (D264) —: the dialog stood in, the
            # program given the ticked date alone.
            wait_for(browser, lambda b: b.execute_script("return document.querySelector('#dates .dates-item input')?.checked === false"), 5)
            browser.execute_script("document.querySelector('#dates .dates-item input').click()")
            ics = WORK / f"dates-{language[:2]}.ics"
            ics.unlink(missing_ok=True)
            for kept in ("export-args", "export-input"):
                (WORK / kept).unlink(missing_ok=True)
            browser.execute_script(
                "const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
                " asked === 'dates_file_chosen' ? Promise.resolve(arguments[0]) : real.invoke(asked, ...rest)}", str(ics))
            # Refused first: the dialog stays open, the refusal said in it, nothing said by the toast (#1487).
            browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
                                   " asked === 'dates_ics' ? Promise.reject('REFUS') : real.invoke(asked, ...rest)}; window.restoreIcs = () => { window.__TAURI__.core = real; };")
            browser.execute_script(TOAST_WATCH)
            press(browser, "dates-ics")
            refused = wait_for(browser, lambda b: b.execute_script("const e = document.getElementById('dates-said'); return !!e && !e.hidden && e.textContent.includes('REFUS')"), 5)
            time.sleep(0.5)
            kept = browser.execute_script("return [!!document.querySelector('#dates[open]'), document.getElementById('dates-said')?.textContent ?? null]")
            check(f"{language}: the .ics refused: the dialog stays open, the refusal said in it, nothing said by the toast (#1487)",
                  refused and kept[0] and toast_said(browser) == [], [kept, toast_said(browser)])
            browser.execute_script("window.restoreIcs()")
            # Slow, then refused: said while it is made, the focus kept on its button, a date ticked meanwhile asks for no second
            # file; refused with none ticked, nothing left to save (#1884).
            browser.execute_script("const real = window.__TAURI__.core; window.icsAsked = 0; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
                                   " asked === 'dates_ics' ? (window.icsAsked += 1, new Promise((_, no) => (window.icsRefuse = () => no('REFUS')))) : real.invoke(asked, ...rest)};"
                                   " window.restoreIcs = () => { window.__TAURI__.core = real; };")
            browser.execute_script("document.getElementById('dates-ics').focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            making = {"fr": "Export en cours…", "en": "Exporting…"}[language[:2]]
            state = ("const b = document.getElementById('dates-ics'); return [document.getElementById('dates-making').textContent, document.activeElement?.id ?? null,"
                     " b.disabled || b.getAttribute('aria-disabled') === 'true', window.icsAsked]")
            wait_for(browser, lambda b: b.execute_script(state)[3] == 1, 5)
            during = browser.execute_script(state)
            tick = "document.querySelector('#dates .dates-item input:checked')?.click()"
            browser.execute_script("window.icsTicked = document.querySelector('#dates .dates-item input:checked')")
            browser.execute_script(tick)
            press(browser, "dates-ics")
            time.sleep(0.3)
            twice = browser.execute_script(state)
            browser.execute_script("document.getElementById('dates-ics').focus(); window.icsRefuse()")
            wait_for(browser, lambda b: b.execute_script(state)[0] == "", 5)
            unticked = browser.execute_script("return [document.querySelectorAll('#dates .dates-item input:checked').length, document.getElementById('dates-ics').disabled]")
            browser.execute_script("window.restoreIcs(); window.icsTicked.click()")
            check(f"{language}: a slow .ics: « {making} » said, the focus on its button, one file asked for; refused with no date ticked, its button off (#1884)",
                  during == [making, "dates-ics", True, 1] and twice[2:] == [True, 1] and unticked[0] == 0 and unticked[1] is True, [during, twice, unticked])
            browser.execute_script(TOAST_WATCH)
            press(browser, "dates-ics")
            done = {"fr": f"Enregistré dans {ics.name}.", "en": f"Saved in {ics.name}."}[language[:2]]
            written = wait_for(browser, lambda b: ics.is_file() and toast_said(b)[:1] == [[done, None]], 10)
            # Seen, not only shown: the toast on top at its own centre — never under a modal dialog's backdrop, inert.
            seen = browser.execute_script("const t = document.getElementById('toast'); const r = t.getBoundingClientRect();"
                                          " return !!document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)?.closest('#toast') && !t.closest('[inert]') && !document.querySelector('dialog[open]:modal')")
            # Its work done, the dialog closed, the toast in the region announced, the focus back on what opened it.
            after = browser.execute_script("return [!!document.getElementById('dates'), document.getElementById('toast').getAttribute('role'), document.activeElement?.id ?? null]")
            seen = seen and after == [False, "status", "dates-open"]
            in_place = browser.execute_script("const e = document.getElementById('dates-saved'); return e ? e.textContent : ''")
            if language.startswith("fr"):
                shot(browser, "i1487-dates-saved-light")
            given = json.loads((WORK / "export-input").read_text()) if (WORK / "export-input").is_file() else {}
            args = (WORK / "export-args").read_text().split() if (WORK / "export-args").is_file() else []
            check(f"{language}: saved as an .ics: kitokey-export asked for ics, the ticked date alone on its input, its id the action's row and its summary's making; the dialog closed, « {done} » said by the toast and seen, nothing in place, the focus back on « Agenda » (#1487)",
                  written and args[1:5] == ["--format", "ics", "--lang", language[:2]]
                  and given.get("dates") == [{"id": "a1-1795560900000", "date": "2026-12-03", "what": "Envoyer le devis", "who": "Inès",
                                              "passage": "Inès, tu envoies le devis jeudi ?\nOui, jeudi."}]
                  and in_place == "" and seen,
                  [written, seen, after, args, given.get("dates"), toast_said(browser), in_place])
            if browser.find_elements(By.ID, "dates-close"):
                press(browser, "dates-close")
            wait_for(browser, lambda b: b.execute_script("return !document.getElementById('dates')"), 5)
            # Saved again, the same summary's event is the same one, which a calendar updates; its summary made again a week
            # later, its transcript too and its audio gone, another action's event is never that one, and each date is
            # still read against the recording's day (#1860).
            def saved_whole(first: str) -> tuple[dict, list]:
                """The meeting's page opened again, an action of the summary meant on its panel, every date ticked and saved: the panel read, the dates the program was given."""
                browser.execute_script("location.hash = '#/'")
                wait_for(browser, lambda b: not b.find_elements(By.ID, "dates-open"), 5)
                browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
                wait_for(browser, lambda b: b.execute_script(offered), 10)
                press(browser, "dates-open")
                wait_for(browser, lambda b: any(item[1].startswith(first) for item in (b.execute_script(panel) or {}).get("items") or []), 5)
                read = browser.execute_script(panel) or {}
                (WORK / "export-input").unlink(missing_ok=True)
                browser.execute_script("for (const box of document.querySelectorAll('#dates .dates-item input')) box.click()")
                press(browser, "dates-ics")
                wait_for(browser, lambda b: b.execute_script("return !document.getElementById('dates')"), 10)
                return read, json.loads((WORK / "export-input").read_text())["dates"] if (WORK / "export-input").is_file() else []
            _, same = saved_whole("Envoyer le devis")
            (folder / "minutes.md").write_text(made_again)
            (folder / "transcript.jsonl").write_text(said_in)
            audio = (folder / "local.wav").read_bytes()
            (folder / "local.wav").unlink()
            read, again = saved_whole("Relire le contrat")
            (folder / "local.wav").write_bytes(audio)
            check(f"{language}: the same summary saved twice, the same events; made again a week later, no event takes another action's identity (#1860)",
                  given.get("dates") and [d["id"] for d in same[:1]] == [given["dates"][0]["id"]] and [d["what"] for d in same] == ["Envoyer le devis", "Rappeler Jiří"]
                  and [d["what"] for d in again] == ["Envoyer le devis", "Relire le contrat"]
                  and not {d["id"] for d in same} & {d["id"] for d in again}, [given.get("dates"), same, again])
            check(f"{language}: the summary and the transcript made again a week later, the audio gone: the dates still read against the recording's day, "
                  "« mardi prochain » said on a Tuesday the next one (#1860)",
                  read.get("day") == "2026-11-24" and [d["date"] for d in again] == ["2026-11-26", "2026-12-01"], [read, again])
            # A meeting whose actions name no date: nothing offered.
            browser.execute_script(f"location.hash = '#/meeting/{none.name}'")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .minutes table.actions"), 10)
            time.sleep(0.5)
            check(f"{language}: no date named, « {opens} » not offered", not browser.execute_script(offered), browser.execute_script(offered))
            # Confidential (PDR-0007 §4, amended 2026-11-24): the link offered, asked again in one plain sentence
            # saying what leaves; nothing opens before the confirmation — nor by a call the page did not confirm.
            asked = {"fr": "Cette réunion est confidentielle\u00a0: ses échéances, avec la phrase où chacune a été dite, la personne concernée et le titre de la réunion, vont quitter cet ordinateur pour Google Agenda.",
                     "en": "This meeting is confidential: its dates, each with the words it was said in, the person it concerns and the meeting’s title, will leave this computer for Google Calendar."}[language[:2]]
            (folder / "confidential").write_bytes(b"")
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            wait_for(browser, lambda b: b.execute_script(offered), 10)
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('confidential-switch')?.getAttribute('aria-pressed') === 'true'"), 5)
            press(browser, "dates-open")
            wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("items"), 5)
            check(f"{language}: a confidential meeting is offered the link, and the .ics",
                  browser.execute_script(panel)["google"][0] is False and browser.execute_script("return document.getElementById('dates-ics').hidden") is False,
                  browser.execute_script(panel))
            lines = lambda: browsed.read_text().count("\n") if browsed.exists() else 0
            before = lines()
            browser.execute_script("document.querySelector('#dates .dates-item input').click()")
            press(browser, "dates-google")
            ask = ("const a = document.getElementById('dates-confidential'), y = document.getElementById('dates-confirm'), n = document.getElementById('dates-cancel');"
                   " return a && [a.textContent, y && y.textContent, n && n.textContent, document.activeElement.id, (y && y.getAttribute('aria-describedby')) || '']")
            shown = wait_for(browser, lambda b: b.execute_script(ask), 5)
            got = browser.execute_script(ask)
            time.sleep(0.5)
            check(f"{language}: pressed, it asks again in one sentence saying what leaves, then « Ouvrir » or « Annuler », the focus on « Annuler »; nothing opened yet",
                  shown and got[0] == asked and got[1] in ("Ouvrir", "Open") and got[2] in ("Annuler", "Cancel")
                  and got[3] == "dates-cancel" and "dates-confidential" in got[4] and lines() == before, [got, lines(), before])
            press(browser, "dates-cancel")
            time.sleep(0.5)
            check(f"{language}: « Annuler »: nothing opened, the question gone, the focus back on the button",
                  browser.execute_script("return document.getElementById('dates-confidential')") is None and lines() == before
                  and browser.execute_script("return document.activeElement.id") == "dates-google",
                  [lines(), browser.execute_script("return document.activeElement.id")])
            press(browser, "dates-google")
            wait_for(browser, lambda b: b.execute_script(ask), 5)
            press(browser, "dates-confirm")
            opened = wait_for(browser, lambda b: lines() == before + 1, 5)
            check(f"{language}: « Ouvrir »: the ticked date alone handed to Google Calendar, said on its card, the focus on the cards, the button waiting again (D264)",
                  opened and browser.execute_script("return document.activeElement.id") == "dates-box-0",
                  [lines(), before, browser.execute_script("return document.activeElement.id")])
            # Unconfirmed, whether the page says nothing or says no: refused by the shell.
            refused = [browser.execute_async_script(
                "const done = arguments[arguments.length - 1], args = {name: arguments[0], item: "
                "{date: '2026-12-03', what: 'x', who: null, passage: null, meeting: 'y'}}; if (arguments[1] !== null) args.confirmed = arguments[1];"
                " window.__TAURI__.core.invoke('date_google', args).then(() => done('opened'), (why) => done(String(why)))", folder.name, confirmed)
                for confirmed in (None, False)]
            time.sleep(0.5)
            check(f"{language}: a call the page did not confirm (none, or false) is refused by the shell, nothing handed",
                  "opened" not in refused and lines() == before + 1, [refused, lines()])
            press(browser, "dates-close")
    (folder / "confidential").unlink(missing_ok=True)
