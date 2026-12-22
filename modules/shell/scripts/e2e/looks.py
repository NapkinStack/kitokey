"""The window's e2e: looks (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import itertools
import json
import re
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import LESS_MOTION, MOVING, PRIMARIES, TOKEN_COLOUR, VIEW_PRIMARIES, WATCH_MOTION, axe_violations, rings_off, shot, shot_themed, tokens
from e2e.page import open_details, pane_lead, press, real_keys
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, asking_less_motion, session, wait_for


def sidebar_lead(browser) -> list[str]:
    """D206: the sidebar's primary as it should be drawn — « Démarrer » when the pane shows no primary of its own, else none."""
    return [] if pane_lead(browser) else ["record"]


def axe_first_surfaces(now: dt.datetime) -> None:
    """CD. D106, criterion 1: the surfaces a buyer sees first — the list, a meeting's page, Settings and the bar —
    in French light and English dark, pass axe-core's WCAG 2.2 A and AA rules: no violation. What axe cannot
    judge is held by checks of its own."""
    print("CD. the list, a meeting's page, Settings and the bar: no violation of axe-core's WCAG 2.2 A and AA rules (D106)")
    # Each language in each theme: axe's colour rules follow the theme, the words and `lang` the language.
    dark = "return matchMedia('(prefers-color-scheme: dark)').matches"
    for (language, short), theme in itertools.product((("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")), ("light", "dark")):
        meetings = WORK / f"axe-{short}-{theme}"
        meeting = meetings / "2026-10-18_12-00"
        session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"Bonjour."}\n{"type":"complete","duration":1.0}\n')
        (meeting / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-18T13:00:00+02:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Envoyer le devis — Inès — vendredi\n\n## 3.\n\n- Rien\n")
        for small in (False, True):
            window = Window(meetings, language, "reminder = false\n", small=small)
            # The system's look asked of GTK, as D98's checks ask it, light included: the run's desktop may show the other.
            window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
            with window as browser:
                themed = lambda b: b.execute_script(dark) == (theme == "dark")
                if small:
                    shown = wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10)
                    found = axe_violations(browser)
                    check(f"{short}, {theme}: the bar, no violation of axe's WCAG 2.2 A and AA rules (D106)",
                          shown and themed(browser) and found == [], (theme, browser.execute_script(dark), found))
                    continue
                pages = (("the list", "#/", lambda b: b.find_element(By.ID, "list").is_displayed()),
                         ("a meeting's page", f"#/meeting/{meeting.name}", lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .minutes .body h2")),
                         ("Settings", "#/settings", lambda b: b.find_element(By.ID, "reminder").is_displayed()))
                for what, address, drawn in pages:
                    browser.execute_script("location.hash = arguments[0]", address)
                    shown = wait_for(browser, drawn, 10)
                    time.sleep(0.5)
                    found = axe_violations(browser)
                    check(f"{short}, {theme}: {what}, no violation of axe's WCAG 2.2 A and AA rules (D106)",
                          shown and themed(browser) and found == [], (theme, browser.execute_script(dark), found))


# D120's gallery: each component and the states it is shown in (criterion 3).
GALLERY = {
    "button": ("primary", "secondary", "ghost", "icon", "destructive", "hover", "pressed", "focus", "disabled"),
    "banner": ("info", "private", "warning"),
    "dialog": ("confirm", "destructive"),
    "chip": ("neutral", "accent", "success", "private", "warning"),
    "option-card": ("rest", "checked", "focus"),
    "progress": ("running",),
    "toast": ("copied",),
}


def gallery_shown(now: dt.datetime) -> None:
    """CT. D120, criterion 3: the gallery (`#/gallery`, linked from nowhere) shows each component of
    `ui/components.css` in each of its states, in French and English, light and dark, at 420 and 1100 px;
    axe-core finds no violation of its WCAG 2.2 A and AA rules there. Its titles in Bricolage Grotesque, its
    words in the system's face; its dialog the platform's own, « Annuler » focused, Escape closing it."""
    print("CT. the design system's gallery: each component in each state, both languages and themes, no axe violation (D120)")
    dark = "return matchMedia('(prefers-color-scheme: dark)').matches"
    shown_in = ("return [...document.querySelectorAll('#gallery [data-component]')].filter((e) => e.getClientRects().length)"
                ".map((e) => e.dataset.component + ':' + e.dataset.state)")
    for (language, short), theme in itertools.product((("fr_FR.UTF-8", "fr"), ("en_US.UTF-8", "en")), ("light", "dark")):
        window = Window(WORK / f"gallery-{short}-{theme}", language, "reminder = false\n")
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            browser.set_window_size(1100, 800)
            browser.execute_script("location.hash = '#/gallery'")
            drawn = wait_for(browser, lambda b: b.find_element(By.ID, "gallery").is_displayed(), 10)
            check(f"{short}, {theme}: the gallery alone in the window", drawn and not browser.find_element(By.ID, "frame").is_displayed()
                  and browser.execute_script(dark) == (theme == "dark"), (drawn, browser.execute_script(dark)))
            shown = browser.execute_script(shown_in)
            wanted = [f"{component}:{state}" for component, states in GALLERY.items() for state in states]
            check(f"{short}, {theme}: each component in each of its states", all(one in shown for one in wanted),
                  sorted(set(wanted) - set(shown)))
            # A banner of the components is its own: window.css's `.banner` (#770's strip) gives it no margin.
            insets = browser.execute_script("return [...document.querySelectorAll('#gallery .banner')].map((b) =>"
                                            " Math.round(b.getBoundingClientRect().left - b.closest('.gallery-part').querySelector('h2').getBoundingClientRect().left))")
            check(f"{short}, {theme}: each banner aligned on its section's title", insets and set(insets) == {0}, insets)
            # The layout's height, not the drawn box's: a dialog enters at scale(.98) (`pop`, 320 ms), and its buttons
            # measured during it read 31 (#1619's attest, en dark).
            heights = browser.execute_script("return [...document.querySelectorAll('#gallery .button')].filter((e) => e.getClientRects().length)"
                                             ".map((e) => e.offsetHeight)")
            check(f"{short}, {theme}: each button 32 px high (D89)", heights and set(heights) == {32}, heights)
            faces = browser.execute_async_script(
                "const done = arguments[0]; document.fonts.ready.then(() => done(["
                "document.fonts.check('700 20px \"Bricolage Grotesque\"'),"
                "getComputedStyle(document.querySelector('#gallery h1')).fontFamily,"
                "getComputedStyle(document.querySelector('#gallery p')).fontFamily]))")
            # WebKit says a family without its quotes: the first one named, unquoted, is the face asked for.
            first = lambda family: family.split(",")[0].strip().strip('"')
            check(f"{short}, {theme}: the titles in Bricolage Grotesque, loaded; the words in the system's face",
                  faces[0] and first(faces[1]) == "Bricolage Grotesque" and "Bricolage" not in faces[2], faces)
            # The engine card (`engineCards()`, D122; `placeCards()`, D223): its three states, its groups side by side, each its own.
            states = browser.execute_script("return [...document.querySelectorAll('#gallery .engine-card')]"
                                            ".filter((e) => e.getClientRects().length).map((e) => e.dataset.state)")
            check(f"{short}, {theme}: the engine card ready, to download, to set up (D122, D219, D222)",
                  {"ready", "download", "setup"} <= set(states) and "install" not in states, states)
            # Each card's words in one column, the radio alone in its own: its state under its name, never beside the radio.
            off = browser.execute_script("return [...document.querySelectorAll('#gallery .engine-card')].map((c) =>"
                                         " Math.round(c.querySelector('.state').getBoundingClientRect().left - c.querySelector('.name').getBoundingClientRect().left))")
            check(f"{short}, {theme}: each engine card's state under its name", off and set(off) == {0}, off)
            # By its place in its group: two cards of one group may both be on this computer.
            chosen = ("return [...document.querySelectorAll('#gallery .engine-cards')].map((g) => {"
                      " const at = [...g.querySelectorAll('input[type=radio]')].findIndex((r) => r.checked); return at < 0 ? null : at; })")
            before = browser.execute_script(chosen)
            for group in (0, 1):
                browser.execute_script("const r = document.querySelectorAll('#gallery .engine-cards')[arguments[0]]"
                                       ".querySelectorAll('input[type=radio]'); r[r.length - 1].click()", group)
            after = browser.execute_script(chosen)
            check(f"{short}, {theme}: a card chosen in one group leaves the other groups' choice", len(before) >= 3
                  and after[0] != before[0] and after[1] != before[1] and after[0] is not None and after[2:] == before[2:], (before, after))
            # The dialog the platform draws (`<dialog>`, modal): « Annuler » focused, Escape closes it, the focus back.
            opener = browser.find_element(By.ID, "gallery-dialog-open")
            opener.click()
            opened = wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('dialog[open]')"), 5)
            focused = browser.execute_script("const e = document.activeElement; return [e.dataset.role, e.closest('dialog') !== null]")
            check(f"{short}, {theme}: the dialog opened modal, its cancel focused (PDR-0008)", opened and focused == ["cancel", True], (opened, focused))
            # WAI-ARIA APG's modal dialog: Tab and Shift+Tab go round its controls, never onto the dialog itself nor
            # out of it (ines, on main after #1298: one Tab stopped on the <dialog>).
            inside = ("const e = document.activeElement, d = document.querySelector('dialog[open]');"
                      " return [e.tagName, e.dataset.role ?? e.className, !!d && d.contains(e) && e !== d]")
            went = []
            for back in (False,) * 3 + (True,) * 3:
                keys = ActionChains(browser)
                (keys.key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT) if back else keys.send_keys(Keys.TAB)).perform()
                went.append(browser.execute_script(inside))
            check(f"{short}, {theme}: Tab and Shift+Tab stay on the dialog's buttons, round and round (APG)",
                  all(tag == "BUTTON" and held for tag, _, held in went), went)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            closed = wait_for(browser, lambda b: b.execute_script("return !document.querySelector('dialog[open]')"), 5)
            check(f"{short}, {theme}: Escape closes it, the focus back on what opened it",
                  closed and browser.execute_script("return document.activeElement.id") == "gallery-dialog-open",
                  (closed, browser.execute_script("return document.activeElement.id")))
            # D120 2b, D232. A toast says itself to a screen reader (`role=status`); a progress's steps are a list, each
            # named and its state in words; an option card a native radio in its label, one chosen; the engine card's
            # « Par défaut » and its state are chips.
            parts = browser.execute_script(
                "const g = document.getElementById('gallery');"
                "return [[...g.querySelectorAll('.toast')].map((t) => t.getAttribute('role')),"
                " [...g.querySelectorAll('.progress ol.steps > li.stage')].map((s) => [s.querySelector('.name')?.textContent ?? '', s.querySelector('.state')?.textContent ?? '']),"
                " [...g.querySelectorAll('.option-card')].map((c) => [!!c.closest('label') || c.tagName === 'LABEL', c.querySelector('input[type=radio]')?.checked ?? null]),"
                " [...g.querySelectorAll('.engine-card .default, .engine-card .state')].map((e) => e.classList.contains('chip'))]")
            toasts, stages, options, chips = parts
            check(f"{short}, {theme}: each toast a status (D120 2b)", toasts and set(toasts) == {"status"}, toasts)
            check(f"{short}, {theme}: each step of a progress named, its state in words (D232)", len(stages) >= 2
                  and all(name.strip() and state.strip() for name, state in stages), stages)
            check(f"{short}, {theme}: each option card a radio in its label, one chosen", len(options) >= 3
                  and all(label for label, _ in options) and [chosen for _, chosen in options].count(True) == 1, options)
            check(f"{short}, {theme}: the engine card's « Par défaut » and its state are chips", chips and all(chips), chips)
            # A card's radio reached by an arrow, as a keyboard sends it: its card ringed, the focus seen (WCAG 2.4.7,
            # #1313). WebKitGTK does not match `:focus-visible` there.
            # Where the focus is in its group (its radio's place), whether it is checked, and its card's outline.
            ringed = ("const a = document.activeElement, c = a.closest('.engine-card, .option-card'); if (!c) return null;"
                      " const g = [...a.closest('.engine-cards, .option-cards').querySelectorAll('input[type=radio]')];"
                      " const o = getComputedStyle(c); return [g.indexOf(a), a.checked, o.outlineStyle, parseFloat(o.outlineWidth)]")
            arrowed = []
            for group in ("#gallery .option-cards input:checked", "#gallery .engine-cards input:checked"):
                browser.execute_script("document.querySelector(arguments[0]).focus()", group)
                before = browser.execute_script(ringed)
                # → from any radio but the last, ← from the last: WebKitGTK's arrows stop at a group's ends.
                last = browser.execute_script(
                    "const a = document.activeElement, g = a.closest('.engine-cards, .option-cards'); return !!g && [...g.querySelectorAll('input[type=radio]')].at(-1) === a")
                there, back = ("ff51", "ff53") if last else ("ff53", "ff51")
                sent = real_keys(there)
                arrowed.append([sent, before, browser.execute_script(ringed)])
                real_keys(back)
            check(f"{short}, {theme}: a card's radio reached by an arrow shows its card's ring, 2 px at least (WCAG 2.4.7, #1313)",
                  all(sent and before and got and got[0] != before[0] and got[1] and got[2] == "solid" and got[3] >= 2
                      for sent, before, got in arrowed), arrowed)
            # D123's component (the design system's tabs): WAI-ARIA APG's Tabs, automatic activation. One list, named;
            # each tab its panel; the chosen one the only stop of Tab; ← → Home End move and choose, ← from the first
            # to the last; the panel next in Tab's order; the focus ring seen, an arrow's included (#1313).
            tabs = ("const l = document.querySelector('#gallery [role=tablist]'); if (!l) return null;"
                    " const t = [...l.querySelectorAll('[role=tab]')]; const a = document.activeElement;"
                    " return {named: !!(l.getAttribute('aria-label') || l.getAttribute('aria-labelledby')), count: t.length,"
                    " chosen: t.map((x) => x.getAttribute('aria-selected') === 'true'), stops: t.map((x) => x.tabIndex),"
                    " panels: t.map((x) => { const p = document.getElementById(x.getAttribute('aria-controls')); return !!p && p.getAttribute('role') === 'tabpanel'"
                    " && p.getAttribute('aria-labelledby') === x.id && p.hidden === (x.getAttribute('aria-selected') !== 'true'); }),"
                    " focus: t.indexOf(a), panel: a?.getAttribute('role') === 'tabpanel',"
                    " ring: t.includes(a) ? getComputedStyle(a).outlineStyle !== 'none' : null}")
            seen = browser.execute_script(tabs)
            check(f"{short}, {theme}: the tabs, a list named, each tab its panel, one chosen, the only stop of Tab (WAI-ARIA APG, D123)",
                  seen is not None and seen["named"] and seen["count"] >= 3 and seen["chosen"].count(True) == 1 and all(seen["panels"])
                  and sorted(seen["stops"]) == [-1] * (seen["count"] - 1) + [0], seen)
            walked = []
            if seen:
                browser.execute_script("document.querySelector('#gallery [role=tab][aria-selected=true]').focus()")
                for key in (Keys.ARROW_RIGHT, Keys.END, Keys.HOME, Keys.ARROW_LEFT):
                    ActionChains(browser).send_keys(key).perform()
                    got = browser.execute_script(tabs)
                    if key == Keys.ARROW_RIGHT:
                        # A tab reached by the keyboard, its ring as a person sees it (#1334's audit).
                        browser.execute_script("document.querySelector('#gallery [role=tablist]').scrollIntoView({block: 'center'})")
                        shot(browser, f"d123-tab-keyboard-{short}-{theme}")
                    walked.append([got["focus"], got["chosen"].index(True) if True in got["chosen"] else None, all(got["panels"]), got["ring"]])
                ActionChains(browser).send_keys(Keys.TAB).perform()
                walked.append(browser.execute_script(tabs)["panel"])
                browser.execute_script("document.querySelector('#gallery [role=tab]').click()")
            last = (seen or {}).get("count", 0) - 1
            check(f"{short}, {theme}: → the next tab chosen, End the last, Home the first, ← from the first the last, each panel shown, the ring seen; Tab to the panel (APG, D123)",
                  walked == [[1, 1, True, True], [last, last, True, True], [0, 0, True, True], [last, last, True, True], True], walked)
            found = axe_violations(browser)
            check(f"{short}, {theme}: no violation of axe's WCAG 2.2 A and AA rules (D120)", found == [], found)
            for width in (420, 1100):
                browser.set_window_size(width, 800)
                time.sleep(0.3)
                wide = browser.execute_script("return document.documentElement.scrollWidth <= innerWidth")
                check(f"{short}, {theme}: at {width} px nothing overflows", wide, browser.execute_script("return [document.documentElement.scrollWidth, innerWidth]"))
                # Each section brought to the top, one screenshot each: the window shows a part of the gallery at once.
                parts = browser.execute_script("return document.querySelectorAll('#gallery .gallery-part').length")
                for part in range(parts):
                    browser.execute_script("document.querySelectorAll('#gallery .gallery-part')[arguments[0]].scrollIntoView({block: 'start'})", part)
                    time.sleep(0.2)
                    shot(browser, f"ct-gallery-{part + 1}-{width}-{short}-{theme}")


EMPTY_READ = (TOKEN_COLOUR + "const e = document.getElementById('empty'); if (!e || e.hidden) return null;"
              " const s = e.querySelector('svg.empty-picture'), c = e.querySelector('.card'), t = document.getElementById('none');"
              " const tone = (v) => token(v, e);"
              " const edge = c.getBoundingClientRect();"
              " const box = (i) => { const b = document.getElementById(i); if (!b || !b.checkVisibility()) return null; const r = b.getBoundingClientRect();"
              "  return {top: Math.round(r.top), bottom: Math.round(r.bottom), left: Math.round(r.left), right: Math.round(r.right), cls: b.className,"
              "   clipped: b.scrollWidth > b.clientWidth + 1 || r.right > edge.right + 1 || r.left < edge.left - 1}; };"
              " const cols = s ? [...s.querySelectorAll('.es-col')] : [], k = s?.querySelector('.es-card .k');"
              " const record = document.getElementById('empty-record'), example = document.getElementById('empty-example');"
              " return {picture: !!s, hidden: s?.getAttribute('aria-hidden') ?? null, cols: cols.length,"
              "  twoVoices: cols.length > 0 && cols.every((g) => g.querySelectorAll('rect').length === 2),"
              "  fills: [...new Set(cols.flatMap((g) => [...g.querySelectorAll('rect')].map((r) => getComputedStyle(r).fill)))].sort(),"
              "  voices: [tone('--color-voice-you'), tone('--color-voice-others')].sort(), card: !!s?.querySelector('.es-card'),"
              "  k: k ? getComputedStyle(k).fill : null, accent: tone('--color-accent'),"
              "  region: e.tagName === 'SECTION' || e.getAttribute('role') === 'region', labelled: e.getAttribute('aria-labelledby'),"
              "  heading: t?.tagName ?? null, title: t?.textContent ?? null, sentence: document.getElementById('none-do').textContent,"
              "  record: box('empty-record'), example: box('empty-example'), keys: box('empty-keys'),"
              "  first: !!(record.compareDocumentPosition(example) & Node.DOCUMENT_POSITION_FOLLOWING) && record.tabIndex >= 0 && example.tabIndex >= 0,"
              "  keysOwn: document.getElementById('empty-keys')?.parentElement === c,"
              "  moving: s ? s.getAnimations({subtree: true}).length : null}")


def empty_pictured(now: dt.datetime) -> None:
    """D163. The empty pane says what Kitokey does in one picture: the two voices' bars become a page of minutes marked
    with the K (direction 1, mocks §10), a title that is the region's heading, one sentence, « Démarrer » primary and the
    example secondary side by side, the shortcut below; its motion once, none if less is asked (AdwStatusPage,
    ContentUnavailableView; D126's convention). The first run's ready pane has none (D218's board 7)."""
    print("D163. the empty pane: direction 1's picture, a heading, one sentence, two actions side by side, the shortcut below, motion once")
    meetings = WORK / "empty-pictured"
    meetings.mkdir()
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        drawn = wait_for(browser, lambda b: b.execute_script(EMPTY_READ), 10)
        early = browser.execute_script(EMPTY_READ) or {}
        reads = {}
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
            reads[theme] = browser.execute_script(EMPTY_READ) or {}
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        got = reads["light"]
        check("no meeting: the pane shows direction 1's picture, hidden from a screen reader (D163)",
              drawn and got.get("picture") and got.get("hidden") == "true", {k: got.get(k) for k in ("picture", "hidden")})
        wrong = [[theme, r.get("cols"), r.get("twoVoices"), r.get("fills"), r.get("voices"), r.get("card"), r.get("k"), r.get("accent")]
                 for theme, r in reads.items()
                 if not (r.get("cols", 0) >= 8 and r.get("twoVoices") and r.get("fills") == r.get("voices") and r.get("card") and r.get("k") == r.get("accent"))]
        check("its bars two voices, --color-voice-you and --color-voice-others, flowing into a minutes card whose K tile is --color-accent, light and dark (D163)",
              drawn and not wrong, wrong)
        check("the pane a region named by its title, a heading; one sentence under it (D163, AdwStatusPage)",
              got.get("region") and got.get("labelled") == "none" and got.get("heading") == "H1" and bool(got.get("title"))
              and len(re.findall(r"[.!?…](?:\s|$)", got.get("sentence") or "")) == 1,
              {k: got.get(k) for k in ("region", "labelled", "heading", "title", "sentence")})
        record, example, keys = got.get("record") or {}, got.get("example") or {}, got.get("keys") or {}
        check("« Démarrer » primary and the example secondary, side by side (± 1 px), the primary first in Tab, the shortcut below them (D163)",
              "primary" in record.get("cls", "") and "secondary" in example.get("cls", "") and "ghost" not in example.get("cls", "")
              and abs(record.get("top", -99) - example.get("top", 99)) <= 1 and example.get("left", 0) > record.get("right", 9999) - 1
              and got.get("first") and keys.get("top", -1) >= max(record.get("bottom", 9999), example.get("bottom", 9999))
              and got.get("keysOwn"),
              [record, example, keys, got.get("first"), got.get("keysOwn")])
        check("its motion seen as it is drawn (D163)", (early.get("moving") or 0) > 0, early.get("moving"))
        still = wait_for(browser, lambda b: (b.execute_script(EMPTY_READ) or {}).get("moving") == 0, 5)
        check("its motion run once, then none: getAnimations() on the picture empty (D163, D126's convention)", still, (browser.execute_script(EMPTY_READ) or {}).get("moving"))
        # The list drawn again, as a setting written or a meeting ended draws it: the same picture kept, its motion not
        # started over (D126's convention, nora #1372).
        browser.execute_script("document.querySelector('#empty svg.empty-picture').dataset.mark = 'kept'; return refresh()")
        again = browser.execute_script("const s = document.querySelector('#empty svg.empty-picture');"
                                       " return s ? [s.dataset.mark ?? null, s.getAnimations({subtree: true}).length] : null")
        check("the list drawn again: the same picture kept, its motion not started over (D163, D126's convention)", again == ["kept", 0], again)
        for theme in ("light", "dark"):
            forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
            if forced:
                browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
                time.sleep(0.3)
            violations = axe_violations(browser)
            check(f"{theme}: the empty pane has no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
            shot(browser, f"d163-empty-1100-{theme}")
            if forced:
                browser.execute_script("document.documentElement.style.cssText = ''")
        browser.set_window_size(420, 800)
        narrow = wait_for(browser, lambda b: ((b.execute_script(EMPTY_READ) or {}).get("example") or {}).get("top", 0)
                          >= ((b.execute_script(EMPTY_READ) or {}).get("record") or {}).get("bottom", 9999) - 1, 5)
        got = browser.execute_script(EMPTY_READ) or {}
        record, example, keys = got.get("record") or {}, got.get("example") or {}, got.get("keys") or {}
        check("at 420 px the two actions on two rows, none clipped, the shortcut below (D163)",
              narrow and not record.get("clipped", True) and not example.get("clipped", True) and keys.get("top", -1) >= example.get("bottom", 9999),
              [record, example, keys])
        for theme in ("light", "dark"):
            shot_themed(browser, f"d163-empty-420-{theme}", theme)
    # Less motion asked: nothing of it moves, from its first frame (WCAG 2.2 SC 2.3.3).
    calm = WORK / "empty-pictured-still"
    calm.mkdir()
    with asking_less_motion(Window(calm, "fr_FR.UTF-8", "reminder = false\n")) as browser:
        browser.set_window_size(1100, 800)
        first = wait_for(browser, lambda b: (b.execute_script(EMPTY_READ) or {}).get("picture"), 10)
        moving = (browser.execute_script(EMPTY_READ) or {}).get("moving")
        check("less motion asked: the picture still from its first frame (D163, WCAG 2.2 SC 2.3.3)",
              first and browser.execute_script(LESS_MOTION) and moving == 0, [first, browser.execute_script(LESS_MOTION), moving])


def window_looks(now: dt.datetime) -> None:
    """AR. The window looks finished: Petite fenêtre an icon with its name, one primary action, little motion (D69)."""
    print("AR. one primary action, La barre d’enregistrement an icon named for assistive technology; 200 ms at most between states (D69)")
    meetings = WORK / "looking"
    made = meetings / "2026-10-28_09-00"
    session(made, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
        small = browser.find_element(By.ID, "small-link")
        check("La barre d’enregistrement: an icon, named for assistive technology and to the pointer (D89)", small.text == "" and small.get_attribute("aria-label") == "Barre d’enregistrement"
              and small.get_attribute("title") == "Barre d’enregistrement" and small.find_elements(By.CSS_SELECTOR, "svg"), small.text)
        # D89: each secondary action of the sidebar an icon button, its tooltip and its name; every icon Lucide's, 16 or 20 px.
        secondary = browser.execute_script(
            "return ['fold', 'free-link', 'small-link', 'settings-link'].map(id => document.getElementById(id)).map(e => [e.id, e.textContent.trim() === '' && e.classList.contains('icon-button'),"
            " (e.getAttribute('aria-label') || '') !== '' && (e.title || '').startsWith(e.getAttribute('aria-label')), e.querySelectorAll('svg.glyph').length === 1]).filter(([, a, b, c]) => !(a && b && c))")
        check("each secondary action of the sidebar: an icon button, its tooltip and its name (D89)", secondary == [], secondary)
        icons = browser.execute_script(
            "return [...document.querySelectorAll('#frame svg')].filter(v => v.getBoundingClientRect().width > 0 && !v.closest('.brand') && !v.matches('.relief'))"
            ".map(v => [v.getAttribute('class'), v.getBoundingClientRect().width, v.getBoundingClientRect().height]).filter(([c, w, h]) => !(c || '').split(' ').includes('glyph') || ![16, 20].includes(w) || w !== h)")
        check("every icon shown is a Lucide glyph of 16 or 20 px (D89)", icons == [], icons)
        keys = browser.execute_script("return [document.getElementById('header-keys'), document.getElementById('record').title]")
        check("no shortcut line under the recording's button: the shortcut is in its tooltip (D89)", keys[0] is None and keys[1].startswith("Démarrer un enregistrement"), keys)
        # Drawn, and seen: stroked in the text's colour, the size of the text; a rule of another name once hid it.
        drawn = browser.execute_script("const v = document.querySelector('#small-link svg'), c = getComputedStyle(v), p = getComputedStyle(v.parentElement); return [c.stroke === p.color, c.fill, parseFloat(c.width) === parseFloat(p.fontSize), parseFloat(c.height) === parseFloat(p.fontSize)]")
        check("the icon is stroked, the size of its text", drawn == [True, "none", True, True], drawn)
        check("the header shows one primary action, unless the pane shows its own (D206)", browser.execute_script(PRIMARIES) == sidebar_lead(browser),
              [browser.execute_script(PRIMARIES), sidebar_lead(browser)])
        # D89: the accepted name, alone in the text's ink as its board draws it — no mark, no word written beside it (the decider,
        # 2026-11-09); controls of 32 px; fields bordered with --edge.
        brand = browser.execute_script(
            "const b = document.querySelector('.brand'), s = b.querySelector('svg'), r = document.getElementById('record'), d = document.getElementById('name-dot');"
            " return [b.querySelectorAll('svg').length, b.textContent.trim(), s.id, s.getAttribute('role'), s.getAttribute('aria-label'),"
            " getComputedStyle(s).color === getComputedStyle(document.body).color, Math.round(s.getBoundingClientRect().height),"
            " getComputedStyle(d).fill === getComputedStyle(s).color, d.getAttribute('r') === d.dataset.rest, getComputedStyle(s.querySelector('g')).fill === getComputedStyle(s).color]")
        check("the header shows the name alone, named Kitokey, in the ink, its dot at rest (D89)", brand == [1, "", "name", "img", "Kitokey", True, 18, True, True, True], brand)
        # A meeting's setting is one control, its list inside it: the setting is measured (board 4).
        tall = browser.execute_script(
            "return [...document.querySelectorAll('.button, .icon-button, select, .search, .field input, .setting')]"
            ".filter(e => e.offsetParent && !e.closest('#small') && !e.matches('.setting select')).map(e => [e.id || e.className, e.getBoundingClientRect().height]).filter(([, h]) => h !== 32)")
        check("every control shown is 32 px high (D89)", tall == [], tall)
        filled = browser.execute_script(
            TOKEN_COLOUR + "const surface = token('--surface');"
            " const all = [...document.querySelectorAll('select, .search, .setting')].filter(e => e.offsetParent && !e.closest('#small') && !e.matches('.setting select, .page-model'));"
            " return [all.length > 0, all.filter(e => getComputedStyle(e).backgroundColor !== surface).map(e => e.id || e.className)]")
        check("fields are drawn on the surface, only edged, as board 2 (D89)", filled == [True, []], filled)
        # #1094, on Settings — the page holding a list, a field and secondary buttons at once (the meeting's page here
        # has no list of its own nor a secondary shown): fields rest on the line, their bottom edged at 3:1 (Fluent 2's
        # fields); a secondary button rests on the line, its bottom edged as Windows 11's controls — on --raised, or on the
        # surface inside a step — and answers the pointer. At « Confidentialité », the tab holding a list, a
        # field and a secondary button at once (D123).
        browser.execute_script("location.hash = '#/settings/storage'")
        wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed() and b.find_elements(By.CSS_SELECTOR, "#settings select"), 10)
        edged = browser.execute_script(
            TOKEN_COLOUR + " const all = [...document.querySelectorAll('select, .search, .field input, .setting')].filter(e => e.offsetParent && !e.closest('#small')"
            " && !e.matches('.setting select, .page-model'));"
            " return [all.filter(e => e.matches('select')).length > 0, all.filter(e => { const s = getComputedStyle(e);"
            " return s.borderTopColor !== token('--line') || s.borderBottomColor !== token('--edge'); }).map(e => e.id || e.className)]")
        check("fields rest on --line, their bottom edged with --edge (#1094)", edged == [True, []], edged)
        bare = browser.execute_script(
            TOKEN_COLOUR + " const all = [...document.querySelectorAll('#settings .button.secondary')].filter(e => e.offsetParent);"
            " return [all.length > 0, all.filter(e => { const s = getComputedStyle(e);"
            " return s.borderTopColor !== token('--color-divider') || s.borderBottomColor !== token('--color-edge') || s.backgroundColor !== token('--color-surface'); })"
            ".map(e => e.id || e.className)]")
        check("secondary buttons rest on the divider's line, their bottom edged, on the surface: the design system's (#1094, D155)", bare == [True, []], bare)
        hovered = next((e for e in browser.find_elements(By.CSS_SELECTOR, "#settings .button.secondary") if e.is_displayed()), None)
        if hovered is not None:
            ActionChains(browser).move_to_element(hovered).perform()
            time.sleep(0.3)
        answered = hovered is not None and browser.execute_script(TOKEN_COLOUR + "return getComputedStyle(arguments[0]).backgroundColor === token('--color-hover')", hovered)
        check("a secondary button hovered takes --color-hover (#1094, D155)", answered, hovered.get_attribute("id") or hovered.text if hovered is not None else None)
        ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, ".brand")).perform()
        browser.execute_script(f"location.hash = '#/meeting/{made.name}'")
        wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
        # The trial over (D83): buying holds it in the recording's place, then gives it back.
        # The shell's answer stood in, never the page painted over it: the header's poll, every 1.5 s, paints
        # what the shell says, and a state painted by the check alone is painted back (#1147).
        browser.execute_script("const real = window.__TAURI__.core; window.refusedNow = true;"
                               " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => ['header', 'listed'].includes(asked)"
                               "   ? real.invoke(asked, ...rest).then((a) => ({ ...a, refused: window.refusedNow })) : real.invoke(asked, ...rest) };"
                               " window.restoreRefused = () => { window.__TAURI__.core = real; };")
        swapped = []
        for state in (True, False):
            browser.execute_script("window.refusedNow = arguments[0]", state)
            # One primary in the whole view (D206): the pane's own when it shows one, else the sidebar's — « Acheter Kitokey »
            # the trial over (D69), « Démarrer » once bought; « Acheter » then secondary, still shown.
            wanted = lambda b: pane_lead(b) or (["buy"] if state else ["record"])
            wait_for(browser, lambda b: b.execute_script(VIEW_PRIMARIES) == wanted(b), 5)
            # Past one more poll: the shell's word stays.
            time.sleep(1.6)
            swapped.append([browser.execute_script(VIEW_PRIMARIES), wanted(browser), browser.find_element(By.ID, "buy").is_displayed()])
        browser.execute_script("window.restoreRefused()")
        check("the trial over, one primary in the view: the pane's own, else « Acheter Kitokey », still shown; then the pane's or « Démarrer » again (D206, D69)",
              len(swapped) == 2 and all(seen == lead and len(seen) == 1 for seen, lead, _ in swapped)
              and swapped[0][2] and not swapped[1][2], swapped)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d69-full-{theme}", theme)
        # A chip turning: the making stood in, then the minutes there.
        browser.execute_script("const real = window.__TAURI__.core, name = arguments[0]; window.__TAURI__.core = { ...real, invoke: async (asked, ...rest) => { const answer = await real.invoke(asked, ...rest); return asked === 'makings' ? { ...answer, minutes: { name, model: 'm', provider: 'p' } } : answer; } }; window.restore = () => { window.__TAURI__.core = real; };", made.name)
        wait_for(browser, lambda b: b.execute_script("return [...document.querySelectorAll('.chip.making')].some(c => !c.hidden)"), 8)
        (made / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
        browser.execute_script("window.restore(); window.dispatchEvent(new Event('focus'))")
        turned = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, ".turned"), 5)
        duration = browser.execute_script("const c = document.querySelector('.turned'); return c ? parseFloat(getComputedStyle(c).animationDuration) : null")
        check("a chip turned: one small move, 200 ms at most", turned and duration is not None and 0 < duration <= 0.2, duration)
        once = browser.execute_script("const c = getComputedStyle(document.querySelector('.turned')); return [c.animationIterationCount, c.animationDelay]")
        check("once, with no wait", once == ["1", "0s"], once)
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        time.sleep(0.8)
        check("once: drawn again, it stands still", not browser.find_elements(By.CSS_SELECTOR, ".turned"))
        # Made again, the minutes there: nothing has turned, however often it is drawn.
        browser.execute_script("const real = window.__TAURI__.core, name = arguments[0]; window.__TAURI__.core = { ...real, invoke: async (asked, ...rest) => { const answer = await real.invoke(asked, ...rest); return asked === 'makings' ? { ...answer, minutes: { name, model: 'm', provider: 'p' } } : answer; } }; window.restore = () => { window.__TAURI__.core = real; };", made.name)
        wait_for(browser, lambda b: b.execute_script("return [...document.querySelectorAll('.chip.making')].some(c => !c.hidden)"), 8)
        seen = False
        for _ in range(3):
            browser.execute_script("window.dispatchEvent(new Event('focus'))")
            time.sleep(0.5)
            seen = seen or bool(browser.find_elements(By.CSS_SELECTOR, ".turned"))
        browser.execute_script("window.restore()")
        check("minutes made again: no chip turned", not seen)
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True) as browser:
        moves = "return [...document.querySelectorAll('.small-rest, .small-live')].map(e => parseFloat(getComputedStyle(e).animationDuration))"
        lengths = browser.execute_script(moves)
        check("between the small window's states: 200 ms at most", lengths and all(0 < length <= 0.2 for length in lengths), lengths)
        # The page's own policy refuses what it may not load: a mark drawn from a data: address was blank (#597).
        browser.execute_script("window.__refused = []; document.addEventListener('securitypolicyviolation', (e) => window.__refused.push(e.violatedDirective + ' ' + e.blockedURI))")
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
        drawn = wait_for(browser, lambda b: b.execute_script("return [...document.querySelectorAll('#small .meter svg')].filter(v => v.getBoundingClientRect().width === 16).length") == 2, 8)
        check("each side's meter has its icon drawn, 16 px", drawn)
        shot(browser, "d90-recording")
        check("nothing refused by the page's policy", browser.execute_script("return window.__refused.length") == 0, browser.execute_script("return window.__refused"))
        time.sleep(0.6)
        press(browser, "small-stop")
        full = browser.find_element(By.ID, "small-full")
        check("its way to the full window: an icon, named", full.text == "" and full.find_elements(By.CSS_SELECTOR, "svg") and full.get_attribute("aria-label"), full.text)
        check("no less motion asked: the page's query says so", not browser.execute_script(LESS_MOTION))
    # Less motion asked, in a running window: rest to recording to rest, and a chip turning, stand still.
    with asking_less_motion(Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n', small=True)) as browser:
        check("less motion asked: the page's query says so", browser.execute_script(LESS_MOTION))
        browser.execute_script(WATCH_MOTION)
        check("at rest, nothing moves", browser.execute_script(MOVING) == [], browser.execute_script(MOVING))
        press(browser, "small-record")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-stop").is_displayed(), 10)
        time.sleep(0.6)
        check("the small window recording: nothing moved, nothing can", browser.execute_script(MOVING) == [], browser.execute_script(MOVING))
        press(browser, "small-stop")
        wait_for(browser, lambda b: b.find_element(By.ID, "small-record").is_displayed(), 10)
        check("back at rest: nothing moved, nothing can", browser.execute_script(MOVING) == [], browser.execute_script(MOVING))
    (made / "minutes.md").unlink()
    with asking_less_motion(Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n')) as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
        check("less motion asked: the page's query says so", browser.execute_script(LESS_MOTION))
        browser.execute_script("location.hash = '#/settings/storage'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "sessions"), 5)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting.arriving > *"), 5)
        arrives = browser.execute_script("return getComputedStyle(document.querySelector('#meeting.arriving > *')).animationName")
        check("a page come after one left, less motion asked: it does not fade", arrives == "none", arrives)
        faded = browser.execute_script("const d = document.createElement('div'); d.className = 'drawn';"
                                       " d.innerHTML = '<div class=\"drawing\"><div class=\"wave arrives\"></div></div>'; document.body.append(d);"
                                       " const n = getComputedStyle(d.querySelector('.wave')).animationName; d.remove(); return n")
        check("the waveform come after its placeholder, less motion asked: it does not fade (D158)", faded == "none", faded)
        browser.execute_script(WATCH_MOTION)
        browser.execute_script("const real = window.__TAURI__.core, name = arguments[0]; window.__TAURI__.core = { ...real, invoke: async (asked, ...rest) => { const answer = await real.invoke(asked, ...rest); return asked === 'makings' ? { ...answer, minutes: { name, model: 'm', provider: 'p' } } : answer; } }; window.restore = () => { window.__TAURI__.core = real; };", made.name)
        wait_for(browser, lambda b: b.execute_script("return [...document.querySelectorAll('.chip.making')].some(c => !c.hidden)"), 8)
        (made / "minutes.md").write_text(
            "---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
            "## 1.\n\nLe budget.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
        browser.execute_script("window.restore(); window.dispatchEvent(new Event('focus'))")
        turned = wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, ".turned"), 5)
        said = browser.execute_script("const c = document.querySelector('.turned'); return c ? getComputedStyle(c).animationName : null")
        check("a chip turned: it does not move", turned and said == "none", said)
        check("the full window: nothing moved, nothing can", browser.execute_script(MOVING) == [], browser.execute_script(MOVING))


def meeting_head_v5(browser, theme: str) -> None:
    """D152 (the UX audit's M3, v5's header): the meeting's title in the display face at 24 px, and its date with
    « Titre proposé par Kitokey » on one line from 840 px on; below, the mark on one line with the fixture's date (regression only); the window given back at 1920 px."""
    read = ("const h = document.querySelector('#meeting .meeting-title h1'), on = document.querySelector('#meeting .meeting-head .on');"
            " if (!h || !on) return null; const s = getComputedStyle(h), r = document.createRange(); r.selectNodeContents(on);"
            " return {face: s.fontFamily.split(',')[0].replace(/[\"']/g, '').trim(), size: s.fontSize, guessed: !!on.querySelector('.guessed'),"
            " lines: new Set([...r.getClientRects()].filter((b) => b.width > 0).map((b) => Math.round(b.top))).size,"
            " mark: ((m) => { if (!m) return 0; const k = document.createRange(); k.selectNodeContents(m);"
            " return new Set([...k.getClientRects()].filter((b) => b.width > 0).map((b) => Math.round(b.top))).size; })(on.querySelector('.guessed')),"
            " over: ((t) => t ? Math.max(...[...r.getClientRects()].filter((b) => b.width > 0).map((b) => b.right)) - t.getBoundingClientRect().right : null)"
            "(document.querySelector('#meeting .meeting-head .meeting-title'))}")
    got = {}
    for width in (1920, 1100, 840, 640, 420):
        browser.set_window_size(width, 1080)
        if not wait_for(browser, lambda b: b.execute_script("return innerWidth") == width, 3):
            browser.set_window_size(2 * width - browser.execute_script("return innerWidth"), 1080)
            wait_for(browser, lambda b: b.execute_script("return innerWidth") == width, 5)
        time.sleep(0.3)
        got[browser.execute_script("return innerWidth")] = browser.execute_script(read)
    browser.set_window_size(1920, 1080)
    if not wait_for(browser, lambda b: b.execute_script("return innerWidth") == 1920, 3):
        browser.set_window_size(2 * 1920 - browser.execute_script("return innerWidth"), 1080)
        wait_for(browser, lambda b: b.execute_script("return innerWidth") == 1920, 5)
    check(f"{theme}: the meeting's title in Bricolage Grotesque at 24 px, its date and « Titre proposé par Kitokey » on one line at 1920, 1100 and 840 px (D152, the UX audit's M3)",
          all(got.get(w) and got[w]["face"] == "Bricolage Grotesque" and got[w]["size"] == "24px" and got[w]["guessed"] and got[w]["lines"] == 1
              for w in (1920, 1100, 840)), got)
    check(f"{theme}: the date line within its title's box at 1920, 1100 and 840 px: the title keeps that line's width (D152; ines's mutant m4)",
          all(got.get(w) and got[w]["over"] is not None and got[w]["over"] <= 0.5 for w in (1920, 1100, 840)),
          {w: got.get(w) and got[w]["over"] for w in (1920, 1100, 840)})
    check(f"{theme}: « Titre proposé par Kitokey » on one line at 640 and 420 px with the fixture's date (regression only, D152)",
          all(got.get(w) and got[w]["mark"] == 1 for w in (640, 420)), {w: got.get(w) for w in (640, 420)})


def pages_seen(now: dt.datetime) -> None:
    """AX. The window's pages in both themes, at 1920 and 420 CSS px, for the eye against D89's boards."""
    print("AX. the list, a meeting's page and Settings in the light and the dark theme the system asks, at 1920 and 420 CSS px (D89)")
    meetings = WORK / "pages"
    titles = ["Point produit de la semaine", "Revue du budget T4", "Entretien — poste de développeur",
              "Atelier sur la feuille de route", "Comité de pilotage", "Rétrospective de l’équipe"]
    names = [f"2026-10-{day:02d}_10-00" for day in range(18, 18 + len(titles))]
    for index, (name, title) in enumerate(zip(names, titles)):
        folder = meetings / name
        session(folder, now - dt.timedelta(days=2 * (len(titles) - index)), 25 + 5 * index, {"local.wav": 1000})
        (folder / "minutes.md").write_text(
            f"---\ncontract: minutes/v2\nmade: 2026-10-23T11:00:00+02:00\nprovider: local\nmodel: m\ncontext: null\ntitle: {json.dumps(title)}\n---\n\n"
            "## 1.\n\nLe calendrier est validé ; la démonstration est avancée d’une semaine.\n\n"
            "## 2.\n\n- Mettre à jour le planning — Marc — vendredi\n- Relancer le fournisseur — Paul — non précisé\n\n"
            "## 3.\n\n- Un serveur est gardé pour la démonstration.\n")
    lines = [
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
        *({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 6.0 * i, "end": 6.0 * i + 5,
           "text": "Une phrase de la réunion, inventée pour l’essai, assez longue pour aller à la ligne."} for i in range(8)),
        {"type": "complete", "duration": 1500.0},
    ]
    (meetings / names[-1] / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines))
    for theme in ("light", "dark"):
        window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
        # The theme asked of GTK, as a desktop asks it: WebKitGTK's prefers-color-scheme follows it.
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            dark = browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
            check(f"{theme}: the page's theme is the one the system asks", dark == (theme == "dark"), dark)
            for width, height in ((1920, 1080), (420, 900)):
                browser.set_window_size(width, height)
                if not wait_for(browser, lambda b: b.execute_script("return innerWidth") == width, 3):
                    # The window's frame took its share of what was asked: asked again, by what was missing.
                    browser.set_window_size(2 * width - browser.execute_script("return innerWidth"), height)
                    wait_for(browser, lambda b: b.execute_script("return innerWidth") == width, 5)
                got = browser.execute_script("return innerWidth")
                check(f"{theme}: the page {width} CSS px wide", got == width, got)
                # Settings at « Confidentialité », the tab holding the meetings' folder (D123).
                for page, address in (("list", "#/"), ("meeting", f"#/meeting/{names[-1]}"), ("settings", "#/settings/storage")):
                    browser.execute_script("location.hash = arguments[0]", address)
                    shown = {"list": "#sidebar", "meeting": "#meeting", "settings": "#settings"}[page]
                    there = wait_for(browser, lambda b: b.find_element(By.CSS_SELECTOR, shown).is_displayed(), 10)
                    if page == "meeting":
                        there = there and wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, ".transcript .lines li"), 10)
                    check(f"{theme}, {width} px: {page} shown", bool(there))
                    browser.execute_script("document.getElementById('list').scrollTop = 0; scrollTo(0, 0)")
                    time.sleep(0.4)
                    if page == "settings":
                        # A folder as the desktop's own choosers show one (#1232): its icon, one line in the body's font, its
                        # own name whole — the path before it cut with « … » when it does not fit —, the whole path its tooltip.
                        folder = browser.execute_script(
                            "const b = document.getElementById('sessions-shown'), last = b.querySelector('.last'), box = b.getBoundingClientRect();"
                            "const lh = parseFloat(getComputedStyle(b).lineHeight) || 20;"
                            "return {icon: !!b.querySelector('svg'), mono: getComputedStyle(b).fontFamily.includes('monospace'),"
                            " lines: Math.round((b.querySelector('.lead')?.getBoundingClientRect().height ?? box.height) / lh),"
                            " last: last ? [last.textContent, last.getBoundingClientRect().right <= box.right + 0.5, last.scrollWidth <= last.clientWidth] : null,"
                            " tip: b.title, value: document.getElementById('sessions').value, heard: document.getElementById(b.getAttribute('aria-describedby') ?? '')?.textContent ?? null,"
                            " hidden: !!document.getElementById(b.getAttribute('aria-describedby') ?? '')?.hidden,"
                            " none: getComputedStyle(document.getElementById('export-shown')).fontFamily.includes('monospace')}")
                        check(f"{theme}, {width} px: the meetings' folder an icon and one line in the body's font, its name whole, its path the tooltip (#1232)",
                              folder["icon"] and not folder["mono"] and folder["lines"] == 1 and folder["last"]
                              and folder["last"][0] == folder["value"].rstrip("/").rsplit("/", 1)[-1] and folder["last"][1] and folder["last"][2]
                              and folder["tip"] == folder["value"] and not folder["none"], folder)
                        # Heard whole (ines, #1232): its name what it shows (WCAG 2.5.3), its description every folder, as people say it.
                        whole_said = ("/ " if folder["value"].startswith("/") else "") + " / ".join(p for p in folder["value"].replace("~", "Dossier personnel", 1).split("/") if p)
                        check(f"{theme}, {width} px: the meetings' folder heard whole by a screen reader, its whole path its description (#1232)",
                              folder["heard"] == whole_said and folder["hidden"], [folder["heard"], whole_said, folder["hidden"]])
                    if page == "meeting":
                        # The bar never squeezes the name (the coordinator's audit of #1301 against v5): at any width, the
                        # meeting's name on two lines at most and its date on one, as main drew them before the bar.
                        lines = browser.execute_script(
                            "const lines = (e) => { if (!e) return null; const r = document.createRange(); r.selectNodeContents(e);"
                            " return new Set([...r.getClientRects()].filter((b) => b.width > 0).map((b) => Math.round(b.top))).size; };"
                            "const head = document.querySelector('#meeting .meeting-head');"
                            "return {name: lines(head.querySelector('h1')), date: lines(head.querySelector('.on'))}")
                        check(f"{theme}, {width} px: the meeting's name on two lines at most, its date on one, the bar beside or under them",
                              lines["name"] is not None and lines["name"] <= 2 and lines["date"] == 1, lines)
                    shot_themed(browser, f"d89-{page}-{width}-{theme}", theme)
                    if width == 1920:
                        if page == "meeting":
                            open_details(browser)
                        rings = rings_off(browser, shown)
                        check(f"{theme}: {page}, every control reached by the keyboard ringed as its family, at 3:1, uncovered, unmoved (D155, D162)",
                              rings["focused"] > 0 and rings["off"] == [], rings)
                        if page == "meeting":
                            meeting_head_v5(browser, theme)
