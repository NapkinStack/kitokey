"""The window's e2e: « Agenda »'s panel and « Détails de la réunion » as the accepted boards draw them (D264)."""
from __future__ import annotations
import datetime as dt
import json
import re
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import TOKEN_COLOUR, axe_violations, contrast, layout_audit, ring_audit_sees, rows_audit_sees, shot_themed
from e2e.page import PLACEHOLDER_FITS, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for

# « Détails de la réunion » as shown: its name, the day's leaf and its sentence, when, who spoke — each a mark and a name —,
# and what it holds, nothing folding it.
DETAILS = ("const d = document.getElementById('meeting-details'); if (!d?.getClientRects().length) return null;"
           " const text = (e) => e?.textContent ?? null, seen = (id) => !!d.querySelector(`#${id}`)?.checkVisibility();"
           " return {name: text(document.getElementById(d.getAttribute('aria-labelledby'))), folds: !!d.closest('details') || !!d.querySelector('summary'),"
           "  leaf: [...d.querySelectorAll('.leaf > *')].map(text), day: text(d.querySelector('.details-text > b')), when: text(d.querySelector('.details-text > .says')),"
           "  spoke: text(d.querySelector('.details-who > .says')), people: [...d.querySelectorAll('.people .person')].map((p) => [p.querySelector('svg') ? 'group' : text(p.querySelector('.initial')), text(p.lastElementChild)]),"
           "  controls: ['context-toggle', 'meeting-language', 'open-folder'].map(seen)}")
# The panel as shown: the two weeks, each day's marks; the cards — the leaf, the date in full, what, who, the box, what was said, what was done.
PANEL = ("const d = document.getElementById('dates'); if (!d?.open) return null; const text = (e) => e?.textContent ?? null;"
         " const marked = (c) => [...d.querySelectorAll(`.strip-day.${c}`)].map((e) => text(e.querySelector('b')));"
         " return {days: d.querySelectorAll('.strip-day').length, meeting: marked('is-meeting'), dated: marked('has-date'), chosen: marked('is-chosen'), later: text(d.querySelector('.dates-later')),"
         "  count: text(d.querySelector('.dates-count')), all: text(document.getElementById('dates-all')), google: [text(document.getElementById('dates-google')), document.getElementById('dates-google').disabled],"
         "  ics: [text(document.getElementById('dates-ics')), document.getElementById('dates-ics').disabled],"
         "  cards: [...d.querySelectorAll('.dates-item')].map((i) => ({leaf: [...i.querySelectorAll('.leaf > *')].map(text), when: text(i.querySelector('.dates-when')), what: text(i.querySelector('.dates-text > b')),"
         "   who: text(i.querySelector('.person > span')), ticked: i.querySelector('input').checked, passage: text(i.querySelector('.dates-passage')), heard: i.querySelector('details')?.open ?? null, glyph: i.querySelector('summary')?.firstElementChild.matches('svg.disclosure') ?? null, done: i.querySelector('.dates-done')?.checkVisibility() ? text(i.querySelector('.dates-done')) : null}))}")
# Each word shown in a box with the ground behind it, as rendered: 4.5:1, 3:1 for the icons and the marks' edges.
COLOURS = ("const box = document.getElementById(arguments[0]); const ground = (e) => { for (let x = e; x; x = x.parentElement) { const b = getComputedStyle(x).backgroundColor;"
           "  if (b !== 'rgba(0, 0, 0, 0)' && b !== 'transparent') return b; } return 'rgb(255, 255, 255)'; };"
           " const seen = (e) => e.checkVisibility() && !e.closest('.unseen, .tooltip, :disabled');"
           " const words = [...box.querySelectorAll('*')].filter((e) => seen(e) && [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim()))"
           "  .map((e) => [4.5, `${e.className} ${e.textContent.slice(0, 24)}`, getComputedStyle(e).color, ground(e)]);"
           " const drawn = [...box.querySelectorAll('svg')].filter(seen).map((e) => [3, `svg ${e.dataset.icon ?? ''}`, getComputedStyle(e).stroke, ground(e)]);"
           " const edges = [...box.querySelectorAll('.initial')].filter(seen).map((e) => [3, 'initial', getComputedStyle(e).borderTopColor, ground(e)]);"
           " return [...words, ...drawn, ...edges]")
# Each date's box: who draws it, its sides, its edge and its card's ground, its tick and its own ground, whether ticked.
BOXES = ("const rgb = (c) => c.match(/[\\d.]+/g).slice(0, 3).map(Number);"
         " return [...document.querySelectorAll('#dates .dates-what > input')].map((e) => { const s = getComputedStyle(e), r = e.getBoundingClientRect(), card = getComputedStyle(e.closest('.dates-item')), tick = getComputedStyle(e, '::before');"
         "  return [s.appearance, [Math.round(r.width), Math.round(r.height)], rgb(s.borderTopColor), rgb(card.backgroundColor), rgb(tick.backgroundColor), rgb(s.backgroundColor), e.checked && tick.content !== 'none']; })")
# What passes its box, and the page's own sideways scroll; the panel's buttons within the window.
FITS = ("const box = document.getElementById(arguments[0]), r = box.getBoundingClientRect();"
        " const over = [...box.querySelectorAll('*')].filter((e) => e.checkVisibility() && !e.closest('.tooltip, .unseen, .setting') && e.getClientRects().length && (e.getBoundingClientRect().right > r.right + 0.5 || e.getBoundingClientRect().left < r.left - 0.5));"
        " const g = document.getElementById('dates-google')?.getBoundingClientRect(), body = box.querySelector('.dates-body');"
        " return {out: over.map((e) => e.className?.baseVal ?? e.className), sideways: document.documentElement.scrollWidth > innerWidth || (!!body && body.scrollWidth > body.clientWidth),"
        "  inside: r.left >= 0 && r.right <= innerWidth && (!g || (r.top >= 0 && r.bottom <= innerHeight && g.bottom <= r.bottom && g.top >= r.top))}")
# What the transcript's head shows, in its order: its name, the middle of its height, its width.
HEAD = ("return [...document.querySelectorAll('#meeting .transcript > .top > *')].filter((e) => e.getBoundingClientRect().width > 0).map((e) => { const r = e.getBoundingClientRect();"
        " return [(e.id || e.querySelector('button, input')?.id) ?? e.className, Math.round(r.top + r.height / 2), Math.round(r.width)]; })")
SAID = {
    "fr": {"details": "Détails de la réunion", "search": "Rechercher dans le texte", "leaf": ["lun", "14", "déc"], "day": "Lundi 14 décembre 2026", "when": "De 10:00 à 11:05 · 1 h 05", "spoke": "3 personnes ont parlé",
           "me": ["V", "Vous"], "voice": ["1", "Voix 1"], "unheard": "Les personnes qui ont parlé s’afficheront ici après la transcription.", "at": "10:00",
           "tomorrow": ["mar", "15", "déc"], "full": "mardi 15 décembre 2026", "later": "et 1 plus tard", "count": "4 dates", "all": "Tout choisir", "nothing": "Ne rien choisir",
           "google": ["Ouvrir dans Google Agenda", "Ouvrir 1 date dans Google Agenda", "Ouvrir 4 dates dans Google Agenda"], "ics": "Fichier d’agenda (.ics)", "opened": "Ouverte dans Google Agenda", "saved": "Enregistrée dans {}"},
    "en": {"details": "Meeting details", "search": "Search the transcript", "leaf": ["Mon", "14", "Dec"], "day": "Monday, December 14, 2026", "when": "10:00 AM to 11:05 AM · 1 h 05", "spoke": "3 people spoke",
           "me": ["Y", "You"], "voice": ["1", "Voice 1"], "unheard": "The people who spoke will show here after the transcript.", "at": "10:00 AM",
           "tomorrow": ["Tue", "15", "Dec"], "full": "Tuesday, December 15, 2026", "later": "and 1 later", "count": "4 dates", "all": "Select all", "nothing": "Select none",
           "google": ["Open in Google Calendar", "Open 1 date in Google Calendar", "Open 4 dates in Google Calendar"], "ics": "Calendar file (.ics)", "opened": "Opened in Google Calendar", "saved": "Saved in {}"},
}
ACTIONS = ("- Prévenir le support du report de l’export — Hugo — demain [00:04]\n- Préparer les notes de version — Camille — mercredi\n"
           "- Ouvrir une version de test aux deux clients — Camille — vendredi [00:08]\n- Relire le contrat — non précisé — 12 janvier\n")


def lines(voices: tuple[str | None, str | None], remote: bool = True) -> str:
    said = [("local", None, 0.0, 3.0, "On commence ?")]
    if remote:
        said += [("remote", voices[0], 4.0, 7.0, "Pour l’export, Hugo prévient le support dès demain."), ("remote", voices[1], 8.0, 11.0, "La version de test est prête vendredi.")]
    made = [{"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-small", "language": "fr", "context": None}]
    made += [{"type": "segment", "speaker": "me" if track == "local" else "others", "track": track, "voice": voice, "start": start, "end": end, "text": text} for track, voice, start, end, text in said]
    return "".join(json.dumps(one, ensure_ascii=False) + "\n" for one in [*made, {"type": "complete", "duration": 12.0}])


def meeting(folder: Path, transcript: str | None, voices: dict | None = None, minutes: float | None = 65, actions: str = "") -> Path:
    session(folder, dt.datetime(2026, 12, 14, 10, 0).astimezone(), minutes, {"local.wav": 1000, "remote.wav": 1000}, form="v3")
    if transcript:
        (folder / "transcript.jsonl").write_text(transcript)
    if voices:
        (folder / "speakers.json").write_text(json.dumps({"voices": voices}))
    if actions:
        (folder / "minutes.md").write_text("---\ncontract: minutes/v3\nmade: 2026-12-14T11:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
                                           f"## 1.\n\nL’export suit.\n\n## 2.\n\n{actions}\n## 3.\n\n- Rien\n")
    return folder


# D260, D247's board 11: a format with a section of the person's own, « Date », after the actions: a clear date, the event of
# an action in other words, two dates, and one in an item under another; the first section's sentence names none, and what
# the actions' section says under its table is not another section's.
OTHER_SECTION = ("---\ncontract: minutes/v5\nmade: 2026-12-14T11:30:00+01:00\nprovider: \"local\"\nmodel: \"m\"\ncontext: null\nstructure: point_produit\n"
                 'sections: [{"id": "resume", "about": "Résumé"}, {"id": "actions", "about": "Actions"}, {"id": "date", "about": "Date"}]\nactions: actions\n---\n\n'
                 "## Résumé\n\nLe support compte moins de demandes.\n\n## Actions\n\n- Ouvrir une version de test aux deux clients — Camille — vendredi [00:08]\n\n"
                 "Bilan des actions mercredi prochain.\n\n"
                 "## Date\n\n- Réunion de suivi : lundi prochain [00:04]\n- Version de test : vendredi [00:08]\n- Point budget : mardi ou jeudi\n"
                 "- Comité de pilotage\n  - Démo du tableau de bord : vendredi\n")


def any_section(browser, folder: Path, where: str, short: str, theme: str) -> None:
    """D260: a clear date of any section offered in the same panel; an event named twice, once; a file's events told apart."""
    offered = "const b = document.getElementById('dates-open'); return b && !b.hidden ? b.querySelector('.count')?.textContent : null"
    browser.execute_script("location.hash = '#/meeting/' + arguments[0]", folder.name)
    wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name === arguments[0]", folder.name) and b.execute_script(offered), 10)
    count = browser.execute_script(offered)
    cards = []
    if count:
        press(browser, "dates-open")
        wait_for(browser, lambda b: (b.execute_script(PANEL) or {}).get("cards"), 5)
        cards = (browser.execute_script(PANEL) or {}).get("cards") or []
    full = {"fr": "lundi 21 décembre 2026", "en": "Monday, December 21, 2026"}[short]
    named = [["a", "Ouvrir une version de test aux deux clients"], ["l", "Démo du tableau de bord : vendredi"], ["l", "Réunion de suivi : lundi prochain"]]
    check(f"{where}: a section of the person's own names two clear dates: counted by « Agenda », each its line, its date in full, its passage, nothing ticked; "
          "the event an action names too, once, the action's; an item's date offered by it alone, not by the item it is under; "
          "two dates in one line, nothing; a sentence under the actions' table, nothing (D260)",
          count == "3" and [[c["what"], c["who"], c["ticked"]] for c in cards] == [[named[0][1], "Camille", False], [named[1][1], None, False], [named[2][1], None, False]]
          and cards[2]["when"].startswith(full) and "Hugo prévient le support" in (cards[2]["passage"] or ""), [count, cards])
    if len(cards) != 3:
        return
    # The panel opened, no longer opening.
    wait_for(browser, lambda b: b.execute_script("return document.getAnimations().every((a) => a.playState !== 'running')"), 3)
    layout_audit(browser, f"d260-dates-{short}-{theme}")
    shot_themed(browser, f"d260-dates-{short}-{theme}", theme)
    # One of the two of that Friday opened, the panel drawn again by another day of the meeting, then by its own.
    browser.execute_script("document.getElementById('dates-box-0').click()")
    press(browser, "dates-google")
    done = lambda: [c["done"] for c in (browser.execute_script(PANEL) or {}).get("cards") or []]
    opened = wait_for(browser, lambda b: any(done()), 5)
    for iso, first in (("2026-12-21", "25"), ("2026-12-14", "18")):
        browser.execute_script("const d = document.getElementById('dates-day'); d.value = arguments[0]; d.dispatchEvent(new Event('change', {bubbles: true}))", iso)
        wait_for(browser, lambda b: ((b.execute_script(PANEL) or {}).get("cards") or [{"leaf": [None] * 3}])[0]["leaf"][1] == first, 5)
    check(f"{where}: two events of one day, one opened: said on its card alone, the panel drawn again (D260, D264)",
          opened and done() == [SAID[short]["opened"], None, None], [opened, done()])
    ics = WORK / f"any-section-{short}.ics"
    ics.unlink(missing_ok=True)
    browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
                           " asked === 'dates_file_chosen' ? Promise.resolve(arguments[0]) : real.invoke(asked, ...rest)}", str(ics))
    press(browser, "dates-all")
    press(browser, "dates-ics")
    wait_for(browser, lambda b: ics.is_file() and not b.find_elements(By.ID, "dates"), 10)
    # What `kitokey-export` is given, which makes each event's UID of its `id`; the file itself is its stand-in's.
    asked = WORK / "export-input"
    given = json.loads(asked.read_text()).get("dates") if ics.is_file() and asked.is_file() else None
    held = [[one["id"][:1], one["what"]] for one in given or []]
    check(f"{where}: all saved in one file, each its own event, the action's and the lines' (D260, exporting/v1 `id`)",
          held == named and len({one["id"] for one in given}) == 3, given)


def measured(browser, box: str, where: str, theme: str) -> None:
    """The box read as it is shown: each word and icon's contrast, then axe."""
    rgb = lambda colour: [float(x) for x in re.findall(r"[\d.]+", colour)[:3]]
    read = [(what, need, round(contrast(rgb(colour), rgb(behind)), 2)) for need, what, colour, behind in browser.execute_script(COLOURS, box)]
    check(f"{where}: each word at 4.5:1, each icon and each mark's edge at 3:1 at least on its ground (WCAG 2.2 SC 1.4.3, 1.4.11)",
          len(read) >= 10 and all(ratio >= need for _, need, ratio in read), sorted(read, key=lambda one: one[2] / one[1])[:6])
    violations = axe_violations(browser)
    check(f"{where}: axe finds no violation of WCAG 2.2 A and AA", violations == [], violations)


def calendar_and_details(now: dt.datetime) -> None:
    """EQ. D264, D247's boards 10 and 16: « Détails de la réunion » always shown, the day as a calendar's leaf, start to end,
    who spoke from the voices heard, its three controls under; « Agenda »'s panel, the two weeks of the meeting at a glance,
    a card per date pressed whole, its passage folded under it, the buttons that say how many, what was done said on the
    card; a date any other section names offered there too (D260). Nothing ticked in advance; measured in both themes and languages at 420, 1100 and 1440 px, axe; by the keyboard."""
    print("EQ. « Agenda » and « Détails de la réunion » as the accepted boards draw them, nothing lost (D264)")
    browsed = WORK / "browsed.txt"
    for language, short, theme in (("fr_FR.UTF-8", "fr", "light"), ("en_US.UTF-8", "en", "dark")):
        said = SAID[short]
        meetings = WORK / f"calendar-details-{short}"
        whole = meeting(meetings / "2026-12-14_10-00", lines(("1", "2")), {"remote/1": "Hugo", "remote/2": "Camille"}, actions=ACTIONS)
        # The line of nobody told comes first: still said last.
        untold = meeting(meetings / "2026-12-14_10-01", lines((None, "1")))
        alone = meeting(meetings / "2026-12-14_10-02", lines((None, None), remote=False))
        cut = meeting(meetings / "2026-12-14_10-03", None, minutes=None)
        other = meeting(meetings / "2026-12-14_10-04", lines(("1", "2")), {"remote/1": "Hugo", "remote/2": "Camille"})
        (other / "minutes.md").write_text(OTHER_SECTION)
        browsed.unlink(missing_ok=True)
        window = Window(meetings, language, 'after = "nothing"\nreminder = false\n')
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        with window as browser:
            def page(folder):
                browser.execute_script("location.hash = '#/meeting/' + arguments[0]", folder.name)
                wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name === arguments[0] && !!document.getElementById('meeting-details')", folder.name), 10)
                return browser.execute_script(DETAILS)
            panel = lambda: browser.execute_script(PANEL) or {"cards": [], "google": [None, None], "ics": [None, None]}
            where = f"{short}, {theme}"
            browser.set_window_size(1100, 800)
            got = page(whole)
            check(f"{where}: « {said['details']} » always shown: the day as a leaf and in full, start to end, who spoke, its three controls (D264)",
                  got == {"name": said["details"], "folds": False, "leaf": said["leaf"], "day": said["day"], "when": said["when"], "spoke": said["spoke"],
                          "people": [said["me"], ["H", "Hugo"], ["C", "Camille"]], "controls": [True, True, True]}, got)
            owners = browser.execute_script(
                TOKEN_COLOUR + "const m = document.getElementById('meeting');"
                " return [[...m.querySelectorAll('table.actions .who:not(.unsettled)')].map((c) => [c.textContent, getComputedStyle(c).color]), token('--color-voice-others', m), token('--color-voice-you', m)]")
            check(f"{where}: « Actions »: Hugo and Camille in the others' colour, as in the transcript, never in the blue of « {said['me'][1]} » (PDR-0008, D289)",
                  [name for name, _ in owners[0]] == ["Hugo", "Camille", "Camille"] and all(colour == owners[1] != owners[2] for _, colour in owners[0]), owners)
            measured(browser, "meeting-details", f"{where}, details", theme)
            ring_audit_sees(browser, where)
            rows_audit_sees(browser, where)
            for width in (1440, 1100, 420):
                browser.set_window_size(width, 800)
                time.sleep(0.5)
                fits = browser.execute_script(FITS, "meeting-details")
                check(f"{where}, details, {width} px: nothing past the card nor the window (D264)", fits == {"out": [], "sideways": False, "inside": True}, fits)
                if width == 1440:
                    # Each thing the transcript's head shows: its name, the middle of its height; the search's own width.
                    head = browser.execute_script(HEAD)
                    check(f"{where}, 1440 px: the transcript's title, its search and its four icons on one line (D289)",
                          len(head) == 6 and max(at for _, at, _ in head) - min(at for _, at, _ in head) <= 2, head)
                    got = browser.execute_script(PLACEHOLDER_FITS, "search")
                    print(f"    measured: {where}, 1440 px, the search's room {got['room']} px; « {got['text']} » leaves {got['room'] - got['needs']} px")
                    check(f"{where}, 1440 px: the search's sentence whole in its field, beside the four icons (D289)",
                          got["text"] == said["search"] and got["needs"] <= got["room"] and got["scroll"][0] <= got["scroll"][1], got)
                layout_audit(browser, f"d264-details-{width}-{short}-{theme}")
                shot_themed(browser, f"d264-details-{width}-{short}-{theme}", theme)
            browser.set_window_size(1100, 800)
            time.sleep(0.5)
            # A voice given its name on the transcript: who spoke says it at once.
            got = page(untold)
            check(f"{where}: a voice not named, a line of nobody told: « {said['voice'][1]} », then the others, never a count that would guess (D264)",
                  got and [got["spoke"], got["people"][:2], len(got["people"]), got["people"][-1][0]] == [None, [said["me"], said["voice"]], 3, "group"], got)
            browser.execute_script("[...document.querySelectorAll('#meeting .transcript .lines .who.remote')].at(-1)?.click()")
            named = wait_for(browser, lambda b: b.find_elements(By.ID, "voice-name"), 5)
            if named:
                browser.find_element(By.ID, "voice-name").send_keys("Inès", Keys.ENTER)
            known = wait_for(browser, lambda b: ["I", "Inès"] in ((b.execute_script(DETAILS) or {}).get("people") or []), 5)
            check(f"{where}: the voice named on a line: the details say « Inès » at once (D264)", named and known, browser.execute_script(DETAILS))
            # The two sides named by their own panel.
            press(browser, "speakers-open")
            for field, name in (("speaker-me", "Léa"), ("speaker-others", "Nadia")):
                browser.execute_script("document.getElementById(arguments[0]).value = arguments[1]", field, name)
            press(browser, "speakers-save")
            people = [["L", "Léa"], ["I", "Inès"], ["N", "Nadia"]]
            known = wait_for(browser, lambda b: (b.execute_script(DETAILS) or {}).get("people") == people, 5)
            check(f"{where}: both sides named: the details say « Léa » and « Nadia » at once (D264)", known, browser.execute_script(DETAILS))
            got = page(alone)
            check(f"{where}: the microphone's side alone: « {said['me'][1]} », no count of a room nobody told apart (D264)", got and [got["spoke"], got["people"]] == [None, [said["me"]]], got)
            got = page(cut)
            check(f"{where}: no transcript, no end: when it began, who will show later (D264)", got and [got["when"], got["spoke"], got["people"]] == [said["at"], said["unheard"], []], got)
            shot_themed(browser, f"d264-details-unheard-{short}-{theme}", theme)
            # « Agenda »'s panel.
            page(whole)
            wait_for(browser, lambda b: b.execute_script("const b = document.getElementById('dates-open'); return !!b && !b.hidden"), 10)
            press(browser, "dates-open")
            wait_for(browser, lambda b: panel()["cards"], 5)
            got = panel()
            whats = ["Prévenir le support du report de l’export", "Préparer les notes de version", "Ouvrir une version de test aux deux clients", "Relire le contrat"]
            check(f"{where}: the meeting's two weeks, its day and the dates marked, « {said['later']} »; nothing ticked, both buttons waiting (D264)",
                  {k: got.get(k) for k in ("days", "meeting", "dated", "chosen", "later", "count", "all", "google", "ics")}
                  == {"days": 14, "meeting": ["14"], "dated": ["15", "16", "18"], "chosen": [], "later": said["later"], "count": said["count"], "all": said["all"],
                      "google": [said["google"][0], True], "ics": [said["ics"], True]}, got)
            check(f"{where}: a card per date, by date: its leaf, the date in full for who hears it, what, who, its passage folded behind the one disclosure glyph (D156, D264)",
                  [[c["what"], c["who"], c["ticked"], c["heard"], c["done"]] for c in got["cards"]]
                  == [[whats[0], "Hugo", False, False, None], [whats[1], "Camille", False, None, None], [whats[2], "Camille", False, False, None], [whats[3], None, False, None, None]]
                  and [c["glyph"] for c in got["cards"]] == [True, None, True, None] and got["cards"][0]["leaf"] == said["tomorrow"] and got["cards"][0]["when"].startswith(said["full"]) and "demain" in (got["cards"][0]["passage"] or ""), got["cards"])
            # The card pressed on its words, not on its box.
            browser.execute_script("document.querySelector('#dates .dates-text > b')?.click()")
            got = panel()
            check(f"{where}: the card pressed anywhere: ticked, its day filled, « {said['google'][1]} » (D264)",
                  [[c["ticked"] for c in got["cards"]], got.get("chosen"), got["google"], got["ics"][1]] == [[True, False, False, False], ["15"], [said["google"][1], False], False], got)
            time.sleep(0.4)
            boxes = [[drawn, side, round(contrast(edge, behind), 2), round(contrast(mark, fill), 2) if ticked else None] for drawn, side, edge, behind, mark, fill, ticked in browser.execute_script(BOXES)]
            check(f"{where}, panel: each box 20 px, drawn by Kitokey, its edge 3:1 at least on its card, its tick 3:1 on the box (WCAG 2.2 SC 1.4.11, #1310, D264)",
                  len(boxes) == 4 and all(drawn == "none" and side == [20, 20] and edge >= 3 for drawn, side, edge, _ in boxes) and [mark is None for *_, mark in boxes] == [False, True, True, True] and boxes[0][3] >= 3, boxes)
            measured(browser, "dates", f"{where}, panel, a card ticked", theme)
            for width in (1440, 1100, 420):
                browser.set_window_size(width, 800)
                time.sleep(0.5)
                fits = browser.execute_script(FITS, "dates")
                check(f"{where}, panel, {width} px: nothing past it, no sideways scroll, its buttons in the window (D264)", fits == {"out": [], "sideways": False, "inside": True}, fits)
                layout_audit(browser, f"d264-dates-{width}-{short}-{theme}")
                shot_themed(browser, f"d264-dates-{width}-{short}-{theme}", theme)
            browser.set_window_size(1100, 800)
            time.sleep(0.5)
            # By the keyboard alone: all, none, a passage, a box, then the destination.
            def key(element: str, pressed: str) -> None:
                browser.execute_script("(document.getElementById(arguments[0]) ?? document.querySelector(arguments[0]))?.focus()", element)
                ActionChains(browser).send_keys(pressed).perform()
            key("dates-all", Keys.ENTER)
            every = panel()
            key("dates-all", Keys.ENTER)
            none = panel()
            key("#dates .dates-heard > summary", Keys.ENTER)
            key("dates-box-0", Keys.SPACE)
            got = panel()
            check(f"{where}: by the keyboard: « {said['all']} », « {said['nothing']} », a passage opened, a card ticked (D264, WCAG 2.2 SC 2.1.1)",
                  [[c["ticked"] for c in every["cards"]], every.get("all"), every["google"]] == [[True] * 4, said["nothing"], [said["google"][2], False]]
                  and [[c["ticked"] for c in none["cards"]], none.get("all"), none["google"]] == [[False] * 4, said["all"], [said["google"][0], True]]
                  and got["cards"] and got["cards"][0]["heard"] is True and got["cards"][0]["ticked"] is True, [every, none, got])
            key("dates-google", Keys.ENTER)
            opened = wait_for(browser, lambda b: browsed.exists() and browsed.read_text().count("\n") == 1 and panel()["cards"] and panel()["cards"][0]["done"], 5)
            got = [[c["ticked"] for c in panel()["cards"]], [c["done"] for c in panel()["cards"]], panel()["google"], browser.execute_script("return document.activeElement.id")]
            check(f"{where}: opened there: said on its card, its tick taken off, the focus on the cards, never lost (D264, WCAG 2.2 SC 2.4.3)",
                  opened and got == [[False] * 4, [said["opened"], None, None, None], [said["google"][0], True], "dates-box-0"], got)
            measured(browser, "dates", f"{where}, panel, a date opened", theme)
            # The meeting's day moved, then put back: what was opened is that date, not the one the line names now.
            moved = []
            for iso, first in (("2026-12-21", "22"), ("2026-12-14", "15")):
                browser.execute_script("const d = document.getElementById('dates-day'); d.value = arguments[0]; d.dispatchEvent(new Event('change', {bubbles: true}))", iso)
                wait_for(browser, lambda b: panel()["cards"] and panel()["cards"][0]["leaf"][1] == first, 5)
                moved.append([[c["leaf"][1], c["done"]] for c in panel()["cards"][:1]])
            check(f"{where}: another day of the meeting, another date: not said opened; its day put back, said again (D264)",
                  moved == [[["22", None]], [["15", said["opened"]]]], moved)
            shot_themed(browser, f"d264-dates-opened-{short}-{theme}", theme)
            # Another saved in a file: said on its card once the panel is opened again.
            ics = WORK / f"calendar-details-{short}.ics"
            ics.unlink(missing_ok=True)
            browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = {...real, invoke: (asked, ...rest) =>"
                                   " asked === 'dates_file_chosen' ? Promise.resolve(arguments[0]) : real.invoke(asked, ...rest)}", str(ics))
            key("dates-box-1", Keys.SPACE)
            key("dates-ics", Keys.ENTER)
            closed = wait_for(browser, lambda b: ics.is_file() and not b.find_elements(By.ID, "dates"), 10)
            focused = browser.execute_script("return document.activeElement.id")
            press(browser, "dates-open")
            wait_for(browser, lambda b: panel()["cards"], 5)
            got = [[c["done"] for c in panel()["cards"]], [c["ticked"] for c in panel()["cards"]]]
            check(f"{where}: opened again, each card says what was done with it, nothing ticked (D264)",
                  closed and focused == "dates-open" and got == [[said["opened"], said["saved"].replace("{}", ics.name), None, None], [False] * 4], [closed, focused, got])
            # From a card: on the button to close, Escape first hides its tooltip (D165, WCAG 2.2 SC 1.4.13).
            key("dates-box-0", Keys.ESCAPE)
            gone = wait_for(browser, lambda b: not b.find_elements(By.ID, "dates"), 5)
            check(f"{where}: Escape closes it, the focus back on « Agenda »", gone and browser.execute_script("return document.activeElement.id") == "dates-open",
                  [gone, browser.execute_script("return document.activeElement?.id")])
            any_section(browser, other, where, short, theme)
