"""The window's e2e: what a summary asks of this computer, said before it starts (D279)."""
from __future__ import annotations
import datetime as dt
import json
from e2e.look import axe_themed, shot_themed
from e2e.page import REDO_DIALOG, model_said, press, redo_choose, redo_closed, redo_open, show_tab
from e2e.report import check
from e2e.standins import LESS_MEMORY, LLM_MARKER, LLM_MODEL, SMALLER_MODEL, WORK, own_engine
from e2e.window import Window, session, wait_for


def redo_says_what_fits(now: dt.datetime) -> None:
    """EV. D279, criterion 2: before this computer writes a summary, the page and Refaire's dialog say that its memory does
    not hold the meeting with the engine chosen, and offer what fits — in one press, or to download —, a service when
    nothing does, never for a confidential meeting; and that its processor writes, with a time only once measured. A
    press writes it all the same, and what is said stays while it does."""
    print("EV. a summary this computer's memory does not hold, or its processor writes: said before it starts (D279)")
    data = WORK / "data-redo-fits"
    engine = own_engine(data)
    models = data / "kitokey" / "models"
    (models / SMALLER_MODEL).write_bytes(b"GGUF")
    meetings = WORK / "redo-fits"
    written, waiting, long, secret, pressed, slow, cut = (meetings / f"2026-10-18_{hour}-00" for hour in range(12, 19))
    head = '{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}\n'
    for meeting, text in ((written, "Bonjour."), (waiting, "Bonjour."), (long, "Bonjour. " * 9000), (secret, "Bonjour. " * 9000),
                          (pressed, "Bonjour."), (slow, "Bonjour."), (cut, "Bonjour.")):
        session(meeting, now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
        (meeting / "transcript.jsonl").write_text(
            head + json.dumps({"type": "segment", "speaker": "me", "track": "local", "start": 0.0, "end": 1.0, "text": text})
            + ("\n" if meeting == cut else '\n{"type":"complete","duration":1.0}\n'))
    (written / "minutes.md").write_text("---\ncontract: minutes/v1\nmodel: m\ncontext: null\n---\n\n## A\n\n## B\n\n## C\n")
    # A summary that would start by itself (`minutes`): held back, the page opens on the tab that says so.
    settings = f'after = "minutes"\nreminder = false\nminutes_provider = "{LLM_MARKER}"\nminutes_model = "{LLM_MODEL}"\n'
    fit = ("const f = document.getElementById(arguments[0]); const said = f?.querySelector('.says').textContent.replace(/\\s+/g, ' ').trim();"
           " if (!said || !f.checkVisibility()) return null; return [said, f.querySelector('button:not([hidden])')?.textContent ?? null];")
    page, dialog = "page-minutes-fit", "redo-dialog-fit"
    tab = "return document.querySelector('#meeting [role=tab][aria-selected=true]')?.dataset.key ?? null"

    def opened(browser, meeting) -> None:
        browser.execute_script("location.hash = arguments[0]", f"#/meeting/{meeting.name}")
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('minutes-state')?.dataset.name") == meeting.name, 10)

    def said(browser, where: str) -> list | None:
        wait_for(browser, lambda b: b.execute_script(fit, where), 10)
        return browser.execute_script(fit, where)

    gate = WORK / "gate-minutes"

    def while_written(browser, meeting) -> list:
        """What the page says once « make-minutes » is pressed, the summary held; then whether it is written."""
        opened(browser, meeting)
        if meeting == slow:
            show_tab(browser, "minutes")
        before = said(browser, page)
        gate.touch()
        try:
            press(browser, "make-minutes")
            wait_for(browser, lambda b: b.execute_script("return makings?.minutes?.name") == meeting.name, 15)
            # Painted once more: what the page says is read after it knows the summary is being written.
            wait_for(browser, lambda b: (b.execute_script(fit, page) or [None, 0])[1] is None, 5)
            during = browser.execute_script("return makings?.minutes?.name") == meeting.name and browser.execute_script(fit, page)
            button = browser.execute_script("return [...document.querySelectorAll('#page-minutes-fit button')].some((b) => b.checkVisibility())")
        finally:
            gate.unlink()
        wait_for(browser, lambda b: (meeting / "minutes.md").exists(), 15)
        return [before, during, button, (meeting / "minutes.md").exists()]

    with Window(meetings, "fr_FR.UTF-8", settings, env={**engine, "KITOKEY_MEMORY": str(LESS_MEMORY)}) as browser:
        large, small = model_said(browser, LLM_MODEL), model_said(browser, SMALLER_MODEL)
        too_large = f"{large} demande plus de mémoire que cet ordinateur n’en a pour cette réunion. Ce peut être très long."
        use = f"Utiliser {small}"
        opened(browser, written)
        redo_open(browser, "minutes")
        got = said(browser, dialog)
        for theme in ("light", "dark"):
            shot_themed(browser, f"redo-fits-dialog-{theme}", theme)
        check("Refaire, an engine this memory does not hold: said before it starts, what fits one press away", got == [too_large, use], got)
        broken = {theme: axe_themed(browser, theme) for theme in ("light", "dark")}
        check("the dialog with it: no accessibility violation, light and dark (axe-core)", not any(broken.values()), broken)
        press(browser, f"{dialog}-seen")
        shown = browser.execute_script(REDO_DIALOG) or {}
        focus = browser.execute_script("return document.activeElement?.id")
        check("what fits pressed: that engine on the card, nothing more said, the focus on the card's change",
              shown.get("models", {}).get("here") == small and browser.execute_script(fit, dialog) is None and focus == "redo-here-change", [shown.get("models"), focus])
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        opened(browser, waiting)
        got = said(browser, page)
        for theme in ("light", "dark"):
            shot_themed(browser, f"redo-fits-page-{theme}", theme)
        check("a summary not written yet: the same said beside its button", got == [too_large, use], got)
        press(browser, f"{page}-seen")
        kept = lambda: json.loads((waiting / "models.json").read_text()) if (waiting / "models.json").is_file() else {}  # noqa: E731
        wait_for(browser, lambda b: kept() and b.execute_script(fit, page) is None, 5)
        said_no_more = browser.execute_script(fit, page) is None
        # Drawn again as the window comes forward, nothing held back any more.
        browser.execute_script("window.drawnBefore = document.querySelector('#meeting .columns'); window.dispatchEvent(new Event('focus'))")
        redrawn = wait_for(browser, lambda b: b.execute_script("const now = document.querySelector('#meeting .columns'); return !!now && now !== window.drawnBefore"), 5)
        got = [(kept().get("minutes") or {}).get("model"), said_no_more, bool(redrawn), browser.execute_script(tab), (waiting / "minutes.md").exists()]
        check("what fits pressed on the page: kept for the meeting, no more said, its tab still shown once drawn again, nothing written yet",
              got == [SMALLER_MODEL, True, True, "minutes", False], got)
        got = while_written(browser, pressed)
        check("too large, its button pressed all the same: written, the same said meanwhile, nothing else offered",
              got == [[too_large, use], [too_large, None], False, True], got)
        opened(browser, long)
        said(browser, page)
        # Painted once more, what is being made read again: an empty button does not come back.
        browser.execute_script("return readMakings().then(() => null)")
        got = said(browser, page)
        check("no engine of this computer fits: a service said, no button",
              got == [f"{too_large} Aucun moteur de cet ordinateur ne convient. Un service en ligne peut rédiger ce compte rendu.", None], got)
        browser.execute_script("window.__TAURI__.core.invoke('confidential_set', {name: arguments[0], on: true})", secret.name)
        wait_for(browser, lambda b: (secret / "confidential").exists(), 5)
        opened(browser, secret)
        got = said(browser, page)
        check("the same, confidential: no service said", got == [too_large, None], got)
        # Where nothing was held back: an engine that fits, a transcript cut short, no summary asked after a recording.
        shown = []
        for meeting in (waiting, cut):
            opened(browser, meeting)
            shown.append(browser.execute_script(tab))
        browser.execute_script("return window.__TAURI__.core.invoke('settings_saved', {change: {after: 'nothing'}})")
        opened(browser, slow)
        shown.append(browser.execute_script(tab))
        check("a summary not held back: the meeting opens on its transcript", shown == ["transcript"] * 3, shown)
        # A server's model of the same name: this computer's memory does not hold it back.
        server = {"provider": "http://127.0.0.1:9/v1", "model": LLM_MODEL}
        (slow / "models.json").write_text(json.dumps({"minutes": server}))
        opened(browser, waiting)
        opened(browser, slow)
        show_tab(browser, "minutes")
        picked = "return document.getElementById('page-minutes-model')?.value ?? ''"
        wait_for(browser, lambda b: "127.0.0.1" in b.execute_script(picked), 5)
        got = [browser.execute_script(picked), browser.execute_script(fit, page)]
        check("a server chosen for the meeting: nothing said of this computer", json.loads(got[0] or "null") == server and got[1] is None, got)
        (models / SMALLER_MODEL).unlink()
        opened(browser, written)
        redo_open(browser, "minutes")
        got = said(browser, dialog)
        check("what fits not on this computer: named, Settings one press away",
              got == [f"{too_large} {small} convient. Téléchargez-le dans les Réglages.", "Ouvrir les Réglages"], got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)

    # Written last on the processor, by a computer that holds the engine; a service chosen first.
    settings = 'after = "nothing"\nreminder = false\nminutes_provider = "http://127.0.0.1:9/v1"\nminutes_model = "qwen3:14b"\n'
    window = Window(meetings, "en_US.UTF-8", settings, env=engine)
    beside = window.file.parent
    (beside / "minutes-ran.json").write_text(json.dumps({"2026-10-17_10-00": {"made": "2026-10-17T10:40:00+02:00", "ran_on": "processor"}}))
    slower = "This computer writes with its processor, which takes longer."
    with window as browser:
        opened(browser, written)
        shown = redo_open(browser, "minutes") or {}
        online = browser.execute_script(fit, dialog)
        redo_choose(browser, "here")
        got = said(browser, dialog)
        check("the processor writes: said once this computer is chosen, not for a service, no time while none is measured",
              shown.get("checked") == "online" and online is None and got == [slower, None], [shown.get("checked"), online, got])
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
    # Two seconds of writing for each second of a three-minute meeting.
    (beside / "speeds.json").write_text(json.dumps({"minutes": {LLM_MODEL: 2.0}}))
    with window as browser:
        opened(browser, written)
        redo_open(browser, "minutes")
        redo_choose(browser, "here")
        got = said(browser, dialog)
        check("the processor writes, a speed measured here: its time said", got == [f"{slower} Allow about 6 min.", None], got)
        press(browser, "redo-dialog-cancel")
        redo_closed(browser)
        (slow / "models.json").write_text(json.dumps({"minutes": {"provider": LLM_MARKER, "model": LLM_MODEL}}))
        got = while_written(browser, slow)
        line = [f"{slower} Allow about 6 min.", None]
        check("the processor writes: said on the page while it does", got == [line, line, False, True], got)
