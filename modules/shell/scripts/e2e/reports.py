"""The end-to-end scenarios of the error reports: the last one, in Settings, « Privacy » (D261; the drawings 22 and 23 of
D247), and what is reported of the page (D268)."""
from __future__ import annotations
import contextlib
import datetime as dt
import json
import os
import re
import signal
import time
from pathlib import Path
from selenium.common.exceptions import WebDriverException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_themed, drawn_ring, shot_themed, themed
from e2e.page import dialog_rounded, press
from e2e.report import check
from e2e.standins import WORK
from e2e.window import HTTPError, Window, descendants, instances, session, wait_for


# Two errors, the last seen at the end, with every field a report may hold; its time in universal time, the window's too here.
SEEN = [
    {"time": "2026-12-20T08:00:00Z", "version": "1.0.9", "system": "linux", "program": "kitokey-export", "code": "gone", "count": 1},
    {"time": "2026-12-24T09:12:41Z", "version": "1.1.0", "system": "linux", "system_version": "fedora 45", "memory_gb": 16,
     "program": "kitokey-llm", "code": "fault.memory", "ended": "signal 11", "place": "libggml-vulkan.so+0x1f20", "model": "Qwen3-8B-Q4_K_M",
     "graphics": {"card": "10de:2684", "driver": "nvidia", "version": "580.95"}, "count": 3},
]
READ = {
    "fr": ["Cet ordinateur", "Kitokey 1.1.0", "Système : linux fedora 45", "Mémoire : 16 Go",
           "Le problème", "24 décembre 2026 à 09:12:41", "Type : plantage", "Code : fault.memory", "Programme : kitokey-llm", "Fin : signal 11",
           "Endroit du code : libggml-vulkan.so+0x1f20", "Nombre de fois : 3", "Carte graphique : 10de:2684", "Pilote : nvidia 580.95",
           "Modèle en cours : Qwen3-8B-Q4_K_M"],
    "en": ["This computer", "Kitokey 1.1.0", "System: linux fedora 45", "Memory: 16 GB",
           "The problem", None, "Type: crash", "Code: fault.memory", "Program: kitokey-llm", "Ended with: signal 11",
           "Place in the code: libggml-vulkan.so+0x1f20", "Number of times: 3", "Graphics card: 10de:2684", "Driver: nvidia 580.95",
           "Model in use: Qwen3-8B-Q4_K_M"],
}
SAID = {
    "fr": {"card": "Rapports d’erreur", "none": "Dernier rapport Aucun problème constaté.", "see": "Voir le rapport",
           "hint": "Kitokey n’envoie pas ce rapport. Vous pouvez le copier.", "copied": "Rapport copié.",
           "refused": "La copie n’a pas abouti. Le texte est sélectionné : copiez-le au clavier."},
    "en": {"card": "Error reports", "none": "Last report No problem seen.", "see": "View the report",
           "hint": "Kitokey doesn’t send this report. You can copy it.", "copied": "Report copied.",
           "refused": "The copy didn’t work. The text is selected: copy it with the keyboard."},
}
# The clipboard stood in, never the user's own: kept on the page, or refused.
CLIPBOARD = ("window.__copied = null; const refuse = arguments[0]; Object.defineProperty(navigator, 'clipboard', {configurable: true, value: {"
             " writeText: async (text) => { if (refuse) throw new Error('refused'); window.__copied = text; }}})")
# Spaces alike, as an eye reads them.
PLAIN = "const plain = (text) => text.replace(/\\s+/g, ' ').trim();"
LINES = PLAIN + " return [...document.querySelectorAll('#report h3, #report li')].map((line) => plain(line.textContent))"
ROW = (PLAIN + " const card = document.getElementById('report-settings'); return card && [plain(card.querySelector('h2').textContent),"
       " plain([...card.querySelectorAll('.said > span')].map((one) => one.textContent).join(' ')),"
       " [...card.querySelectorAll('button')].map((one) => one.textContent)]")
STATUS = PLAIN + " const said = document.getElementById('report-said'); return said && [plain(said.textContent), said.dataset.state ?? null, said.getAttribute('role')]"


def named(pid: int) -> str:
    """A process's name, as the system cuts it; none once it is gone."""
    try:
        return Path(f"/proc/{pid}/comm").read_text().strip()
    except OSError:
        return ""


def privacy(browser) -> list:
    """Settings' « Privacy » opened, and what its card of reports says: its title, its row, its buttons."""
    browser.execute_script("location.hash = '#/settings/storage'")
    wait_for(browser, lambda b: b.execute_script("return !!document.getElementById('report-settings')?.checkVisibility()"), 10)
    return browser.execute_script(ROW)


def last_report_read(now: dt.datetime) -> None:
    """EM. D261: Settings, « Privacy », shows the last error seen: its date, then its report in full, by the keyboard alone, and
    what is copied is what is read, line for line; the clipboard refused, the report is selected and it says so. None seen, it
    says that alone. Then Kitokey itself, faulted for real: said at its next start; closed after that, no error more."""
    print("EM. Settings, « Privacy »: the last error report read in full and copied, or that none was seen; Kitokey faulted, said at its next start (D261)")
    meetings = WORK / "last-report"
    session(meetings / "2026-10-28_09-00", now - dt.timedelta(days=1), 10, {"local.wav": 1000})

    def opened(language: str, state: str) -> Window:
        return Window(meetings, language, "reminder = false\n", env={"XDG_STATE_HOME": str(WORK / state), "TZ": "UTC"})

    kept = WORK / "last-report-kept" / "kitokey" / "reports" / "reports.json"
    kept.parent.mkdir(parents=True)
    kept.write_text(json.dumps(SEEN))
    key = lambda b, one: ActionChains(b).send_keys(one).perform()
    focused = "return document.activeElement?.id"
    for short, language in (("fr", "fr_FR.UTF-8"), ("en", "en_US.UTF-8")):
        said = SAID[short]
        with opened(language, "last-report-kept") as browser:
            size = browser.get_window_size()
            browser.set_window_size(1100, 800)
            row = privacy(browser)
            check(f"{short}: « {said['card']} » says when the last problem was, and « {said['see']} » (D261)",
                  bool(row) and row[0] == said["card"] and "24" in row[1] and "2026" in row[1] and "9:12" in row[1] and row[2] == [said["see"]], row)
            if not row or not row[2]:
                continue
            for theme in ("light", "dark"):
                shot_themed(browser, f"em-row-{short}-{theme}", theme)
            browser.execute_script("document.getElementById('report-open').focus({focusVisible: true})")
            key(browser, Keys.ENTER)
            wait_for(browser, lambda b: b.execute_script("return !!document.querySelector('dialog.report-dialog:modal')"), 5)
            lines = browser.execute_script(LINES)
            due = [line or lines[at] for at, line in enumerate(READ[short])] if len(lines) == len(READ[short]) else READ[short]
            check(f"{short}: Enter opens the last report, every field on a line of its own, the one before it nowhere (D261)",
                  lines == due and all(part in lines[5] for part in ("24", "2026", "9:12:41")), lines)
            first = browser.execute_script(STATUS)
            check(f"{short}: opened on its button to close; it says that nothing is sent (D261)",
                  browser.execute_script(focused) == "report-close" and first == [said["hint"], None, "status"], [browser.execute_script(focused), first])
            browser.execute_script("document.querySelector('dialog.report-dialog').id = 'report-dialog'")
            dialog_rounded(browser, "report-dialog", ["report", "report-close", "report-copy"], f"{short}, the last report")
            for width in (1100, 420):
                browser.set_window_size(width, 800)
                for theme in ("light", "dark"):
                    browser.execute_script("document.getElementById('report-close').focus({focusVisible: true})")
                    shot_themed(browser, f"em-report-{width}-{short}-{theme}", theme)
                    found = axe_themed(browser, theme)
                    check(f"{short}, {theme}, {width} px: the report, no violation of axe's WCAG 2.2 A and AA rules (D261)", found == [], found)
            browser.set_window_size(1100, 800)
            browser.execute_script(CLIPBOARD, False)
            browser.execute_script("document.getElementById('report-copy').focus()")
            key(browser, Keys.ENTER)
            wait_for(browser, lambda b: b.execute_script(STATUS)[1] == "done", 5)
            text = browser.execute_script("return window.__copied") or ""
            check(f"{short}: copied, it holds what is read, line for line, and « {said['copied']} » (D261)",
                  [" ".join(line.split()) for line in text.splitlines() if line] == lines and browser.execute_script(STATUS)[:2] == [said["copied"], "done"],
                  [text, browser.execute_script(STATUS)])
            shot_themed(browser, f"em-copied-{short}-light", "light")
            browser.execute_script(CLIPBOARD, True)
            press(browser, "report-copy")
            wait_for(browser, lambda b: b.execute_script(STATUS)[1] == "failed", 5)
            selected = browser.execute_script("return [getSelection().toString(), document.activeElement.id]")
            check(f"{short}: the clipboard refused, the whole report is selected, the focus in it, and it says what to do (D261)",
                  browser.execute_script(STATUS)[:2] == [said["refused"], "failed"] and selected[1] == "report"
                  and [" ".join(line.split()) for line in selected[0].splitlines() if line.strip()] == lines, [browser.execute_script(STATUS), selected])
            for theme in ("light", "dark"):
                shot_themed(browser, f"em-refused-{short}-{theme}", theme)
                with themed(browser, theme):
                    ring = drawn_ring(browser)
                check(f"{short}, {theme}: the report focused, its ring as drawn 3:1 at least against both its neighbours (D261; WCAG 1.4.11)",
                      ring.get("on_inside", 0) >= 3 and ring.get("on_outside", 0) >= 3, ring)
            key(browser, Keys.ESCAPE)
            closed = wait_for(browser, lambda b: not b.find_elements(By.CSS_SELECTOR, "dialog.report-dialog"), 5)
            check(f"{short}: Escape closes it, the focus back on « {said['see']} » (WAI-ARIA APG)",
                  closed and browser.execute_script(focused) == "report-open", browser.execute_script(focused))
            browser.set_window_size(size["width"], size["height"])
        with opened(language, f"last-report-none-{short}") as browser:
            row = privacy(browser)
            check(f"{short}: no error seen, it says that alone, with no button (D261)", row == [said["card"], said["none"], []], row)
            for theme in ("light", "dark"):
                shot_themed(browser, f"em-none-{short}-{theme}", theme)

    # Kitokey itself, stopped by a signal its own program is sent, as a wrong address sends it.
    state = WORK / "last-report-faulted" / "kitokey" / "reports" / "reports.json"
    errors = lambda: [[one["program"], one["code"], one.get("ended"), one["count"]] for one in json.loads(state.read_text())] if state.exists() else []
    try:
        with opened("fr_FR.UTF-8", "last-report-faulted") as browser:
            before, ours = errors(), instances()
            asked = 0
            # A signal sent does not come back as a wrong address does: once said, it is sent again for what is left to end of it.
            while instances() and asked < 5:
                for pid in ours:
                    with contextlib.suppress(ProcessLookupError):
                        os.kill(pid, signal.SIGSEGV)
                asked += 1
                wait_for(None, lambda _: not instances(), 1)
            gone = not instances()
            print(f"    (SIGSEGV sent {asked} time(s))")
            check("Kitokey faults: it ends, and nothing was said before (D261)", bool(ours) and gone and before == [], [ours, gone, before])
    except WebDriverException:
        pass
    fault = [["kitokey", "fault.memory", "signal 11", 1]]
    with opened("fr_FR.UTF-8", "last-report-faulted") as browser:
        row = privacy(browser)
        check("its next start says so: one report, in Settings (D261)", errors() == fault and bool(row) and row[2] == [SAID["fr"]["see"]], [errors(), row])
    with opened("fr_FR.UTF-8", "last-report-faulted") as browser:
        privacy(browser)
        check("closed after that, then started again: no error more (D261)", errors() == fault, errors())


def page_lost_drawn_again(now: dt.datetime) -> None:
    """ER. D268: an error the page throws, then a promise it leaves refused, make reports of the file and the line, never
    the sentence. A window that answers no more is said frozen, once, and nothing is stopped. The page's process lost, the report says the engine and the reason the system gives, and the page is
    drawn again without a gesture; Settings then shows that report."""
    print("ER. An error of the page's, then its process lost: reported, never its sentence, and the page drawn again (D268)")
    meetings, state = WORK / "page-lost", WORK / "page-lost-state"
    session(meetings / "2026-10-28_09-00", now - dt.timedelta(days=1), 10, {"local.wav": 1000})
    file = state / "kitokey" / "reports" / "reports.json"
    kept = lambda: json.loads(file.read_text()) if file.exists() else []
    said = lambda: [[one["program"], one["code"], one.get("ended"), one.get("place"), one["count"]] for one in kept()]
    pages = lambda: [pid for kitokey in instances() for pid in descendants(kitokey) if named(pid) == "WebKitWebProces"]

    def opened() -> Window:
        return Window(meetings, "fr_FR.UTF-8", "reminder = false\n", env={"XDG_STATE_HOME": str(state), "TZ": "UTC"})

    try:
        with opened() as browser:
            # Thrown by the page's own code: a function of its own, given what it cannot read.
            browser.execute_script("setTimeout(() => reportParts(null, {locale: 'fr'}))")
            wait_for(None, lambda _: len(said()) == 1, 10)
            thrown = said()
            check("an error of the page's is one report: its file and its line (D268)",
                  len(thrown) == 1 and thrown[0][:3] == ["kitokey", "page.failed", "TypeError"]
                  and re.fullmatch(r"reports\.js:\d+", thrown[0][3] or "") is not None, thrown)
            # Refused in the page's own code, which nobody waits for.
            browser.execute_script("setTimeout(() => { Promise.resolve(null).then(weekOf); })")
            wait_for(None, lambda _: len(said()) == 2, 10)
            refused = said()[1:]
            check("a promise refused is one too: its file and its line (D268)",
                  len(refused) == 1 and refused[0][:3] == ["kitokey", "page.failed", "TypeError"]
                  and re.fullmatch(r"page\.js:\d+", refused[0][3] or "") is not None, refused)
            browser.execute_script("setTimeout(() => Promise.reject(new RangeError('Réunion avec Paul-Scenario')))")
            wait_for(None, lambda _: len(said()) == 3, 10)
            check("a sentence an error carries is never kept (D268)",
                  [one[1:3] for one in said()][2:] == [["page.failed", "RangeError"]] and "Paul" not in file.read_text(), said())
            frozen = lambda: [one for one in said() if one[1] == "window.frozen"]
            before, held = pages(), time.monotonic()
            try:
                for pid in before:
                    os.kill(pid, signal.SIGSTOP)
                # A minute with no answer (`ANSWERS`), looked at every ten seconds.
                wait_for(None, lambda _: frozen(), 100)
                held = time.monotonic() - held
                once = frozen()
            finally:
                for pid in before:
                    with contextlib.suppress(ProcessLookupError):
                        os.kill(pid, signal.SIGCONT)
            check("a window that answers no more: one report, after its minute and not before (D268)",
                  before != [] and once == [["kitokey", "window.frozen", None, None, 1]] and held >= 60, [before, held, said()])
            time.sleep(12)  # one more question, answered
            check("nothing is stopped for it: the same page answers again, and nothing more is said (D268)",
                  pages() == before and browser.execute_script("return document.readyState") == "complete" and frozen() == once,
                  [before, pages(), said()])
            for pid in before:
                os.kill(pid, signal.SIGKILL)  # as the system does when memory runs out; the engine may catch a SIGSEGV sent
            drawn = wait_for(None, lambda _: pages() and not set(pages()) & set(before), 20)
            lost = [one for one in said() if one[1] == "page.lost"]
            check("the page's process lost: one report, the engine and the system's reason, and the page is drawn again (D268)",
                  before != [] and bool(drawn) and lost == [["kitokey", "page.lost", "webkitgtk crashed", None, 1]], [before, pages(), said()])
            check("Kitokey itself goes on (D268)", instances() != [], instances())
    except (WebDriverException, HTTPError) as error:
        # The driver's session is the lost page's: what it says after is no answer of Kitokey's.
        print(f"    (the driver, its page lost: {type(error).__name__})")
    with opened() as browser:
        row = privacy(browser)
        check("started again, Settings show the last of them, and nothing more was kept (D268)",
              bool(row) and row[2] == [SAID["fr"]["see"]] and [one[1] for one in said()] == ["page.failed"] * 3 + ["window.frozen", "page.lost"],
              [row, said()])
