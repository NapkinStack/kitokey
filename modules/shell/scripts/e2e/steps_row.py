"""The window's e2e: the row of a meeting's steps at rest, and the gesture beside a step no longer matching (D263)."""
from __future__ import annotations
import datetime as dt
import json
import re
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, contrast, layout_audit, shot_themed
from e2e.meeting_page import VOICES
from e2e.page import press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, asking_less_motion, session, wait_for

FIRST, SECOND = "2026-12-14T10:30:00+01:00", "2026-12-14T15:00:00+01:00"
# The row as it is shown: its sentence, then each step's name and state in words, its glyph and the button beside it — its
# word, its whole name; none, null.
ROW = ("const m = document.getElementById('making'); if (!m?.getClientRects().length) return null;"
       " return {says: document.getElementById('making-step').textContent, tone: m.dataset.tone, busy: m.getAttribute('aria-busy'),"
       "  steps: [...m.querySelectorAll('ol.steps > li.stage')].map((s) => { const a = s.querySelector('button');"
       "   return [s.dataset.state, s.querySelector('.name').textContent, s.querySelector('.state').textContent,"
       "    s.querySelector('.disc > .glyph').dataset.icon, a && [a.textContent, a.getAttribute('aria-label')]]; })}")
# Each word and glyph of the row with the ground behind it, as rendered.
COLOURS = ("const ground = (e) => { for (let x = e; x; x = x.parentElement) { const b = getComputedStyle(x).backgroundColor;"
           "  if (b !== 'rgba(0, 0, 0, 0)' && b !== 'transparent') return b; } return 'rgb(255, 255, 255)'; };"
           " return [...document.querySelectorAll('#making :is(.what, .name, .state, .steps button)')].map((e) => [4.5, e.textContent, getComputedStyle(e).color, ground(e)])"
           "  .concat([...document.querySelectorAll('#making :is(.task > .glyph, .disc > .glyph)')].map((e) => [3, e.dataset.icon, getComputedStyle(e).stroke, ground(e)]))")
# Drawn as the boards draw it: the sentence above the steps, never over them, nothing past the card; each line between
# two steps one side alone.
DRAWN = ("const m = document.getElementById('making'), box = (e) => e.getBoundingClientRect(), range = document.createRange();"
         " range.selectNodeContents(document.getElementById('making-step'));"
         " return {over: range.getBoundingClientRect().bottom > box(m.querySelector('.steps')).top, beside: range.getBoundingClientRect().left >= box(m.querySelector('.task > .glyph')).right,"
         "  out: [...m.querySelectorAll('*')].filter((e) => e.getClientRects().length && box(e).right > box(m).right + 0.5).length,"
         "  sides: [...m.querySelectorAll('.stage + .stage')].map((s) => { const b = getComputedStyle(s, '::before');"
         "   return ['Top', 'Right', 'Bottom', 'Left'].filter((side) => parseFloat(b[`border${side}Width`]) > 0).length; })}")
# The row that has the focus: its name, then its ring as computed, and that ring against the card inside it and the page outside.
FOCUSED = ("const m = document.activeElement, s = getComputedStyle(m), probe = document.createElement('i'); probe.style.color = 'var(--color-accent)';"
           " document.body.append(probe); const accent = getComputedStyle(probe).color; probe.remove();"
           " const ground = (e) => { for (let x = e; x; x = x.parentElement) { const b = getComputedStyle(x).backgroundColor;"
           "  if (b !== 'rgba(0, 0, 0, 0)' && b !== 'transparent') return b; } return 'rgb(255, 255, 255)'; };"
           " const named = (m.getAttribute('aria-labelledby') ?? '').split(' ').map((id) => document.getElementById(id)?.textContent ?? '').join(' ').trim();"
           " return {id: m.id, name: named, ring: [s.outlineStyle, s.outlineWidth, s.outlineOffset, s.outlineColor === accent], colours: [s.outlineColor, ground(m), ground(m.parentElement)]}")
MOVING = ("const m = document.getElementById('making');"
          " return document.getAnimations().filter((a) => a.effect?.target && m.contains(a.effect.target)).length")
VOICES_FILES = ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx")
WORDS = {
    "fr": {"names": ["Transcription", "Voix", "Compte rendu"], "done": ["faite", "faites", "fait"], "stale": "à refaire", "failed": "échec",
           "version": "Le compte rendu a été fait sur une autre version de la transcription.",
           "corrected": "La transcription a été corrigée après le compte rendu.",
           "voices": "Les voix ont été distinguées sur une autre version de la transcription.",
           "unheard": "Les voix n’ont pas pu être distinguées. La transcription n’a pas changé.",
           "again": ["Refaire", "Refaire le compte rendu"], "again_voices": ["Refaire", "Refaire les voix"],
           "retry": ["Réessayer", "Réessayer les voix"], "writing": "Rédaction du compte rendu", "ready": "Tout est à jour."},
    "en": {"names": ["Transcript", "Voices", "Summary"], "done": ["done", "done", "done"], "stale": "out of date", "failed": "failed",
           "version": "The summary was made from another version of the transcript.",
           "corrected": "The transcript was edited after the summary was written.",
           "voices": "The voices were told apart on another version of the transcript.",
           "unheard": "The voices couldn’t be told apart. The transcript is unchanged.",
           "again": ["Redo", "Redo the summary"], "again_voices": ["Redo", "Redo the voices"],
           "retry": ["Try again", "Try again: the voices"], "writing": "Writing summary", "ready": "Everything is up to date."},
}


def transcript(made: str, edited: str | None = None) -> str:
    line = {"type": "segment", "speaker": "others", "track": "remote", "voice": None, "start": 1.5, "end": 2.5, "text": "Oui."}
    lines = [{"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-small", "language": "fr", "context": None},
             {"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 0.0, "end": 1.0, "text": "On commence ?"},
             line | ({"edited": edited} if edited else {}), {"type": "complete", "duration": 3.0, "made": made}]
    return "".join(json.dumps(one, ensure_ascii=False) + "\n" for one in lines)


def meeting(folder: Path, now: dt.datetime, minutes: str, told_on: str, edited: str | None = None, hint: int = 2) -> Path:
    """A call whose transcript shown was made second, an earlier one kept; its summary made at `minutes`, its voices told on `told_on`."""
    session(folder, now - dt.timedelta(hours=1), 1, {"local.wav": 1000, "remote.wav": 1000})
    (folder / "transcript.jsonl").write_text(transcript(SECOND, edited))
    (folder / "transcript-previous.jsonl").write_text(transcript(FIRST))
    (folder / "minutes.md").write_text(f"---\ncontract: minutes/v4\nmade: {minutes}\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
                                       "## Points saillants\n\nLe budget.\n\n## Actions\n\nAucune.\n\n## Points clés\n\nAucun.\n")
    (folder / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": hint, "aligned_on": told_on, "engine": "sherpa-onnx", "model": "m",
                                                    "made": told_on, "told": [{"track": "remote", "start": 1.5, "voice": "1"}]}) + "\n")
    return folder


def away(browser) -> None:
    """The pointer off the row, on the meeting's title."""
    ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()


def again(browser, step: str) -> bool:
    """The gesture beside a step pressed; False when the row offers none, for the check after it to say so."""
    offered = bool(browser.find_elements(By.ID, f"step-again-{step}"))
    if offered:
        press(browser, f"step-again-{step}")
    return offered


def steps_no_longer_matching(now: dt.datetime) -> None:
    """EL. D263, D247's boards 13 to 15: at rest, a meeting whose summary was made on another version of its transcript or
    before its last correction, or whose voices were told on another transcript, shows the row of its steps: that step to
    make again, a sentence that says why, the gesture beside it. Nothing is made again without it. Made, the row says that
    everything is up to date, then goes, never while it is pointed or focused; a meeting up to date never shows it. Each
    state a word and a glyph beside its colour; measured, axe; less motion, nothing moves."""
    print("EL. a step that no longer matches its transcript: the row says which, why, and makes it again on a press (D263)")
    model = WORK / "steps-row-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
    rgb = lambda colour: [float(x) for x in re.findall(r"[\d.]+", colour)[:3]]
    row = lambda b: b.execute_script(ROW)
    gate, waits_for_voices = WORK / "gate-minutes", WORK / "gate-voices"
    for language, short, theme in (("fr_FR.UTF-8", "fr", "light"), ("en_US.UTF-8", "en", "dark")):
        said = WORDS[short]
        names, done, stale = said["names"], said["done"], said["stale"]
        fine = [["done", names[at], done[at], "check", None] for at in range(3)]
        late = lambda at, again: [*fine[:at], ["stale", names[at], stale, "rotate-ccw", again], *fine[at + 1:]]
        meetings = WORK / f"steps-row-{short}"
        other = meeting(meetings / "2026-12-14_10-00", now, "2026-12-14T11:00:00+01:00", SECOND)
        corrected = meeting(meetings / "2026-12-14_11-00", now, "2026-12-14T15:05:00+01:00", SECOND, edited="2026-12-14T16:00:00+01:00")
        voices = meeting(meetings / "2026-12-14_12-00", now, "2026-12-14T15:05:00+01:00", FIRST)
        fresh = meeting(meetings / "2026-12-14_13-00", now, "2026-12-14T15:05:00+01:00", SECOND)
        # The voices' files not on this computer: Kitokey does not tell them again by itself as it starts (D200, #1795).
        data = WORK / f"data-steps-row-{short}"
        models = data / "kitokey" / "models"
        models.mkdir(parents=True)
        window = Window(meetings, language, settings)
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(VOICES), HTTPS_PROXY="http://127.0.0.1:9", NO_PROXY="127.0.0.1,localhost")
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        with window as browser:
            def page(folder):
                browser.execute_script("location.hash = '#/meeting/' + arguments[0]", folder.name)
                wait_for(browser, lambda b: b.execute_script("const s = document.getElementById('minutes-state'); return !!s && s.dataset.name === arguments[0]", folder.name), 10)
            try:
                page(fresh)
                time.sleep(2)
                check(f"{short}, {theme}: every step made and matching: the row is not shown (D263)", row(browser) is None, row(browser))
                for folder, what, expected, why in ((corrected, "corrected", late(2, said["again"]), said["corrected"]),
                                                    (voices, "voices", late(1, said["again_voices"]), said["voices"]),
                                                    (other, "version", late(2, said["again"]), said["version"])):
                    page(folder)
                    wait_for(browser, row, 5)
                    got = row(browser)
                    check(f"{short}, {theme}, {what}: nothing runs, the row shows every step, the one that no longer matches « {stale} », why, and what"
                          " makes it again beside it (D263)",
                          got == {"says": why, "tone": "stale", "busy": "false", "steps": expected}, got)
                    measured = [(what_, need, round(contrast(rgb(colour), rgb(behind)), 2)) for need, what_, colour, behind in browser.execute_script(COLOURS)]
                    check(f"{short}, {theme}, {what}: each word at 4.5:1, each glyph at 3:1 at least on its ground (WCAG 2.2 SC 1.4.3, 1.4.11)",
                          len(measured) >= 11 and all(ratio >= need for _, need, ratio in measured), measured)
                    violations = axe_violations(browser)
                    check(f"{short}, {theme}, {what}: axe finds no violation of WCAG 2.2 A and AA", violations == [], violations)
                    shot_themed(browser, f"d263-{what}-{short}-{theme}", theme)
                    size = browser.get_window_size()
                    for width in (1440, 420):
                        browser.set_window_size(width, 800)
                        time.sleep(0.5)
                        drawn = browser.execute_script(DRAWN)
                        check(f"{short}, {theme}, {what}, {width} px: the sentence beside its glyph and above the steps, nothing past the card, one line between two steps (D263)",
                              drawn == {"over": False, "beside": True, "out": 0, "sides": [1, 1]}, drawn)
                        layout_audit(browser, f"d263-{what}-{width}-{short}-{theme}")
                        shot_themed(browser, f"d263-{what}-{width}-{short}-{theme}", theme)
                    browser.set_window_size(size["width"], size["height"])
                # Its voices' files are not here: pressed, the focus goes to what fetches them, nothing asked nor made.
                page(voices)
                wait_for(browser, lambda b: b.find_elements(By.ID, "voices-fetch"), 5)
                before = (voices / "voices.json").read_text()
                again(browser, "voices")
                time.sleep(1)
                got = [browser.execute_script("return document.activeElement.id"), (voices / "voices.json").read_text() == before]
                check(f"{short}: the voices' model not here: « {said['again_voices'][0]} » leads to what downloads it, nothing fetched nor made on that press (#1795)",
                      got == ["voices-fetch", True], got)
                # The files come, nothing pressed: the voices told on another transcript stay as they are. Pressed, they are
                # told again; the row, which says so and has no « Annuler », keeps the focus, never the control before it.
                for name in VOICES_FILES:
                    (models / name).write_bytes(b"\0" * 16)
                wait_for(browser, lambda b: (row(b) or {}).get("tone") == "stale" and not b.find_elements(By.ID, "voices-fetch"), 10)
                waits_for_voices.touch()
                # By the keyboard, whose focus is ringed.
                browser.execute_script("document.getElementById('step-again-voices')?.focus()")
                ActionChains(browser).send_keys(Keys.ENTER).perform()
                runs = wait_for(browser, lambda b: (row(b) or {}).get("busy") == "true", 10)
                time.sleep(2)
                got = [browser.execute_script("return document.activeElement.id"), [s[0] for s in (row(browser) or {"steps": []})["steps"]]]
                check(f"{short}: the voices told again on the press: the row that says them running has the focus (WCAG 2.2 SC 2.4.3, D101, D263)",
                      runs and got == ["making", ["done", "running", "done"]], [runs, got])
                held = browser.execute_script(FOCUSED)
                ratios = [round(contrast(rgb(held["colours"][0]), rgb(ground)), 2) for ground in held["colours"][1:]]
                check(f"{short}, {theme}: that row has the design system's ring, 3:1 at least on the card and on the page (D162, WCAG 2.2 SC 1.4.11, 2.4.7)",
                      held["id"] == "making" and held["ring"] == ["solid", "2px", "-2px", True] and min(ratios) >= 3, [held, ratios])
                check(f"{short}: that row is named by the step it says (WCAG 2.2 SC 4.1.2)",
                      held["name"] != "" and held["name"] == (row(browser) or {}).get("says"), [held["name"], row(browser)])
                violations = axe_violations(browser)
                check(f"{short}, {theme}: the voices running, the row focused, axe finds no violation of WCAG 2.2 A and AA", violations == [], violations)
                shot_themed(browser, f"d263-voices-running-{short}-{theme}", theme)
                waits_for_voices.unlink()
                told = wait_for(browser, lambda b: json.loads((voices / "voices.json").read_text())["aligned_on"] == SECOND and (row(b) or {}).get("says") == said["ready"], 10)
                time.sleep(1)
                got = browser.execute_script("return document.activeElement.id")
                check(f"{short}: told on the transcript shown, everything up to date, the focus still on the row (D263)", told and got == "making", [told, got, row(browser)])
                browser.execute_script("document.activeElement.blur()")
                # The summary made again: only on the press.
                page(other)
                written = (other / "minutes.md").read_text()
                wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-minutes"), 5)
                time.sleep(2)
                check(f"{short}: nothing is made again without a press (D263)", (other / "minutes.md").read_text() == written)
                gate.touch()
                browser.execute_script("document.getElementById('step-again-minutes')?.focus()")
                again(browser, "minutes")
                runs = wait_for(browser, lambda b: (row(b) or {}).get("says") == said["writing"], 10)
                got = row(browser)
                check(f"{short}: pressed, its summary is made: running, the others done, nothing left to press but « Annuler », which has the focus (D101, D263)",
                      runs and [s[0] for s in got["steps"]] == ["done", "done", "running"] and all(s[4] is None for s in got["steps"])
                      and got["busy"] == "true" and browser.execute_script("return document.activeElement.id") == "making-cancel",
                      [got, browser.execute_script("return document.activeElement.id")])
                gate.unlink()
                ended = wait_for(browser, lambda b: (row(b) or {}).get("says") == said["ready"], 10)
                got = row(browser)
                check(f"{short}: made, every step done, said once: « {said['ready']} » (D263)",
                      ended and got == {"says": said["ready"], "tone": "ready", "busy": "false", "steps": fine}, got)
                shot_themed(browser, f"d263-ready-{short}-{theme}", theme)
                # Pointed — the pointer still where « Refaire » was —, it stays past its four seconds;
                # focused alone, it stays too; left by both, it goes.
                browser.execute_script("document.activeElement?.blur()")
                time.sleep(5.5)
                pointed = [browser.execute_script("return document.getElementById('making').matches(':hover')"), row(browser) is not None]
                browser.execute_script("const m = document.getElementById('making'); m.tabIndex = -1; m.focus()")
                away(browser)
                time.sleep(3)
                focused = [browser.execute_script("return document.getElementById('making').matches(':hover')"), row(browser) is not None]
                browser.execute_script("document.activeElement.blur()")
                gone = wait_for(browser, lambda b: row(b) is None, 4)
                check(f"{short}: the row up to date stays while it is pointed, then while it is focused, then goes (D263, WCAG 2.2 SC 2.2.1)",
                      [pointed, focused, gone] == [[True, True], [False, True], True], [pointed, focused, gone])
                page(fresh)
                page(other)
                time.sleep(2)
                check(f"{short}: opened again, up to date: the row is not shown (D263)", row(browser) is None, row(browser))
                # Its voices told on this computer and failing: said, tried again on the press.
                (WORK / "fail-voices").touch()
                browser.execute_script("window.__TAURI__.core.invoke('voices_given', {name: arguments[0], hint: 3})", other.name)
                failed = wait_for(browser, lambda b: (row(b) or {}).get("tone") == "failed", 10)
                got = row(browser)
                check(f"{short}, {theme}: the voices not told: said once by the row, « {said['retry'][0]} » beside them (D263)",
                      failed and got["says"] == said["unheard"] and got["steps"][1] == ["failed", names[1], said["failed"], "triangle-alert", said["retry"]], got)
                violations = axe_violations(browser)
                check(f"{short}, {theme}: a step failed, axe finds no violation of WCAG 2.2 A and AA", violations == [], violations)
                shot_themed(browser, f"d263-failed-{short}-{theme}", theme)
                (WORK / "fail-voices").unlink()
                again(browser, "voices")
                told = wait_for(browser, lambda b: "told" in json.loads((other / "voices.json").read_text()) and (row(b) or {}).get("says") == said["ready"], 10)
                check(f"{short}: tried again, the voices are told, everything up to date (D263)", told, row(browser))
            finally:
                gate.unlink(missing_ok=True)
                waits_for_voices.unlink(missing_ok=True)
                (WORK / "fail-voices").unlink(missing_ok=True)
    # The voices' files on this computer as Kitokey starts: those never told are told by themselves (D200), those told on
    # another transcript wait for the press (D263).
    meetings = WORK / "steps-row-started"
    stale = meeting(meetings / "2026-12-14_12-00", now, "2026-12-14T15:05:00+01:00", FIRST)
    never = meeting(meetings / "2026-12-14_10-00", now, "2026-12-14T15:05:00+01:00", FIRST)
    (never / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 2}) + "\n")
    before = (stale / "voices.json").read_text()
    data = WORK / "data-steps-row-started"
    (data / "kitokey" / "models").mkdir(parents=True)
    for name in VOICES_FILES:
        (data / "kitokey" / "models" / name).write_bytes(b"\0" * 16)
    window = Window(meetings, "fr_FR.UTF-8", settings)
    window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(VOICES), HTTPS_PROXY="http://127.0.0.1:9", NO_PROXY="127.0.0.1,localhost")
    with window as browser:
        # The older meeting's come second: once told, the other's turn has passed.
        told = wait_for(browser, lambda b: "told" in json.loads((never / "voices.json").read_text()), 20)
        time.sleep(2)
        check("at a start, the voices never told are told, those told on another transcript are not told again without a press (D200, D263)",
              told and (stale / "voices.json").read_text() == before, [told, (stale / "voices.json").read_text()])
    # Less motion asked: nothing in the row moves, at rest, while a step runs, nor as it goes (WCAG 2.2 SC 2.3.3).
    meetings = WORK / "steps-row-still"
    still = meeting(meetings / "2026-12-14_10-00", now, "2026-12-14T11:00:00+01:00", SECOND)
    window = asking_less_motion(Window(meetings, "fr_FR.UTF-8", settings))
    with window as browser:
        try:
            gate.touch()
            browser.execute_script("location.hash = '#/meeting/' + arguments[0]", still.name)
            wait_for(browser, lambda b: b.find_elements(By.ID, "step-again-minutes"), 10)
            asked = browser.execute_script("return matchMedia('(prefers-reduced-motion: reduce)').matches")
            rest = browser.execute_script(MOVING)
            again(browser, "minutes")
            runs = wait_for(browser, lambda b: (row(b) or {}).get("busy") == "true", 10)
            running = browser.execute_script(MOVING)
            browser.execute_script("document.activeElement?.blur(); window.moved = 0; window.tick = setInterval(() => { window.moved += document.getElementById('making').getAnimations({subtree: true}).length; }, 20)")
            away(browser)
            gate.unlink()
            # Said for its four seconds, then gone: the row's end is seen, not a passing absence.
            ready = wait_for(browser, lambda b: (row(b) or {}).get("tone") == "ready", 10)
            time.sleep(3)
            stays = (row(browser) or {}).get("tone") == "ready"
            gone = wait_for(browser, lambda b: row(b) is None, 5)
            time.sleep(1)
            moved = browser.execute_script("clearInterval(window.tick); return window.moved")
            check("less motion: nothing in the row moves, at rest, while a step runs, nor as it goes (WCAG 2.2 SC 2.3.3, D263)",
                  asked and runs and ready and gone and [rest, running, moved] == [0, 0, 0], [asked, runs, ready, gone, rest, running, moved])
            check("the meeting shown beside the list, then opened: its row up to date is said for four seconds (D263)", ready and stays, [ready, stays])
        finally:
            gate.unlink(missing_ok=True)
