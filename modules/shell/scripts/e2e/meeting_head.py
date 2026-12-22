"""The window's e2e: meeting_head (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, padlock_not_alone, rings_in, shot_themed
from e2e.report import check, lines_seen
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


def meta_line_a_chip(now: dt.datetime) -> None:
    """MC. D160, criterion 1: each card's line of provenance a chip — this computer's a laptop, a service's a cloud
    and its host, with the model's name —, then the date, secondary and silent to a screen reader; the whole sentence the
    chip's name and its tooltip. Nothing in the line to focus, no list nor menu: the model is chosen in Refaire's
    dialog, D93's criterion 5 withdrawn (the decider, 2026-12-06). In French."""
    print("MC. each card's line a chip: a laptop or a cloud and its host, the model's name, the date after it (D160)")
    meetings = WORK / "meta-chips"
    away, here = meetings / "2026-10-13_12-00", meetings / "2026-10-14_12-00"
    for folder in (away, here):
        session(folder, now - dt.timedelta(hours=3), 10, {"local.wav": 1000})
    segment = '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n'
    (away / "transcript.jsonl").write_text('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"ggml-small.bin","language":"fr","context":null}\n'
                                           + segment + '{"type":"complete","duration":2.0,"made":"2026-10-13T12:15:00+02:00"}\n')
    (away / "minutes.md").write_text("---\ncontract: minutes/v4\nmade: 2026-10-13T12:21:00+02:00\nprovider: openrouter.ai\nmodel: claude-sonnet\ncontext: null\n---\n\n"
                                     "## Points saillants\n\nLoin.\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n")
    (here / "transcript.jsonl").write_text('{"type":"header","contract":"transcript/v1","engine":"api.groq.com","model":"whisper-large-v3","language":"fr","context":null}\n'
                                           + segment + '{"type":"complete","duration":2.0}\n')
    (here / "minutes.md").write_text("---\ncontract: minutes/v4\nmade: 2026-10-14T12:21:00+02:00\nprovider: local\nmodel: gemma3:1b\ncontext: null\n---\n\n"
                                     "## Points saillants\n\nIci.\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n")
    # Each card's line: what in it can be focused, what is a list or a menu; its chip — its role, laptop or cloud, its
    # icon, its words, its name, its tooltip —; its date — its words, in the line's secondary colour (the faint token
    # is under AA in the dark theme, look.rs), silent —; and anything of D93's lists left.
    meta = ("return [['#meeting .minutes .maker'], ['#meeting .made .maker']].map(([at]) => { const p = document.querySelector(at); if (!p) return null;"
            " const c = p.querySelector('.model-chip'), d = p.querySelector('.when');"
            " return [p.querySelectorAll('a[href], button, input, select, textarea, [tabindex]').length,"
            " p.querySelectorAll('[role=menu], [role=listbox], [role=combobox]').length,"
            " c && [c.getAttribute('role'), c.classList.contains('here') ? 'here' : c.classList.contains('service') ? 'service' : null,"
            # Which glyph it draws, by its paths (#1531, ines's m4): the cloud's or the laptop's, never one for the other.
            " (g => g && (['cloud', 'laptop'].find(k => ICONS[k].join('|') === [...g.querySelectorAll('path')].map(s => s.getAttribute('d')).join('|')) ?? 'other'))(c.querySelector('svg.glyph')),"
            " c.textContent, c.getAttribute('aria-label'), c.title],"
            " d && [d.textContent, getComputedStyle(d).color === getComputedStyle(p).color, d.getAttribute('aria-hidden')]]; })"
            ".concat([!!document.querySelector('.page-redo, .page-model, #page-minutes-do, #page-transcription-do')])")
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1920, 900)
        for folder, summary, heard in (
            # Each card: laptop or cloud, the chip's words, the sentence's lead, its date's start (none: no date), its tail.
            (away, ["service", "Claude Sonnet · openrouter.ai", "Compte rendu du ", "13 oct. à ", " · Claude Sonnet, via openrouter.ai"],
             ["here", "Whisper small", "Transcrit le ", "13 oct. à ", " · Whisper small"]),
            (here, ["here", "Gemma3 1b", "Compte rendu du ", "14 oct. à ", " · Gemma3 1b, sur cet ordinateur"],
             ["service", "whisper-large-v3 · api.groq.com", "Rédigé par whisper-large-v3, via api.groq.com", "", ""]),
        ):
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{folder.name}")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == folder.name
                     and len(b.find_elements(By.CSS_SELECTOR, "#meeting .maker")) == 2, 15)
            got = browser.execute_script(meta)
            lines = lines_seen(browser, "#meeting .maker")

            def chip(line, want):
                """A card's line as D160 draws it: nothing to focus, a chip of `want`, the whole sentence its name and
                tooltip; its date — the sentence's, after the lead — in the line's colour and silent, or none when the file says none."""
                if not line or not line[2]:
                    return False
                where, words, lead, day, tail = want
                role, drawn_where, glyph, drawn_words, name, tip = line[2]
                date = name[len(lead):].split(" · ")[0] if day else None
                return (line[:2] == [0, 0] and [role, drawn_where, glyph, drawn_words] == ["img", where, {"service": "cloud", "here": "laptop"}[where], words]
                        and name == tip and name.startswith(lead + day) and name.endswith(tail)
                        and (line[3] == [date, True, "true"] if day else line[3] is None))
            check(f"{folder.name}: the summary's line a chip — {summary[1]} —, nothing in it to focus nor a list, the date secondary and silent,"
                  " the whole sentence its name and tooltip (D160)", chip(got[0], summary), got[0])
            check(f"{folder.name}: the transcript's — {heard[1]} — the same way (D160)",
                  chip(got[1], heard), got[1])
            check(f"{folder.name}: no list nor button of D93's on the page; each line heard whole (D160)",
                  got[2] is False and any(line.startswith(summary[2] + summary[3]) and summary[4] in line for line in lines), [got[2], lines])


def meeting_actions_bar(now: dt.datetime) -> None:
    """MA. D121, criteria 1 and 6: a meeting's page holds one bar of actions — « Partager », « Agenda (n) » once a date
    is found, « Refaire » and « Plus » —, each its words and its icon, its accessible name beginning with its words
    (WCAG 2.5.3), before the cards in the focus order; « Plus » a menu button (WAI-ARIA APG), its last entry « Mettre
    à la corbeille », which asks in a dialog (D120's), « Annuler » focused, its confirm button destructive (PDR-0008),
    Escape keeping the meeting and the focus back on « Plus »; axe on the page, the menu and the dialog open; in
    French light and in English dark."""
    print("MA. a meeting's page: one bar of actions in words, « Plus » a menu, « Mettre à la corbeille » asked in a dialog (D121)")
    focused = "const a = document.activeElement; return !a || a === document.body ? 'body' : a.id || a.tagName.toLowerCase()"
    bar = ("const b = document.getElementById('meeting-actions'); if (!b) return null;"
           " return [...b.querySelectorAll(':scope > button, :scope > .tipped > button, :scope > .more > button, :scope > .more > .tipped > button')].filter((e) => !e.hidden).map((e) => ({id: e.id,"
           " words: e.querySelector('.words')?.textContent.trim() ?? '', count: e.querySelector('.count')?.textContent.trim() ?? '',"
           " name: (e.getAttribute('aria-labelledby') ? e.getAttribute('aria-labelledby').split(/\\s+/).map((i) => document.getElementById(i)?.textContent.trim() ?? '').join(' ') : null)"
           "  ?? e.getAttribute('aria-label') ?? e.textContent.trim(), icon: !!e.querySelector('svg'), popup: e.getAttribute('aria-haspopup'),"
           " expanded: e.getAttribute('aria-expanded')}))")
    menu = ("const m = document.getElementById('more-menu'); if (!m || m.hidden || !m.getClientRects().length) return null;"
            " return {role: m.getAttribute('role'), items: [...m.querySelectorAll('[role=menuitem]')].map((i) => [i.id, i.textContent.trim(), i.classList.contains('destructive')])}")
    dialog = ("const d = document.querySelector('dialog[open]'); if (!d) return null;"
              " return {title: d.querySelector('h2')?.textContent ?? '', says: d.querySelector('p')?.textContent ?? '', modal: d.matches(':modal'),"
              " confirm: [...d.querySelectorAll('button')].map((b) => [b.textContent.trim(), b.classList.contains('destructive')])}")
    meetings = WORK / "actions-bar"
    dated, plain = meetings / "2026-11-24_23-30", meetings / "2026-11-23_10-00"
    # Its audio alone: neither transcript nor summary to make again.
    bare = meetings / "2026-11-22_09-00"
    session(bare, now - dt.timedelta(days=3), 20, {"local.wav": 1000})
    for folder, started, actions in ((dated, now - dt.timedelta(days=1), "- Envoyer le devis — Inès — jeudi [00:04]\n- Rappeler Jiří — Marc — 12 décembre [00:10]\n"),
                                     (plain, now - dt.timedelta(days=2), "- Réserver la salle — Paul — bientôt\n")):
        session(folder, started, 20, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"Inès, tu envoies le devis jeudi ?"}\n'
            '{"type":"segment","speaker":"me","track":"local","start":10.0,"end":13.0,"text":"Marc rappelle Jiří le 12 décembre."}\n'
            '{"type":"complete","duration":20.0}\n')
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v3\nmade: 2026-11-24T23:55:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            f"## 1.\n\nLe devis part.\n\n## 2.\n\n{actions}\n## 3.\n\n- Rien\n")
    for language, theme, said in (
        ("fr_FR.UTF-8", "light", {"share": "Partager", "dates": "Agenda", "redo": "Refaire", "more": "Plus d’actions", "folder": "Ouvrir le dossier",
                                  "trash": "Mettre à la corbeille", "ask": "Mettre cette réunion à la corbeille ?", "holds": ["audio", "transcription", "compte rendu"],
                                  "restore": "restaurer", "cancel": "Annuler"}),
        ("en_US.UTF-8", "dark", {"share": "Share", "dates": "Calendar", "redo": "Redo", "more": "More actions", "folder": "Open folder",
                                 "trash": "Move to trash", "ask": "Move this meeting to the trash?", "holds": ["audio", "transcript", "summary"],
                                 "restore": "restore", "cancel": "Cancel"}),
    ):
        short = language[:2]
        window = Window(meetings, language, "reminder = false\n")
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            browser.set_window_size(1100, 800)
            browser.execute_script(f"location.hash = '#/meeting/{dated.name}'")
            drawn = wait_for(browser, lambda b: b.execute_script(bar), 10)
            got = browser.execute_script(bar) or []
            # The three, in their order (D144, criterion 2: the hybrid bar): « Partager ▾ » and « Agenda 2 » each its icon and
            # its words, « ⋯ » its icon alone, named « Plus d'actions »; the dates' count beside « Agenda »; no « Refaire »,
            # which each card carries (D160).
            check(f"{short}: one bar, « {said['share']} ▾ », « {said['dates']} 2 » an icon and words, « ⋯ » an icon alone named « {said['more']} », no « {said['redo']} » (D144 2, D160)",
                  drawn and [(b["id"], b["words"], b["count"], b["icon"]) for b in got]
                  == [("share-open", said["share"], "", True), ("dates-open", said["dates"], "2", True), ("more-open", "", "", True)]
                  and next((b for b in got if b["id"] == "more-open"), {}).get("name") == said["more"], got)
            # Each accessible name begins with its visible words, the count in it too (WCAG 2.5.3).
            check(f"{short}: each name begins with its visible words, the count in it (WCAG 2.5.3)",
                  bool(got) and all(b["name"].startswith(b["words"]) and b["count"] in b["name"] for b in got), [b["name"] for b in got])
            # At the window's own width, its four actions too (« Agenda » among them): the bar on the name's line, at its
            # right, as main() checks it (D89) — going under the name only where it does not fit (the audit of #1301). « On the
            # name's line »: the bar's box crosses the name's, whatever the header's height (D145 took « audio 1 ko » away from
            # under the name, and the bar, centred on a shorter header, sat 24 px above the name's top, its line still).
            beside = browser.execute_script(
                "const h = document.querySelector('#meeting h1'), o = document.getElementById('meeting-actions');"
                " return [innerWidth, o.getBoundingClientRect().top < h.getBoundingClientRect().bottom && o.getBoundingClientRect().bottom > h.getBoundingClientRect().top && o.getBoundingClientRect().left > h.getBoundingClientRect().right]")
            check(f"{short}: at the window's 1100 px, its four actions on the name's line, at its right (D89, D121)", beside[1] is True, beside)
            # A button that opens a menu of choices says so (v5): « Partager » a chevron after its words; « Plus » is its own
            # icon and has none (the coordinator's audit of #1301).
            chevrons = browser.execute_script(
                "return ['share-open', 'more-open'].map((id) => { const b = document.getElementById(id);"
                " const last = b?.lastElementChild; return !!last && last.matches('svg.glyph') && last.previousElementSibling?.matches('.words') === true; })")
            # « ⋯ » holds one glyph, its ellipsis, and no chevron beside it (D144b, ines' mutant mM1 on #1587).
            glyphs = browser.execute_script("return document.querySelectorAll('#more-open svg').length")
            check(f"{short}: « {said['share']} » a chevron after its words, « {said['more']} » none, its ellipsis its only glyph (v5)",
                  chevrons == [True, False] and glyphs == 1, [chevrons, glyphs])
            # Before the cards in the focus order, and no positive tabindex anywhere.
            order = browser.execute_script(
                "const b = document.getElementById('meeting-actions'), c = document.querySelector('#meeting .card');"
                " return [!!b && !!c && !!(b.compareDocumentPosition(c) & Node.DOCUMENT_POSITION_FOLLOWING),"
                " [...document.querySelectorAll('[tabindex]')].filter((e) => e.tabIndex > 0).length]")
            check(f"{short}: the bar before the cards in the focus order, no positive tabindex (D121)", order == [True, 0], order)
            # D144, criterion 2: the focus order is the sidebar, the page's header and its actions, the tabs, the content —
            # each tabbable control's place read in the order the keyboard meets them (no positive tabindex: the DOM's).
            browser.set_window_size(1100, 800)
            places = browser.execute_script(
                "const t = document.querySelector('#meeting [role=tablist]');"
                " return [...document.querySelectorAll('a[href], button, input, select, textarea, summary, [tabindex]')]"
                " .filter((e) => e.tabIndex >= 0 && !e.disabled && e.getClientRects().length && !e.closest('[hidden], [role=menu], dialog'))"
                " .map((e) => e.closest('#sidebar') ? 0 : !e.closest('#meeting') ? -1 : t && t.contains(e) ? 2"
                "  : t && (t.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_PRECEDING) ? 1 : t ? 3 : 1).filter((p) => p >= 0)")
            check(f"{short}: the focus order the sidebar, the header and its actions, the tabs, the content (D144 2)",
                  bool(places) and places == sorted(places) and {0, 1, 2, 3} <= set(places), places)
            # At 420 px the bar and the confidential switch hold on one line, their boxes' tops within 1 px (D144 2).
            browser.set_window_size(420, 800)
            browser.execute_script(f"location.hash = '#/meeting/{dated.name}'")
            LINE = ("const a = document.getElementById('meeting-actions'), p = document.getElementById('confidential-switch');"
                    " if (!a || !p || !a.getClientRects().length || !p.getClientRects().length) return null;"
                    " const tops = [...a.querySelectorAll(':scope > button, :scope > .more > button, :scope > .tipped > button, :scope .more .tipped > button')]"
                    " .filter((b) => b.getClientRects().length).map((b) => b.getBoundingClientRect().top);"
                    " return {tops: tops.concat([p.getBoundingClientRect().top]).map(Math.round), wide: document.documentElement.scrollWidth <= innerWidth}")
            lined = wait_for(browser, lambda b: (lambda q: bool(q) and max(q["tops"]) - min(q["tops"]) <= 1)(b.execute_script(LINE)), 5)
            check(f"{short}: 420 px, the bar and the confidential switch on one line, their tops within 1 px, nothing sideways (D144 2)",
                  lined and browser.execute_script(LINE)["wide"], browser.execute_script(LINE))
            found = axe_violations(browser)
            check(f"{short}, {theme}: 420 px, no violation of axe's WCAG 2.2 A and AA rules (D144 2)", found == [], found)
            shot_themed(browser, f"d144-bar-420-{short}-{theme}", theme)
            browser.set_window_size(1100, 800)
            browser.execute_script(f"location.hash = '#/meeting/{dated.name}'")
            wait_for(browser, lambda b: b.execute_script(bar), 10)
            padlock_not_alone(browser, f"{short}: off, 1100 px")
            # D172 2: off, the pill an icon button of the design system's, 32 px, --r-sm, named, D144's tooltip on hover.
            PILL = ("const p = document.getElementById('confidential-switch'), r = p.getBoundingClientRect(), s = getComputedStyle(p);"
                    " const t = p.closest('.tipped')?.querySelector(':scope > .tooltip'); const v = document.createElement('i');"
                    " v.style.borderRadius = 'var(--r-sm)'; document.body.append(v); const sm = getComputedStyle(v).borderTopLeftRadius; v.remove();"
                    " return {w: Math.round(r.width), h: Math.round(r.height), radius: s.borderTopLeftRadius, sm, name: p.textContent.trim(),"
                    " pressed: p.getAttribute('aria-pressed'), tip: t ? [getComputedStyle(t).visibility, t.textContent.trim()] : null}")
            ActionChains(browser).move_to_element(browser.find_element(By.ID, "confidential-switch")).perform()
            wait_for(browser, lambda b: ((b.execute_script(PILL) or {}).get("tip") or [""])[0] == "visible", 3)
            pill = browser.execute_script(PILL)
            check(f"{short}: off, the pill an icon button of 32 px with --r-sm, named by its word, D144's tooltip shown on hover (D172)",
                  pill["w"] == 32 and pill["h"] == 32 and pill["radius"] == pill["sm"] and pill["name"] and pill["pressed"] == "false"
                  and pill["tip"] and pill["tip"][0] == "visible" and pill["tip"][1], pill)
            ActionChains(browser).move_by_offset(0, 120).perform()
            # « Plus »: a menu button; Enter opens its menu, the focus on its first entry; « Mettre à la corbeille » last, destructive.
            browser.execute_script("document.getElementById('more-open')?.focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            opened = wait_for(browser, lambda b: b.execute_script(menu), 3)
            items = browser.execute_script(menu) or {}
            more = next((b for b in browser.execute_script(bar) or [] if b["id"] == "more-open"), {})
            check(f"{short}: « {said['more']} » a menu button, opened by Enter, « {said['trash']} » last, destructive, « {said['folder']} » in « Détails » now (WAI-ARIA APG, D121)",
                  opened and more.get("popup") == "menu" and more.get("expanded") == "true" and items.get("role") == "menu"
                  and said["folder"] not in [i[1] for i in items.get("items", [])]
                  and items["items"][-1][1:] == [said["trash"], True] and browser.execute_script(focused) == items["items"][0][0], [more, items, browser.execute_script(focused)])
            found = axe_violations(browser)
            check(f"{short}, {theme}: the menu open, no violation of axe's WCAG 2.2 A and AA rules (D121)", found == [], found)
            rings = rings_in(browser, "[role=menu]:not([hidden])", Keys.ARROW_DOWN)
            check(f"{short}, {theme}: the menu open, every item reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            # Escape closes it, the focus back on « Plus ».
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            closed = wait_for(browser, lambda b: b.execute_script(menu) is None and b.execute_script(focused) == "more-open", 3)
            check(f"{short}: Escape closes the menu, the focus back on « {said['more']} »", closed, browser.execute_script(focused))
            # « Mettre à la corbeille »: a modal dialog asks, says what goes and that it can be restored, « Annuler » focused, its confirm destructive.
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            ActionChains(browser).send_keys(Keys.END, Keys.ENTER).perform()
            asked = wait_for(browser, lambda b: b.execute_script(dialog), 3)
            got = browser.execute_script(dialog) or {}
            check(f"{short}: « {said['trash']} » asks in a modal dialog « {said['ask']} », says what goes and that it comes back, « {said['cancel']} » focused, its confirm destructive (PDR-0008, D121)",
                  asked and got.get("modal") and got.get("title", "").replace("\u202f", " ") == said["ask"] and all(w in got.get("says", "").lower() for w in said["holds"])
                  and said["restore"] in got.get("says", "").lower() and browser.execute_script("return document.activeElement?.textContent.trim()") == said["cancel"]
                  and [said["trash"], True] in got.get("confirm", []), [got, browser.execute_script("return document.activeElement?.textContent.trim()")])
            found = axe_violations(browser)
            check(f"{short}, {theme}: the dialog open, no violation of axe's WCAG 2.2 A and AA rules (D121)", found == [], found)
            # Shot for the eye against v5's screens: the bar under the dialog's scrim, the dialog asking.
            shot_themed(browser, f"ma-trash-asked-{short}-{theme}", theme)
            rings = rings_in(browser, "dialog[open]")
            check(f"{short}, {theme}: the dialog open, every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                  rings["focused"] > 0 and rings["off"] == [], rings)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            kept = wait_for(browser, lambda b: b.execute_script(dialog) is None and b.execute_script(focused) == "more-open", 3)
            check(f"{short}: Escape keeps the meeting, the focus back on « {said['more']} » (D121)", kept and dated.is_dir(), browser.execute_script(focused))
            # A meeting with no date found: no « Agenda » in the bar.
            browser.execute_script(f"location.hash = '#/meeting/{plain.name}'")
            redrawn = wait_for(browser, lambda b: [e["id"] for e in b.execute_script(bar) or []] == ["share-open", "more-open"], 10)
            check(f"{short}: no date found, no « {said['dates']} » in the bar (D121)", redrawn, browser.execute_script(bar))
            # Nothing to make again — its audio alone —: no « Refaire » at all, in the bar or on a card, never a button that
            # does nothing (D121's part 3b; D160). « Plus » stays: the meeting can still be named, opened, trashed.
            browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
            nothing = wait_for(browser, lambda b: b.execute_script("return document.querySelector('#meeting h1') && location.hash.endsWith('" + bare.name + "')")
                               and "more-open" in [e["id"] for e in b.execute_script(bar) or []], 10)
            ids = [e["id"] for e in browser.execute_script(bar) or []]
            check(f"{short}: its audio alone, nothing to make again: no « {said['redo']} » in the bar, « {said['more']} » still (D121)",
                  nothing and "more-open" in ids and browser.execute_script("return !document.querySelector('#redo-open, #minutes-redo, #transcript-redo')"), ids)


def meeting_icon_tooltips(now: dt.datetime) -> None:
    """IT. D144, criterion 3: every icon-only control of a meeting's page has an accessible name, and the design system's
    tooltip shows it on hover and on the keyboard's focus; Escape hides it, the focus kept; the pointer can move onto it;
    it stays, no time-out, while the pointer or the focus is on it (still shown 5 s later) (WCAG 2.2 SC 1.4.13); none
    keeps a native `title`. French light at 1100 px, English dark at 1920 px."""
    print("IT. a meeting's page: each icon-only control named, its name in the design system's tooltip on hover and focus, no native title (D144 3)")
    meetings = WORK / "icon-tips"
    folder = meetings / "2026-11-24_23-30"
    session(folder, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    (folder / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"Inès, tu envoies le devis jeudi ?"}\n'
        '{"type":"complete","duration":20.0}\n')
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v3\nmade: 2026-11-24T23:55:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis part.\n\n## 2.\n\n- Envoyer le devis — Inès — jeudi [00:04]\n\n## 3.\n\n- Rien\n")
    # Icon-only: no word of it drawn — a word clipped to nothing, or 1 px as a screen reader's, is not drawn.
    ICONS = ("const name = (e) => { const l = e.getAttribute('aria-labelledby');"
             "  const own = (x) => { if (!x) return ''; const c = x.cloneNode(true); c.querySelectorAll('[aria-hidden=true]').forEach((h) => h.remove()); return c.textContent.trim(); };"
             "  return (l ? l.split(/\\s+/).map((i) => own(document.getElementById(i))).join(' ') : e.getAttribute('aria-label') ?? '').trim(); };"
             " const drawn = (x) => { const c = getComputedStyle(x); return x.getBoundingClientRect().width > 1 && c.clipPath === 'none' && c.visibility === 'visible'"
             "  && !/rect\\(0/.test(c.clip); };"
             " const worded = (e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())"
             "  || [...e.querySelectorAll('*')].some((x) => !(x instanceof SVGElement) && [...x.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()) && drawn(x));"
             " return [...document.querySelectorAll('#meeting button, #meeting a[href], #meeting [role=button], #meeting summary')]"
             " .filter((e) => e.getClientRects().length && !e.closest('[hidden], [role=menu], .tooltip, dialog') && e.querySelector('svg') && !worded(e))"
             " .map((e, at) => { const h = e.parentElement?.classList.contains('tipped') ? e.parentElement : null, t = h?.querySelector(':scope > .tooltip');"
             "  if (!e.id) e.dataset.tipAt = at;"
             "  const said = (x) => { const c = x.cloneNode(true); c.querySelectorAll('[aria-hidden=true]').forEach((h) => h.remove()); return c.textContent.trim(); };  return {id: e.id, at, name: name(e), title: e.hasAttribute('title'), tip: t && t.getAttribute('role') === 'tooltip' ? said(t) : null,"
             "   shown: !!t && getComputedStyle(t).visibility === 'visible' && getComputedStyle(t).opacity !== '0', focused: document.activeElement === e}; })")
    pick = lambda c: (By.ID, c["id"]) if c["id"] else (By.CSS_SELECTOR, f"[data-tip-at='{c['at']}']")
    seen = lambda b, c: next((x for x in b.execute_script(ICONS) if (x["id"] or x["at"]) == (c["id"] or c["at"])), {})
    for language, theme, width in (("fr_FR.UTF-8", "light", 1100), ("en_US.UTF-8", "dark", 1920)):
        short = language[:2]
        window = Window(meetings, language, "reminder = false\n")
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            browser.set_window_size(width, 800)
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "more-open") and b.find_elements(By.ID, "play"), 10)
            controls = browser.execute_script(ICONS)
            check(f"{short}, {width} px: the page's icon-only controls found, « ⋯ » among them", any(c["id"] == "more-open" for c in controls),
                  [c["id"] or c["at"] for c in controls])
            check(f"{short}, {width} px: each icon-only control named, its name its tooltip's words, none a native title (D144 3)",
                  bool(controls) and all(c["name"] and c["tip"] == c["name"] and not c["title"] for c in controls), controls)
            # Its shortcut shown in its tooltip and kept out of its name: the name is the words alone (WCAG 2.5.3, D144b,
            # ines' mutant mT2 on #1587).
            copy = browser.execute_script(
                "const b = document.getElementById('copy-minutes'), l = b?.getAttribute('aria-labelledby'), t = l && document.getElementById(l);"
                " const k = t?.querySelector('.tip-keys'); return [k ? k.textContent.trim() : null, k?.getAttribute('aria-hidden') ?? null]")
            words_only = "Copier le compte rendu" if short == "fr" else "Copy summary"
            check(f"{short}, {width} px: « {words_only} » named by its words alone, its shortcut in its tooltip and out of its name (WCAG 2.5.3)",
                  next((c["name"] for c in controls if c["id"] == "copy-minutes"), None) == words_only
                  and bool(copy[0]) and copy[1] == "true", [copy, [c["name"] for c in controls if c["id"] == "copy-minutes"]])
            for control in controls:
                label = control["id"] or f"#{control['at']}"
                element_ = browser.find_element(*pick(control))
                browser.execute_script("document.activeElement?.blur()")
                ActionChains(browser).move_to_element(element_).perform()
                hovered = wait_for(browser, lambda b: seen(b, control).get("shown"), 2)
                ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()
                ActionChains(browser).send_keys(Keys.SHIFT).perform()
                browser.execute_script("arguments[0].focus()", element_)
                keyed = wait_for(browser, lambda b: seen(b, control).get("shown"), 0.5)
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                hushed = wait_for(browser, lambda b: not seen(b, control).get("shown"), 1)
                kept = seen(browser, control).get("focused")
                check(f"{short}, {width} px: « {control['name']} » ({label}): its tooltip on hover and on focus; Escape hides it, the focus kept (D144 3, WCAG 1.4.13)",
                      hovered and keyed and hushed and kept, [hovered, keyed, hushed, kept, seen(browser, control)])
            # Persistent (SC 1.4.13): the focus on the switch beside « ⋯ » — its tooltip wide, the one #1588 saw lying over
            # « ⋯ »'s —, its tooltip still shown 5 s later. One tooltip at a time (D207, #1588; GitHub Primer, MUI): the
            # pointer resting on « ⋯ », only « ⋯ »'s shows; hoverable, the pointer moved onto it, and 5 s later still the one
            # shown; Escape hides it, the focus kept on the switch (SC 1.4.13 Dismissible).
            more = next(c for c in controls if c["id"] == "more-open")
            alone = [more["id"] + "-tip"]
            other = next((c for c in controls if c["id"] == "confidential-switch"), None) \
                or next((c for c in reversed(controls) if c["id"] != "more-open"), None)
            TIPS = ("return [...document.querySelectorAll('.tooltip')].filter((t) => t.getClientRects().length"
                    " && getComputedStyle(t).visibility === 'visible' && getComputedStyle(t).opacity !== '0').map((t) => t.id)")
            browser.execute_script("document.activeElement?.blur()")
            ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()
            focused = []
            if other:
                ActionChains(browser).send_keys(Keys.SHIFT).perform()
                browser.execute_script("arguments[0].focus()", browser.find_element(*pick(other)))
                time.sleep(5)
                focused = browser.execute_script(TIPS)
            button = browser.find_element(By.ID, "more-open")
            ActionChains(browser).move_to_element(button).perform()
            wait_for(browser, lambda b: seen(b, more).get("shown"), 2)
            hovered = browser.execute_script(TIPS)
            tip = browser.execute_script("return document.getElementById('more-open').closest('.tipped')?.querySelector(':scope > .tooltip') ?? null")
            onto = False
            if tip is not None:
                ActionChains(browser).move_to_element_with_offset(button, 0, button.size["height"] // 2 + 2).perform()
                time.sleep(0.3)
                # The pointer moved where the tooltip is drawn, as a hand moves it: whatever lies on top there gets it — never
                # the driver's own move to the node, which raises on a tooltip another covers (i-l-d207-red-3911518).
                by = browser.execute_script("const b = arguments[0].getBoundingClientRect(), t = arguments[1].getBoundingClientRect();"
                                            " return [Math.round(t.x + t.width / 2 - b.x - b.width / 2), Math.round(t.y + t.height / 2 - b.y - b.height / 2)]",
                                            button, tip)
                ActionChains(browser).move_to_element_with_offset(button, by[0], by[1]).perform()
                time.sleep(0.3)
                onto = bool(seen(browser, more).get("shown"))
            time.sleep(5)
            later = browser.execute_script(TIPS)
            centre = browser.execute_script("const t = arguments[0]?.getBoundingClientRect(); return t ? [t.x + t.width / 2, t.y + t.height / 2] : null", tip)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            wait_for(browser, lambda b: not b.execute_script(TIPS), 1)
            escaped = browser.execute_script(TIPS)
            # Hidden, it lets a click through to what it lay over: what Escape is for (SC 1.4.13 Dismissible; #1766).
            through = bool(centre) and browser.execute_script(
                "const e = document.elementFromPoint(arguments[0], arguments[1]); return !!e && !e.closest('.tooltip')", *centre)
            # Dismissed, it stays so while the pointer moves within its control — from the tooltip back onto « ⋯ » —; only a
            # pointer coming from outside asks for it again (SC 1.4.13 Dismissible; ines on #1714). First the hand's own 1 px
            # on the tooltip it hid: the hover is read again there, at once — WebKit does it later by itself, sooner or later
            # by the load (#1755).
            ActionChains(browser).move_by_offset(1, 0).perform()
            ActionChains(browser).move_to_element(button).perform()
            time.sleep(0.3)
            ActionChains(browser).move_to_element_with_offset(button, 2, 2).perform()
            time.sleep(0.3)
            within = browser.execute_script(TIPS)
            # Dismissed, not lost: the pointer gone out of « ⋯ » and its tooltip's place, then back on « ⋯ », it shows again.
            ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()
            ActionChains(browser).move_to_element(button).perform()
            back = wait_for(browser, lambda b: b.execute_script(TIPS) == alone, 2)
            # Its own state: shown, the pointer on it, Escape, the hand's 1 px — its mouseleave falls inside the kept places
            # and lifts nothing —, then out straight from the tooltip's place, never back over « ⋯ »: only the move out can
            # lift the hush, and « ⋯ » shows it again (ines F1 on #1766).
            back2 = False
            if tip is not None:
                ActionChains(browser).move_to_element_with_offset(button, 0, button.size["height"] // 2 + 2).perform()
                ActionChains(browser).move_to_element_with_offset(button, by[0], by[1]).perform()
                wait_for(browser, lambda b: b.execute_script(TIPS) == alone and bool(seen(b, more).get("shown")), 2)
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                wait_for(browser, lambda b: not b.execute_script(TIPS), 1)
                ActionChains(browser).move_by_offset(1, 0).perform()
                ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()
                ActionChains(browser).move_to_element(button).perform()
                back2 = wait_for(browser, lambda b: b.execute_script(TIPS) == alone, 2)
            kept = bool(other) and bool(seen(browser, other).get("focused"))
            check(f"{short}, {width} px: the focus on « {other['name'] if other else '—'} », its tooltip alone shown 5 s later (WCAG 1.4.13)",
                  bool(other) and len(focused) == 1 and focused[0] != alone[0], focused)
            check(f"{short}, {width} px: the pointer on « ⋯ », its tooltip the only one shown, also once the pointer is on it and 5 s"
                  " later; Escape hides it, a click where it was reaching what lies under it, still hidden as the pointer moves within « ⋯ »,"
                  " shown again once it has left and come back, from « ⋯ » or straight from its tooltip's place, the focus kept"
                  " (D207, #1588, WCAG 1.4.13)",
                  hovered == alone and onto and later == alone and escaped == [] and through and within == [] and back and back2 and kept,
                  [hovered, onto, later, escaped, through, within, back, back2, kept])
            shot_themed(browser, f"d144-tips-{short}-{width}-{theme}", theme)
