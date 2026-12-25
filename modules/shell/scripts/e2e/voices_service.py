"""The window's e2e: the voices told by a service the person chose, on the meeting's page (D239)."""
from __future__ import annotations
import datetime as dt
import json
import time
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_violations, layout_audit, shot_themed
from e2e.page import press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, playable, session, wait_for

HOST = "voices.example"
MADE = "2026-12-03T10:30:00+01:00"
# kitokey-voices played here: no service is asked. Each run is kept beside it with what it was started with; one that
# names a service says `sending` as the program does, then what `voices-answer` asks: a failure's code, « hold », or
# the number of voices told. On this computer, two voices.
TELLER = WORK / "kitokey-voices-by-a-service"
RUNS, ANSWER = WORK / "voices-service-runs.jsonl", WORK / "voices-answer"
TELLER.write_text(
    f"""#!/usr/bin/env python3
import json, sys, time
from pathlib import Path
beside, folder, args = Path(sys.argv[0]).parent, Path(sys.argv[1]), sys.argv[2:]
online = "--provider" in args
with open(beside / "{RUNS.name}", "a") as runs:
    runs.write(json.dumps({{"meeting": folder.name, "online": online}}) + "\\n")
answer = (beside / "{ANSWER.name}").read_text() if online else "2"
if online:
    print(json.dumps({{"event": "hearing", "model": "m", "engine": "{HOST}"}}), flush=True)
    print(json.dumps({{"event": "sending", "engine": "{HOST}"}}), flush=True)
if answer == "hold":
    time.sleep(60)
if answer.startswith("provider."):
    print("the service failed", file=sys.stderr)
    print(json.dumps({{"event": "failed", "code": answer}}), flush=True)
    sys.exit(1)
lines = [json.loads(line) for line in (folder / "transcript.jsonl").read_text().splitlines()]
starts = [line["start"] for line in lines if line.get("track") == "remote"]
told = [{{"track": "remote", "start": start, "voice": str(at % int(answer) + 1)}} for at, start in enumerate(starts)]
kept = json.loads((folder / "voices.json").read_text())
# Beside, then renamed, as the program does: never read half written.
(folder / "voices.json.part").write_text(json.dumps({{"contract": "voices/v1", "hint": kept["hint"], "aligned_on": "{MADE}",
    "engine": "{HOST}" if online else "sherpa-onnx", "model": "m", "made": "{MADE}", "told": told}}))
(folder / "voices.json.part").replace(folder / "voices.json")
"""
)
TELLER.chmod(0o755)


def voices_by_a_service(now: dt.datetime) -> None:
    """EF. D239: a service chosen for the voices, nothing of a meeting whose number was kept before leaves at the start:
    its page offers to tell them, naming the service, or « Sur cet ordinateur ». Asked, a failure is said in the same
    live line with what to do, the focus kept, and nothing is sent again by itself; « Réessayer » asks once more, and
    another number told is said beside the one given. The question says that the service may find another number. « Sur
    cet ordinateur » is for that meeting alone, Settings unchanged; the voices' files not here, they are offered first.
    A confidential meeting's are told here; said so while its sound leaves, the page says to which address. Axe in
    French light and English dark, the layout audit (D157)."""
    print("EF. the voices told by a service: asked on a gesture alone, a failure said with what to do (D239)")

    def runs(meeting: str | None = None) -> list[tuple[str, bool]]:
        lines = RUNS.read_text().splitlines() if RUNS.is_file() else []
        return [(one["meeting"], one["online"]) for one in map(json.loads, lines) if meeting in (None, one["meeting"])]

    def started(name: str, hints: dict[str, int | None], language: str, files: bool, more: str = "") -> tuple[Window, Path]:
        meetings, data = WORK / f"voices-service-{name}", WORK / f"data-voices-service-{name}"
        for at, (meeting, hint) in enumerate(hints.items()):
            folder = meetings / meeting
            session(folder, now - dt.timedelta(hours=len(hints) - at), 1, {}, form="v3")
            playable(folder)
            segments = "".join(
                json.dumps({"type": "segment", "speaker": "others" if track == "remote" else "me", "track": track, "voice": None,
                            "start": 1.0 * index, "end": index + 0.8, "text": f"Phrase {index + 1}."}) + "\n"
                for index, track in enumerate(("local", "remote", "remote")))
            (folder / "transcript.jsonl").write_text(
                '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
                + segments + '{"type":"complete","duration":3.0,"made":"' + MADE + '"}\n')
            if hint is not None:
                (folder / "voices.json").write_text(json.dumps({"contract": "voices/v1", "hint": hint}) + "\n")
        models = data / "kitokey" / "models"
        models.mkdir(parents=True)
        if files:
            for file in ("model.onnx", "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"):
                (models / file).write_bytes(b"\0" * 16)
        window = Window(meetings, language, 'after = "nothing"\nreminder = false\n'
                        f'voices_provider = "https://{HOST}/v1"\nvoices_model = "m-diarize"\nvoices_agreed = "{HOST}"\n' + more)
        window.env.update(XDG_DATA_HOME=str(data), KITOKEY_VOICES=str(TELLER))
        RUNS.unlink(missing_ok=True)
        ANSWER.write_text("provider.no_voices")
        return window, meetings

    line = "return document.getElementById('voices-line')?.textContent.replace(/\\s+/g, ' ').trim() ?? null"
    buttons = "return [...document.querySelectorAll('#voices-asked button')].map((b) => [b.id, b.textContent.trim()])"
    whos = "return [...document.querySelectorAll('#meeting .transcript .lines .who')].map((w) => w.textContent.trim())"
    focused = "return document.activeElement?.id ?? null"
    says = lambda browser, words, seconds=10: wait_for(browser, lambda b: words in (b.execute_script(line) or ""), seconds)

    def page(browser, meeting: str) -> bool:
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: not b.find_elements(By.ID, "meeting"), 5)
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting}")
        return wait_for(browser, lambda b: b.execute_script(
            "const p = document.getElementById('meeting'); return p?.dataset.name === arguments[0]"
            " && !!p.querySelector('#voices-line') && p.querySelectorAll('.transcript .lines .who').length === 3", meeting), 15)

    kept, asked, alone, secret = "2026-12-03_10-00", "2026-12-03_11-00", "2026-12-03_12-00", "2026-12-03_13-00"
    window, meetings = started("fr", {kept: 3, asked: None, alone: 3, secret: 3}, "fr_FR.UTF-8", True)
    with window as browser:
        settings_before = window.file.read_text()
        page(browser, kept)
        time.sleep(3)  # A start's catching up begins after a second free: three show that it sent nothing.
        got = [browser.execute_script(line), browser.execute_script(buttons), runs()]
        check("a service chosen, numbers kept before: at the start nothing is sent, the page names the service and offers to ask"
              " it or to tell the voices on this computer",
              got[0] is not None and "3 personnes vous parlaient." in got[0] and f"Le son de l’appel sera envoyé à {HOST}." in got[0]
              and got[1] == [["voices-change", "Modifier"], ["voices-again", "Distinguer les voix"], ["voices-here", "Sur cet ordinateur"]]
              and got[2] == [], got)
        violations = axe_violations(browser)
        check("axe: the offer, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, "EF fr light, the offer")
        shot_themed(browser, "d239-offer-fr-light", "light")

        # Asked by keyboard: the failure said by the same node, the focus where the press left it.
        browser.execute_script("document.getElementById('voices-line').dataset.ef = 'kept'; document.getElementById('voices-again').focus()")
        ActionChains(browser).send_keys(Keys.ENTER).perform()
        failed = says(browser, f"{HOST} n’a pas distingué leurs voix. Ce modèle ne distingue pas les voix.")
        got = [browser.execute_script(line), browser.execute_script("const l = document.getElementById('voices-line');"
               " return [l?.dataset.ef ?? null, l?.getAttribute('role')]"), browser.execute_script(focused), browser.execute_script(buttons)]
        check("asked with Enter, the service telling no voice: said with what to do in the same live line, the focus on"
              " « Modifier », « Réessayer » and « Sur cet ordinateur » under it (WCAG 2.2 4.1.3)",
              failed and got[1] == ["kept", "status"] and got[2] == "voices-change"
              and [text for _, text in got[3]] == ["Modifier", "Réessayer", "Sur cet ordinateur"], got)
        time.sleep(3)
        got = [runs(), browser.execute_script(whos)]
        check("after the failure nothing is sent again by itself; the lines keep « Les autres »",
              got == [[(kept, True)], ["Vous", "Les autres", "Les autres"]], got)
        violations = axe_violations(browser)
        check("axe: the failure, French light, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, "EF fr light, the failure")
        shot_themed(browser, "d239-failed-fr-light", "light")

        ANSWER.write_text("2")
        press(browser, "voices-again")
        told = wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Voix 1", "Voix 2"], 10)
        got = [browser.execute_script(line), browser.execute_script(buttons), runs()]
        check("« Réessayer »: asked once more, the lines read « Voix 1 », « Voix 2 », and the two numbers are said in one sentence",
              told and got[0] == "Vous avez indiqué 3 personnes, et le nombre de voix trouvées est 2."
              and [name for name, _ in got[1]] == ["voices-change"] and got[2] == [(kept, True)] * 2, got)

        # The number asked: the service may find another. Given, it is the gesture.
        page(browser, asked)
        hint = browser.execute_script("return document.getElementById('voices-hint')?.textContent ?? null")
        check("the question says beside it that the service may find another number", hint is not None
              and hint.endswith(f"{HOST} peut trouver un autre nombre de voix."), hint)
        ANSWER.write_text("provider.too_long")
        press(browser, "voices-2")
        failed = says(browser, "La réunion est trop longue pour ce service.")
        check("a number given sends once; a meeting too long is said so", failed and runs(asked) == [(asked, True)],
              [browser.execute_script(line), runs(asked)])
        press(browser, "voices-here")
        told = wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Voix 1", "Voix 2"], 10)
        got = [browser.execute_script(line), runs(asked), window.file.read_text() == settings_before]
        check("« Sur cet ordinateur »: told here, the service asked no more, nothing said of it, Settings unchanged",
              told and got == ["2 personnes vous parlaient.", [(asked, True), (asked, False)], True], got)
        page(browser, alone)
        got = [browser.execute_script(buttons), runs(alone)]
        check("for that meeting alone: another still offers the service, and nothing of it was sent",
              [name for name, _ in got[0]] == ["voices-change", "voices-again", "voices-here"] and got[1] == [], got)

        press(browser, "confidential-switch")
        gone = wait_for(browser, lambda b: HOST not in b.execute_script(line) and not b.find_elements(By.ID, "voices-again"), 5)
        check("said confidential, the service is offered no more, at once", gone, browser.execute_script(line))

        # Said confidential while its sound leaves: the sending stops, its address is said, the voices are told here.
        page(browser, secret)
        ANSWER.write_text("hold")
        press(browser, "voices-again")
        sending = wait_for(browser, lambda b: runs(secret) == [(secret, True)], 10)
        time.sleep(1)  # Its `sending` line read.
        press(browser, "confidential-switch")
        left = "const t = document.getElementById('confidential-left-tip'); return !t || t.parentElement.hidden ? '' : t.textContent"
        said = wait_for(browser, lambda b: HOST in b.execute_script(left), 10)
        told = wait_for(browser, lambda b: b.execute_script(whos) == ["Vous", "Voix 1", "Voix 2"], 10)
        got = [browser.execute_script(left), runs(secret), browser.execute_script(whos), browser.execute_script(buttons)]
        check("said confidential while its sound leaves: the sending stops, the page says to which address, its voices are told here",
              sending and said and told and got[1] == [(secret, True), (secret, False)], got)

    # In English and dark, the voices' files not on this computer.
    window, meetings = started("en", {kept: 3, secret: 3}, "en_US.UTF-8", False, 'appearance = "dark"\n')
    (meetings / secret / "confidential").write_bytes(b"")
    with window as browser:
        page(browser, secret)
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "voices-fetch"), 10)
        got = [browser.execute_script(line), browser.execute_script(buttons), runs()]
        check("a confidential meeting, a service chosen: its voices are told here alone, their files offered, no service named",
              offered and HOST not in (got[0] or "") and "voices-again" not in [name for name, _ in got[1]] and got[2] == [], got)
        page(browser, kept)
        no_files = browser.execute_script("return document.getElementById('voices-fetch') === null")
        press(browser, "voices-again")
        failed = says(browser, f"{HOST} did not tell their voices apart. This model doesn’t tell voices apart.")
        check("in English: the failure and what to do; the files are not asked for while the service is", no_files and failed,
              [no_files, browser.execute_script(line)])
        violations = axe_violations(browser)
        check("axe: the failure, English dark, WCAG 2.2 A and AA, no violation", violations == [], violations)
        layout_audit(browser, "EF en dark, the failure")
        shot_themed(browser, "d239-failed-en-dark", "dark")
        press(browser, "voices-here")
        offered = wait_for(browser, lambda b: b.find_elements(By.ID, "voices-fetch"), 10)
        got = [browser.execute_script(line), browser.execute_script(
            "return ['voices-fetch', 'voices-fetch-from'].map((id) => document.getElementById(id)?.textContent.trim() ?? '')"), runs()]
        check("« On this computer », the voices' files not here: they are offered first with their size, nothing started",
              offered and "Download the voices engine once." in (got[0] or "") and got[1][0] == "Download" and "MB" in got[1][1] and got[2] == [(kept, True)], got)
