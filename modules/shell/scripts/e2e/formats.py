"""The window's e2e: formats (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import re
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.support.select import Select
from e2e.look import axe_violations, contrast, shot, shot_themed
from e2e.page import ANCHORS_MEETING, arrival, press, redo_closed, redo_open
from e2e.report import check
from e2e.standins import WORK, own_engine
from e2e.window import Window, session, wait_for


def formats_redone(now: dt.datetime) -> None:
    """DI. D130: Refaire's dialog offers the formats — the six built in by their names, a person's own after them,
    the default marked and chosen —; the summary is written in the one chosen, through summarising/v1's
    `--structure` or `--format`, and its line names it. The summary is the stand-in's."""
    print("DI. Refaire's dialog offers the formats, the default marked; the summary written in the one chosen names it (D130)")
    meetings = WORK / "formats-redone"
    meeting = meetings / "2026-11-27_09-00"
    session(meeting, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    (meeting / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-11-27T10:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
        "## 1.\n\nLe point.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    kept = ('reminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "m"\nformat_default = "point_client"\n'
            'formats_hidden = ["interview"]\n\n[[formats]]\nstructure = "point_client"\nname = "Point client"\nactions = 1\n'
            'sections = [{ title = "Contexte", about = "Où en est le client" }, { title = "Suites", about = "Qui fait quoi, pour quand" }]\n')
    # Kitokey's own engine's model here: the making the confidential switch starts (D60, D219).
    window = Window(meetings, "fr_FR.UTF-8", kept, env=own_engine(WORK / "data-formats-redone"))
    args = WORK / "summary-args"
    offered = ("const p = document.getElementById('redo-format');"
               " return p ? [...p.options].map((o) => [o.value, o.textContent, o.selected]) : []")
    redone = lambda browser, value: (
        redo_open(browser, "minutes"),
        wait_for(browser, lambda b: len(b.execute_script(offered)) == 6, 5),
        Select(browser.find_element(By.ID, "redo-format")).select_by_value(value) if value else None,
        args.unlink(missing_ok=True),
        press(browser, "redo-dialog-do"),
        wait_for(None, lambda b: args.exists(), 15),
        wait_for(browser, lambda b: b.execute_script(idle), 15))
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.transcripts_waiting.length === 0 && m.minutes_waiting.length === 0)")
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        redo_open(browser, "minutes")
        listed = wait_for(browser, lambda b: len(b.execute_script(offered)) == 6, 5) and browser.execute_script(offered)
        check("Refaire's dialog offers the built-in formats by their names, interview hidden, the person's own after; its default marked and chosen",
              listed == [["general", "Standard", False], ["one_to_one", "Point individuel", False], ["stand_up", "Point d’équipe", False],
                         ["client_call", "Appel client", False], ["project_review", "Revue de projet", False],
                         ["point_client", "Point client (par défaut)", True]], listed)
        # D173 1: « Format » above its select, as « Moteur de rédaction » above its cards: the same gap, the same style.
        row = browser.execute_script(
            "const p = document.getElementById('redo-format'), n = p?.closest('label')?.querySelector('.name');"
            " const l = document.getElementById('redo-engine-title'), c = l?.parentElement.querySelector('.engine-card');"
            " if (!p || !n || !l || !c) return null; const box = (e) => e.getBoundingClientRect(); const look = (e) => { const s = getComputedStyle(e);"
            " return [s.fontSize, s.fontWeight, s.color, s.fontFamily] };"
            " return {above: box(n).bottom <= box(p).top + 0.5, left: Math.round(box(p).left - box(n).left), gap: Math.round(box(p).top - box(n).bottom),"
            " legend_gap: Math.round(box(c).top - box(l).bottom), name: look(n), legend: look(l)}")
        check("Refaire's « Format » above its select, aligned at its left, the gap and the style of « Moteur de rédaction » above its cards (D173)",
              row and row["above"] and row["left"] == 0 and abs(row["gap"] - row["legend_gap"]) <= 1 and row["name"] == row["legend"], row)
        shot(browser, "cz-redo-formats")
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        redone(browser, None)
        given = args.read_text().split()
        file = window.file.parent / "formats" / "point_client.json"
        written = json.loads(file.read_text()) if file.exists() else None
        check("the default, a person's own: kitokey-summary given --format and its file, summarising/v1's format",
              given[-2:] == ["--format", str(file)] and written == {"structure": "point_client", "sections": [
                  {"id": "contexte", "about": "Où en est le client"}, {"id": "suites", "about": "Qui fait quoi, pour quand"}], "actions": "suites"},
              (given, written))
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        named = wait_for(browser, lambda b: b.execute_script("return document.getElementById('minutes-format')?.textContent")
                         == "Format «\u00a0Point client\u00a0»", 10)
        check("the summary written in it names its format on its line",
              named, browser.execute_script("return document.getElementById('minutes-format')?.textContent"))
        shot(browser, "cz-minutes-format")
        # D158: opened fresh — the window reloaded on another page, nothing of the meeting kept —, no block of its minutes
        # moves while their format is read.
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = '#/settings/listening'")
        browser.execute_script("location.reload()")
        wait_for(browser, lambda b: b.execute_script("return document.readyState === 'complete' && !!window.__TAURI__"
                                                     " && !document.querySelector('#meeting .columns')"), 10)
        # Its formats read late, as a busy computer reads them (the attest at 5beba99a: 30 px, green in the runs before):
        # 300 ms, past the first frame, whatever the machine.
        browser.execute_script(
            "const t = window.__TAURI__, core = t.core;"
            " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
            "   asked === 'formats_offered' ? new Promise((r) => setTimeout(r, 300)).then(() => core.invoke(asked, rest, options))"
            "   : core.invoke(asked, rest, options) });"
            " const top = Object.assign({}, t, { core: late }); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });")
        came = arrival(browser, meeting.name)
        check("minutes in a named format opened, 1100 px light, its formats read 300 ms late: from the first drawn frame until it settles, no block moves"
              " more than 1 px — the summary, its line, Refaire, Partager (D158)",
              came.get("settled") and came.get("arrived") and came.get("shifts") == []
              and {ANCHORS_MEETING[i] for i in (2, 3, 4, 5, 6)} <= set(came.get("seen", [])), came)
        # Its formats read late, the line is still there, drawn with the page — never dropped (ines, #1555, mF2).
        named = browser.execute_script("return document.getElementById('minutes-format')?.textContent ?? null")
        check("minutes in a named format opened, their formats read 300 ms late: the format still named on its line (D130, D158)",
              named == "Format « Point client »", named)
        redone(browser, "stand_up")
        given = args.read_text().split()
        check("another built-in chosen: --structure and its name, for that making", given[-2:] == ["--structure", "stand_up"], given)
        redone(browser, "general")
        given = args.read_text().split()
        check("Général chosen: no structure, as before (minutes/v4)", "--structure" not in given and "--format" not in given, given)
        # lina's points 1 and 2 on #1340: no list when the formats cannot be read — the making then in the default —,
        # and no line for minutes written in a format the person deleted since, never its id.
        # Tauri freezes `core` (its bundle.global.js): the whole object replaced, the page reading it at each call.
        took = browser.execute_script(
            "const t = window.__TAURI__, real = t.core.invoke;"
            " window.__TAURI__ = { ...t, core: { ...t.core, invoke: (command, args) =>"
            "   command === 'formats_offered' ? Promise.reject('read') : real(command, args) } };"
            " return window.__TAURI__.core.invoke !== real")
        check("the formats made unreadable for this check", took is True, took)
        redo_open(browser, "minutes")
        time.sleep(1)
        row = browser.execute_script("const p = document.getElementById('redo-format'); return p && p.closest('label').getClientRects().length > 0")
        check("the formats unread: Refaire's dialog shows no empty « Format » list", row is False, row)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        gone = meetings / "2026-11-27_11-00"
        session(gone, now - dt.timedelta(hours=20), 10, {"local.wav": 1000})
        (gone / "transcript.jsonl").write_text((meeting / "transcript.jsonl").read_text())
        (gone / "minutes.md").write_text(
            "---\ncontract: minutes/v5\nmade: 2026-11-27T12:00:00+01:00\nprovider: \"local\"\nmodel: \"m\"\ncontext: null\n"
            'structure: point_ancien\nsections: [{"id": "contexte", "about": "Le contexte"}]\n---\n\n## Contexte\n\nLe point.\n')
        browser.execute_script("location.reload()")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        browser.execute_script(f"location.hash = '#/meeting/{gone.name}'")
        wait_for(browser, lambda b: b.execute_script("return document.querySelectorAll('#meeting .minutes .body h2').length === 1"), 10)
        time.sleep(1)
        line = browser.execute_script("return document.getElementById('minutes-format')?.textContent ?? null")
        check("minutes in a format deleted since: no line naming it, never its id", line is None, line)
        # lina's F4 on #1340: a format chosen in Refaire serves that making alone. The next one, started outside Refaire
        # — the switch said confidential, its minutes a service's —, is in Settings' default, through write_minutes_from.
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        redone(browser, "stand_up")
        chosen = args.read_text().split()
        text = (meeting / "minutes.md").read_text()
        # Its minutes said written by a service (the stand-in names none): the switch makes them again here.
        text = re.sub(r"(?m)^provider: .*\n", "", text, count=1)
        (meeting / "minutes.md").write_text(text.replace("---\n", '---\nprovider: "writes.example"\n', 1))
        args.unlink(missing_ok=True)
        browser.execute_script("location.hash = '#/'")
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "confidential-switch"), 10)
        press(browser, "confidential-switch")
        made = wait_for(None, lambda b: args.exists(), 15) and args.read_text().split()
        wait_for(browser, lambda b: b.execute_script(idle), 15)
        check("Refaire in Point d’équipe, then made again here as the switch says confidential: Settings' default, its file, never Point d’équipe",
              chosen[-2:] == ["--structure", "stand_up"] and made and made[-2:] == ["--format", str(file)], (chosen, made))


# Read by the e2e: each format card of Settings' « Formats » as its group, structure, name, default chip, its thumbnail's
# section titles, and its ⋯ button's name.
FORMAT_CARDS = ("const s = document.getElementById('formats'); if (!s) return null;"
                " return [...s.querySelectorAll('.format-card[data-structure]')].map((c) => [c.closest('[data-group]')?.dataset.group, c.dataset.structure,"
                " c.querySelector('.format-name')?.textContent, !!c.querySelector('.format-default'),"
                " [...c.querySelectorAll('.format-page .format-page-section')].map((t) => t.textContent),"
                " c.querySelector('.format-page')?.getAttribute('aria-hidden'),"
                " document.getElementById('format-more-' + c.dataset.structure)?.getAttribute('aria-label')"
                " ?? document.getElementById(document.getElementById('format-more-' + c.dataset.structure)?.getAttribute('aria-labelledby'))?.textContent])")


FORMAT_EDITOR = ("const d = document.querySelector('dialog.format-editor[open]'); if (!d) return null;"
                 " return {title: d.querySelector('h2')?.textContent, name: document.getElementById('format-name')?.value,"
                 " sections: [...d.querySelectorAll('.format-section')].map((s) => [s.querySelector('[id^=format-title-]')?.value,"
                 " s.querySelector('[id^=format-about-]')?.value, !!s.querySelector('input[type=radio]:checked')]),"
                 " add: document.getElementById('format-add')?.textContent ?? null, judging: document.getElementById('format-judging')?.textContent ?? null,"
                 " judging_shown: ((j) => !!j && !j.hidden && j.offsetParent !== null)(document.getElementById('format-judging')),"
                 " refused: [...d.querySelectorAll('.format-refused:not([hidden])')].map((r) => [r.id, r.textContent]),"
                 " described: [...d.querySelectorAll('[aria-invalid=true]')].map((f) => [f.id, f.getAttribute('aria-describedby')]),"
                 " focused: document.activeElement?.id ?? null}")


def format_menu(browser, structure: str, action: str | None = None) -> list | None:
    """A format's ⋯ opened: its items' ids, then `action`'s item chosen when given."""
    press(browser, f"format-more-{structure}")
    items = ("const m = document.getElementById(arguments[0]); return m && !m.hidden"
             " ? [...m.querySelectorAll('[role=menuitem]')].map((i) => i.id) : null")
    wait_for(browser, lambda b: b.execute_script(items, f"format-menu-{structure}"), 3)
    got = browser.execute_script(items, f"format-menu-{structure}")
    if action:
        press(browser, f"format-{action}-{structure}")
    else:
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
    return got


# What a section holds, as a reader of the screen meets it (#2011): its rows shown, nothing of it under its edge.
ABOUT_SHOWN = ("const f = document.getElementById(arguments[0]); const s = getComputedStyle(f); const line = parseFloat(s.lineHeight);"
               " return {rows: Math.round((f.clientHeight - parseFloat(s.paddingTop) - parseFloat(s.paddingBottom)) / line),"
               " whole: f.scrollHeight <= f.clientHeight && f.scrollWidth <= f.clientWidth, value: f.value, name: f.getAttribute('aria-label'),"
               " focused: document.activeElement === f, aside: document.documentElement.scrollWidth <= innerWidth}")


def about_read_whole(browser, short: str, name: str) -> None:
    """#2011: in the editor open, what a section holds is read whole up to its 200 characters, at 1100 and 420 px wide, on
    two rows at least; Enter adds no line, a text pasted on several lines is laid on one. Left as it was found."""
    at = "format-about-0"
    shown = lambda: browser.execute_script(ABOUT_SHOWN, at)
    field = browser.find_element(By.ID, at)
    before = field.get_property("value")
    emptied = lambda: field.send_keys(Keys.CONTROL, "a", Keys.NULL, Keys.BACKSPACE)
    long = ("Les décisions prises, avec qui les porte et pour quand, " * 4)[:199] + "."
    read = {}
    for width in (1100, 420):
        browser.set_window_size(width, 900)
        emptied()
        empty = wait_for(browser, lambda b: shown()["rows"] == 2, 3)
        field.send_keys(long)
        wait_for(browser, lambda b: shown()["whole"], 3)
        read[width] = [bool(empty), shown()]
        for theme in ("light", "dark"):
            browser.execute_script("document.getElementById(arguments[0]).scrollIntoView({block: 'center'})", at)
            shot_themed(browser, f"dv-about-{width}-{short}-{theme}", theme)
    check(f"{short}: what a section holds is read whole, its 200 characters, at 1100 and 420 px, on two rows when empty; it keeps its name (#2011)",
          len(long) == 200 and all(empty and got["whole"] and got["rows"] >= 2 and got["value"] == long and got["name"] == name and got["aside"]
                                   for empty, got in read.values()), read)
    # From a wide window to a narrow one with nothing typed: the field follows its words.
    browser.set_window_size(1100, 900)
    # Fewer rows than at 420 px: until then the window is still drawn narrow, and its rows are not the wide ones.
    wide = wait_for(browser, lambda b: shown()["whole"] and shown()["rows"] < read[420][1]["rows"], 3) and shown()["rows"]
    browser.set_window_size(420, 900)
    narrow = wide and wait_for(browser, lambda b: shown()["whole"] and shown()["rows"] > wide, 3)
    check(f"{short}: the window made narrow, it is still read whole, nothing typed (#2011)", wide and narrow, [wide, shown()])
    browser.set_window_size(1100, 900)
    emptied()
    field.send_keys("Qui", Keys.ENTER, " fait quoi")
    entered = shown()
    check(f"{short}: Enter adds no line to what a section holds, and the focus stays (#2011)", entered["value"] == "Qui fait quoi" and entered["focused"], entered)
    # Pasted: the text and the event a paste gives the field, the caret after it, between two words already there.
    pasted = browser.execute_script(
        "const f = document.getElementById(arguments[0]); f.focus(); f.setRangeText('un\\ndeux\\n  trois', 4, 8, 'end');"
        " f.dispatchEvent(new InputEvent('input', {inputType: 'insertFromPaste', bubbles: true})); return [f.value, f.selectionStart]", at)
    check(f"{short}: a text pasted on several lines is laid on one, a space for each break, the caret after it (#2011)",
          pasted == ["Qui un deux trois quoi", 17], pasted)
    emptied()
    field.send_keys(before)


def formats_managed(now: dt.datetime) -> None:
    """DV. D130, criteria 2 to 6: Settings' « Formats » lists the six built in and a person's own in « Refaire… »'s order,
    the default marked, a hidden one said; none of one's own, one line says what a format is and offers to make one;
    a format made, duplicated, renamed, changed, deleted after a confirmation, hidden, shown again, made the default,
    « Refaire… » offering the result at once; a refused field said under it, what was typed kept; the note on judging
    a person; axe, the keyboard and the layout audit in both languages and both themes. Each card its thumbnail drawn
    from the format's own sections (D218 7b)."""
    print("DV. Settings' « Formats »: listed, made, duplicated, changed, deleted, hidden, the default; refused fields; axe and keys (D130)")
    meetings = WORK / "formats-managed"
    meeting = meetings / "2026-12-18_09-00"
    session(meeting, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    # Minutes made, and a way to make them: « Refaire… » is offered for the minutes only then (as in formats_redone).
    (meeting / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-12-18T10:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
        "## 1.\n\nLe point.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    kept = 'reminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "m"\nformats_hidden = ["interview"]\n'
    focused = "return document.activeElement?.id ?? null"
    offered = ("const p = document.getElementById('redo-format');"
               " return p ? [...p.options].map((o) => [o.value, o.textContent, o.selected]) : []")
    editor = lambda browser: browser.execute_script(FORMAT_EDITOR)
    cards = lambda browser: browser.execute_script(FORMAT_CARDS)
    settings_file = lambda window: window.file.read_text()
    wrong = "const w = document.getElementById('formats-wrong'); return w && !w.hidden ? w.textContent : null"

    def shown(browser):
        browser.execute_script("location.hash = '#/settings/after'")
        wait_for(browser, lambda b: b.execute_script(FORMAT_CARDS), 10)

    def saved(browser, then):
        press(browser, "format-save")
        return wait_for(browser, lambda b: b.execute_script(FORMAT_EDITOR) is None and then(b), 5)

    def typed(browser, element_id, text):
        field = browser.find_element(By.ID, element_id)
        field.clear()
        if text:
            field.send_keys(text)

    window = Window(meetings, "fr_FR.UTF-8", kept)
    with window as browser:
        browser.set_window_size(1100, 900)
        shown(browser)
        listed = cards(browser)
        standard = ["Points saillants", "Actions", "Points clés"]
        check("D130 c2: « Formats » lists the built-in ones in « Refaire… »'s order, interview hidden, Standard the default by its chip;"
              " each card's thumbnail its own sections' titles, hidden from a screen reader; its ⋯ named after it",
              listed and [c[:4] for c in listed] == [["built", s, n, s == "general"] for s, n in (
                  ("general", "Standard"), ("one_to_one", "Point individuel"), ("stand_up", "Point d’équipe"),
                  ("client_call", "Appel client"), ("project_review", "Revue de projet"))]
              and listed[0][4] == standard and listed[2][4] == ["Avancées", "Blocages", "Actions"]
              and all(c[5] == "true" and c[6] == f"Plus d’actions pour {c[2]}" for c in listed), listed)
        # Each thumbnail as a page seen in part: every section title it shows whole in its height, never squeezed
        # (the six sections a format may have cut at the page's bottom); the default's chip clear of the title bar.
        drawn = browser.execute_script(
            "return [...document.querySelectorAll('#formats .format-page')].map((p) => { const b = p.getBoundingClientRect().bottom;"
            " const squeezed = [...p.querySelectorAll('.format-page-section')].filter((t) => t.getBoundingClientRect().top < b"
            " && t.getBoundingClientRect().height < t.scrollHeight).map((t) => t.textContent);"
            " const chip = p.parentElement.querySelector('.format-default')?.getBoundingClientRect();"
            " const bar = p.querySelector('.format-page-bar.title').getBoundingClientRect();"
            " const over = !!chip && chip.left < bar.right && chip.right > bar.left && chip.top < bar.bottom && chip.bottom > bar.top;"
            " return [p.closest('[data-structure]')?.dataset.structure, squeezed, over]; })")
        check("D130 c2: each thumbnail shows its section titles whole, never squeezed, and the default's chip clear of its title bar",
              drawn and all(not squeezed and not over for _, squeezed, over in drawn), drawn)
        # The space above each group's title, from what stands before it, and under it, to its cards: a title reads with its own.
        spaces = browser.execute_script(
            "return [...document.querySelectorAll('#formats .formats-group')].map((g) => { const h = g.querySelector('h3').getBoundingClientRect();"
            " const before = (g.previousElementSibling ?? document.querySelector('#formats > .says')).getBoundingClientRect();"
            " return [g.dataset.group, Math.round(h.top - before.bottom), Math.round(g.querySelector('.format-track').getBoundingClientRect().top - h.bottom)]; })")
        check("a clear space before each group's title, « Intégrés » as « Les vôtres »: 16 px at least, and more than under it (D201, D289)",
              [group for group, *_ in spaces] == ["own", "built"] and all(above >= 16 and above > under for _, above, under in spaces), spaces)
        hidden = browser.execute_script("const h = document.getElementById('formats-hidden'); return h && !h.hidden"
                                        " ? [h.textContent, [...h.querySelectorAll('button')].map((b) => b.id)] : null")
        check("D130 c2: the hidden built-in one said as hidden, with its « Afficher »",
              hidden and "Masqués, non proposés sur les réunions" in hidden[0] and hidden[1] == ["format-show-interview"], hidden)
        none = browser.execute_script("const n = document.getElementById('format-new'); return n ? n.textContent : null")
        check("D130 c2: no format of one's own: « Nouveau format » says in one line what to start from",
              none == "Nouveau formatPart du format Standard. Ou dupliquez un format intégré ci-dessous.", none)
        menu = format_menu(browser, "general")
        check("D130 c3: the default built-in one's ⋯: Dupliquer alone — never « Masquer », never renamed, changed nor deleted",
              menu == ["format-duplicate-general"], menu)
        menu = format_menu(browser, "one_to_one")
        check("D130 c3: another built-in one's ⋯: Utiliser par défaut, Dupliquer, Masquer",
              menu == ["format-default-one_to_one", "format-duplicate-one_to_one", "format-hide-one_to_one"], menu)
        found = axe_violations(browser)
        check("D130 c5: « Formats » in French, light: no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
        # The section framed from its top: it comes under « Après un enregistrement »'s choices, below the window's first screen.
        frame = "document.getElementById('formats').scrollIntoView({block: 'start'})"
        browser.execute_script(frame)
        shot_themed(browser, "dv-formats-fr-light", "light")
        shot_themed(browser, "dv-formats-fr-dark", "dark")

        # Made: from Standard's sections; refused fields said under them, what was typed kept.
        browser.execute_script("document.getElementById('format-new').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        wait_for(browser, editor, 5)
        opened = editor(browser)
        check("D130 c3, c4: « Nouveau format » opens the editor by Enter on Standard's sections, its actions the 2nd; the name"
              " focused; « Ajouter une section (3 sur 6) »; the note on judging a person",
              opened and opened["name"] == "" and [s[0] for s in opened["sections"]] == standard
              and [s[2] for s in opened["sections"]] == [False, True, False] and opened["add"] == "Ajouter une section (3 sur 6)"
              and opened["focused"] == "format-name" and opened["judging_shown"]
              and opened["judging"] == "Un compte rendu dit ce qui a été dit, pas ce que vaut une personne. Une section qui juge"
                                       " quelqu’un («\u00a0Évaluation du candidat\u00a0») sera rédigée, mais relisez-la avant de la partager.",
              opened)
        found = axe_violations(browser)
        check("D130 c5: the editor in French, light: no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
        shot_themed(browser, "dv-editor-fr-light", "light")
        about_read_whole(browser, "fr", "Ce que contient la section 1")
        # The first section's ↑ and the last one's ↓ do nothing: they look it, as the app's other buttons (#2011).
        looks = browser.execute_script("return ['format-up-0', 'format-down-0', 'format-up-2', 'format-down-2'].map((id) => {"
                                       " const b = document.getElementById(id); const s = getComputedStyle(b); return [b.disabled, s.opacity, s.cursor]; })")
        off, on = [True, "0.45", "not-allowed"], [False, "1", "pointer"]
        check("an arrow that moves nothing looks inactive, as every inactive button, the others do not (#2011)", looks == [off, on, on, off], looks)
        press(browser, "format-save")
        wait_for(browser, lambda b: (editor(b) or {}).get("refused"), 3)
        refused = editor(browser)
        check("D130 c3: an empty name refused under its field, tied by aria-describedby, the focus on it",
              refused and refused["refused"] == [["format-name-refused", "Donnez un nom au format, en 40 caractères au plus."]]
              and refused["described"] == [["format-name", "format-name-refused"]] and refused["focused"] == "format-name", refused)
        typed(browser, "format-name", "Point client")
        typed(browser, "format-about-1", "")
        press(browser, "format-save")
        wait_for(browser, lambda b: (editor(b) or {}).get("refused", [[None]])[0][0] == "format-section-refused-1", 3)
        refused = editor(browser)
        check("D130 c3: an empty section refused under it, the empty field alone marked and focused, its valid title not (WCAG 3.3.1),"
              " the name typed kept",
              refused and refused["refused"] == [["format-section-refused-1", "Section 2\u00a0: donnez-lui un titre de 40 caractères au plus,"
                                                  " et dites ce qu’elle contient en une ligne de 200 caractères au plus."]]
              and refused["name"] == "Point client" and refused["focused"] == "format-about-1"
              and ["format-about-1", "format-section-refused-1"] in refused["described"]
              and not any(d[0] == "format-title-1" for d in refused["described"])
              and browser.execute_script("return document.getElementById('format-title-1').getAttribute('aria-invalid')") is None, refused)
        # The refusal on its section's sunken ground, in both themes: axe reads its words (1.4.3); the field's warning edge
        # against that ground, 3:1 at least, as axe does not measure it (1.4.11; ines on #1757).
        rgb = lambda text: [float(n) for n in re.findall(r"[\d.]+", text)[:3]]
        refusal_read = {}
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
            found = axe_violations(browser)
            edge, ground = browser.execute_script("return [getComputedStyle(document.getElementById('format-about-1')).borderTopColor,"
                                                  " getComputedStyle(document.querySelectorAll('.format-section')[1]).backgroundColor]")
            refusal_read[theme] = [found, round(contrast(rgb(edge), rgb(ground)), 2)]
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        check("D130 c5: a section refused, light and dark: no violation of axe's WCAG 2.2 A and AA rules, its field's warning edge"
              " at 3:1 at least on the section (WCAG 1.4.3, 1.4.11)",
              all(found == [] and ratio >= 3.0 for found, ratio in refusal_read.values()), refusal_read)
        shot_themed(browser, "dv-refused-fr-light", "light")
        shot_themed(browser, "dv-refused-fr-dark", "dark")
        typed(browser, "format-about-1", "Qui fait quoi, pour quand.")
        press(browser, "format-down-0")
        down_focus = browser.execute_script(focused)
        press(browser, "format-remove-2")
        moved = editor(browser)
        check("D130 c3: ↓ moves a section down, the focus on its ↓ moved with it, its actions mark with it; a section removed;"
              " « Ajouter » counts again",
              down_focus == "format-down-1" and moved and [s[0] for s in moved["sections"]] == ["Actions", "Points saillants"]
              and [s[2] for s in moved["sections"]] == [True, False] and moved["add"] == "Ajouter une section (2 sur 6)", [down_focus, moved])
        made = saved(browser, lambda b: any(c[1] == "point_client" for c in b.execute_script(FORMAT_CARDS) or []))
        listed = cards(browser)
        check("D130 c3: saved, the list follows: « Point client » first under « Les vôtres », its thumbnail its sections",
              made and listed and listed[0][:5] == ["own", "point_client", "Point client", False, ["Actions", "Points saillants"]], listed)
        written = settings_file(window)
        check("D130 c3: written to the settings file, its sections in their order, the actions the first",
              'name = "Point client"' in written and "actions = 0" in written
              and written.index('title = "Actions"') < written.index('title = "Points saillants"'), written)

        # Duplicated, built in: its copy « (copie) », its sections the built-in one's.
        format_menu(browser, "client_call", "duplicate")
        wait_for(browser, lambda b: any(c[2] == "Appel client (copie)" for c in b.execute_script(FORMAT_CARDS) or []), 5)
        copy = next((c for c in cards(browser) if c[2] == "Appel client (copie)"), None)
        check("D130 c3: a built-in one duplicated: « Appel client (copie) » among one's own, its sections the built-in one's",
              copy and copy[0] == "own" and copy[4] == ["Besoins", "Questions", "Prochaines étapes"], copy)

        # Changed and renamed: a name taken refused; then renamed, its structure kept.
        menu = format_menu(browser, "point_client", "edit")
        check("D130 c3: one's own ⋯: Modifier, Utiliser par défaut, Dupliquer, Supprimer…",
              menu == ["format-edit-point_client", "format-default-point_client", "format-duplicate-point_client", "format-delete-point_client"], menu)
        wait_for(browser, editor, 5)
        typed(browser, "format-name", "Appel client (copie)")
        press(browser, "format-save")
        wait_for(browser, lambda b: (editor(b) or {}).get("refused"), 3)
        refused = editor(browser)
        check("D130 c3: a name another of one's formats holds refused under the name, what was typed kept",
              refused and refused["refused"] == [["format-name-refused", "Un autre de vos formats s’appelle déjà «\u00a0Appel client (copie)\u00a0». Choisissez un autre nom."]]
              and refused["name"] == "Appel client (copie)", refused)
        typed(browser, "format-name", "Suivi client")
        typed(browser, "format-title-1", "Contexte")
        renamed = saved(browser, lambda b: any(c[2] == "Suivi client" for c in b.execute_script(FORMAT_CARDS) or []))
        mine = next((c for c in cards(browser) if c[1] == "point_client"), None)
        check("D130 c3: renamed and changed: « Suivi client », its structure kept, its sections changed",
              renamed and mine and mine[2] == "Suivi client" and mine[4] == ["Actions", "Contexte"], mine)

        # The default, then hidden and shown again.
        format_menu(browser, "point_client", "default")
        wait_for(browser, lambda b: [c[1] for c in b.execute_script(FORMAT_CARDS) or [] if c[3]] == ["point_client"], 5)
        chips = [c[1] for c in cards(browser) if c[3]]
        check("D130 c3: one's own made the default: its chip alone", chips == ["point_client"], chips)
        menu = format_menu(browser, "general", "hide")
        wait_for(browser, lambda b: b.find_elements(By.ID, "format-show-general"), 5)
        check("D130 c3: Standard no longer the default offers « Masquer », and hidden it is said so",
              "format-hide-general" in (menu or []) and not any(c[1] == "general" for c in cards(browser)), (menu, cards(browser)))
        press(browser, "format-show-interview")
        wait_for(browser, lambda b: any(c[1] == "interview" for c in b.execute_script(FORMAT_CARDS) or []), 5)
        check("D130 c3: a hidden one shown again by « Afficher »", any(c[1] == "interview" for c in cards(browser)), cards(browser))
        # What the shell holds, as Settings drawn again and « Refaire… » read it: the change, without a restart.
        held = browser.execute_async_script("const d = arguments[arguments.length - 1];"
                                            " window.__TAURI__.core.invoke('formats_offered').then((f) => d(f.map((o) => [o.structure, o.shown])))")
        check("D130 c3: the shell holds each change at once: `formats_offered` gives Interview shown, Standard hidden",
              ["interview", True] in held and ["general", False] in held, held)

        # Deleted after a confirmation: Escape cancels, « Annuler » focused; then deleted, the default the first offered.
        format_menu(browser, "point_client", "delete")
        asked = ("const d = [...document.querySelectorAll('dialog[open]')].find((d) => !d.classList.contains('format-editor'));"
                 " return d ? [d.querySelector('h2')?.textContent, d.querySelector('p')?.textContent, document.activeElement?.textContent] : null")
        wait_for(browser, lambda b: b.execute_script(asked), 3)
        question = browser.execute_script(asked)
        check("D130 c3, c5: delete asks first, « Annuler » focused, what the summaries keep and the next default said",
              question == ["Supprimer le format «\u00a0Suivi client\u00a0»\u202f?",
                           "Les comptes rendus déjà rédigés dans ce format restent tels quels. «\u00a0Point individuel\u00a0» devient le format par défaut.",
                           "Annuler"], question)
        found = axe_violations(browser)
        check("D130 c5: the confirmation in French: no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
        shot_themed(browser, "dv-delete-fr-light", "light")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        wait_for(browser, lambda b: b.execute_script(asked) is None, 3)
        check("D130 c5: Escape cancels: nothing deleted, the focus back on the ⋯",
              any(c[1] == "point_client" for c in cards(browser)) and browser.execute_script(focused) == "format-more-point_client",
              (cards(browser), browser.execute_script(focused)))
        format_menu(browser, "point_client", "delete")
        wait_for(browser, lambda b: b.execute_script(asked), 3)
        browser.execute_script("[...document.querySelectorAll('dialog[open] button.destructive')].pop()?.click()")
        wait_for(browser, lambda b: not any(c[1] == "point_client" for c in b.execute_script(FORMAT_CARDS) or []), 5)
        landed = wait_for(browser, lambda b: b.execute_script(focused) == "format-new", 3)
        chips = [c[1] for c in cards(browser) if c[3]]
        check("D130 c3: deleted after « Supprimer »: gone from the list and the file, the first offered the default, the focus on"
              " « Nouveau format » (WCAG 2.4.3)",
              landed and chips == ["one_to_one"] and "Suivi client" not in settings_file(window),
              (chips, browser.execute_script(focused), settings_file(window)))

        # Keyboard: the editor holds the focus, Escape closes it, the focus back on « Nouveau format ».
        browser.execute_script("document.getElementById('format-new').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        wait_for(browser, editor, 5)
        stops = []
        for _ in range(40):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            stops.append(browser.execute_script("return document.activeElement?.closest('dialog.format-editor') ? document.activeElement.id || 'in' : 'out'"))
        # Forty Tabs end on a section's icon button, its tooltip shown by the focus: the first Escape is the tooltip's
        # (WCAG 2.2 SC 1.4.13 Dismissible, #1576), the editor kept; the second closes the editor.
        tipped = ("const at = document.activeElement; const tip = at?.closest('.tipped')?.querySelector(':scope > .tooltip');"
                  " return [at?.id ?? null, !!tip && getComputedStyle(tip).visibility === 'visible', !!document.querySelector('dialog.format-editor[open]')]")
        before = browser.execute_script(tipped)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        wait_for(browser, lambda b: not b.execute_script(tipped)[1], 3)
        hushed = browser.execute_script(tipped)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        back = wait_for(browser, lambda b: editor(b) is None and b.execute_script(focused) == "format-new", 3)
        check("D130 c5: Tab goes round the editor's controls, never out (APG Dialog); a tooltip's Escape first, then Escape closes it, the focus back on « Nouveau format »",
              "out" not in stops and "format-save" in stops and "format-add" in stops
              and before[1:] == [True, True] and hushed == [before[0], False, True] and back,
              (stops, before, hushed, browser.execute_script(focused)))

        # « Refaire… » offers the result at once, no restart.
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        redo_open(browser, "minutes")
        wait_for(browser, lambda b: len(b.execute_script(offered)) >= 6, 5)
        listed = browser.execute_script(offered)
        check("D130 c3: « Refaire… » offers the result at once: Standard hidden, Entretien shown, the copy among them, Point individuel the default",
              [o[0] for o in listed] == ["one_to_one", "stand_up", "client_call", "interview", "project_review", "appel_client_copie"]
              and [o[0] for o in listed if o[2]] == ["one_to_one"], listed)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
    # English from what the French part left — the copy, Standard hidden, Interview shown —, the keys the window
    # writes itself left out.
    left = "\n".join(line for line in settings_file(window).splitlines() if not re.match(r"(sessions|window|welcomed)\s*=", line))

    # One's own named near the name's limit: its copy's name cut to hold it.
    long = "Quarterly review of the client accounts"
    window = Window(meetings, "en_US.UTF-8", left + f'\n\n[[formats]]\nstructure = "quarterly"\nname = "{long}"\nactions = 1\n'
                    'sections = [{ title = "Status", about = "Where each account stands" }, { title = "Next", about = "Who does what" }]\n')
    with window as browser:
        browser.set_window_size(1100, 900)
        shown(browser)
        listed = cards(browser)
        check("D130 c2: in English, the built-in ones by their English names, the copy among one's own",
              listed and [c[2] for c in listed] == ["Appel client (copie)", long, "One-to-one", "Stand-up", "Client call", "Interview", "Project review"], listed)
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
            found = axe_violations(browser)
            check(f"D130 c5: « Formats » in English, {theme}: no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            # Framed from its top, as in French: the driver's last click left the ⋯ against the window's edge.
            browser.execute_script(frame)
            shot_themed(browser, f"dv-formats-en-{theme}", theme)
            press(browser, "format-new")
            wait_for(browser, editor, 5)
            press(browser, "format-save")
            wait_for(browser, lambda b: (editor(b) or {}).get("refused"), 3)
            refused = editor(browser)
            check(f"D130 c3, c4: the editor in English, {theme}: the note, an empty name refused in English",
                  refused and refused["judging"].startswith("A summary says what was said, not what a person is worth.")
                  and refused["refused"] == [["format-name-refused", "Give the format a name, of 40 characters at most."]], refused)
            found = axe_violations(browser)
            check(f"D130 c5: the editor in English, {theme}: no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            shot_themed(browser, f"dv-editor-en-{theme}", theme)
            if theme == "light":
                about_read_whole(browser, "en", "What section 1 holds")
            press(browser, "format-cancel")
            wait_for(browser, lambda b: editor(b) is None, 3)
            format_menu(browser, "appel_client_copie", "delete")
            wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('dialog[open]')"), 3)
            found = axe_violations(browser)
            check(f"D130 c5: the confirmation in English, {theme}: no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            shot_themed(browser, f"dv-delete-en-{theme}", theme)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            wait_for(browser, lambda b: not b.execute_script("return !!document.querySelector('dialog[open]')"), 3)
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        # The editor's bounds (ines on #1757): Escape while a save is asked leaves the dialog, its answer still to come;
        # six sections at most offered; the last one never removed.
        press(browser, "format-new")
        wait_for(browser, editor, 5)
        kept_open = browser.execute_script(
            "const d = document.querySelector('dialog.format-editor'); document.getElementById('format-save').click();"
            " d.dispatchEvent(new Event('cancel', {cancelable: true})); return d.isConnected && d.open")
        wait_for(browser, lambda b: (editor(b) or {}).get("refused"), 3)
        check("D130 c5: Escape while a save is asked closes nothing: the dialog stays for its answer, here a refusal",
              kept_open and bool((editor(browser) or {}).get("refused")), kept_open)
        for _ in range(3):
            press(browser, "format-add")
        bounds = browser.execute_script("return [document.querySelectorAll('.format-section').length, document.getElementById('format-add').hidden]")
        check("D130 c3: six sections at most: the sixth added, « Add a section » no longer offered", bounds == [6, True], bounds)
        for _ in range(5):
            press(browser, "format-remove-0")
        bounds = browser.execute_script("return [document.querySelectorAll('.format-section').length, document.getElementById('format-remove-0').disabled]")
        check("D130 c3: one section at least: the last one's × disabled", bounds == [1, True], bounds)
        press(browser, "format-cancel")
        wait_for(browser, lambda b: editor(b) is None, 3)
        format_menu(browser, "quarterly", "duplicate")
        wait_for(browser, lambda b: len(b.execute_script(FORMAT_CARDS) or []) == len(listed) + 1, 5)
        before = {c[1] for c in listed}
        copy = next((c[2] for c in cards(browser) or [] if c[1] not in before), None)
        check("D130 c3: one's own named near the limit duplicated: its copy's name cut to the limit's 40 characters, « copy » whole, no refusal",
              copy == "Quarterly review of the client acco copy" and len(copy) == 40 and browser.execute_script(wrong) is None,
              (copy, browser.execute_script(wrong)))
