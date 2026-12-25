"""The window's e2e: announcements (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import re
import shutil
import subprocess
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, contrast, shot, shot_themed, tokens
from e2e.page import TOAST_WATCH, press, said_in_place, toast_now, toast_said, version_back
from e2e.report import check, page_said
from e2e.standins import ELSEWHERE, HEARING, LLM_MARKER, LLM_MODEL, WORK
from e2e.window import REVEAL, Window, session, wait_for


def drawn_ring(browser) -> dict:
    """The focused control's inside ring as the page draws it, read on a screenshot by ImageMagick, not from the computed
    style (#1582: a style read was not what was drawn): at its middle height, the ring 1 px in from its box's left edge,
    its neighbour inside 3.5 px in, its neighbour outside 1 px out, the ground beyond 3 px out; with the ring's contrast
    against each neighbour — a ring inside the edge contrasts with both (WCAG 2.2 Understanding 1.4.11)."""
    x, y, d = browser.execute_script("const r = document.activeElement.getBoundingClientRect(); return [r.left, r.top + r.height / 2, devicePixelRatio]")
    png = WORK / "drawn-ring.png"
    browser.save_screenshot(str(png))
    channel = lambda at, c: f"%[fx:int(255*p{{{round(at * d)},{round(y * d)}}}.{c}+0.5)]"
    said = {name: subprocess.run(["magick", str(png), "-format", ",".join(channel(at, c) for c in "rgb"), "info:"],
                                 capture_output=True, text=True).stdout.strip() for name, at in (("ring", x + 1), ("inside", x + 3.5), ("outside", x - 1), ("ground", x - 3))}
    rgb = {name: [float(n) for n in value.split(",")] if value.count(",") == 2 else None for name, value in said.items()}
    if None in rgb.values():
        return {"read": said}
    return {"read": said, "on_inside": round(contrast(rgb["ring"], rgb["inside"]), 2), "on_outside": round(contrast(rgb["ring"], rgb["outside"]), 2)}


def toasts_said(now: dt.datetime) -> None:
    """CY. D120, criterion 4: a meeting's diagnostic copied is said by the window's one toast (`#toast`, a status) for
    five seconds, never in place; in view, over neither the control pressed nor the focus (WCAG 2.2 SC 2.4.11), the page
    not moved. A setting written says nothing (#1472): it applies at once, and its change is what says it. A failure is
    still said in place, beside its cause."""
    print("CY. the toasts: a diagnostic copied said by the window's toast for 5 s; a setting written says nothing (D120, #1472)")
    meetings = WORK / "toasts"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 40 / 60, {})
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\ndeveloper = true\n")
    with window as browser:
        # A meeting's diagnostic, copied: here a meeting with no logs, said so by the toast.
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "more-open"), 10)
        browser.execute_script("window.__diagnostic = null; Object.defineProperty(navigator, 'clipboard', {configurable: true,"
                               " value: {writeText: async (t) => { window.__diagnostic = t; }}})")
        browser.execute_script(TOAST_WATCH)
        # « Plus », the meeting page's menu since D121 (#1301).
        press(browser, "more-open")
        wait_for(browser, lambda b: b.find_element(By.ID, "more-menu").is_displayed(), 3)
        # Clicked once the menu has opened: shown, and nothing over its centre (the menu still opening covered it).
        wait_for(browser, lambda b: b.execute_script(
            "const e = document.getElementById('copy-diagnostic'); if (!e || !e.getClientRects().length) return false;"
            " const r = e.getBoundingClientRect(); return document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2)?.closest('#copy-diagnostic') === e"), 5)
        press(browser, "copy-diagnostic")
        # What it copies holds each track's level even with no log (main.rs, `diagnostic`): « Diagnostic copié »
        # then, « Aucun journal pour cette réunion » only when it copied nothing.
        wait_for(browser, lambda b: toast_said(b)[:1], 5)
        copied = browser.execute_script("return window.__diagnostic")
        expected = "Diagnostic copié" if copied else "Aucun journal pour cette réunion"
        said = toast_said(browser)
        check("« Copier le diagnostic »: said by the window's toast, as what it copied says, nothing in place (D120)",
              copied is not None and said[:1] and said[0][0] == expected and said_in_place(browser, expected) == [],
              (said, (copied or "")[:80], said_in_place(browser, expected)))
        wait_for(browser, lambda b: toast_said(b)[:1] and toast_said(b)[0][1] is not None, 8)
        said_for = toast_said(browser)[0][1] if toast_said(browser)[:1] else None
        check("said for five seconds, then gone (D120)", said_for is not None and 4500 <= said_for <= 6000, toast_said(browser))
        browser.execute_script("delete navigator.clipboard")
        wait_for(browser, lambda b: toast_now(b)[1] == "", 8)
        # A setting written: it applies at once and says nothing, neither by the toast nor in place (#1472; GNOME
        # Settings, macOS System Settings). « Enregistré » was the toast's since D120, the setting's line's since D101.
        browser.execute_script("location.hash = '#/settings'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "reminder"), 10)
        time.sleep(0.5)
        browser.execute_script(TOAST_WATCH)
        place_now = "return [Math.round(scrollY), document.activeElement.id]"
        before = browser.execute_script(place_now)
        browser.execute_script("document.getElementById('reminder').click()")
        written = wait_for(browser, lambda b: "reminder = true" in window.file.read_text(), 3)
        time.sleep(1)
        check("a setting written says nothing: no toast, nothing in place, the page not moved (#1472)",
              written and toast_said(browser) == [] and said_in_place(browser, "Enregistré") == [] and browser.execute_script(place_now)[0] == before[0],
              (window.file.read_text(), toast_said(browser), said_in_place(browser, "Enregistré"), before, browser.execute_script(place_now)))
        refuse = "const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'settings_saved' ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };"
        browser.execute_script(refuse)
        browser.execute_script("document.getElementById('reminder').click()")
        refused = wait_for(browser, lambda b: b.find_element(By.ID, "not-saved").is_displayed(), 5)
        check("a write refused: said in place, no « Enregistré » said by the toast", refused and toast_now(browser)[1] != "Enregistré",
              (browser.find_element(By.ID, "not-saved").text, toast_now(browser)))
        # The page drawn again, by whatever draws it (#655): the refusal still said; Settings left and
        # opened again, it is no longer.
        drawn = browser.execute_async_script("const done = arguments[0]; refresh().then(() => done(true), () => done(false))")
        refusal = lambda b: b.find_element(By.ID, "not-saved")
        check("drawn again after it, the refusal is still said (#655)",
              drawn and refusal(browser).is_displayed() and "REFUS" in refusal(browser).text, (drawn, refusal(browser).text))
        # At a tab's own address (D123 widened #655's rule to `#/settings/<tab>`): the page drawn again there, the
        # refusal still said. The node marked, so that the check reads the new drawing's, not the one before.
        browser.execute_script("const e = document.getElementById('not-saved'); if (e) e.dataset.before = 'yes'")
        browser.execute_script("location.hash = '#/settings/listening'")
        redrawn = wait_for(browser, lambda b: b.execute_script(
            "const e = document.getElementById('not-saved'); return !!e && !e.dataset.before"), 5)
        at_tab = browser.execute_script(
            "const e = document.getElementById('not-saved'); return [location.hash, !!e && !e.dataset.before,"
            " !!e && !e.hidden && e.getClientRects().length > 0, e ? e.textContent : null]")
        check("at a tab's address, drawn again, the refusal is still said (#655, D123)",
              redrawn and at_tab[1] and at_tab[2] and "REFUS" in (at_tab[3] or ""), at_tab)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "not-saved") or not refusal(b).is_displayed(), 5)
        browser.execute_script("location.hash = '#/settings'")
        back = wait_for(browser, lambda b: b.find_elements(By.ID, "reminder") and b.find_element(By.ID, "reminder").is_displayed(), 5)
        check("Settings left and opened again: the refusal is no longer said (#655)",
              back and not refusal(browser).is_displayed(), refusal(browser).text if back else "Settings not drawn again")
        browser.execute_script("window.restore()")
        # A radio far down at the smallest size, and the minutes' Enregistrer: written, nothing said, the page not moved
        # (#1472). Where the toast goes, over neither the control pressed nor the focus, is the full window's check below.
        time.sleep(0.5)
        browser.set_window_size(420, 400)
        # Its tab first (D123): a radio in a hidden panel is no radio a person clicks.
        browser.execute_script(REVEAL, "after-title")
        time.sleep(0.4)
        # A radio not chosen yet: one already chosen writes nothing, and says nothing.
        browser.execute_script(TOAST_WATCH)
        kept_before = window.file.read_text()
        browser.execute_script("document.querySelector('input[name=after][value=nothing]').scrollIntoView(); [...document.querySelectorAll('input[name=after]')].find((r) => !r.checked).click()")
        at = browser.execute_script("return Math.round(scrollY)")
        written = wait_for(browser, lambda b: "after =" in window.file.read_text() and window.file.read_text() != kept_before, 3)
        time.sleep(1)
        check("at 420 px, a radio far down: written, nothing said by the toast, the page not moved (#1472)",
              written and toast_said(browser) == [] and browser.execute_script("return Math.round(scrollY)") == at,
              (window.file.read_text(), toast_said(browser), at, browser.execute_script("return Math.round(scrollY)")))
        browser.execute_script(REVEAL, "minutes-online")
        browser.execute_script("const p = document.getElementById('minutes-online'); p.scrollIntoView({block: 'center'}); p.click();"
                               " const a = document.getElementById('minutes-advanced'); if (a.getAttribute('aria-expanded') !== 'true') a.click()")
        wait_for(browser, lambda b: b.find_element(By.ID, "minutes-address").is_displayed(), 5)
        browser.find_element(By.ID, "minutes-address").send_keys("http://127.0.0.1:9/v1")
        browser.find_element(By.ID, "minutes-model").send_keys("mistral")
        browser.execute_script(TOAST_WATCH)
        browser.execute_script("const b = document.getElementById('minutes-own-save'); b.scrollIntoView({block: 'center'}); b.click()")
        at = browser.execute_script("return Math.round(scrollY)")
        written = wait_for(browser, lambda b: 'minutes_model = "mistral"' in window.file.read_text(), 5)
        time.sleep(1)
        check("the minutes' Enregistrer: written, nothing said by the toast, the page not moved (#1472)",
              written and toast_said(browser) == [] and browser.execute_script("return Math.round(scrollY)") == at,
              (window.file.read_text(), toast_said(browser), at, browser.execute_script("return Math.round(scrollY)")))
        # Where the toast stands, and that it is never over a control nor the focus: DT (D161), one place, no other.


# D161, criterion 1: where the toast stands — its box against the content pane's visible box (the window's when no
# pane shows): its foot 12 px above the pane's visible foot, its centre the pane's; and what its box meets: a visible
# control (placeToast()'s own predicate, kept here as the check) or the focus.
TOAST_PLACE = """
const t = document.getElementById('toast');
if (!t || t.hidden || !t.getClientRects().length || getComputedStyle(t).visibility === 'hidden') return null;
const r = t.getBoundingClientRect();
const pane = document.getElementById('pane');
const seen = pane && pane.getClientRects().length ? pane.getBoundingClientRect() : null;
const left = seen ? Math.max(seen.left, 0) : 0, right = seen ? Math.min(seen.right, innerWidth) : innerWidth;
const bottom = seen ? Math.min(seen.bottom, innerHeight) : innerHeight;
const over = (c) => { const b = c.getBoundingClientRect();
  return b.width > 0 && b.height > 0 && r.left < b.right && b.left < r.right && r.top < b.bottom && b.top < r.bottom; };
const controls = [...document.querySelectorAll('button, a[href], input, select, textarea, summary, [tabindex]:not([tabindex="-1"]):not([role=tabpanel])')]
  .filter((c) => !t.contains(c) && c.getClientRects().length && getComputedStyle(c).visibility !== 'hidden' && over(c));
const focused = document.activeElement && document.activeElement !== document.body && !t.contains(document.activeElement) && over(document.activeElement);
return { foot: Math.round((bottom - r.bottom) * 10) / 10, centre: Math.round(((r.left + r.right) / 2 - (left + right) / 2) * 10) / 10,
         met: controls.map((c) => c.id || c.className || c.tagName), focused: focused ? (document.activeElement.id || document.activeElement.tagName) : null };"""


def toast_kinds(now: dt.datetime) -> None:
    """DT. D161: each kind of message in one place. A success is said at the foot of the content pane, centred on it,
    the same on every screen, over no control and not over the focus (criterion 1); it waits while the pointer rests on
    it or the focus is in it, goes after 5 s at rest, 10 s with an action, and can be closed by « Fermer » or Escape
    (criterion 2, GNOME HIG's toast, AdwToast's close button, WAI-ARIA APG); a failure is never the toast's: an undo
    that fails is said in the page's banner (criterion 3, Apple HIG); a making that ends while another screen is shown
    is said with « Ouvrir » (criterion 4). In French."""
    print("DT. the toast: one place at the pane's foot, waits while read, can be closed; failures in the banner; a making ended elsewhere said with « Ouvrir » (D161)")
    meetings = WORK / "toast-kinds"
    shown, other = meetings / "2026-10-18_12-00", meetings / "2026-10-19_09-00"
    transcript = ('{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
                  '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    minutes = lambda said: ("---\ncontract: minutes/v4\nmade: 2026-10-18T13:00:00+02:00\nprovider: local\nmodel: qwen3:14b\ncontext: null\n---\n\n"
                            f"## Points saillants\n\n{said}\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n")
    for meeting, started in ((shown, now - dt.timedelta(hours=2)), (other, now - dt.timedelta(hours=1))):
        session(meeting, started, 10, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(transcript)
        (meeting / "minutes.md").write_text(minutes("La version actuelle."))
    (shown / "minutes-previous.md").write_text(minutes("La version gardée."))
    settings = 'after = "nothing"\nreminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
    idle = ("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null"
            " && m.minutes_waiting.length === 0)")
    shown_now = lambda b: toast_now(b)[2]
    # Criterion 2: `#toast` a status from the first paint — in the page as it is served, never added by the script.
    served = (Path(__file__).parent.parent.parent / "ui" / "index.html").read_text()
    host = re.search(r"<[a-z]+\b[^>]*\bid=\"toast\"[^>]*>", served)
    check("`#toast` is in index.html, a status, there from the first paint (D161, criterion 2; WCAG 4.1.3)",
          host is not None and 'role="status"' in host.group(0), host.group(0) if host else None)
    with Window(meetings, "fr_FR.UTF-8", settings) as browser:
        size = browser.get_window_size()
        go = lambda where, ready: (browser.execute_script("location.hash = arguments[0]", where), wait_for(browser, ready, 15), time.sleep(0.4))
        on_meeting = lambda b: b.find_elements(By.ID, "minutes-state") and b.execute_script(idle)
        on_list = lambda b: b.find_elements(By.CSS_SELECTOR, "#list a.card.session")
        on_settings = lambda b: b.find_elements(By.ID, "reminder")
        fold = lambda folded: browser.execute_script(
            "if (document.body.classList.contains('folded') !== arguments[0]) document.getElementById(arguments[0] ? 'fold' : 'unfold').click()", folded)
        # Criterion 1: one place on every screen, the sidebar open and folded.
        places = []
        for name, where, ready, width, folded in (
                ("list", "#/", on_list, 1100, False), ("list-folded", "#/", on_list, 1100, True),
                ("meeting-1100", f"#/meeting/{shown.name}", on_meeting, 1100, False), ("meeting-1100-folded", f"#/meeting/{shown.name}", on_meeting, 1100, True),
                ("meeting-420", f"#/meeting/{shown.name}", on_meeting, 420, False),
                ("settings", "#/settings", on_settings, 1100, False), ("settings-folded", "#/settings", on_settings, 1100, True)):
            browser.set_window_size(width, 800)
            time.sleep(0.4)
            go(where, ready)
            if width > 840:
                fold(folded)
                time.sleep(0.4)
            browser.execute_script("scrollTo(0, 0); say('Copié.')")
            wait_for(browser, shown_now, 3)
            place = browser.execute_script(TOAST_PLACE)
            # The page's last controls, judged at its end: one in the middle is scrolled clear (criterion 1 as amended on 2026-12-13).
            browser.execute_script("scrollTo(0, document.documentElement.scrollHeight)")
            time.sleep(0.2)
            ended = browser.execute_script(TOAST_PLACE)
            browser.execute_script("scrollTo(0, 0)")
            shot(browser, f"d161-toast-{name}")
            places.append((name, place))
            check(f"{name}: the toast's foot 12 px ± 1 above the content pane's visible foot, its centre the pane's ± 1 px, not over the focus, nor over any control once the page is at its end (D161, criterion 1)",
                  place is not None and abs(place["foot"] - 12) <= 1 and abs(place["centre"]) <= 1 and place["focused"] is None and ended is not None and ended["met"] == [], [place, ended])
        fold(False)
        browser.set_window_size(size["width"], size["height"])
        time.sleep(0.4)
        # placeToast()'s three places gone: the toast never moved up (`.high`) nor set at a band of its own.
        source = "".join(script.read_text() for script in sorted((Path(__file__).parent.parent.parent / "ui" / "window").glob("*.js")))
        check("placeToast() and its other places are gone from window.js (D161, criterion 1)",
              "placeToast" not in source and "classList.add(\"high\")" not in source, [line for line in source.splitlines() if "placeToast" in line][:3])
        # Criterion 2: it waits while it is read, goes at rest, and can be closed.
        go(f"#/meeting/{shown.name}", on_meeting)
        browser.execute_script(TOAST_WATCH)
        away = lambda: ActionChains(browser).move_to_element_with_offset(browser.find_element(By.TAG_NAME, "body"), 0, 0).move_by_offset(4, 4).perform()
        away()
        browser.execute_script("say('Copié au repos.')")
        wait_for(browser, lambda b: toast_said(b)[:1] and toast_said(b)[-1][1] is not None, 8)
        rest = toast_said(browser)
        check("at rest, without an action: shown 5 s, then gone (D161, criterion 2)", rest[-1:] and rest[-1][0] == "Copié au repos." and rest[-1][1] is not None and 4500 <= rest[-1][1] <= 6000, rest)
        browser.execute_script("window.__acted = 0; say('Fait avec action.', {label: 'Annuler', act: () => { window.__acted += 1; }})")
        wait_for(browser, lambda b: toast_said(b)[-1:] and toast_said(b)[-1][0].startswith("Fait avec action.") and toast_said(b)[-1][1] is not None, 13)
        rest = toast_said(browser)
        check("at rest, with an action: shown 10 s, then gone (D161, criterion 2)", rest[-1:] and rest[-1][1] is not None and 9500 <= rest[-1][1] <= 11000, rest)
        browser.execute_script("say('Survolé.')")
        wait_for(browser, shown_now, 3)
        ActionChains(browser).move_to_element(browser.find_element(By.ID, "toast")).perform()
        time.sleep(6.2)
        hovered = toast_now(browser)
        away()
        check("the pointer resting on it: still shown at 6 s (D161, criterion 2; WCAG 2.2.1)", hovered[2] and hovered[1].startswith("Survolé."), hovered)
        gone = wait_for(browser, lambda b: not shown_now(b), 7)
        check("the pointer gone from it: it goes, at rest (D161, criterion 2)", gone, toast_now(browser))
        # The action reached by Tab from the page's last control, the focus kept in it 6 s, then the action run.
        browser.execute_script("window.__acted = 0; say('Version rétablie.', {label: 'Annuler', act: () => { window.__acted += 1; }})")
        wait_for(browser, shown_now, 3)
        last_before = ("const t = document.getElementById('toast'); const all = [...document.querySelectorAll('button, a[href], input, select, textarea, summary, [tabindex]:not([tabindex=\"-1\"])')]"
                       ".filter((c) => !t.contains(c) && c.getClientRects().length && !c.disabled && c.tabIndex >= 0 && !c.closest('[hidden], [inert]')"
                       " && (t.compareDocumentPosition(c) & Node.DOCUMENT_POSITION_PRECEDING)); all[all.length - 1]?.focus(); window.__from = document.activeElement")
        browser.execute_script(last_before)
        ActionChains(browser).send_keys(Keys.TAB).perform()
        reached = browser.execute_script("const a = document.activeElement; return document.getElementById('toast').contains(a) ? a.textContent.trim() || a.getAttribute('aria-label') : null")
        if reached not in ("Annuler", None):
            ActionChains(browser).send_keys(Keys.TAB).perform()
        time.sleep(6.2)
        focused = toast_now(browser)
        check("its action reached by Tab; the focus in it: still shown at 6 s (D161, criterion 2; WCAG 2.1.1, 2.2.1)",
              reached is not None and focused[2] and focused[1].startswith("Version rétablie."), [reached, focused])
        # Its rings drawn on its own ground, 3:1 at least against it (lina, #1582; WCAG 1.4.11): the action, then « Fermer » by Tab.
        ring = ("const a = document.activeElement, t = document.getElementById('toast'), s = getComputedStyle(a), own = (s.backgroundColor.match(/[\\d.]+/g) || []).map(Number);"
                " return t.contains(a) ? [a.getAttribute('aria-label') ?? a.textContent.trim(), a.matches(':focus-visible'), s.outlineStyle, s.outlineColor,"
                "  own.length === 3 || own[3] >= 1 ? s.backgroundColor : getComputedStyle(t).backgroundColor, s.color] : null")
        rings = [browser.execute_script(ring)]
        ActionChains(browser).send_keys(Keys.TAB).perform()
        rings.append(browser.execute_script(ring))
        rgb = lambda text: [float(n) for n in re.findall(r"[\d.]+", text)[:3]]
        ringed = [[r[0], round(contrast(rgb(r[3]), rgb(r[4])), 2), round(contrast(rgb(r[5]), rgb(r[4])), 2)] for r in rings if r and r[1] and r[2] == "solid"]
        check("its action and its « Fermer » reached by Tab: each ringed, the ring 3:1 and its words 4.5:1 at least against the ground under them (D161, criterion 2; D162; WCAG 1.4.3, 1.4.11, 2.4.7)",
              [r[0] for r in ringed] == ["Annuler", "Fermer"] and all(r[1] >= 3 and r[2] >= 4.5 for r in ringed), [ringed, rings])
        # The same rings as drawn, light then dark (D169; lina, #1582: the dark toast's ring was never measured): each 3:1
        # at least against its neighbour inside and its neighbour outside, on the screenshot's pixels.
        drawn = {}
        for theme in ("light", "dark"):
            forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
            if forced:
                browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
            ActionChains(browser).send_keys(Keys.SHIFT).perform()
            for name in ("Annuler", "Fermer"):
                browser.execute_script("[...document.querySelectorAll('#toast button')].find((b) => (b.textContent.trim() || b.getAttribute('aria-label')) === arguments[0])?.focus()", name)
                time.sleep(0.3)
                drawn[f"{theme} {name}"] = drawn_ring(browser)
            if forced:
                browser.execute_script("document.documentElement.style.cssText = ''")
        check("its action and its « Fermer » focused, light and dark: each ring as drawn 3:1 at least against both its neighbours, inside and outside (D169; D161; WCAG 1.4.11)",
              len(drawn) == 4 and all(r.get("on_inside", 0) >= 3 and r.get("on_outside", 0) >= 3 for r in drawn.values()), drawn)
        on = browser.execute_script("const a = document.activeElement; return document.getElementById('toast').contains(a) ? (a.textContent.trim() || a.getAttribute('aria-label')) : null")
        if on != "Annuler":
            browser.execute_script("[...document.querySelectorAll('#toast button')].find((b) => b.textContent.trim() === 'Annuler')?.focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        ran = wait_for(browser, lambda b: b.execute_script("return window.__acted") == 1 and not shown_now(b), 3)
        check("its action, pressed from the keyboard, runs once and the toast goes (D161, criterion 2)", ran, [browser.execute_script("return window.__acted"), toast_now(browser)])
        closer = ("return [...document.querySelectorAll('#toast button')].filter((b) => (b.getAttribute('aria-label') ?? b.textContent).trim() === 'Fermer')"
                  ".map((b) => b.getClientRects().length > 0)")
        browser.execute_script("say('À fermer.')")
        wait_for(browser, shown_now, 3)
        named = browser.execute_script(closer)
        browser.execute_script("[...document.querySelectorAll('#toast button')].find((b) => (b.getAttribute('aria-label') ?? b.textContent).trim() === 'Fermer')?.click()")
        check("its close button, named « Fermer », shown and pressed: the toast goes (D161, criterion 2; AdwToast)",
              named == [True] and wait_for(browser, lambda b: not shown_now(b), 2), [named, toast_now(browser)])
        # Another toast said while the focus is in the one shown (lina, #1582; WCAG 2.4.3): the focus kept in the toast, on
        # its « Fermer », and given back where it came from when it goes.
        browser.execute_script("say('Premier.')")
        wait_for(browser, shown_now, 3)
        browser.execute_script(last_before)
        ActionChains(browser).send_keys(Keys.TAB).perform()
        browser.execute_script("say('Second.')")
        kept = browser.execute_script("const a = document.activeElement, t = document.getElementById('toast');"
                                      " return [t.contains(a), a.getAttribute('aria-label'), t.textContent.trim()]")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        back = wait_for(browser, lambda b: not shown_now(b) and b.execute_script("return document.activeElement === window.__from"), 2)
        check("a toast said while the focus is in the one shown: the focus kept in it, on « Fermer », given back where it came from when it goes (D161, criterion 2; WCAG 2.4.3)",
              kept[0] and kept[1] == "Fermer" and kept[2] == "Second." and back, [kept, back, browser.execute_script("const a = document.activeElement; return a.id || a.className || a.tagName")])
        browser.execute_script("say('À fermer par Échap.')")
        wait_for(browser, shown_now, 3)
        browser.execute_script("document.querySelector('#toast button')?.focus()")
        inside = browser.execute_script("return document.getElementById('toast').contains(document.activeElement)")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        check("Escape with the focus in it: the toast goes (D161, criterion 2)", inside and wait_for(browser, lambda b: not shown_now(b), 2), [inside, toast_now(browser)])
        # Criterion 3: a version made current, its « Annuler » refused: said in the page's banner, the toast hidden.
        go(f"#/meeting/{shown.name}", on_meeting)
        version_back(browser, "minutes")
        wait_for(browser, lambda b: toast_now(b)[1].startswith("Version précédente rétablie."), 10)
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " asked === 'previous_back' ? Promise.reject('REFUS') : real.invoke(asked, ...rest) }; window.restore = () => { window.__TAURI__.core = real; };")
        browser.execute_script("[...document.querySelectorAll('#toast button')].find((b) => b.textContent.trim() === 'Annuler')?.click()")
        bannered = wait_for(browser, lambda b: b.execute_script("const p = document.getElementById('page-said'); return !!p && !p.hidden && p.textContent.includes('REFUS')"), 5)
        time.sleep(0.5)
        check("an undo refused: said in the page's banner with its reason, the toast hidden (D161, criterion 3; Apple HIG: an error is an alert)",
              bannered and not shown_now(browser) and "REFUS" not in toast_now(browser)[1],
              [browser.execute_script("const p = document.getElementById('page-said'); return p ? [p.hidden, p.textContent] : null"), toast_now(browser)])
        browser.execute_script("window.restore()")
        # Criterion 4: Settings shown, the window focused, a making ends for another meeting: said with « Ouvrir ».
        go("#/settings", on_settings)
        browser.execute_script(TOAST_WATCH)
        heading = browser.execute_script(
            "const a = document.querySelector(`#list a[href=\"#/meeting/${arguments[0]}\"]`); return a?.querySelector('.day')?.textContent ?? a?.querySelector('.when')?.firstChild?.textContent ?? null", other.name)
        before = (other / "minutes.md").read_text()
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", other.name)
        made = wait_for(None, lambda b: (other / "minutes.md").read_text() != before, 20) and wait_for(browser, lambda b: b.execute_script(idle), 15)
        told = wait_for(browser, lambda b: b.execute_script(
            "return [...document.querySelectorAll('#toast button')].some((b) => b.textContent.trim() === 'Ouvrir')"), 5)
        said_now = toast_now(browser)
        check("Settings shown, a making of another meeting ended: the toast names it with « Ouvrir » (D161, criterion 4)",
              made and told and heading is not None and heading in said_now[1], [made, heading, said_now, toast_said(browser)])
        browser.execute_script("[...document.querySelectorAll('#toast button')].find((b) => b.textContent.trim() === 'Ouvrir')?.click()")
        opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{other.name}", 5)
        check("« Ouvrir » opens that meeting's page (D161, criterion 4)", opened, browser.execute_script("return location.hash"))
        # That meeting shown: its card says it, no toast.
        wait_for(browser, on_meeting, 15)
        browser.execute_script(TOAST_WATCH)
        # The stood-in summary writes the same words again: the file rewritten, not its words, says the making ended.
        before = (other / "minutes.md").stat().st_mtime_ns
        browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", other.name)
        made = wait_for(None, lambda b: (other / "minutes.md").stat().st_mtime_ns != before, 20) and wait_for(browser, lambda b: b.execute_script(idle), 15)
        time.sleep(2)
        check("that meeting shown, its making ended: no toast, its card says it (D161, criterion 4)",
              made and not [s for s, _ in toast_said(browser) if "Ouvrir" in s], [made, toast_said(browser)])


def meeting_told_once(now: dt.datetime) -> None:
    """BN. A meeting made after a stop is told once, naming it, and only where no window of Kitokey has the focus (D44, D92)."""
    print("BN. the last step's end: none told while a window of Kitokey has the focus; else one notification, naming the meeting, its click opening it (D92)")
    meetings = WORK / "telling"
    meetings.mkdir()
    model = WORK / "telling-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
    meeting = meetings / "2026-10-18_12-00"
    notified, answered = WORK / "notified-telling", WORK / "answered-telling"
    monitors = [subprocess.Popen(["dbus-monitor", "--session", rule], stdout=open(out, "w"), stderr=subprocess.DEVNULL)
                for rule, out in (("interface='org.freedesktop.Notifications',member='Notify'", notified),
                                  ("type='method_return',sender='org.freedesktop.Notifications'", answered))]
    live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
    focused = lambda b: b.execute_script("return document.hasFocus()")
    idle = lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null"
                                      " && m.transcripts_waiting.length === 0 && m.minutes === null && m.minutes_waiting.length === 0)")
    told = lambda mark: notified.read_text()[mark:]
    # What each Notify seen was, for a check that fails: its sender, whether the desktop relayed it
    # (`x-shell-sender`), its title and body — a count alone does not say which.
    seen = lambda mark: [(m.split(' ', 1)[0], 'x-shell-sender' in m, re.findall(r'^   string "(.*)"$', m, re.M)[2:4])
                         for m in told(mark).split('sender=')[1:] if 'member=Notify' in m.split('\n', 1)[0]]
    # Those Kitokey sent: the desktop may relay one (`x-shell-sender`), the same notification again.
    sent = lambda mark: [notice for notice in seen(mark) if not notice[1]]
    # The meeting as the notification names it: no title of its own, so its day and hour.
    names = lambda text: "18 oct." in text and "12:00" in text
    other = None
    done = WORK / "telling-done"
    done.mkdir()

    def stopped(browser, title: str | None = None, confidential: bool = False) -> bool:
        """A recording started and stopped from the window, as the record button does — by the page's
        own click, which moves no focus —; the meeting before it set out of the list first, its folder
        being the one the played recorder writes. `title`: the meeting named while it is recorded; `confidential`: said so then."""
        if meeting.exists():
            shutil.move(meeting, done / str(len(list(done.iterdir()))))
        browser.execute_script("document.getElementById('record').click()")
        started = wait_for(browser, lambda b: (meeting / "session.json").exists() and live(b), 10)
        if title:
            (meeting / "title.txt").write_text(title + "\n")
        if confidential:
            (meeting / "confidential").touch()
        # The button says it at the click now (D68); a press within half a second is the same press.
        time.sleep(0.6)
        browser.execute_script("document.getElementById('record').click()")
        return started

    def elsewhere(browser) -> bool:
        """Another application's window in front, Kitokey's still seen."""
        nonlocal other
        if other is not None:
            other.terminate()
            other.wait(timeout=10)
        other = subprocess.Popen(["/usr/bin/python3", "-c", ELSEWHERE], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        return wait_for(browser, lambda b: not focused(b), 10)

    def why(browser, recorded, ended, mark) -> dict:
        """Each condition of a check, for one that fails: which one did."""
        return {"recorded": recorded, "ended": ended, "focused": focused(browser), "idle": idle(browser),
                "live": live(browser), "hash": browser.execute_script("return location.hash"),
                "folder": sorted(p.name for p in meeting.iterdir()) if meeting.exists() else None, "seen": seen(mark)}

    def one_told(browser, mark: int, until) -> bool:
        """The making's end awaited, then two seconds more for a notification that would follow it."""
        ended = wait_for(browser, lambda b: until(told(mark)) and idle(b), 20)
        time.sleep(2)
        return ended and len(sent(mark)) == 1

    try:
        time.sleep(0.5)
        window = Window(meetings, "fr_FR.UTF-8", settings)
        window.env["KITOKEY_LLM"] = "/usr/bin/false"  # shipped, its model never here: step 5's
        with window as browser:
            # 1. The window has the focus: made after a stop, transcript then minutes, nothing told.
            check("the window has the focus, as the desktop gives it", wait_for(browser, focused, 5))
            browser.find_element(By.ID, "record").click()
            wait_for(browser, lambda b: (meeting / "session.json").exists() and live(b), 10)
            time.sleep(0.6)
            browser.find_element(By.ID, "record").click()
            made = wait_for(browser, lambda b: (meeting / "minutes.md").exists() and idle(b), 20)
            time.sleep(2)
            check("a window of Kitokey has the focus: the stop, the transcript and its minutes made, nothing told",
                  made and focused(browser) and not sent(0), seen(0))

            # 2. Another application has the focus: a stop, its transcript then its minutes — one
            # notification, the minutes', naming the meeting.
            check("another application has the focus, Kitokey's window still seen",
                  elsewhere(browser) and browser.find_element(By.ID, "meeting").is_displayed())
            mark = len(notified.read_text())
            recorded = stopped(browser)
            ready = one_told(browser, mark, lambda t: "Compte rendu prêt" in t)
            check("the focus elsewhere, a stop: one notification, the minutes', naming the meeting — the transcript not told on its own",
                  recorded and ready and not focused(browser) and "Transcription prête" not in told(mark)
                  and names(told(mark)) and "Cliquez pour l’ouvrir." in told(mark), seen(mark))
            # Clicked as the desktop clicks it: the full window opens on that meeting's page.
            browser.execute_script("location.hash = '#/settings/listening'")
            wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 5)
            number = re.findall(r"^ +uint32 (\d+)", answered.read_text(), re.M)[-1]
            subprocess.run(["gdbus", "emit", "--session", "--object-path", "/org/freedesktop/Notifications", "--signal",
                            "org.freedesktop.Notifications.ActionInvoked", f"uint32 {number}", "'default'"], capture_output=True)
            opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{meeting.name}"
                              and b.find_element(By.ID, "meeting").is_displayed(), 10)
            check("clicked: the full window opens on that meeting's page, never the file manager", opened,
                  browser.execute_script("return location.hash"))

            # The same meeting made again, its minutes after: their notification alone — the redo's
            # own path, which tells nothing of the transcript when the minutes follow it.
            elsewhere(browser)
            mark = len(notified.read_text())
            browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", meeting.name)
            again = one_told(browser, mark, lambda t: "Compte rendu prêt" in t)
            check("made again, its minutes after: one notification, the minutes', naming the meeting",
                  again and "Transcription prête" not in told(mark) and names(told(mark)), seen(mark))

            # 3. A meeting given a title, its minutes failed: one notification, the failure's, naming
            # it by its title, not its hour.
            elsewhere(browser)
            (WORK / "fail-minutes").touch()
            mark = len(notified.read_text())
            recorded = stopped(browser, "Point hebdo")
            failed = one_told(browser, mark, lambda t: "member=Notify" in t)
            check("titled, its minutes failed: one notification, the failure's, naming the meeting by its title — the transcript not told on its own",
                  recorded and failed and not focused(browser) and "Transcription prête" not in told(mark)
                  and "Compte rendu prêt" not in told(mark) and "Point hebdo" in told(mark) and not names(told(mark)), seen(mark))
            (WORK / "fail-minutes").unlink()

            # 4. No model where the settings name one: the transcript cannot start, the meeting's
            # last step; then its program missing. Each told once, naming the meeting (D92).
            # The settings changed where they stand, the meetings' folder kept: written whole without it,
            # the meetings went to the default folder, none of them seen here (#824).
            written = window.file.read_text()
            window.file.write_text(written.replace(str(model), str(WORK / "telling-absent.bin")))
            elsewhere(browser)
            mark = len(notified.read_text())
            recorded = stopped(browser)
            missing = one_told(browser, mark, lambda t: "member=Notify" in t)
            check("no model: one notification, what to do, naming the meeting",
                  recorded and missing and not focused(browser) and "modèle manquant" in told(mark)
                  and "Placez le moteur de transcription" in told(mark) and names(told(mark)), why(browser, recorded, missing, mark))
            window.file.write_text(written)
            elsewhere(browser)
            HEARING.chmod(0o644)
            mark = len(notified.read_text())
            recorded = stopped(browser)
            unstarted = one_told(browser, mark, lambda t: "member=Notify" in t)
            HEARING.chmod(0o755)
            check("its transcription program cannot start: one notification, what to do, naming the meeting",
                  recorded and unstarted and not focused(browser) and "Kitokey ne peut pas transcrire" in told(mark)
                  and "réinstallez Kitokey" in told(mark) and names(told(mark)), why(browser, recorded, unstarted, mark))

            # 5. Its minutes not started — nobody named to write them: the transcript's end is the last
            # step's, one notification still, D25's, saying what to do and naming the meeting (D25, D92).
            chosen = 'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
            assert chosen in window.file.read_text(), window.file.read_text()
            # Before it, kitokey-llm named and its model not here: waited for, never said failed nor confidential (#1824).
            own = f'minutes_provider = "{LLM_MARKER}"\nminutes_model = "{LLM_MODEL}"\n'
            window.file.write_text(window.file.read_text().replace(chosen, own))
            elsewhere(browser)
            mark = len(notified.read_text())
            recorded = stopped(browser)
            waits = one_told(browser, mark, lambda t: "member=Notify" in t)
            check("kitokey-llm named, its model not here: one notification, the summary waits for its engine, never said confidential (#1824)",
                  recorded and waits and "Le compte rendu attend son moteur" in told(mark) and "onfidentiel" not in told(mark)
                  and names(told(mark)), why(browser, recorded, waits, mark))
            elsewhere(browser)
            mark = len(notified.read_text())
            recorded = stopped(browser, confidential=True)
            waits = one_told(browser, mark, lambda t: "member=Notify" in t)
            check("the same of a confidential meeting: one notification, and it says why the summary waits (D60, #1824)",
                  recorded and waits and "Le compte rendu attend son moteur" in told(mark) and "Réunion confidentielle" in told(mark)
                  and names(told(mark)), why(browser, recorded, waits, mark))
            window.file.write_text(window.file.read_text().replace(own, ""))
            elsewhere(browser)
            mark = len(notified.read_text())
            recorded = stopped(browser)
            asked = one_told(browser, mark, lambda t: "member=Notify" in t)
            check("its minutes not started: one notification, what to do for them, naming the meeting — the transcript not told on its own",
                  recorded and asked and "Transcription prête" not in told(mark) and "Aucun modèle choisi" in told(mark)
                  and "Choisissez-en un dans les Réglages" in told(mark) and names(told(mark)), why(browser, recorded, asked, mark))

            # 6. The same with Kitokey's window focused: nothing told, the window says it — Settings,
            # where the model is chosen.
            other.terminate()
            other.wait(timeout=10)
            other = None
            check("Kitokey's window has the focus again", wait_for(browser, focused, 10))
            browser.execute_script("location.hash = '#/'")
            mark = len(notified.read_text())
            recorded = stopped(browser)
            shown = wait_for(browser, lambda b: b.execute_script("return location.hash") == "#/settings/listening" and idle(b), 20)
            time.sleep(2)
            check("its minutes not started, a window of Kitokey focused: nothing told, the window opened on Settings",
                  recorded and shown and focused(browser) and not sent(mark), why(browser, recorded, shown, mark))
    finally:
        HEARING.chmod(0o755)
        (WORK / "fail-minutes").unlink(missing_ok=True)
        if other is not None:
            other.terminate()
            other.wait(timeout=10)
        for monitor in monitors:
            monitor.terminate()
            monitor.wait(timeout=10)


def page_said_once(now: dt.datetime) -> None:
    """DN. A refusal of the page — the trash, the folder, an export, a send, « Confidentielle » — is said in one banner
    above the tabs: an alert, the design system's warning banner, one sentence at a time, the last replacing the one
    before; the focus where it was; gone once the next action of the page succeeds, never by a timer (D121 4b-2b,
    criterion 5; WCAG 2.2.1, 4.1.3)."""
    print("DN. a refusal of the page said in one banner above the tabs, the last one alone, gone at the next success (D121 4b-2b)")
    meetings = WORK / "page-said"
    folder = meetings / "2026-11-24_15-00"
    session(folder, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    (folder / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":4.0,"end":7.0,"text":"On valide le devis."}\n'
        '{"type":"complete","duration":20.0}\n')
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v3\nmade: 2026-11-24T15:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    # The shell refuses what the page asks, as each refusal comes: the export and « Confidentielle ».
    stub = ("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
            " asked === 'export_file_chosen' ? Promise.resolve('/nowhere/refused.pdf')"
            " : asked === 'meeting_export' ? Promise.reject('REFUS export')"
            " : asked === 'confidential_set' && window.refuseSecret ? Promise.reject('REFUS secret') : real.invoke(asked, ...rest)};"
            " window.refuseSecret = true; window.restore = () => { window.__TAURI__.core = real; };")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-open") and b.find_elements(By.ID, "confidential-switch"), 10)
        time.sleep(0.4)
        banner = page_said(browser)
        check("nothing refused: the page's banner hidden, nothing said", not banner.get("shown") and banner.get("text", "") == "", banner)
        browser.execute_script(stub)
        press(browser, "share-open")
        wait_for(browser, lambda b: b.find_elements(By.ID, "share-pdf") and b.find_element(By.ID, "share-pdf").is_displayed(), 3)
        press(browser, "share-pdf")
        said = wait_for(browser, lambda b: page_said(b).get("text", "") != "", 5)
        banner = page_said(browser)
        where = browser.execute_script("const a = document.activeElement; return [a?.id ?? null, !!a?.closest('#page-said')]")
        check("an export refused: said in one banner above the tabs, an alert, the warning banner, never in the header",
              said and banner.get("shown") and banner.get("role") == "alert" and banner.get("banner") and banner.get("above") and not banner.get("head")
              and "REFUS export" in banner.get("text", ""), banner)
        check("the focus not moved to the banner: on « Partager », where its menu gives it back", where == ["share-open", False], where)
        violations = axe_violations(browser)
        check("the page with its banner shown: no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
        # #1357: a fade that starts while axe measures — as the arrival's did, under load — is no finding of axe's:
        # it measures the page at rest. The meeting's head made to fade from 0.4 as axe.run begins, slowly enough to be
        # mid-fade whenever axe reads its colours (a 120 ms fade begun on a timer ended before or after: no red, #1357).
        browser.execute_script("const run = axe.run; axe.run = function (...asked) { axe.run = run;"
                               " document.querySelector('.meeting-head').style.animation = 'page-arrives 5s linear';"
                               " return run.apply(this, asked); }")
        fading = axe_violations(browser)
        browser.execute_script("document.querySelector('.meeting-head').style.animation = ''")
        check("a fade begun while axe measures: axe measures the page at rest, no violation (#1357)", fading == [], fading)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d121-page-said-1100-{theme}", theme)
        # « Confidentielle » refused next: its sentence replaces the export's, one at a time.
        browser.find_element(By.ID, "confidential-switch").click()
        replaced = wait_for(browser, lambda b: "Impossible de marquer la réunion comme confidentielle" in page_said(b).get("text", ""), 5)
        banner = page_said(browser)
        check("« Confidentielle » refused: its sentence alone, the export's gone", replaced and "REFUS export" not in banner.get("text", ""), banner)
        # Still said after a few seconds: no timer takes it away (WCAG 2.2.1).
        time.sleep(4)
        check("still said 4 s later: never taken away by a timer", "Impossible de marquer" in page_said(browser).get("text", ""), page_said(browser))
        # Drawn again (the window coming forward): still said.
        browser.execute_script("window.__old = document.getElementById('meeting-details'); refresh()")
        wait_for(browser, lambda b: b.execute_script("const t = document.getElementById('meeting-details'); return !!t && t !== window.__old"), 10)
        check("the same meeting drawn again: still said", "Impossible de marquer" in page_said(browser).get("text", ""), page_said(browser))
        # The next action of the page succeeds: the banner gone.
        browser.execute_script("window.refuseSecret = false")
        browser.find_element(By.ID, "confidential-switch").click()
        gone = wait_for(browser, lambda b: (folder / "confidential").exists() and not page_said(b).get("shown"), 5)
        check("« Confidentielle » then saved: the banner gone, nothing said", gone and page_said(browser).get("text", "") == "", page_said(browser))
        browser.execute_script("window.restore()")
