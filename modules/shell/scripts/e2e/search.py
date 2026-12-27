"""The window's e2e: search (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import time
import wave
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, axe_violations, shot, shot_themed, tokens
from e2e.page import press, show_tab
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def found_by_what_was_said(now: dt.datetime) -> None:
    """DG. D127 a: a word typed in the sidebar's search finds the meetings by what was said and written, not their
    titles alone — the results grouped « Titres », « Comptes rendus », « Transcriptions », in that order, each a
    heading its results sit under, each result its passage, the word marked, the transcript's with its time; ↓ from
    the field reaches them; Entrée on the transcript's opens the meeting on its « Transcription » tab (under 1400 px),
    the line in view and focused, the player cued there and paused; on the summary's, on « Compte rendu », focused there; on a
    title's, the focus on the meeting's name, never the body (#1400); typed fast,
    only the last words' results are shown; axe clean in both themes. D127 c2: answered in parts, « Recherche… » said
    until complete, each part appended with the focus kept; an answer for other words dropped; 50 results a group,
    a button the others."""
    print("DG. the search by what was said: titles, summaries, transcripts grouped, the passage marked, Entrée opening the meeting at its line (D127a)")
    meetings = WORK / "found"
    titled, summarised, heard, other = (meetings / f"2026-11-2{n}_10-00" for n in (6, 5, 4, 3))
    for at, folder in enumerate((titled, summarised, heard, other)):
        session(folder, now - dt.timedelta(days=1 + at), 2, {})
    (titled / "title.txt").write_text("Budget 2027")
    front = "---\ncontract: minutes/v2\nmade: 2026-11-25T10:30:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
    # Titled by its summary, in other words than its passage: found under « Comptes rendus », never « Titres » (D127 c3
    # titles a summary without one by its first highlight, which would hold the word).
    (summarised / "minutes.md").write_text(front.replace("context: null\n", 'context: null\ntitle: "Point du mois"\n') + "## 1.\n\nLe budget est revu en janvier.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    (other / "minutes.md").write_text(front + "## 1.\n\nLa salle est trouvée.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    # Summarised too, without the word: its page opens on « Compte rendu », and a transcript's result must turn it to
    # « Transcription » (#1400, sam's m08).
    (heard / "minutes.md").write_text(front + "## 1.\n\nLa salle est trouvée.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    head = '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
    lines = [(n * 5.0, f"Ligne numéro {n}, inventée pour cet essai.") for n in range(24)]
    lines[15] = (75.4, "Le Budget, on en parle jeudi.")
    (heard / "transcript.jsonl").write_text(head + "".join(
        json.dumps({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": start, "end": start + 4.0,
                    "text": said}, ensure_ascii=False) + "\n" for start, said in lines) + '{"type":"complete","duration":120.0}\n')
    with wave.open(str(heard / "local.wav"), "wb") as made:
        made.setnchannels(2)
        made.setsampwidth(3)
        made.setframerate(48000)
        made.writeframes(bytes(6 * 48000 * 120))
    (heard / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    record = json.loads((heard / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (heard / "session.json").write_text(json.dumps(record))

    # The results as the eye and a screen reader meet them: each group's heading, then its results' meeting, passage,
    # the marked words and the time; the headings by the list's own labelling.
    results = ("const box = document.getElementById('found'); if (!box || box.hidden) return null;"
               " return [...box.querySelectorAll('.found-group')].map(g => [g.querySelector('h2')?.textContent ?? null,"
               " g.getAttribute('aria-labelledby') === g.querySelector('h2')?.id,"
               " [...g.querySelectorAll('a.found')].map(a => [decodeURIComponent(a.getAttribute('href').split('/').pop()),"
               " a.querySelector('.passage')?.textContent ?? null, [...a.querySelectorAll('.passage mark')].map(m => m.textContent),"
               " a.querySelector('.at')?.textContent ?? null])])")
    typed = lambda b, words: b.execute_script("const f = document.getElementById('find'); f.focus(); f.value = arguments[0]; f.dispatchEvent(new Event('input'))", words)
    audio = "const a = document.querySelector('audio.track'); return a ? [a.currentTime, a.paused] : null"
    line_at = ("const l = document.querySelector('#meeting .lines li[data-start=\"75.4\"]'); if (!l) return null;"
               " const r = l.getBoundingClientRect(); return [!l.hidden && r.height > 0 && r.top >= 0 && r.bottom <= innerHeight,"
               " l === document.activeElement || l.contains(document.activeElement)]")
    selected = "return document.getElementById(arguments[0])?.getAttribute('aria-selected') ?? null"
    # Where the focus is, as `[the element's id or tag, inside the given selector]`: never the body (#1400, S5).
    focus_in = ("const a = document.activeElement; const c = document.querySelector(arguments[0]);"
                " return [a?.id || a?.tagName || null, !!c && (a === c || c.contains(a))]")
    back = lambda b: (b.execute_script("location.hash = '#/'"),
                      wait_for(b, lambda c: c.find_element(By.ID, "find").is_displayed(), 10))

    seeking_word = {"fr": "Recherche…", "en": "Searching…"}
    # What a screen reader is told of the results (#1946, WCAG 2.2 SC 4.1.3): a status in the page before it speaks, seen
    # by nobody, how many meetings were found; each sentence it was given is kept, in order.
    found_word = {"fr": ["1 réunion trouvée.", "3 réunions trouvées."], "en": ["1 meeting found.", "3 meetings found."]}
    counted = ("const s = document.getElementById('found-said'); if (!s) return null; const r = s.getBoundingClientRect();"
               " return [s.textContent, s.getAttribute('role'), !s.closest('[hidden]') && getComputedStyle(s).display !== 'none', r.width <= 1 && r.height <= 1]")
    listen_ = ("const s = document.getElementById('found-said'); window.__told = []; if (s) new MutationObserver(() =>"
               " s.textContent && window.__told.push(s.textContent)).observe(s, { childList: true, characterData: true, subtree: true })")
    more_word = {"fr": "Afficher 10 de plus", "en": "Show 10 more"}
    for language, heads, theme in (("fr_FR.UTF-8", ["Titres", "Comptes rendus", "Transcriptions"], "light"),
                                   ("en_US.UTF-8", ["Titles", "Summaries", "Transcripts"], "dark")):
        short = language[:2]
        with Window(meetings, language, "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 4, 10)

            browser.execute_script(listen_)
            check(f"{short}, nothing typed: the results' status there, saying nothing (#1946)", browser.execute_script(counted) == ["", "status", True, True],
                  browser.execute_script(counted))
            typed(browser, "budget")
            drawn = wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 3, 10)
            wait_for(browser, lambda b: (b.execute_script(counted) or [""])[0] != "", 3)
            got = [browser.execute_script(counted), browser.execute_script("return window.__told")]
            check(f"{short}, results come: « {found_word[short][1]} » said once, to a screen reader alone (#1946)",
                  got == [[found_word[short][1], "status", True, True], [found_word[short][1]]], got)
            got = browser.execute_script(results)
            # D127 c2: the list hidden whole, in one write, its rows untouched — none hidden one by one, none marked —:
            # on 500 meetings, hiding rows one at a time took WebKitGTK 1.9 s at the first word typed.
            rows = ("const g = document.getElementById('groups');"
                    " return [g.hidden, g.querySelectorAll('li[hidden], .group[hidden]').length, g.querySelectorAll('mark').length]")
            check(f"{short}, a search hides the list whole, no row hidden or marked one by one", browser.execute_script(rows) == [True, 0, 0],
                  browser.execute_script(rows))
            check(f"{short}, « budget » finds the meetings grouped by where it was found, in order, each group headed and named by its heading",
                  drawn and [g[0] for g in got] == heads and all(g[1] for g in got), got)
            check(f"{short}, each group its meeting, its passage, the word marked; the transcript's with its time",
                  drawn and [[r[0] for r in g[2]] for g in got] == [[titled.name], [summarised.name], [heard.name]]
                  and got[0][2][0][1] == "Budget 2027" and got[1][2][0][1] == "Le budget est revu en janvier."
                  and got[2][2][0][1] == "Le Budget, on en parle jeudi." and got[2][2][0][3] == "1:15"
                  and [r[2] for g in got for r in g[2]] == [["Budget"], ["budget"], ["Budget"]]
                  and got[0][2][0][3] is None and got[1][2][0][3] is None, got)
            # Beneath a result, what the passage does not already say: a title's result its meeting's date, as its row
            # has it, not its title twice; a transcript's time before its passage, on its first line, as the
            # transcript sets a line's time — never under a date, where it would read as an hour.
            placed = browser.execute_script(
                "const row = (a) => document.querySelector(`#groups a.session[href=\"${a.getAttribute('href')}\"]`);"
                " return [...document.querySelectorAll('#found a.found')].map(a => { const at = a.querySelector('.at'),"
                " p = a.querySelector('.passage'); return [a.querySelector('.of')?.textContent ?? null,"
                " (a.closest('.found-group').querySelector('h2').id === 'found-titles' ? row(a)?.querySelector('.on') : row(a)?.querySelector('.day'))?.textContent ?? null,"
                " at ? [Boolean(at.compareDocumentPosition(p) & Node.DOCUMENT_POSITION_FOLLOWING),"
                " Math.round(Math.abs(at.getBoundingClientRect().top - p.getBoundingClientRect().top))] : null]; })")
            check(f"{short}, beneath a title's result its meeting's date, not its title again; a transcript's time before its passage, on its line",
                  drawn and len(placed) == 3 and placed[0][0] == placed[0][1] and placed[0][0] != "Budget 2027"
                  and placed[1][0] == placed[1][1] and placed[2][2] is not None and placed[2][2][0] and placed[2][2][1] <= 4,
                  placed)
            if theme == "dark":
                browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: dark'", tokens("dark"))
                time.sleep(0.3)
            violations = axe_violations(browser)
            check(f"{short}, {theme}: the results, no violation of axe's WCAG 2.2 A and AA rules", violations == [], violations)
            shot_themed(browser, f"dg-found-{short}-{theme}", theme)
            browser.execute_script("document.documentElement.style.cssText = ''")

            # By the keyboard alone: ↓ from the field to the first result, on to the transcript's, Entrée.
            browser.find_element(By.ID, "find").click()
            ActionChains(browser).send_keys(Keys.ARROW_DOWN).perform()
            first = wait_for(browser, lambda b: b.execute_script("return document.activeElement.matches('#found a.found')"), 3)
            check(f"{short}, ↓ from the search reaches the first result", first, browser.execute_script("return document.activeElement.outerHTML.slice(0, 120)"))
            ActionChains(browser).send_keys(Keys.ARROW_DOWN, Keys.ARROW_DOWN).perform()
            on = browser.execute_script("return document.activeElement.getAttribute('href')")
            check(f"{short}, ↓ moves through the results to the transcript's", on == f"#/meeting/{heard.name}", on)
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            opened = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == heard.name
                              and (l := b.execute_script(line_at)) is not None and l == [True, True], 10)
            check(f"{short}, Entrée on the transcript's result opens the meeting on « Transcription », its line in view and focused",
                  opened and browser.execute_script(selected, "meeting-tabs-tab-transcript") == "true",
                  [browser.execute_script("return location.hash"), browser.execute_script(line_at), browser.execute_script(selected, "meeting-tabs-tab-transcript")])
            cued = wait_for(browser, lambda b: (a := b.execute_script(audio)) is not None and abs(a[0] - 75.4) <= 0.5, 10)
            check(f"{short}, the player cued at the line, paused", cued and browser.execute_script(audio)[1] is True, browser.execute_script(audio))

            # « Transcription » chosen on that meeting first: its page would open on it, not on its default tab.
            browser.execute_script(f"location.hash = '#/meeting/{summarised.name}'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting-tabs-tab-transcript')") is not None
                     and b.execute_script("return document.getElementById('meeting').dataset.name") == summarised.name, 10)
            browser.find_element(By.ID, "meeting-tabs-tab-transcript").click()
            wait_for(browser, lambda b: b.execute_script(selected, "meeting-tabs-tab-transcript") == "true", 3)
            back(browser)
            typed(browser, "budget")
            wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 3, 10)
            browser.execute_script(f"document.querySelector('#found a.found[href=\"#/meeting/{summarised.name}\"]').focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            summary = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == summarised.name
                               and b.execute_script(selected, "meeting-tabs-tab-minutes") == "true"
                               and b.execute_script(focus_in, "#meeting-tabs-panel-minutes")[1], 10)
            check(f"{short}, Entrée on the summary's result opens the meeting on « Compte rendu », « Transcription » chosen there before, the focus on it",
                  summary, [browser.execute_script("return location.hash"), browser.execute_script(selected, "meeting-tabs-tab-minutes"),
                            browser.execute_script(focus_in, "#meeting-tabs-panel-minutes")])

            back(browser)
            typed(browser, "budget")
            wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 3, 10)
            browser.execute_script(f"document.querySelector('#found a.found[href=\"#/meeting/{titled.name}\"]').focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            check(f"{short}, Entrée on the title's result opens that meeting, the focus on its name",
                  wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == titled.name
                           and b.execute_script(focus_in, "#meeting .meeting-title h1")[1], 10),
                  [browser.execute_script("return location.hash"), browser.execute_script(focus_in, "#meeting .meeting-title h1")])

            # Typed fast: « b », « bu », « budget », then « budget janvier », two words apart in one passage — every
            # answer but the last held 800 ms, as a long search would come back after the newer one: only the last
            # words' results are shown, each word marked, and they stay.
            back(browser)
            browser.execute_script(
                "const t = window.__TAURI__, core = t.core; window.__tauri = t; window.__late = 0;"
                " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
                "   asked === 'searched' && !rest.typed.includes('janvier')"
                "   ? new Promise((done) => setTimeout(() => (window.__late++, done(core.invoke(asked, rest, options))), 800))"
                "   : core.invoke(asked, rest, options) });"
                " const top = Object.assign({}, t, { core: late }); try { window.__TAURI__ = top; } catch (x) {}"
                " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });")
            held = browser.execute_script("return window.__TAURI__ !== window.__tauri")
            typed(browser, "")
            browser.find_element(By.ID, "find").click()
            ActionChains(browser).send_keys("b").pause(0.1).send_keys("u").pause(0.1).send_keys("dget janvier").perform()
            wanted = [[heads[1], True, [[summarised.name, "Le budget est revu en janvier.", ["budget", "janvier"], None]]]]
            last = wait_for(browser, lambda b: b.execute_script(results) == wanted, 10)
            time.sleep(1.5)
            check(f"{short}, typed fast, the older answers coming last: only the last words' results, each word marked, and they stay",
                  held and browser.execute_script("return window.__late") > 0 and last and browser.execute_script(results) == wanted,
                  [held, browser.execute_script("return window.__late"), browser.execute_script("return document.getElementById('find').value"),
                   browser.execute_script(results)])
            browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")

            # #1489: the same results drawn anew (a list redraw, the same words searched again) keep the focus on the
            # result that held it, never the body: Entrée then still opens it. The old link marked, the new one waited for.
            browser.execute_script(f"const a = document.querySelector('#found a.found[href=\"#/meeting/{summarised.name}\"]'); a.focus(); a.dataset.old = 'yes'")
            browser.execute_script("document.getElementById('find').dispatchEvent(new Event('input'))")
            redrawn = wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('#found a.found'); return !!a && !a.dataset.old"), 10)
            got = [redrawn, browser.execute_script(focus_in, "#found"), browser.execute_script("return document.activeElement.getAttribute('href')")]
            check(f"{short}, the same results drawn anew: the focus kept on the result that held it, never the body",
                  redrawn and got[1][1] and got[2] == f"#/meeting/{summarised.name}", got)
            # The result that held the focus no longer in the answer (its meeting deleted, say): the focus on the first
            # result, and none left, on the search field — never the body (#1489). A double of `searched` drops groups.
            typed(browser, "budget")
            wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 3, 10)
            # Kept on that result, not the first: the transcript's, third of three (nora's m2 on #1491).
            browser.execute_script("document.querySelectorAll('#found a.found').forEach((a) => { a.dataset.old = 'yes'; });"
                                   f" document.querySelector('#found a.found[href=\"#/meeting/{heard.name}\"]').focus()")
            browser.execute_script("document.getElementById('find').dispatchEvent(new Event('input'))")
            redrawn = wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('#found a.found'); return !!a && !a.dataset.old"), 10)
            got = [redrawn, browser.execute_script("return document.activeElement.getAttribute('href')")]
            check(f"{short}, « budget » drawn anew, the focus on its third result: kept there, not moved to the first",
                  redrawn and got[1] == f"#/meeting/{heard.name}", got)
            browser.execute_script(
                "const t = window.__tauri, core = t.core; window.__drop = ['transcripts']; window.__add = {};"
                " const cut = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
                "   asked !== 'searched' ? core.invoke(asked, rest, options)"
                "   : core.invoke(asked, rest, options).then((r) => { if (r) { for (const k of window.__drop) r[k] = [];"
                "     for (const k in window.__add) r[k] = r[k].concat(window.__add[k]); } return r; }) });"
                " Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: Object.assign({}, t, { core: cut }) });")
            # The window adds the titles it reads in its own list, so « none left » takes words only a summary holds.
            redrawn = lambda b: b.execute_script("return !document.querySelector('#found a.found[data-old]')")
            gone = []
            for drop, words_typed, focused in ((["transcripts"], None, heard.name), (["minutes"], "janvier", summarised.name)):
                if words_typed:
                    browser.execute_script("window.__drop = []")
                    typed(browser, words_typed)
                    wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 1, 10)
                browser.execute_script("window.__drop = arguments[0]; document.querySelectorAll('#found a.found').forEach((a) => { a.dataset.old = 'yes'; });", drop)
                browser.execute_script(f"document.querySelector('#found a.found[href=\"#/meeting/{focused}\"]').focus()")
                browser.execute_script("document.getElementById('find').dispatchEvent(new Event('input'))")
                wait_for(browser, redrawn, 10)
                gone.append(browser.execute_script("const a = document.activeElement; return a.getAttribute('href') || a.id || a.tagName"))
            check(f"{short}, the focused result gone from the answer: the focus on the first result, none left on the search field, never the body",
                  gone == [f"#/meeting/{titled.name}", "find"], gone)
            # A meeting found by its title and by its summary: the focus on its summary's result stays there, not on
            # its title's, the same link a group above (nora's m4 on #1491). The double adds the summary's result.
            browser.execute_script("window.__drop = []; window.__add = { minutes: [{ folder: arguments[0], passage: 'Le budget 2027 est voté.', start: null }] }",
                                   str(titled))
            typed(browser, "budget")
            both = f"#found .found-group[aria-labelledby=\"found-minutes\"] a.found[href=\"#/meeting/{titled.name}\"]"
            wait_for(browser, lambda b: b.execute_script("return !!document.querySelector(arguments[0])", both), 10)
            browser.execute_script("document.querySelectorAll('#found a.found').forEach((a) => { a.dataset.old = 'yes'; });"
                                   " document.querySelector(arguments[0]).focus()", both)
            browser.execute_script("document.getElementById('find').dispatchEvent(new Event('input'))")
            redrawn = wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('#found a.found'); return !!a && !a.dataset.old"), 10)
            got = [redrawn, browser.execute_script("const a = document.activeElement;"
                                                   " return [a.closest('.found-group')?.getAttribute('aria-labelledby') ?? a.tagName, a.getAttribute('href')]")]
            check(f"{short}, a meeting found by its title and its summary, the focus on its summary's result: kept there, not on its title's",
                  redrawn and got[1] == ["found-minutes", f"#/meeting/{titled.name}"], got)
            browser.execute_script("window.__add = {}")
            browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")

            # D127 c2: the shell answers with what it read so far, then the rest — a double of `searched` gives the
            # answers in turn, the second held until let go. While incomplete « Recherche… » is said; each answer's
            # new results are appended, the ones drawn kept as they are (marked, the focus on one stays); the last
            # answer complete, the status gone. An answer for other words than those typed is dropped (#1414's G3).
            back(browser)
            hit = lambda folder, passage, start=None: {"folder": str(folder), "passage": passage, "start": start}
            answers = [
                # Every title at the first answer, as the shell gives them.
                {"typed": "budget", "titles": [hit(titled, "Budget 2027")], "minutes": [hit(summarised, "Le budget est revu en janvier.")],
                 "transcripts": [], "complete": False},
                {"hold": True, "typed": "budget", "titles": [hit(titled, "Budget 2027")], "minutes": [hit(summarised, "Le budget est revu en janvier.")],
                 "transcripts": [hit(heard, "Le Budget, on en parle jeudi.", 75.4)], "complete": False},
                {"typed": "budget", "titles": [hit(titled, "Budget 2027")], "minutes": [hit(summarised, "Le budget est revu en janvier.")],
                 "transcripts": [hit(heard, "Le Budget, on en parle jeudi.", 75.4)], "complete": True},
                # « salle » typed, answered for « sa »: dropped.
                {"typed": "sa", "titles": [], "minutes": [hit(other, "La salle est trouvée.")], "transcripts": [], "complete": True},
                # « revu »: 60 summaries' results, complete.
                {"typed": "revu", "titles": [], "minutes": [hit(summarised, f"Le budget est revu, {n}.") for n in range(60)],
                 "transcripts": [], "complete": True},
            ]
            browser.execute_script(
                "const t = window.__TAURI__, core = t.core; window.__tauri = t; window.__answers = arguments[0]; window.__go = false;"
                " window.__asked = 0;"
                " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) => {"
                "   if (asked !== 'searched') return core.invoke(asked, rest, options);"
                "   window.__asked++; const one = window.__answers.shift(); if (!one) return Promise.resolve(null);"
                "   const wait = (done) => (!one.hold || window.__go) ? done(one) : setTimeout(() => wait(done), 10);"
                "   return new Promise(wait); } });"
                " const top = Object.assign({}, t, { core: late }); try { window.__TAURI__ = top; } catch (x) {}"
                " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });",
                answers)
            seeking = "const s = document.getElementById('seeking'); return [!s.hidden && s.getClientRects().length > 0, s.textContent, s.getAttribute('role')]"
            typed(browser, "budget")
            first = wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 2, 10)
            said = browser.execute_script(seeking)
            check(f"{short}, the search not complete: what came is drawn, « {seeking_word[short]} » said in a status",
                  first and [[g[0], g[2][0][0]] for g in browser.execute_script(results)] == [[heads[0], titled.name], [heads[1], summarised.name]]
                  and said == [True, seeking_word[short], "status"]
                  and not browser.find_element(By.ID, "none-found").is_displayed() and (browser.execute_script(counted) or [None])[0] == "",
                  [browser.execute_script(results), said, browser.find_element(By.ID, "none-found").is_displayed(), browser.execute_script(counted)])
            shot_themed(browser, f"dg-seeking-{short}-{theme}", theme)
            # The focus on the result drawn, marked; then the held answer let go.
            browser.find_element(By.ID, "find").click()
            ActionChains(browser).send_keys(Keys.ARROW_DOWN).perform()
            wait_for(browser, lambda b: b.execute_script("return document.activeElement.matches('#found a.found')"), 3)
            browser.execute_script("document.activeElement.dataset.kept = 'yes'")
            browser.execute_script("window.__go = true")
            appended = wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 3
                                and not b.execute_script(seeking)[0], 10)
            got = [browser.execute_script(results), browser.execute_script(focus_in, "#found"),
                   browser.execute_script("return document.activeElement.dataset.kept ?? null"), browser.execute_script(seeking),
                   browser.execute_script("return window.__asked")]
            check(f"{short}, the rest appended in its group's place, the result drawn before kept with the focus on it; complete, the status gone",
                  appended and [g[0] for g in got[0]] == heads and got[0][2][2][0][0] == heard.name and got[1][1] and got[2] == "yes"
                  and got[4] == 3, got)
            typed(browser, "salle")
            time.sleep(0.5)
            got = [browser.execute_script(results), browser.execute_script("return window.__asked")]
            check(f"{short}, an answer for other words than those typed is dropped: nothing of it drawn",
                  got[1] == 4 and other.name not in json.dumps(got[0]), got)
            typed(browser, "revu")
            fifty = wait_for(browser, lambda b: (r := b.execute_script(results)) is not None and len(r) == 1 and len(r[0][2]) == 50, 10)
            more = "const m = document.querySelector('#found .found-more'); return m && !m.hidden ? m.textContent : null"
            got = [len(browser.execute_script(results)[0][2]) if fifty else None, browser.execute_script(more)]
            check(f"{short}, 60 results: the first 50 drawn, a button the others", fifty and got[1] == more_word[short], got)
            browser.execute_script("document.querySelector('#found .found-more').scrollIntoView({ block: 'end' })")
            shot_themed(browser, f"dg-fifty-more-{short}-{theme}", theme)
            browser.execute_script("document.querySelector('#found .found-more').focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            sixty = wait_for(browser, lambda b: len(b.execute_script(results)[0][2]) == 60, 10)
            got = [len(browser.execute_script(results)[0][2]), browser.execute_script(more),
                   browser.execute_script("return [...document.querySelectorAll('#found a.found')].indexOf(document.activeElement)")]
            check(f"{short}, the button pressed: the 10 others drawn, the focus on the first of them, the button gone",
                  sixty and got[1] is None and got[2] == 50, got)
            browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")

            # The shell failing: the rows filtered by what their row says, the search as it was before D127; emptied,
            # every row back, unmarked.
            browser.execute_script(
                "const t = window.__TAURI__, core = t.core; window.__tauri = t;"
                " const failing = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
                "   asked === 'searched' ? Promise.reject('failed') : core.invoke(asked, rest, options) });"
                " const top = Object.assign({}, t, { core: failing }); try { window.__TAURI__ = top; } catch (x) {}"
                " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });")
            shown_rows = "return [...document.querySelectorAll('#groups .session')].filter(r => r.getClientRects().length > 0).map(r => decodeURIComponent(r.getAttribute('href').split('/').pop()))"
            # D147: the list's one Tab stop on a row the filter will hide: the meeting shown, which the words typed do
            # not name (as one searches from a meeting for another), and its row focused once, as ↑ ↓ leave it.
            typed(browser, "")
            wait_for(browser, lambda b: len(b.execute_script(shown_rows)) == 4, 10)
            browser.execute_script(f"location.hash = '#/meeting/{summarised.name}'")
            wait_for(browser, lambda b: b.execute_script("return document.querySelector('#groups .session[aria-current=\"page\"]')?.getAttribute('href')") == f"#/meeting/{summarised.name}", 10)
            browser.execute_script("document.querySelector('#groups .session[aria-current=\"page\"]').focus()")
            typed(browser, "budget")
            by_title = wait_for(browser, lambda b: b.execute_script(shown_rows) == [titled.name] and not b.execute_script(results), 10)
            check(f"{short}, the shell failing: the rows filtered by what their row says", by_title, [browser.execute_script(shown_rows), browser.execute_script(results)])
            check(f"{short}, the shell failing: « {found_word[short][0]} » said all the same (#1946)",
                  (browser.execute_script(counted) or [None])[0] == found_word[short][0], browser.execute_script(counted))
            # D147: the row left is the list's one stop, Tab from the search reaches it; never a list Tab skips whole
            # (WCAG 2.2 SC 2.1.1; WAI-ARIA APG, roving tabindex: the stop is always a row that can be reached).
            stops = ("return [...document.querySelectorAll('#groups .session')].filter(r => r.tabIndex === 0)"
                     ".map(r => [decodeURIComponent(r.getAttribute('href').split('/').pop()), r.getClientRects().length > 0])")
            browser.execute_script("document.getElementById('find').focus()")
            ActionChains(browser).send_keys(Keys.TAB).perform()
            got = [browser.execute_script(stops), browser.execute_script(
                "const a = document.activeElement; return a.matches('#groups .session') && a.getClientRects().length > 0"
                " ? decodeURIComponent(a.getAttribute('href').split('/').pop()) : a.id || a.tagName")]
            check(f"{short}, the shell failing, the row that was the list's stop filtered out: the row left is the stop, Tab from the search on it",
                  got == [[[titled.name, True]], titled.name], got)
            typed(browser, "")
            back_all = wait_for(browser, lambda b: len(b.execute_script(shown_rows)) == 4 and b.execute_script(rows) == [False, 0, 0], 10)
            check(f"{short}, emptied after it: every row back, unmarked", back_all, [browser.execute_script(shown_rows), browser.execute_script(rows)])
            browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")

            typed(browser, "zzzyx")
            none = wait_for(browser, lambda b: b.find_element(By.ID, "none-found").is_displayed() and not b.execute_script(results), 10)
            check(f"{short}, nothing found is said, and no count", none and (browser.execute_script(counted) or [None])[0] == "",
                  [browser.find_element(By.ID, "none-found").text, browser.execute_script(results), browser.execute_script(counted)])
            typed(browser, "")
            restored = wait_for(browser, lambda b: b.execute_script(results) is None
                                and len([r for r in b.find_elements(By.CSS_SELECTOR, "#groups .session") if r.is_displayed()]) == 4, 10)
            check(f"{short}, the search emptied, the list as it was, no count left", restored and (browser.execute_script(counted) or [None])[0] == "",
                  [browser.execute_script(results), browser.execute_script(counted)])


def titled_from_highlight(now: dt.datetime) -> None:
    """DL. D127, criterion 3: a meeting with no title of its own takes one from its summary — the title the summary
    gives, else its first highlight's first sentence, cut on a word —, marked as Kitokey's in its row and on its page,
    the date as its subtitle; the user's own name wins and carries no mark. In French."""
    print("DL. a meeting titled from its summary's first highlight, marked as Kitokey's, the date beneath; the user's name wins (D127 c3)")
    meetings = WORK / "titled"
    front = "---\ncontract: minutes/v4\nmade: 2026-10-18T15:05:00+02:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n{title}---\n\n"
    rest = "\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n"
    said = "Le calendrier du lancement est repoussé de deux semaines pour laisser le temps de recruter deux personnes"
    guessed, cut, titled, named, bare = [meetings / f"2026-10-1{i}_10-00" for i in (8, 7, 6, 5, 4)]
    for i, folder in enumerate((guessed, cut, titled, named, bare)):
        session(folder, now - dt.timedelta(days=1 + i), 10, {"local.wav": 1000})
    (guessed / "minutes.md").write_text(front.format(title="") + "## Points saillants\n\nLe devis part vendredi chez le client. La suite plus tard." + rest)
    (cut / "minutes.md").write_text(front.format(title="") + f"## Points saillants\n\n- {said} [00:12]\n- Un autre point." + rest)
    (titled / "minutes.md").write_text(front.format(title='title: "Comité budget"\n') + "## Points saillants\n\nLe budget est revu." + rest)
    (named / "minutes.md").write_text(front.format(title="") + "## Points saillants\n\nUn point sans nom." + rest)
    (named / "title.txt").write_text("Mon point\n")
    mark = "Titre proposé par Kitokey"
    rows_said = ("return [...document.querySelectorAll('#groups .session')].map(r => { const g = r.querySelector('.on .guessed');"
                 " return [r.querySelector('.day').textContent, r.querySelector('.on')?.textContent ?? null,"
                 " g ? [g.getAttribute('role'), g.getAttribute('aria-label'), g.title, !!g.querySelector('svg')] : null] })")
    head = ("const n = document.querySelector('#meeting .named'); const g = n?.querySelector('.on .guessed');"
            " return n ? [n.querySelector('h1')?.textContent ?? null, n.querySelector('.on')?.textContent ?? null,"
            " g ? [g.textContent, !!g.querySelector('svg')] : null] : null")
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 5, 10)
        rows = browser.execute_script(rows_said)
        check("no title of its own: its summary's first highlight, its first sentence without its period, as its title",
              rows[0][0] == "Le devis part vendredi chez le client", rows)
        title = rows[1][0]
        check("a highlight longer than a title: cut on a word, an ellipsis, at most 80 characters, its time left out",
              title.endswith("…") and len(title) <= 80 and said.startswith(title[:-1]) and said[len(title) - 1] == " " and "[" not in title, title)
        check("the summary's own title, when it gives one, before its highlight", rows[2][0] == "Comité budget", rows[2])
        check("each such title marked as Kitokey's in its row: a named image beside the date beneath, its tooltip the same",
              all(row[2] == ["img", mark, mark, True] and "·" in (row[1] or "") for row in rows[:3]), rows[:3])
        check("the user's own name wins over the summary, and carries no mark", rows[3][0] == "Mon point" and rows[3][2] is None, rows[3])
        check("no summary: the date names it, as before, and no mark", "·" in rows[4][0] and rows[4][1] is None and rows[4][2] is None, rows[4])
        violations = axe_violations(browser)
        check("fr, light: the list with titles marked, no violation of axe's WCAG 2.2 A and AA rules", violations == [], violations)
        for theme in ("light", "dark"):
            shot_themed(browser, f"dl-titled-fr-{theme}", theme)
        browser.execute_script(f"location.hash = '#/meeting/{guessed.name}'")
        page = wait_for(browser, lambda b: (b.execute_script(head) or [None])[0] == "Le devis part vendredi chez le client", 10)
        got = browser.execute_script(head)
        check("on its page: the title its heading, the date above it with « Titre proposé par Kitokey » said beside it",
              page and "·" in (got[1] or "") and got[2] == [mark, True], got)
        violations = axe_violations(browser)
        check("fr, light: its page, no violation of axe's WCAG 2.2 A and AA rules", violations == [], violations)
        shot(browser, "dl-titled-page-fr")
        # The user names it: their name wins, and Kitokey's mark goes, on the page and in its row.
        press(browser, "rename")
        wait_for(browser, lambda b: b.execute_script("const f = document.getElementById('naming'); if (f && document.activeElement === f) { f.select(); return true; } return false"), 5)
        ActionChains(browser).send_keys("Point devis" + Keys.ENTER).perform()
        renamed = wait_for(browser, lambda b: (b.execute_script(head) or [None])[0] == "Point devis", 5)
        got = browser.execute_script(head)
        check("named by the user: their name the heading, the mark gone from the page", renamed and got[2] is None, got)
        row = wait_for(browser, lambda b: b.execute_script(rows_said)[0][0] == "Point devis", 5)
        check("and from its row", row and browser.execute_script(rows_said)[0][2] is None, browser.execute_script(rows_said)[0])
    # In English: the mark's own word, its name to a screen reader (WCAG 2.2 SC 1.1.1, 4.1.2), never an image without one.
    with Window(meetings, "en_US.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == 5, 10)
        rows = browser.execute_script(rows_said)
        said = "Title suggested by Kitokey"
        check("en: the titles Kitokey took marked « Title suggested by Kitokey », a named image and its tooltip",
              all(row[2] == ["img", said, said, True] for row in rows[1:3]), rows[1:3])


def actions_rows(now: dt.datetime) -> None:
    """AK. A meeting's actions as rows: Qui · Quoi · Pour quand (D46)."""
    print("AK. the minutes' actions as rows — who in its colour, by when in the text face with tabular figures, an item that does not split shown as written (D46)")
    meetings = WORK / "acting"
    folder = meetings / "2026-10-28_14-00"
    session(folder, now - dt.timedelta(days=1), 10, {"local.wav": 1000}, form="v3")
    # The one who records named themself Marc (#1205): Marc's actions are theirs, as « Vous » and « You » are (D289).
    (folder / "speakers.json").write_text(json.dumps({"me": "Marc"}))
    (folder / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n- Réserver la salle — non précisé — non précisé\n"
        "- Relancer le fournisseur — Paul\n- Relire le contrat — Vous — lundi\n- Read the offer — You — Monday\n- Rappeler **Jiří** — Marc — 2026-11-04\n"
        "- Valider le budget — Alexandre, Inès, Paul et le comité scientifique — avant la réunion du comité de pilotage de novembre\n\n## 3.\n\n- Le devis du traiteur est attendu\n")
    rows = ("return [...document.querySelectorAll('#meeting .minutes table.actions tbody tr')].map(r =>"
            " [...r.cells].map(c => [c.className, c.textContent]))")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .minutes table.actions"), 10)
        got = browser.execute_script(rows)
        check("each action one row of three cells, Qui · Quoi · Pour quand; one that does not split, as written, in its place",
              got == [[["who", "Inès"], ["what", "Envoyer le devis"], ["when", "vendredi"]],
                      [["who unsettled", "non précisé"], ["what", "Réserver la salle"], ["when unsettled", "non précisé"]],
                      [["written", "Relancer le fournisseur — Paul"]],
                      [["who local", "Vous"], ["what", "Relire le contrat"], ["when", "lundi"]],
                      [["who local", "You"], ["what", "Read the offer"], ["when", "Monday"]],
                      [["who local", "Marc"], ["what", "Rappeler Jiří"], ["when", "2026-11-04"]],
                      [["who long", "Alexandre, Inès, Paul et le comité scientifique"], ["what", "Valider le budget"],
                       ["when long", "avant la réunion du comité de pilotage de novembre"]]], got)
        heads = browser.execute_script(
            "const th = [...document.querySelectorAll('#meeting table.actions thead th')];"
            "return [th.map(t => t.textContent), th.every(t => { const r = t.getBoundingClientRect(); return r.width <= 1 && r.height <= 1; })]")
        check("no visible headers: Qui, Quoi, Pour quand their names for assistive technology", heads == [["Qui", "Quoi", "Pour quand"], True], heads)
        # A section with items says nothing of being empty (#1234): « Rien de noté » only where nothing was made —
        # a section whose only item is « Rien » is one where nothing was made (D151), so the third holds a real item.
        empties = browser.execute_script("return document.querySelectorAll('#meeting .minutes .body .empty-section').length")
        check("a summary whose sections all hold items says « Rien de noté » nowhere (#1234)", empties == 0, empties)
        looks = browser.execute_script(
            TOKEN_COLOUR + "const of = (v) => token(v, document.querySelector('#meeting'));"
            "const s = (q) => { const e = document.querySelector(q); return e && getComputedStyle(e); };"
            "return [s('#meeting table.actions td.who:not(.unsettled)').color === of('--color-voice-others') && s('#meeting table.actions td.who.local')?.color === of('--color-voice-you'), [s('#meeting table.actions td.when').fontFamily, s('#meeting table.actions td.when').fontVariantNumeric],"
            " s('#meeting table.actions td.who.unsettled').color === of('--soft')]")
        check("who in its voice's colour, « Vous » in blue and the others never (D289), by when in the text face with tabular figures, « non précisé » in the soft colour (D152)",
              looks[0] and "monospace" not in looks[1][0] and "tabular-nums" in looks[1][1] and looks[2], looks)
        # Long names and dates come back to the line: nothing overflows the card, at 1100 nor at 640 px.
        wide = "const b = document.querySelector('#meeting .minutes .body'); return [b.scrollWidth, b.clientWidth]"
        held = browser.execute_script(wide)
        browser.set_window_size(420, 800)
        narrow = wait_for(browser, lambda b: b.execute_script("return innerWidth") <= 420, 5) and browser.execute_script(wide)
        check("a long who or by when comes back to the line: the table never overflows the minutes, at 1100 nor 420 px",
              held[0] <= held[1] and narrow and narrow[0] <= narrow[1], (held, narrow))
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.execute_script("return innerWidth") > 1000, 5)
        time.sleep(0.5)
        browser.execute_script("document.querySelector('#meeting .minutes').scrollIntoView({block: 'start'})")
        time.sleep(0.3)
        # Who made each version, said once (#1231): « sur cet ordinateur » never twice in its chip's sentence (D160).
        # Each chip in its own tab under 1400 px (D121 4b): read with its tab chosen.
        makers = []
        for tab in ("transcript", "minutes"):  # the summary last, as the shot below shows it
            show_tab(browser, tab)
            makers += browser.execute_script(
              "return [...document.querySelectorAll('#meeting .maker .model-chip')].filter(c => c.getClientRects().length > 0).map(c => c.getAttribute('aria-label'))")
        check("each version's maker said once — « sur cet ordinateur » never twice in its chip's sentence (#1231, D160)",
              len(makers) == 2 and all(said and said.count("sur cet ordinateur") <= 1 for said in makers), makers)
        shot(browser, "d46-actions-rows")
        # In a structure (minutes/v5, D111): the actions are the section their id names — the fourth
        # here, never the second by place —, each section titled as the page names its id.
        structured = meetings / "2026-10-29_10-00"
        session(structured, now - dt.timedelta(hours=20), 10, {"local.wav": 1000})
        (structured / "transcript.jsonl").write_text((folder / "transcript.jsonl").read_text())
        sections = json.dumps([{"id": i, "about": "One line."} for i in ("status", "risks", "decisions", "actions")])
        (structured / "minutes.md").write_text(
            "---\ncontract: minutes/v5\nmade: 2026-10-29T11:00:00+01:00\nprovider: \"local\"\nmodel: \"qwen3:8b\"\ncontext: null\n"
            f"structure: project_review\nsections: {sections}\nactions: actions\n---\n\n"
            "## Où on en est\n\nLa recette commence lundi.\n\n## Risques et problèmes\n\n- Le serveur — non livré — vendredi\n\n"
            "## Ce qu'on a décidé\n\n- Le lot 3 est reporté\n\n## À faire\n\n- Relancer le fournisseur — Inès — vendredi\n")
        browser.execute_script(f"location.hash = '#/meeting/{structured.name}'")
        wait_for(browser, lambda b: b.execute_script(
            "return [...document.querySelectorAll('#meeting .minutes .body h2')].length === 4"), 10)
        titles = browser.execute_script("return [...document.querySelectorAll('#meeting .minutes .body h2')].map(h => h.textContent)")
        check("minutes in a structure: each section titled as the page names its id (D111)",
              titles == ["État", "Risques", "Décisions", "Actions"], titles)
        # The section the table stands in — the last title before it —, then its rows: what the check reads.
        placed = ("const t = document.querySelector('#meeting .minutes .body table.actions'); if (!t) return null;"
                  " const h = [...document.querySelectorAll('#meeting .minutes .body h2')]"
                  ".filter(h => h.compareDocumentPosition(t) & Node.DOCUMENT_POSITION_FOLLOWING);"
                  " return h.length ? h[h.length - 1].textContent : 'before every title'")
        wait_for(browser, lambda b: b.execute_script(placed), 5)
        got = [browser.execute_script(placed), browser.execute_script(rows)]
        check("minutes in a structure: the rows are the actions' section, found by its id, never the second section by place (D111)",
              got == ["Actions", [[["who", "Inès"], ["what", "Relancer le fournisseur"], ["when", "vendredi"]]]], got)
