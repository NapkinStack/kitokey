"""The window's e2e: player (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import re
import shutil
import struct
import time
import wave
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import LESS_MOTION, TOKEN_COLOUR, axe_violations, composed, contrast, padlock_not_alone, shot_themed
from e2e.page import ANCHORS_MEETING, arrival, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, asking_less_motion, session, wait_for


def waveform_drawn(now: dt.datetime) -> None:
    """CO. #1201 (#1179 B, the decider's « forme d'onde par voix »): a meeting's player drawn as each voice's
    loudness — yours above the line, the meeting's below —, read by the shell from its tracks and kept in the
    session's derived/ (session-audio v2 and v3), never in a v1 session's folder. It takes the turns' place without
    moving the page; what was played is drawn whole, what remains at 0.7; the pointer is told the time it is over;
    no track that reads, the turns stay. In French."""
    print("CO. a meeting's player as a waveform per voice, read once and kept in derived/, the turns kept when no track reads (#1201)")
    rate = 16_000

    def tone(path: Path, level: float, on) -> None:
        frames = bytearray()
        for frame in range(60 * rate):
            t = frame / rate
            value = (level if (frame // 40) % 2 == 0 else -level) if on(t) else 0.0
            frames += struct.pack("<h", int(value * 32767))
        with wave.open(str(path), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(2)
            made.setframerate(rate)
            made.writeframes(bytes(frames))

    def meeting(folder: Path, form: str, readable: bool, said: bool = True) -> None:
        session(folder, now - dt.timedelta(days=1), 1, {}, form)
        names = ("me.wav", "others.wav") if form == "v1" else ("local.wav", "remote.wav")
        if readable:
            tone(folder / names[0], 0.5, lambda t: t < 30)
            tone(folder / names[1], 0.25, lambda t: t >= 30)
        else:
            for name in names:
                (folder / name).write_bytes(b"RIFF not a wave" + bytes(4096))
        if form != "v1":
            record = json.loads((folder / "session.json").read_text())
            record["tracks"] = {"local": {"device": "Mic"}, "remote": {"device": "Speaker"}}
            (folder / "session.json").write_text(json.dumps(record))
            (folder / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n{"track":"remote","sample":0,"at":0.0}\n')
        (folder / "transcript.jsonl").write_text(
            '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
            + ('{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":30.0,"text":"Bonjour à tous."}\n'
               '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":30.0,"end":60.0,"text":"Bonjour."}\n' if said else '')
            + '{"type":"complete","duration":60.0}\n')

    meetings = WORK / "waveform"
    # D158's two older than the others: `#/` shows the last meeting beside the list (D61), which would read its peaks
    # before its arrival is watched.
    v3, v1, unread, unsaid, hollow = (meetings / name for name in
                                      ("2026-11-21_09-00", "2026-11-21_10-00", "2026-11-21_11-00", "2026-11-21_08-00", "2026-11-21_07-00"))
    meeting(v3, "v3", True)
    meeting(v1, "v1", True)
    meeting(unread, "v3", False)
    # D158: its tracks read, its transcript without a turn — no real content to hold the waveform's place.
    meeting(unsaid, "v3", True, said=False)
    # D158 (ines on #1555): its tracks whole WAVs of no frame — playable, but no peak to read.
    meeting(hollow, "v3", True)
    for name in ("local.wav", "remote.wav"):
        with wave.open(str(hollow / name), "wb") as made:
            made.setnchannels(1)
            made.setsampwidth(2)
            made.setframerate(rate)
            made.writeframes(b"")
    drawn = ("const w = document.querySelector('#meeting .drawing .wave'); if (!w) return null;"
             " const cols = [...w.querySelectorAll('.col')], h = (c, s) => c.querySelector('i.' + s).getBoundingClientRect().height;"
             " return {width: w.getBoundingClientRect().width, count: cols.length, up: cols.map(c => h(c, 'up')), down: cols.map(c => h(c, 'down')),"
             " played: cols.filter(c => c.classList.contains('played')).length,"
             " opacity: cols.length ? [getComputedStyle(cols[0].querySelector('i')).opacity, getComputedStyle(cols[cols.length - 1].querySelector('i')).opacity] : [],"
             " turns: document.querySelectorAll('#meeting .drawing .relief').length, height: document.querySelector('#meeting .drawing').getBoundingClientRect().height}")
    with Window(meetings, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n') as browser:
        browser.set_window_size(1100, 800)

        def page(folder: Path):
            browser.execute_script("location.hash = '#/'")
            browser.execute_script("location.hash = arguments[0]", f"#/meeting/{folder.name}")
            wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, "#meeting .drawing"), 10)

        # No track that reads: no player's card (D121 criterion 5, replacing #1201's turns drawn from the transcript), one
        # line says it cannot be played.
        browser.execute_script("location.hash = '#/'")
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{unread.name}")
        unread_read = ("const n = document.getElementById('no-player'); return document.getElementById('meeting').dataset.name === arguments[0] && n"
                       " ? [!!document.querySelector('#meeting .drawn'), document.querySelectorAll('#meeting .wave').length, n.innerText] : null")
        turns = wait_for(browser, lambda b: b.execute_script(unread_read, unread.name), 10) and browser.execute_script(unread_read, unread.name)
        time.sleep(3)
        check("no track that reads: no player's card, no waveform, and said not playable (D121 criterion 5)",
              turns and not turns[0] and turns[1] == 0 and "ne peut pas être lu" in turns[2], turns)
        check("and nothing kept for it", not (unread / "derived").exists(), sorted(p.name for p in unread.iterdir()))
        # D158: opened from the list, which shows another meeting, its tracks read for the first time.
        browser.execute_script("location.hash = '#/'")
        opened = arrival(browser, v3.name)
        check("its page opened, 1100 px light: from its first drawn frame until it settles, no block moves more than 1 px —"
              " the legend, the player, the tabs, Partager (D158)",
              opened.get("settled") and opened.get("arrived") and opened.get("shifts") == []
              and {ANCHORS_MEETING[i] for i in (0, 1, 2, 6)} <= set(opened.get("seen", [])), opened)
        check("its peaks not kept yet: the waveform's place holds one neutral placeholder — 6 px bars on --color-sunken, no"
              " spinner —, then the waveform; who spoke never drawn first, then replaced (D188, reversing D158)",
              opened.get("kinds") == ["wave-waiting", "wave arrives"] and opened.get("waiting") == {"height": 6, "sunken": True, "spinner": 0},
              [opened.get("kinds"), opened.get("waiting"), opened.get("pages")])
        # Its fade read on the waveform that came over the placeholder: one drawn again later has none.
        fade = browser.execute_script("const w = document.querySelector('#meeting .drawing .wave');"
                                      " return w ? getComputedStyle(w).animationName + ' ' + getComputedStyle(w).animationDuration : null")
        # D158: a meeting with no turn to draw — its tracks read, its transcript empty —, opened from the list.
        browser.execute_script("location.hash = '#/'")
        bare = arrival(browser, unsaid.name)
        check("no turn to draw: the waveform's place holds a placeholder — 6 px bars on --color-sunken, no spinner —, then"
              " the waveform, its height 88 px throughout, no block moving (D158)",
              bare.get("settled") and bare.get("shifts") == [] and bare.get("kinds") == ["wave-waiting", "wave arrives"]
              and bare.get("waiting") == {"height": 6, "sunken": True, "spinner": 0}
              and bare.get("height", {}).get("first") == bare.get("height", {}).get("last") == 88,
              [bare.get("kinds"), bare.get("waiting"), bare.get("height"), bare.get("shifts"), bare.get("pages")])
        # ines on #1555: its tracks play but give no peak — who spoke stays as it was drawn, never drawn again over itself.
        browser.execute_script("location.hash = '#/'")
        flat = arrival(browser, hollow.name)
        check("tracks that play but give no peak: who spoke drawn from the transcript in the placeholder's place, once, no block"
              " moving (D188, ines on #1555)",
              # Its tracks giving no peak at once, the placeholder can be gone before a frame paints it (i-d188-green1).
              flat.get("settled") and flat.get("arrived") and flat.get("shifts") == []
              and flat.get("kinds") in (["wave-waiting", "relief arrives"], ["relief arrives"]),
              [flat.get("kinds"), flat.get("shifts"), flat.get("settled"), flat.get("pages")])
        page(v3)
        # Its columns drawn at its first frame, once its width is known: waited for, not only its box.
        came = wait_for(browser, lambda b: (b.execute_script(drawn) or {}).get("count", 0) > 0, 15)
        got = browser.execute_script(drawn) or {}
        check("its tracks read: the waveform takes the turns' place, its bars grouped to its width (#1201)",
              came and got.get("turns") == 0 and got["count"] == min(600, int((got["width"] + 2) // 5)) and got["count"] > 50, {k: got.get(k) for k in ("turns", "count", "width")})
        half = got.get("count", 0) // 2
        up, down = got.get("up", []), got.get("down", [])
        check("you above the line where you speak, the meeting below where it does; a voice silent a 2 px stub (#1201)",
              up and min(up[:half - 1]) >= 30 and max(up[half + 1:]) <= 2.5 and max(down[:half - 1]) <= 2.5 and min(down[half + 1:]) >= 30,
              [up[:3], up[-3:], down[:3], down[-3:]])
        check("the drawing keeps its height: the placeholder's before its data, the waveform's after, 88 px (D188)",
              opened.get("height", {}).get("first") == opened.get("height", {}).get("last") == got.get("height") == 88,
              [opened.get("height"), got.get("height")])
        check("the waveform fades in over the placeholder it replaces, --d-base: 200 ms (D188)", fade == "wave-arrives 0.2s", fade)
        kept = v3 / "derived" / "peaks.json"
        check("its peaks kept in the session's derived/ (session-audio/v3)", kept.is_file(), sorted(p.name for p in v3.iterdir()))
        before = kept.stat().st_mtime_ns if kept.is_file() else None
        # The slider, by keyboard: Home, then 30 s on; then the end.
        browser.execute_script("document.querySelector('#meeting .drawing').focus()")
        ActionChains(browser).send_keys(Keys.HOME).perform()
        time.sleep(0.5)
        start = browser.execute_script(drawn)
        ActionChains(browser).send_keys(Keys.PAGE_UP).perform()
        wait_for(browser, lambda b: (b.execute_script(drawn) or {}).get("played", 0) > 0, 5)
        middle = browser.execute_script(drawn)
        check("what was played drawn whole, what remains at 45 % (D164): at 0 none, at 30 s half of it (#1201)",
              start["played"] == 0 and abs(middle["played"] - middle["count"] / 2) <= 1 and middle["opacity"] == ["1", "0.45"],
              [start["played"], middle["played"], middle["count"], middle["opacity"]])
        # The pointer over a quarter of it is told 00:15.
        box = browser.execute_script("const r = document.querySelector('#meeting .drawing .wave').getBoundingClientRect(); return [r.width, r.height]")
        ActionChains(browser).move_to_element_with_offset(browser.find_element(By.CSS_SELECTOR, "#meeting .drawing .wave"), int(-box[0] / 4), 0).perform()
        told = wait_for(browser, lambda b: b.execute_script("const t = document.querySelector('#meeting .wave .tip'); return t && !t.hidden ? t.textContent : null"), 3)
        tip = browser.execute_script("const t = document.querySelector('#meeting .wave .tip'); return t && !t.hidden ? t.textContent : null")
        check("the pointer over a quarter of it is told the time there, 00:15 (#1201)", bool(told) and tip in ("00:14", "00:15", "00:16"), tip)
        for width in (1100, 420):
            browser.set_window_size(width, 800)
            time.sleep(0.6)
            browser.execute_script("document.querySelector('#meeting .drawing').scrollIntoView({block: 'center'})")
            for theme in ("light", "dark"):
                shot_themed(browser, f"co-waveform-{width}-{theme}", theme)
        browser.set_window_size(1100, 800)
        # ines on #1555: the page drawn again where it stands, its reading changed (its minutes come), keeps the
        # waveform already read — no placeholder between, no fade again (D158: the fade is the content's arrival).
        browser.execute_script("window.__waited = false; document.querySelector('#meeting .drawing .wave').__seen = true;"
                               " new MutationObserver(() => { if (document.querySelector('#meeting .wave-waiting')) window.__waited = true; })"
                               ".observe(document.getElementById('meeting'), { subtree: true, childList: true })")
        (v3 / "minutes.md").write_text("---\ncontract: minutes/v1\nmade: 2026-11-21T10:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n"
                                       "## 1.\n\nLe point.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        redrawn = wait_for(browser, lambda b: b.execute_script(
            "const w = document.querySelector('#meeting .drawing .wave'); return !!w && !w.__seen && !!document.querySelector('#meeting .card.minutes')"), 10)
        again = browser.execute_script("const w = document.querySelector('#meeting .drawing .wave');"
                                       " return {waited: window.__waited, fade: w ? getComputedStyle(w).animationName : null}")
        check("drawn again where it stands, its minutes come: the waveform already read stays, no placeholder between, no fade again (ines, #1555)",
              redrawn and again == {"waited": False, "fade": "none"}, [redrawn, again])
        page(v1)
        waved = wait_for(browser, lambda b: (b.execute_script(drawn) or {}).get("count", 0) > 0, 15)
        check("a v1 session drawn too, and nothing written in its folder: version 1 names no derived/ (#1201)",
              waved and not (v1 / "derived").exists(), sorted(p.name for p in v1.iterdir()))
        page(v3)
        wait_for(browser, lambda b: b.execute_script(drawn), 15)
        check("opened again, its peaks read from derived/, not written again", kept.is_file() and kept.stat().st_mtime_ns == before,
              [before, kept.stat().st_mtime_ns if kept.is_file() else None])


def waveform_at_first_opening(now: dt.datetime) -> None:
    """DU. D188: a meeting just recorded has its peaks read as its transcript begins and kept in its derived/, so that
    its page, opened afterwards, draws its waveform at once — never who spoke first, replaced by it. In French."""
    print("DU. a meeting just recorded: its peaks kept as its transcript begins, its page opened with its waveform, never the turns first (D188)")
    meetings = WORK / "first-opening"
    meetings.mkdir(parents=True)
    model = meetings / "m.bin"
    model.write_bytes(b"model")
    # What the played recorder stops with (`playable-track`): 6 s that speak, 16 bits at 16 kHz.
    rate = 16_000
    with wave.open(str(meetings / "playable-track"), "wb") as made:
        made.setnchannels(1)
        made.setsampwidth(2)
        made.setframerate(rate)
        made.writeframes(b"".join(struct.pack("<h", 12000 if (frame // 40) % 2 == 0 else -12000) for frame in range(6 * rate)))
    recording = meetings / "2026-10-18_12-00"
    live = lambda b: "live" in (b.find_element(By.ID, "record").get_attribute("class") or "")
    with Window(meetings, "fr_FR.UTF-8", f'after = "transcript"\nreminder = false\nmodel = "{model}"\n') as browser:
        browser.set_window_size(1100, 800)
        # Recorded from Settings: `#/` would show the meeting beside the list (D61) and ask its peaks itself, so a
        # peaks file found below would prove nothing of the transcription's own (i-d188-red1 at 95909f84).
        browser.execute_script("location.hash = '#/settings'")
        wait_for(browser, lambda b: not b.find_elements(By.CSS_SELECTOR, "#meeting .drawing"), 10)
        browser.find_element(By.ID, "record").click()
        started = wait_for(browser, lambda b: (recording / "session.json").exists() and live(b), 10)
        # A press within half a second is the start's own (D68).
        time.sleep(0.6)
        browser.find_element(By.ID, "record").click()
        transcript = recording / "transcript.jsonl"
        kept = recording / "derived" / "peaks.json"
        made = wait_for(browser, lambda b: transcript.is_file() and '"complete"' in transcript.read_text() and kept.is_file(), 20)
        # Its transcription over in the shell too: its card, still on a page opened before, would leave it (i-d188-green1).
        made = made and wait_for(browser, lambda b: b.execute_script(
            "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.transcripts_waiting.length === 0)"), 15)
        check("a meeting just recorded: its transcript made, its peaks kept in its derived/ before its page asks for them (D188)",
              started and made, sorted(p.name for p in recording.iterdir()) if recording.exists() else None)
        opened = arrival(browser, recording.name)
        kinds = opened.get("kinds", [])
        check("its page opened for the first time: the waveform drawn, never who spoke first — no .relief before .wave (D188)",
              opened.get("settled") and opened.get("arrived") and kinds and "relief" not in kinds and kinds[-1].startswith("wave")
              and not kinds[-1].startswith("wave-waiting") and opened.get("shifts") == [],
              [kinds, opened.get("shifts"), opened.get("pages")])
    # Less motion asked: a meeting whose peaks are not kept yet — its placeholder, then its waveform with no fade.
    calm = WORK / "first-opening-calm"
    calm.mkdir(parents=True)
    for folder in (calm / "2026-10-19_09-00", calm / "2026-10-17_09-00"):
        session(folder, now - dt.timedelta(days=1), 1, {})
        shutil.copy(recording / "local.wav", folder / "local.wav")
        shutil.copy(recording / "clock.jsonl", folder / "clock.jsonl")
        shutil.copy(transcript, folder / "transcript.jsonl")
        record = json.loads((folder / "session.json").read_text())
        record["tracks"] = {"local": {"device": "Mic"}}
        (folder / "session.json").write_text(json.dumps(record))
    # The older one watched: `#/` shows the newer beside the list (D61), whose peaks it reads.
    watched = calm / "2026-10-17_09-00"
    with asking_less_motion(Window(calm, "fr_FR.UTF-8", 'after = "nothing"\nreminder = false\n')) as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script("location.hash = '#/'")
        unkept = not (watched / "derived" / "peaks.json").exists()
        still = arrival(browser, watched.name)
        fade = browser.execute_script("const w = document.querySelector('#meeting .drawing .wave'); return w ? getComputedStyle(w).animationName : null")
        # `arrives` is put only on a shape that replaced the placeholder (ui/window.js): its peaks ready within the
        # page's first frame, the placeholder is gone before a frame samples it (#1674, as i-d188-green1 for `flat`).
        check("less motion asked: the placeholder, then the waveform with no fade, nothing moving (D188, WCAG 2.3.3)",
              browser.execute_script(LESS_MOTION) and unkept and still.get("kinds") in (["wave-waiting", "wave arrives"], ["wave arrives"])
              and fade == "none" and still.get("shifts") == [],
              [browser.execute_script(LESS_MOTION), unkept, still.get("kinds"), fade, still.get("shifts")])


def player_drawn(now: dt.datetime) -> None:
    """D164. The player as v5 and the site draw it: two voices either side of a centre line, the part heard full, a ghost
    head on hover, a round play button, every key a player has."""
    print("D164. the waveform 3 px columns 2 px apart, « Vous » above in --color-voice-you, « Les autres » below in"
          " --color-voice-others, played 100 %, the rest 45 %; a ghost head; play round 36 px; the media player's keys")
    meetings = WORK / "player-drawn"
    playable = meetings / "2026-10-22_10-00"
    # 80 s of sound, the meeting as long: long enough for 30 s seeks to land inside it, its end the sound's.
    session(playable, now - dt.timedelta(days=1), 2, {})
    with wave.open(str(playable / "local.wav"), "wb") as made:
        made.setnchannels(1)
        made.setsampwidth(2)
        made.setframerate(16000)
        made.writeframes(bytes(2 * 16000 * 80))
    (playable / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    # Its transcript there: before one, the drawing is a bare track and no waveform is read (#1116, D158).
    (playable / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.0,"end":40.0,"text":"Bonjour à tous."}\n'
        '{"type":"segment","speaker":"others","track":"remote","voice":null,"start":40.0,"end":80.0,"text":"Bonjour."}\n'
        '{"type":"complete","duration":80.0}\n')
    record = json.loads((playable / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    record["stopped"] = (dt.datetime.fromisoformat(record["started"]) + dt.timedelta(seconds=80)).isoformat(timespec="seconds")
    (playable / "session.json").write_text(json.dumps(record))
    # Each voice's loudness, laid over the shell's: a silent file has none to draw.
    # Assigning `__TAURI__.core.invoke` is lost without a word (#1395): the whole global is doubled, as #1400's, and the
    # peaks read for the page's life forgotten so this meeting's are read through the double (D158).
    stub = ("const t = window.__TAURI__, core = t.core; const ramp = (k) => Array.from({length: 400}, (_, i) => 0.2 + 0.8 * Math.abs(Math.sin(i / k)));"
            " const held = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) => asked === 'peaks_of'"
            "   ? Promise.resolve({ local: ramp(7), remote: ramp(11), seconds: 80 }) : core.invoke(asked, rest, options) });"
            " const top = Object.assign({}, t, { core: held }); try { window.__TAURI__ = top; } catch (x) {}"
            " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });"
            " peaksRead.clear();")
    READ = (
        TOKEN_COLOUR + "const m = document.getElementById('meeting'), w = m.querySelector('.wave'), s = m.querySelector('[role=slider]'), b = document.getElementById('play');"
        " if (!w || !s || !b) return null; const cols = [...w.querySelectorAll('.col')]; if (cols.length < 3) return null;"
        " const role = (r) => token(r, w);"
        " const box = (e) => e.getBoundingClientRect(); const [a, c] = [box(cols[0].querySelector('.up')), box(cols[1].querySelector('.up'))];"
        " const up = cols[0].querySelector('.up'), down = cols[0].querySelector('.down');"
        " const played = cols.find((x) => x.classList.contains('played')), rest = cols.findLast((x) => !x.classList.contains('played'));"
        " const g = w.querySelector('.ghost'), t = w.querySelector('.tip'), head = m.querySelector('.playhead'), bb = box(b), bs = getComputedStyle(b);"
        " return {width: Math.round(a.width * 10) / 10, gap: Math.round((c.left - a.right) * 10) / 10,"
        "  above: box(up).bottom <= box(down).top, you: getComputedStyle(up).backgroundColor, others: getComputedStyle(down).backgroundColor,"
        "  wantYou: role('--color-voice-you'), wantOthers: role('--color-voice-others'), accent: role('--color-accent'),"
        "  played: played ? getComputedStyle(played.querySelector('i')).opacity : null, rest: rest ? getComputedStyle(rest.querySelector('i')).opacity : null,"
        "  head: head ? Math.round(box(head).width) : null,"
        "  ghost: g && g.getClientRects().length ? Math.round(box(g).left + box(g).width / 2 - box(w).left) : null, tip: t && !t.hidden ? t.textContent : null,"
        "  play: [Math.round(bb.width), Math.round(bb.height)], round: parseFloat(bs.borderTopLeftRadius) >= bb.width / 2 - 0.5, fill: bs.backgroundColor,"
        "  now: Number(s.getAttribute('aria-valuenow')), max: Number(s.getAttribute('aria-valuemax')), text: s.getAttribute('aria-valuetext'),"
        "  playing: b.getAttribute('aria-label') === words.pause, focused: document.activeElement === s}")
    with Window(meetings, "fr_FR.UTF-8") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(stub)
        browser.execute_script(f"location.hash = '#/meeting/{playable.name}'")
        # The read that held is the one checked: a redraw gives a new .wave, its columns only at its next frame, on
        # main as here (i-dm2-main1, i-dm2-head2), and a second read could land in it (i-l2-wide1 at 312d5f65).
        held = [{}]

        def ready(b) -> bool:
            held[0] = b.execute_script(READ) or {}
            return held[0].get("max", 0) >= 79

        drawn = wait_for(browser, ready, 15)
        got = held[0]
        check("its waveform columns 3 px wide and 2 px apart, « Vous » above the centre line and « Les autres » below (D164 1)",
              drawn and got.get("width") == 3 and got.get("gap") == 2 and got.get("above"), got)
        # Each theme's voices once drawn (#1726): a read taken at once could land in a redraw's frame, its new .wave
        # without columns yet, and READ gave null (got ['light', False, False, True], twice in 47 runs). The read that
        # held is the one checked.
        themed = []
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)

            def coloured(b) -> bool:
                read = b.execute_script(READ) or {}
                held[0] = [theme, bool(read.get("you")) and read.get("you") == read.get("wantYou"),
                           bool(read.get("others")) and read.get("others") == read.get("wantOthers"), read.get("fill") == read.get("accent")]
                return held[0][1] and held[0][2]

            wait_for(browser, coloured, 5)
            themed.append(held[0])
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        check("« Vous » --color-voice-you, « Les autres » --color-voice-others, light and dark (D164 1)",
              all(you and others for _, you, others, _ in themed), themed)
        slider = browser.find_element(By.CSS_SELECTOR, "#meeting [role=slider]")
        box = slider.rect
        ActionChains(browser).move_to_element_with_offset(slider, 0, 0).perform()
        hovered = wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("ghost") is not None, 3)
        over = browser.execute_script(READ) or {}
        check("the pointer over it: a ghost head where it is, its time in a tip (D164 1)",
              hovered and abs(over["ghost"] - box["width"] / 2) <= 3 and bool(re.fullmatch(r"\d?\d:\d\d", over.get("tip") or "")), over)
        # The keys, from the start: each step's time read in aria-valuenow, said in aria-valuetext.
        browser.execute_script("arguments[0].focus()", slider)
        end = got.get("max", 80)
        steps = [(Keys.ARROW_RIGHT, None, 5), (Keys.ARROW_RIGHT, Keys.SHIFT, 35), (Keys.PAGE_UP, None, 65), (Keys.ARROW_LEFT, Keys.SHIFT, 35),
                 (Keys.PAGE_DOWN, None, 5), (Keys.ARROW_LEFT, None, 0), (Keys.ARROW_LEFT, Keys.SHIFT, 0), (Keys.END, None, end),
                 (Keys.ARROW_RIGHT, Keys.SHIFT, end), (Keys.HOME, None, 0)]
        wrong = []
        for key, held, want in steps:
            chain = ActionChains(browser)
            (chain.key_down(held).send_keys(key).key_up(held) if held else chain.send_keys(key)).perform()
            landed = wait_for(browser, lambda b, want=want: abs((b.execute_script(READ) or {}).get("now", -9) - want) <= 0.25, 5)
            read = browser.execute_script(READ) or {}
            # Said as the time it landed on: the end is the sound's last frame, a tenth before it.
            if not landed or not read.get("text", "").startswith(clock_said(read.get("now", -9))):
                wrong.append([("shift+" if held else "") + repr(key), want, read.get("now"), read.get("text")])
        check("← → 5 s, Shift with ← → and PageUp PageDown 30 s, Home and End, bound at 0 and at the end; aria-valuetext the new time (D164 2)",
              drawn and not wrong, wrong)
        rest = browser.execute_script(READ) or {}
        ActionChains(browser).send_keys(Keys.SPACE).perform()
        # Read once something is played: at its first frame, no column is yet.
        playing = wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("playing") and (b.execute_script(READ) or {}).get("now", 0) >= 0.5, 5)
        moving = browser.execute_script(READ) or {}
        ActionChains(browser).send_keys(Keys.SPACE).perform()
        paused = wait_for(browser, lambda b: not (b.execute_script(READ) or {}).get("playing"), 5)
        check("Space on the waveform plays and pauses it, the focus kept (D164 2)", playing and paused and moving.get("focused"), [playing, paused, moving.get("focused")])
        check("play round, filled with the accent, 36 px, its box the same playing and paused; a 2 px playhead (D164 1)",
              rest.get("play") == [36, 36] and moving.get("play") == [36, 36] and rest.get("round") and rest.get("fill") == rest.get("accent")
              and rest.get("head") == 2, [rest.get("play"), moving.get("play"), rest.get("round"), rest.get("fill"), rest.get("accent"), rest.get("head")])
        check("the part played at full opacity, the rest at 45 % (D164 1)", moving.get("played") == "1" and moving.get("rest") == "0.45", [moving.get("played"), moving.get("rest")])
        # A click seeks there; a drag, where it is let go.
        ActionChains(browser).move_to_element_with_offset(slider, round(box["width"] / 4), 0).click().perform()
        clicked = wait_for(browser, lambda b: abs((b.execute_script(READ) or {}).get("now", -99) - 0.75 * 80) <= 2, 5)
        at_click = (browser.execute_script(READ) or {}).get("now")
        ActionChains(browser).move_to_element_with_offset(slider, -round(box["width"] / 4), 0).click_and_hold() \
            .move_by_offset(round(box["width"] / 8), 0).move_by_offset(-round(box["width"] / 8), 0).move_by_offset(-round(box["width"] / 8), 0).perform()
        dragging = wait_for(browser, lambda b: abs((b.execute_script(READ) or {}).get("now", -99) - 0.125 * 80) <= 2, 5)
        ActionChains(browser).release().perform()
        dropped = (browser.execute_script(READ) or {}).get("now")
        check("a click seeks where it is; a drag follows the pointer and seeks where it is let go (D164 2)",
              clicked and dragging and abs((dropped or -99) - 0.125 * 80) <= 2, [at_click, dragging, dropped])
        # Dragged out of the drawing, it still follows to its end: the pointer captured, as a range input's thumb (ines F4,
        # #1584). Out above it, within the window, then to its right edge.
        ActionChains(browser).move_to_element(slider).click_and_hold().move_by_offset(0, -round(box["height"] / 2) - 16) \
            .move_by_offset(round(box["width"] / 2) - 2, 0).perform()
        outside = wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("now", -99) >= 0.95 * 80, 5)
        out_at = (browser.execute_script(READ) or {}).get("now")
        ActionChains(browser).release().perform()
        check("a drag that leaves the drawing still moves the playhead, held at the end (pointer capture, D164 2)", outside, out_at)
        check("the player: axe finds no violation", not axe_violations(browser))
        for theme in ("light", "dark"):
            shot_themed(browser, f"d164-player-{theme}", theme)


def clock_said(seconds: float) -> str:
    """The start of the slider's aria-valuetext at a time: the page's `clock`, « mm:ss » under an hour."""
    whole = int(seconds + 0.05)
    return f"{whole // 60:02d}:{whole % 60:02d}"


def player_when_it_plays(now: dt.datetime) -> None:
    """DM. A meeting's player shows only when its audio plays: freed, or there and not playable, no card — one muted line
    says why, above the tabs; at 420 px, « Détails » folded, the player and the tabs in the first screen (D121 4b-2,
    criterion 5)."""
    print("DM. the player only when its audio plays, a muted line otherwise; at 420 px the player and the tabs in the first screen (D121 4b-2)")
    meetings = WORK / "playing"
    lines = "".join(json.dumps(line, ensure_ascii=False) + "\n" for line in [
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
        *({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 2.0 * i, "end": 2.0 * i + 1.5,
           "text": "Une phrase de la transcription."} for i in range(1, 4)),
        {"type": "complete", "duration": 10.0},
    ])
    # A sound the window plays: one track, written as recorded, its clock.
    playable = meetings / "2026-10-22_10-00"
    session(playable, now - dt.timedelta(days=1), 1, {})
    with wave.open(str(playable / "local.wav"), "wb") as made:
        made.setnchannels(2)
        made.setsampwidth(3)
        made.setframerate(48000)
        made.writeframes(bytes(6 * 48000 * 10))
    (playable / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    record = json.loads((playable / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (playable / "session.json").write_text(json.dumps(record))
    # Its audio freed; and audio there that no track of this version plays.
    freed = meetings / "2026-10-21_10-00"
    session(freed, now - dt.timedelta(days=2), 1, {})
    unplayable = meetings / "2026-10-20_10-00"
    session(unplayable, now - dt.timedelta(days=3), 1, {"local.wav": 4000})
    for folder in (playable, freed, unplayable):
        (folder / "transcript.jsonl").write_text(lines)
    # Its audio freed, and neither a transcript nor a summary made (D217, #1229): the note promises nothing left.
    bare = meetings / "2026-10-19_10-00"
    session(bare, now - dt.timedelta(days=4), 1, {})
    # Its audio freed, its summary kept with no transcript, then both kept: each named as the meeting holds it (D217, ines on #1714).
    MADE = ("---\ncontract: minutes/v1\nmade: 2026-10-21T11:30:00+02:00\nprovider: local\nmodel: qwen3:8b\n"
            "context: null\n---\n\n## A\n\nUn point.\n\n## B\n\n## C\n")
    summarised = meetings / "2026-10-18_10-00"
    session(summarised, now - dt.timedelta(days=5), 1, {})
    (summarised / "minutes.md").write_text(MADE)
    kept = meetings / "2026-10-17_10-00"
    session(kept, now - dt.timedelta(days=6), 1, {})
    (kept / "transcript.jsonl").write_text(lines)
    (kept / "minutes.md").write_text(MADE)
    PLAYER = ("const m = document.getElementById('meeting'), c = m.querySelector('.drawn'), n = document.getElementById('no-player'),"
              " cols = m.querySelector('.columns');"
              " return {name: m.dataset.name, card: !!c && c.getClientRects().length > 0, play: !!document.getElementById('play'),"
              " note: n ? n.innerText.trim() : null, muted: !!n && n.classList.contains('note') && !n.closest('.card'),"
              " above: !!n && !!cols && !!(n.compareDocumentPosition(cols) & Node.DOCUMENT_POSITION_FOLLOWING)}")
    def shown(browser, name):
        browser.execute_script(f"location.hash = '#/meeting/{name}'")
        wait_for(browser, lambda b: (lambda p: p["name"] == name and (p["play"] or p["note"]))(b.execute_script(PLAYER)), 10)
        return browser.execute_script(PLAYER)
    with Window(meetings, "fr_FR.UTF-8") as browser:
        browser.set_window_size(1100, 800)
        got = shown(browser, playable.name)
        check("its audio plays: the player's card, « Écouter » in it, no line in its place", got["card"] and got["play"] and got["note"] is None, got)
        # « Écouter », an icon button of the design system's (D155, the design audit's F4): its width the same playing or not,
        # its name said by aria-label, an svg and no words in it; where the playback is read « m:ss / m:ss » in the text's
        # face (the design system's --font-text, as D152 sets it), its figures tabular (Spotify's, YouTube's player; no monospace).
        PLAY = ("const b = document.getElementById('play'), t = document.getElementById('played'); if (!b || !t) return null;"
                " const s = getComputedStyle(t), probe = document.createElement('span'); probe.style.fontFamily = 'var(--font-text)'; t.parentNode.append(probe);"
                " const text = getComputedStyle(probe).fontFamily; probe.remove();"
                " const tip = (e) => { const t = e?.closest('.tipped')?.querySelector(':scope > .tooltip'); return t ? t.textContent.replace(/\\s+/g, ' ').trim() : null; }; return {width: Math.round(b.getBoundingClientRect().width * 10) / 10, label: b.getAttribute('aria-label'), title: b.hasAttribute('title') ? 'native' : tip(b),"
                " icon: b.matches('.button.icon') && b.querySelectorAll(':scope > svg.glyph').length === 1,"
                " words: [...b.childNodes].filter((n) => n.nodeType === Node.TEXT_NODE && n.textContent.trim()).length,"
                " at: t.textContent, family: s.fontFamily, face: s.fontFamily === text && !/mono/i.test(s.fontFamily), tabular: s.fontVariantNumeric.includes('tabular-nums')}")
        rest = browser.execute_script(PLAY) or {}
        check("« Écouter » an icon button: its name « Écouter » by aria-label and its tooltip, one svg, no words; « 0:00 / m:ss » in the text's face, tabular (D155)",
              rest.get("label") == "Écouter" and rest.get("title") == "Écouter" and rest.get("icon") and rest.get("words") == 0
              and bool(re.fullmatch(r"0:00 / [1-9]?\d:\d\d", rest.get("at") or ""))
              and rest.get("face") and rest.get("tabular"), rest)
        press(browser, "play")
        playing = wait_for(browser, lambda b: (b.execute_script(PLAY) or {}).get("label") == "Pause", 5)
        moving = browser.execute_script(PLAY) or {}
        check("pressed: « Pause » by aria-label and its tooltip, its width unchanged, one svg, no words, the time « m:ss / m:ss », the same length (D155)",
              playing and moving.get("title") == "Pause" and moving.get("width") == rest.get("width") and moving.get("icon") and moving.get("words") == 0
              and bool(re.fullmatch(r"0:\d\d / [1-9]?\d:\d\d", moving.get("at") or ""))
              and (moving.get("at") or "").split(" / ")[-1] == (rest.get("at") or "").split(" / ")[-1], [rest, moving])
        # Past an hour, « h:mm:ss » (ines on #1556): read from the page's own clock, no sound an hour long needed.
        clocks = browser.execute_script("return typeof playClock === 'function' ? [0, 65.9, 600, 3725].map((s) => playClock(s)) : null")
        check("the player's clock: « 0:00 », « 1:05 », « 10:00 », and « 1:02:05 » past an hour (D155)",
              clocks == ["0:00", "1:05", "10:00", "1:02:05"], clocks)
        press(browser, "play")
        wait_for(browser, lambda b: (b.execute_script(PLAY) or {}).get("label") == "Écouter", 5)
        # The button focused by the keyboard, as WebKit draws its ring (auditor-ba on #1532): shot in each theme.
        ActionChains(browser).send_keys(Keys.TAB).perform()
        browser.execute_script("document.getElementById('play').focus({preventScroll: true})")
        ringed = browser.execute_script("return document.getElementById('play').matches(':focus-visible')")
        check("« Écouter » focused by the keyboard, its ring drawn (:focus-visible) for its shots (D155)", ringed, ringed)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d155-play-focused-{theme}", theme)
        got = shown(browser, freed.name)
        check("its audio freed: no player's card, no « Écouter »; one muted line says why, above the tabs",
              not got["card"] and not got["play"] and "supprimé" in (got["note"] or "") and got["muted"] and got["above"], got)
        # It holds its transcript and no summary: the note names the transcript alone (D217, #1229).
        check("its audio freed, its transcript kept, no summary: the note names the transcript, never a summary (D217)",
              (got["note"] or "") == "L’audio a été supprimé pour faire de la place. La transcription reste.", got["note"])
        violations = axe_violations(browser)
        check("the page with no player: no violation of WCAG 2.2 A and AA (axe)", violations == [], violations)
        got = shown(browser, unplayable.name)
        check("its audio there, not playable: no player's card, no « Écouter »; one muted line says so, above the tabs",
              not got["card"] and not got["play"] and "ne peut pas être lu" in (got["note"] or "") and got["muted"] and got["above"], got)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d121-no-player-1100-{theme}", theme)
        got = shown(browser, bare.name)
        check("its audio freed, no transcript, no summary: the note says the audio was deleted and promises nothing left (D217)",
              not got["card"] and not got["play"] and (got["note"] or "") == "L’audio a été supprimé pour faire de la place." and got["muted"] and got["above"], got)
        got = shown(browser, summarised.name)
        check("its audio freed, its summary kept, no transcript: the note names the summary, never a transcript (D217)",
              (got["note"] or "") == "L’audio a été supprimé pour faire de la place. Le compte rendu reste.", got["note"])
        got = shown(browser, kept.name)
        check("its audio freed, its transcript and its summary kept: the note names both (D217)",
              (got["note"] or "") == "L’audio a été supprimé pour faire de la place. La transcription et le compte rendu restent.", got["note"])
        # 420 px, a phone's width: « Détails » folded, the player and the tabs within the first screen (the audit's 420 row).
        browser.set_window_size(420, 800)
        shown(browser, playable.name)
        FIRST = ("const r = (e) => e ? e.getBoundingClientRect() : null, p = r(document.getElementById('play')),"
                 " t = r(document.querySelector('#meeting [role=tablist]')), d = document.getElementById('meeting-details');"
                 " return {play: p && Math.round(p.bottom), tabs: t && Math.round(t.bottom), folded: !!d && !d.open, height: innerHeight, width: innerWidth}")
        first = browser.execute_script(FIRST)
        check("420 px: « Détails » folded, « Écouter » and the tabs within the first screen",
              first["width"] <= 420 and first["folded"] and first["play"] is not None and first["tabs"] is not None
              and first["play"] <= first["height"] and first["tabs"] <= first["height"], first)
        for theme in ("light", "dark"):
            shot_themed(browser, f"d121-player-420-{theme}", theme)


# D159 3: the ring on a row whose minutes are being made. Read in `arguments[0]` (the row): the row's height, the
# making's chip — its words shown, role, name —, the ring's arc and track strokes, the colours under them, its tooltip.
RING_READ = (
    TOKEN_COLOUR + "const row = document.querySelector(arguments[0]); if (!row) return null;"
    " const rgba = (t) => { const m = t.match(/rgba?\\(([^)]+)\\)/); if (!m) return null; const c = m[1].split(',').map(Number); return c.length < 4 ? [...c, 1] : c; };"
    " const behind = (e) => { const all = []; while (e) { const c = rgba(getComputedStyle(e).backgroundColor); if (c && c[3] > 0) { all.push(c); if (c[3] >= 1) break; } e = e.parentElement; } return all; };"
    " const role = (r) => rgba(token(r, row));"
    " const chip = row.querySelector('.chip.making:not([hidden])'); const ring = chip?.querySelector('svg.ring');"
    " const stroke = (s) => s ? rgba(getComputedStyle(s).stroke) : null; const tip = chip?.querySelector('.tooltip');"
    " return {height: row.getBoundingClientRect().height, chip: !!chip, words: chip ? chip.innerText.trim() : null,"
    "  role: chip?.getAttribute('role'), label: chip?.getAttribute('aria-label'), title: chip?.getAttribute('title'),"
    "  arc: stroke(ring?.querySelector('.arc')), track: stroke(ring?.querySelector('.track')), behind: chip ? behind(chip) : [],"
    "  accent: role('--color-accent'), edge: role('--color-edge'),"
    "  tip: tip ? {text: tip.textContent, shown: getComputedStyle(tip).visibility === 'visible'} : null}")


def ring_on_row(now: dt.datetime) -> None:
    """D159 3. A row whose minutes are being made says it by a ring, not words, named and tipped, its height kept."""
    print("D159 3. the row's ring: arc --color-accent, track --color-edge, 3:1 each, ± 0 px, « Compte rendu en cours » named and tipped")
    meetings = WORK / "ring"
    made, other = "2026-10-20_10-00", "2026-10-21_10-00"
    for day, name in enumerate((made, other)):
        session(meetings / name, now - dt.timedelta(days=2 - day), 20, {"local.wav": 1000})
        (meetings / name / "transcript.jsonl").write_text("")
    row = f'.sidebar a.session[href="#/meeting/{made}"]'
    # Minutes being made for it, laid over the shell's own answer: no model writes them here.
    stub = ("const [made] = arguments; const real = window.__TAURI__.core;"
            " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'makings'"
            " ? real.invoke(asked, ...rest).then((m) => ({ ...m, minutes: { name: made, model: 'm', host: '', seconds: 30 } })) : real.invoke(asked, ...rest) };"
            " return refresh();")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{other}'")
        wait_for(browser, lambda b: len(b.find_elements(By.CSS_SELECTOR, ".sidebar a.session")) == 2, 10)
        bare = (browser.execute_script(RING_READ, row) or {}).get("height")
        browser.execute_script(stub, made)
        drawn = wait_for(browser, lambda b: (b.execute_script(RING_READ, row) or {}).get("chip"), 10)
        reads = {}
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
            for selected in (False, True):
                browser.execute_script("for (const a of document.querySelectorAll('.sidebar a.session')) a.toggleAttribute('aria-current', false);"
                                       " if (arguments[1]) document.querySelector(arguments[0]).setAttribute('aria-current', 'page')", row, selected)
                reads[(theme, selected)] = browser.execute_script(RING_READ, row)
        browser.execute_script("document.documentElement.removeAttribute('data-theme')")
        first = reads.get(("light", False)) or {}
        check("being made, the row says it by a ring, no words: an image named « Compte rendu en cours » (D159 3)",
              drawn and first.get("words") == "" and first.get("role") == "img" and first.get("label") == "Compte rendu en cours"
              and first.get("arc") is not None and first.get("track") is not None and not first.get("title"),
              {k: first.get(k) for k in ("words", "role", "label", "title", "arc", "track")})
        same = lambda a, b: a is not None and b is not None and all(abs(x - y) <= 1 for x, y in zip(a[:3], b[:3]))
        wrong, faint = [], []
        for (theme, selected), got in reads.items():
            read = got or {}
            if not same(read.get("arc"), read.get("accent")) or not same(read.get("track"), read.get("edge")):
                wrong.append([theme, selected, read.get("arc"), read.get("accent"), read.get("track"), read.get("edge")])
            ground = composed(read.get("behind") or [[255, 255, 255, 1]])
            ratios = [round(contrast(read[part][:3], ground), 2) if read.get(part) else 0 for part in ("arc", "track")]
            if min(ratios) < 3:
                faint.append([theme, selected, ratios])
        check("its arc --color-accent and its track --color-edge, light and dark, on the row and the selected row (D159 3)", drawn and not wrong, wrong[:4])
        check("each at least 3:1 against the row's ground, the selected row included (WCAG 2.2 SC 1.4.11)", drawn and not faint, faint[:4])
        check("the row's height the same as with no ring (± 0 px)", bare is not None and first.get("height") == bare, [bare, first.get("height")])
        # The design system's tooltip: on hover, and on the row reached by the keyboard.
        ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, f"{row} .chip.making")).perform()
        hovered = wait_for(browser, lambda b: ((b.execute_script(RING_READ, row) or {}).get("tip") or {}).get("shown"), 3)
        tip = (browser.execute_script(RING_READ, row) or {}).get("tip")
        ActionChains(browser).move_by_offset(600, 300).perform()
        # A key pressed first, so that WebKit takes the focus given next as the keyboard's (:focus-visible).
        browser.execute_script("document.activeElement.blur()")
        ActionChains(browser).send_keys(Keys.TAB).perform()
        browser.execute_script("document.querySelector(arguments[0]).focus()", row)
        focused = wait_for(browser, lambda b: b.execute_script("return document.activeElement.matches(arguments[0] + ':focus-visible')", row)
                           and ((b.execute_script(RING_READ, row) or {}).get("tip") or {}).get("shown"), 3)
        check("its tooltip « Compte rendu en cours », on hover and on the row's keyboard focus (D159 3)",
              hovered and focused and (tip or {}).get("text") == "Compte rendu en cours", [hovered, focused, tip])
        # Escape hides it, and it comes back: on the next hover once the focus has left, and once the pointer has left
        # and come back (WCAG 2.2 SC 1.4.13 Dismissible, not lost; ines F1 on #1584).
        shown_ = lambda b: ((b.execute_script(RING_READ, row) or {}).get("tip") or {}).get("shown")
        # Found again at each move: the list may be drawn again meanwhile.
        chip = lambda: browser.find_element(By.CSS_SELECTOR, f"{row} .chip.making")
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        hushed = not shown_(browser)
        browser.execute_script("document.activeElement.blur()")
        ActionChains(browser).move_to_element(chip()).perform()
        after_blur = wait_for(browser, shown_, 3)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        hushed_hover = not shown_(browser)
        ActionChains(browser).move_by_offset(600, 300).perform()
        ActionChains(browser).move_to_element(chip()).perform()
        after_leave = wait_for(browser, shown_, 3)
        check("Escape hides its tooltip; it shows again on the next hover, after the focus left and after the pointer left (SC 1.4.13)",
              hushed and after_blur and hushed_hover and after_leave, [hushed, after_blur, hushed_hover, after_leave])
        ActionChains(browser).move_by_offset(600, 300).perform()
        check("a row with a ring: axe finds no violation", not axe_violations(browser))
        # Shot at rest: the row's focus ring is D162's, not this ring's.
        browser.execute_script("document.activeElement.blur()")
        for theme in ("light", "dark"):
            shot_themed(browser, f"d159-ring-row-{theme}", theme)


def cloud_chip_left(now: dt.datetime) -> None:
    """D159 4. What left before the meeting was said confidential: a 24 px chip, the cloud alone, its sentence its tooltip."""
    print("D159 4. what left: a focusable 24 px cloud chip named by today's sentence, the design system's tooltip on hover and"
          " focus, Escape hiding it, no title, no line under the bar (APG Tooltip, WCAG 2.2 SC 1.4.13)")
    meetings = WORK / "cloud-left"
    name = "2026-10-20_10-00"
    session(meetings / name, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    (meetings / name / "confidential").write_bytes(b"")
    # Its summary sent before it was said confidential, laid over the shell's answer: no service is reached here.
    stub = ("const real = window.__TAURI__.core;"
            " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'opened'"
            " ? real.invoke(asked, ...rest).then((o) => ({ ...o, confidential: { on: true, left: [{ what: 'summary', host: 'api.example.com' }] } }))"
            " : real.invoke(asked, ...rest) }; return refresh();")
    READ = ("const b = document.getElementById('confidential-left'); if (!b) return null; const r = b.getBoundingClientRect();"
            " const t = document.getElementById(b.getAttribute('aria-labelledby') || '-');"
            " const shape = Object.entries(ICONS).find(([n]) => b.querySelector('svg') && icon(n).innerHTML === b.querySelector('svg').innerHTML)?.[0] ?? null;"
            " const lines = [...document.querySelectorAll('#meeting p, #meeting .left')].filter((p) => p.getClientRects().length && /api\\.example\\.com/.test(p.innerText));"
            " return {w: Math.round(r.width), h: Math.round(r.height), words: b.innerText.trim(), shape, title: b.getAttribute('title'), tabbable: b.tabIndex >= 0,"
            "  name: t ? t.textContent : b.getAttribute('aria-label'), tip: t ? getComputedStyle(t).visibility === 'visible' : null, role: t?.getAttribute('role'),"
            "  focused: document.activeElement === b, lines: lines.length}")
    with Window(meetings, "fr_FR.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "confidential-switch"), 10)
        # Nothing left yet: no chip drawn, not even an empty cloud (ines, mL1 on #1584).
        empty = browser.execute_script("const b = document.getElementById('confidential-left'); return b ? b.getClientRects().length : 0")
        check("nothing left: no cloud chip drawn (D159 4)", empty == 0, empty)
        browser.execute_script(stub)
        drawn = wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("name"), 10)
        got = browser.execute_script(READ) or {}
        said = "Déjà envoyé auparavant\xa0: le compte rendu à «\xa0api.example.com\xa0»."
        check("what left a 24 px chip, the cloud glyph alone, focusable, no native title (D159 4)",
              drawn and got.get("w") == 24 and got.get("h") == 24 and got.get("shape") == "cloud" and got.get("words") == ""
              and got.get("tabbable") and not got.get("title"), got)
        check("its accessible name today's sentence, in a tooltip (role=tooltip); no line of it under the bar",
              got.get("name") == said and got.get("role") == "tooltip" and got.get("lines") == 0, got)
        ActionChains(browser).move_to_element(browser.find_element(By.ID, "confidential-left")).perform()
        hovered = wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("tip"), 3)
        ActionChains(browser).move_by_offset(0, 30).perform()
        browser.execute_script("document.activeElement.blur()")
        ActionChains(browser).send_keys(Keys.TAB).perform()
        browser.execute_script("document.getElementById('confidential-left').focus()")
        tabbed = wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("tip"), 3)
        ActionChains(browser).send_keys(Keys.ESCAPE).perform()
        escaped = browser.execute_script(READ) or {}
        check("its tooltip shown on hover and on keyboard focus; Escape hides it, the focus kept (WCAG 2.2 SC 1.4.13)",
              hovered and tabbed and escaped.get("tip") is False and escaped.get("focused"), [hovered, tabbed, escaped])
        check("the page with the chip: axe finds no violation (D159 4)", not axe_violations(browser))
        for theme in ("light", "dark"):
            shot_themed(browser, f"d159-cloud-chip-{theme}", theme)
        # At 420 px its sentence stays whole inside the window, wrapped, never cut at its left edge (WCAG 2.2 SC 1.4.10,
        # 1.4.13; ines on #1584).
        padlock_not_alone(browser, "fr, on, the cloud chip shown, 1100 px")
        narrow_inside(browser, "fr", said)
        padlock_not_alone(browser, "fr, on, the cloud chip shown, 420 px")
        for theme in ("light", "dark"):
            shot_themed(browser, f"d172-header-420-{theme}", theme)
    # In English too: its 24ch were tuned on the French sentence's place (ines on #1584).
    with Window(meetings, "en_US.UTF-8", "reminder = false\n") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{name}'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "confidential-switch"), 10)
        browser.execute_script(stub)
        wait_for(browser, lambda b: (b.execute_script(READ) or {}).get("name"), 10)
        padlock_not_alone(browser, "en, on, the cloud chip shown, 1100 px")
        narrow_inside(browser, "en", "Already sent earlier: the summary to \u201capi.example.com\u201d.")
        padlock_not_alone(browser, "en, on, the cloud chip shown, 420 px")


def narrow_inside(browser, short: str, said: str) -> None:
    """D159 4 at 420 px: the cloud chip's tooltip whole inside the window, its sentence its name, read from its start."""
    browser.set_window_size(420, 800)
    ActionChains(browser).move_to_element(browser.find_element(By.ID, "confidential-switch")).perform()
    ActionChains(browser).move_to_element(browser.find_element(By.ID, "confidential-left")).perform()
    INSIDE = ("const t = document.getElementById('confidential-left-tip'); const r = t.getBoundingClientRect();"
              " return {shown: getComputedStyle(t).visibility === 'visible', left: Math.floor(r.left), right: Math.ceil(r.right),"
              " width: document.documentElement.clientWidth, align: getComputedStyle(t.querySelector('.tip-says') || t).textAlign,"
              " name: document.getElementById('confidential-left').getAttribute('aria-labelledby') === t.id && t.textContent}")
    narrow = wait_for(browser, lambda b: (b.execute_script(INSIDE) or {}).get("shown"), 3)
    inside = browser.execute_script(INSIDE) or {}
    check(f"{short}: at 420 px its tooltip whole inside the window, its sentence still its name, aligned at its start"
          " (WCAG 2.2 SC 1.4.10, 1.4.13; ines on #1584)",
          narrow and inside.get("left", -1) >= 0 and inside.get("right", 1e9) <= inside.get("width", 0) and inside.get("name") == said
          and inside.get("align") in ("start", "left"), inside)
