"""The window's e2e: listening (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import math
import os
import shutil
import struct
import time
import wave
from pathlib import Path
from selenium.common.exceptions import TimeoutException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.wait import WebDriverWait
from e2e.look import played_to, shot
from e2e.page import press, show_tab
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


# The run's own output, made by e2e.sh: the window's sound goes there, never to the speakers.
QUIET = os.environ.get("PULSE_SINK", "")


# What WirePlumber remembers of an application's sound, by its name: the user's own Kitokey
# shares it, so a run that changes a volume there changes theirs.
REMEMBERED = Path(os.environ.get("XDG_STATE_HOME") or Path.home() / ".local" / "state") / "wireplumber" / "stream-properties"


def remembered() -> str | None:
    """The volume the system keeps for Kitokey's sound, as its line says it."""
    if not REMEMBERED.exists():
        return None
    return next((line for line in REMEMBERED.read_text().splitlines() if line.startswith("Output/Audio:application.name:kitokey=")), None)


def same_volume(one: str | None, other: str | None) -> bool:
    """The same volume remembered: the level, the mute and each channel's level the user hears — never
    the layout of the last stream that played: a mono meeting at the same level writes one channel,
    `MONO`, where a stereo one wrote two (#1411). Every channel at one level, that level is compared;
    else each channel's, by its name — a balance swapped is heard (#1467). The system writes the
    line's keys in no fixed order."""
    def heard(line: str | None):
        said = line and json.loads(line.split("=", 1)[1])
        if not said:
            return said
        levels = said.get("channelVolumes", [])
        channels = levels[0] if len(set(levels)) == 1 else list(zip(said.get("channelMap", []), levels))
        return (said.get("volume"), said.get("mute"), channels)
    return heard(one) == heard(other)


def meeting_listened_to(now) -> None:
    """A meeting listened to, its words following."""
    kept = remembered()
    listening = WORK / "listening"
    played = listening / "2026-10-19_10-00"
    session(played, now - dt.timedelta(hours=1), 0.1, {})
    record = json.loads((played / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}, "remote": {"device": "Speaker"}}
    (played / "session.json").write_text(json.dumps(record))
    for name, hertz in (("local", 440), ("remote", 880)):
        with wave.open(str(played / f"{name}.wav"), "wb") as made:
            made.setnchannels(2)
            made.setsampwidth(3)
            made.setframerate(48000)
            frames = bytearray()
            for n in range(48000 * 6):
                sample = int(0.2 * 8388607 * math.sin(2 * math.pi * hertz * n / 48000))
                frames += struct.pack("<i", sample)[:3] * 2
            made.writeframes(bytes(frames))
    # The remote track's frame 0 is a second and a half into the session: it ends after the local one.
    (played / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n{"track":"remote","sample":0,"at":1.5}\n')
    heard = [(0.4, "local", "Bonjour à tous."), (2.5, "remote", "Bonjour, je vous entends."), (4.2, "local", "Commençons.")]
    (played / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":"fr","context":null}\n'
        + "".join(json.dumps({"type": "segment", "speaker": "me" if track == "local" else "others", "track": track, "voice": None,
                              "start": start, "end": start + 1.5, "text": text}, ensure_ascii=False) + "\n" for start, track, text in heard)
        + '{"type":"complete","duration":6.0}\n'
    )
    freed = listening / "2026-10-19_09-00"
    session(freed, now - dt.timedelta(hours=2), 0.1, {})
    shutil.copy(played / "transcript.jsonl", freed / "transcript.jsonl")
    # Audio there, and no track this version plays: not said freed.
    unplayable = listening / "2026-10-19_08-00"
    session(unplayable, now - dt.timedelta(hours=3), 0.1, {"local.wav": 4000})
    shutil.copy(played / "transcript.jsonl", unplayable / "transcript.jsonl")
    # A meeting of two minutes, one track of silence: more than a player reads ahead of itself.
    long = listening / "2026-10-19_06-00"
    session(long, now - dt.timedelta(hours=5), 2, {})
    record = json.loads((long / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (long / "session.json").write_text(json.dumps(record))
    with wave.open(str(long / "local.wav"), "wb") as made:
        made.setnchannels(1)
        made.setsampwidth(2)
        made.setframerate(48000)
        made.writeframes(bytes(2 * 48000 * 120))
    (long / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    shutil.copy(played / "transcript.jsonl", long / "transcript.jsonl")
    # Tracks a WAV header names, in a form no player reads: listed, and refused by the window.
    unreadable = listening / "2026-10-19_07-00"
    session(unreadable, now - dt.timedelta(hours=4), 0.1, {})
    record = json.loads((unreadable / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (unreadable / "session.json").write_text(json.dumps(record))
    noise = bytes(range(256)) * 16
    fmt = struct.pack("<HHIIHH", 0x9999, 2, 48000, 48000 * 6, 6, 24)
    (unreadable / "local.wav").write_bytes(b"RIFF" + struct.pack("<I", 4 + 24 + 8 + len(noise)) + b"WAVE"
                                           + b"fmt " + struct.pack("<I", len(fmt)) + fmt + b"data" + struct.pack("<I", len(noise)) + noise)
    (unreadable / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    shutil.copy(played / "transcript.jsonl", unreadable / "transcript.jsonl")
    with (window := Window(listening, "fr_FR.UTF-8")) as browser:
        browser.execute_script("location.hash = '#/meeting/2026-10-19_10-00'")
        ready = wait_for(browser, lambda b: b.find_elements(By.ID, "play") and len(b.execute_script("return document.querySelectorAll('audio.track')")) == 1, 10)
        check("a meeting with its audio has a player: its tracks as one sound (ADR-0009)", ready)
        # The session's time is the one sound's, while it plays.
        at = lambda b: b.execute_script("const a = document.querySelector('audio.track'); return a && !a.paused ? a.currentTime : 0")
        playing = lambda b: b.execute_script("const a = document.querySelector('audio.track'); return !!a && !a.paused")
        # As long as the last track ends: the remote one, 1.5 s in, for 6 s.
        lasts = wait_for(browser, lambda b: b.execute_script("return document.querySelector('audio.track')?.duration || 0") > 0, 10)
        length = browser.execute_script("return document.querySelector('audio.track').duration || 0")
        check("the sound lasts to the end of the last track", lasts and abs(length - 7.5) < 0.05, length)
        # The lines below the window's edge, the page at its top: playing moves nothing (the decider, 2026-10-24).
        browser.execute_script("document.querySelector('#meeting .columns').style.marginTop = '2000px'; window.scrollTo(0, 0)")
        press(browser, "play")
        moving = wait_for(browser, lambda b: at(b) > 1.9, 10)
        check("Écouter plays the meeting", moving and playing(browser))
        marked = wait_for(browser, lambda b: b.execute_script("return document.querySelector('.lines li.now')?.dataset.start") == "0.4", 5)
        check("the line being said is marked", marked, browser.execute_script("return document.querySelector('.lines li.now')?.textContent"))
        still = browser.execute_script("return [window.scrollY, document.querySelector('.lines li.now').getBoundingClientRect().top > window.innerHeight]")
        check("the page stays where the user left it: the line marked is not brought into view", still == [0, True], still)
        browser.execute_script("document.querySelector('#meeting .columns').style.marginTop = ''")
        shot(browser, "10-playing")
        lasting = browser.find_element(By.CSS_SELECTOR, "#meeting .length").text
        check("a meeting under a minute says its seconds (#312)", lasting == "6 s", lasting)
        browser.find_element(By.ID, "search").send_keys(" ")
        check("a space typed in a field is the field's", not browser.execute_script("return document.querySelector('audio.track').paused"))
        show_tab(browser, "transcript")
        browser.find_elements(By.CSS_SELECTOR, ".lines li")[2].click()
        jumped = wait_for(browser, lambda b: abs(at(b) - 4.2) < 0.6
                          and b.execute_script("return document.querySelector('.lines li.now')?.dataset.start") == "4.2", 5)
        check("a click on a line plays from it, and marks it", jumped, at(browser))
        # The sound's events from the seek to the pause, with their times, for the space bar's got (#716).
        browser.execute_script("const a = document.querySelector('audio.track'); const t0 = performance.now(); window.__heard = [];"
                               "for (const e of ['seeking', 'seeked', 'waiting', 'playing', 'pause', 'ended']) a.addEventListener(e, () =>"
                               " window.__heard.push([Math.round(performance.now() - t0), e, +a.currentTime.toFixed(2), a.readyState]))")
        width = browser.execute_script("return document.querySelector('.drawing').getBoundingClientRect().width")
        ActionChains(browser).move_to_element_with_offset(browser.find_element(By.CSS_SELECTOR, ".drawing"), int(-width / 2 + width * 0.4), 0).click().perform()
        sought = wait_for(browser, lambda b: abs(at(b) - 2.4) < 0.6, 5)
        check("a click on who spoke moves the playback there", sought, at(browser))
        # Space for a meeting playing, its seek over — not one still under way (#710's verifier):
        # its « seeked » said, the sound not seeking nor paused, then the pause it gives waited for.
        # Never readyState: WebKitGTK may leave it under 3 while it plays on (#716). Never the time
        # moving either: the run's null sink may hold it still after a seek while the sound says
        # « playing », and the space bar must pause that sound too (#1567).
        settled = wait_for(browser, lambda b: b.execute_script(
            "const a = document.querySelector('audio.track');"
            " return !a.seeking && !a.paused && window.__heard.some(([, e]) => e === 'seeked')"), 5)
        browser.execute_script("window.__paused = false; document.querySelector('audio.track')"
                               ".addEventListener('pause', () => (window.__paused = true), {once: true})")
        browser.find_element(By.TAG_NAME, "body").send_keys(Keys.SPACE)
        # A sound that ran to its end is paused too, and says « pause »: that is no space bar (#1568's mutant passed so).
        paused = wait_for(browser, lambda b: b.execute_script(
            "return window.__paused && [...document.querySelectorAll('audio.track')].every(a => a.paused && !a.ended)"
            " && document.getElementById('play').getAttribute('aria-label') === 'Écouter'"), 5)
        got = (settled, browser.find_element(By.ID, "play").get_attribute("aria-label"), browser.execute_script("return window.__heard"))
        check("the space bar pauses", settled and paused, got)
        # Pause clicked with the mouse, held as a hand holds it: playing, the button's words are
        # read ten times a second, and a press on words written again is no click in WebKitGTK.
        browser.find_element(By.TAG_NAME, "body").send_keys(Keys.SPACE)
        wait_for(browser, playing, 5)
        ActionChains(browser).move_to_element(browser.find_element(By.ID, "play")).click_and_hold().pause(0.3).release().perform()
        paused = wait_for(browser, lambda b: not playing(b), 3)
        check("Pause clicked with the mouse, held 0.3 s, pauses", paused and browser.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter",
              browser.find_element(By.ID, "play").get_attribute("aria-label"))
        # By the keyboard alone: the drawing is a slider, a line plays from it on Enter.
        drawing = browser.find_element(By.CSS_SELECTOR, ".drawing")
        slider = lambda b: b.find_element(By.CSS_SELECTOR, ".drawing").get_attribute("aria-valuenow")
        drawing.send_keys(Keys.HOME)
        drawing.send_keys(Keys.ARROW_RIGHT)
        moved = wait_for(browser, lambda b: slider(b) == "5", 5)
        check("the arrows move the playback on the drawing, a slider", moved and drawing.get_attribute("role") == "slider"
              and drawing.get_attribute("tabindex") == "0", slider(browser))
        drawing.send_keys(Keys.ARROW_LEFT)
        back = wait_for(browser, lambda b: slider(b) == "0", 5)
        # To the end of the sound — 7.5 s, past the session's 6 — a tenth before it.
        maximum = lambda b: float(b.find_element(By.CSS_SELECTOR, ".drawing").get_attribute("aria-valuemax"))
        drawing.send_keys(Keys.END)
        ended_at = wait_for(browser, lambda b: abs(float(slider(b)) - 7.4) < 0.05, 5)
        check("back, and to the end of the sound", back and ended_at and maximum(browser) == 7.5, (slider(browser), maximum(browser)))
        drawing.send_keys(Keys.PAGE_DOWN)
        down = wait_for(browser, lambda b: slider(b) == "0", 5)
        drawing.send_keys(Keys.ARROW_UP)
        up = wait_for(browser, lambda b: slider(b) == "5", 5)
        drawing.send_keys(Keys.ARROW_DOWN)
        check("up and down, page up and page down, as a slider's keys", down and up and wait_for(browser, lambda b: slider(b) == "0", 5), slider(browser))
        stops = lambda b: b.execute_script("return [...document.querySelectorAll('.lines li')].map(li => li.querySelector('.at')?.tabIndex)")
        # The line clicked last is the one in Tab's order.
        check("one line in the order of Tab, the one clicked last", stops(browser) == [-1, -1, 0], stops(browser))
        # Each line's time the button that plays it, the line itself none (#1409: no button around buttons).
        first = browser.find_elements(By.CSS_SELECTOR, ".lines li .at")[0]
        first.send_keys(Keys.ARROW_DOWN)
        line = browser.find_elements(By.CSS_SELECTOR, ".lines li .at")[1]
        focused = browser.execute_script("return document.activeElement === arguments[0]", line)
        check("the arrow moves the line in the order of Tab", stops(browser) == [-1, 0, -1], stops(browser))
        line.send_keys(Keys.ENTER)
        entered = wait_for(browser, lambda b: abs(at(b) - 2.5) < 0.6, 5)
        check("down to a line, Enter on its time plays from it", focused and entered and line.tag_name == "button"
              and browser.execute_script("return document.querySelector('.lines li').getAttribute('role')") is None, at(browser))
        # A search that hides that line: the first line shown takes its place in Tab's order.
        browser.find_element(By.ID, "search").send_keys("Commençons")
        sought = wait_for(browser, lambda b: stops(b) == [-1, -1, 0], 5)
        check("a search hiding the line in Tab's order gives the first shown its place", sought, stops(browser))
        browser.find_element(By.ID, "search").send_keys(Keys.CONTROL, "a")
        browser.find_element(By.ID, "search").send_keys(Keys.DELETE)
        # Space held down: the first press alone counts.
        browser.execute_script("document.body.dispatchEvent(new KeyboardEvent('keydown', {key: ' ', repeat: true, bubbles: true}))")
        check("Space held does not toggle again", not browser.execute_script("return document.querySelector('audio.track').paused"))
        # The page drawn again while it plays: the same player goes on.
        drawn_before = browser.find_element(By.CSS_SELECTOR, ".drawing")
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        try:
            WebDriverWait(browser, 5).until(staleness_of(drawn_before))
        except TimeoutException:
            check("the page is drawn again", False)
        count = browser.execute_script("return document.querySelectorAll('audio.track').length")
        check("drawn again, it plays on", count == 1 and playing(browser) and at(browser) > 2.5, (count, at(browser)))
        # From the start, through the end of the shorter track, to the end of the last.
        press(browser, "play")
        wait_for(browser, lambda b: browser.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter", 5)
        browser.find_element(By.CSS_SELECTOR, ".drawing").send_keys(Keys.HOME)
        press(browser, "play")
        past = wait_for(browser, lambda b: at(b) > 6.3, 12)
        check("from the start, past the end of the shorter track, it plays on", past and playing(browser), at(browser))
        ended = wait_for(browser, lambda b: browser.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter", 5)
        check("at the end of the last, the meeting stops", ended and not playing(browser))
        # PROBE, never merged: the end, then play again, many times; the product's player, then a bare sound of the same address.
        import subprocess, sys
        browser.set_script_timeout(60)
        loaded = Path(".probe-load").exists()
        watch = ("window.watched = (a, ev) => { for (const e of ['play','playing','pause','ended','seeking','seeked','waiting','stalled','error','emptied','timeupdate'])"
                 " a.addEventListener(e, () => ev.push([Math.round(performance.now()), e, +a.currentTime.toFixed(3), a.paused, a.ended, a.readyState])); };")
        browser.execute_script(watch + "window.__ev = []; window.watched(document.querySelector('audio.track'), window.__ev);"
            "document.getElementById('play').addEventListener('click', () => window.__ev.push([Math.round(performance.now()), 'CLICK']), true)")
        state = "const a = document.querySelector('audio.track'); return [a.paused, a.ended, a.seeking, a.readyState, a.networkState, a.currentTime, document.getElementById('play').getAttribute('aria-label')]"
        def sink():
            said = subprocess.run(["pactl", "list", "sink-inputs"], capture_output=True, text=True).stdout
            sinks = subprocess.run(["pactl", "list", "short", "sinks"], capture_output=True, text=True).stdout
            return [l.strip() for l in said.splitlines() if any(k in l for k in ("Sink Input", "Corked", "Sink:", "application.name =", "Latency"))] + sinks.splitlines()
        def product(whole):
            if playing(browser):
                press(browser, "play"); wait_for(browser, lambda b: not playing(b), 5)
            time.sleep(0.3)
            browser.find_element(By.CSS_SELECTOR, ".drawing").send_keys(Keys.HOME if whole else Keys.END)
            time.sleep(0.4)
            browser.execute_script("window.__ev.length = 0")
            press(browser, "play")
            wait_for(browser, playing, 5)
            wait_for(browser, lambda b: b.find_element(By.ID, "play").get_attribute("aria-label") == "Écouter", 15)
            press(browser, "play")
            ok = wait_for(browser, lambda b: 0 < at(b) < 1.4, 5)
            if ok: return True
            first, heard = browser.execute_script(state), sink()
            time.sleep(8)
            later = browser.execute_script(state)
            press(browser, "play"); time.sleep(1); paused = browser.execute_script(state)
            press(browser, "play"); time.sleep(2)
            print("    PROBE STUCK product", "whole" if whole else "near", first, "later", later, "pause", paused, "play", browser.execute_script(state), heard, browser.execute_script("return window.__ev.slice(-45)"), flush=True)
            return False
        BARE = """const [whole, done] = arguments; const a = new Audio(document.querySelector('audio.track').src); a.preload = 'metadata'; document.body.append(a);
          const ev = []; window.watched(a, ev); const pause = (ms) => new Promise((r) => setTimeout(r, ms)); const now = () => [a.paused, a.ended, a.seeking, a.readyState, a.networkState, a.currentTime];
          (async () => { for (let i = 0; i < 100 && !a.duration; i++) await pause(50); if (!whole) { a.currentTime = a.duration - 0.1; await pause(400); }
            const end = new Promise((r) => a.addEventListener('ended', r, { once: true })); a.play().catch((e) => ev.push([0, String(e)]));
            const came = await Promise.race([end.then(() => true), pause(15000).then(() => false)]); await pause(60); a.play().catch((e) => ev.push([0, String(e)]));
            let ok = false; for (let i = 0; i < 100 && !ok; i++) { await pause(50); ok = !a.paused && a.currentTime > 0 && a.currentTime < 1.4; }
            const first = now(); if (!ok) await pause(8000); const later = now(); a.pause(); a.remove(); a.src = ''; done([ok, came, first, later, ok ? [] : ev.slice(-45)]); })();"""
        def bare(whole):
            ok, came, first, later, ev = browser.execute_async_script(BARE, whole)
            if not ok: print("    PROBE STUCK bare", "whole" if whole else "near", "ended", came, first, "later", later, sink(), ev, flush=True)
            return ok
        burn = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(2 * (os.cpu_count() or 4))] if loaded else []
        began, got = time.monotonic(), {"product": [], "bare": []}
        try:
            for i in range(10000):
                if time.monotonic() - began > 840: break
                got["product"].append(product(i % 5 == 0))
                if playing(browser): press(browser, "play")
                got["bare"].append(bare(i % 5 == 0))
        finally:
            for one in burn: one.kill()
        for name, all_ in got.items():
            print(f"    PROBE TOTAL {name} loaded={loaded}: {len(all_) - sum(all_)} stuck of {len(all_)}", flush=True)
        return
        press(browser, "play")
        anew = wait_for(browser, lambda b: 0 < at(b) < 1.4, 5)
        check("played again, it starts over", anew, at(browser))
        # Paused at once, the sound not yet loaded: no failure is said.
        browser.execute_script("location.hash = '#/settings'")
        wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 10)
        browser.execute_script("location.hash = '#/meeting/2026-10-19_10-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.find_element(By.ID, "meeting").is_displayed()
                 and b.execute_script("return document.getElementById('meeting').dataset.name") == "2026-10-19_10-00", 10)
        browser.execute_script("document.getElementById('play').click(); document.getElementById('play').click()")
        time.sleep(1)
        check("a play paused at once is no failure", not browser.find_element(By.ID, "not-played").text and not playing(browser))
        # Its audio freed while it plays: it stops, and says so.
        for name in ("local", "remote"):
            (played / f"{name}.wav").rename(listening / f"aside-{name}.wav")
        browser.execute_script("window.dispatchEvent(new Event('focus'))")
        freed = wait_for(browser, lambda b: not b.execute_script("return document.querySelectorAll('audio.track').length")
                         and b.find_elements(By.ID, "no-player"), 10)
        check("its audio freed while it plays, it stops", freed)
        for name in ("local", "remote"):
            (listening / f"aside-{name}.wav").rename(played / f"{name}.wav")
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "list").is_displayed(), 10)
        browser.execute_script("location.hash = '#/meeting/2026-10-19_10-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.find_element(By.ID, "meeting").is_displayed()
                 and b.execute_script("return document.getElementById('meeting').dataset.name") == "2026-10-19_10-00", 10)
        press(browser, "play")
        wait_for(browser, lambda b: at(b) > 0.3, 5)
        heard = played_to(window)
        check("its sound goes to the run's own output, never the speakers", bool(QUIET) and heard == {QUIET}, heard)
        # The list beside it, the meeting still shown, plays on (D61); the list alone, under 840 px, stops it.
        browser.set_window_size(420, 400)
        wait_for(browser, lambda b: b.execute_script("return matchMedia('(max-width: 839px)').matches"), 5)
        browser.execute_script("location.hash = '#/'")
        stopped = wait_for(browser, lambda b: not b.execute_script("return document.querySelectorAll('audio.track').length"), 10)
        check("the list shown alone, nothing plays", stopped)
        browser.set_window_size(1100, 800)
        # Its sound refused by the server — its track gone since the page was drawn, then a part of
        # it asked for that the player had not read: said, never silence.
        browser.execute_script("location.hash = '#/meeting/2026-10-19_06-00'")
        wait_for(browser, lambda b: b.find_elements(By.ID, "play") and b.execute_script("return document.querySelector('audio.track')?.duration || 0") > 0, 10)
        (long / "local.wav").rename(listening / "aside-long.wav")
        browser.find_element(By.CSS_SELECTOR, ".drawing").send_keys(Keys.END)
        press(browser, "play")
        said = wait_for(browser, lambda b: b.find_elements(By.ID, "not-played") and b.find_element(By.ID, "not-played").text, 10)
        check("a sound that cannot be played is said", said and "Lecture impossible ici" in browser.find_element(By.ID, "not-played").text)
        (listening / "aside-long.wav").rename(long / "local.wav")
        # A track in a form no player reads: no sound, and it is said not playable here.
        browser.execute_script("location.hash = '#/meeting/2026-10-19_07-00'")
        unread = wait_for(browser, lambda b: b.find_elements(By.ID, "no-player") and "ne peut pas être lu dans Kitokey" in b.find_element(By.ID, "no-player").text, 10)
        check("a track no player reads is said not playable here", unread)
        # The page before stays drawn until the next one is: its sentence is waited for, read in
        # the page at once — an element found then read may be the page before's, drawn again.
        no_player = "return document.getElementById('no-player')?.innerText || ''"
        browser.execute_script("location.hash = '#/meeting/2026-10-19_09-00'")
        none = wait_for(browser, lambda b: "supprimé pour faire de la place" in b.execute_script(no_player), 10)
        check("a meeting whose audio was freed has no player, and says why",
              none and not browser.find_elements(By.ID, "play")
              and not browser.execute_script("return document.querySelectorAll('audio.track').length"),
              browser.execute_script(no_player))
        browser.execute_script("location.hash = '#/meeting/2026-10-19_08-00'")
        there = wait_for(browser, lambda b: "ne peut pas être lu dans Kitokey" in b.execute_script(no_player), 10)
        check("a meeting whose audio is there but not playable is not said freed",
              there and "supprimé pour faire de la place" not in browser.execute_script(no_player), browser.execute_script(no_player))
    # None remembered before the run, as on a desktop where Kitokey never played: none of the user's to keep.
    check("the volume the system remembers for the user's Kitokey is left as it was", kept is None or same_volume(remembered(), kept), [remembered(), kept])
