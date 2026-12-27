"""The end-to-end scenarios of the reports sent, to a server played here: the errors' (D265; the drawings 17 to 21 of D247),
and a problem the person tells of a meeting (D269; the drawings 24 to 29)."""
from __future__ import annotations
import datetime as dt
import http.server
import json
import threading
import time
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_themed, shot_themed, themed
from e2e.page import press
from e2e.report import check
from e2e.reports import LINES, PLAIN, privacy
from e2e.standins import WORK
from e2e.window import Window, session, wait_for

# « Voir ce qui est envoyé », read beside the banner's other buttons (#2011; the drawing 20 of D247): the accent, underlined,
# its words from the sentence's own edge.
LINKED = ("const probe = document.body.appendChild(document.createElement('i')); probe.style.color = 'var(--color-accent)';"
          " const accent = getComputedStyle(probe).color; probe.remove();"
          " const left = (e) => { const r = document.createRange(); r.selectNodeContents(e); return r.getBoundingClientRect().left; };"
          " const look = (e) => { const s = getComputedStyle(e); return [s.color === accent, s.textDecorationLine]; };"
          " const see = document.getElementById('offer-see');"
          " return [look(see), Math.abs(left(see) - left(document.getElementById('offer-says'))) <= 1, look(document.getElementById('offer-no'))]")
BANNER = (PLAIN + " const banner = document.getElementById('offer-banner'); return banner && [plain(banner.querySelector('.offer-title').textContent),"
          " plain(document.getElementById('offer-says').textContent), [...banner.querySelectorAll('button')].map((one) => one.textContent)]")
TOAST = PLAIN + " const toast = document.getElementById('toast'); return toast.hidden ? null : plain(toast.querySelector('span').textContent)"
SWITCH = "const box = document.getElementById('report-auto'); return box && [box.checked, box.getAttribute('role')]"
STATUS = PLAIN + " return plain(document.getElementById('report-said')?.textContent ?? '')"
SAID = {
    "fr": {"title": "Kitokey a rencontré un problème. Aidez-nous à le corriger.",
           "one": "« Envoyer les rapports » envoie ce rapport, puis les prochains automatiquement, à {}. Jamais le contenu de vos réunions.",
           "many": "« Envoyer les rapports » envoie ce rapport, ceux qui attendent, puis les prochains automatiquement, à {}. Jamais le contenu de vos réunions.",
           "does": ["Voir ce qui est envoyé", "Pas cette fois", "Envoyer les rapports"],
           "refused": "Rien n’est envoyé. Le rapport reste dans Réglages, Confidentialité.",
           "on": "Merci. L’envoi automatique est activé. Pour l’arrêter : Réglages, Confidentialité.",
           "sent": "Rapport envoyé. Merci.", "never": "Notre relais a refusé ce rapport. Vous pouvez le copier.", "row_sent": "Envoyé.", "row_unsent": "Non envoyé."},
    "en": {"title": "Kitokey ran into a problem. Help us fix it.",
           "one": "“Send the reports” sends this report, then the next ones automatically, to {}. Never the content of your meetings.",
           "many": "“Send the reports” sends this report, those waiting, then the next ones automatically, to {}. Never the content of your meetings.",
           "does": ["View what is sent", "Not this time", "Send the reports"],
           "refused": "Nothing is sent. The report stays in Settings, Privacy.",
           "on": "Thank you. Automatic sending is on. To stop it: Settings, Privacy.",
           "sent": "Report sent. Thank you.", "never": "Our relay refused this report. You can copy it.", "row_sent": "Sent.", "row_unsent": "Not sent."},
}

# A problem told: the dialog's words, and the lines of what leaves about the meeting made here.
TOLD = {
    "fr": {"item": "Signaler un problème", "none": "Cochez au moins un motif.", "ready": "Seul ce signalement part. L’envoi automatique ne change pas.",
           "sent": "Signalement envoyé. Merci.", "later": "Signalement enregistré. Il partira tout seul dès qu’il y aura Internet.", "waits": "Pas encore parti.",
           "never": "Notre relais a refusé ce signalement. Il reste dans Réglages, Confidentialité.",
           "kind": "Type : signalé par vous",
           "reasons": ["Motif : Les voix sont confondues (told.voices_mixed)", "Motif : Le compte rendu contient une erreur (told.summary_wrong)"],
           "models": ["Modèle de la transcription : ggml-large-v3-turbo-q8_0.bin", "Modèle des voix : 3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"]},
    "en": {"item": "Report a problem", "none": "Tick at least one reason.", "ready": "Only this report leaves. Automatic sending doesn’t change.",
           "sent": "Report sent. Thank you.", "later": "Report saved. It will leave by itself once there is Internet.", "waits": "Not sent yet.",
           "never": "Our relay refused this report. It stays in Settings, Privacy.",
           "kind": "Type: told by you",
           "reasons": ["Reason: The voices are mixed up (told.voices_mixed)", "Reason: The summary contains a mistake (told.summary_wrong)"],
           "models": ["Transcription model: ggml-large-v3-turbo-q8_0.bin", "Voices model: 3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"]},
}
TELLING = (PLAIN + " const send = document.getElementById('tell-send'); return send && [send.disabled, plain(document.getElementById('tell-said').textContent)]")
ITEMS = "return [...document.querySelectorAll('#more-menu [role=menuitem]')].map((one) => one.id)"


def relay(received: list[dict], answers: list[int]) -> http.server.ThreadingHTTPServer:
    """A server on this machine that notes each event it is sent and answers the first of `answers`."""
    class Relay(http.server.BaseHTTPRequestHandler):
        def do_POST(self):
            body = self.rfile.read(int(self.headers["content-length"])).decode()
            received.append(json.loads(body.splitlines()[2]))
            self.send_response(answers[0])
            self.send_header("content-length", "0")
            self.end_headers()

        def log_message(self, *_):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Relay)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def reports_sent(now: dt.datetime) -> None:
    """EU. D265: with an address and a switch never touched, an error's report leaves by itself, nothing shown, and the server
    receives what Settings show. The switch turned off, nothing leaves without a press: a banner offers it, once for an error
    and once a start; refused, nothing leaves; accepted, every report not sent leaves and the sending is on again. « Send » in
    Settings sends that report alone. With no address, none of it is there."""
    print("EU. The error reports sent by themselves, then only on a press once the person turned that off (D265)")
    received: list[dict] = []
    answers = [200]
    server = relay(received, answers)
    host = f"127.0.0.1:{server.server_port}"
    meetings = WORK / "reports-sent"
    session(meetings / "2026-10-28_09-00", now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    ended = lambda: [one["exception"]["values"][0]["value"] for one in received]
    came = lambda count: wait_for(None, lambda _: len(received) >= count, 10)
    focused = "return document.activeElement?.id ?? ''"
    key = lambda b, one: ActionChains(b).send_keys(one).perform()

    def opened(language: str, short: str, more: str = "", address: bool = True) -> Window:
        env = {"XDG_STATE_HOME": str(WORK / f"reports-sent-{short}"), "TZ": "UTC"}
        if address:
            env["KITOKEY_REPORTS"] = f"http://{host}/api/1/envelope/"
        return Window(meetings, language, f"reminder = false\n{more}", env=env)

    def refused(browser, kind: str) -> None:
        """An error of the page's, its sentence marked: a report of its own for each kind."""
        browser.execute_script(f"setTimeout(() => Promise.reject(new {kind}('Réunion avec Paul-Scenario')))")

    def offered(browser) -> list | None:
        wait_for(browser, lambda b: b.execute_script(BANNER), 5)
        return browser.execute_script(BANNER)

    for short, language in (("fr", "fr_FR.UTF-8"), ("en", "en_US.UTF-8")):
        said = SAID[short]
        received.clear()
        with opened(language, short) as browser:
            browser.set_window_size(1100, 800)
            refused(browser, "TypeError")
            came(1)
            time.sleep(2)  # a turn of the header, which would bring the banner
            check(f"{short}: a switch never touched, the report leaves by itself and nothing is shown (D265)",
                  ended() == ["TypeError"] and browser.execute_script(BANNER) is None and browser.execute_script(TOAST) is None, [received, browser.execute_script(BANNER)])
            row = privacy(browser)
            check(f"{short}: Settings: the switch on, the host said, the last report sent (D265)",
                  browser.execute_script(SWITCH) == [True, "switch"] and bool(row) and host in row[1] and row[1].endswith(said["row_sent"]), [browser.execute_script(SWITCH), row])
            press(browser, "report-open")
            lines = browser.execute_script(LINES)
            event = received[0] if received else {}
            tags = event.get("tags", {})
            what = [event.get("release"), event.get("contexts", {}).get("os", {}).get("version"), event.get("exception", {}).get("values", [{}])[0].get("type"),
                    tags.get("program"), tags.get("memory_gb"), tags.get("count"), *ended()]
            check(f"{short}: what the server received is what the last report shows, and no sentence (D265)",
                  bool(lines) and all(one and any(one in line for line in lines) for one in what) and "Paul" not in json.dumps(event), [what, lines])
            key(browser, Keys.ESCAPE)
            for width in (1100, 420):
                browser.set_window_size(width, 800)
                for theme in ("light", "dark"):
                    browser.execute_script("document.getElementById('report-settings').scrollIntoView()")
                    shot_themed(browser, f"eu-settings-{width}-{short}-{theme}", theme)
                    found = axe_themed(browser, theme)
                    check(f"{short}, {theme}, {width} px: the sending in Settings, no violation of axe's WCAG 2.2 A and AA rules (D265)", found == [], found)
            browser.set_window_size(1100, 800)
            browser.execute_script("document.getElementById('report-example').focus()")
            key(browser, Keys.ENTER)
            check(f"{short}: the example, opened by Enter, holds every line, with nothing to send nor copy (D265)",
                  len(browser.execute_script(LINES)) == 15 and browser.execute_script("return !document.querySelector('#report-send, #report-copy')"), browser.execute_script(LINES))
            shot_themed(browser, f"eu-example-{short}-light", "light")
            key(browser, Keys.ESCAPE)
            # Off, by the keyboard alone.
            browser.execute_script("document.getElementById('report-auto').focus()")
            key(browser, Keys.SPACE)
            off = wait_for(browser, lambda b: b.execute_script(SWITCH)[0] is False and b.execute_script(focused) == "report-auto", 5)
            check(f"{short}: turned off by Space, the focus kept on the switch (D265)", off, [browser.execute_script(SWITCH), browser.execute_script(focused)])
            browser.execute_script("location.hash = '#/'; document.getElementById('find').focus()")
            refused(browser, "RangeError")
            banner = offered(browser)
            check(f"{short}: off, an error: the banner says what a press sends and to which host, the focus untouched (D265)",
                  banner == [said["title"], said["one"].format(host), said["does"]] and browser.execute_script(focused) == "find", [banner, browser.execute_script(focused)])
            for width in (1100, 420):
                browser.set_window_size(width, 800)
                for theme in ("light", "dark"):
                    shot_themed(browser, f"eu-banner-{width}-{short}-{theme}", theme)
                    with themed(browser, theme):
                        linked = browser.execute_script(LINKED)
                    check(f"{short}, {theme}, {width} px: what is sent reads as a link, in the accent and underlined, at the sentence's edge; the refusal does not (#2011)",
                          linked == [[True, "underline"], True, [False, "none"]], linked)
                    found = axe_themed(browser, theme)
                    check(f"{short}, {theme}, {width} px: the banner, no violation of axe's WCAG 2.2 A and AA rules (D265)", found == [], found)
                shown = browser.execute_script("const at = (id) => document.getElementById(id).getBoundingClientRect(); const [banner, list] = [at('offer-banner'), at('list')];"
                                               " return [banner.width > 0, list.width > 0, document.documentElement.scrollWidth <= innerWidth]")
                check(f"{short}, {width} px: the banner is seen beside the list, and nothing scrolls sideways (D265)", shown == [True, True, True], shown)
            browser.set_window_size(1100, 800)
            browser.execute_script("document.getElementById('offer-see').focus()")
            key(browser, Keys.ENTER)
            wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('dialog.report-dialog:modal')"), 5)
            lines = browser.execute_script(LINES)
            shot_themed(browser, f"eu-offered-{short}-light", "light")
            key(browser, Keys.ESCAPE)
            check(f"{short}: what is sent is shown before the press, and Escape gives the focus back (D265)",
                  any("RangeError" in line for line in lines) and browser.execute_script(focused) == "offer-see", [lines, browser.execute_script(focused)])
            key(browser, Keys.TAB)
            at = browser.execute_script(focused)
            key(browser, Keys.ENTER)
            gone = wait_for(browser, lambda b: b.execute_script(BANNER) is None and b.execute_script(TOAST) == said["refused"], 5)
            check(f"{short}: refused by the keyboard: the banner goes, it says so, and nothing left (D265)",
                  at == "offer-no" and gone and ended() == ["TypeError"], [at, browser.execute_script(TOAST), ended()])
            refused(browser, "TypeError")
            time.sleep(3)
            check(f"{short}: another error of this start: no second banner, nothing left (D265)", browser.execute_script(BANNER) is None and len(received) == 1, [browser.execute_script(BANNER), ended()])
        with opened(language, short, "reports = false\n") as browser:
            browser.set_window_size(1100, 800)
            banner = offered(browser)
            check(f"{short}: started again: the error not offered yet is, with the one refused (D265)", banner == [said["title"], said["many"].format(host), said["does"]] and len(received) == 1, [banner, ended()])
            press(browser, "offer-yes")
            came(3)
            thanked = wait_for(browser, lambda b: b.execute_script(TOAST) == said["on"], 5)
            check(f"{short}: accepted: both leave, and it says how to stop it (D265)", thanked and sorted(ended()[1:]) == ["RangeError", "TypeError"], [browser.execute_script(TOAST), ended()])
            privacy(browser)
            check(f"{short}: accepted: the sending is on again (D265)", browser.execute_script(SWITCH) == [True, "switch"], browser.execute_script(SWITCH))
        with opened(language, short, "reports = false\n") as browser:
            browser.set_window_size(1100, 800)
            hide = "document.querySelector('.frame').style.display = arguments[0]"
            browser.execute_script(hide, "none")  # as under the first run's assistant
            refused(browser, "TypeError")
            time.sleep(3)
            unseen = browser.execute_script(BANNER)
            browser.execute_script(hide, "")
            check(f"{short}: the page not seen, the banner waits for it (D265)", unseen is None and offered(browser) is not None, unseen)
            row = privacy(browser)
            before = len(received)
            press(browser, "report-open")
            press(browser, "report-send")
            done = wait_for(browser, lambda b: b.execute_script(STATUS) == said["sent"], 10)
            check(f"{short}: « Send » sends that report alone, and the switch stays off (D265)",
                  bool(row) and row[1].endswith(said["row_unsent"]) and before == 3 and done and len(received) == 4 and browser.execute_script(SWITCH) == [False, "switch"],
                  [row, before, browser.execute_script(STATUS), len(received), browser.execute_script(SWITCH)])
            shot_themed(browser, f"eu-sent-{short}-light", "light")
            key(browser, Keys.ESCAPE)
            browser.execute_script("location.hash = '#/'")
            refused(browser, "RangeError")
            time.sleep(1)  # reported, before Settings are drawn
            privacy(browser)
            answers[0] = 400
            press(browser, "report-open")
            press(browser, "report-send")
            done = wait_for(browser, lambda b: b.execute_script(STATUS) == said["never"], 10)
            answers[0] = 200
            key(browser, Keys.ESCAPE)
            row = privacy(browser)
            check(f"{short}: a report the server refuses for good: it is said, and the report stays, not sent (D265)",
                  done and len(received) == 5 and bool(row) and row[1].endswith(said["row_unsent"]), [browser.execute_script(STATUS), len(received), row])
    received.clear()
    with opened("fr_FR.UTF-8", "none", "reports = false\n", address=False) as browser:
        refused(browser, "TypeError")
        time.sleep(3)
        row = privacy(browser)
        check("with no address: no banner, no switch, no « Envoyer », and nothing left (D265)",
              browser.execute_script("return !document.querySelector('#offer-banner, #report-auto, #report-example, #report-send')") and received == [] and bool(row) and len(row[2]) == 1, [row, received])
    server.shutdown()


def problem_told(now: dt.datetime) -> None:
    """EV. D269: « Report a problem », in a meeting's « ··· » menu before its deletion: by the keyboard alone, reasons of a closed
    list ticked, what leaves shown as they are, then sent alone, with the automatic sending off; not received, it is kept to
    leave by itself. Nothing of the meeting leaves. With no address, it is not in the menu."""
    print("EV. A problem told of a meeting: the reasons, what leaves, sent alone; not there with no address (D269)")
    received: list[dict] = []
    answers = [200]
    server = relay(received, answers)
    host = f"127.0.0.1:{server.server_port}"
    meetings = WORK / "problem-told"
    meeting = meetings / "2026-10-28_09-00"
    session(meeting, now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    made = "2026-10-28T09:20:00+01:00"
    (meeting / "transcript.jsonl").write_text("".join(json.dumps(line) + "\n" for line in (
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": "Paul-Scenario"},
        {"type": "segment", "speaker": "others", "track": "remote", "voice": None, "start": 0.0, "end": 3.2, "text": "Paul-Scenario parle."},
        {"type": "complete", "made": made})))
    (meeting / "voices.json").write_text(json.dumps({
        "contract": "voices/v1", "hint": 1, "aligned_on": made, "engine": "sherpa-onnx", "model": "model + 3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced",
        "made": made, "told": [{"track": "remote", "start": 0.0, "voice": "1"}]}))
    focused = "return document.activeElement?.id ?? ''"
    key = lambda b, *keys: [ActionChains(b).send_keys(one).perform() for one in keys]

    def opened(language: str, short: str, address: bool = True) -> Window:
        env = {"XDG_STATE_HOME": str(WORK / f"problem-told-{short}"), "TZ": "UTC"}
        if address:
            env["KITOKEY_REPORTS"] = f"http://{host}/api/1/envelope/"
        return Window(meetings, language, "reminder = false\nreports = false\n", env=env)

    def menu(browser) -> list[str]:
        """The meeting's page, its « ··· » menu opened by the keyboard: its items."""
        browser.execute_script(f"location.hash = '#/meeting/{meeting.name}'")
        wait_for(browser, lambda b: b.execute_script("return !!document.getElementById('more-open')?.checkVisibility()"), 10)
        browser.execute_script("document.getElementById('more-open').focus()")
        key(browser, Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script("return document.getElementById('more-menu').checkVisibility()"), 5)
        return browser.execute_script(ITEMS)

    def dialog(browser) -> list[str]:
        """The dialog, opened by the keyboard from the menu."""
        items = menu(browser)
        key(browser, *[Keys.ARROW_DOWN] * items.index("problem-tell"), Keys.ENTER)
        wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('dialog.tell-dialog:modal')"), 5)
        return items

    for short, language in (("fr", "fr_FR.UTF-8"), ("en", "en_US.UTF-8")):
        said = TOLD[short]
        received.clear()
        answers[0] = 200
        with opened(language, short) as browser:
            browser.set_window_size(1100, 800)
            items = dialog(browser)
            named = browser.execute_script(PLAIN + " return plain(document.getElementById('problem-tell').textContent)")
            check(f"{short}: « {said['item']} » is in the meeting's menu, just before its deletion (D269)", items[-2:] == ["problem-tell", "trash-meeting"] and named == said["item"], [items, named])
            lines = browser.execute_script(LINES)
            check(f"{short}: opened, the focus on the first reason, no reason ticked and nothing to send yet (D269)",
                  browser.execute_script(TELLING) == [True, said["none"]] and browser.execute_script(focused) == "tell-reason-0" and not any("told." in line for line in lines),
                  [browser.execute_script(TELLING), browser.execute_script(focused), lines])
            key(browser, Keys.SPACE, Keys.TAB, Keys.TAB, Keys.TAB, Keys.SPACE)
            lines = browser.execute_script(LINES)
            check(f"{short}: two reasons ticked by the keyboard: what leaves shows them, the models that made the meeting, and it can be sent (D269)",
                  browser.execute_script(TELLING) == [False, said["ready"]] and [line for line in lines if "told." in line] == said["reasons"]
                  and all(one in lines for one in [said["kind"], *said["models"]]), [browser.execute_script(TELLING), lines])
            for width in (1100, 420):
                browser.set_window_size(width, 800)
                for theme in ("light", "dark"):
                    shot_themed(browser, f"ev-told-{width}-{short}-{theme}", theme)
                    found = axe_themed(browser, theme)
                    check(f"{short}, {theme}, {width} px: the dialog, no violation of axe's WCAG 2.2 A and AA rules (D269)", found == [], found)
                shown = browser.execute_script("const at = document.querySelector('.tell-dialog').getBoundingClientRect(); const send = document.getElementById('tell-send').getBoundingClientRect();"
                                               " return [at.left >= 0 && at.right <= innerWidth, send.width > 0, document.documentElement.scrollWidth <= innerWidth]")
                check(f"{short}, {width} px: the dialog holds in the window, and nothing scrolls sideways (D269)", shown == [True, True, True], shown)
                seen = browser.execute_script("const read = document.getElementById('report'); const line = [...read.querySelectorAll('li')].find((one) => one.textContent.includes('told.'));"
                                              " return [read.scrollTop, Math.round(read.getBoundingClientRect().bottom - line.getBoundingClientRect().top)]")
                check(f"{short}, {width} px: the first reason ticked is in view in what leaves, unscrolled (D269)", seen[0] == 0 and seen[1] >= 16, seen)
            browser.set_window_size(1100, 800)
            browser.execute_script("document.getElementById('tell-send').focus()")
            key(browser, Keys.ENTER)
            done = wait_for(browser, lambda b: b.execute_script(TOAST) == said["sent"], 10)
            tags = received[0]["tags"] if received else {}
            check(f"{short}: sent: it says so, the dialog goes and the focus is back on « ··· » (D269)",
                  done and len(received) == 1 and browser.execute_script("return !document.querySelector('dialog.tell-dialog')") and browser.execute_script(focused) == "more-open",
                  [browser.execute_script(TOAST), len(received), browser.execute_script(focused)])
            check(f"{short}: the server receives the reasons and the models shown, and nothing of the meeting (D269)",
                  tags.get("reasons") == "told.voices_mixed,told.summary_wrong" and all(any(tags.get(tag, "-") in line for line in lines) for tag in ("model_transcript", "model_voices"))
                  and not {"program", "count", "model", "model_summary"} & set(tags) and not any(mark in json.dumps(received) for mark in ("Paul", "2026-10-28")), received)
            row = privacy(browser)
            check(f"{short}: the automatic sending is still off (D269)", browser.execute_script(SWITCH) == [False, "switch"] and bool(row), [browser.execute_script(SWITCH), row])
            answers[0] = 503
            dialog(browser)
            key(browser, Keys.SPACE)
            browser.execute_script("document.getElementById('tell-send').focus()")
            key(browser, Keys.ENTER)
            later = wait_for(browser, lambda b: b.execute_script(TOAST) == said["later"], 10)
            row = privacy(browser)
            check(f"{short}: not received: it says it will leave by itself, and Settings say not yet (D269)",
                  later and len(received) == 2 and bool(row) and row[1].endswith(said["waits"]), [browser.execute_script(TOAST), len(received), row])
            # The one not received leaves with it: the person asked for both. Another reason: told twice alike in one second
            # they would be one report, refused once.
            answers[0] = 400
            dialog(browser)
            key(browser, Keys.TAB, Keys.SPACE)
            browser.execute_script("document.getElementById('tell-send').focus()")
            key(browser, Keys.ENTER)
            never = wait_for(browser, lambda b: b.execute_script(PLAIN + " return plain(document.getElementById('tell-said').textContent)") == said["never"], 10)
            on = browser.execute_script("return [document.activeElement?.id, !!document.getElementById('tell-send')]")
            # The meeting drawn again under the dialog: the button that opened it is another one.
            browser.execute_script("const more = document.getElementById('more-open'); more.replaceWith(more.cloneNode(true))")
            key(browser, Keys.ESCAPE)
            left = browser.execute_script("return [!!document.querySelector('dialog.tell-dialog'), document.activeElement?.id]")
            check(f"{short}: refused for good: it says so with nothing more to send; closed over a page drawn again, the focus is on its « ··· » (D269)",
                  never and len(received) == 4 and on == ["tell-cancel", False] and left == [False, "more-open"], [never, len(received), on, left])
    received.clear()
    with opened("fr_FR.UTF-8", "none", address=False) as browser:
        items = menu(browser)
        check("with no address: « Signaler un problème » is not in the menu (D269)", items[-1:] == ["trash-meeting"] and "problem-tell" not in items and received == [], [items, received])
    server.shutdown()
