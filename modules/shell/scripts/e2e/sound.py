"""The window's e2e: sound (moved from e2e_window.py, D234)."""
from __future__ import annotations
import contextlib
import datetime as dt
import json
import os
import subprocess
import time
from pathlib import Path
from selenium.common.exceptions import NoSuchWindowException, WebDriverException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import LESS_MOTION, MOVING, WATCH_MOTION, check_buttons_whole, played_to, shot, shot_themed
from e2e.page import BAR_H, BAR_W, dialog_rounded, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, asking_less_motion, descendants, stop_from_small, tray_click, wait_for


def window_cpu(window: "Window") -> float:
    """The CPU seconds the window has spent so far: its shell and its WebKit processes, read in /proc — never the
    driver nor a stand-in it starts (#1179: a meter's cost, measured)."""
    spent = 0
    for pid in descendants(window.driver_process.pid):
        with contextlib.suppress(OSError, IndexError, ValueError):
            stat = Path(f"/proc/{pid}/stat").read_text()
            name = stat.split("(", 1)[1].rsplit(")", 1)[0]
            if name == "kitokey" or name.startswith(("WebKitWebProces", "WebKitNetworkPr")):
                fields = stat.rsplit(")", 1)[1].split()
                spent += int(fields[11]) + int(fields[12])
    return spent / os.sysconf("SC_CLK_TCK")


def kitokey_streams(window: "Window") -> list[str]:
    """The streams of Kitokey's processes — the window's, under its driver, and what it started —, by class."""
    def under(pid: int) -> bool:
        while pid > 1:
            if pid == window.driver_process.pid:
                return True
            try:
                pid = int(Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[1])
            except (OSError, IndexError, ValueError):
                return False
        return False

    objects = json.loads(subprocess.run(["pw-dump"], capture_output=True, text=True, check=True).stdout)
    clients = {o["id"]: (o.get("info") or {}).get("props") or {} for o in objects if o.get("type") == "PipeWire:Interface:Client"}
    found = []
    for o in objects:
        props = (o.get("info") or {}).get("props") or {}
        if o.get("type") != "PipeWire:Interface:Node" or not str(props.get("media.class", "")).startswith("Stream/"):
            continue
        pid = props.get("application.process.id") or clients.get(props.get("client.id"), {}).get("application.process.id") or 0
        if under(int(pid)):
            found.append(props["media.class"])
    return found


def heard_checked(now: dt.datetime) -> None:
    """AN. Each side's meter in the bar's row and its health (D49, D90): a side silent two minutes
    said in a grey line, a microphone that sends nothing or a side with no device said at once."""
    print("AN. a thin meter per side in the row; a silence said at two minutes, never before, as information; a device's state at once; all inside the bar, ■ still (D49, D90)")
    place = "return document.getElementById('small-stop').getBoundingClientRect().top"
    said = "return [...document.querySelectorAll('.bar-lines .check-says')].map(s => s.getClientRects().length ? s.textContent : '')"
    quiet = "return [...document.querySelectorAll('#small .meter')].map(m => [m.classList.contains('quiet'), getComputedStyle(m.querySelector('.track')).borderTopStyle])"
    meters = ("return [...document.querySelectorAll('#small .bar-row .meter')].map(m => [m.querySelector('svg') !== null,"
              " m.querySelector('.track').getBoundingClientRect().height, m.querySelector('.track').getAttribute('aria-label')])")
    # Two minutes stood in: what the shell says of each silence, 110 seconds later; the shell's own count is tests/recording.rs's.
    later = ("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'recording_now'"
             " ? real.invoke(asked, ...rest).then((now) => ({ ...now, silent_for: now.silent_for.map((s) => s === null ? null : s + 110) })) : real.invoke(asked, ...rest) };"
             " window.restore = () => { window.__TAURI__.core = real; };")
    fits = ("const e = document.scrollingElement;"
            "const outside = [...document.querySelectorAll('#small .bar-row > *, #small .bar-lines > *, #small .meter')].filter(x => { const b = x.getBoundingClientRect();"
            " return b.height > 0 && (b.right > innerWidth + 0.5 || b.bottom > innerHeight + 0.5); }).map(x => x.className);"
            "return {scroll: [e.scrollHeight, e.clientHeight, e.scrollWidth, e.clientWidth], outside, size: [" + BAR_W + ", " + BAR_H + "]}")
    def fit(browser, what: str) -> None:
        holds = lambda got: got["scroll"][0] <= got["scroll"][1] and got["scroll"][2] <= got["scroll"][3] and not got["outside"]
        wait_for(browser, lambda b: holds(b.execute_script(fits)), 3)
        got = browser.execute_script(fits)
        check(f"{what}: nothing overflows or is cut, at {got['size']}", holds(got) and got["size"][0] == 440, got)
    expected = {
        "fr_FR.UTF-8": ("fr", "Votre micro", "Le son de la réunion",
                        "Aucun signal\u00a0: vérifiez que le micro n’est pas coupé sur l’appareil et qu’il est allumé.",
                        "La réunion\u00a0: rien depuis 2\u00a0min. Enregistrement en cours.", "Votre micro n’est pas enregistré pour l’instant."),
        "en_US.UTF-8": ("en", "Your microphone", "Meeting audio",
                        "No signal: check the microphone isn’t muted on the device and that it’s switched on.",
                        "Meeting: silent for 2 min. Still recording.", "Your microphone isn’t being recorded right now."),
    }
    for language, (short, me, others, nothing, silent, waiting) in expected.items():
        for theme in ("light", "dark"):
            taping = WORK / f"checks-{short}-{theme}"
            taping.mkdir()
            (taping / "hush").touch()
            window = Window(taping, language, 'after = "nothing"\nreminder = false\n', small=True)
            if theme == "dark":
                window.env.update(GTK_THEME="Adwaita:dark")
            with window as browser:
                browser.find_element(By.ID, "small-record").click()
                wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
                got = browser.execute_script(meters)
                check("a thin meter per side in the row: its icon, a 14 px trace (#1179), named by its side", got == [[True, 14, me], [True, 14, others]], got)
                check("at silence, nothing said, the bar its row alone", browser.execute_script(said) == ["", ""]
                      and wait_for(browser, lambda b: b.execute_script("return " + BAR_H) == 48, 3), [browser.execute_script(said), browser.execute_script("return " + BAR_H)])
                before = browser.execute_script(place)
                fit(browser, "listening")
                (taping / "hush").unlink()
                rose = wait_for(browser, lambda b: b.execute_script("return parseFloat(document.getElementById('level-others').lastElementChild.style.height)") > 0, 3)
                check("levels risen: the meters move", rose)
                if short == "fr" and theme == "light":
                    # #1179: what the meters cost, read ten times a second — the window's CPU over five seconds of recording.
                    spent = window_cpu(window)
                    time.sleep(5)
                    print(f"    measured: the window while recording, its meters at 10 Hz: {(window_cpu(window) - spent) / 5 * 100:.1f} % of one core")
                # Capture's word after ten seconds: the microphone that sends nothing said at once; the meeting's silence not yet.
                (taping / "nothing-me").touch()
                (taping / "silent-others").touch()
                told = wait_for(browser, lambda b: b.execute_script(said) == [nothing, ""], 3)
                time.sleep(1)
                check("a microphone that sends nothing is said at once, its meter dashed; a silence of ten seconds is not said",
                      told and browser.execute_script(said) == [nothing, ""] and browser.execute_script(quiet)[0] == [True, "dashed"]
                      and not browser.execute_script(quiet)[1][0], [browser.execute_script(said), browser.execute_script(quiet)])
                browser.execute_script(later)
                long = wait_for(browser, lambda b: b.execute_script(said) == [nothing, silent], 3)
                check("silent two minutes: said in words, its meter dashed, its icon crossed — grey, never as an error",
                      long and browser.execute_script(quiet)[1] == [True, "dashed"]
                      and browser.execute_script("const l = [...document.querySelectorAll('.bar-lines .check-says')][1]; return getComputedStyle(l).color === getComputedStyle(document.querySelector('#small .meter')).color && !l.closest('.warn')"),
                      browser.execute_script(said))
                fit(browser, "two sides said")
                check("■ has not moved", browser.execute_script(place) == before, [before, browser.execute_script(place)])
                # Nothing rewritten at each tick: a button or a line rewritten ten times a second loses clicks.
                browser.execute_script("window.written = 0; const seen = new MutationObserver((m) => { window.written += m.length; }); for (const e of document.querySelectorAll('.check-says')) seen.observe(e, {subtree: true, childList: true, characterData: true})")
                time.sleep(1)
                check("what does not change is not written again", browser.execute_script("return window.written") == 0, browser.execute_script("return window.written"))
                shot_themed(browser, f"d90-silent-{short}-{theme}", theme)
                press(browser, "small-more")
                fit(browser, "two sides said, the options open")
                shot_themed(browser, f"d90-silent-options-{short}-{theme}", theme)
                (taping / "heard-me").touch()
                back = wait_for(browser, lambda b: b.execute_script(said)[0] == "" and not b.execute_script(quiet)[0][0], 3)
                check("heard again: its line gone, its meter whole, ■ still", back and browser.execute_script(place) == before, browser.execute_script(said))
                browser.execute_script("window.restore()")
                stop_from_small(browser)
        # The microphone waiting (D66): said truthfully, at once.
        taping = WORK / f"checks-waiting-{short}"
        taping.mkdir()
        (taping / "waiting-me").touch()
        with Window(taping, language, 'after = "nothing"\nreminder = false\n', small=True) as browser:
            browser.find_element(By.ID, "small-record").click()
            shown = wait_for(browser, lambda b: b.find_elements(By.ID, "small-stop") and b.execute_script(said) == [waiting, ""], 10)
            check("no microphone: said truthfully under the row, its meter dashed", shown and browser.execute_script(quiet)[0] == [True, "dashed"], browser.execute_script(said))
            fit(browser, "a side waiting")
            shot(browser, f"d90-waiting-{short}")
            stop_from_small(browser)
    # A user who asked for less motion, in a running window: nothing in the recording moves.
    with asking_less_motion(Window(WORK / "checks-waiting-fr", "fr_FR.UTF-8", 'after = "nothing"\n', small=True)) as browser:
        check("less motion asked: the page's query says so", browser.execute_script(LESS_MOTION))
        browser.execute_script(WATCH_MOTION)
        browser.find_element(By.ID, "small-record").click()
        wait_for(browser, lambda b: b.find_elements(By.CSS_SELECTOR, ".bar-lines .check-says") and b.find_element(By.ID, "small-stop").is_displayed(), 10)
        time.sleep(1)
        check("less motion asked: nothing in the recording moves", browser.execute_script(MOVING) == [], browser.execute_script(MOVING))
        # #1179: no trace scrolls; each meter a level held, in three steps, the same on every bar.
        held = "return ['level-me', 'level-others'].map((id) => [...document.getElementById(id).children].map((i) => i.style.height))"
        seen = [browser.execute_script(held) for _ in range(8) if time.sleep(0.15) is None]
        check("less motion asked: no trace scrolls, each meter a level held in three steps, the same on every bar (#1179)",
              all(len(set(bars)) == 1 and bars[0] in ("0%", "50%", "90%") for meters in seen for bars in meters), seen)
        stop_from_small(browser)


def sound_checked(now: dt.datetime) -> None:
    """AZ. « Vérifier le son » (D88, board 7), from Settings: capture listens only while the panel shows."""
    print("AZ. « Vérifier le son » from Settings: each side's device and meter, the headset's sentence; a test sound played and said heard or not, never during a call; no stream of Kitokey's left within a second of closing; a recording started from it (D88)")
    sessions = WORK / "sessions-check"
    sessions.mkdir(exist_ok=True)
    mic = subprocess.run(["pactl", "load-module", "module-null-sink", "sink_name=kitokey_e2e_check_mic", "media.class=Audio/Source/Virtual"],
                         capture_output=True, text=True).stdout.strip()
    flag = lambda name: WORK / f"listen-{name}"
    panel = ("const d = document.getElementById('check-sound'); if (!d) return null; const t = (id) => document.getElementById(id).textContent;"
             " const w = (id) => document.getElementById(id).lastElementChild.style.height;"
             " return {open: d.open, title: t('check-sound-title'), me: t('check-device-me'), others: t('check-device-others'),"
             " levels: [w('check-level-me'), w('check-level-others')], play: document.getElementById('check-play').disabled,"
             " active: d.contains(document.activeElement), shown: ['check-bluetooth', 'check-call', 'check-heard', 'check-missed', 'check-failed']"
             ".filter((id) => !document.getElementById(id).hidden).map((id) => [id, document.getElementById(id).textContent])}")
    fits = ("const d = document.getElementById('check-sound').getBoundingClientRect(); const e = document.scrollingElement;"
            "const cut = [...document.querySelectorAll('#check-sound button, #check-sound .check-said span')].filter(x => x.getBoundingClientRect().right > d.right + 0.5).map(x => x.textContent);"
            "return {inside: d.left >= -0.5 && d.right <= innerWidth + 0.5 && d.top >= -0.5 && d.bottom <= innerHeight + 0.5, cut, size: [" + BAR_W + ", " + BAR_H + "]}")
    def opened(browser) -> dict | None:
        press(browser, "check-sound-open")
        wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("me"), 5)
        return browser.execute_script(panel)
    def closed_within(window: Window, browser, gesture) -> float | None:
        """The seconds from the gesture to the last of Kitokey's streams gone; none past three."""
        gesture(browser)
        asked = time.monotonic()
        while time.monotonic() - asked < 3:
            if not kitokey_streams(window):
                return time.monotonic() - asked
            time.sleep(0.05)
        return None
    def test_sound(window: Window, browser, heard: bool) -> tuple[set[str], dict]:
        """« Jouer un son de test »: the outputs the page played it to; heard on the meeting's side when the scenario says so."""
        flag("loud").unlink(missing_ok=True)
        press(browser, "check-play")
        played: set[str] = set()
        until = time.monotonic() + 2
        while time.monotonic() < until and not played:
            played = played_to(window)
            time.sleep(0.03)
        if heard and played:
            flag("loud").touch()
        wait_for(browser, lambda b: any(id_ in ("check-heard", "check-missed") for id_, _ in b.execute_script(panel)["shown"]), 5)
        flag("loud").unlink(missing_ok=True)
        return played, browser.execute_script(panel)
    try:
        for name in ("headset", "loud"):
            flag(name).unlink(missing_ok=True)
        flag("headset").touch()
        window = Window(sessions, "fr_FR.UTF-8")
        with window as browser:
            browser.execute_script("location.hash = '#/settings'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "check-sound-open"), 8)
            check("at rest, Settings shown, Kitokey holds no stream", kitokey_streams(window) == [], kitokey_streams(window))
            row = browser.execute_script("const b = document.getElementById('check-sound-open'); return [b.textContent, b.querySelectorAll('svg.glyph').length]")
            check("Settings offer « Vérifier le son », a labelled button with its icon", row == ["Vérifier le son", 1], row)
            got = opened(browser)
            check("the panel opens, named, the microphone and the meeting's sound each named by their device",
                  got and got["open"] and got["title"] == "Vérifier le son" and got["me"] == "Kitokey e2e mic" and got["others"] == "Kitokey e2e output", got)
            check("capture is asked to listen, the microphone of the settings — Auto here", (WORK / "listen-args").read_text() == "listen\n", (WORK / "listen-args").read_text())
            wait_for(browser, lambda b: b.execute_script(panel)["levels"] == ["40%", "5%"], 3)
            check("each meter moves with its side's level", browser.execute_script(panel)["levels"] == ["40%", "5%"], browser.execute_script(panel)["levels"])
            check("the microphone is open while the panel shows: a stream of Kitokey's", "Stream/Input/Audio" in kitokey_streams(window), kitokey_streams(window))
            said = dict(browser.execute_script(panel)["shown"])
            check("a Bluetooth headset's microphone: the panel says it, in one sentence",
                  said.get("check-bluetooth") == "Tant que ce panneau est ouvert, votre casque Bluetooth passe en mode appel (son de moindre qualité). Il revient à la normale à la fermeture.", said)
            check("the focus is inside the panel, a modal one", browser.execute_script(panel)["active"])
            wait_for(browser, lambda b: not b.execute_script(panel)["play"], 5)  # offered once the shell says no call holds a microphone
            dialog_rounded(browser, "check-sound", ["check-sound-close", "check-play", "check-record"], "« Vérifier le son »")
            for width, theme in ((1920, "light"), (1920, "dark"), (1100, "light"), (420, "light"), (420, "dark")):
                browser.set_window_size(width, 760)
                time.sleep(0.3)
                got = browser.execute_script(fits)
                check(f"at {width} CSS px, {theme}: the panel is inside the window, nothing cut", got["inside"] and not got["cut"], got)
                check_buttons_whole(browser, f"at {width} CSS px, {theme}")
                shot_themed(browser, f"check-sound-{width}-{theme}", theme)
            browser.set_window_size(1100, 800)
            played, got = test_sound(window, browser, heard=False)
            check("« Jouer un son de test » plays on the run's output", played == {"kitokey_e2e_quiet"}, played)
            check("not heard on the meeting's side: said, and what to do",
                  dict(got["shown"]).get("check-missed") == "Kitokey n’a pas entendu le son de test. Vérifiez que le son sort bien de cet ordinateur (et pas d’un autre appareil), puis réessayez.", got)
            gone = wait_for(browser, lambda b: "Stream/Output/Audio" not in kitokey_streams(window), 2)
            check("the test sound played, its stream is gone", gone, kitokey_streams(window))
            played, got = test_sound(window, browser, heard=True)
            check("heard on the meeting's side: said", dict(got["shown"]).get("check-heard") == "Kitokey entend bien le son de cet ordinateur." and "check-missed" not in dict(got["shown"]), got)
            shot_themed(browser, "check-sound-heard-light", "light")
            # A call holds a microphone: an application of its own, recording it.
            call = subprocess.Popen(["pw-record", "--target", "kitokey_e2e_check_mic", str(WORK / "call-check.wav")])
            try:
                held = wait_for(browser, lambda b: "check-call" in dict(b.execute_script(panel)["shown"]), 8)
                got = browser.execute_script(panel)
                check("a call holds a microphone: no test sound, the sentence of the board, alone — no headset's",
                      held and got["play"] and dict(got["shown"]).get("check-call") == "Un appel utilise le micro\u00a0: pas de son de test, il serait entendu dans l’appel. Faites parler quelqu’un dans l’appel et regardez la jauge."
                      and "check-bluetooth" not in dict(got["shown"]), got)
                shot_themed(browser, "check-sound-call-light", "light")
                # Disabled, it looks and acts disabled (D170, criterion 2; the audit's V4): its opacity lowered, its border
                # solid as a secondary's — never dashed —, the pointer over it « not-allowed », as every disabled button's.
                looks = browser.execute_script("const s = getComputedStyle(document.getElementById('check-play'));"
                                               " return [s.cursor, s.borderTopStyle, parseFloat(s.opacity)]")
                check("a call holds a microphone: « Jouer un son de test » drawn disabled — lowered, its border solid, the cursor not-allowed (D170, criterion 2)",
                      looks[0] == "not-allowed" and looks[1] == "solid" and looks[2] < 1, looks)
                refused = browser.execute_script("return window.__TAURI__.core.invoke('sound_check_mark')")
                check("the shell refuses a test sound while a call holds a microphone", refused == {"marked": False}, refused)
                # Closed and opened again, « Jouer un son de test » pressed at once, the call still held: nothing plays.
                press(browser, "check-sound-close")
                wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null"), 3)
                # Opened and pressed in one script: the panel is drawn before its first await, so no answer
                # of the shell's can have come — what is read is the button as offered before it (#751).
                offered = browser.execute_script("document.getElementById('check-sound-open').click();"
                                                 " const play = document.getElementById('check-play');"
                                                 " const disabled = play.disabled; play.click(); return disabled")
                check("pressed at once while a call holds a microphone: « Jouer un son de test » not offered before the shell's first answer",
                      offered is True, offered)
                # Read from the press on, not a second after: the half-second sound would be over (#751).
                heard_out, outputs, stamps = set(), [], []
                until = time.monotonic() + 1.5
                while time.monotonic() < until:
                    stamps.append(time.monotonic())
                    heard_out |= played_to(window)
                    outputs += [kind for kind in kitokey_streams(window) if kind == "Stream/Output/Audio"]
                    time.sleep(0.03)
                widest = max((b - a for a, b in zip(stamps, stamps[1:])), default=0.0)
                print(f"  G2 sampling: {len(stamps)} samples in 1.5 s, widest gap {widest * 1000:.0f} ms")
                check("pressed at once while a call holds a microphone: no sound, no stream on the output, from the press on",
                      outputs == [] and not heard_out, [outputs, heard_out, len(stamps), round(widest, 3)])
            finally:
                call.terminate()
                call.wait(timeout=5)
            freed = wait_for(browser, lambda b: not b.execute_script(panel)["play"], 8)
            check("the call gone, the test sound is offered again", freed and "check-call" not in dict(browser.execute_script(panel)["shown"]), browser.execute_script(panel))
            took = closed_within(window, browser, lambda b: press(b, "check-sound-close"))
            check("closed by ×: no stream of Kitokey's left within one second", took is not None and took <= 1.0, took)
            said = {name: (WORK / name).read_text() if (WORK / name).is_file() else None for name in ("listen-how", "listen-told")}
            check("capture was told « stop »", said["listen-told"] == "stop\n", said)
            # The streams go before the panel: it waits for capture's end, then leaves.
            gone_back = "return [document.getElementById('check-sound') === null, document.activeElement.id]"
            wait_for(browser, lambda b: b.execute_script(gone_back) == [True, "check-sound-open"], 3)
            back = browser.execute_script(gone_back)
            check("the panel is gone, the focus back on its button", back == [True, "check-sound-open"], back)
            opened(browser)
            took = closed_within(window, browser, lambda b: ActionChains(b).send_keys(Keys.ESCAPE).perform())
            check("closed by Escape: no stream of Kitokey's left within one second", took is not None and took <= 1.0, took)
            # A close sent before the shell counted the opening — the opening's answer held back 0.6 s —:
            # nothing of it is left once it answers.
            browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                                   " asked === 'sound_check_open' ? new Promise((done) => setTimeout(done, 600)).then(() => real.invoke(asked, ...rest))"
                                   " : real.invoke(asked, ...rest) }; window.restoreInvoke = () => { window.__TAURI__.core = real; };")
            press(browser, "check-sound-open")
            press(browser, "check-sound-close")
            closed_early = time.monotonic()
            time.sleep(0.8)
            none_left = wait_for(None, lambda b: kitokey_streams(window) == [], 1.0)
            check("closed before its opening was counted: no stream of Kitokey's left within a second of the opening's answer",
                  none_left, [kitokey_streams(window), time.monotonic() - closed_early])
            browser.execute_script("window.restoreInvoke()")
            # A closed panel's late answers never act on the one opened after it (#751): its polls held,
            # sent to the shell once it is closed — « nothing open » —, given back with the next panel open.
            opened(browser)
            browser.execute_script("const real = window.__TAURI__.core; window.held = []; window.holding = true;"
                                   " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'sound_check_now' && window.holding"
                                   " ? new Promise((done) => window.held.push({ ask: () => real.invoke(asked, ...rest), done })) : real.invoke(asked, ...rest) };"
                                   " window.restoreInvoke = () => { window.__TAURI__.core = real; };")
            time.sleep(0.3)
            browser.execute_script("window.holding = false")
            took = closed_within(window, browser, lambda b: press(b, "check-sound-close"))
            late = browser.execute_async_script("const done = arguments[arguments.length - 1];"
                                                " Promise.all(window.held.map((h) => h.ask().then((a) => { h.answer = a; return a.open; }))).then(done)")
            check("held, then asked once the first panel closed: the shell says nothing is open", took is not None and late and not any(late), [took, late])
            # Gone from the page too, before the next opens: the same id, never read for the next one's.
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null"), 3)
            opened(browser)
            browser.execute_script("for (const h of window.held) h.done(h.answer); window.held = []; window.restoreInvoke()")
            time.sleep(1.0)
            kept = browser.execute_script("const d = document.getElementById('check-sound'); return d !== null && d.open")
            check("the closed panel's late answers given back: the one opened after it stays open, listening",
                  kept and "Stream/Input/Audio" in kitokey_streams(window), [kept, kitokey_streams(window)])
            press(browser, "check-sound-close")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null"), 3)
            ended = WORK / "listen-ended"
            # A recording started elsewhere — the tray — while the panel shows: capture stops listening
            # within a second, before it records, and the panel goes.
            (WORK / "recorder-args").unlink(missing_ok=True)
            opened(browser)
            ended.unlink(missing_ok=True)
            asked = time.time()
            tray_click("Démarrer")
            started = wait_for(None, lambda b: (WORK / "recorder-args").is_file() and ended.is_file(), 5)
            check("a recording started from the tray while the panel shows: capture stopped listening within a second, before it records",
                  started and float(ended.read_text()) - asked <= 1.0 and float(ended.read_text()) <= (WORK / "recorder-args").stat().st_mtime,
                  [started, ended.is_file() and float(ended.read_text()) - asked])
            check("the panel goes with its listening", wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null"), 3))
            # Stopped past the half-second in which a second press is the same gesture (ask_recording).
            time.sleep(0.7)
            browser.execute_script("window.__TAURI__.core.invoke('record', { start: false })")
            stopped = wait_for(browser, lambda b: not b.execute_script("return window.__TAURI__.core.invoke('recording_now').then(n => n.recording)"), 8)
            check("the recording from the tray stopped", stopped)
            # A panel that stops asking — its page gone, as a crash leaves it —: the shell gives its listening up.
            # Opened once the stopped recording has let go: until then the panel is refused, as it must be.
            for _ in range(8):
                (WORK / "listen-args").unlink(missing_ok=True)
                opened(browser)
                if wait_for(None, lambda b: (WORK / "listen-args").is_file(), 2):
                    break
                press(browser, "check-sound-close")
                time.sleep(1)
            ended.unlink(missing_ok=True)
            browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                                   " asked === 'sound_check_now' ? new Promise(() => {}) : real.invoke(asked, ...rest) }; window.restoreInvoke = () => { window.__TAURI__.core = real; };")
            asked = time.time()
            given_up = wait_for(None, lambda b: ended.is_file(), 5)
            check("a panel that stops asking: its listening given up within 2.5 s", given_up and float(ended.read_text()) - asked <= 2.5,
                  ended.is_file() and float(ended.read_text()) - asked)
            browser.execute_script("window.restoreInvoke()")
            check("asking again, the panel finds nothing open and goes", wait_for(browser, lambda b: b.execute_script("return document.getElementById('check-sound') === null"), 3))
            # A recording started from the panel: the panel goes, capture stops listening before it records.
            (WORK / "recorder-args").unlink(missing_ok=True)
            opened(browser)
            press(browser, "check-record")
            started = wait_for(browser, lambda b: (WORK / "recorder-args").is_file(), 8)
            check("« Enregistrer » from the panel starts the recording, the panel closed",
                  started and (WORK / "recorder-args").read_text().startswith("record ") and browser.execute_script("return document.getElementById('check-sound') === null"))
            check("capture stopped listening before it records", (WORK / "listen-ended").is_file())
            wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('recording_now').then(n => n.recording)"), 5)
            refused = browser.execute_script("return window.__TAURI__.core.invoke('sound_check_open')")
            check("never listening while a recording runs", refused == {"opened": False}, refused)
            browser.execute_script("window.__TAURI__.core.invoke('record', { start: false })")
            wait_for(browser, lambda b: not b.execute_script("return window.__TAURI__.core.invoke('recording_now').then(n => n.recording)"), 8)
        # Its window hidden with the panel open — the full window replaced by the bar, which only hides
        # it (`show_small` → `main.hide()`) —: the page hidden closes the panel (`visibilitychange`), and
        # capture stops listening within a second.
        ended = WORK / "listen-ended"
        asked, gone = None, False
        try:
            with Window(sessions, "fr_FR.UTF-8") as browser:
                browser.execute_script("location.hash = '#/settings'")
                wait_for(browser, lambda b: b.find_elements(By.ID, "check-sound-open"), 8)
                opened(browser)
                ended.unlink(missing_ok=True)
                asked = time.time()
                try:
                    browser.execute_script("window.__TAURI__.core.invoke('small_window')")
                except (NoSuchWindowException, WebDriverException):
                    pass
                gone = wait_for(None, lambda b: ended.is_file(), 3)
        except (NoSuchWindowException, WebDriverException):
            gone = gone or ended.is_file()
        check("its window hidden for the bar with the panel open: capture stops listening within a second",
              asked is not None and gone and float(ended.read_text()) - asked <= 1.0, asked and ended.is_file() and float(ended.read_text()) - asked)
        # Its window destroyed with the panel open — the bar replaced by the full window, which closes
        # it; the full window replaced by the bar is only hidden (#751) —: the shell ends the listening
        # on the window's end, within a second; the page can say nothing then. The driver's window is
        # the one destroyed: what it says of that is not this check's.
        ended = WORK / "listen-ended"
        asked, gone = None, False
        try:
            with Window(sessions, "fr_FR.UTF-8", small=True) as browser:
                wait_for(browser, lambda b: b.find_element(By.ID, "small-hide").is_displayed(), 8)
                browser.execute_script("checkSound(words, null)")
                wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("me"), 5)
                ended.unlink(missing_ok=True)
                asked = time.time()
                try:
                    browser.execute_script("window.__TAURI__.core.invoke('full_window', {page: null})")
                except (NoSuchWindowException, WebDriverException):
                    pass
                gone = wait_for(None, lambda b: ended.is_file(), 3)
        except (NoSuchWindowException, WebDriverException):
            gone = gone or ended.is_file()
        check("its window destroyed with the panel open: capture stops listening within a second",
              asked is not None and gone and float(ended.read_text()) - asked <= 1.0, asked and ended.is_file() and float(ended.read_text()) - asked)
        # The bar hidden with the panel open in it (D90 opens it there): the page hidden closes the panel
        # under WebKitGTK (`visibilitychange`), and capture stops listening within a second.
        with Window(sessions, "fr_FR.UTF-8", small=True) as browser:
            wait_for(browser, lambda b: b.find_element(By.ID, "small-hide").is_displayed(), 8)
            browser.execute_script("checkSound(words, null)")
            wait_for(browser, lambda b: (b.execute_script(panel) or {}).get("me"), 5)
            ended = WORK / "listen-ended"
            ended.unlink(missing_ok=True)
            asked = time.time()
            # The panel is modal: the bar's own « Masquer la barre » is asked as its button asks it.
            browser.execute_script("window.__TAURI__.core.invoke('bar_hide')")
            gone = wait_for(None, lambda b: ended.is_file(), 3)
            check("the bar hidden with the panel open: capture stops listening within a second",
                  gone and float(ended.read_text()) - asked <= 1.0, ended.is_file() and float(ended.read_text()) - asked)
        flag("headset").unlink(missing_ok=True)
        with Window(sessions, "en_US.UTF-8") as browser:
            browser.execute_script("location.hash = '#/settings'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "check-sound-open"), 8)
            got = opened(browser)
            check("in English: the panel's words; no headset, no Bluetooth sentence",
                  got and got["title"] == "Check the sound" and "check-bluetooth" not in dict(got["shown"]), got)
            note = browser.execute_script("return document.querySelector('#check-sound .check-note').textContent")
            check("the microphone's note, in English", note == "The microphone stays on while this panel is open.", note)
            press(browser, "check-sound-close")
    finally:
        subprocess.run(["pactl", "unload-module", mic], capture_output=True)
