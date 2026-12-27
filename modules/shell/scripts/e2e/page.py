"""The window's e2e: page (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import re
import subprocess
import time
from pathlib import Path
from selenium.common.exceptions import ElementClickInterceptedException, ElementNotInteractableException, StaleElementReferenceException
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from selenium.webdriver.support.expected_conditions import staleness_of
from selenium.webdriver.support.select import Select
from selenium.webdriver.support.wait import WebDriverWait
from e2e.look import TOKEN_COLOUR
from e2e.report import check
from e2e.standins import ELSEWHERE, FACE
from e2e.window import wait_for


MONTHS_FR = "janvier février mars avril mai juin juillet août septembre octobre novembre décembre".split()


# A theme token's colour as the page resolves it (#1717): `token('--line')`, or inside an element, where a token may be
# set again (`token('--color-private', pill)`). Put before a script that calls it.
# The recording bar's window less the room around its pill for the shadow (D230, `BAR_ROOM`), read from the page's
# padding: what D90's 440 × 48 measures. Any other window has no such padding: there, its inner size.
BAR_W = ("(innerWidth - parseFloat(getComputedStyle(document.body).paddingLeft)"
         " - parseFloat(getComputedStyle(document.body).paddingRight))")


BAR_H = ("(innerHeight - parseFloat(getComputedStyle(document.body).paddingTop)"
         " - parseFloat(getComputedStyle(document.body).paddingBottom))")
# A field's placeholder whole in it (D125, D289): its text measured in the field's own font against the room
# inside its padding, and the field's own scroll. The bar asks 12 px to spare at its one width, 440, as macOS's
# and Windows' faces are wider or narrower than this one (the coordinator, 2026-11-29).
PLACEHOLDER_FITS = ("const a = document.getElementById(arguments[0]); const s = getComputedStyle(a);"
                    "const c = document.createElement('canvas').getContext('2d'); c.font = `${s.fontStyle} ${s.fontWeight} ${s.fontSize} ${s.fontFamily}`;"
                    "const room = a.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight);"
                    "return {text: a.placeholder, needs: Math.ceil(c.measureText(a.placeholder).width), room: Math.floor(room),"
                    " scroll: [a.scrollWidth, a.clientWidth], width: " + BAR_W + ","
                    " others: (arguments[1] || []).map((t) => [t, Math.floor(room) - Math.ceil(c.measureText(t).width)])}")


def technical(said: str) -> list[str]:
    """tests/words.rs's `technical`, on a drawn text: an address, a port, a domain, an engine's name."""
    lower = said.lower()
    found = []
    if re.search(r"\d+\.\d+\.\d+\.\d+", lower):
        found.append("address")
    if re.search(r":\d{2,5}(?![\w])", lower):
        found.append("port")
    if re.search(r"\.(co|com|ai)(?![\w])", lower):
        found.append("domain")
    if any(name in lower for name in ("ollama", "qwen", "whisper", "mistral", "ggml", "gguf")):
        found.append("engine")
    return found


def face_plain(browser, root: str, name: str) -> None:
    """D145: no technical word on the face drawn under `root`."""
    said = browser.execute_script(FACE, root)
    wrong = [text for text in said or [] if technical(text)]
    check(f"{name}: no host, port, domain or engine's name in a button, a state or a card (D145)", said is not None and not wrong, wrong or said)


def pane_lead(browser) -> list[str]:
    """D206: the pane's own primary actions shown, by id or words."""
    return browser.execute_script("return [...document.getElementById('pane').querySelectorAll('.button.primary')]"
                                  ".filter((b) => b.checkVisibility()).map((b) => b.id || b.textContent.trim())")


def show_tab(browser, key: str) -> None:
    """The meeting's tab — "minutes" or "transcript" — chosen when the page draws them as tabs (D121 4b, under
    1400 px) and it is not chosen yet; nothing done otherwise: idempotent, side by side or already shown."""
    tab = f"meeting-tabs-tab-{key}"
    # Read and pressed afresh, never through an element held: the page draws itself again when the shell writes one of
    # its files, and a tab found a moment before is gone (#1412).
    unchosen = ("const t = document.getElementById(arguments[0]);"
                " return !!t && t.getClientRects().length > 0 && t.getAttribute('aria-selected') !== 'true'")
    if browser.execute_script(unchosen, tab):
        press(browser, tab)
        wait_for(browser, lambda b: b.find_element(By.ID, tab).get_attribute("aria-selected") == "true", 5)


# The key of the meeting's tab that holds an element, when that tab is not the one shown (D121 4b); else null.
TAB_OF = ("const e = document.getElementById(arguments[0]); const p = e?.closest('#meeting [role=tabpanel][hidden]');"
          " return p ? document.getElementById(p.getAttribute('aria-labelledby'))?.dataset.key ?? null : null")


def tab_for(browser, element_id: str) -> None:
    """The meeting's tab holding a control chosen first, as a person would before reaching it (D121 4b)."""
    key = browser.execute_script(TAB_OF, element_id)
    if key:
        show_tab(browser, key)


def choose(browser, element_id: str, value: str) -> None:
    """A choice in a list of the page as it is: drawn again under the driver — a choice just
    saved draws it anew —, the list is found afresh."""
    tab_for(browser, element_id)
    for _ in range(5):
        try:
            Select(browser.find_element(By.ID, element_id)).select_by_value(value)
            return
        except StaleElementReferenceException:
            time.sleep(0.2)
    Select(browser.find_element(By.ID, element_id)).select_by_value(value)


def typed(browser, element_id: str, text: str) -> bool:
    """Text typed in a field of the page once it is drawn, shown and enabled — a choice just made
    draws its fields anew, and one not yet there cannot take the focus (#901). A field that never
    comes is a FAIL naming it and what was there — absent, hidden or disabled —, nothing typed, never
    an exception that stops the shard (#907): False, for its caller to stop where nothing could hold."""
    tab_for(browser, element_id)
    ready = lambda b: any(f.is_displayed() and f.is_enabled() for f in b.find_elements(By.ID, element_id))
    if not wait_for(browser, ready, 10):
        seen = browser.execute_script(
            "const f = document.getElementById(arguments[0]);"
            " return f ? {shown: f.getClientRects().length > 0, disabled: f.disabled} : 'absent'", element_id)
        check(f"the field « {element_id} » comes, shown and enabled, to be typed in", False, seen)
        return False
    browser.find_element(By.ID, element_id).send_keys(text)
    return True


# What a step's service form said last: « Vérifier et enregistrer »'s refusal, or nothing.
SERVICE_SAID = "return document.getElementById(`${arguments[0]}-service-said`)?.textContent ?? ''"


def own_server(browser, step: str, address: str, model: str) -> None:
    """A server of one's own typed in `step`'s service form — the transcription's, the voices' or the minutes' —, over what
    was there: its address and its model. The one place that knows where the form asks them."""
    if browser.find_element(By.ID, f"{step}-advanced").get_attribute("aria-expanded") != "true":
        press(browser, f"{step}-advanced")
    wait_for(browser, lambda b: b.find_element(By.ID, f"{step}-provider").is_displayed(), 5)
    for field, text in (("provider", address), ("model", model)):
        browser.execute_script("const f = document.getElementById(arguments[0]); f.value = ''; f.dispatchEvent(new Event('input', {bubbles: true}))", f"{step}-{field}")
        browser.find_element(By.ID, f"{step}-{field}").send_keys(text)


def redrawn(browser, element_id: str) -> bool:
    """The page drawn anew with no gesture — a model come, the window back do it —, and `element_id` with it."""
    browser.execute_script("window.__old = document.getElementById(arguments[0]); refresh()", element_id)
    return wait_for(browser, lambda b: b.execute_script("return !window.__old.isConnected && !!document.getElementById(arguments[0])", element_id), 5)


def service_checked(browser, step: str) -> str:
    """« Vérifier et enregistrer » pressed in `step`'s service form, its end awaited: what the form then says, "" once
    what it shows is saved and Settings are drawn anew."""
    browser.execute_script("window.__checked = document.getElementById(arguments[0])", f"{step}-check")
    press(browser, f"{step}-check")
    over = ("const b = document.getElementById(`${arguments[0]}-check`), said = document.getElementById(`${arguments[0]}-service-said`);"
            " return !!b && b.getAttribute('aria-disabled') !== 'true' && (said.textContent !== '' || b !== window.__checked)")
    if not wait_for(browser, lambda b: b.execute_script(over, step), 20):
        return f"still asking after 20 s: {browser.execute_script(SERVICE_SAID, step)!r}"
    return browser.execute_script(SERVICE_SAID, step)


def chosen(browser, element_id: str, value: str) -> None:
    """A list's value chosen on the list as drawn now: a choice saved draws Settings anew, and the list
    found a moment before is gone (#922). Not chosen within 10 s, a FAIL names it."""
    tab_for(browser, element_id)
    def choose(b) -> bool:
        try:
            Select(b.find_element(By.ID, element_id)).select_by_value(value)
            return True
        except ElementNotInteractableException:
            return False
    if not wait_for(browser, choose, 10):
        check(f"#{element_id}: « {value} » chosen", False, f"#{element_id} offered no « {value} » to choose for 10 s")


# What stands at an element's middle when it is not the element itself, cut to 160 characters; null when it is.
COVERED = ("const i = document.getElementById(arguments[0]); if (!i) return 'no element'; const r = i.getBoundingClientRect();"
           " const e = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2); return i.contains(e) ? null : (e?.outerHTML ?? 'nothing').slice(0, 160)")


def readings_held(browser, command: str, answered: bool = False) -> None:
    """The page's own `command` asked of the shell, held from now until `readings_released`: a race made certain (#906) —
    before the shell reads, or, `answered`, once it has, its answer alone held, `window.__answered` then true.
    The shell is still reached by a check through `window.__real`."""
    browser.execute_script(
        "if (!window.__real) { const t = window.__TAURI__, core = t.core, real = core.invoke.bind(core);"
        " const held = Object.assign(Object.create(Object.getPrototypeOf(core)), core, {invoke: (c, a, o) =>"
        " c !== window.__holding || !window.__hold ? real(c, a, o) : !window.__late ? window.__hold.then(() => real(c, a, o))"
        " : ((hold) => real(c, a, o).then((got) => { window.__answered = true; return hold.then(() => got); }))(window.__hold)});"
        " const top = Object.assign({}, t, {core: held}); try { window.__TAURI__ = top; } catch (x) {}"
        " if (window.__TAURI__ !== top) Object.defineProperty(window, '__TAURI__', {configurable: true, writable: true, value: top});"
        " window.__real = real; }"
        " window.__holding = arguments[0]; window.__late = arguments[1]; window.__answered = false;"
        " window.__hold = new Promise((r) => { window.__release = r; });", command, answered)


def readings_released(browser) -> None:
    browser.execute_script("window.__release(); window.__hold = null")


def drawn_under(browser, act) -> None:
    """The page drawn again with `act` done between its reading and its drawing (#1842): the reading's answer held,
    `act`, then let through."""
    readings_held(browser, "opened", answered=True)
    browser.execute_script("window.drawnUnder = false; refresh().then(() => { window.drawnUnder = true; })")
    wait_for(browser, lambda b: b.execute_script("return window.__answered"), 5)
    act()
    readings_released(browser)
    wait_for(browser, lambda b: b.execute_script("return window.drawnUnder"), 5)


def press(browser, element_id: str) -> None:
    """A click on the page as it is: drawn again under the driver, the element is found afresh;
    found before it can be clicked — shown, laid out — it is clicked a moment later (#510). Still covered
    after the last try, a FAIL says what covered it, and the scenario goes on (#1402)."""
    tab_for(browser, element_id)
    # A segmented control's radio is clicked as a person does, on its label: the radio itself is not drawn (D149).
    clicked = (By.CSS_SELECTOR, f".seg > label:has(> #{element_id}), #{element_id}")
    for _ in range(10):
        try:
            browser.find_element(*clicked).click()
            return
        except (StaleElementReferenceException, ElementNotInteractableException, ElementClickInterceptedException):
            time.sleep(0.2)
    try:
        browser.find_element(*clicked).click()
    except ElementClickInterceptedException:
        # WebKitGTK's driver names nothing (`Message: ;`): the page says what took the click.
        check(f"« {element_id} » pressed, not covered", False, browser.execute_script(COVERED, element_id))


def dialog_rounded(browser, dialog: str, controls: list[str], what: str) -> None:
    """An open modal dialog by Tab, then by Shift+Tab, from its first control: each of `controls` in turn, then the first
    again, never the <dialog> itself nor the page under it (WAI-ARIA APG, Dialog (Modal); WCAG 2.4.3). A control is said
    by its id, or its type and its rank among its own kind; a date's own fields are one control."""
    at = ("const d = document.getElementById(arguments[0]), e = document.activeElement; if (e === d) return 'the dialog itself';"
          " if (!d?.contains(e)) return `out of the dialog: ${e?.id || e?.tagName}`;"
          " return e.id || `${e.type ?? e.tagName} ${[...d.querySelectorAll(e.tagName)].filter((o) => o.type === e.type).indexOf(e) + 1}`")
    for back in (False, True):
        browser.execute_script("document.getElementById(arguments[0]).querySelector(FOCUSABLE).focus()", dialog)
        reached = [browser.execute_script(at, dialog)]
        for _ in range(3 * len(controls) + 6):
            keys = ActionChains(browser)
            (keys.key_down(Keys.SHIFT).send_keys(Keys.TAB).key_up(Keys.SHIFT) if back else keys.send_keys(Keys.TAB)).perform()
            stop = browser.execute_script(at, dialog)
            if stop != reached[-1]:
                reached.append(stop)
            if stop == controls[0]:
                break
        due = controls if len(controls) == 1 else [controls[0], *(reversed(controls[1:]) if back else controls[1:]), controls[0]]
        check(f"{what}: {'Shift+Tab' if back else 'Tab'} goes round its controls, never on the dialog itself (APG, WCAG 2.4.3)", reached == due, reached)


# Keys a keyboard sends, through the compositor (Mutter's RemoteDesktop, as headless.sh makes the session's
# keyboard), not WebDriver's: WebKitGTK matches `:focus-visible` differently for each (#1313).
REAL_KEYS = (
    "import sys, time\nfrom gi.repository import Gio, GLib\nbus = Gio.bus_get_sync(Gio.BusType.SESSION)\n"
    "def call(path, interface, method, args=None, reply=None):\n"
    "    return bus.call_sync('org.gnome.Mutter.RemoteDesktop', path, interface, method, args, reply, Gio.DBusCallFlags.NONE, -1, None)\n"
    "s = call('/org/gnome/Mutter/RemoteDesktop', 'org.gnome.Mutter.RemoteDesktop', 'CreateSession', None, GLib.VariantType('(o)'))[0]\n"
    "call(s, 'org.gnome.Mutter.RemoteDesktop.Session', 'Start')\n"
    "for sym in sys.argv[1:]:\n"
    "    for down in (True, False):\n"
    "        call(s, 'org.gnome.Mutter.RemoteDesktop.Session', 'NotifyKeyboardKeysym', GLib.Variant('(ub)', (int(sym, 16), down)))\n"
    "        time.sleep(0.05)\n"
    "    time.sleep(0.3)\n"
    "call(s, 'org.gnome.Mutter.RemoteDesktop.Session', 'Stop')\n"
)


def real_keys(*keysyms: str) -> bool:
    """Each X keysym (hex: ff53 is →, ff51 ←, ff09 Tab) pressed and released as a keyboard does; True once sent."""
    # The system's Python, where PyGObject is (headless.sh's own reason).
    return subprocess.run(["/usr/bin/python3", "-c", REAL_KEYS, *keysyms], capture_output=True, text=True, timeout=20).returncode == 0


# D120, criterion 4: a success is said by the window's one toast, `#toast` (a status), for 5 s, never in place.
# What it says and for how long is timed by the page itself, from the words shown to the words gone (#634).
TOAST_WATCH = """
window.toasted = [];
window.toastWatch?.disconnect();
window.toastWatch = new MutationObserver(() => {
  const t = document.getElementById('toast');
  const said = t && t.getClientRects().length && getComputedStyle(t).visibility !== 'hidden' ? t.textContent.trim() : '';
  const last = window.toasted[window.toasted.length - 1];
  if (said && (!last || last.gone !== undefined || last.said !== said)) window.toasted.push({ said, shown: performance.now() });
  else if (!said && last && last.gone === undefined) last.gone = performance.now();
});
window.toastWatch.observe(document.body, { childList: true, subtree: true, characterData: true, attributes: true });"""


def toast_now(browser) -> list:
    """The toast as it is: its role, its words, shown or not, and inside the window or not (no toast: none of them)."""
    return browser.execute_script(
        "const t = document.getElementById('toast'); if (!t) return [null, '', false, false]; const r = t.getBoundingClientRect();"
        " const shown = !!t.getClientRects().length && getComputedStyle(t).visibility !== 'hidden';"
        " return [t.getAttribute('role'), t.textContent.trim(), shown, shown && r.left >= 0 && r.top >= 0 && r.right <= innerWidth && r.bottom <= innerHeight]")


def toast_said(browser) -> list:
    """Each thing the toast said since TOAST_WATCH, with how long it was shown in ms (None while shown)."""
    return browser.execute_script("return (window.toasted ?? []).map((t) => [t.said, t.gone === undefined ? null : Math.round(t.gone - t.shown)])")


def said_in_place(browser, words: str) -> list:
    """Where else than the toast the page says these words: an inline note, which criterion 4 removes."""
    return browser.execute_script(
        "return [...document.querySelectorAll('body *')].filter((e) => !e.closest('#toast, .gallery') && e.children.length === 0"
        " && e.textContent.trim() === arguments[0] && e.getClientRects().length).map((e) => e.id || e.className)", words)


def free(browser, element_id: str, case: str) -> None:
    """A Tester's button offered again before the next case's click: a click on it disabled is
    lost without an error, its code never asked, the last sentence read again (#799). Busy, it says so by
    aria-disabled."""
    if not wait_for(browser, lambda b: b.find_element(By.ID, element_id).is_enabled()
                    and b.find_element(By.ID, element_id).get_attribute("aria-disabled") != "true", 10):
        check(f"Tester still busy before {case}", False, f"#{element_id} disabled for 10 s")


# Each click a button of the page took, counted by its id: a disabled one takes none.
CLICKS_COUNTED = """if (!window.e2eClicks) {
  window.e2eClicks = {};
  document.addEventListener("click", (event) => {
    const id = event.target.closest("button")?.id;
    if (id) window.e2eClicks[id] = (window.e2eClicks[id] ?? 0) + 1;
  }, true);
}
return window.e2eClicks[arguments[0]] ?? 0;"""


def tester_click(browser, element_id: str, case: str) -> None:
    """A click on Tester confirmed taken — its handler starts a test at once —, made once more if
    lost; lost twice, a named failure (#799). Not the "testing" sentence: a test of the fake
    program ends before a poll would read it."""
    for _ in range(2):
        before = browser.execute_script(CLICKS_COUNTED, element_id)
        press(browser, element_id)
        if wait_for(browser, lambda b: b.execute_script(CLICKS_COUNTED, element_id) > before, 1):
            return
    check(f"Tester never started for {case}", False, f"#{element_id} clicked twice, no click taken")


def advanced_unfolded(browser):
    """Settings' « Avancé », folded at the bottom of « Général » (D95), unfolded; its developer switch."""
    if browser.find_element(By.ID, "general-advanced").get_attribute("aria-expanded") != "true":
        press(browser, "general-advanced")
    return browser.find_element(By.ID, "developer")


def context_opened(browser):
    """A meeting's context, opened from its settings row when it is closed (D89)."""
    toggle = browser.find_element(By.ID, "context-toggle")
    if toggle.get_attribute("aria-expanded") != "true":
        toggle.click()
    return browser.find_element(By.ID, "context-text")


# « Refaire… »'s dialog (D225): Settings' two cards by their place, `here` and `online`; the one checked, the one marked
# « Par défaut », the model and the button each says; what it says beside, its actions, and any field typed in.
REDO_DIALOG = """const d = document.querySelector('dialog.redo-dialog[open]'); if (!d) return null;
    const text = (e) => (e ? e.textContent.replace(/\\s+/g, ' ').trim() : null);
    const cards = Object.fromEntries([...d.querySelectorAll('.engine-card')].map((c) => [c.dataset.where, c]));
    const each = (read) => Object.fromEntries(Object.entries(cards).map(([where, card]) => [where, read(card)]));
    const where = (selector) => Object.keys(cards).filter((key) => cards[key].querySelector(selector));
    return { title: text(d.querySelector('h2')), engine: text(d.querySelector('#redo-engine-title')), places: Object.keys(cards),
      names: each((c) => text(c.querySelector('.name'))), says: each((c) => text(c.querySelector('.where'))), states: each((c) => c.dataset.state),
      models: each((c) => text(c.querySelector('.model b'))), buttons: each((c) => text(c.querySelector('button'))),
      free: where('input:enabled'), checked: where('input:checked')[0] ?? null, marked: where('.default'),
      typed: d.querySelectorAll('input:not([type=radio]), textarea').length, said: document.getElementById('redo-dialog-models-said')?.textContent ?? null,
      notes: [...d.querySelectorAll(':scope > .says, :scope > .note')].filter((n) => !n.hidden).map(text),
      go: [...d.querySelectorAll('.actions button')].map(text) };"""


# The meeting shown is drawn with what the shell has made, and nothing is being made: no redraw is owed to it.
PAGE_SETTLED = (
    "const done = arguments[0], s = document.getElementById('minutes-state'), t = document.getElementById('transcript-state');"
    " if (document.getElementById('meeting').hidden || !s || !decodeURIComponent(location.hash).endsWith('/' + s.dataset.name)) return done(false);"
    " window.__TAURI__.core.invoke('makings').then((m) => done(m.minutes === null && m.transcript === null"
    " && String(m.made[s.dataset.name] ?? 0) === s.dataset.made"
    " && (!t || String(m.transcripts_made[s.dataset.name] ?? 0) === t.dataset.made)), () => done(false));")


def redo_id(step: str) -> str:
    """A card's « Refaire… » (D160): the summary's for "minutes", the transcript's for "transcription" or "transcript"."""
    return "minutes-redo" if step == "minutes" else "transcript-redo"


def redo_open(browser, step: str):
    """A card's « Refaire… » (D160) for a step — "minutes" or "transcription" —, its dialog awaited: what it shows
    (REDO_DIALOG), or None when it does not open."""
    if browser.execute_script(REDO_DIALOG) is not None:
        return browser.execute_script(REDO_DIALOG)
    button = redo_id(step)
    if not wait_for(browser, lambda b: b.find_elements(By.ID, button), 10):
        return None
    # The page settled first: nothing being made, and its cards drawn with what the shell has made. Otherwise
    # the page draws itself again (window.js, `moved`) under the press (sam's run of #1342 at c623057).
    wait_for(browser, lambda b: b.execute_async_script(PAGE_SETTLED), 15)
    press(browser, button)
    if not wait_for(browser, lambda b: b.execute_script(REDO_DIALOG), 5):
        return None
    return browser.execute_script(REDO_DIALOG)


def kept_versions(meeting: Path, stem: str) -> list:
    """The texts of a meeting's kept versions of `stem` — "minutes" or "transcript" — on disk, sorted: those of its
    `versions/` (D189), and an older meeting's `*-previous` file (D113)."""
    extension = "md" if stem == "minutes" else "jsonl"
    files = sorted((meeting / "versions").glob(f"{stem}-*.{extension}")) + [meeting / f"{stem}-previous.{extension}"]
    return sorted(path.read_text() for path in files if path.is_file())


def version_back(browser, step: str, place: int = 0) -> None:
    """A card's « Versions » opened, its kept version of a step at `place`, 0 the newest, made current (D160, D121 4a, D189)."""
    wait_for(browser, lambda b: b.find_elements(By.ID, f"{step}-versions"), 3)
    press(browser, f"{step}-versions")
    wait_for(browser, lambda b: b.find_elements(By.ID, f"{step}-made-current-{place}"), 3)
    press(browser, f"{step}-made-current-{place}")


def model_used(browser, change: str, model: str) -> None:
    """A « Changer de modèle » pressed, by its button's id, then a model used, by its id — a file's name, a service's model."""
    press(browser, change)
    listed = ("return [...document.querySelectorAll('dialog.model-choice[open] input')].map((i) => i.value)")
    wait_for(browser, lambda b: b.execute_script(listed), 10)
    if model not in browser.execute_script(listed):
        press(browser, "model-choice-others")
    browser.execute_script("[...document.querySelectorAll('dialog.model-choice[open] input')].find((i) => i.value === arguments[0]).click()", model)
    press(browser, "model-choice-use")
    wait_for(browser, lambda b: not b.find_elements(By.CSS_SELECTOR, "dialog.model-choice"), 3)


def redo_choose(browser, place: str, model: str | None = None) -> None:
    """A place's card, `here` or `online`, checked in Refaire's dialog; `model`: chosen first by « Changer de modèle »."""
    if model is not None:
        model_used(browser, f"redo-{place}-change", model)
    browser.execute_script("document.getElementById(arguments[0]).click()", f"redo-engine-{place}")


def redo_closed(browser) -> bool:
    """Refaire's dialog gone."""
    return bool(wait_for(browser, lambda b: b.execute_script(REDO_DIALOG) is None, 5))


def redo_warned(browser, accept: bool) -> dict | None:
    """The warning before a meeting is first sent to a service (D250), awaited, read, then accepted or declined: its title,
    its paragraphs, its buttons and which has the focus; None when it does not come."""
    warning = "const d = document.getElementById('ask-title')?.closest('dialog[open]')"
    if not wait_for(browser, lambda b: b.execute_script(f"{warning}; return !!d"), 5):
        return None
    read = browser.execute_script(
        f"{warning}; const no = d.querySelector('[data-role=cancel]'), yes = no.nextElementSibling;"
        " const read = { title: d.querySelector('h2').textContent, says: [...d.querySelectorAll('#ask-says p')].map((p) => p.textContent),"
        " buttons: [no.textContent, yes.textContent], focus: document.activeElement.textContent };"
        " (arguments[0] ? yes : no).click(); return read", accept)
    wait_for(browser, lambda b: b.execute_script(f"{warning}; return !d"), 3)
    return read


def rows(browser) -> list[tuple[str, str, str]]:
    """Each listed session: its group's heading, its first line, and what it holds — a mark by its name."""
    return browser.execute_script(
        """return [...document.querySelectorAll('.group')].flatMap(g => [...g.querySelectorAll('.session')].map(s =>
             [g.querySelector('h2').textContent, s.querySelector('.day').textContent,
              [...s.querySelectorAll('.length, .mark, .chip')].filter(c => !c.hidden).map(c => c.getAttribute('aria-label') ?? c.textContent).join('|')]))"""
    )


def week_of(day: dt.datetime) -> dt.datetime:
    """Monday 00:00 of the week a day is in, on this machine's clock — as the page reckons it."""
    start = day.replace(hour=0, minute=0, second=0, microsecond=0)
    return start - dt.timedelta(days=start.weekday())


def group(day: dt.datetime | None, now: dt.datetime) -> str:
    """The heading the page puts a session under, in French — the page's own rule, here."""
    if day is None:
        return "Sans date"
    this_week = week_of(now)
    if day >= this_week:
        return "Cette semaine"
    if day >= this_week - dt.timedelta(days=7):
        return "La semaine dernière"
    if (day.year, day.month) == (now.year, now.month):
        return f"Plus tôt en {MONTHS_FR[day.month - 1]}"
    return f"{MONTHS_FR[day.month - 1].capitalize()} {day.year}"


def away(b, made) -> None:
    """A making's end awaited with another application in front: told only then (D92)."""
    other = subprocess.Popen(["/usr/bin/python3", "-c", ELSEWHERE], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        wait_for(b, lambda b: not b.execute_script("return document.hasFocus()"), 10)
        made()
    finally:
        other.terminate()
        other.wait(timeout=10)
        wait_for(b, lambda b: b.execute_script("return document.hasFocus()"), 5)


# D158, content arrives in place (the design audit's F8, its probe by the auditor): from the page newly drawn for the
# meeting asked for — never the one still shown before it, a navigation and not a shift — until it settles (800 ms
# without a DOM change), each block's top and left read at every frame, as Core Web Vitals' layout shift counts a move;
# WebKitGTK has no `layout-shift` entry. With them, what the drawing holds frame by frame, its height first and last,
# and its placeholder's bars as first seen.
ARRIVAL_WATCH = TOKEN_COLOUR + r"""
const anchors = arguments[0], name = arguments[1];
const w = window.__arrival = { anchors, first: {}, shifts: [], kinds: [], height: {}, waiting: null, last: performance.now(), start: performance.now(), done: false, before: document.querySelector('#meeting .columns'), arrived: false };
const scroller = () => document.getElementById('meeting')?.closest('.main, main, body') || document.scrollingElement;
w.pages = []; w.seen = null;
const mo = new MutationObserver(() => { w.last = performance.now(); const c = document.querySelector('#meeting .columns'); if (c && c !== w.seen) { w.seen = c; w.pages.push([Math.round(w.last - w.start), document.getElementById('meeting')?.dataset.name, document.querySelector('#meeting .drawing')?.firstElementChild?.getAttribute('class') ?? '']); } });
mo.observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
const sunken = () => token('--color-sunken');
const tick = () => {
  const now = performance.now();
  if (!w.arrived) {
    const cols = document.querySelector('#meeting .columns');
    w.arrived = !!cols && cols !== w.before && (!name || document.getElementById('meeting')?.dataset.name === name);
    if (!w.arrived && now - w.start < 10000) { requestAnimationFrame(tick); return; }
  }
  const sy = scroller()?.scrollTop || 0;
  for (const sel of anchors) {
    const el = document.querySelector(sel);
    if (!el) continue;
    const r = el.getBoundingClientRect();
    if (!r.width || !r.height) continue;
    const at = { top: r.top + sy, left: r.left, t: Math.round(now - w.start) };
    const f = w.first[sel];
    if (!f) { w.first[sel] = at; continue; }
    const dy = at.top - f.top, dx = at.left - f.left;
    if (Math.abs(dy) > 1 || Math.abs(dx) > 1) {
      const seen = w.shifts.find((s) => s.anchor === sel);
      if (!seen) w.shifts.push({ anchor: sel, dy: +dy.toFixed(2), dx: +dx.toFixed(2), at_ms: at.t, first_ms: f.t });
      else if (Math.abs(dy) > Math.abs(seen.dy) || Math.abs(dx) > Math.abs(seen.dx)) Object.assign(seen, { dy: +dy.toFixed(2), dx: +dx.toFixed(2), at_ms: at.t });
    }
  }
  const drawing = document.querySelector('#meeting .drawing');
  if (drawing) {
    const kind = drawing.firstElementChild?.getAttribute('class') ?? '';
    if (w.kinds[w.kinds.length - 1] !== kind) w.kinds.push(kind);
    const h = +drawing.getBoundingClientRect().height.toFixed(2);
    if (w.height.first === undefined) w.height.first = h;
    w.height.last = h;
    const bars = drawing.querySelector('.wave-waiting i');
    if (bars && !w.waiting) {
      const c = getComputedStyle(bars);
      w.waiting = { height: Math.round(bars.getBoundingClientRect().height), sunken: c.backgroundImage.includes(sunken()), spinner: drawing.querySelectorAll('[role=progressbar], .spinner').length };
    }
  }
  const quiet = now - w.last >= 800 && now - w.start >= 1500;
  if (quiet || now - w.start >= 10000) { w.done = true; w.settled = quiet; mo.disconnect(); return; }
  requestAnimationFrame(tick);
};
requestAnimationFrame(tick);
"""


ARRIVAL_SETTLED = 'return !!(window.__arrival && window.__arrival.done)'


ARRIVAL_READ = ('const w = window.__arrival; return w ? { settled: !!w.settled, shifts: w.shifts, seen: Object.keys(w.first), arrived: w.arrived,'
                ' missing: w.anchors.filter((a) => !w.first[a]), kinds: w.kinds, height: w.height, waiting: w.waiting, pages: w.pages } : null')


ANCHORS_MEETING = ['#meeting .drawn .legend', '#meeting #play', '#meeting .columns [role=tablist]', '#meeting #minutes-ai',
                   '#meeting .card.minutes .body > :first-child', '#meeting #minutes-redo', '#meeting #share-open']


def arrival(browser, name: str) -> dict:
    """D158: the meeting `name` opened from the page shown, watched from its first drawn frame until it settles."""
    browser.execute_script(ARRIVAL_WATCH, ANCHORS_MEETING, name)
    browser.execute_script("location.hash = arguments[0]", f"#/meeting/{name}")
    wait_for(browser, lambda b: b.execute_script(ARRIVAL_SETTLED), 15)
    return browser.execute_script(ARRIVAL_READ) or {}


# Back to Settings from another page: its last drawing stays in the hidden page until the
# new one replaces it — waited for, so that nothing is clicked or read on the old one.
def to_settings(browser):
    old = browser.find_elements(By.ID, "reminder")
    browser.execute_script("location.hash = '#/settings/general'")
    if old:
        WebDriverWait(browser, 5).until(staleness_of(old[0]))
    wait_for(browser, lambda b: b.find_elements(By.ID, "developer"))


def model_said(browser, model: str) -> str:
    """A model's name as the page says it, from its file's: a scenario takes the file from the signed list (D241)."""
    return browser.execute_script("return modelSaid(arguments[0])", model)
