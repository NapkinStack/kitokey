"""The window's e2e: keys (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import itertools
import json
import shutil
import time
import wave
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, rings_in, shot, shot_themed
from e2e.page import PAGE_SETTLED, REDO_DIALOG, dialog_rounded, press, redo_closed, redo_open
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


# What acts, by a tag or a role: what CE reaches, marks and measures (WCAG 2.1.1, 2.5.8).
KEY_ACTING = ("a[href], button, input:not([type=hidden]), select, textarea, summary, [role=button], [role=link],"
              " [role=checkbox], [role=radio], [role=switch], [role=slider], [role=tab], [role=menuitem], [role=textbox]")


# Each node that acts marked once (`data-ce`), so that a stop and a control are told apart by their
# node, never by a name two may share (the team's rule, #958).
KEY_MARK = ("window.__ce ??= 0; for (const e of document.querySelectorAll(arguments[0]))"
            " if (!e.dataset.ce) e.dataset.ce = String(++window.__ce);")


# One Tab, or Shift+Tab, and what it reached: its mark, its focus seen — a ring drawn that differs from
# the same element's at rest, as two_panes measures it —, and whether any of it shows (WCAG 2.4.11): a
# point of its box, inside the window, where the element on top is it, inside it, or its label. WebKit
# reveals a text field's caret, and so scrolls to it, after the focus, a frame or several later (s106ceP,
# s106ce5): the stop is read at each frame until it shows, for a second at most — waited for as its
# event, bounded (tests.md §5); a stop a header keeps covering still fails. What was seen goes with it:
# its box, the window's height, what was on top at its centre.
# A radio's ring is read on the box that draws it — `.choice`, an engine or option card, a kind's tile (D157, S4: one
# ring per focus, the radio drawing none of its own), a setting's list on its pill (D162) —, its focus and its rest compared there; any other control, a
# card's « Détails » too, on itself.
KEY_STOP = (
    "const done = arguments[arguments.length - 1];"
    "const e = document.activeElement, n = e.closest('.choice') ?? ((e.type === 'radio' && e.closest('.engine-card, .option-card, .kinds .tile, .seg')) || (e.matches('select') && e.closest('.setting')) || e);"
    "if (e !== document.body && !e.dataset.ce) e.dataset.ce = 'late ' + String(++window.__ce);"
    "const mine = (h) => !!h && (h === e || n.contains(h) || h.contains(e) || [...(e.labels ?? [])].some((l) => l.contains(h)));"
    "const bounds = () => { const r = n.getBoundingClientRect(); return [r, Math.max(r.left, 0) + 1, Math.min(r.right, innerWidth) - 1,"
    " Math.max(r.top, 0) + 1, Math.min(r.bottom, innerHeight) - 1]; };"
    "const showing = () => { const [, x0, x1, y0, y1] = bounds(); return x0 <= x1 && y0 <= y1"
    " && [[x0, y0], [x1, y0], [x0, y1], [x1, y1], [(x0 + x1) / 2, (y0 + y1) / 2]].some(([x, y]) => mine(document.elementFromPoint(x, y))); };"
    "const until = performance.now() + 1000;"
    "const settle = () => requestAnimationFrame(() => (showing() || performance.now() > until ? measure() : settle()));"
    "const measure = () => {"
    "const [r, x0, x1, y0, y1] = bounds(), shows = showing();"
    "const top = document.elementFromPoint((x0 + x1) / 2, (y0 + y1) / 2);"
    "const seen = shows || [[r.top, r.bottom].map(Math.round), innerHeight, top ? top.id || `${top.tagName}.${top.className}` : null];"
    "const look = () => { const s = getComputedStyle(n); return [s.outlineStyle, s.outlineWidth, s.outlineColor, s.boxShadow,"
    " s.borderTopWidth, s.borderTopColor].join('|'); };"
    "const focused = look(); e.blur(); const rest = look(); e.focus({focusVisible: true, preventScroll: true});"
    # A field shows its focus by its border turned 2 px accent (D162's field family): a system select has no other mark,
    # WebKitGTK reading no inset shadow on it.
    "const s = getComputedStyle(n), drawn = (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) || s.boxShadow !== 'none'"
    " || (n.matches('input, select, textarea') && parseFloat(s.borderTopWidth) >= 2);"
    "done([e === document.body ? 'body' : e.dataset.ce, e.id || `${e.tagName}.${e.className}`,"
    " drawn && focused !== rest && document.activeElement === e, seen]); };"
    "settle();")


# Every control shown that acts, as [its mark, its name, its tabIndex, its group, whether it leads it].
# A group is WAI-ARIA APG's roving tabindex: members of one role under one parent, one at tabIndex 0,
# the others at -1, reached by the arrows from it — or radios of one name. What sits inside a member (a
# line's pencil) goes with it (D62).
KEY_CONTROLS = (
    # What a folded <details> holds is not rendered (HTML), its summary the stop (WAI-ARIA APG's Disclosure); WebKit's
    # ::details-content still gives it boxes.
    "const shown = (e) => e.getClientRects().length && getComputedStyle(e).visibility !== 'hidden' && !e.closest('[inert]') && !e.disabled"
    " && !e.closest('details:not([open]) > :not(summary)');"
    "const member = (e) => { const m = e.closest('[role]'); if (!m || !m.parentElement) return null;"
    " const kin = [...m.parentElement.children].filter((o) => o.getAttribute('role') === m.getAttribute('role'));"
    " return kin.length > 1 && kin.some((o) => o.tabIndex < 0) && kin.some((o) => o.tabIndex === 0) ? m : null; };"
    "const place = (p) => p.id ? `#${p.id}` : `${p.tagName}.${[...p.classList].join('.')}`;"
    "return [...document.querySelectorAll(arguments[0])].filter(shown).map((e) => {"
    " const m = e.type === 'radio' && e.name ? null : member(e);"
    # The meetings' list (D147): one Tab stop, its rows reached by ↑ ↓ (roving tabindex), with no role of its own.
    " const row = e.matches('#groups .session');"
    " const group = e.type === 'radio' && e.name ? `radio ${e.name}` : row ? 'session in #groups' : m ? `${m.getAttribute('role')} in ${place(m.parentElement)}` : null;"
    " return [e.dataset.ce, e.id || `${e.tagName}.${e.className}`, e.tabIndex, group, m === e || e.type === 'radio' || row]; })")


# A group is named by what survives a redraw — its radios' name, or its members' role and their parent's
# id or classes —: a radio chosen by an arrow can draw its section again (s106ce6). Its one Tab stop is
# found in the page as it is then — the radio checked, or the member at tabIndex 0 — and focused; none,
# null, said in the got rather than raised.
KEY_LEAD = ("const [kind, name] = arguments;"
            "const lead = kind === 'radio' ? document.querySelector(`input[type=radio][name='${CSS.escape(name)}']:checked`)"
            " ?? document.querySelector(`input[type=radio][name='${CSS.escape(name)}']`)"
            " : kind === 'session' ? document.querySelector('#groups .session[tabindex=\"0\"]')"
            " : [...document.querySelectorAll(`[role='${kind}']`)].find((m) => m.tabIndex === 0 && m.parentElement"
            " && (m.parentElement.id ? `#${m.parentElement.id}` : `${m.parentElement.tagName}.${[...m.parentElement.classList].join('.')}`) === name);"
            "if (!lead) return null; lead.focus(); lead.dataset.ce ??= 'late ' + String(++window.__ce); return lead.dataset.ce")


# From that stop, an arrow moves the focus to another of its group (APG): what has the focus then, its
# mark and its group, named as above.
KEY_ARROWED = ("const e = document.activeElement, m = e.closest('[role]'), p = m && m.parentElement;"
               "const place = (q) => q.id ? `#${q.id}` : `${q.tagName}.${[...q.classList].join('.')}`;"
               "return [e.dataset.ce ?? null, e.type === 'radio' && e.name ? `radio ${e.name}` : e.matches('#groups .session') ? 'session in #groups'"
               " : p ? `${m.getAttribute('role')} in ${place(p)}` : null]")


# WCAG 2.5.8, measured as its words have it: each target shown is 24 by 24 CSS px — a hundredth of a
# pixel left for the sub-pixel rounding —, or a circle of 24 px across, centred on its box, cuts no
# other target and no other small target's circle. A target in a sentence is the criterion's own
# exception: inline, in a block that holds text of its own besides the targets'. A radio or a box is the
# label or the `.choice` that takes its click. Those that fail, with their size.
KEY_TARGETS = (
    "const acting = arguments[0];"
    "const shown = (e) => e.getClientRects().length && getComputedStyle(e).visibility !== 'hidden' && !e.closest('[inert]') && !e.disabled;"
    "const boxOf = (e) => ['radio', 'checkbox'].includes(e.type) ? e.closest('.choice, label') ?? e : e;"
    "const inSentence = (e) => { if (getComputedStyle(e).display !== 'inline') return false;"
    " let b = e.parentElement; while (b && ['inline', 'contents'].includes(getComputedStyle(b).display)) b = b.parentElement;"
    " if (!b) return false; const walk = document.createTreeWalker(b, NodeFilter.SHOW_TEXT);"
    " for (let t = walk.nextNode(); t; t = walk.nextNode()) { const owner = t.parentElement.closest(acting);"
    " if ((!owner || !b.contains(owner)) && t.textContent.trim()) return true; } return false; };"
    "const targets = [...new Set([...document.querySelectorAll(acting)].filter(shown)"
    " .filter((e) => !inSentence(e)).map(boxOf))].map((e) => [e, e.getBoundingClientRect()]);"
    "const centre = (r) => [r.left + r.width / 2, r.top + r.height / 2];"
    "const small = targets.filter(([, r]) => r.width < 23.99 || r.height < 23.99);"
    "const near = (c, r) => Math.hypot(Math.max(r.left - c[0], 0, c[0] - r.right), Math.max(r.top - c[1], 0, c[1] - r.bottom));"
    "return small.filter(([e, r]) => { const c = centre(r);"
    " return targets.some(([o, q]) => o !== e && !o.contains(e) && !e.contains(o) && near(c, q) < 12)"
    " || small.some(([o, q]) => o !== e && Math.hypot(...centre(q).map((v, i) => v - c[i])) < 24); })"
    " .map(([e, r]) => [e.id || `${e.tagName}.${e.className}`, Math.round(r.width * 100) / 100, Math.round(r.height * 100) / 100])")


def keys_first_surfaces(now: dt.datetime) -> None:
    """CE. D106, criterion 2: what axe cannot judge, on the surfaces a buyer sees first — the list, a
    meeting's page (one it plays, and one it does not, each line then a stop of its own), Settings and the bar —, each language in each theme, the keyboard alone: each Tab
    stop shows its focus (WCAG 2.4.7); none is entirely hidden, by Tab or by Shift+Tab (2.4.11); every
    control is reached, a roving group by Tab to its one stop then an arrow to another — the transcript's
    lines, the meeting played (2.1.1); each target is 24 px or spaced (2.5.8): axe leaves its target-size
    to a person (s106cdT). 2.5.7 is held elsewhere: the shell has no drag, and a click on the drawing seeks (main())."""
    print("CE. the list, a meeting's page, Settings and the bar: by the keyboard alone the focus seen, never hidden, every control reached; targets of 24 px (D106)")
    dark = "return matchMedia('(prefers-color-scheme: dark)').matches"
    # A Whisper model besides « Auto »'s, as BY leaves one before CE in the whole run: Settings' cards to transcribe
    # are then a group of two, which the arrows must move through — never a radio alone (D122).
    models = WORK / "data" / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    if not (models / "ggml-small.bin").exists():
        (models / "ggml-small.bin").write_bytes(b"\0" * 16)
    # Each language in each theme: the words move what overflows or hides a stop, the theme the ring's colour.
    for (language, short), theme in itertools.product((("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")), ("light", "dark")):
        meetings = WORK / f"keys-{short}-{theme}"
        meeting = meetings / "2026-10-18_12-00"
        # A meeting it plays, as the player's scenarios make one: its lines are then one stop, the arrows
        # going to the others (WAI-ARIA APG's roving tabindex) — the group 2.1.1 must find reached.
        session(meeting, now - dt.timedelta(hours=1), 40 / 60, {})
        record = json.loads((meeting / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}}
        (meeting / "session.json").write_text(json.dumps(record))
        with wave.open(str(meeting / "local.wav"), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(2)
            made.setframerate(48000)
            made.writeframes(bytes(2 * 48000 * 40))
        (meeting / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
        # A transcript longer than the window: its page scrolls, so a stop could go under what stays.
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            + "".join(f'{{"type":"segment","speaker":"me","track":"local","start":{i}.0,"end":{i}.5,"text":"Ligne {i}."}}\n' for i in range(40))
            + '{"type":"complete","duration":40.0}\n')
        (meeting / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-18T13:00:00+02:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
        # An older meeting whose sound this version does not play: each line and its pencil is a Tab stop,
        # so Shift+Tab brings stops up to the window's top, where a header that stayed would cover them.
        unplayed = meetings / "2026-10-18_10-00"
        session(unplayed, now - dt.timedelta(hours=3), 60, {"local.wav": 1000})
        shutil.copy(meeting / "transcript.jsonl", unplayed / "transcript.jsonl")
        shutil.copy(meeting / "minutes.md", unplayed / "minutes.md")
        for small in (False, True):
            window = Window(meetings, language, "reminder = false\n", small=small)
            window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
            with window as browser:
                if small:
                    surfaces = (("the bar", None, lambda b: b.find_element(By.ID, "small-record").is_displayed()),)
                else:
                    browser.set_window_size(1100, 600)
                    # That meeting's page drawn, its lines there: not the page before it, which has lines too.
                    drawn_for = lambda name: lambda b: b.execute_script(
                        "const p = document.getElementById('meeting'); return !!p && p.dataset.name === arguments[0]"
                        " && p.querySelectorAll('.transcript .lines li').length > 0", name)
                    surfaces = (("the list", "#/", lambda b: b.find_element(By.ID, "list").is_displayed()),
                                ("a meeting's page", f"#/meeting/{meeting.name}", drawn_for(meeting.name)),
                                ("a meeting's page not played", f"#/meeting/{unplayed.name}", drawn_for(unplayed.name)),
                                # Settings in tabs (D123): each tab its surface, its address, its panel shown.
                                *((f"Settings, {key}", f"#/settings/{key}", lambda b, key=key: b.execute_script(
                                    "const p = document.getElementById(arguments[0]); return !!p && !p.hidden", f"settings-panel-{key}"))
                                  for key in ("recording", "listening", "after", "sharing", "storage", "general")))
                for what, address, drawn in surfaces:
                    if address:
                        browser.execute_script("location.hash = arguments[0]", address)
                    shown = wait_for(browser, drawn, 10) and browser.execute_script(dark) == (theme == "dark")
                    time.sleep(0.5)
                    browser.execute_script("document.activeElement.blur(); scrollTo(0, 0)")
                    browser.execute_script(KEY_MARK, KEY_ACTING)
                    forth, back = [], []
                    for _ in range(120):
                        ActionChains(browser).send_keys(Keys.TAB).perform()
                        stop = browser.execute_async_script(KEY_STOP)
                        if forth and stop[0] == forth[0][0] or stop[0] == "body":
                            break
                        forth.append(stop)
                    for _ in range(len(forth)):
                        ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
                        back.append(browser.execute_async_script(KEY_STOP))
                    reached = {mark for mark, _, _, _ in forth}
                    browser.execute_script(KEY_MARK, KEY_ACTING)
                    controls = browser.execute_script(KEY_CONTROLS, KEY_ACTING)
                    # A group counts once Tab reached one of it and an arrow, from its member reached, goes to another.
                    led = {group: mark for mark, _, _, group, leads in controls if group and leads and mark in reached}
                    unmoved, alone = [], []
                    for group in led:
                        kind, _, name = group.partition(" ")
                        # A radio alone in its group — Settings' « Auto » with no other engine to write (D122) — has no
                        # other to move to: Tab reached it, which is 2.1.1's; BY skips it the same way.
                        members = browser.execute_script("return document.querySelectorAll(`input[type=radio][name='${CSS.escape(arguments[0])}']`).length", name) if kind == "radio" else 0
                        if kind == "radio" and members < 2:
                            alone.append((group, members))
                            continue
                        lead = browser.execute_script(KEY_LEAD, kind, name.removeprefix("in "))
                        if lead is None:
                            unmoved.append((group, "its Tab stop gone from the page"))
                            continue
                        # A list of tabs in a row is moved through by → (WAI-ARIA APG's Tabs, horizontal), one in a column
                        # (D246), as any other group, by ↓.
                        flat = group.startswith("tab ") and browser.execute_script(
                            "return document.activeElement.closest('[role=tablist]').getAttribute('aria-orientation')") != "vertical"
                        ActionChains(browser).send_keys(Keys.ARROW_RIGHT if flat else Keys.ARROW_DOWN).perform()
                        to = browser.execute_script(KEY_ARROWED)
                        # The meetings' list (D147): ↓ from its last row goes nowhere, ↑ then; either opens that row's
                        # meeting, so the surface swept is asked for again, for the groups after it.
                        if group.startswith("session "):
                            if to[0] == lead:
                                ActionChains(browser).send_keys(Keys.ARROW_UP).perform()
                                to = browser.execute_script(KEY_ARROWED)
                            browser.execute_script("location.hash = arguments[0]", address or "#/")
                            if not wait_for(browser, drawn, 5):
                                unmoved.append((group, "the surface not drawn again"))
                            # Settled as the surface was before its sweep: its own test (#list shown) holds before the
                            # meeting page under it is drawn again, whose tabs the next group tries.
                            time.sleep(0.5)
                        if not (to[0] != lead and to[1] == group):
                            unmoved.append((group, to))
                        # The arrow chose the next tab, its panel in place of this surface's: the other way chooses this one back, so that
                        # the groups after it are tried on the surface swept (D123).
                        if group.startswith("tab "):
                            ActionChains(browser).send_keys(Keys.ARROW_LEFT if flat else Keys.ARROW_UP).perform()
                            if not wait_for(browser, drawn, 5):
                                unmoved.append((group, "the arrow back chose no tab"))
                    moving = {group for group in led if group not in {g for g, _ in unmoved}}
                    # A radio out of Tab's order keeps its tabIndex at 0: the browser leaves it out, the arrows
                    # reach it (HTML's radio group), so a radio is credited by its group whatever its tabIndex.
                    missed = sorted({name for mark, name, tab, group, _ in controls
                                     if mark not in reached and not (group in moving and (tab < 0 or group.startswith("radio ")))})
                    unseen = [name for _, name, seen, _ in forth if not seen]
                    hidden = [("Tab", name, part) for _, name, _, part in forth if part is not True] + [("Shift+Tab", name, part) for _, name, _, part in back if part is not True]
                    said = f"{short}, {theme}: {what}"
                    # Which roving groups were credited, said in a green run too: the verifier reads them there.
                    print(f"    {said}: {len(forth)} Tab stops; groups reached by Tab and an arrow: {sorted(set(moving) - {g for g, _ in alone})};"
                          f" radios alone, reached by Tab: {sorted(alone)}")
                    check(f"{said}, a radio group left without an arrow holds one radio alone (D122)", all(n == 1 for _, n in alone), alone)
                    check(f"{said}, each Tab stop shows its focus (WCAG 2.4.7, D106)", shown and forth and unseen == [], (len(forth), unseen))
                    check(f"{said}, no stop entirely hidden, by Tab or Shift+Tab (WCAG 2.4.11, D106)", shown and forth and hidden == [], hidden)
                    check(f"{said}, every control reached by the keyboard, a roving group by its arrows (WCAG 2.1.1, D106)",
                          shown and forth and missed == [] and unmoved == [] and (what != "a meeting's page" or led), (missed, unmoved, sorted(led)))
                    tight = browser.execute_script(KEY_TARGETS, KEY_ACTING)
                    check(f"{said}, each target 24 by 24 CSS px, or spaced as the criterion allows (WCAG 2.5.8, D106)", shown and tight == [], tight)


def keys_taught(now: dt.datetime) -> None:
    """CX. D128a, Kitokey by the keyboard: Ctrl+R records and stops, Ctrl+F reaches the page's search, Ctrl+, opens
    Settings, Ctrl+Maj+C copies the summary, Échap goes back, J and K the next and previous meeting, « ? » the sheet that
    lists them all, Ctrl+B's fold of the sidebar with them — a modal dialog, axe clean. Each said in its button's tooltip and to a screen reader
    (aria-keyshortcuts). None taken while a field has the focus. J, K and « ? », a single key each, turned off by
    Settings' « Raccourcis à une touche » (WCAG 2.2 SC 2.1.4), on by default; the Ctrl ones then still act."""
    print("CX. Kitokey by the keyboard: Ctrl+R, Ctrl+F, Ctrl+,, Ctrl+Maj+C, Échap, J, K and « ? »'s sheet; said in the tooltips; "
          "none taken in a field; the single keys turned off in Settings (D128, WCAG 2.1.4)")
    meetings = WORK / "keys"
    first, second = meetings / "2026-11-25_10-00", meetings / "2026-11-24_10-00"
    for folder, ago in ((first, 2), (second, 3)):
        session(folder, now - dt.timedelta(days=ago), 10, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
        (folder / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-11-25T10:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
    stand_in = ("window.__copied = []; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {"
                " writeText: (text) => (window.__copied.push(text), Promise.resolve()),"
                " write: async (items) => { for (const item of items) window.__copied.push(await (await item.getType('text/plain')).text()); }}})")
    hash_ = "return location.hash"
    focused = "const a = document.activeElement; return [a.id, a.tagName]"
    # The menu entry « Copier le compte rendu » and its keys, as the eye and a screen reader meet them.
    entry_seen = ("const e = document.getElementById('share-copy'), k = e?.querySelector('kbd');"
                  " return {keys: k?.textContent ?? null, shown: !!k && k.getClientRects().length > 0, hidden: k?.getAttribute('aria-hidden') ?? null,"
                  " aria: e?.getAttribute('aria-keyshortcuts') ?? null, words: e?.firstChild?.textContent ?? null}")
    # The menu within the window, each entry's words and keys within the entry: nothing past the window's right edge.
    fits = ("const m = document.getElementById('share-menu').getBoundingClientRect(), w = document.documentElement.clientWidth;"
            " const out = [...document.querySelectorAll('#share-menu .menu-item')].filter((i) => i.scrollWidth > i.clientWidth"
            "   || [...i.children].some((c) => c.getBoundingClientRect().right > i.getBoundingClientRect().right + 0.5)).map((i) => i.id);"
            " return {left: Math.round(m.left), right: Math.round(m.right), width: w, out}")

    def chord(browser, *keys: str) -> None:
        """Keys held then the last pressed, as a person does: Ctrl and Maj down, the key, then up."""
        actions = ActionChains(browser)
        for key in keys[:-1]:
            actions.key_down(key)
        actions.send_keys(keys[-1])
        for key in reversed(keys[:-1]):
            actions.key_up(key)
        actions.perform()
        time.sleep(0.3)

    def to_body(browser) -> None:
        """The focus on the page itself, as after a click on its empty part."""
        browser.execute_script("document.activeElement?.blur()")

    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    with window as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#groups .session"), 10)
        # Said where the gesture is: in the tooltip, and to a screen reader by aria-keyshortcuts.
        said = browser.execute_script(
            "const r = document.getElementById('record'), s = document.getElementById('settings-link');"
            " return [r.title, r.getAttribute('aria-keyshortcuts'), s.title, s.getAttribute('aria-keyshortcuts')]")
        check("« Enregistrer » and « Réglages » say their shortcut in their tooltip and to a screen reader",
              "Ctrl+R" in said[0] and said[1] == "Control+R" and "Ctrl+," in said[2] and said[3] == "Control+Comma", said)
        rows = browser.execute_script("return [...document.querySelectorAll('#groups .session')].map((r) => r.getAttribute('href'))")
        browser.execute_script("location.hash = arguments[0]", rows[0])
        wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes"), 10)
        copy = browser.execute_script("const tip = (e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/\\s+/g, ' ').trim() : null; }; const c = document.getElementById('copy-minutes'); return [tip(c) ?? '', c.getAttribute('aria-keyshortcuts'), c.hasAttribute('title')]")
        check("« Copier le compte rendu » says Ctrl+Maj+C in its tooltip and to a screen reader",
              "Ctrl+Maj+C" in copy[0] and copy[1] == "Control+Shift+C" and copy[2] is False, copy)
        # And in its menu entry, « Partager › Copier le compte rendu », as D128's first criterion asks: the keys at the
        # entry's end, shown; to a screen reader by aria-keyshortcuts, its name its words alone.
        press(browser, "share-open")
        wait_for(browser, lambda b: b.find_element(By.ID, "share-menu").is_displayed(), 5)
        entry = browser.execute_script(entry_seen)
        for theme in ("light", "dark"):
            shot_themed(browser, f"cx-share-keys-{theme}", theme)
        press(browser, "share-open")
        check("« Partager › Copier le compte rendu » shows Ctrl+Maj+C at its end and says it to a screen reader, its name its words (D128)",
              entry == {"keys": "Ctrl+Maj+C", "shown": True, "hidden": "true", "aria": "Control+Shift+C", "words": "Copier le compte rendu"},
              entry)
        # At the window's narrowest (420 px, its least width): the menu stays within the window, no entry clipped or
        # spilling past it, the keys included (WCAG 2.2 SC 1.4.10).
        browser.set_window_size(420, 600)
        wait_for(browser, lambda b: b.execute_script("return document.documentElement.clientWidth") <= 440, 3)
        press(browser, "share-open")
        wait_for(browser, lambda b: b.find_element(By.ID, "share-menu").is_displayed(), 5)
        got = browser.execute_script(fits)
        shot(browser, "cx-share-keys-narrow")
        press(browser, "share-open")
        browser.set_window_size(1100, 800)
        check("at the window's least width, « Partager »'s menu within the window, no entry clipped, its keys inside it",
              got["width"] <= 440 and got["left"] >= 0 and got["right"] <= got["width"] and got["out"] == [], got)
        # J and K: the next and the previous meeting of the list, as Gmail and Linear move.
        to_body(browser)
        chord(browser, "j")
        moved = wait_for(browser, lambda b: b.execute_script(hash_) == rows[1], 3)
        to_body(browser)
        chord(browser, "k")
        back = wait_for(browser, lambda b: b.execute_script(hash_) == rows[0], 3)
        check("J: the next meeting of the list; K: the one before", moved and back, browser.execute_script(hash_))
        # Caps lock on, J says « J »: the next meeting all the same (lina's reading of #1317).
        browser.execute_script("document.activeElement?.blur(); document.body.dispatchEvent(new KeyboardEvent('keydown', {key: 'J', code: 'KeyJ', bubbles: true}))")
        capped = wait_for(browser, lambda b: b.execute_script(hash_) == rows[1], 3)
        browser.execute_script("document.body.dispatchEvent(new KeyboardEvent('keydown', {key: 'K', code: 'KeyK', bubbles: true}))")
        check("caps lock on: J and K move all the same", capped and wait_for(browser, lambda b: b.execute_script(hash_) == rows[0], 3), browser.execute_script(hash_))
        # A key held down: its repeats act no more than once, and are still kept from the page (lina's reading of #1317).
        # J moved above, so a repeat that acted would show rows[1]; Ctrl+R repeated would start a recording.
        held = browser.execute_script(
            "document.activeElement?.blur();"
            " const kept = [{key: 'j', code: 'KeyJ'}, {key: 'r', code: 'KeyR', ctrlKey: true}]"
            "   .map((k) => !document.body.dispatchEvent(new KeyboardEvent('keydown', {...k, repeat: true, bubbles: true, cancelable: true})));"
            " return kept")
        time.sleep(0.5)
        after = browser.execute_script("return [location.hash, document.getElementById('record').classList.contains('live')]")
        check("a key held down: J and Ctrl+R repeated do nothing (the same meeting, no recording), their repeats kept from the page",
              held == [True, True] and after == [rows[0], False], [held, after])
        # Ctrl+Maj+C: the summary copied, « Copié » said where the button says it.
        browser.execute_script(stand_in)
        to_body(browser)
        chord(browser, Keys.CONTROL, Keys.SHIFT, "c")
        copied = wait_for(browser, lambda b: b.execute_script("return window.__copied.length") == 1, 3)
        check("Ctrl+Maj+C: the summary copied, as « Copier le compte rendu » copies it",
              copied and "Le budget est validé." in browser.execute_script("return window.__copied[0]"), browser.execute_script("return window.__copied"))
        # Ctrl+F: the page's own search, its field focused.
        to_body(browser)
        chord(browser, Keys.CONTROL, "f")
        check("Ctrl+F on a meeting: the focus in « Rechercher dans le texte »", browser.execute_script(focused)[0] == "search", browser.execute_script(focused))
        # In a field, no single key is taken: what is typed is typed. A Ctrl one acts from a field too (D147, keys_keep_place).
        for key in ("j", "?"):
            chord(browser, key)
        typed = browser.execute_script("return [document.getElementById('search').value, location.hash, !!document.getElementById('keys-sheet')]")
        check("in a field, J and « ? » are typed, the page stays", typed == ["j?", rows[0], False], typed)
        # Ctrl+R from that field: a recording starts, and Ctrl+R there again stops it (D147, K3: the Ctrl keys are the window's).
        live_ = "return document.getElementById('record').classList.contains('live')"
        chord(browser, Keys.CONTROL, "r")
        started = wait_for(browser, lambda b: b.execute_script(live_), 10)
        time.sleep(0.6)
        browser.execute_script("document.getElementById('search').focus()")
        chord(browser, Keys.CONTROL, "r")
        ended = wait_for(browser, lambda b: not b.execute_script(live_), 10)
        check("in a field, Ctrl+R records; Ctrl+R there again stops (D147)", started and ended,
              [started, ended, browser.execute_script("return document.activeElement?.id")])
        browser.execute_script("const f = document.getElementById('search'); f.value = ''; f.dispatchEvent(new Event('input'))")
        # Ctrl+, then Échap: Settings, and back where the user was.
        to_body(browser)
        chord(browser, Keys.CONTROL, ",")
        opened = wait_for(browser, lambda b: b.execute_script(hash_) == "#/settings", 3)
        to_body(browser)
        chord(browser, Keys.ESCAPE)
        check("Ctrl+, opens Settings; Échap goes back to the meeting", opened and wait_for(browser, lambda b: b.execute_script(hash_) == rows[0], 3),
              browser.execute_script(hash_))
        # On the list alone — a narrow window: a wide one shows the first meeting beside it (D61), and Ctrl+F then
        # searches that meeting's text —, Ctrl+F reaches the sidebar's search.
        browser.set_window_size(800, 800)
        browser.execute_script("location.hash = '#/'")
        alone = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').hidden"), 5)
        to_body(browser)
        chord(browser, Keys.CONTROL, "f")
        check("Ctrl+F on the list alone: the focus in the sidebar's « Chercher une réunion »", alone and browser.execute_script(focused)[0] == "find", browser.execute_script(focused))
        browser.set_window_size(1100, 800)
        # « ? »: the sheet, a modal dialog listing every shortcut; Échap closes it, the focus back where it was.
        to_body(browser)
        chord(browser, "?")
        sheet = ("const d = document.getElementById('keys-sheet'); return d && d.open ? {modal: d.matches(':modal'), title: d.getAttribute('aria-labelledby') &&"
                 " document.getElementById(d.getAttribute('aria-labelledby')).textContent, rows: [...d.querySelectorAll('tr')].map((r) => r.textContent.replace(/\\s+/g, ' ').trim()),"
                 " kbd: d.querySelectorAll('kbd').length} : null")
        shown = wait_for(browser, lambda b: b.execute_script(sheet) is not None, 3)
        got = browser.execute_script(sheet) or {}
        # Ctrl+K, the palette, joins the sheet with the palette itself (D128b): a shortcut listed acts.
        wanted = ("Ctrl+R", "Ctrl+K", "Ctrl+F", "Ctrl+,", "Ctrl+Maj+C", "Ctrl+B", "Échap", "J", "K", "?")
        check("« ? »: the sheet, a modal dialog named « Raccourcis clavier », each shortcut a row with its keys",
              shown and got.get("modal") and got.get("title") == "Raccourcis clavier" and all(any(w in r for r in got["rows"]) for w in wanted) and got["kbd"] >= len(wanted), got)
        violations = axe_violations(browser)
        check("the sheet: no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
        # A table of data has its headers (WCAG 2.2 SC 1.3.1; lina's reading of #1317): « Touche » and « Action ».
        heads = browser.execute_script("return [...document.querySelectorAll('#keys-sheet thead th[scope=col]')].map((t) => t.textContent)")
        check("the sheet's table: its two columns headed « Touche » and « Action »", heads == ["Touche", "Action"], heads)
        dialog_rounded(browser, "keys-sheet", ["button 1"], "the sheet")
        for theme in ("light", "dark"):
            shot_themed(browser, f"cx-sheet-fr-{theme}", theme)
        rings = rings_in(browser, "#keys-sheet")
        check("the sheet: every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
              rings["focused"] > 0 and rings["off"] == [], rings)
        chord(browser, Keys.ESCAPE)
        check("Échap closes the sheet", wait_for(browser, lambda b: b.execute_script(sheet) is None, 3), browser.execute_script(sheet))
        # Opened from a real element — the meeting's row, not the page —, Échap gives the focus back to it (APG modal
        # dialog; lina's reading of #1317: from the page itself there is nothing to give back).
        browser.execute_script("const r = [...document.querySelectorAll('#groups .session')].find((r) => r.getAttribute('href') === arguments[0]);"
                               " r.dataset.sheetFrom = 'yes'; r.focus()", rows[0])
        chord(browser, "?")
        reopened = wait_for(browser, lambda b: b.execute_script(sheet) is not None, 3)
        chord(browser, Keys.ESCAPE)
        wait_for(browser, lambda b: b.execute_script(sheet) is None, 3)
        returned = browser.execute_script("return [document.activeElement?.dataset.sheetFrom ?? null, document.activeElement?.tagName]")
        check("the sheet opened from the meeting's row: Échap gives the focus back to that row", reopened and returned[0] == "yes", [reopened, returned])
        # Ctrl+R: a recording starts; again, it stops.
        to_body(browser)
        chord(browser, Keys.CONTROL, "r")
        live = wait_for(browser, lambda b: b.execute_script("return document.getElementById('record').classList.contains('live')"), 10)
        time.sleep(0.6)
        to_body(browser)
        chord(browser, Keys.CONTROL, "r")
        stopped = wait_for(browser, lambda b: not b.execute_script("return document.getElementById('record').classList.contains('live')"), 10)
        check("Ctrl+R: a recording starts; Ctrl+R again: it stops", live and stopped)
        # Settings: « Raccourcis à une touche », on by default; off, J and « ? » act no more, Ctrl+, still does.
        browser.execute_script("location.hash = '#/settings'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "single-keys"), 10)
        switch = "const b = document.getElementById('single-keys'); return [b.checked, b.getAttribute('role'), b.closest('label')?.textContent ?? '']"
        got = browser.execute_script(switch)
        check("Settings offer « Raccourcis à une touche », a switch, on by default", got[0] is True and got[1] == "switch" and "Raccourcis à une touche" in got[2], got)
        browser.find_element(By.ID, "single-keys").click()
        kept = wait_for(browser, lambda b: "single_keys = false" in window.file.read_text(), 3)
        browser.execute_script("location.hash = arguments[0]", rows[0])
        wait_for(browser, lambda b: b.find_elements(By.ID, "copy-minutes"), 10)
        to_body(browser)
        chord(browser, "j")
        chord(browser, "?")
        still = browser.execute_script("return [location.hash, !!document.getElementById('keys-sheet')?.open]")
        to_body(browser)
        chord(browser, Keys.CONTROL, ",")
        ctrl = wait_for(browser, lambda b: b.execute_script(hash_) == "#/settings", 3)
        check("turned off: kept in the settings; J and « ? » act no more; Ctrl+, still opens Settings (WCAG 2.2 SC 2.1.4)",
              kept and still == [rows[0], False] and ctrl, [window.file.read_text(), still, browser.execute_script(hash_)])
    # In English, the keys as an English keyboard names them: Ctrl+Shift+C.
    with Window(meetings, "en_US.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#groups .session"), 10)
        browser.execute_script("location.hash = arguments[0]", browser.execute_script("return document.querySelector('#groups .session').getAttribute('href')"))
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        press(browser, "share-open")
        wait_for(browser, lambda b: b.find_element(By.ID, "share-menu").is_displayed(), 5)
        entry = browser.execute_script(entry_seen)
        press(browser, "share-open")
        check("in English, « Share › Copy summary » ends on Ctrl+Shift+C, said to a screen reader as Control+Shift+C",
              {k: entry[k] for k in ("keys", "shown", "hidden", "aria")} == {"keys": "Ctrl+Shift+C", "shown": True, "hidden": "true", "aria": "Control+Shift+C"},
              entry)


def keys_keep_place(now: dt.datetime) -> None:
    """D147. The keyboard never loses its place (audit 2026-12 UX, K1–K4): Échap back from a meeting puts the focus on
    that meeting's row, from Settings on the ⚙ link, never on the page (WCAG 2.2 SC 2.4.3; WAI-ARIA APG); « ? » puts
    it inside its sheet; Ctrl+, and Ctrl+K act from a text field, « ? », J and K typed there stay text (GNOME HIG: Ctrl
    shortcuts are the window's, single keys are not); the list is one Tab stop, its rows reached by the arrows
    (WAI-ARIA APG, roving tabindex), so that the meeting's title is as many Tabs away with 7 meetings as with 30."""
    print("D147. The keyboard keeps its place: Échap back to the row left, « ? »'s focus in its sheet, Ctrl keys from a field, the list one Tab stop")
    focused = ("const a = document.activeElement; return !a || a === document.body ? 'body'"
               " : a.id || (a.tagName.toLowerCase() + ':' + (a.getAttribute('href') || ''))")

    def chord(browser, *keys: str) -> None:
        actions = ActionChains(browser)
        for key in keys[:-1]:
            actions.key_down(key)
        actions.send_keys(keys[-1])
        for key in reversed(keys[:-1]):
            actions.key_up(key)
        actions.perform()
        time.sleep(0.3)

    def meetings(count: int) -> Path:
        folders = WORK / f"keep-place-{count}"
        for at in range(count):
            folder = folders / (now - dt.timedelta(days=at + 1)).strftime("%Y-%m-%d_10-00")
            session(folder, now - dt.timedelta(days=at + 1), 10, {"local.wav": 1000})
            (folder / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
        return folders

    def tabs_to_title(browser) -> int | None:
        """Tabs pressed from the sidebar's search until the meeting's title has the focus; None past 80."""
        browser.execute_script("document.getElementById('find').focus()")
        for count in range(1, 81):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            if browser.execute_script("return document.activeElement?.id") == "rename":
                return count
        return None

    def tab_into(browser, page: str) -> bool:
        for _ in range(40):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            if browser.execute_script("return !!document.activeElement?.closest(arguments[0])", page):
                return True
        return False

    counted = {}
    for count in (7, 30):
        with Window(meetings(count), "fr_FR.UTF-8", "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, "#groups .session")) == count, 10)
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 10)
            counted[count] = tabs_to_title(browser)
            if count == 30:
                continue
            rows = browser.execute_script("return [...document.querySelectorAll('#groups .session')].map((r) => r.getAttribute('href'))")
            # K1: a meeting opened by Entrée on its row, the focus into its page, Échap: back on that row.
            browser.execute_script("document.querySelector(`#groups .session[href=\"${arguments[0]}\"]`).focus()", rows[2])
            chord(browser, Keys.ENTER)
            opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == rows[2], 5)
            wait_for(browser, lambda b: b.find_elements(By.ID, "rename"), 10)
            inside = tab_into(browser, "#meeting")
            chord(browser, Keys.ESCAPE)
            wait_for(browser, lambda b: b.execute_script("return location.hash") != rows[2], 5)
            back = wait_for(browser, lambda b: b.execute_script(focused) == f"a:{rows[2]}", 5)
            # The row given the focus back is the list's one stop too (WAI-ARIA APG: the focused item of a roving
            # group holds tabindex 0), so that Tab then Maj+Tab come back to it.
            stop = browser.execute_script("return document.activeElement.tabIndex")
            check("K1: Entrée on a row, Tab into its page, Échap: the focus back on that row, never the page, the row the list's Tab stop",
                  opened and inside and back and stop == 0, [opened, inside, browser.execute_script(focused), stop])
            # From Settings: back on the ⚙ link that leads there.
            chord(browser, Keys.CONTROL, ",")
            wait_for(browser, lambda b: b.execute_script("return location.hash").startswith("#/settings"), 5)
            inside = tab_into(browser, "#settings")
            chord(browser, Keys.ESCAPE)
            back = wait_for(browser, lambda b: b.execute_script(focused) == "settings-link", 5)
            check("K1: from Settings, Échap: the focus on the ⚙ link", inside and back, [inside, browser.execute_script(focused)])
            # K2: « ? » from a row: the focus inside the sheet; Échap: back on that row.
            browser.execute_script("document.querySelector(`#groups .session[href=\"${arguments[0]}\"]`).focus()", rows[1])
            chord(browser, "?")
            shown = wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('dialog[open]')"), 3)
            within = browser.execute_script("const d = document.querySelector('dialog[open]'); return !!d && d.contains(document.activeElement) && document.activeElement !== d")
            chord(browser, Keys.ESCAPE)
            back = wait_for(browser, lambda b: b.execute_script(focused) == f"a:{rows[1]}", 3)
            check("K2: « ? »: the focus inside its sheet; Échap: back on the row that had it", shown and within and back,
                  [shown, within, browser.execute_script(focused)])
            # K3: from the sidebar's search, Ctrl+, opens Settings and Ctrl+K the palette; « ? », J and K stay text.
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('settings').hidden"), 5)
            browser.execute_script("document.getElementById('find').focus()")
            chord(browser, Keys.CONTROL, ",")
            settings = wait_for(browser, lambda b: b.execute_script("return location.hash").startswith("#/settings"), 3)
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('settings').hidden"), 5)
            browser.execute_script("document.getElementById('find').focus()")
            chord(browser, Keys.CONTROL, "k")
            palette = wait_for(browser, lambda b: b.execute_script("return !!document.getElementById('palette')?.open"), 3)
            chord(browser, Keys.ESCAPE)
            wait_for(browser, lambda b: not b.execute_script("return !!document.getElementById('palette')"), 3)
            browser.execute_script("document.getElementById('search').focus()")
            chord(browser, Keys.CONTROL, "k")
            from_page = wait_for(browser, lambda b: b.execute_script("return !!document.getElementById('palette')?.open"), 3)
            chord(browser, Keys.ESCAPE)
            wait_for(browser, lambda b: not b.execute_script("return !!document.getElementById('palette')"), 3)
            check("K3: from the sidebar's search, Ctrl+, opens Settings and Ctrl+K the palette; from the meeting's search, Ctrl+K too",
                  settings and palette and from_page, [settings, palette, from_page])
            hash_ = browser.execute_script("return location.hash")
            browser.execute_script("const f = document.getElementById('find'); f.value = ''; f.focus()")
            for key in ("?", "j", "k"):
                chord(browser, key)
            typed = browser.execute_script("return [document.getElementById('find').value, location.hash, !!document.querySelector('dialog[open]')]")
            check("K3: « ? », J and K typed in the search stay text", typed == ["?jk", hash_, False], typed)
            browser.execute_script("const f = document.getElementById('find'); f.value = ''; f.dispatchEvent(new Event('input'))")
            # K4: no row focused since the page was drawn, Tab from the search enters the list on the meeting shown,
            # not on the first row (WAI-ARIA APG, roving tabindex: the stop is the current item; Apple Mail's).
            browser.execute_script("document.getElementById('find').focus()")
            browser.execute_script("location.hash = arguments[0]", rows[2])
            wait_for(browser, lambda b: b.execute_script("return document.querySelector('#groups .session[aria-current=\"page\"]')?.getAttribute('href')") == rows[2], 5)
            browser.execute_script("document.getElementById('find').focus()")
            ActionChains(browser).send_keys(Keys.TAB).perform()
            entered = browser.execute_script(focused)
            check("K4: the meeting shown the third, Tab from the search: the focus on its row, not the first", entered == f"a:{rows[2]}", entered)
    check("K4: the meeting's title as many Tabs from the search with 7 meetings as with 30 (the list one stop)",
          counted[7] is not None and counted[7] == counted[30], counted)


def gestures_answer(now: dt.datetime) -> None:
    """AQ. Each gesture answers at once, its command stood in to take two seconds (D68)."""
    print("AQ. Démarrer and Arrêter answer before their command, a second click asks nothing; Refaire's dialog closes (D68; « Enregistré » is CY's)")
    meetings = WORK / "answering"
    written = meetings / "2026-10-28_09-00"
    session(written, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    (written / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
    (written / "minutes.md").write_text(
        "---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    slow = ("const real = window.__TAURI__.core; window.__asked = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'record'"
            " ? (window.__asked++, new Promise((done) => setTimeout(done, 2000)).then(() => real.invoke(asked, ...rest))) : real.invoke(asked, ...rest) };")
    said = lambda b: b.find_element(By.ID, "record-said").get_attribute("textContent")
    running = lambda b: b.execute_async_script("const d = arguments[arguments.length - 1]; window.__TAURI__.core.invoke('recording_now').then((n) => d(n.recording))")
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{written.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
        # Refaire's dialog (D121): Annuler, then Escape, each giving the focus back to « Refaire », nothing changed.
        before = (written / "minutes.md").read_text()
        for way in ("cancel", "escape"):
            redo_open(browser, "minutes")
            if way == "cancel":
                press(browser, "redo-dialog-cancel")
            else:
                browser.switch_to.active_element.send_keys(Keys.ESCAPE)
            closed = redo_closed(browser)
            check(f"Refaire's dialog closed by {way}: the focus back on the card's « Refaire… » (D160), nothing changed", closed
                  and browser.execute_script("return document.activeElement.id") == "minutes-redo" and (written / "minutes.md").read_text() == before,
                  (closed, browser.execute_script("return document.activeElement.outerHTML.slice(0, 80)")))
        redo_open(browser, "minutes")
        browser.execute_script("document.activeElement.blur()")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        check("Escape with the focus nowhere closes it too", redo_closed(browser))
        redo_open(browser, "transcription")
        browser.switch_to.active_element.send_keys(Keys.ESCAPE)
        check("the transcript's too, on its card's « Refaire… »", redo_closed(browser) and browser.execute_script("return document.activeElement.id") == "transcript-redo")
        # The setting's word, said by the window's toast: scenario CY (`toasts_said`).
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = '#/'")
        time.sleep(0.5)
        # The press that brings the window back: its list is read again under the finger, nothing in it changed. Asked for by
        # the press itself, never before it.
        browser.execute_script("window.addEventListener('mousedown', () => setTimeout(() => window.dispatchEvent(new Event('focus')), 200), { capture: true, once: true })")
        ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, f"#groups .session[href='#/meeting/{written.name}']")) \
            .click_and_hold().pause(1.2).release().perform()
        check("a meeting pressed in the list while it is read again: opened",
              wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{written.name}", 3), browser.execute_script("return location.hash"))
        browser.execute_script("location.hash = '#/'")
        time.sleep(0.5)
        # The same press on a page drawn whole, on a tab not chosen yet: the meeting's, then Settings'.
        for page, tabs in ((f"#/meeting/{written.name}", "meeting-tabs"), ("#/settings", "settings")):
            browser.execute_script("location.hash = arguments[0]", page)
            other = f"[id^='{tabs}-tab-'][aria-selected=false]"
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, other), 10)
            time.sleep(0.5)
            browser.execute_script("window.addEventListener('mousedown', () => setTimeout(() => window.dispatchEvent(new Event('focus')), 200), { capture: true, once: true })")
            tab = browser.find_element(By.CSS_SELECTOR, other)
            pressed = tab.get_attribute("id")
            ActionChains(browser).move_to_element(tab).click_and_hold().pause(1.2).release().perform()
            chosen = lambda b: b.execute_script("return document.getElementById(arguments[0])?.getAttribute('aria-selected')", pressed)
            check(f"a tab of {page.split('/')[1]} pressed while its page is read again: chosen", wait_for(browser, lambda b: chosen(b) == "true", 3), (pressed, chosen(browser)))
        browser.execute_script("location.hash = '#/'")
        time.sleep(0.5)
        # The real command, a double click: the second is the same press, and the button says so at once.
        browser.execute_script("const r = document.getElementById('record'); r.click(); setTimeout(() => r.click(), 200);")
        time.sleep(1)
        check("a double click: recording, and the button says it, not the stop that was not made",
              running(browser) and said(browser) == "Arrêter l’enregistrement", said(browser))
        time.sleep(0.6)
        browser.execute_script("document.getElementById('record').click()")
        # Stopped, the button waits on « Arrêt… » until the header is asked again, up to 1.5 s after the recording's end: pressed
        # before, it is off, and gives no click (e2e 52002665907).
        offered = lambda b: not running(b) and said(b) == "Enregistrer" and b.find_element(By.ID, "record").is_enabled()
        wait_for(browser, offered, 10)
        # Held for longer than the header takes to be asked again (1.5 s): WebKit gives no click when the words under the
        # finger are written again meanwhile, were they the same.
        held = lambda: ActionChains(browser).move_to_element(browser.find_element(By.ID, "record")).click_and_hold().pause(1.7).release().perform()
        held()
        started = wait_for(browser, running, 3)
        time.sleep(0.6)
        held()
        check("« Enregistrer » pressed while the header is read again: recording; « Arrêter » the same: stopped",
              [started, wait_for(browser, offered, 5)] == [True, True], (started, said(browser)))
        # A press that does nothing, as a start that failed: the button comes back as soon as it is answered.
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'record' ? Promise.resolve() : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        browser.execute_script("document.getElementById('record').click()")
        check("a start that did nothing: the button comes back", wait_for(browser, lambda b: said(b) == "Enregistrer", 1), said(browser))
        browser.execute_script("window.restore()")
        # Its command two seconds long: the header answers first.
        browser.execute_script(slow)
        browser.execute_script("const r = document.getElementById('record'); r.click(); r.click();")
        check("Démarrer: the button says its new state before the command answers, a second click asks nothing",
              said(browser) == "Arrêter l’enregistrement" and browser.execute_script("return window.__asked") == 1, said(browser))
        check("the recording did start, once", wait_for(browser, running, 8))
        time.sleep(1.5)
        browser.execute_script("const r = document.getElementById('record'); r.click(); r.click();")
        check("Arrêter: the same, the button waiting", said(browser) == "Arrêt…" and not browser.find_element(By.ID, "record").is_enabled()
              and browser.execute_script("return window.__asked") == 2, said(browser))
        check("the recording did stop, once", wait_for(browser, lambda b: not running(b), 15))
        check("ended, Démarrer again", wait_for(browser, lambda b: said(b) == "Enregistrer" and b.find_element(By.ID, "record").is_enabled(), 5), said(browser))
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True) as browser:
        browser.execute_script(slow)
        browser.execute_script("const r = document.getElementById('small-record'); r.click(); r.click();")
        start = browser.find_element(By.ID, "small-record")
        check("the bar's ●: at once, disabled, named « Démarrage… »", start.get_attribute("aria-label") == "Démarrage…" and not start.is_enabled()
              and browser.execute_script("return window.__asked") == 1, start.get_attribute("aria-label"))
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
        time.sleep(1)
        browser.execute_script("const r = document.getElementById('small-stop'); r.click(); r.click();")
        stop = browser.find_element(By.ID, "small-stop")
        check("its ■: the same", stop.get_attribute("aria-label") == "Arrêt…" and not stop.is_enabled() and browser.execute_script("return window.__asked") == 2, (stop.get_attribute("aria-label"), stop.is_enabled(), browser.execute_script("return window.__asked")))
        back = wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed() and b.find_element(By.ID, "small-record").is_enabled(), 15)
        check("at rest again, its ● back", back and browser.find_element(By.ID, "small-record").get_attribute("aria-label") == "Enregistrer")
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True) as browser:
        # A start the shell lets go later: true when first read, false after, no recording seen.
        browser.execute_script("const real = window.__TAURI__.core; let read = 0; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'record' ? Promise.resolve() : asked === 'header' ? Promise.resolve({ recording: read++ === 0, stopping: false, shortcut: null }) : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        browser.execute_script("document.getElementById('small-record').click()")
        late = wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_enabled() and b.find_element(By.ID, "small-record").get_attribute("aria-label") == "Enregistrer", 3)
        check("a start refused late: its ● comes back", late, browser.find_element(By.ID, "small-record").get_attribute("aria-label"))
        browser.execute_script("window.restore()")
        time.sleep(0.6)
        # Arrêter within the double press: it was not made, so the button is not stuck.
        browser.execute_script("document.getElementById('small-record').click()")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
        browser.execute_script("document.getElementById('small-stop').click()")
        again = wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_enabled() and b.find_element(By.ID, "small-stop").get_attribute("aria-label") == "Arrêter l’enregistrement", 3)
        if again:
            check("a stop taken for the same press: Arrêter comes back", True)
            time.sleep(0.6)
            press(browser, "small-stop")
        else:
            check("a stop past the double press: stopped", wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10))


def menus_answer_keys(now: dt.datetime) -> None:
    """KP. D178, the second keyboard probe (audit §8): on a meeting's page, « Partager ▾ » and « ⋯ » opened by Enter,
    the arrows move through their items, Home and End reach the first and the last, Escape closes the menu and the
    focus is back on its button (WAI-ARIA APG Menu Button); « Refaire… » opens a dialog — no « Refaire ▾ » menu exists,
    the coordinator's reading of 2026-12-13 —: Escape closes it, the focus back on it (APG Dialog). Settings: on a
    tab, the arrows give the next tab the focus and show its panel, Home and End the first and the last, Tab leaves the
    tab list for the panel (APG Tabs); axe with a menu open and on Settings."""
    print("KP. the keyboard probe: « Partager ▾ » and « ⋯ » menus, « Refaire… »'s dialog, Settings' tabs (D178)")
    focused = "const a = document.activeElement; return !a || a === document.body ? 'body' : a.id || a.tagName.toLowerCase()"
    meetings = WORK / "keys-menus"
    folder = meetings / "2026-11-24_23-30"
    session(folder, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    (folder / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"On envoie le devis jeudi."}\n'
        '{"type":"complete","duration":20.0}\n')
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v3\nmade: 2026-11-24T23:55:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis part.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")

    def key(browser, sent, want):
        ActionChains(browser).send_keys(sent).perform()
        wait_for(browser, lambda b: b.execute_script(focused) == want, 2)
        return browser.execute_script(focused)

    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.find_elements(By.ID, "more-open"), 10)
        wait_for(browser, lambda b: b.execute_async_script(PAGE_SETTLED), 15)
        for button, menu, name in (("share-open", "share-menu", "Partager ▾"), ("more-open", "more-menu", "⋯")):
            items_of = (f"const m = document.getElementById('{menu}'); return m && !m.hidden"
                        " ? [...m.querySelectorAll('[role=menuitem]')].filter((i) => i.getClientRects().length).map((i) => i.id) : null")
            browser.execute_script(f"document.getElementById('{button}').focus()")
            ActionChains(browser).send_keys(Keys.ENTER).perform()
            opened = wait_for(browser, lambda b: b.execute_script(items_of), 3)
            items = browser.execute_script(items_of) or ["?", "?"]
            trail = [browser.execute_script(focused)]
            trail.append(key(browser, Keys.ARROW_DOWN, items[1]))
            trail.append(key(browser, Keys.ARROW_UP, items[0]))
            trail.append(key(browser, Keys.END, items[-1]))
            trail.append(key(browser, Keys.HOME, items[0]))
            if name == "⋯":
                found = axe_violations(browser)
                check("D178 c1: « ⋯ » open, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            trail.append(key(browser, Keys.ESCAPE, button))
            closed = browser.execute_script(items_of) is None and browser.find_element(By.ID, button).get_attribute("aria-expanded") == "false"
            check(f"D178 c1: « {name} » opened by Enter: ↓ and ↑ move through its items, End the last, Home the first, Escape closes it, the focus back on it (APG Menu Button)",
                  opened and closed and trail == [items[0], items[1], items[0], items[-1], items[0], button], (items, trail, closed))
        redo = "minutes-redo"
        browser.execute_script(f"document.getElementById('{redo}').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        asked = wait_for(browser, lambda b: b.execute_script(REDO_DIALOG), 5)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        gone = wait_for(browser, lambda b: b.execute_script(REDO_DIALOG) is None and b.execute_script(focused) == redo, 3)
        check("D178 c1: « Refaire… » opens its dialog by Enter, Escape closes it, the focus back on « Refaire… » (APG Dialog)",
              asked and gone, browser.execute_script(focused))
        browser.execute_script("location.hash = '#/settings'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "settings-tab-recording"), 10)
        tabs = browser.execute_script("return [...document.querySelectorAll('#settings [role=tab]')].map((t) => t.id)")
        shown = ("return [...document.querySelectorAll('#settings [role=tabpanel]')].filter((p) => !p.hidden).map((p) => p.id)"
                 ".concat([...document.querySelectorAll('#settings [role=tab][aria-selected=true]')].map((t) => t.id))")
        # The way the list says it is laid out, and the way its first two tabs are drawn: the arrows follow it (D246).
        way = ("const l = document.querySelector('#settings [role=tablist]'), [a, b] = [...l.querySelectorAll('[role=tab]')].map((t) => t.getBoundingClientRect());"
               " return [l.getAttribute('aria-orientation'), b.top >= a.bottom ? 'vertical' : b.left >= a.right ? 'horizontal' : null]")
        wait_for(browser, lambda b: len(set(b.execute_script(way))) == 1, 5)
        said, drawn = browser.execute_script(way)
        on, back = (Keys.ARROW_DOWN, Keys.ARROW_UP) if said == "vertical" else (Keys.ARROW_RIGHT, Keys.ARROW_LEFT)
        browser.execute_script("document.getElementById('settings-tab-recording').focus()")
        trail = []
        for sent, at in ((on, 1), (back, 0), (Keys.END, -1), (Keys.HOME, 0)):
            want = tabs[at] if tabs else "?"
            got = key(browser, sent, want)
            trail.append([got, browser.execute_script(shown)])
        right = [[t, [t.replace("-tab-", "-panel-"), t]] for t in (tabs[1], tabs[0], tabs[-1], tabs[0])] if len(tabs) > 1 else None
        check("D178 c2: Settings' tabs: the arrows of the way they are drawn, ↓ and ↑ in a column, → and ← in a row, give the next tab the focus and"
              " show its panel, End the last, Home the first (APG Tabs)",
              said == drawn and trail == right, (said, drawn, tabs, trail))
        left = key(browser, Keys.TAB, "settings-panel-recording")
        check("D178 c2: Tab leaves the tab list for the panel shown", left == "settings-panel-recording", left)
        found = axe_violations(browser)
        check("D178 c2: Settings, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
