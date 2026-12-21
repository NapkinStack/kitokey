"""The window's e2e: meeting_page (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import os
import re
import socket
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, contrast, shot_themed
from e2e.page import press
from e2e.report import check, page_said
from e2e.standins import WORK
from e2e.window import Window, asking_less_motion, session, wait_for


# The voices step played (D232): held while `gate-voices` is there, then its voices made, as the real step marks them.
VOICES = WORK / "kitokey-voices"


VOICES.write_text(
    """#!/bin/sh
while [ -e "$(dirname "$0")/gate-voices" ]; do sleep 0.1; done
# A step that fails (#1770 F1): it ends in error, its voices not made.
if [ -e "$(dirname "$0")/fail-voices" ]; then exit 1; fi
python3 -c "import json, pathlib, sys; f = pathlib.Path(sys.argv[1], 'voices.json'); kept = json.loads(f.read_text());
lines = [json.loads(l) for l in pathlib.Path(sys.argv[1], 'transcript.jsonl').read_text().splitlines()];
made = [l.get('made') for l in lines if l.get('type') == 'complete'];
kept.update(made='2026-12-14T10:31:00+01:00', aligned_on=made[0], told=[]); f.write_text(json.dumps(kept) + chr(10))" "$1"
"""
)


VOICES.chmod(0o755)


# The context of a session's folder as both steps read it — trimmed, none when nothing is left —,
# quoted as JSON, for the two programs played above.
os.environ["CONTEXT"] = (
    "import json, pathlib, sys; f = pathlib.Path(sys.argv[1], 'context.txt'); "
    "t = f.read_text().strip() if f.exists() else ''; print(json.dumps(t or None, ensure_ascii=False))"
)


# minutes/v5 in the format a file of `--format` holds (D130): its structure, its sections, a title each.
os.environ["FIFTH"] = (
    "import json, pathlib, sys; f = json.loads(pathlib.Path(sys.argv[2]).read_text()); "
    "front = ['contract: minutes/v5', 'made: 2026-11-27T10:00:00+01:00', 'provider: \"local\"', 'model: ' + json.dumps(sys.argv[3]),"
    " 'context: null', 'structure: ' + f['structure'], 'sections: ' + json.dumps(f['sections'], ensure_ascii=False)]"
    " + (['actions: ' + f['actions']] if 'actions' in f else []); "
    "body = ''.join(f'## {s[\"id\"]}\\n\\n- x\\n\\n' for s in f['sections']); "
    "pathlib.Path(sys.argv[1], 'minutes.md').write_text('---\\n' + '\\n'.join(front) + '\\n---\\n\\n' + body)"
)


# The host of a provider's address, and a request sent to a stand-in service, for the two above.
os.environ["HOST"] = "import sys, urllib.parse; print(urllib.parse.urlsplit(sys.argv[1]).hostname)"


os.environ["SEND"] = "import sys, urllib.request; urllib.request.urlopen(urllib.request.Request(sys.argv[1], data=b'x', method='POST'), timeout=5)"


def steps_named(now: dt.datetime) -> None:
    """EB. D232, D218's screen 11: while a call's recording is made, its page's progress card names each step — the
    transcript, the voices, the summary —, each with its pictogram and its state in words: done with a check, running,
    next; the task line the step running, its pictogram and its name, « Annuler » for a step that has one; no logo, no
    clock. The voices step runs beside the summary (ADR-0023): each says its own state. The words and pictograms at
    4.5:1 on their ground (WCAG 2.2 SC 1.4.3, 1.4.11); axe; the layout audit. In French light, in English dark."""
    print("EB. the steps after a recording: each named, its pictogram, its state in words, no logo (D232, D218's screen 11)")
    model = WORK / "steps-named-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
    # The voices model on disk, never fetched by a run (D200 fetches what is absent).
    data = WORK / "data-steps-named"
    models = data / "kitokey" / "models"
    models.mkdir(parents=True)
    for name in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
        (models / name).write_bytes(b"\0" * 16)
    probe = ("const m = document.getElementById('making'); if (!m || !m.getClientRects().length) return null;"
             " const t = m.querySelector('.task'), l = m.querySelector('.left'), c = document.getElementById('making-cancel');"
             " const own = (e) => e ? [...e.querySelectorAll('svg')].filter((g) => !g.closest('button')).map((g) => g.getAttribute('data-icon')) : null;"
             " return {step: document.getElementById('making-step')?.textContent ?? null, icons: own(t),"
             "  left: l && l.getClientRects().length ? l.textContent : '', cancel: !!c && !!t && t.contains(c) && c.getClientRects().length > 0,"
             "  steps: [...m.querySelectorAll('ol.steps > li.stage')].map((s) => [s.dataset.step, s.dataset.state,"
             "   s.querySelector('.name')?.textContent ?? null, s.querySelector('.state')?.textContent ?? null, own(s)]),"
             "  role: m.querySelector('ol.steps')?.getAttribute('role') ?? null,"
             "  logo: !!m.querySelector('.wait-mark'), clock: !!m.querySelector('.by'), bars: !!m.querySelector('.bars')}")
    colours = ("const ground = (e) => { for (let x = e; x; x = x.parentElement) { const b = getComputedStyle(x).backgroundColor;"
               "  if (b !== 'rgba(0, 0, 0, 0)' && b !== 'transparent') return b; } return 'rgb(255, 255, 255)'; };"
               " return [...document.querySelectorAll('#making ol.steps > li.stage')].map((s) => [s.dataset.state, ground(s),"
               "  ...[s.querySelector('.name'), s.querySelector('.state'), s.querySelector('svg')].map((e) => e ? getComputedStyle(e).color : null)])")
    # #1770 c2: each step's ground and colour as computed, beside the tokens D218's screen 11 draws them with, resolved
    # in the same theme by an element of the card.
    painted = ("const tok = (v) => { const e = document.createElement('span'); e.style.color = 'var(' + v + ')';"
               " document.getElementById('making').append(e); const c = getComputedStyle(e).color; e.remove(); return c; };"
               " return {steps: [...document.querySelectorAll('#making ol.steps > li.stage')].map((s) => [s.dataset.state,"
               "  getComputedStyle(s).backgroundColor, getComputedStyle(s).color]),"
               " done: [tok('--color-success-ground'), tok('--color-success')], running: [tok('--color-tint'), tok('--color-accent')]}")
    rgb = lambda colour: [float(x) for x in re.findall(r"[\d.]+", colour)[:3]]
    states = lambda b: [s[1] for s in (b.execute_script(probe) or {}).get("steps", [])]
    gates = [WORK / name for name in ("gate-hearing", "gate-minutes", "gate-voices")]
    for language, short, theme, said in (
        ("fr_FR.UTF-8", "fr", "light", {"hearing": "Transcription en cours", "writing": "Rédaction du compte rendu", "telling": "Distinction des voix",
                                        "names": ["Transcription", "Voix", "Compte rendu"], "done": ["faite", "faites", "fait"],
                                        "running": "en cours", "next": "ensuite"}),
        ("en_US.UTF-8", "en", "dark", {"hearing": "Transcribing", "writing": "Writing summary", "telling": "Telling the voices apart",
                                       "names": ["Transcript", "Voices", "Summary"], "done": ["done", "done", "done"],
                                       "running": "in progress", "next": "next"}),
    ):
        meetings = WORK / f"steps-named-{short}"
        meeting = meetings / "2026-12-14_10-30"
        session(meeting, now - dt.timedelta(hours=1), 1, {"local.wav": 1000, "remote.wav": 1000})
        # The number of people given while the recording ended (D202): the voices step follows the transcript.
        (meeting / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 2}) + "\n")
        window = Window(meetings, language, settings)
        # #1770 G2: the voices model fetched through a proxy that answers nothing, its connections held until it is closed.
        held = socket.socket()
        held.bind(("127.0.0.1", 0))
        held.listen(16)
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(VOICES), HTTPS_PROXY=f"http://127.0.0.1:{held.getsockname()[1]}",
                          NO_PROXY="127.0.0.1,localhost")
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        names, done, running, next_ = said["names"], said["done"], said["running"], said["next"]
        with window as browser:
            for gate in gates:
                gate.touch()
            (WORK / "call-hearing").touch()
            try:
                browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
                wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
                first = wait_for(browser, lambda b: (b.execute_script(probe) or {}).get("step") == said["hearing"], 10)
                got = browser.execute_script(probe)
                check(f"{short}, {theme}: while its transcript is made, each step named with its pictogram and its state in words —"
                      f" « {names[0]} {running} », « {names[1]} {next_} », « {names[2]} {next_} » —; the task line the transcript's"
                      " pictogram and name, « Annuler » in it; no logo, no clock, no bar (D232, D218's screen 11)",
                      first and got["steps"] == [["transcript", "running", names[0], running, ["file-text"]],
                                                 ["voices", "next", names[1], next_, ["audio-lines"]],
                                                 ["minutes", "next", names[2], next_, ["notebook-pen"]]]
                      and got["icons"] == ["file-text"] and got["cancel"] and not got["logo"] and not got["clock"] and not got["bars"], got)
                check(f"{short}, {theme}: the steps a list by its role too, which WebKit drops for `list-style: none` under VoiceOver"
                      " (#1770 F2)", got["role"] == "list", got["role"])
                gates[0].unlink()
                both = wait_for(browser, lambda b: states(b) == ["done", "running", "running"], 15)
                got = browser.execute_script(probe)
                check(f"{short}, {theme}: its transcript written, the voices and the summary run side by side: « {names[0]} {done[0]} » with a check,"
                      f" « {names[1]} {running} », « {names[2]} {running} »; the task line the summary's, « Annuler » in it (D232, ADR-0023)",
                      both and got["steps"] == [["transcript", "done", names[0], done[0], ["check"]],
                                                ["voices", "running", names[1], running, ["audio-lines"]],
                                                ["minutes", "running", names[2], running, ["notebook-pen"]]]
                      and got["step"] == said["writing"] and got["icons"] == ["notebook-pen"] and got["cancel"], got)
                seen = [(state, round(min(contrast(rgb(c), rgb(behind)) for c in (name, word, glyph) if c), 2))
                        for state, behind, name, word, glyph in browser.execute_script(colours)]
                check(f"{short}, {theme}: each step's name, state and pictogram at 4.5:1 at least on its ground (WCAG 2.2 SC 1.4.3, 1.4.11)",
                      len(seen) == 3 and all(ratio >= 4.5 for _, ratio in seen), seen)
                print(f"        {short}, {theme}, measured: {seen}")
                tint = browser.execute_script(painted)
                check(f"{short}, {theme}: a step done drawn on the success ground in the success colour, a step running on the tint"
                      " in the accent, as D218's screen 11 draws them (#1770 c2)",
                      tint["done"][0] != tint["running"][0]
                      and [s[1:] for s in tint["steps"] if s[0] == "done"] == [tint["done"]]
                      and [s[1:] for s in tint["steps"] if s[0] == "running"] == [tint["running"]] * 2, tint)
                violations = axe_violations(browser)
                check(f"{short}, {theme}: the steps shown, axe finds no violation of WCAG 2.2 A and AA", violations == [], violations)
                shot_themed(browser, f"d232-steps-{short}-{theme}", theme)
                gates[1].unlink()
                alone = wait_for(browser, lambda b: states(b) == ["done", "running", "done"], 15)
                got = browser.execute_script(probe)
                check(f"{short}, {theme}: its summary written, the voices still told apart: « {names[2]} {done[2]} » with a check; the task line"
                      " the voices' pictogram and name, no « Annuler », the voices step having none (D232)",
                      alone and got["steps"] == [["transcript", "done", names[0], done[0], ["check"]],
                                                 ["voices", "running", names[1], running, ["audio-lines"]],
                                                 ["minutes", "done", names[2], done[2], ["check"]]]
                      and got["step"] == said["telling"] and got["icons"] == ["audio-lines"] and not got["cancel"], got)
                gates[2].unlink()
                gone = wait_for(browser, lambda b: b.execute_script(probe) is None, 15)
                check(f"{short}, {theme}: its voices told apart, the card gone (D232)", gone, browser.execute_script(probe))
                # #1770 w9: the number given once the transcript is written, the voices step starts at once, never said
                # « next » before: the card shows it running, after its transcript done.
                gates[2].touch()
                browser.execute_script("window.__TAURI__.core.invoke('voices_given', {name: arguments[0], hint: 3})", meeting.name)
                given = wait_for(browser, lambda b: states(b) == ["done", "running"], 15)
                got = browser.execute_script(probe)
                check(f"{short}, {theme}: the number given after its transcript is written, the voices step starts at once:"
                      f" « {names[0]} {done[0]} » with a check, « {names[1]} {running} »; the task line the voices', no « Annuler » (#1770 w9)",
                      given and got["steps"] == [["transcript", "done", names[0], done[0], ["check"]],
                                                 ["voices", "running", names[1], running, ["audio-lines"]]]
                      and got["step"] == said["telling"] and got["icons"] == ["audio-lines"] and not got["cancel"], got)
                gates[2].unlink()
                wait_for(browser, lambda b: b.execute_script(probe) is None, 15)
                # #1770 F1: a step that fails while the summary is written is never said « done ». Every state the card
                # shows is read until the step has ended and the summary still runs.
                (meeting / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 2}) + "\n")
                (WORK / "fail-voices").touch()
                gates[0].touch()
                gates[1].touch()
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
                wait_for(browser, lambda b: (b.execute_script(probe) or {}).get("step") == said["hearing"], 10)
                gates[0].unlink()
                seen = []
                def ended(b):
                    got = b.execute_script(probe) or {}
                    seen.append([s[:2] for s in got.get("steps", [])])
                    return got.get("steps") is not None and [s[:2] for s in got["steps"]] == [["transcript", "done"], ["minutes", "running"]]
                left = wait_for(browser, ended, 15)
                voices_seen = sorted({state for steps in seen for step, state in steps if step == "voices"})
                got = browser.execute_script(probe)
                check(f"{short}, {theme}: a voices step that fails while the summary is written is never « {names[1]} {done[1]} » nor"
                      " checked: it leaves the card, the summary still running (#1770 F1)",
                      left and "done" not in voices_seen
                      and not any("check" in (s[4] or []) for s in got["steps"] if s[0] == "voices"), {"voices": voices_seen, "now": got})
                # #1770 G2: the voices model not on disk yet, its fetch held: the step on its way says « next » meanwhile,
                # never « done »; the fetch failed, it leaves the card, the summary still running.
                gates[1].unlink()
                wait_for(browser, lambda b: b.execute_script(probe) is None, 15)
                (WORK / "fail-voices").unlink()
                (meeting / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": 2}) + "\n")
                for name in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
                    (models / name).unlink()
                gates[0].touch()
                gates[1].touch()
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
                wait_for(browser, lambda b: (b.execute_script(probe) or {}).get("step") == said["hearing"], 10)
                gates[0].unlink()
                seen = []
                def coming(b):
                    got = b.execute_script(probe) or {}
                    seen.append([s[:2] for s in got.get("steps", [])])
                    return [s[:2] for s in got.get("steps", [])] == [["transcript", "done"], ["voices", "next"], ["minutes", "running"]]
                fetching = wait_for(browser, coming, 15)
                got = browser.execute_script(probe)
                check(f"{short}, {theme}: the voices model fetched, the step on its way says « {names[1]} {next_} » beside the summary"
                      " running, never done (#1770 G2)", fetching, {"seen": seen[-3:], "now": got})
                # Closed, what it held is refused: the fetch fails.
                held.close()
                left = wait_for(browser, ended, 20)
                voices_seen = sorted({state for steps in seen for step, state in steps if step == "voices"})
                check(f"{short}, {theme}: its fetch failed, the voices step leaves the card, never « {names[1]} {done[1]} », the"
                      " summary still running (#1770 G2)", left and "done" not in voices_seen, {"voices": voices_seen,
                                                                                              "now": browser.execute_script(probe)})
            finally:
                for gate in gates:
                    gate.unlink(missing_ok=True)
                (WORK / "call-hearing").unlink(missing_ok=True)
                (WORK / "fail-voices").unlink(missing_ok=True)
                held.close()
                for name in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
                    (models / name).write_bytes(b"\0" * 16)


# « Annuler » as an icon button (D165): its words, its glyph, its name, its look, a native title; its tooltip, linked to it.
CANCEL_LOOK = ("const c = document.getElementById('making-cancel'); return c && [c.textContent.trim(), !!c.querySelector('svg'),"
               " c.getAttribute('aria-label'), c.classList.contains('icon-button') || c.classList.contains('icon'), c.hasAttribute('title')]")


CANCEL_TIP = ("const c = document.getElementById('making-cancel'); if (!c) return null;"
              " const ids = `${c.getAttribute('aria-describedby') || ''} ${c.getAttribute('aria-labelledby') || ''}`.split(/\\s+/).filter(Boolean);"
              " const t = ids.map((i) => document.getElementById(i)).find((e) => e && e.getAttribute('role') === 'tooltip');"
              " const look = t && getComputedStyle(t);"
              " return {shown: !!t && t.getClientRects().length > 0 && look.visibility === 'visible' && look.opacity !== '0',"
              " text: t ? t.textContent.trim() : null, focused: document.activeElement === c}")


def page_one_bar(now: dt.datetime) -> None:
    """BX. D92, criterion 2 without its estimate (the cycle's order of cut): a meeting's page, while it is made,
    shows one bar across both steps — the transcript, then its summary —, naming the step, never moving back:
    a step done stays full; the step said once by a polite live region; « Annuler » in it; gone once made. The
    cards say no making of their own meanwhile. In French light, in English dark."""
    print("BX. a meeting's page while it is made: one bar across both steps, the step named, never moving back, Annuler in it (D92)")
    model = WORK / "one-bar-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
    bar = ("const m = document.getElementById('making'); if (!m || !m.getClientRects().length) return null;"
           " const s = document.getElementById('making-step'), c = document.getElementById('making-cancel');"
           " return {step: s ? s.textContent : null, live: s ? s.getAttribute('aria-live') : null, clock: !!m.querySelector('.by'),"
           " segments: [...m.querySelectorAll('ol.steps > li.stage')].map(g => g.dataset.state),"
           " cancel: !!c && m.contains(c) && c.getClientRects().length > 0,"
           " cards: [...document.querySelectorAll('.making-state.making')].filter(e => e.getClientRects().length).length}")
    gates = [WORK / "gate-hearing", WORK / "gate-minutes"]
    for language, short, theme, hearing, writing in (
        ("fr_FR.UTF-8", "fr", "light", "Transcription en cours", "Rédaction du compte rendu"),
        ("en_US.UTF-8", "en", "dark", "Transcribing", "Writing summary"),
    ):
        meetings = WORK / f"one-bar-{short}"
        meeting = meetings / "2026-10-18_12-00"
        session(meeting, now - dt.timedelta(hours=1), 1, {"local.wav": 1000})
        window = Window(meetings, language, settings)
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        with window as browser:
            for gate in gates:
                gate.touch()
            try:
                browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
                wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
                first = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == hearing, 10)
                got = browser.execute_script(bar)
                check(f"{short}: while its transcript is made, the page's card shows both steps, the transcript running, the summary next,"
                      " the step named in a polite live region, « Annuler » in it, no card's line of its own, no clock (D92, D232)",
                      first and got["segments"] == ["running", "next"] and got["live"] == "polite" and got["cancel"] and got["cards"] == 0
                      and not got["clock"], got)
                shot_themed(browser, f"d92-page-bar-{short}-{theme}", theme)
                # The design system's progress card (D153, D232): padded, no border; « Annuler » a ghost button; no model id
                # on its line; the header's chip gone while the card shows. Its steps' look and contrast are EB's.
                look = browser.execute_script(
                    "const m = document.getElementById('making'), s = getComputedStyle(m);"
                    " return {width: innerWidth, progress: m.classList.contains('progress'),"
                    "  padding: [s.paddingTop, s.paddingRight, s.paddingBottom, s.paddingLeft],"
                    "  border: [s.borderTopWidth, s.borderRightWidth, s.borderBottomWidth, s.borderLeftWidth],"
                    "  ghost: !!document.querySelector('#making .task #making-cancel'),"
                    "  task: m.querySelector('.task')?.textContent ?? null,"
                    "  head: [...document.querySelectorAll('#meeting .chip.making')].filter((c) => c.getClientRects().length).map((c) => c.textContent)}")
                check(f"{short}, {theme}: the transcript made, the design system's progress card: padded 16 px, no border, « Annuler » in its"
                      " task line (an icon button, D165), no model id, no « Transcription… » chip in the header (D153, D232)",
                      look["width"] == 1100 and look["progress"] and look["padding"] == ["16px"] * 4 and look["border"] == ["0px"] * 4
                      and look["ghost"] and look["task"] is not None and not re.search(r"one-bar|mistral|\.bin", look["task"])
                      and look["head"] == [], look)
                # Between the two steps — its transcript written, its summary not yet in line — the shell says the
                # meeting `between` them. That moment lasts a few milliseconds with no program to hold it open, so
                # the page is given, for two of its readings, the makings as the shell says them then: the bar
                # stays, on the summary's step, the transcript's part full (#938's m2).
                browser.execute_script("const real = window.__TAURI__.core, name = arguments[0];"
                                       " window.__TAURI__.core = { ...real, invoke: (asked, ...rest) => asked === 'makings'"
                                       "   ? real.invoke(asked, ...rest).then((m) => ({ ...m, transcript: null, between: [name] })) : real.invoke(asked, ...rest) };"
                                       " window.restoreCore = () => { window.__TAURI__.core = real; };", meeting.name)
                time.sleep(3.5)
                got = browser.execute_script(bar)
                browser.execute_script("window.restoreCore()")
                check(f"{short}: between the two steps, as the shell says it, the bar stays: the summary's step, the transcript's part full (D92)",
                      got is not None and got["step"] == writing and got["segments"] == ["done", "running"], got)
                wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == hearing, 5)
                # The card a status, busy, not read whole on each change (ines on #1576); no logo (D232).
                card = browser.execute_script("const m = document.getElementById('making');"
                                              " return [m.getAttribute('role'), m.getAttribute('aria-busy'), m.getAttribute('aria-atomic'), !!m.querySelector('.wait-mark')]")
                check(f"{short}: while its transcript is made, the card a status, busy, not read whole on each change; no logo (D165, D232)",
                      card == ["status", "true", "false", False], card)
                cancel_name = {"fr": "Annuler", "en": "Cancel"}[short]
                look = browser.execute_script(CANCEL_LOOK)
                check(f"{short}: « {cancel_name} » an icon button: no words seen, its glyph, its name, no native title (D165)",
                      look == ["", True, cancel_name, True, False], look)
                # From here, every state the bar shows, sampled, and every text its live region takes.
                browser.execute_script("window.barSeen = []; window.barSaid = []; const s = document.getElementById('making-step'); window.stepNode = s;"
                                       " new MutationObserver(() => window.barSaid.push(s.textContent)).observe(s, {childList: true, characterData: true, subtree: true});"
                                       " window.barTick = setInterval(() => { const m = document.getElementById('making');"
                                       "   window.barSeen.push(m && m.getClientRects().length ? [...m.querySelectorAll('ol.steps > li.stage')].map(g => g.dataset.state).join() : 'gone'); }, 50)")
                gates[0].unlink()
                second = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == writing, 15)
                got = browser.execute_script(bar)
                check(f"{short}: then its summary: the same card, the transcript done, the summary running, « Annuler » in it (D92, D232)",
                      second and got["segments"] == ["done", "running"] and got["cancel"] and got["cards"] == 0 and not got["clock"], got)
                # Reached by the keyboard, « Annuler » stays the same node while its step runs: the bar's
                # readings, two of them at least, never take its focus away (#938, ines' mutant I).
                reached = browser.execute_script("const c = document.getElementById('making-cancel'); c.focus(); window.cancelNode = c; return document.activeElement === c")
                time.sleep(2.5)
                held_focus = browser.execute_script("return document.activeElement === window.cancelNode && document.activeElement.isConnected")
                check(f"{short}: « Annuler » reached while its summary is made: the bar's next readings leave its focus there (D92)",
                      reached and held_focus, [reached, held_focus, browser.execute_script("return document.activeElement ? document.activeElement.id || document.activeElement.tagName : ''")])
                # The page drawn again meanwhile — the window coming forward draws it anew —: the step's live
                # region is the same node, and nothing is said again (#938's m5).
                drawn = browser.execute_script("const before = document.querySelector('#meeting .columns'); window.dispatchEvent(new Event('focus'));"
                                               " return new Promise((done) => setTimeout(() => done(document.querySelector('#meeting .columns') !== before), 1500))")
                kept = browser.execute_script("return document.getElementById('making-step') === window.stepNode")
                check(f"{short}: the page drawn again while its summary is made: the same live region, nothing said again (D92)",
                      drawn and kept and browser.execute_script("return window.barSaid") == [writing],
                      [drawn, kept, browser.execute_script("return window.barSaid")])
                # « Annuler », reached before that drawing, is the same button still, and keeps its focus: the
                # page is drawn anew when the transcript is written, under a keyboard user who has just reached it (#1502).
                cancel_kept = browser.execute_script("return [document.getElementById('making-cancel') === window.cancelNode,"
                                                     " document.activeElement === window.cancelNode]")
                check(f"{short}: the page drawn again after « Annuler » is reached: the same button, its focus kept (#1502)",
                      cancel_kept == [True, True], cancel_kept)
                # D165: its tooltip, its name, on hover — kept while the pointer is on it, gone once it leaves — and on
                # the keyboard's focus at once; Escape hides it, the focus kept (WAI-ARIA APG tooltip, WCAG 2.2 SC 1.4.13).
                browser.execute_script("document.activeElement?.blur()")
                ActionChains(browser).move_to_element(browser.find_element(By.ID, "making-cancel")).perform()
                hovered = wait_for(browser, lambda b: (b.execute_script(CANCEL_TIP) or {}).get("shown"), 2)
                tip = browser.execute_script(CANCEL_TIP)
                over = browser.execute_script("const c = document.getElementById('making-cancel');"
                                              " return `${c.getAttribute('aria-describedby') || ''} ${c.getAttribute('aria-labelledby') || ''}`.trim().split(/\\s+/)"
                                              "  .map((i) => document.getElementById(i)).find((e) => e && e.getAttribute('role') === 'tooltip') ?? null")
                kept = False
                if over is not None:
                    # Through the gap between the button and its tooltip, 2 px under the button, then on the tooltip (ines on #1576).
                    height = browser.find_element(By.ID, "making-cancel").size["height"]
                    ActionChains(browser).move_to_element_with_offset(browser.find_element(By.ID, "making-cancel"), 0, height // 2 + 2).perform()
                    time.sleep(0.3)
                    kept = bool((browser.execute_script(CANCEL_TIP) or {}).get("shown"))
                    ActionChains(browser).move_to_element(over).perform()
                    time.sleep(0.5)
                    kept = kept and bool((browser.execute_script(CANCEL_TIP) or {}).get("shown"))
                ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()
                left = wait_for(browser, lambda b: not (b.execute_script(CANCEL_TIP) or {}).get("shown"), 2)
                check(f"{short}: « {cancel_name} » hovered: its tooltip says its name, stays while the pointer is on it or crosses to it, goes once it leaves (D165, WCAG 1.4.13)",
                      hovered and tip["text"] == cancel_name and kept and left, [hovered, tip, kept, left])
                # Shown by hover alone, the focus elsewhere: Escape hides it, and does nothing else — the page stays (ines on #1576).
                ActionChains(browser).move_to_element(browser.find_element(By.ID, "making-cancel")).perform()
                browser.execute_script("document.activeElement?.blur()")
                shown_again = wait_for(browser, lambda b: (b.execute_script(CANCEL_TIP) or {}).get("shown"), 2)
                place = browser.execute_script("return location.hash")
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                hushed = wait_for(browser, lambda b: not (b.execute_script(CANCEL_TIP) or {}).get("shown"), 1)
                time.sleep(0.3)
                stayed = browser.execute_script("return [location.hash, !document.getElementById('meeting').hidden]")
                check(f"{short}: « {cancel_name} » hovered, the focus elsewhere: Escape hides its tooltip, the meeting's page stays (D165, WCAG 1.4.13)",
                      shown_again and hushed and stayed == [place, True], [shown_again, hushed, stayed, place])
                ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting h1")).perform()
                ActionChains(browser).send_keys(Keys.SHIFT).perform()
                browser.execute_script("document.getElementById('making-cancel').focus()")
                keyed = wait_for(browser, lambda b: (b.execute_script(CANCEL_TIP) or {}).get("shown"), 0.3)
                ActionChains(browser).send_keys(Keys.ESCAPE).perform()
                hidden = wait_for(browser, lambda b: not (b.execute_script(CANCEL_TIP) or {}).get("shown"), 1)
                tip = browser.execute_script(CANCEL_TIP)
                check(f"{short}: « {cancel_name} » reached by the keyboard: its tooltip at once; Escape hides it, the focus kept (D165, WCAG 1.4.13)",
                      keyed and hidden and tip["focused"], [keyed, hidden, tip])
                gates[1].unlink()
                gone = wait_for(browser, lambda b: b.execute_script(bar) is None and (meeting / "minutes.md").is_file(), 15)
                time.sleep(0.3)
                seen = browser.execute_script("clearInterval(window.barTick); return window.barSeen")
                # Never back: running, then done, for each part; the bar gone only at the end, once.
                order = {"next": 0, "running": 1, "done": 2}
                shown = [s for s in seen if s != "gone"]
                parts = [[order[p] for p in s.split(",")] for s in shown]
                forward = all(b >= a for x, y in zip(parts, parts[1:]) for a, b in zip(x, y))
                first_gone = seen.index("gone") if "gone" in seen else len(seen)
                ended = bool(shown) and all(s == "gone" for s in seen[first_gone:])
                check(f"{short}: made, the bar is gone; it never moved back, nor went away between the two steps, the step said once each (D92)",
                      gone and forward and ended and browser.execute_script("return window.barSaid") == [writing],
                      [gone, sorted(set(seen)), browser.execute_script("return window.barSaid")])
                busy = browser.execute_script("const m = document.getElementById('making'); return m && [m.getAttribute('role'), m.getAttribute('aria-busy')]")
                check(f"{short}: made, the card a status no longer busy (D165)", busy == ["status", "false"], busy)
                # Its summary made again alone, later, on the same page: one part, the summary's.
                gates[1].touch()
                browser.execute_script("window.__TAURI__.core.invoke('minutes_redo', {name: arguments[0], provider: null, model: null})", meeting.name)
                alone = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == writing, 10)
                got = browser.execute_script(bar)
                gates[1].unlink()
                done = wait_for(browser, lambda b: b.execute_script(bar) is None, 15)
                check(f"{short}: its summary made again alone: one part, running, then gone (D92)", alone and got["segments"] == ["running"] and done, got)
                # Its transcript made again, its summary following (Refaire avec ce contexte): from its start, both
                # parts — never a step that appears on the way (#938, ines' mutant L).
                gates[0].touch()
                browser.execute_script("window.__TAURI__.core.invoke('context_redo', {name: arguments[0]})", meeting.name)
                again = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == hearing, 10)
                got = browser.execute_script(bar)
                gates[0].unlink()
                done = wait_for(browser, lambda b: b.execute_script(bar) is None, 15)
                check(f"{short}: its transcript made again, its summary following: both parts from its start, the summary next, then gone (D92)",
                      again and got["segments"] == ["running", "next"] and done, got)
            finally:
                for gate in gates:
                    gate.unlink(missing_ok=True)
    # Less motion asked: nothing in the card moves (WCAG 2.2 SC 2.3.3, #954).
    for language, short, theme in (("fr_FR.UTF-8", "fr", "light"), ("en_US.UTF-8", "en", "dark")):
        meetings = WORK / f"one-bar-still-{short}"
        meeting = meetings / "2026-10-18_12-00"
        session(meeting, now - dt.timedelta(hours=1), 1, {"local.wav": 1000})
        window = asking_less_motion(Window(meetings, language, settings))
        if theme == "dark":
            window.env.update(GTK_THEME="Adwaita:dark")
        with window as browser:
            gates[0].touch()
            try:
                browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
                wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
                shown = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("segments") == ["running", "next"], 10)
                still = browser.execute_script("return matchMedia('(prefers-reduced-motion: reduce)').matches")
                moving = browser.execute_script("const m = document.getElementById('making');"
                                                " return document.getAnimations().filter((a) => a.effect?.target && m.contains(a.effect.target)).length")
                check(f"{short}, {theme}, less motion: the card shown, nothing in it moving (WCAG 2.2 SC 2.3.3, #954, D232)",
                      shown and still and moving == 0, [shown, still, moving])
                shot_themed(browser, f"d92-page-bar-still-{short}-{theme}", theme)
            finally:
                gates[0].unlink(missing_ok=True)
    # Its summary cancelled from the bar, none made before: the focus on what the summary's card offers in its
    # place, never on the page's body — the bar's « Annuler » is the step's own card's (#938, ines' mutant B).
    meetings = WORK / "one-bar-cancel"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 1, {"local.wav": 1000})
    focus = "return document.activeElement ? document.activeElement.id || document.activeElement.tagName : ''"
    with Window(meetings, "fr_FR.UTF-8", settings) as browser:
        gates[1].touch()
        try:
            browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
            wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
            writing = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == "Rédaction du compte rendu", 15)
            press(browser, "making-cancel")
            given = wait_for(browser, lambda b: b.execute_script(focus) == "make-minutes", 3)
            check("fr: its summary cancelled from the page's bar: the focus on « make it » that the summary's card offers, never on the page's body (D92)",
                  writing and given, [writing, browser.execute_script(focus), browser.execute_script(bar)])
        finally:
            gates[1].unlink(missing_ok=True)
    # No summary following its transcript: one part, the transcript's.
    meetings = WORK / "one-bar-alone"
    meeting = meetings / "2026-10-18_12-00"
    session(meeting, now - dt.timedelta(hours=1), 1, {"local.wav": 1000})
    with Window(meetings, "fr_FR.UTF-8", f'after = "transcript"\nreminder = false\nmodel = "{model}"\n') as browser:
        gates[0].touch()
        try:
            browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
            wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
            heard = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == "Transcription en cours", 10)
            got = browser.execute_script(bar)
            gates[0].unlink()
            done = wait_for(browser, lambda b: b.execute_script(bar) is None and (meeting / "transcript.jsonl").is_file(), 15)
            check("fr: a transcript with no summary following: one part, running, then gone (D92)",
                  heard and got["segments"] == ["running"] and done and not (meeting / "minutes.md").exists(), got)
        finally:
            gates[0].unlink(missing_ok=True)


def page_estimate(now: dt.datetime) -> None:
    """BZ. D92, criterion 2's estimate: the page's bar says « environ N min » left, from the meeting's length
    and the speed last measured on this machine for each step and model — never moving back. None measured,
    one unreadable, or thirty seconds or less: the step alone, no number. A making written is measured,
    kept beside the settings as numbers by step and model, nothing of the meeting."""
    print("BZ. a meeting's page while it is made: « environ N min » left, from the speeds measured here (D92)")
    model = WORK / "estimate-model.bin"
    model.write_bytes(b"\0" * 16)
    settings = (f'after = "minutes"\nreminder = false\nmodel = "{model}"\n'
                'minutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "mistral"\n')
    bar = ("const m = document.getElementById('making'); if (!m || !m.getClientRects().length) return null;"
           " const l = m.querySelector('.left'); return {step: document.getElementById('making-step').textContent,"
           " left: l && l.getClientRects().length ? l.textContent : ''}")
    gates = [WORK / "gate-hearing", WORK / "gate-minutes"]
    # Ten minutes of audio; each step at half a second a second: five minutes each.
    measured = json.dumps({"transcript": {model.name: 0.5}, "minutes": {"mistral": 0.5}})
    swift = json.dumps({"transcript": {model.name: 0.01}, "minutes": {"mistral": 0.01}})
    for case, kept, language, hearing, writing, first, then in (
        ("fr, measured", measured, "fr_FR.UTF-8", "Transcription en cours", "Rédaction du compte rendu", "environ 10\u00a0min restantes", "environ 5\u00a0min restantes"),
        ("en, measured", measured, "en_US.UTF-8", "Transcribing", "Writing summary", "about 10 min left", "about 5 min left"),
        ("fr, none measured", None, "fr_FR.UTF-8", "Transcription en cours", "Rédaction du compte rendu", "", ""),
        ("fr, unreadable", "{ not json", "fr_FR.UTF-8", "Transcription en cours", "Rédaction du compte rendu", "", ""),
        ("fr, thirty seconds or less", swift, "fr_FR.UTF-8", "Transcription en cours", "Rédaction du compte rendu", "", ""),
    ):
        meetings = WORK / f"estimate-{case.replace(', ', '-').replace(' ', '-')}"
        meeting = meetings / "2026-10-18_12-00"
        session(meeting, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
        window = Window(meetings, language, settings)
        speeds = window.file.parent / "speeds.json"
        speeds.unlink(missing_ok=True)
        if kept is not None:
            speeds.write_text(kept)
        with window as browser:
            for gate in gates:
                gate.touch()
            try:
                browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
                wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
                browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", meeting.name)
                heard = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == hearing, 10)
                since = time.monotonic()
                time.sleep(2)
                early = browser.execute_script(bar)
                # Said once the step has run 10 s (D232; NN/g, progress indicators): a wait that short needs no estimate.
                time.sleep(max(0.0, since + 11.5 - time.monotonic()))
                got = browser.execute_script(bar)
                check(f"{case}: while its transcript is made, its summary next: nothing left said before it has run 10 s, then"
                      f" {first or 'no number'} (D92, D232)",
                      heard and early is not None and early["left"] == "" and got is not None and got["left"] == first, [early, got])
                # Sampled from here to the end: what the bar says left never goes up.
                browser.execute_script("window.leftSeen = []; window.leftTick = setInterval(() => { const m = document.getElementById('making');"
                                       " const l = m && m.getClientRects().length ? m.querySelector('.left') : null;"
                                       " window.leftSeen.push(l ? l.textContent : ''); }, 100)")
                gates[0].unlink()
                written = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == writing, 15)
                time.sleep(11.5)
                got = browser.execute_script(bar)
                check(f"{case}: then its summary, run 10 s: {then or 'no number'} left (D92, D232)", written and got is not None and got["left"] == then, got)
                gates[1].unlink()
                done = wait_for(browser, lambda b: b.execute_script(bar) is None, 15)
                seen = browser.execute_script("clearInterval(window.leftTick); return window.leftSeen")
                minutes = [int(re.sub(r"\D", "", text)) for text in seen if re.search(r"\d", text)]
                check(f"{case}: what is left never goes up, and nothing else is said there (D92)",
                      done and all(b <= a for a, b in zip(minutes, minutes[1:])) and all(text == "" or re.fullmatch(r"environ \d+\u00a0min restantes|about \d+ min left", text) for text in seen),
                      sorted(set(seen)))
            finally:
                for gate in gates:
                    gate.unlink(missing_ok=True)
        # Measured as it was made: numbers by step and model, read back whole; nothing of the meeting.
        try:
            read = json.loads(speeds.read_text())
        except (OSError, ValueError):
            read = None
        number = lambda value: isinstance(value, (int, float)) and value >= 0
        # Measured anew, not the speeds written before the run: each one another number than it was.
        before = json.loads(kept) if kept is not None and kept.startswith("{\"") else {}
        anew = read is not None and all(read.get(step, {}).get(name) != speed for step, speeds_ in before.items() for name, speed in speeds_.items())
        check(f"{case}: each step written is measured, kept beside the settings by step and model, nothing of the meeting (D92)",
              read is not None and sorted(read) == ["minutes", "transcript"] and list(read["transcript"]) == [model.name]
              and list(read["minutes"]) == ["mistral"] and all(number(v) for step in read.values() for v in step.values())
              and anew and meeting.name not in speeds.read_text(), [read, before])
    # A step that fails is never measured, nor kept; a confidential meeting's summary is written by the
    # model chosen as it starts, so no number is said for it before (#955, ines' E1, E2, E3).
    meetings = WORK / "estimate-failed"
    secret, failing, written = (meetings / name for name in ("2026-10-18_12-00", "2026-10-18_13-00", "2026-10-18_14-00"))
    for folder in (secret, failing, written):
        session(folder, now - dt.timedelta(hours=1), 10, {"local.wav": 1000})
    (secret / "confidential").touch()
    (written / "transcript.jsonl").write_text(
        '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"estimate-model","language":"fr","context":null}\n'
        '{"type":"segment","speaker":"me","track":"local","voice":null,"start":0.5,"end":1.5,"text":"Bonjour."}\n{"type":"complete","duration":2.0}\n')
    window = Window(meetings, "fr_FR.UTF-8", settings)
    speeds = window.file.parent / "speeds.json"
    speeds.write_text(measured)
    kept = lambda: json.loads(speeds.read_text())
    idle = "return window.__TAURI__.core.invoke('makings').then(m => m.transcript === null && m.minutes === null && m.transcripts_waiting.length === 0)"
    with window as browser:
        try:
            gates[0].touch()
            browser.execute_script(f"location.hash = '#/meeting/{secret.name}'")
            wait_for(browser, lambda b: b.find_element(By.ID, "meeting").is_displayed(), 10)
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", secret.name)
            heard = wait_for(browser, lambda b: (b.execute_script(bar) or {}).get("step") == "Transcription en cours", 10)
            # Past the 10 s after which a number is said (D232): none all the same.
            time.sleep(11.5)
            got = browser.execute_script(bar)
            check("fr, a confidential meeting: while its transcript is made, its summary's model not known yet: no number left, past 10 s (D92, D232)",
                  heard and got is not None and got["left"] == "", got)
            gates[0].unlink()
            # Its summary follows (after = "minutes") and is measured once written: nothing is made for an instant
            # between the two, so `idle` alone may read `before` ahead of that measure (#1777). Its speed written first.
            summarised = wait_for(browser, lambda b: kept()["minutes"] != json.loads(measured)["minutes"], 15)
            wait_for(browser, lambda b: b.execute_script(idle), 15)
            before = kept()
            (WORK / "fail-hearing").touch()
            browser.execute_script("window.__TAURI__.core.invoke('transcript_asked', {name: arguments[0]})", failing.name)
            failed = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then(m => arguments[0] in m.transcripts_failed)", failing.name), 15)
            check("fr, a transcript that fails: not measured, the speed kept before left as it was (D92)",
                  failed and kept()["transcript"] == before["transcript"], [failed, before, kept()])
            (WORK / "fail-hearing").unlink()
            (WORK / "fail-minutes").touch()
            browser.execute_script("window.__TAURI__.core.invoke('minutes_asked', {name: arguments[0]})", written.name)
            failed = wait_for(browser, lambda b: b.execute_script("return window.__TAURI__.core.invoke('makings').then(m => arguments[0] in m.failed)", written.name), 15)
            check("fr, a summary that fails: not measured, the speed kept before left as it was (D92)",
                  summarised and failed and kept()["minutes"] == before["minutes"], [summarised, failed, before, kept()])
        finally:
            for gate in gates:
                gate.unlink(missing_ok=True)
            (WORK / "fail-hearing").unlink(missing_ok=True)
            (WORK / "fail-minutes").unlink(missing_ok=True)


def channel_added_from_page(now: dt.datetime) -> None:
    """DB. D121, criterion 2: with no channel set up, « Partager » offers « Ajouter un canal », which opens the channel's
    form — Settings' own, its kind, its name, its address — in a sheet of the page, a modal dialog (D120), never
    Settings; Escape closes it, nothing kept; a channel added there is said, kept in the settings, and « Partager »
    then sends to it. French light, English dark; axe with the sheet open."""
    print("DB. « Partager » with no channel: « Ajouter un canal », Settings' form in a sheet of the page (D121)")
    meetings = WORK / "channel-from-page"
    folder = meetings / "2026-11-25_10-00"
    # A meeting with no summary yet: « Envoyer… » has nothing to send, and says so (D67, nora's remark on #1333).
    bare = meetings / "2026-11-26_09-00"
    session(bare, now - dt.timedelta(hours=6), 20, {"local.wav": 1000})
    session(folder, now - dt.timedelta(days=1), 20, {"local.wav": 1000})
    (folder / "minutes.md").write_text(
        "---\ncontract: minutes/v3\nmade: 2026-11-25T10:30:00+01:00\nprovider: local\nmodel: qwen3:8b\ncontext: null\n---\n\n"
        "## 1.\n\nLe devis est validé.\n\n## 2.\n\n- Rien\n\n## 3.\n\n- Rien\n")
    good = "https://hooks.example/services/T00/B00/made-up-secret-ca"
    menu = ("const m = document.getElementById('share-menu'); if (!m || m.hidden || !m.getClientRects().length) return null;"
            " return [...m.querySelectorAll('[role=menuitem]')].map((i) => [i.id, i.textContent.trim()])")
    sheet = ("const d = document.querySelector('dialog[open]'); if (!d) return null;"
             " return {modal: d.matches(':modal'), title: d.querySelector('h2')?.textContent ?? '', labelled: d.getAttribute('aria-labelledby'),"
             " kinds: [...d.querySelectorAll('[role=radiogroup] input[type=radio]')].map((i) => i.value),"
             " name: !!d.querySelector('input[type=text]'), address: !!d.querySelector('input[type=url]'),"
             " focused: document.activeElement && d.contains(document.activeElement) ? document.activeElement.getAttribute('type') : null,"
             " settings: !!document.querySelector('#settings:not([hidden])') && document.getElementById('settings').getClientRects().length > 0}")
    for language, theme, words in (
        ("fr_FR.UTF-8", "light", {"add": "Ajouter un canal", "send": "Envoyer…", "button": "Ajouter", "added": "Destination Équipe produit ajoutée.",
                                  "nothing": "Rien à envoyer\u00a0: le compte rendu n’est pas encore rédigé.", "unread": "Les canaux d’envoi ne sont pas encore lus."}),
        ("en_US.UTF-8", "dark", {"add": "Add a channel", "send": "Send…", "button": "Add", "added": "Destination Équipe produit added.",
                                 "nothing": "Nothing to send: the summary is not written yet.", "unread": "The channels to send to are not read yet."}),
    ):
        short = language[:2]
        window = Window(meetings, language, "reminder = false\n")
        window.env.update(GTK_THEME="Adwaita:dark" if theme == "dark" else "Adwaita")
        with window as browser:
            browser.set_window_size(1100, 800)
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            wait_for(browser, lambda b: b.find_elements(By.ID, "share-open"), 10)
            time.sleep(0.6)
            # Pressed before the channels are read: said, never silent (D67); once read, the sheet. `sending_of` held 800 ms
            # by a double of invoke (ines's, #1400), `__late` proving the wait happened.
            browser.execute_script(
                "const t = window.__TAURI__, core = t.core; window.__tauri = t; window.__late = 0;"
                " const late = Object.assign(Object.create(Object.getPrototypeOf(core)), core, { invoke: (asked, rest, options) =>"
                "   asked === 'sending_of'"
                "   ? new Promise((done) => setTimeout(() => (window.__late++, done(core.invoke(asked, rest, options))), 800))"
                "   : core.invoke(asked, rest, options) });"
                " const top = Object.assign({}, t, { core: late }); try { window.__TAURI__ = top; } catch (x) {}"
                " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: top });")
            held = browser.execute_script("return window.__TAURI__ !== window.__tauri")
            browser.execute_script("location.hash = '#/'")
            browser.execute_script(f"location.hash = '#/meeting/{folder.name}'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == folder.name
                     and b.find_elements(By.ID, "share-open"), 5)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 2)
            press(browser, "share-send")
            early = wait_for(browser, lambda b: page_said(b).get("text") == words["unread"], 2)
            early_got = browser.execute_script("return [document.getElementById('page-said')?.innerText.trim(), window.__late, !!document.querySelector('dialog[open]'),"
                                               " document.getElementById('share-said')?.textContent ?? '']")
            read = wait_for(browser, lambda b: b.execute_script("return window.__late") > 0, 3)
            time.sleep(0.3)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 2)
            press(browser, "share-send")
            then = wait_for(browser, lambda b: b.execute_script(sheet), 3)
            check(f"{short}: « Envoyer… » pressed before the channels are read says « {words['unread']} »; once read, the sheet (D67)",
                  held and early and early_got[1] == 0 and early_got[2] is False and early_got[3] == "" and read and bool(then), [held, early_got, read, bool(then)])
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            shut = wait_for(browser, lambda b: not b.execute_script(sheet), 3)
            browser.execute_script("Object.defineProperty(window, '__TAURI__', { configurable: true, writable: true, value: window.__tauri })")
            # Asserted, never assumed: a sheet left open blocks every click after it (nora's m11 on #1333).
            check(f"{short}: Escape closes the channel's sheet", shut, browser.execute_script(sheet))
            if not shut:
                continue
            time.sleep(0.3)
            # D159 5: « Partager » leads with the platform's share shape, Lucide's `share` (a box, an arrow up: macOS's
            # `square.and.arrow.up`), not Android's three linked nodes (`share-2`); its word kept.
            led = browser.execute_script("const b = document.getElementById('share-open'), g = b?.querySelector('svg');"
                                         " return b && [!!ICONS.share && g?.innerHTML === icon('share').innerHTML, b.textContent.includes(words.meeting_share)]")
            check(f"{short}: « Partager » leads with Lucide's share glyph, a box and an arrow up, its word kept (D159 5)", led == [True, True], led)
            press(browser, "share-open")
            items = wait_for(browser, lambda b: b.execute_script(menu), 3) and browser.execute_script(menu)
            check(f"{short}: no channel, « Partager » offers « {words['add']} », never a send to nowhere (D121)",
                  bool(items) and [said for _, said in items].count(words["add"]) == 1 and words["send"] not in [said for _, said in items], items)
            plus = browser.execute_script("const i = [...document.querySelectorAll('#share-menu [role=menuitem]')].find((e) => e.textContent.trim() === arguments[0]);"
                                          " return i ? !!i.querySelector('svg') : null", words["add"])
            check(f"{short}: « {words['add']} » begins with its « + », as v5 draws it (l. 728)", plus is True, plus)
            target = next((i for i, said in (items or []) if said == words["add"]), "share-send")
            press(browser, target)
            opened = wait_for(browser, lambda b: b.execute_script(sheet), 3)
            got = browser.execute_script(sheet) or {}
            check(f"{short}: a sheet of the page, modal, titled « {words['add']} », Settings' form in it — its kind, its name, its address —, the focus in it, Settings not opened",
                  bool(opened) and got.get("modal") is True and got.get("title") == words["add"] and got.get("labelled")
                  and got.get("kinds") == ["webhook", "discord", "slack"] and got.get("name") and got.get("address")
                  and got.get("focused") is not None and got.get("settings") is False, got)
            # The audit of #1333 against v5: room under the sheet's lead, and Tab going round it (roundTheDialog, WAI-ARIA APG).
            gap = browser.execute_script("const d = document.querySelector('dialog[open]'), p = d.querySelector(':scope > p.says'), f = d.querySelector('.adding');"
                                         " return p && f ? f.getBoundingClientRect().top - p.getBoundingClientRect().bottom : null")
            check(f"{short}: the sheet's lead has room under it, 8 px at least before the form", gap is not None and gap >= 8, gap)
            stops = ("const d = document.querySelector('dialog[open]'); const s = [...d.querySelectorAll('button, input, select, textarea, a[href], [tabindex]:not([tabindex=\"-1\"])')]"
                     ".filter((e) => !e.disabled && e.getClientRects().length && !(e.type === 'radio' && !e.checked)); return s")
            browser.execute_script("const s = (() => { " + stops + " })(); s[s.length - 1].focus()")
            ActionChains(browser).send_keys(Keys.TAB).perform()
            first = browser.execute_script("const s = (() => { " + stops + " })(); return document.activeElement === s[0]")
            ActionChains(browser).key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT).perform()
            last = browser.execute_script("const s = (() => { " + stops + " })(); return document.activeElement === s[s.length - 1]")
            check(f"{short}: Tab goes round the sheet: past its last control, its first; before its first, its last", first is True and last is True, [first, last])
            # Measured once the sheet's pop has ended (D120's animation): mid-way, its text is faded and axe reads a contrast
            # the sheet never has at rest (the full run of #1333 at 03ea16f6, 5 shards side by side). An endless one is not waited for.
            browser.execute_async_script("const done = arguments[arguments.length - 1]; Promise.all(document.getAnimations()"
                                         ".filter((a) => a.effect?.getTiming().iterations !== Infinity).map((a) => a.finished)).then(() => done(true), () => done(false))")
            found = axe_violations(browser)
            check(f"{short}, {theme}: the sheet open, no violation of axe's WCAG 2.2 A and AA rules", found == [], found)
            shot_themed(browser, f"db-sheet-{short}-{theme}", theme)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            closed = wait_for(browser, lambda b: b.execute_script(sheet) is None, 3)
            check(f"{short}: Escape closes the sheet, nothing kept, the focus back on « Partager »",
                  closed and "destinations" not in window.file.read_text() and browser.execute_script("return document.activeElement?.id") == "share-open",
                  [closed, browser.execute_script("return document.activeElement?.id")])
            # At 420 px (the audit of #1333): the sheet within the window, its three kinds wrapping, nothing cut.
            browser.set_window_size(420, 800)
            wait_for(browser, lambda b: b.execute_script("return innerWidth") <= 440, 3)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            press(browser, target)
            wait_for(browser, lambda b: b.execute_script(sheet), 3)
            fits = browser.execute_script("const d = document.querySelector('dialog[open]'), r = d.getBoundingClientRect();"
                                          " return [r.left >= 0, r.right <= innerWidth + 0.5, d.scrollWidth <= d.clientWidth + 1,"
                                          " [...d.querySelectorAll('.tile')].every((t) => t.getBoundingClientRect().right <= r.right + 0.5)]")
            check(f"{short}: at 420 px, the sheet within the window, its kinds and fields uncut, nothing scrolls sideways", fits == [True, True, True, True], fits)
            # Shot once the sheet's pop has ended (D120's animation): mid-way, the page shows through it.
            browser.execute_async_script("const done = arguments[arguments.length - 1]; Promise.all(document.getAnimations().map((a) => a.finished)).then(() => done(true), () => done(false))")
            shot_themed(browser, f"db-sheet-420-{short}-{theme}", theme)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            wait_for(browser, lambda b: b.execute_script(sheet) is None, 3)
            browser.set_window_size(1100, 800)
            time.sleep(0.4)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            press(browser, target)
            wait_for(browser, lambda b: b.execute_script(sheet), 3)
            browser.execute_script(
                "const d = document.querySelector('dialog[open]'); const set = (e, v) => { e.value = v; e.dispatchEvent(new Event('input', {bubbles: true})); };"
                " set(d.querySelector('input[type=text]'), 'Équipe produit'); set(d.querySelector('input[type=url]'), arguments[0]);", good)
            browser.execute_script("const d = document.querySelector('dialog[open]'); [...d.querySelectorAll('button')].find((b) => b.textContent.trim() === arguments[0]).click()", words["button"])
            kept = wait_for(browser, lambda b: b.execute_script(sheet) is None and "Équipe produit" in window.file.read_text(), 10)
            # Said once `refresh()` has answered, after the file is written: waited for, never read at once (nora on #1333).
            statuses = "return [...document.querySelectorAll('[role=status]')].map((e) => e.textContent.trim()).filter(Boolean)"
            wait_for(browser, lambda b: words["added"] in b.execute_script(statuses), 5)
            said = browser.execute_script(statuses)
            check(f"{short}: a channel added in the sheet: kept in the settings, the sheet closed, said once (#1252)",
                  kept and said.count(words["added"]) == 1 and good not in " ".join(said), said)
            time.sleep(0.6)
            press(browser, "share-open")
            items = wait_for(browser, lambda b: b.execute_script(menu), 3) and browser.execute_script(menu)
            check(f"{short}: then « Partager » sends to it, « {words['add']} » no longer offered",
                  bool(items) and words["add"] not in [said for _, said in items] and any(said.startswith(words["send"][:-1]) for _, said in items), items)
            ActionChains(browser).send_keys(Keys.ESCAPE).perform()
            # A channel set up, no summary yet: « Envoyer… » pressed is never silent (D67), said beside « Partager ».
            browser.execute_script(f"location.hash = '#/meeting/{bare.name}'")
            wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == bare.name
                     and b.find_elements(By.ID, "share-open"), 10)
            time.sleep(0.6)
            press(browser, "share-open")
            wait_for(browser, lambda b: b.execute_script(menu), 3)
            press(browser, "share-send")
            nothing = wait_for(browser, lambda b: page_said(b).get("text") == words["nothing"], 3)
            old = browser.execute_script("return document.getElementById('share-said')?.textContent ?? ''")
            check(f"{short}: a channel, no summary yet: « {words['send']} » says « {words['nothing']} » in the page's banner, never silent (D67, D121 4b-2b)",
                  nothing and old == "", [page_said(browser), old])
