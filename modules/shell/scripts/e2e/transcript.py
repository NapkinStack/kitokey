"""The window's e2e: transcript (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import hashlib
import json
import math
import struct
import time
import urllib.request
import wave
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import LESS_MOTION, TOKEN_COLOUR, axe_violations, composed, contrast, shot, shot_themed
from e2e.page import REDO_DIALOG, press, redo_closed, redo_open, show_tab
from e2e.report import check
from e2e.standins import BY_OWN_ENGINE, LLM_MODEL, WORK, own_engine
from e2e.window import Window, asking_less_motion, session, wait_for



# The row of steps at rest (D263): its sentence, and the button beside the summary, its word and its whole name; none, null.
ROW_SAYS = ("const m = document.getElementById('making'); if (!m?.getClientRects().length) return null;"
            " const a = document.getElementById('step-again-minutes');"
            " return [document.getElementById('making-step').textContent, a?.textContent ?? null, a?.getAttribute('aria-label') ?? null];")


def word_after_a_gap(now: dt.datetime) -> None:
    """AT. A track with a gap: a line clicked after it plays that line, by the clock's next point (D71)."""
    print("AT. after a gap in a track, a line clicked plays its own second; the track as it was (D71)")
    meetings = WORK / "gapped"
    played = meetings / "2026-10-19_10-00"
    session(played, now - dt.timedelta(hours=1), 0.2, {})
    record = json.loads((played / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic", "changed": [{"at": 4.0, "device": None}, {"at": 7.0, "device": "Mic"}]}}
    (played / "session.json").write_text(json.dumps(record))
    # Stopped at 4 s; zeros for 2 s of the 3 the clock leaves; a note at 8 s of the clock, frame 336 000.
    with wave.open(str(played / "local.wav"), "wb") as made:
        made.setnchannels(2)
        made.setsampwidth(3)
        made.setframerate(48000)
        frames = bytearray()
        for n in range(480000):
            sample = int(0.3 * 8388607 * math.sin(2 * math.pi * 880 * n / 48000)) if 336000 <= n < 384000 else 0
            frames += struct.pack("<i", sample)[:3] * 2
        made.writeframes(bytes(frames))
    (played / "clock.jsonl").write_text(
        '{"track":"local","sample":0,"at":0.0}\n{"track":"local","silence":[192000,288000]}\n{"track":"local","sample":288000,"at":7.0}\n')
    (played / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","start":1.0,"end":2.0,"text":"Avant le trou."}\n'
        '{"type":"segment","speaker":"me","track":"local","start":8.0,"end":9.0,"text":"Après le trou."}\n{"type":"complete","duration":11.0}\n')
    before = hashlib.sha256((played / "local.wav").read_bytes()).hexdigest()
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{played.name}'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, ".lines li") and b.find_elements(By.ID, "play"), 10)
        browser.find_element(By.ID, "play").click()
        wait_for(browser, lambda b: b.execute_script("const a = document.querySelector('audio.track'); return !!a && !a.paused"), 10)
        show_tab(browser, "transcript")
        browser.find_elements(By.CSS_SELECTOR, ".lines li")[1].click()
        at = lambda b: b.execute_script("return document.querySelector('audio.track').currentTime")
        jumped = wait_for(browser, lambda b: 8.0 <= at(b) < 8.6 and b.execute_script("return document.querySelector('.lines li.now')?.dataset.start") == "8", 5)
        check("the line after the gap: played from its second, and marked", jumped, at(browser))
        url = browser.execute_script("return document.querySelector('audio.track').src")
        def loud(second: float) -> float:
            start = 44 + 2 * int(second * 48000)
            asked = urllib.request.Request(url, headers={"Range": f"bytes={start}-{start + 2 * 4800 - 1}"})
            with urllib.request.urlopen(asked, timeout=10) as answered:
                body = answered.read()
            values = struct.unpack(f"<{len(body) // 2}h", body)
            return max(abs(v) for v in values) / 32768
        check("what the player is given at that second is that line's sound", loud(8.05) > 0.2, loud(8.05))
        check("and within 0.2 s of it: silence just before, sound just after", loud(7.7) < 0.01 and loud(8.1) > 0.2, (loud(7.7), loud(8.1)))
        check("before the gap, the same place as ever: nothing at 2 s", loud(2.0) < 0.01, loud(2.0))
    check("the track is unchanged (ADR-0004)", hashlib.sha256((played / "local.wav").read_bytes()).hexdigest() == before)


def words_folded(now: dt.datetime) -> None:
    """DH. D127: the window folds words — accents and case aside — as tests/folding.json says, the table the shell's
    tests/folding.rs reads too: the sidebar's search and the shell's agree."""
    print("DH. words folded in the window as tests/folding.json says, as the shell folds them (D127)")
    table = json.loads((Path(__file__).resolve().parents[2] / "tests" / "folding.json").read_text())["cases"]
    meetings = WORK / "folded"
    meetings.mkdir(parents=True, exist_ok=True)
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        wait_for(browser, lambda b: b.find_element(By.ID, "find").is_displayed(), 10)
        folding = browser.execute_script("return arguments[0].map(c => [c.why, folded(c.text), c.folded])", table)
        check("the window folds words as tests/folding.json says, as the shell does",
              len(folding) == len(table) > 0 and all(got == wanted for _, got, wanted in folding), [c for c in folding if c[1] != c[2]])


def lines_play_from_their_time(now: dt.datetime) -> None:
    """DK. #1409: a line of a meeting that plays is no button around buttons. Its time is the button that plays from
    it (as Otter and Granola put play on the timestamp), one line's time in the order of Tab, the arrows moving it
    (D26), its pencil following it (D62); a click anywhere on the line still plays from it. axe on the page."""
    print("DK. a line of a meeting that plays: its time plays from it, the line no button around buttons (#1409, D26, D62)")
    meetings = WORK / "lines-from-their-time"
    meeting = meetings / "2026-11-30_15-00"
    session(meeting, now - dt.timedelta(hours=2), 1, {}, form="v3")
    # A sound that plays, as AB's, ten seconds of it; the transcript complete, so each line has its pencil (D62).
    with wave.open(str(meeting / "local.wav"), "wb") as made:
        made.setparams((2, 3, 48000, 0, "NONE", "not compressed"))
        made.writeframes(bytes(6 * 48000 * 10))
    (meeting / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    record = json.loads((meeting / "session.json").read_text())
    (meeting / "session.json").write_text(json.dumps(record | {"tracks": {"local": {"device": "Mic"}}}))
    (meeting / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":1.0,"text":"On commence."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":1.5,"end":3.0,"text":"Les tests passent."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":3.5,"end":5.0,"text":"Je confirme pour la 2.4."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":5.5,"end":7.0,"text":"Et la démo vendredi."}\n'
        '{"type":"complete","duration":7.0}\n')
    at = lambda b: b.execute_script("const a = document.querySelector('audio.track'); return a && !a.paused ? a.currentTime : -1")
    # Each line as its role, its own place in Tab's order, its time's tag, name and place, and its pencil's place.
    lines = ("return [...document.querySelectorAll('#meeting .transcript .lines li')].map(l => { const t = l.querySelector('.at');"
             " return [l.getAttribute('role'), l.getAttribute('tabindex'), t?.tagName ?? null, t?.getAttribute('aria-label') ?? null,"
             " t?.getAttribute('tabindex') ?? null, l.querySelector('.edit')?.getAttribute('tabindex') ?? null] })")
    stops = lambda b: [line[4:] for line in b.execute_script(lines)]
    focused = "const a = document.activeElement; return a?.matches('#meeting .lines li *') ? [a.className, a.closest('li').dataset.start] : (a?.id || a?.tagName)"
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        def opened() -> bool:
            # Under 840 px the list comes first: the meeting opened from it again, its transcript's tab chosen.
            browser.execute_script("location.hash = '#/'")
            wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting") or b.find_element(By.ID, "meeting").get_attribute("hidden") is not None, 5)
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
            drawn = wait_for(browser, lambda b: b.execute_script("const m = document.getElementById('meeting'); return !m.hidden && m.dataset.name")
                             == meeting.name and len(b.find_elements(By.CSS_SELECTOR, "#meeting .transcript .lines .edit")) == 4, 10)
            show_tab(browser, "transcript")
            time.sleep(0.3)
            return drawn

        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        ready = wait_for(browser, lambda b: b.find_elements(By.ID, "play") and len(b.find_elements(By.CSS_SELECTOR, "#meeting .transcript .lines .edit")) == 4, 15)
        check("precondition: a meeting that plays, its transcript complete, each of its four lines with its pencil", ready)
        show_tab(browser, "transcript")
        got = browser.execute_script(lines)
        check("each line's time a button named « Écouter à partir de » that time, the first alone in Tab's order with its pencil;"
              " the line itself no button, out of Tab's order",
              got == [[None, None, "BUTTON", f"Écouter à partir de {time_}", "0" if i == 0 else "-1", "0" if i == 0 else "-1"]
                      for i, time_ in enumerate(("0:00", "0:01", "0:03", "0:05"))], got)
        violations = axe_violations(browser)
        check("axe: a meeting that plays, its lines and their pencils, WCAG 2.2 A and AA, no violation", violations == [], violations)
        # Before and after (#1409): the line in Tab's order focused as the keyboard reaches it, at 1100 and 420 px.
        for width in (1100, 420):
            browser.set_window_size(width, 800)
            opened()
            browser.execute_script("const s = document.querySelector('#meeting .lines .at[tabindex=\"0\"], #meeting .lines li[tabindex=\"0\"]');"
                                   " s?.scrollIntoView({block: 'center'}); s?.focus()")
            for theme in ("light", "dark"):
                shot_themed(browser, f"dk-line-focused-{width}-{theme}", theme)
        browser.set_window_size(1100, 800)
        opened()
        # By the keyboard alone: the first line's time, ↓, Enter.
        browser.execute_script("document.querySelector('#meeting .transcript .lines .at')?.focus()")
        browser.switch_to.active_element.send_keys(Keys.ARROW_DOWN)
        moved = wait_for(browser, lambda b: b.execute_script(focused) == ["at", "1.5"], 3)
        check("↓ on a line's time: the next line's time focused, it and its pencil alone in Tab's order (D26, D62)",
              moved and stops(browser) == [["-1", "-1"], ["0", "0"], ["-1", "-1"], ["-1", "-1"]], (browser.execute_script(focused), stops(browser)))
        browser.switch_to.active_element.send_keys(Keys.ENTER)
        played = wait_for(browser, lambda b: 1.4 <= at(b) < 2.8, 8)
        check("Enter on it plays from its line, the focus staying on it (D26)", played and browser.execute_script(focused) == ["at", "1.5"],
              (at(browser), browser.execute_script(focused)))
        # Enter held down: the first press alone plays (#1411's guard). WebKitGTK's driver sends no repeat for a key
        # pressed again before its release (seen: repeats 0 at cdfdf9a1), so the guard is read on the time itself: a
        # held Enter's keydown has its default prevented, the first press's not.
        browser.execute_script("document.querySelector('audio.track')?.pause()")
        held = browser.execute_script(
            "const t = document.activeElement; const key = (repeat) => !t.dispatchEvent(new KeyboardEvent('keydown',"
            " {key: 'Enter', repeat, bubbles: true, cancelable: true})); return {first: key(false), held: key(true)}")
        check("Enter held down on a line's time: its repeats passed over, its first press left to play (prevented: first no, held yes)",
              held == {"first": False, "held": True} and browser.execute_script(focused) == ["at", "1.5"], (held, browser.execute_script(focused)))
        browser.switch_to.active_element.send_keys(Keys.TAB)
        check("Tab from it: its speaker (D131), then its pencil (D62)", [browser.execute_script("return document.activeElement?.id"), browser.switch_to.active_element.send_keys(Keys.TAB), browser.execute_script("return document.activeElement?.id")] == ["who-remote-1.5", None, "correct-remote-1.5"],
              browser.execute_script(focused))
        browser.execute_script("document.querySelector('audio.track')?.pause()")
        # By the mouse: a click on a line's words plays from it, its time now the one in Tab's order.
        browser.find_elements(By.CSS_SELECTOR, "#meeting .transcript .lines .text")[3].click()
        clicked = wait_for(browser, lambda b: 5.4 <= at(b) < 6.8, 8)
        check("a click on a line's words plays from it, its time the one in Tab's order (D26)",
              clicked and stops(browser) == [["-1", "-1"], ["-1", "-1"], ["-1", "-1"], ["0", "0"]], (at(browser), stops(browser)))
        browser.execute_script("document.querySelector('audio.track')?.pause()")


# D159: a meeting's marks, each state coloured by its role and drawn with its own shape. Read in `arguments[0]` (a row
# or the page's header): every mark and chip, its computed colour, the colours behind it up to the first opaque one,
# its glyph's shape (the glyph's markup against the `ICONS` entry it should be, or its element names), its name, and
# the animations on it and under it. The roles are read on the same element, so the theme in force is the one compared.
MARKS_READ = (
    TOKEN_COLOUR + "const root = document.querySelector(arguments[0]); if (!root) return null;"
    " const rgba = (t) => { const m = t.match(/rgba?\\(([^)]+)\\)/); if (!m) return null; const c = m[1].split(',').map(Number); return c.length < 4 ? [...c, 1] : c; };"
    " const role = (r) => rgba(token(r, root));"
    " const behind = (e) => { const all = []; while (e) { const c = rgba(getComputedStyle(e).backgroundColor); if (c && c[3] > 0) { all.push(c); if (c[3] >= 1) break; } e = e.parentElement; } return all; };"
    " const shape = (s) => !s ? null : Object.entries(ICONS).find(([n]) => icon(n).innerHTML === s.innerHTML)?.[0] ?? [...s.children].map((c) => c.tagName).join(',');"
    " const roles = Object.fromEntries(['--color-private', '--color-accent', '--color-warning', '--color-record', '--color-text-soft'].map((r) => [r, role(r)]));"
    " const moves = (e) => [e, ...e.querySelectorAll('*')].flatMap((x) => x.getAnimations()).map((a) => {"
    "   const k = a.effect?.getKeyframes() ?? []; return [[...new Set(k.flatMap((f) => Object.keys(f)).filter((p) => !['offset', 'easing', 'composite', 'computedOffset'].includes(p)))].sort(),"
    "   a.effect?.getTiming().duration, a.effect?.getTiming().iterations]; });"
    " return {roles, marks: [...root.querySelectorAll('.marks > .mark, .holds > .chip')].filter((m) => m.getClientRects().length > 0).map((m) => ({"
    "   kind: m.className, colour: rgba(getComputedStyle(m).color), behind: behind(m), role: m.getAttribute('role'), label: m.getAttribute('aria-label'),"
    "   title: m.title, words: m.innerText.trim(), shape: shape(m.querySelector('svg')), moves: moves(m)}))}")


def marks_coloured(now: dt.datetime) -> None:
    """D159. A meeting's marks coloured by the state they say, from the existing roles, each with a shape of its own."""
    print("D159. a meeting's marks: locked --color-private, being made --color-accent, failed or cut --color-warning with a"
          " triangle, recording --color-record as a dot, the rest --color-text-soft; 3:1 on what is under them (WCAG 1.4.11, 1.4.1)")
    meetings = WORK / "marks"
    held, recorded, cut, failed, waiting, freed = (f"2026-10-2{day}_10-00" for day in range(6))
    for day, name in enumerate((held, recorded, cut, failed, waiting, freed)):
        session(meetings / name, now - dt.timedelta(days=6 - day), None if name == cut else 20, {} if name == freed else {"local.wav": 1000})
    (meetings / held / "confidential").write_bytes(b"")
    (meetings / held / "minutes.md").write_text("## Décisions\n\n- Rien de plus.\n")
    (meetings / held / "transcript.jsonl").write_text("")
    roles = {"locked": "--color-private", "made": "--color-text-soft", "heard": "--color-text-soft", "live": "--color-record",
             "cut": "--color-warning", "failed": "--color-warning", "making": "--color-accent", "gone": "--color-text-soft"}
    # What the shell cannot be made to say here without a real recording or a real failure: the meeting recording now,
    # a transcript that failed, a summary waiting its turn, each laid over the shell's own answer.
    stub = ("const [recorded, failed, waiting] = arguments; const real = window.__TAURI__.core;"
            " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'listed'"
            " ? real.invoke(asked, ...rest).then((l) => ({ ...l, sessions: l.sessions.map((s) => nameOf(s) === recorded ? { ...s, state: 'recording' } : s) }))"
            # The page reads its meeting by `opened`, not from the list: the same meeting recording there too.
            " : asked === 'opened' ? real.invoke(asked, ...rest).then((o) => nameOf(o.session) === recorded ? { ...o, session: { ...o.session, state: 'recording' } } : o)"
            " : asked === 'makings' ? real.invoke(asked, ...rest).then((m) => ({ ...m, transcripts_failed: { ...m.transcripts_failed, [failed]: 'cut' },"
            " minutes_waiting: [...m.minutes_waiting, waiting] })) : real.invoke(asked, ...rest) }; return refresh();")

    def kind_of(mark: dict) -> str:
        classes = mark["kind"].split()
        return next((k for k in ("failed", "locked", "made", "heard", "live", "cut", "making", "gone") if k in classes), "")

    def read_rows(browser) -> dict:
        got = {}
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
            for name in (held, recorded, cut, failed, waiting, freed):
                row = f'.sidebar a.session[href="#/meeting/{name}"]'
                for selected in (False, True):
                    browser.execute_script("for (const a of document.querySelectorAll('.sidebar a.session')) a.toggleAttribute('aria-current', false);"
                                           " if (arguments[1]) document.querySelector(arguments[0]).setAttribute('aria-current', 'page')", row, selected)
                    got[(theme, name, selected)] = browser.execute_script(MARKS_READ, row)
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        return got

    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, ".sidebar a.session")) == 6, 10)
        browser.execute_script(stub, recorded, failed, waiting)
        drawn = wait_for(browser, lambda b: b.execute_script(
            "return !!document.querySelector('.sidebar a.session[href=\"#/meeting/' + arguments[0] + '\"] .chip.making.failed:not([hidden])')", failed), 10)
        rows = read_rows(browser) if drawn else {}
        # Each mark the colour of its role, in both themes, on the row and on the selected row.
        wrong, faint, unnamed, shapes = [], [], [], {}
        for (theme, name, selected), read in rows.items():
            for mark in (read or {}).get("marks", []):
                kind = kind_of(mark)
                want = read["roles"][roles[kind]] if kind in roles else None
                if want is None or mark["colour"] is None or any(abs(a - b) > 1 for a, b in zip(mark["colour"][:3], want[:3])):
                    wrong.append([theme, name, selected, mark["kind"], mark["colour"], roles.get(kind)])
                ratio = contrast(mark["colour"][:3], composed(mark["behind"])) if mark["colour"] else 0
                if ratio < 3:
                    faint.append([theme, name, selected, mark["kind"], round(ratio, 2)])
                if roles.get(kind) not in (None, "--color-text-soft"):
                    if mark["role"] != "img" or not mark["label"] or mark["title"] != mark["label"]:
                        unnamed.append([name, mark["kind"], mark["role"], mark["label"], mark["title"]])
                    shapes.setdefault(roles[kind], set()).add(mark["shape"])
        seen_kinds = {kind_of(m) for read in rows.values() for m in (read or {}).get("marks", [])}
        check("every state shown on the rows: locked, made, heard, recording, cut, failed, being made, freed",
              drawn and seen_kinds >= set(roles), sorted(seen_kinds))
        check("each mark the colour of its role, light and dark, on a row and on the selected row (D159 1)", drawn and not wrong, wrong[:6])
        check("each mark at least 3:1 against what is under it: the sidebar, the selected row, its chip (WCAG 2.2 SC 1.4.11)", drawn and not faint, faint[:6])
        check("each coloured mark an image named by its aria-label, its title the same (D159 2, SC 1.1.1)", drawn and not unnamed, unnamed[:6])
        own = {role_: sorted(str(s) for s in found) for role_, found in shapes.items()}
        check("each coloured state a shape of its own: the lock, the triangle, a dot for recording (WCAG 2.2 SC 1.4.1)",
              own.get("--color-private") == ["lock"] and own.get("--color-warning") == ["triangle-alert"]
              and own.get("--color-record") == ["dot"], own)
        # The recording's dot beats as long as the recording, by its opacity alone, 1 s or slower (SC 2.2.2, 2.3.1).
        live = [m for read in rows.values() for m in (read or {}).get("marks", []) if kind_of(m) == "live"]
        beats = [move for m in live for move in m["moves"]]
        check("the recording's dot beats by its opacity alone, at 1 s or slower, for as long as it records (D159 2)",
              bool(live) and bool(beats) and all(props == ["opacity"] and (duration or 0) >= 1000 for props, duration, _ in beats), beats[:4])
        # Held on the row's state for longer than the makings take to be read again (1.5 s): WebKit gives no click when the
        # words under the finger are written again meanwhile, were they the same.
        chip = f'.sidebar a.session[href="#/meeting/{failed}"] .chip.making.failed'
        # Each list drawn anew, read before the window can show it: an observer is told before the next frame (#1996).
        browser.execute_script(
            "const [state] = arguments; window.drawnStates = []; new MutationObserver(() => window.drawnStates.push("
            "document.querySelectorAll(state + ':not([hidden]) > svg').length)).observe(document.getElementById('groups'), {childList: true})", chip)
        ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, chip)).click_and_hold().pause(1.7).release().perform()
        opened = wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/meeting/{failed}", 3)
        glyphs = browser.execute_script("return document.querySelectorAll(arguments[0] + ' > svg').length", chip)
        check("a meeting pressed on its row's state while the makings are read again: opened, the state's triangle still one",
              [opened, glyphs] == [True, 1], [browser.execute_script("return location.hash"), glyphs])
        # The address changes before the list is drawn: the shell is asked for the meetings in between.
        wait_for(browser, lambda b: b.execute_script("return window.drawnStates.length > 0"))
        drawn_states = browser.execute_script("return window.drawnStates")
        check("the list drawn anew as the meeting opens: its row says its state at once, never without it until the shell answers (#1996)",
              bool(drawn_states) and set(drawn_states) == {1}, drawn_states)
        # The page's header (D121 4b: its holdings compact): while it records, the recording's dot as drawn on the row, and
        # no word chip of « Compte rendu », « Transcription » or the audio's size — those are the row's marks, icons.
        browser.execute_script(f"location.hash = '#/meeting/{recorded}'")
        header = wait_for(browser, lambda b: any(kind_of(m) == "live" for m in (b.execute_script(MARKS_READ, "#meeting") or {}).get("marks", [])), 10) \
            and browser.execute_script(MARKS_READ, "#meeting")
        said = browser.execute_script("return [words.minutes, words.transcript, fill(words.audio, size(1000, words))]")
        worded = [[m["kind"], m["words"]] for m in (header or {}).get("marks", []) if m["words"] in said or m["label"] in said and m["words"]]
        live = [[m["shape"], m["role"], m["label"], m["title"]] for m in (header or {}).get("marks", []) if kind_of(m) == "live"]
        check("the header while it records: the recording's dot, an image named by its words; no word chip of minutes, transcript or audio (D159 2)",
              bool(header) and not worded and live and all(shape == "dot" and role == "img" and label and title == label for shape, role, label, title in live), [live, worded])
        moving = [move for m in (header or {}).get("marks", []) if kind_of(m) == "live" for move in m["moves"]]
        check("the header's dot beats as the row's: by its opacity alone, at 1 s or slower (D159 2, SC 2.2.2, 2.3.1)",
              bool(moving) and all(props == ["opacity"] and (duration or 0) >= 1000 for props, duration, _ in moving), moving[:4])
        # At rest, the page's lock is its switch's (D121 4b): --color-private on its ground, 3:1 at least.
        browser.execute_script(f"location.hash = '#/meeting/{held}'")
        PILL = (TOKEN_COLOUR + "const p = document.querySelector('#confidential-switch.on'), l = p?.querySelector('.lock'); if (!l) return null;"
                " const rgba = (t) => { const m = t.match(/rgba?\\(([^)]+)\\)/); const c = m[1].split(',').map(Number); return c.length < 4 ? [...c, 1] : c; };"
                " const behind = []; for (let e = p; e; e = e.parentElement) { const c = rgba(getComputedStyle(e).backgroundColor); if (c[3] > 0) { behind.push(c); if (c[3] >= 1) break; } }"
                " const want = rgba(token('--color-private', p));"
                " return {colour: rgba(getComputedStyle(l).color), want, behind}")
        wait_for(browser, lambda b: b.execute_script(PILL), 10)
        heads = []
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
            read = browser.execute_script(PILL) or {}
            if read:
                heads.append([theme, all(abs(a - b) <= 1 for a, b in zip(read["colour"][:3], read["want"][:3])),
                              round(contrast(read["colour"][:3], composed(read["behind"])), 2)])
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        check("on the page, the lock --color-private at 3:1 at least on its ground, light and dark (D159 1)",
              len(heads) == 2 and all(ok and ratio >= 3 for _, ok, ratio in heads), heads)
        # Said confidential while it records: the header's lock is still the switch's, beside the dot (D159 2).
        (meetings / recorded / "confidential").write_bytes(b"")
        browser.execute_script(f"location.hash = '#/meeting/{recorded}'; refresh()")
        both = wait_for(browser, lambda b: b.execute_script(PILL) and any(kind_of(m) == "live" for m in (b.execute_script(MARKS_READ, "#meeting") or {}).get("marks", [])), 10)
        read = browser.execute_script(PILL) or {}
        check("said confidential while it records: the dot and the switch's lock, --color-private at 3:1 at least (D159 2)",
              both and all(abs(a - b) <= 1 for a, b in zip(read["colour"][:3], read["want"][:3])) and contrast(read["colour"][:3], composed(read["behind"])) >= 3, read)
        check("the list and the page: axe finds no violation (D159 2)", not axe_violations(browser))
        shot(browser, "d159-marks-page")
    # Less motion asked: the dot drawn and still, on the row and in the header (SC 2.3.3, the design system's rule).
    with asking_less_motion(Window(meetings, "fr_FR.UTF-8", "reminder = false\n")) as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, ".sidebar a.session")) == 6, 10)
        browser.execute_script(stub, recorded, failed, waiting)
        browser.execute_script(f"location.hash = '#/meeting/{recorded}'")
        row = f'.sidebar a.session[href="#/meeting/{recorded}"]'
        dots = lambda b: [m for where in (row, "#meeting") for m in (b.execute_script(MARKS_READ, where) or {}).get("marks", []) if kind_of(m) == "live"]
        seen = wait_for(browser, lambda b: len(dots(b)) == 2, 10)
        still = [[m["shape"], m["moves"]] for m in dots(browser)]
        check("less motion asked: the recording's dot drawn on the row and in the header, never beating (D159 2, SC 2.3.3)",
              seen and browser.execute_script(LESS_MOTION) and all(shape == "dot" and not moves for shape, moves in still), still)


def transcript_corrected(now: dt.datetime) -> None:
    """AB. A line of a transcript corrected by whoever listens to it (D62, ADR-0014)."""
    print("AB. a transcript's line corrected by whoever listens, the minutes offered again (D62)")
    keys = lambda browser, *sent: ActionChains(browser).send_keys(*sent).perform()
    focused = lambda b: b.execute_script("return document.activeElement.id || document.activeElement.className")

    def when(text) -> dt.datetime:
        """A time as the file says it, or long ago when it says none, or none that reads."""
        try:
            return dt.datetime.fromisoformat(text)
        except (TypeError, ValueError):
            return dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)

    meetings = WORK / "correcting"
    heard = meetings / "2026-10-27_09-00"
    session(heard, now - dt.timedelta(days=1), 0.1, {})
    record = json.loads((heard / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (heard / "session.json").write_text(json.dumps(record))
    with wave.open(str(heard / "local.wav"), "wb") as made:
        made.setnchannels(1)
        made.setsampwidth(2)
        made.setframerate(48000)
        made.writeframes(bytes(2 * 48000 * 3))
    (heard / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    before = (
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.4,"end":1.2,"text":"Bonjour à tous, on commence."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":1.5,"end":2.5,"text":"Le budget de Jiri est validé."}\n'
        '{"type":"complete","duration":3.0}\n'
    )
    (heard / "transcript.jsonl").write_text(before)
    minutes = ("---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
               "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    (heard / "minutes.md").write_text(minutes)
    # Not complete: nothing to correct yet.
    unfinished = meetings / "2026-10-27_11-00"
    session(unfinished, now - dt.timedelta(days=1), 0.1, {"local.wav": 1000})
    (unfinished / "transcript.jsonl").write_text(before.replace('{"type":"complete","duration":3.0}\n', ""))
    model = WORK / "correcting-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = f'reminder = false\nmodel = "{model}"\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n'
    window = Window(meetings, "fr_FR.UTF-8", settings)
    pencils = "return [...document.querySelectorAll('#meeting .lines .edit')].filter(p => !p.hidden).length"
    with window as browser:
        browser.execute_script(f"location.hash = '#/meeting/{unfinished.name}'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .lines li"), 10)
        refused = browser.execute_script(
            "return window.__TAURI__.core.invoke('transcript_corrected', {name: arguments[0], track: 'local', start: 0.4, text: 'x'}).then(() => 'kept', (why) => String(why))",
            unfinished.name)
        check("a transcript not complete offers no line to correct, and a correction asked is refused, the file as it was",
              browser.execute_script(pencils) == 0 and refused == "sa transcription est incomplète. Refaites-la d’abord." and (unfinished / "transcript.jsonl").read_text() == before.replace('{"type":"complete","duration":3.0}\n', ""),
              (browser.execute_script(pencils), refused))
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .lines .edit"), 10)
        check("complete, each line has its pencil, named by the line's time", browser.execute_script(pencils) == 2
              and browser.find_elements(By.CSS_SELECTOR, "#meeting .lines .edit")[1].get_attribute("aria-label") == "Corriger la ligne à 0:01")
        check("before any correction, the minutes say nothing of one", browser.execute_script(ROW_SAYS) is None)
        # By the keyboard alone: Tab from the first line's time — the line's own stop, #1409 — reaches its pencil;
        # Enter opens the field. Its tab first, under 1400 px (D121 4b).
        show_tab(browser, "transcript")
        first = browser.find_element(By.CSS_SELECTOR, "#meeting .lines li button.at")
        browser.execute_script("arguments[0].focus()", first)
        keys(browser, Keys.TAB)
        on_pencil = browser.execute_script("return document.activeElement.classList.contains('edit')")
        keys(browser, Keys.ENTER)
        field = wait_for(browser, lambda b: focused(b) == "correcting", 2)
        check("Tab from a line reaches its pencil, Enter opens the line as a field, focused, holding its text",
              on_pencil and field and browser.execute_script("return document.activeElement.value") == "Bonjour à tous, on commence.")
        # Escape: as it was.
        keys(browser, Keys.END, " encore", Keys.ESCAPE)
        back = wait_for(browser, lambda b: b.execute_script("return document.activeElement.classList.contains('edit')"), 2)
        check("Escape leaves the line as it was, the focus back on its pencil, the file untouched",
              back and (heard / "transcript.jsonl").read_text() == before
              and browser.find_element(By.CSS_SELECTOR, "#meeting .lines .text").text == "Bonjour à tous, on commence.")
        # Emptied: refused, said.
        keys(browser, Keys.ENTER)
        wait_for(browser, lambda b: focused(b) == "correcting", 2)
        browser.execute_script("document.activeElement.select()")
        keys(browser, Keys.DELETE, Keys.ENTER)
        said = wait_for(browser, lambda b: "ne peut pas être vide" in b.find_element(By.ID, "correction-said").text, 2)
        check("a line left empty is refused, said, the field kept", said and focused(browser) == "correcting" and (heard / "transcript.jsonl").read_text() == before)
        keys(browser, "Bonjour à toutes, on commence — Γιώργος 🙂", Keys.ENTER)
        kept = wait_for(browser, lambda b: "toutes" in (heard / "transcript.jsonl").read_text(), 3)
        after = (heard / "transcript.jsonl").read_text().splitlines()
        changed = [i for i, (a, b) in enumerate(zip(before.splitlines(), after)) if a != b]
        line = json.loads(after[1]) if len(after) > 1 else {}
        check("Enter keeps it: the file differs by that line alone, its text as typed — any script —, edited when",
              kept and len(after) == 4 and changed == [1] and line.get("text") == "Bonjour à toutes, on commence — Γιώργος 🙂"
              and when(line.get("edited")) > now - dt.timedelta(minutes=30)
              and {k: v for k, v in line.items() if k not in ("text", "edited")} == {k: v for k, v in json.loads(before.splitlines()[1]).items() if k != "text"},
              after)
        # Against the contract's own schema, its formats checked: `edited` a date-time.
        import jsonschema
        schema = json.loads((Path(__file__).resolve().parents[4] / "contracts" / "transcript" / "v1" / "line.schema.json").read_text())
        validator = jsonschema.Draft202012Validator(schema, format_checker=jsonschema.Draft202012Validator.FORMAT_CHECKER)
        invalid = [str(error.message) for kept_line in after for error in validator.iter_errors(json.loads(kept_line))]
        check("the file corrected is valid against transcript/v1's schema, its `edited` a date-time", invalid == [], invalid)
        shown = browser.find_element(By.CSS_SELECTOR, "#meeting .lines li").text
        check("the page shows it, marked « corrigé », the focus back on its pencil",
              "Bonjour à toutes" in shown and "corrigé" in shown and browser.execute_script("return document.activeElement.classList.contains('edit')"), shown)
        # Corrected, the page not drawn again: what is copied and what « Refaire la transcription » warns of are the line as kept.
        browser.execute_script("window.__copied = null; Object.defineProperty(navigator, 'clipboard',"
                               " {configurable: true, value: {writeText: (text) => (window.__copied = text, Promise.resolve())}})")
        press(browser, "copy-transcript")
        wait_for(browser, lambda b: b.execute_script("return window.__copied") is not None, 3)
        copied = browser.execute_script("const text = window.__copied; delete navigator.clipboard; return text")
        check("a line corrected, the page not drawn again: « Copier la transcription » takes the line as corrected",
              "Bonjour à toutes, on commence — Γιώργος 🙂" in (copied or ""), copied)
        warned = redo_open(browser, "transcription") or {}
        check("a line corrected, the page not drawn again: Refaire la transcription says its corrections will not be kept",
              any("seront perdues" in note for note in warned.get("notes", [])), warned)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        # Left by the pointer — a click elsewhere —: what is typed is kept, as Enter keeps it.
        browser.find_elements(By.CSS_SELECTOR, "#meeting .lines .edit")[1].click()
        wait_for(browser, lambda b: focused(b) == "correcting", 2)
        keys(browser, Keys.END, " en novembre")
        browser.find_element(By.CSS_SELECTOR, "#meeting h1, #meeting .meeting-top").click()
        left = wait_for(browser, lambda b: "validé. en novembre" in (heard / "transcript.jsonl").read_text(), 3)
        check("leaving the field keeps what is typed", left, (heard / "transcript.jsonl").read_text().splitlines()[2:3])
        # Pasted with its line break and spaces around: one line, its ends trimmed.
        browser.find_elements(By.CSS_SELECTOR, "#meeting .lines .edit")[1].click()
        wait_for(browser, lambda b: focused(b) == "correcting", 2)
        # Drawn again while the field is open — the watcher after a save, the window come back —: the field stays, what is
        # typed, its caret and the focus kept, nothing saved by it (#1403, as the name being typed is kept, D70).
        keys(browser, Keys.HOME, "Donc ")
        typed = browser.execute_script("const f = document.activeElement; return [f.value, f.selectionStart, f.selectionEnd]")
        file_before = (heard / "transcript.jsonl").read_text()
        browser.execute_script("return refresh()")
        redrawn = browser.execute_script("const f = document.activeElement;"
                                         " return f.classList.contains('correcting') ? [f.value, f.selectionStart, f.selectionEnd] : [f.tagName, f.className]")
        check("drawn again while a line is corrected: its field stays, what is typed, the caret and the focus kept, nothing saved",
              redrawn == typed and typed[1:] == [5, 5] and (heard / "transcript.jsonl").read_text() == file_before
              and len(browser.find_elements(By.CSS_SELECTOR, "#meeting .lines .correcting")) == 1, [typed, redrawn])
        # Its pencil stays hidden beside the field: the makings painted again skip the line corrected, its pencil
        # wrapped by its tooltip (D144b, ines' mutant mC2 on #1587).
        pencil_shown = browser.execute_script("const f = document.querySelector('#meeting .lines .correcting');"
                                              " const p = f && f.closest('li').querySelector('.edit'); return p ? p.hidden : null")
        browser.execute_script("paintMakings()")
        pencil_painted = browser.execute_script("const f = document.querySelector('#meeting .lines .correcting');"
                                                " const p = f && f.closest('li').querySelector('.edit'); return p ? p.hidden : null")
        check("drawn again, the makings painted while a line is corrected: its pencil stays hidden beside the field",
              pencil_shown is True and pencil_painted is True, [pencil_shown, pencil_painted])
        browser.execute_script("const f = document.activeElement; f.select(); const d = new DataTransfer(); d.setData('text/plain', arguments[0]);"
                               "f.dispatchEvent(new ClipboardEvent('paste', {clipboardData: d, bubbles: true, cancelable: true}))", "  Le budget de Jiri\nest validé.  ")
        keys(browser, Keys.ENTER)
        pasted = wait_for(browser, lambda b: '"text":"Le budget de Jiri est validé."' in (heard / "transcript.jsonl").read_text().replace('": "', '":"'), 3)
        check("a line break pasted becomes a space, the spaces at its ends dropped", pasted, (heard / "transcript.jsonl").read_text().splitlines()[2:3])
        # Drawn again: the minutes, older than the correction, say so and offer to be made again.
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        offered = wait_for(browser, lambda b: b.execute_script(ROW_SAYS), 10)
        # The transcript's tab, chosen to correct, is kept: the summary's chosen to read it (D121 4b).
        show_tab(browser, "minutes")
        got = browser.execute_script(ROW_SAYS)
        check("the minutes written before it: the row says the transcript was corrected since, « Refaire » beside the summary (D263)",
              offered and got == ["La transcription a été corrigée après le compte rendu.", "Refaire", "Refaire le compte rendu"], got)
        time.sleep(2)
        check("nothing is made again without that click", (heard / "minutes.md").read_text() == minutes)
        # « Refaire la transcription » of a corrected transcript says its corrections will not be kept (D121: its dialog).
        redo_open(browser, "transcription")
        # Its text awaited, not only its element: the dialog fades in, and a read at its first frame found none (#1854).
        warned = wait_for(browser, lambda b: "seront perdues" in b.find_element(By.ID, "redo-dialog-loses-corrections").text, 5)
        check("Refaire la transcription of a corrected transcript says, before it starts, that its corrections will not be kept",
              warned, browser.execute_script(REDO_DIALOG))
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 5)
        browser.execute_script(f"location.hash = '#/meeting/{heard.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-minutes"), 10)
        # While they are written, no line is corrected: they read the transcript before.
        (WORK / "slow-minutes").touch()
        try:
            press(browser, "step-again-minutes")
            writing = wait_for(browser, lambda b: b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.minutes?.name === arguments[0])", heard.name), 5)
            asked = browser.execute_script(
                "return window.__TAURI__.core.invoke('transcript_corrected', {name: arguments[0], track: 'remote', start: 1.5, text: 'x'}).then(() => 'kept', (why) => String(why))",
                heard.name)
            hidden = wait_for(browser, lambda b: b.execute_script(pencils) == 0, 3)
            check("while the minutes are written, no line is corrected: refused, its pencils hidden",
                  writing and "en cours de traitement" in asked and hidden and "Le budget de Jiri" in (heard / "transcript.jsonl").read_text(), (writing, asked))
        finally:
            (WORK / "slow-minutes").unlink()
        remade = wait_for(browser, lambda b: (heard / "minutes.md").read_text() != minutes, 10)
        check("« Refaire » beside a corrected transcript's summary: the minutes made again by whoever the settings name, from the corrected transcript",
              remade and "model: mistral" in (heard / "minutes.md").read_text(), (heard / "minutes.md").read_text()[:200])
        # Asked while the transcript is made again: refused — one writer at a time.
        (WORK / "slow-hearing").touch()
        try:
            # Refused while the minutes asked just before are still made: asked again until taken.
            wait_for(browser, lambda b: b.execute_script(
                "return window.__TAURI__.core.invoke('context_redo', {name: arguments[0]}).then(() => true, () => false)", heard.name), 10)
            # Made, or in line to be: what the shell says it is making.
            wait_for(browser, lambda b: b.execute_script(
                "return window.__TAURI__.core.invoke('makings').then(m => m.transcript?.name === arguments[0] || m.transcripts_waiting.includes(arguments[0]))",
                heard.name), 5)
            refused = browser.execute_script(
                "return window.__TAURI__.core.invoke('transcript_corrected', {name: arguments[0], track: 'local', start: 0.4, text: 'x'}).then(() => 'kept', (why) => String(why))",
                heard.name)
        finally:
            (WORK / "slow-hearing").unlink()
        check("a correction asked while the transcript is made again is refused", "en cours de traitement" in refused, refused)
        # Its end waited for: the transcript set aside meanwhile, then the new one in its place.
        def remade() -> bool:
            try:
                return "Refait avec" in (heard / "transcript.jsonl").read_text()
            except FileNotFoundError:
                return False
        wait_for(browser, lambda b: remade(), 10)


def corrections_gated(now: dt.datetime) -> None:
    """AG. « Refaire » beside a corrected transcript's summary through Refaire…'s own gate (D62): a service not agreed to
    asks first, in the pane (D61); a meeting said confidential is made here (D60)."""
    print("AG. the minutes made again with the corrections: the agreement asked in the pane, a confidential meeting made here (D62, D61)")
    meetings = WORK / "gated"
    minutes = ("---\ncontract: minutes/v1\nmade: 2026-10-28T10:00:00+01:00\nprovider: writes.example\nmodel: gpt-4.1-mini\ncontext: null\n---\n\n"
               "## 1.\n\nLe budget est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    folders = []
    for name in ("2026-10-26_09-00", "2026-10-26_11-00"):
        folder = meetings / name
        session(folder, now - dt.timedelta(days=3), 0.1, {"local.wav": 1000})
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.4,"end":1.2,"text":"Le budget est validé.","edited":"2026-10-29T09:00:00+01:00"}\n'
            '{"type":"complete","duration":1.0}\n')
        (folder / "minutes.md").write_text(minutes)
        folders.append(folder)
    opened, secret = folders
    (secret / "confidential").write_bytes(b"")
    online = 'reminder = false\nminutes_provider = "https://writes.example/v1"\nminutes_model = "gpt-4.1-mini"\n'
    front = lambda folder, key: next((line.split(": ", 1)[1] for line in (folder / "minutes.md").read_text().splitlines()
                                      if line.startswith(f"{key}: ")), None)
    args = WORK / "summary-args"
    # The page of the meeting asked for, its own button: until `opened` answers, the page before
    # stays in the pane, with a button of the same name that acts on the meeting it shows.
    its_page = lambda name: lambda b: b.find_elements(By.ID, "step-again-minutes") and b.execute_script("return document.getElementById('minutes-state')?.dataset.name") == name
    with Window(meetings, "fr_FR.UTF-8", online, env=own_engine(WORK / "data-gated")) as browser:
        browser.set_window_size(1100, 800)
        args.unlink(missing_ok=True)
        browser.execute_script(f"location.hash = '#/meeting/{opened.name}'")
        wait_for(browser, its_page(opened.name), 10)
        press(browser, "step-again-minutes")
        asked = wait_for(browser, lambda b: b.execute_script("return location.hash") == f"#/agree/{opened.name}"
                         and b.find_elements(By.ID, "agree-send"), 10)
        time.sleep(2)
        check("a service not agreed to: « Refaire » beside a corrected transcript's summary asks first, as Refaire… does — the step not started, two seconds on",
              asked and not args.exists() and (opened / "minutes.md").read_text() == minutes, browser.execute_script("return location.hash"))
        check("the agreement opens in the pane, the sidebar kept beside it (D61)", browser.execute_script(
            "return document.getElementById('pane').contains(document.getElementById('agree'))")
              and browser.find_element(By.ID, "agree").is_displayed() and browser.find_element(By.ID, "sidebar").is_displayed())
        browser.execute_script(f"location.hash = '#/meeting/{secret.name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-minutes"), 10)
        press(browser, "step-again-minutes")
        # Made by Kitokey's own engine on this computer, its model named in the minutes (the played step names no provider then).
        made = wait_for(browser, lambda b: front(secret, "model") == LLM_MODEL, 20)
        check("a meeting said confidential: made here, by Kitokey's own engine, no agreement asked (D219)",
              made and browser.execute_script("return location.hash") == f"#/meeting/{secret.name}"
              and args.exists() and BY_OWN_ENGINE.search(args.read_text()) is not None, (front(secret, "model"), args.read_text() if args.exists() else ""))


def agreement_kept_drawn_again(now: dt.datetime) -> None:
    """DO. #1420, D101: the agreement page drawn again under the person — the shell writing one of its files — keeps
    what they were doing: the local choice they opened, the model they picked, « remember » ticked, the focus on the
    list; never folded again with the focus moved to « Envoyer », the button that sends the meeting away."""
    print("DO. the agreement drawn again keeps the local choice open, its model, « remember » and the focus (#1420, D101)")
    agreeing = WORK / "agreement-kept"
    # Two meetings whose agreements read the same — same length, same words, same host —: only their names differ.
    for hour in ("11", "14"):
        asked = agreeing / f"2026-10-18_{hour}-00"
        asked.mkdir(parents=True)
        (asked / "session.json").write_text('{"contract":"session-audio/v2","started":"2026-10-18T' + hour + ':00:00+02:00",'
                                            '"stopped":"2026-10-18T' + hour + ':20:00+02:00","tracks":{}}')
        (asked / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
            '{"type":"segment","speaker":"others","track":"remote","start":0.0,"end":2.0,"text":"Le budget est validé."}\n'
            '{"type":"complete","duration":1200.0}\n'
        )

    # Kitokey's own engine's model here: the agreement offers to write the minutes on this computer instead (D219).
    data = WORK / "data-agreement-kept"
    online = 'minutes_provider = "https://openrouter.ai/api/v1"\nminutes_model = "a-model"\n'
    window = Window(agreeing, "fr_FR.UTF-8", online, env=own_engine(data))
    # The headings' hours read in the files' own zone, whatever the machine's (+02:00 on 2026-10-18).
    window.env["TZ"] = "Europe/Paris"
    with window as browser:
        browser.execute_script("location.hash = '#/agree/2026-10-18_11-00'")
        if not wait_for(browser, lambda b: b.find_elements(By.ID, "agree-local-open"), 10):
            check("the agreement offers to write the minutes on this computer, Kitokey's own engine's model here (#1420, D219)", False,
                  browser.find_element(By.ID, "agree").text)
            return
        browser.execute_script("const t = document.getElementById('agree-remember'); t.checked = true; t.focus()")
        state = ("const t = document.getElementById('agree-remember');"
                 " return {here: !!document.getElementById('agree-local-open'), remember: !!t?.checked,"
                 " focus: document.activeElement?.id || document.activeElement?.tagName}")
        before = browser.execute_script(state)
        # Drawn again as when the shell writes a file meanwhile: refresh(), waited for to its end.
        drawn = browser.execute_async_script("const done = arguments[arguments.length - 1];"
                                             " refresh().then(() => done(true), () => done(false))")
        time.sleep(0.5)
        after = browser.execute_script(state)
        check("fr: the agreement drawn again keeps « remember » ticked and the focus on it — never on « Envoyer » (#1420, D101)",
              drawn and before == {"here": True, "remember": True, "focus": "agree-remember"} and after == before,
              {"drawn": drawn, "before": before, "after": after})
        # Left and come back to: a new arrival, the card drawn anew — « remember » unticked.
        browser.execute_script("location.hash = '#/'")
        left = wait_for(browser, lambda b: b.execute_script("return document.getElementById('agree').childElementCount === 0"), 5)
        browser.execute_script("location.hash = '#/agree/2026-10-18_11-00'")
        back = bool(wait_for(browser, lambda b: b.find_elements(By.ID, "agree-local-open"), 5))
        time.sleep(0.5)
        again = browser.execute_script(state)
        check("fr: the agreement left and come back to is drawn anew, « remember » unticked (#1420)",
              left and back and again["remember"] is False, {"left": left, "back": back, "again": again})
        # Straight to another meeting's agreement that reads the same: its own card, never the first one's,
        # whose « Envoyer » would send the first meeting away.
        heading = "return document.querySelector('#agree h1')?.textContent ?? ''"
        first = browser.execute_script(heading)
        browser.execute_script("location.hash = '#/agree/2026-10-18_14-00'")
        # The second card's own heading awaited: #agree emptied at once on the way (leavePage) reads "" meanwhile.
        moved = wait_for(browser, lambda b: "14:00" in b.execute_script(heading), 5)
        second = browser.execute_script(heading)
        check("fr: from one agreement straight to another that reads the same, the second meeting's card is drawn (#1420)",
              moved and "11:00" in first and "14:00" in second and "11:00" not in second,
              {"first": first, "second": second})
        # The question itself changed where it is shown — Kitokey's own engine's model gone meanwhile —: drawn again,
        # the card says what is now true, never what was read before.
        (data / "kitokey" / "models" / LLM_MODEL).unlink()
        redrawn = browser.execute_async_script("const done = arguments[arguments.length - 1];"
                                               " refresh().then(() => done(true), () => done(false))")
        gone = wait_for(browser, lambda b: not b.find_elements(By.ID, "agree-local-open") and b.find_elements(By.ID, "agree-send"), 5)
        check("fr: the agreement read again and changed in place is drawn again: the engine's model gone, no longer offered (#1420, D219)",
              redrawn and gone, {"redrawn": redrawn, "gone": gone})
