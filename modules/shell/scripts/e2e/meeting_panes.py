"""The window's e2e: meeting_panes (moved from e2e_window.py, D234)."""
from __future__ import annotations
import datetime as dt
import json
import time
import wave
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.by import By
from selenium.webdriver.common.keys import Keys
from e2e.look import SETTINGS_OVERFLOW, TOKEN_COLOUR, empty_led, shot_themed, tabs_underlined, tokens
from e2e.page import advanced_unfolded, press, real_keys
from e2e.report import check, lines_seen, page_said
from e2e.standins import WORK
from e2e.window import Window, playable, session, wait_for


# Settings' column and the room its parent gives it, inside its padding and scroll bar.
SETTINGS_CENTRED = """const s = document.getElementById('settings').getBoundingClientRect(), p = s && document.getElementById('settings').parentElement;
const r = p.getBoundingClientRect(), cs = getComputedStyle(p);
const left = r.left + p.clientLeft + parseFloat(cs.paddingLeft), right = r.left + p.clientLeft + p.clientWidth - parseFloat(cs.paddingRight);
return [s.left, s.right, left, right]"""


def two_panes(now: dt.datetime) -> None:
    """AD. The window in two panes: the meetings in a sidebar, the one chosen beside them (D61)."""
    print("AD. the window in two panes: the sidebar, the meeting chosen beside it, as wide as the window (D61)")
    # Its Settings with two models on this computer, as K leaves them in a whole run: played in a shard
    # of its own, Settings would draw the guided step in their place (#862).
    models = WORK / "data" / "kitokey" / "models"
    models.mkdir(parents=True, exist_ok=True)
    for name in ("ggml-large-v3-turbo-q8_0.bin", "ggml-small.bin"):
        if not (models / name).exists():
            (models / name).write_bytes(b"x" * 1000)
    meetings = WORK / "panes"
    names = [f"2026-10-{day:02d}_10-00" for day in range(10, 24)]
    for index, name in enumerate(names):
        session(meetings / name, now - dt.timedelta(days=len(names) - index), 30, {"local.wav": 1000})
    newest = meetings / names[-1]
    lines = [
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
        *({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 2.0 * i, "end": 2.0 * i + 1.5,
           "text": "Une phrase assez longue pour aller à la ligne dans une colonne de lecture, ni plus ni moins."} for i in range(1, 6)),
        # How long its one step took and what the service said it cost (D97): said after the model.
        {"type": "complete", "duration": 1800.0, "made": "2026-10-23T10:42:00+02:00", "made_in": 1912.4, "cost": 0.012, "currency": "USD"},
    ]
    (newest / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in lines))
    # Its sound plays: the player's card is the width its columns are measured against (D121 criterion 5 draws none otherwise).
    with wave.open(str(newest / "local.wav"), "wb") as made:
        made.setnchannels(1)
        made.setsampwidth(2)
        made.setframerate(48000)
        made.writeframes(bytes(2 * 48000))
    (newest / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    record = json.loads((newest / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (newest / "session.json").write_text(json.dumps(record))
    # The meeting before it: a transcript made before `made` was written — its model alone (D93).
    (meetings / names[-2] / "transcript.jsonl").write_text(
        "".join(json.dumps(line, ensure_ascii=False) + "\n" for line in [*lines[:-1], {"type": "complete", "duration": 1800.0}]))
    # Three meetings before: a time over a minute, over an hour, under half a second (D97, #915).
    took = {names[-3]: 125, names[-4]: 3725, names[-5]: 0.3}
    for name, seconds in took.items():
        (meetings / name / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in [
            *lines[:-1], {"type": "complete", "duration": 1800.0, "made": "2026-10-23T10:42:00+02:00", "made_in": seconds}]))

    def times_taken(browser, said: dict) -> None:
        """Each of the three meetings opened: its transcript's line ends with the time its making took."""
        for name, end in said.items():
            browser.execute_script(f"location.hash = '#/meeting/{name}'")
            seen = wait_for(browser, lambda b: shown(b) == name and makers(b), 10)
            check(f"a making of {took[name]} s is said « {end} » (D97, #915)", seen and makers(browser) == [end], makers(browser))
    (newest / "minutes.md").write_text(
        "---\ncontract: minutes/v4\nmade: 2026-10-23T11:00:00+02:00\nprovider: openrouter.ai\nmodel: claude-sonnet\ncontext: null\nmade_in: 3.2\n---\n\n"
        "## 1.\n\n" + "Un compte rendu assez long pour que son texte aille à la ligne bien avant le bord de sa carte. " * 6 + "\n\n"
        "## 2.\n\n- Mettre à jour le planning — Marc — aujourd’hui\n\n## 3.\n\n- Un serveur est gardé pour la démonstration.\n"
    )
    box = lambda b, selector: b.execute_script(
        "const e = document.querySelector(arguments[0]); if (!e || !e.offsetParent && getComputedStyle(e).position !== 'fixed') return null;"
        "const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom];", selector)
    current = lambda b: b.execute_script("return [...document.querySelectorAll('#groups [aria-current=page]')].map(a => a.getAttribute('href'))")
    shown = lambda b: b.execute_script("const m = document.getElementById('meeting'); return m.hidden ? null : m.dataset.name")
    sideways = lambda b: b.execute_script("return document.documentElement.scrollWidth > window.innerWidth")

    def seen(browser, name: str) -> None:
        """A screenshot in the theme its name says."""
        time.sleep(0.3)
        shot_themed(browser, name, "light" if "light" in name.split("-") else "dark")

    # When a version was made, in the system's local time (D93): a zone far from UTC and from the
    # instants' own offset, +02:00 — 10:42 there is 04:42 in New York, 08:42 in UTC.
    zone = "America/New_York"
    makers = lambda b: lines_seen(b, "#meeting .maker")
    window = Window(meetings, "fr_FR.UTF-8")
    window.env["TZ"] = zone
    with window as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: shown(b) == names[-1], 10)
        # Each version says when it was made, then the model, as criterion 2 writes it (D93).
        made = makers(browser)
        check("the transcript and the minutes say when they were made, in local time, then their model, how long, what it cost (D93, D97)",
              sorted(made) == sorted(["Transcrit le 23 oct. à 04:42 · Whisper large v3 turbo · en 31 min 52 s · 0,012 $US",
                                      "Compte rendu du 23 oct. à 05:00 · Claude Sonnet, via openrouter.ai · en 3 s"]), made)
        side, pane = box(browser, "#sidebar"), box(browser, "#pane")
        check("840 px and more: the sidebar on the left, 280 px, the pane beside it",
              side is not None and pane is not None and abs(side[2] - side[0] - 280) <= 1 and side[2] <= pane[0] + 1, (side, pane))
        order = [box(browser, s) for s in ("#record", "#find", "#groups", "#weight", "#settings-link")]
        check("the sidebar holds, top to bottom: the recording, the search, the meetings, the space they take, Réglages",
              None not in order and all(order[i][1] < order[i + 1][1] for i in range(4))
              and all(side[0] <= o[0] and o[2] <= side[2] + 1 for o in order), order)
        check("« Faire de la place » an icon under the space they take (D89)", browser.find_element(By.ID, "free-link").is_displayed()
              and box(browser, "#free-link")[1] >= box(browser, "#weight")[1] - 1)
        check("the header's two tabs are gone", not browser.find_elements(By.ID, "meetings") and not browser.find_elements(By.CSS_SELECTOR, "header.bar"))
        check("the pane shows the last meeting, marked in the list", shown(browser) == names[-1]
              and current(browser) == [f"#/meeting/{names[-1]}"], (shown(browser), current(browser)))
        said = browser.execute_script("return [...document.querySelectorAll('#groups .session')].map(r => ["
                                      "(r.querySelector('.on') ?? r.querySelector('.day'))?.textContent, r.querySelector('.length')?.textContent,"
                                      " [...r.querySelectorAll('.holds .chip')].filter(c => !c.hidden).length, [...r.querySelectorAll('.mark')].map(m => m.getAttribute('aria-label'))])")
        # A title the summary gave (D127, criterion 3): its date beneath it, read there.
        check("each meeting in the list says its title and date, its length and, by its marks, what it holds; no chip at rest (D89)",
              len(said) == len(names) and all(day and day not in names and " · " in day and any(c.isdigit() for c in day.split(" · ")[0])
                                               and length == "30 min" and chips == 0 for day, length, chips, _ in said)
              and [marks for *_, marks in said].count(["Compte rendu", "Transcription"]) == 1, said[:3])
        browser.execute_script("document.getElementById('list').scrollTop = 100000")
        scrolled = browser.execute_script("return document.getElementById('list').scrollTop")
        browser.find_elements(By.CSS_SELECTOR, "#groups .session")[-1].click()
        came = wait_for(browser, lambda b: shown(b) == names[0], 10)
        kept = browser.execute_script("return document.getElementById('list').scrollTop")
        check("a meeting clicked is shown in the pane, the list kept where it was", came and scrolled > 0 and abs(kept - scrolled) <= 1, (shown(browser), scrolled, kept))
        check("the meeting shown alone marked `aria-current`", current(browser) == [f"#/meeting/{names[0]}"], current(browser))
        browser.find_elements(By.CSS_SELECTOR, "#groups .session")[-1].send_keys(Keys.ARROW_UP)
        moved = wait_for(browser, lambda b: shown(b) == names[1], 10)
        focus = browser.execute_script("return document.activeElement.getAttribute('href')")
        check("↑ on the list shows the meeting above, the focus on its row", moved and focus == f"#/meeting/{names[1]}", (shown(browser), focus))
        browser.find_element(By.CSS_SELECTOR, f"#groups a[href='#/meeting/{names[1]}']").send_keys(Keys.ARROW_DOWN)
        back = wait_for(browser, lambda b: shown(b) == names[0], 10)
        check("↓ the one below", back and browser.execute_script("return document.activeElement.getAttribute('href')") == f"#/meeting/{names[0]}")
        press(browser, "settings-link")
        opened = wait_for(browser, lambda b: b.find_element(By.ID, "settings").is_displayed(), 10)
        width = box(browser, "#settings [role=tabpanel]:not([hidden])")  # its cards; the menu's column is beside them (D246)
        check("Réglages open in the pane, the sidebar kept, its cards 720 px at most, marked in its place of the list",
              opened and browser.find_element(By.ID, "sidebar").is_displayed() and width and width[2] - width[0] <= 720.5
              and browser.find_element(By.ID, "settings-link").get_attribute("aria-current") == "page" and current(browser) == [],
              (width, current(browser)))
        press(browser, "free-link")
        freeing = wait_for(browser, lambda b: b.find_element(By.ID, "free").is_displayed(), 10)
        check("freeing space opens in the pane, the sidebar kept", freeing and browser.find_element(By.ID, "sidebar").is_displayed())
        browser.execute_script(f"location.hash = '#/meeting/{names[-1]}'")
        wait_for(browser, lambda b: shown(b) == names[-1] and b.find_elements(By.CSS_SELECTOR, ".transcript .lines li"), 10)
        # Under 1400 px, the minutes and the transcript are two tabs: DE's (D121 4b).
        browser.set_window_size(1920, 1080)
        wide = wait_for(browser, lambda b: (box(b, ".transcript") or [0, -1])[1] == (box(b, ".minutes") or [0, -2])[1], 5)
        minutes, transcript, drawn, pane = box(browser, ".minutes"), box(browser, ".transcript"), box(browser, "#meeting .drawn"), box(browser, "#pane")
        check("1400 px and more: the minutes and the transcript side by side, together as wide as the audio",
              wide and abs(minutes[0] - drawn[0]) <= 1 and abs(transcript[2] - drawn[2]) <= 1, (minutes, transcript, drawn))
        width = browser.execute_script("return window.innerWidth")
        check("the pane as wide as the window leaves it, no width of its own", abs(pane[2] - width) <= 1 and abs(pane[0] - 280) <= 1, (pane, width))
        reading = browser.execute_script(
            "const t = document.querySelector('.minutes .body'); if (!t) return [0, 0, document.querySelector('.minutes').outerHTML.slice(0, 400)];"
            "return [t.getBoundingClientRect().width, document.querySelector('.minutes').getBoundingClientRect().width, getComputedStyle(t).maxWidth,"
            " getComputedStyle(document.querySelector('.transcript .lines')).maxWidth]")
        # 75ch, as WebKit computes it: in pixels, the width of 75 zeros of the text's font.
        zeros = browser.execute_script(
            "const s = document.createElement('span'); s.textContent = '0'.repeat(75); document.querySelector('.minutes .body').append(s);"
            "s.style.whiteSpace = 'nowrap'; const w = s.getBoundingClientRect().width; s.remove(); return w")
        check("their text 75 characters at most, inside a wider card",
              reading[2].endswith("px") and abs(float(reading[2][:-2]) - zeros) <= 1 and reading[0] <= zeros + 1 and reading[0] < reading[1] - 60
              and reading[3] == reading[2], (reading, zeros))
        # Seen as a person sees it: the list at its top, the pointer away from it.
        browser.execute_script("document.getElementById('list').scrollTop = 0")
        ActionChains(browser).move_to_element(browser.find_element(By.CSS_SELECTOR, "#meeting .drawn")).perform()
        seen(browser, "d61-1920-light")
        seen(browser, "d61-1920-dark")
        browser.set_window_size(420, 400)
        browser.execute_script("location.hash = '#/'")
        alone = wait_for(browser, lambda b: b.find_element(By.ID, "sidebar").is_displayed() and not b.find_element(By.ID, "pane").is_displayed(), 10)
        check("under 840 px: the list alone, nothing overflowing sideways", alone and not sideways(browser))
        seen(browser, "d61-420-list-light")
        seen(browser, "d61-420-list-dark")
        browser.find_elements(By.CSS_SELECTOR, "#groups .session")[0].click()
        page = wait_for(browser, lambda b: b.find_element(By.ID, "pane").is_displayed() and not b.find_element(By.ID, "sidebar").is_displayed(), 10)
        check("then the meeting alone, with a way back, nothing overflowing sideways",
              page and browser.find_element(By.CSS_SELECTOR, "#pane .back").is_displayed() and not sideways(browser))
        seen(browser, "d61-420-meeting-light")
        seen(browser, "d61-420-meeting-dark")
        browser.find_element(By.CSS_SELECTOR, "#pane .back").click()
        again = wait_for(browser, lambda b: b.find_element(By.ID, "sidebar").is_displayed() and not b.find_element(By.ID, "pane").is_displayed(), 10)
        check("the way back is the list again", again)
        # Settings from 1920 to 420 px (D95): centred at a maximum width; nothing past its card or the window.
        browser.execute_script("location.hash = '#/settings/general'")
        for width in (1920, 840, 600, 420):
            browser.set_window_size(width, 900)
            drawn = wait_for(browser, lambda b: b.find_elements(By.ID, "app-language") and b.find_element(By.ID, "app-language").is_displayed(), 10)
            # Measured once the page has drawn at that width — a folder's path is cut to it by the page (#1232).
            wait_for(browser, lambda b: b.execute_script(SETTINGS_OVERFLOW) == [], 3)
            over = browser.execute_script(SETTINGS_OVERFLOW)
            check(f"Settings, {width} px wide: nothing past its card or the window, each box measured (D95, #782)", drawn and over == [], over)
            # The top of Settings, before anything below is scrolled to.
            if width in (1920, 420):
                browser.execute_script("window.scrollTo(0, 0)")
                seen(browser, f"d95-settings-{width}-light")
                seen(browser, f"d95-settings-{width}-dark")
            if width == 420:
                # « Avancé » unfolded, the developer mode on: the logs' level and folder measured too.
                advanced_unfolded(browser).click()
                logs = wait_for(browser, lambda b: b.find_elements(By.ID, "open-logs") and b.find_element(By.ID, "open-logs").is_displayed(), 5)
                over = browser.execute_script(SETTINGS_OVERFLOW)
                check("Settings, 420 px, « Avancé » unfolded and the developer mode on: nothing past its card or the window (D95)", logs and over == [], over)
                advanced_unfolded(browser).click()
                wait_for(browser, lambda b: not b.find_elements(By.ID, "open-logs"), 5)
                # « Modèles », the card the 0.2.5 audit saw spill at 420 px: seen, in both themes.
                # The card whole, its title first: scrolled to the card, not to its select.
                browser.execute_script("document.getElementById('model').closest('section.card').scrollIntoView({block: 'start'})")
                seen(browser, "d95-settings-420-models-light")
                seen(browser, "d95-settings-420-models-dark")
                # Taller than the window at 420 px: its lower part too, so that the two shots show it whole.
                browser.execute_script("document.getElementById('model').closest('section.card').scrollIntoView({block: 'end'})")
                seen(browser, "d95-settings-420-models-end-light")
                seen(browser, "d95-settings-420-models-end-dark")
            if width == 1920:
                left, right, room_left, room_right = browser.execute_script(SETTINGS_CENTRED)
                check("Settings at 1920 px: one column centred in the room it has, not stuck to its left (D95, #782)",
                      abs((left + right) / 2 - (room_left + room_right) / 2) <= 1 and right - left < room_right - room_left - 100,
                      (left, right, room_left, room_right))
        browser.execute_script("location.hash = '#/'")
        wait_for(browser, lambda b: b.find_element(By.ID, "sidebar").is_displayed(), 10)
        browser.set_window_size(1100, 800)
        find = browser.find_element(By.ID, "find")
        find.send_keys("zzz")
        nothing = wait_for(browser, lambda b: not [r for r in b.find_elements(By.CSS_SELECTOR, "#groups .session") if r.is_displayed()]
                           and b.find_element(By.ID, "none-found").is_displayed(), 5)
        check("the search: a word no meeting holds, none shown, said", nothing, browser.find_element(By.ID, "none-found").text)
        find.send_keys(Keys.CONTROL, "a")
        find.send_keys(Keys.BACKSPACE)
        oldest = browser.find_elements(By.CSS_SELECTOR, "#groups .session .day")[-1].get_attribute("textContent")
        its = browser.find_elements(By.CSS_SELECTOR, "#groups .session")[-1].get_attribute("href")
        find.send_keys(oldest)
        # Found by the name its row says, its day, among the titles (D127a): that one alone.
        results = lambda b: [r.get_attribute("href") for r in b.find_elements(By.CSS_SELECTOR, "#found a.found") if r.is_displayed()]
        one = wait_for(browser, lambda b: results(b) == [its], 5)
        check("a word one holds, that one alone", one and not browser.find_element(By.ID, "none-found").is_displayed(), [its, results(browser)])
        find.send_keys(Keys.CONTROL, "a")
        find.send_keys(Keys.BACKSPACE)
        browser.execute_script("document.activeElement.blur()")
        browser.find_element(By.TAG_NAME, "body").send_keys(Keys.TAB)
        inside = browser.execute_script("return document.getElementById('sidebar').contains(document.activeElement)")
        check("the keyboard: the sidebar before the pane", inside, browser.execute_script("return document.activeElement.outerHTML.slice(0, 80)"))
        line = "Transcrit le 23 oct. à 04:42 · Whisper large v3 turbo · en "
        times_taken(browser, {names[-3]: line + "2 min 05 s", names[-4]: line + "1 h 02 min", names[-5]: line + "1 s"})

    # In English, gone through with the keyboard alone: the sidebar first, the focus always seen.
    window = Window(meetings, "en_GB.UTF-8")
    window.env["TZ"] = zone
    with window as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: shown(b) == names[-1] and b.find_elements(By.CSS_SELECTOR, ".transcript .lines li"), 10)
        made = makers(browser)
        check("in English: when each version was made, in local time — « 4:42 AM », no zero US English does not write (#1075) —, then its model, how long, what it cost (D93, D97)",
              sorted(made) == sorted(["Transcribed on Oct 23 at 4:42 AM · Whisper large v3 turbo · in 31 min 52 s · $0.012",
                                      "Summary of Oct 23 at 5:00 AM · Claude Sonnet, via openrouter.ai · in 3 s"]), made)
        english = [browser.find_element(By.ID, "record-said").text] + [
            [browser.find_element(By.ID, i).get_attribute(a) for a in ("aria-label", "title")] for i in ("fold", "unfold", "free-link", "small-link")] + [
            [browser.find_element(By.ID, "settings-link").text, browser.find_element(By.ID, "settings-link").get_attribute("title")]]
        browser.execute_script("document.activeElement.blur()")
        stops = []
        for _ in range(45):
            ActionChains(browser).send_keys(Keys.TAB).perform()
            # Seen: its outline or its shadow — or, for a radio, the box that rings it (D157, S4: `.choice`, an engine or option
            # card, a kind's tile) — differs from the same
            # element's at rest, measured blurred; an outline at rest, or a shadow it always has, is no focus.
            stops.append(browser.execute_script(
                "const e = document.activeElement, n = e.closest('.choice') ?? ((e.type === 'radio' && e.closest('.engine-card, .option-card, .kinds .tile, .seg')) || e);"
                "const look = () => { const s = getComputedStyle(n); return [s.outlineStyle, s.outlineWidth, s.outlineColor, s.boxShadow].join('|'); };"
                "const focused = look(); e.blur(); const rest = look(); e.focus({focusVisible: true});"
                "const s = getComputedStyle(n), drawn = (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) || s.boxShadow !== 'none';"
                "return [document.getElementById('sidebar').contains(e) ? 'side' : document.getElementById('pane').contains(e) ? 'pane' : 'other',"
                " drawn && focused !== rest && document.activeElement === e, e.id || e.className || e.tagName]"))
        unseen = [name for _, seen_, name in stops if not seen_]
        # One time round the page: the list one Tab stop (D147), 45 Tabs go round more than once.
        stops = stops[:next((at for at in range(1, len(stops)) if stops[at][2] == stops[0][2]), len(stops))]
        places = [place for place, _, _ in stops]
        # The pane's stops in one run: none of the sidebar's between them — past the last, the page starts again.
        last = len(places) - 1 - places[::-1].index("pane") if "pane" in places else 0
        check("in English, the keyboard reaches the sidebar first, then the pane's stops in one run", english == ["Record", ["Hide sidebar", "Hide sidebar (Ctrl+B)"], ["Show sidebar", "Show sidebar (Ctrl+B)"],
                                                                                                         ["Free up space", "Free up space"], ["Recording bar", "Recording bar"], ["Settings", "Settings (Ctrl+,)"]]
              and places[0] == "side" and "pane" in places and set(places[places.index("pane"):last + 1]) == {"pane"} and "other" not in places,
              (english, places))
        check("the focus is always seen", unseen == [], unseen)
        # A transcript whose last line says no `made`: its model alone, no time (D93).
        browser.execute_script(f"location.hash = '#/meeting/{names[-2]}'")
        alone = wait_for(browser, lambda b: shown(b) == names[-2] and makers(b), 10)
        check("a transcript that does not say when it was made: its model alone, no time (D93); « , on this computer » with its comma, as the minutes' line (#1093)",
              alone and makers(browser) == ["Transcribed by Whisper large v3 turbo, on this computer"], makers(browser))
        line = "Transcribed on Oct 23 at 4:42 AM · Whisper large v3 turbo · in "
        times_taken(browser, {names[-3]: line + "2 min 05 s", names[-4]: line + "1 h 02 min", names[-5]: line + "1 s"})

    empty = WORK / "panes-none"
    empty.mkdir()
    with Window(empty, "en_US.UTF-8") as browser:
        said = wait_for(browser, lambda b: b.find_element(By.ID, "none").is_displayed(), 10)
        check("no meeting yet: the pane says what to do, and offers the recording", said and browser.execute_script(
            "return document.getElementById('pane').contains(document.getElementById('none'))")
              and browser.find_element(By.ID, "none-do").text == "To begin, click Record, press the keyboard shortcut, or use the Kitokey icon."
              and browser.find_element(By.ID, "empty-record").text == "Record", browser.find_element(By.ID, "none").text)
        # D89: the shortcut, gone from under the sidebar's button, is said here, where nothing was recorded yet.
        keys = browser.execute_script("const k = document.getElementById('empty-keys'); return [!!k && k.offsetParent !== null, k && k.textContent, document.getElementById('record').title]")
        # The window's own Ctrl+R first (D128), then the desktop's, which works from anywhere.
        check("no meeting: the shortcut said beside what to do, and in the button's tooltip (D89, D128)", keys[0] and keys[1] and keys[2] == f"Record (Ctrl+R · {keys[1]})", keys)
        # One primary action in the view (D206, #1236, superseding #775's one a region): the pane's start (the UX audit's
        # M5, D150), the sidebar's « Démarrer » then secondary; the folder a discreet line under it.
        regions = ("return Object.fromEntries(['sidebar', 'pane'].map((r) => [r, [...document.querySelectorAll(`#${r} button.primary`)]"
                   ".filter((b) => b.offsetParent !== null).map((b) => b.id)]))")
        primaries = browser.execute_script(regions)
        under = browser.execute_script("const r = document.getElementById('empty-record').getBoundingClientRect(), f = document.getElementById('empty-folder');"
                                       " return f.offsetParent !== null && f.getBoundingClientRect().top >= r.bottom")
        check("no meeting: one primary action in the view, the pane's start, the sidebar's « Démarrer » secondary; the folder said under it, never in its sentence (#775, D150, D206)",
              primaries == {"sidebar": [], "pane": ["empty-record"]} and under and browser.find_element(By.ID, "none").text == "No meeting yet.", (primaries, under))
        # The same reading red with two in the pane: the example made primary a moment, read, put back.
        browser.execute_script("document.getElementById('empty-example').classList.add('primary')")
        doubled = browser.execute_script(regions)
        browser.execute_script("document.getElementById('empty-example').classList.remove('primary')")
        check("no meeting: two primary actions in the pane are read as two, which the check above refuses (#775, D150)",
              doubled["pane"] == ["empty-record", "empty-example"] and doubled != {"sidebar": [], "pane": ["empty-record"]}, doubled)
        empty_led(browser, "no meeting")
        browser.set_window_size(420, 400)
        narrow = wait_for(browser, lambda b: b.find_element(By.ID, "sidebar").is_displayed() and b.find_element(By.ID, "none").is_displayed(), 5)
        check("under 840 px too: the sidebar, then what to do", narrow and not browser.execute_script(
            "return document.documentElement.scrollWidth > window.innerWidth"))


def meeting_tabs(now: dt.datetime) -> None:
    """DE. Under 1400 px, the summary and the transcript two tabs; side by side from 1400 px (D121 4b, criterion 5)."""
    print("DE. under 1400 px the summary and the transcript are two tabs, « Compte rendu » first; side by side from 1400 px (D121 4b)")
    meetings = WORK / "tabbed"
    name = "2026-10-23_10-00"
    folder = meetings / name
    session(folder, now - dt.timedelta(days=1), 30, {"local.wav": 1000})
    (folder / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in [
        {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
        *({"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 2.0 * i, "end": 2.0 * i + 1.5,
           "text": "Une phrase de la transcription."} for i in range(1, 4)),
        {"type": "complete", "duration": 1800.0, "made": "2026-10-23T10:42:00+02:00", "made_in": 125, "cost": 0.012, "currency": "USD"},
    ]))
    minutes = lambda made: ("---\ncontract: minutes/v4\nmade: " + made + "\nprovider: openrouter.ai\nmodel: claude-sonnet\ncontext: null\nmade_in: 3.2\n---\n\n"
                            "## 1.\n\nUn compte rendu court.\n\n## 2.\n\n- Relire la transcription — Marc — aujourd’hui [00:04]\n\n## 3.\n\n- Rien.\n")
    (folder / "minutes.md").write_text(minutes("2026-10-23T11:00:00+02:00"))
    # The same meeting with a sound the window plays: its lines take the focus (D26's keys).
    playable = meetings / "2026-10-22_10-00"
    session(playable, now - dt.timedelta(days=2), 1, {})
    with wave.open(str(playable / "local.wav"), "wb") as made:
        made.setnchannels(2)
        made.setsampwidth(3)
        made.setframerate(48000)
        made.writeframes(bytes(6 * 48000 * 10))
    (playable / "clock.jsonl").write_text('{"track":"local","sample":0,"at":0.0}\n')
    record = json.loads((playable / "session.json").read_text())
    record["tracks"] = {"local": {"device": "Mic"}}
    (playable / "session.json").write_text(json.dumps(record))
    for kept in ("transcript.jsonl", "minutes.md"):
        (playable / kept).write_text((folder / kept).read_text())
    # A meeting with a transcript and no summary yet: it opens on its transcript.
    unsummarised = meetings / "2026-10-21_10-00"
    session(unsummarised, now - dt.timedelta(days=3), 30, {"local.wav": 1000})
    (unsummarised / "transcript.jsonl").write_text((folder / "transcript.jsonl").read_text())
    TABS = ("const l = document.querySelector('#meeting [role=tablist]'); if (!l) return null;"
            " const tabs = [...l.querySelectorAll('[role=tab]')];"
            " return {shown: l.getClientRects().length > 0, named: l.getAttribute('aria-label'), said: tabs.map((t) => t.textContent.trim()),"
            " chosen: tabs.filter((t) => t.getAttribute('aria-selected') === 'true').map((t) => t.dataset.key),"
            " stops: tabs.filter((t) => t.tabIndex === 0).map((t) => t.dataset.key),"
            " panels: tabs.map((t) => { const p = document.getElementById(t.getAttribute('aria-controls'));"
            " return p && p.getAttribute('role') === 'tabpanel' && p.getAttribute('aria-labelledby') === t.id"
            " ? (p.querySelector(':scope > .minutes') ? 'minutes' : p.querySelector(':scope > .transcript') ? 'transcript' : 'other') : null; }),"
            " focused: document.activeElement?.dataset?.key ?? null}")
    shown = lambda b, selector: b.execute_script("const e = document.querySelector(arguments[0]); return !!e && e.getClientRects().length > 0", selector)
    box = lambda b, selector: b.execute_script("const r = document.querySelector(arguments[0])?.getBoundingClientRect(); return r ? [r.left, r.top, r.right, r.bottom] : null", selector)
    makers = lambda b: lines_seen(b, "#meeting .maker")
    with Window(meetings, "fr_FR.UTF-8") as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.execute_script(TABS), 10)
        tabs = browser.execute_script(TABS)
        check("1100 px: « Compte rendu » then « Transcription », a tablist named, each tab its panel, the summary's card in the first",
              bool(tabs) and tabs["shown"] and bool(tabs["named"]) and tabs["said"] == ["Compte rendu", "Transcription"]
              and tabs["panels"] == ["minutes", "transcript"], tabs)
        tabs_underlined(browser, "#meeting", "1100 px: the meeting's tabs")
        check("the summary chosen, the only stop of Tab, its card shown, the transcript's not (WAI-ARIA APG, Tabs)",
              bool(tabs) and tabs["chosen"] == ["minutes"] and tabs["stops"] == ["minutes"]
              and shown(browser, "#meeting .minutes") and not shown(browser, "#meeting .transcript"), tabs)
        check("each card keeps its line of provenance, in either tab (D93, D97)", len(makers(browser)) == 2, makers(browser))
        # A time of the summary (D75) opens the transcript's tab, its line marked, the focus in the tab: on the line when
        # lines take it (a player there), else on its panel — never lost with the link it left hidden.
        browser.find_element(By.CSS_SELECTOR, "#meeting .minutes button.line-time").click()
        opened = wait_for(browser, lambda b: (b.execute_script(TABS) or {}).get("chosen") == ["transcript"], 3)
        landed = browser.execute_script(
            "const a = document.activeElement; return [a?.id ?? null, document.querySelector('#meeting .lines li.now')?.dataset.start ?? null]")
        check("1100 px: a time of the summary chooses « Transcription », marks the line it names, the focus on its panel (D75, APG)",
              opened and landed[0] == "meeting-tabs-panel-transcript" and landed[1] is not None and float(landed[1]) == 4.0,
              (browser.execute_script(TABS), landed))
        press(browser, "meeting-tabs-tab-minutes")
        press(browser, "meeting-tabs-tab-transcript")
        tabs = browser.execute_script(TABS)
        check("« Transcription » clicked: chosen, its card shown, the summary's not",
              tabs["chosen"] == ["transcript"] and shown(browser, "#meeting .transcript") and not shown(browser, "#meeting .minutes"), tabs)
        browser.find_element(By.ID, "meeting-tabs-tab-transcript").send_keys(Keys.ARROW_RIGHT)
        tabs = browser.execute_script(TABS)
        check("→ on the last tab: the first chosen and focused (APG, automatic activation)", tabs["chosen"] == ["minutes"] and tabs["focused"] == "minutes", tabs)
        browser.find_element(By.ID, "meeting-tabs-tab-minutes").send_keys(Keys.ARROW_LEFT)
        tabs = browser.execute_script(TABS)
        check("← on the first: the last", tabs["chosen"] == ["transcript"] and tabs["focused"] == "transcript", tabs)
        # The page drawn again — as when a summary is written —: the tab the user chose stays chosen.
        browser.execute_script("window.__old = document.getElementById('meeting-tabs-tab-transcript'); refresh()")
        redrawn = wait_for(browser, lambda b: b.execute_script(
            "const t = document.getElementById('meeting-tabs-tab-transcript'); return !!t && t !== window.__old"), 10)
        tabs = browser.execute_script(TABS)
        check("the page drawn again: « Transcription » still chosen, its card shown", redrawn and tabs and tabs["chosen"] == ["transcript"]
              and shown(browser, "#meeting .transcript"), (redrawn, tabs))
        browser.set_window_size(1920, 1080)
        wide = wait_for(browser, lambda b: shown(b, "#meeting .minutes") and shown(b, "#meeting .transcript"), 5)
        minutes_box, transcript_box = box(browser, "#meeting .minutes"), box(browser, "#meeting .transcript")
        tabs = browser.execute_script(TABS)
        check("1920 px: side by side, the summary on the left, at one height; no tab shown", wide and minutes_box and transcript_box
              and abs(minutes_box[1] - transcript_box[1]) <= 1 and minutes_box[2] <= transcript_box[0]
              and (tabs is None or not tabs["shown"]), (minutes_box, transcript_box, tabs))
        panels = browser.execute_script("return document.querySelectorAll('#meeting [role=tabpanel]').length")
        check("side by side, no tab panel left for a screen reader to announce", panels == 0, panels)
        browser.set_window_size(420, 800)
        # Under 840 px the list comes first: the meeting opened from it.
        browser.execute_script(f"location.hash = '#/meeting/{name}'")
        tabs = wait_for(browser, lambda b: (b.execute_script(TABS) or {}).get("shown"), 10) and browser.execute_script(TABS)
        sideways = browser.execute_script("return document.documentElement.scrollWidth > window.innerWidth")
        check("420 px: the tabs again, the one chosen kept, nothing overflowing sideways",
              bool(tabs) and tabs["chosen"] == ["transcript"] and shown(browser, "#meeting .transcript") and not sideways, (tabs, sideways))
        time.sleep(0.3)
        shot_themed(browser, "d121-tabs-420-light", "light")
        shot_themed(browser, "d121-tabs-420-dark", "dark")
        # A meeting that plays, at 1100 px: a time of the summary takes the focus to the line itself, its player there.
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{playable.name}'")
        ready = wait_for(browser, lambda b: b.find_elements(By.ID, "play") and (b.execute_script(TABS) or {}).get("chosen") == ["minutes"]
                         and b.execute_script("return document.querySelector('#meeting .lines li .at')?.tagName") == "BUTTON", 10)
        browser.find_element(By.CSS_SELECTOR, "#meeting .minutes button.line-time").click()
        opened = wait_for(browser, lambda b: (b.execute_script(TABS) or {}).get("chosen") == ["transcript"], 3)
        landed = browser.execute_script("const a = document.activeElement; return a?.matches('#meeting .lines li .at') ? Number(a.closest('li').dataset.start) : (a?.id || a?.tagName)")
        check("1100 px, a meeting that plays: a time of the summary chooses « Transcription », the focus on the line it names (D75, APG)",
              ready and opened and landed == 4, (ready, browser.execute_script(TABS), landed))
        browser.execute_script("document.querySelector('audio.track')?.pause()")
        # No summary yet, at 1100 px: « Transcription » chosen, its panel shown.
        browser.execute_script(f"location.hash = '#/meeting/{unsummarised.name}'")
        drawn = wait_for(browser, lambda b: b.execute_script("const m = document.getElementById('meeting'); return !m.hidden && m.dataset.name")
                         == unsummarised.name and b.execute_script(TABS), 10)
        tabs = browser.execute_script(TABS)
        panel = browser.execute_script("const p = document.getElementById('meeting-tabs-panel-transcript'); return !!p && !p.hidden && p.getClientRects().length > 0")
        check("1100 px, a meeting without a summary: it opens on « Transcription », aria-selected, its panel shown",
              drawn and bool(tabs) and tabs["chosen"] == ["transcript"] and panel and shown(browser, "#meeting .transcript"), (tabs, panel))


def meeting_details(now: dt.datetime) -> None:
    """DF. « Détails de la réunion » folded, the context, the language and the folder in it; « Confidentielle » a toggle
    pill of the header (D121 4b, criterion 5; mock-up v5)."""
    print("DF. the context, the language and the folder in « Détails de la réunion », folded per meeting; « Confidentielle » a toggle pill of the header (D121 4b)")
    meetings = WORK / "detailed"
    names = ["2026-10-23_10-00", "2026-10-24_10-00"]
    for days, name in enumerate(names):
        session(meetings / name, now - dt.timedelta(days=2 - days), 30, {"local.wav": 1000})
        (meetings / name / "transcript.jsonl").write_text("".join(json.dumps(line, ensure_ascii=False) + "\n" for line in [
            {"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp", "model": "ggml-large-v3-turbo-q8_0", "language": "fr", "context": None},
            {"type": "segment", "speaker": "me", "track": "local", "voice": None, "start": 2.0, "end": 3.5, "text": "Une phrase."},
            {"type": "complete", "duration": 1800.0},
        ]))
    folder = meetings / names[0]
    DETAILS = ("const d = document.getElementById('meeting-details'); if (!d) return null; const s = d.querySelector(':scope > summary');"
               " const inside = (id) => !!document.getElementById(id)?.closest('#meeting-details');"
               " return {tag: d.tagName, open: d.open, summary: s ? s.textContent.trim() : null, first: d.firstElementChild === s,"
               " context: inside('context-toggle'), language: inside('meeting-language'), folder: inside('open-folder'),"
               " folders: document.querySelectorAll('#open-folder').length, pill: inside('confidential-switch')}")
    # D144a: the bar's actions and the sidebar's groups in sentence case — each action's words at the body's size, never
    # capitals; each group's title as written, its first letter alone a capital (the audit's B2 and m1).
    CASED = ("const body = getComputedStyle(document.documentElement).getPropertyValue('--fs-body').trim();"
             " const bar = [...document.querySelectorAll('#meeting-actions > button, #meeting-actions > .more > button')].filter((b) => b.getClientRects().length)"
             " .map((b) => ({id: b.id, spans: [...b.querySelectorAll('span')].map((t) => { const c = getComputedStyle(t);"
             " return {text: t.textContent.trim(), transform: c.textTransform, size: c.fontSize}; })}));"
             " const groups = [...document.querySelectorAll('.sidebar .group > h2')].filter((h) => h.getClientRects().length)"
             " .map((h) => ({text: h.innerText.trim(), transform: getComputedStyle(h).textTransform}));"
             " return {body, bar, groups}")

    def cased(where: str, groups: bool) -> None:
        got = browser.execute_script(CASED)
        spans = [span for action in got["bar"] for span in action["spans"]]
        actions = bool(got["bar"]) and all(action["spans"] for action in got["bar"]) and all(
            span["transform"] == "none" and span["size"] == got["body"] for span in spans)
        check(f"{where}: each action of the bar in sentence case, at --fs-body ({got['body']})", actions, got["bar"])
        if groups:
            titled = bool(got["groups"]) and all(
                g["transform"] == "none" and g["text"][:1] == g["text"][:1].upper() and g["text"] != g["text"].upper() for g in got["groups"])
            check(f"{where}: the sidebar's group titles in sentence case", titled, got["groups"])

    PILL = (TOKEN_COLOUR + "const b = document.getElementById('confidential-switch'); if (!b) return null;"
            " const violet = token('--color-private');"
            " return {tag: b.tagName, type: b.type, pressed: b.getAttribute('aria-pressed'), name: b.getAttribute('aria-label') ?? b.textContent.trim(),"
            " role: b.getAttribute('role'), head: !!b.closest('#meeting .meeting-head'), lock: !!b.querySelector('svg'),"
            " violet: getComputedStyle(b).color === violet, switches: document.querySelectorAll('#meeting [role=switch], #meeting input[type=checkbox]').length}")
    with Window(meetings, "fr_FR.UTF-8") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{names[0]}'")
        wait_for(browser, lambda b: b.execute_script(DETAILS) and b.execute_script(PILL), 10)
        details = browser.execute_script(DETAILS)
        check("1100 px: « Détails de la réunion », a native disclosure, folded, its summary first",
              bool(details) and details["tag"] == "DETAILS" and details["open"] is False and details["summary"] == "Détails de la réunion"
              and details["first"], details)
        # As mock-up v5's `details.adv`: no marker of the browser's, Lucide's chevron before its words, turned a quarter open.
        MARK = ("const s = document.querySelector('#meeting-details > summary'), g = s && s.firstElementChild;"
                " return s ? {display: getComputedStyle(s).display, list: getComputedStyle(s).listStyleType,"
                " chevron: !!g && g.matches('svg.glyph'), turned: g ? getComputedStyle(g).transform : null} : null")
        mark = browser.execute_script(MARK)
        check("its summary as v5's: no browser marker, a chevron first, not turned while folded",
              bool(mark) and mark["display"] == "flex" and mark["list"] == "none" and mark["chevron"] and mark["turned"] == "none", mark)
        check("the context, the spoken language and the folder in it, the folder nowhere else",
              bool(details) and details["context"] and details["language"] and details["folder"] and details["folders"] == 1, details)
        pill = browser.execute_script(PILL)
        check("« Confidentielle » a toggle button of the header, not pressed, named by its word, its lock, outside « Détails »",
              bool(pill) and pill["tag"] == "BUTTON" and pill["type"] == "button" and pill["pressed"] == "false" and pill["name"] == "Confidentielle"
              and pill["role"] is None and pill["head"] and pill["lock"] and details and not details["pill"], pill)
        check("no second switch for it anywhere on the page", bool(pill) and pill["switches"] == 0, pill)
        # Where the switch stands (the v5 audit; the coordinator's word of 2026-11-30, second): at the bar's end on its line as
        # v5's `.actions` at every width, the header of 56 px (D89), the name keeping its 200 px. D144, criterion 2: off, its
        # padlock alone at every width, « Confidentielle » its name; on, a chip, its padlock and its word.
        # The bar's actions: the switch sits in the bar's row after them since D172 1.
        PLACE = ("const t = document.querySelector('#meeting .meeting-title'), a = document.getElementById('meeting-actions'),"
                 " p = document.getElementById('confidential-switch'), w = p.querySelector('.name'), h = document.querySelector('#meeting .meeting-head');"
                 " const r = (e) => e.getBoundingClientRect(); const mid = (e) => (r(e).top + r(e).bottom) / 2;"
                 " return {title: Math.round(r(t).width), barLine: Math.abs(mid(p) - mid(a)) < 8 && r(p).left >= r(a).right,"
                 " nameWithBar: Math.abs(r(t).top - r(a).top) < 20, head: r(h).height, word: !!w && r(w).width > 1 && getComputedStyle(w).clipPath === 'none',"
                 " lock: !!p.querySelector('svg') && r(p.querySelector('svg')).width > 0}")
        # Its name in the design system's tooltip (D144, criterion 3), never a native title.
        TIP = ("const b = document.getElementById('confidential-switch'), h = b?.closest('.tipped'), t = h?.querySelector(':scope > .tooltip');"
               " return {title: b?.hasAttribute('title'), tip: t?.getAttribute('role') === 'tooltip' ? t.textContent.trim() : null}")
        for width in (1920, 1400, 1300, 1100):
            browser.set_window_size(width, 800)
            placed = wait_for(browser, lambda b: (lambda q: q["barLine"] and not q["word"])(b.execute_script(PLACE)), 3)
            place = browser.execute_script(PLACE)
            tip = browser.execute_script(TIP)
            check(f"{width} px, off: the switch at the bar's end, on its line, its padlock alone, named « Confidentielle », its name in"
                  " the design system's tooltip, no native title; the header 56 px, the name keeping 200 px at least (D89, D144 2, 3)",
                  placed and place["lock"] and place["title"] >= 200 and place["nameWithBar"] and place["head"] == 56
                  and (browser.execute_script(PILL) or {}).get("name") == "Confidentielle" and tip["title"] is False
                  and (tip["tip"] or "").startswith("Confidentielle"), [place, tip, browser.execute_script(PILL)])
            # Its word rendered, clipped — never display:none, which takes it out of its accessible name (AccName) — (nora's y27).
            folded = browser.execute_script("const b = document.getElementById('confidential-switch'), n = getComputedStyle(b.querySelector('.name'));"
                                            " return [n.display, n.visibility]")
            check(f"{width} px, off: its word clipped yet rendered", folded[0] != "none" and folded[1] == "visible", folded)
            if width in (1920, 1400):
                time.sleep(0.3)
                shot_themed(browser, f"d121-details-{width}-light", "light")
                shot_themed(browser, f"d121-details-{width}-dark", "dark")
        # A click: said confidential, the file written, violet; a chip, its padlock and its word, at every width.
        browser.set_window_size(1100, 800)
        browser.find_element(By.ID, "confidential-switch").click()
        on = wait_for(browser, lambda b: (b.execute_script(PILL) or {}).get("pressed") == "true" and (folder / "confidential").exists(), 5)
        pill = browser.execute_script(PILL)
        check("a click: aria-pressed true, the meeting said confidential on disk, the pill violet (PDR-0008)", on and pill["violet"], pill)
        for width in (1920, 1100, 420):
            browser.set_window_size(width, 800)
            if width == 420:
                browser.execute_script(f"location.hash = '#/meeting/{names[0]}'")
            chip = wait_for(browser, lambda b: (lambda q: q["word"] and q["lock"])(b.execute_script(PLACE)), 5)
            check(f"{width} px, on: a chip, its padlock and its word, still named « Confidentielle » (D144 2)",
                  chip and (browser.execute_script(PILL) or {}).get("name") == "Confidentielle", [browser.execute_script(PLACE), browser.execute_script(PILL)])
        ONE = ("const p = document.getElementById('confidential-switch'), a = document.getElementById('meeting-actions');"
               " const tops = [...a.querySelectorAll('button')].filter((b) => b.getClientRects().length && !b.closest('[role=menu]')).map((b) => b.getBoundingClientRect().top);"
               " return {tops: tops.concat([p.getBoundingClientRect().top]).map(Math.round), wide: document.documentElement.scrollWidth <= innerWidth}")
        one = browser.execute_script(ONE)
        check("420 px, on: the bar and the chip on one line, their tops within 1 px, nothing sideways (D144 2)",
              max(one["tops"]) - min(one["tops"]) <= 1 and one["wide"], one)
        # Back to 1100 px, the window's default: the rest, and its shots, on the chip.
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: b.execute_script(PLACE)["word"], 3)
        browser.execute_script("window.__old = document.getElementById('confidential-switch'); refresh()")
        wait_for(browser, lambda b: b.execute_script("const t = document.getElementById('confidential-switch'); return !!t && t !== window.__old"), 10)
        pill = browser.execute_script(PILL)
        check("drawn again: still pressed and violet, as saved", bool(pill) and pill["pressed"] == "true" and pill["violet"], pill)
        # Its focus seen (WCAG 2.4.7), reached as a keyboard does: a real Tab from the control before it — WebKitGTK
        # matches `:focus-visible` differently for WebDriver's keys (#1313). Shot for the v5 audit.
        browser.execute_script("const all = [...document.querySelectorAll('a[href], button, input, select, textarea, summary, [tabindex]')]"
                               ".filter((e) => e.tabIndex >= 0 && !e.disabled && e.getClientRects().length);"
                               " all[all.indexOf(document.getElementById('confidential-switch')) - 1].focus()")
        tabbed = real_keys("ff09") and wait_for(browser, lambda b: b.execute_script("return document.activeElement?.id") == "confidential-switch", 3)
        ring = browser.execute_script("const e = document.activeElement, s = getComputedStyle(e); return [e.id, e.matches(':focus-visible'), s.outlineStyle, s.outlineWidth]")
        check("reached by Tab: the pill's focus ring drawn (WCAG 2.4.7)", tabbed and ring[1] and ring[2] != "none" and ring[3] != "0px", ring)
        shot_themed(browser, "d121-pill-focus-1100-light", "light")
        shot_themed(browser, "d121-pill-focus-1100-dark", "dark")
        # By the keyboard: Space, then Enter, each a toggle, as a button's keys are.
        browser.execute_script("document.getElementById('confidential-switch').focus()")
        browser.switch_to.active_element.send_keys(Keys.SPACE)
        off = wait_for(browser, lambda b: (b.execute_script(PILL) or {}).get("pressed") == "false" and not (folder / "confidential").exists(), 5)
        check("Space: not confidential any more, the file gone, the pill no longer violet", off and not browser.execute_script(PILL)["violet"], browser.execute_script(PILL))
        browser.execute_script("document.activeElement.blur()")
        shot_themed(browser, "d121-pill-off-1100-light", "light")
        shot_themed(browser, "d121-pill-off-1100-dark", "dark")
        # Refused on the page for real (its folder read-only), the pill pressed at once is put back: said under the
        # header, aria-pressed false, not violet, nothing on disk — never promising what is not so (nora's y2).
        folder.chmod(0o555)
        try:
            browser.find_element(By.ID, "confidential-switch").click()
            said_ = "const s = document.getElementById('confidential-said'); return s && !s.hidden ? s.textContent : ''"
            refused = wait_for(browser, lambda b: "Impossible de marquer la réunion comme confidentielle" in page_said(b).get("text", ""), 5)
            pill = browser.execute_script(PILL) or {}
            check("« Confidentielle » refused on the page: said in the page's banner, not under the header; aria-pressed back to false, not violet, nothing on disk",
                  refused and browser.execute_script(said_) == "" and pill.get("pressed") == "false" and not pill.get("violet")
                  and not (folder / "confidential").exists(), (page_said(browser), browser.execute_script(said_), pill))
        finally:
            folder.chmod(0o755)
        browser.execute_script("document.getElementById('confidential-switch').focus()")
        browser.switch_to.active_element.send_keys(Keys.ENTER)
        again = wait_for(browser, lambda b: (b.execute_script(PILL) or {}).get("pressed") == "true" and (folder / "confidential").exists(), 5)
        check("Enter: confidential again", again, browser.execute_script(PILL))
        # « Détails » opened: kept through a redraw of the same meeting; another meeting arrives folded, and so does this
        # one opened again.
        browser.find_element(By.CSS_SELECTOR, "#meeting-details > summary").click()
        opened = wait_for(browser, lambda b: (b.execute_script(DETAILS) or {}).get("open") is True, 3)
        shown = browser.find_element(By.ID, "meeting-language").is_displayed()
        check("its summary clicked: open, the language shown", opened and shown, browser.execute_script(DETAILS))
        # Its quarter turn is a transition: read once it has ended, never mid-turn — read at once it gave
        # matrix(0.001837, 0.999998, …) (#1539's attest). No tolerance on the angle: the end, exactly.
        QUARTER = "matrix(0, 1, -1, 0, 0, 0)"
        wait_for(browser, lambda b: (b.execute_script(MARK) or {}).get("turned") == QUARTER, 2)
        turned = (browser.execute_script(MARK) or {}).get("turned")
        check("open: its chevron turned a quarter", turned == QUARTER, turned)
        # « Ouvrir le dossier » drawn as its neighbours (the v5 re-audit, 2026-11-30): its folder icon, its word, its own
        # width — no wider than its icon, its word, its gap, its padding and its border —, on their row.
        FOLDER = ("const b = document.getElementById('open-folder'), t = document.getElementById('context-toggle'), s = getComputedStyle(b);"
                  " const kids = [...b.children], px = (v) => parseFloat(v) || 0;"
                  " const natural = kids.reduce((w, k) => w + k.getBoundingClientRect().width, 0) + px(s.columnGap) * Math.max(0, kids.length - 1)"
                  " + px(s.paddingLeft) + px(s.paddingRight) + px(s.borderLeftWidth) + px(s.borderRightWidth);"
                  " return {width: Math.round(b.getBoundingClientRect().width), natural: Math.round(natural), icon: !!b.querySelector(':scope > svg'),"
                  " word: b.textContent.trim(), row: Math.abs(b.getBoundingClientRect().top - t.getBoundingClientRect().top) < 4}")
        folder_ = browser.execute_script(FOLDER)
        check("« Ouvrir le dossier » as its neighbours: its folder icon, its word, its own width, not stretched, on their row",
              folder_["icon"] and folder_["word"] == "Ouvrir le dossier" and folder_["width"] <= folder_["natural"] + 1 and folder_["row"], folder_)
        shot_themed(browser, "d121-details-open-1100-light", "light")
        shot_themed(browser, "d121-details-open-1100-dark", "dark")
        # « Ouvrir le dossier » refused (the shell's refusal stood in for): its reason said under the header, never silent (D67).
        browser.execute_script("const real = window.__TAURI__.core; window.__TAURI__.core = { ...real, invoke: (asked, ...rest) =>"
                               " asked === 'open_folder' ? Promise.reject('REFUS dossier') : real.invoke(asked, ...rest) };"
                               " window.restoreFolder = () => { window.__TAURI__.core = real; };")
        browser.find_element(By.ID, "open-folder").click()
        refused = wait_for(browser, lambda b: "REFUS dossier" in page_said(b).get("text", ""), 5)
        browser.execute_script("window.restoreFolder()")
        banner = page_said(browser)
        check("« Ouvrir le dossier » refused: its reason said in the page's banner, shown (D67, D121 4b-2b)", refused and banner.get("shown"), banner)
        browser.execute_script("window.__old = document.getElementById('meeting-details'); refresh()")
        wait_for(browser, lambda b: b.execute_script("const t = document.getElementById('meeting-details'); return !!t && t !== window.__old"), 10)
        check("drawn again: still open", (browser.execute_script(DETAILS) or {}).get("open") is True, browser.execute_script(DETAILS))
        browser.execute_script(f"location.hash = '#/meeting/{names[1]}'")
        other = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == names[1]
                         and b.execute_script(DETAILS), 10)
        check("another meeting opened: folded", other and browser.execute_script(DETAILS)["open"] is False, browser.execute_script(DETAILS))
        browser.execute_script(f"location.hash = '#/meeting/{names[0]}'")
        back = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == names[0]
                        and b.execute_script(DETAILS), 10)
        check("the first opened again: folded too", back and browser.execute_script(DETAILS)["open"] is False, browser.execute_script(DETAILS))
        browser.set_window_size(420, 800)
        browser.execute_script(f"location.hash = '#/meeting/{names[0]}'")
        wait_for(browser, lambda b: b.find_element(By.ID, "pane").is_displayed() and b.execute_script(PILL), 10)
        sideways = browser.execute_script("return document.documentElement.scrollWidth > window.innerWidth")
        check("420 px: the pill and « Détails » there, nothing overflowing sideways",
              browser.find_element(By.ID, "confidential-switch").is_displayed() and browser.execute_script(DETAILS) and not sideways, sideways)
        place = browser.execute_script(PLACE)
        check("420 px, on: a chip, its padlock and its word, as at every width (D144 2)", place["word"] is True and place["lock"] is True, place)
        cased("420 px", False)
        time.sleep(0.3)
        shot_themed(browser, "d121-details-420-light", "light")
        shot_themed(browser, "d121-details-420-dark", "dark")
        # Open at 420 px, for the v5 audit: its row may wrap, « Ouvrir le dossier » still at its own width.
        browser.find_element(By.CSS_SELECTOR, "#meeting-details > summary").click()
        wait_for(browser, lambda b: (b.execute_script(DETAILS) or {}).get("open") is True, 3)
        narrow = browser.execute_script(FOLDER)
        check("420 px, « Détails » open: « Ouvrir le dossier » at its own width, not stretched", narrow["width"] <= narrow["natural"] + 1, narrow)
        time.sleep(0.3)
        shot_themed(browser, "d121-details-open-420-light", "light")
        browser.find_element(By.CSS_SELECTOR, "#meeting-details > summary").click()
        wait_for(browser, lambda b: (b.execute_script(DETAILS) or {}).get("open") is False, 3)
        browser.set_window_size(1100, 800)
        time.sleep(0.3)
        shot_themed(browser, "d121-details-1100-light", "light")
        shot_themed(browser, "d121-details-1100-dark", "dark")
        for theme in ("light", "dark"):
            browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
            cased(f"1100 px, {theme}", True)
        browser.execute_script("document.documentElement.style.cssText = ''")
        browser.set_window_size(1920, 900)
        time.sleep(0.3)
        cased("1920 px", True)
        # The control focused gone with its card — the player's, its sound deleted —: the focus on the control before it that
        # can take it, « Détails »'s summary, never on one folded in it, whose focus() does nothing (WCAG 2.2 SC 2.4.3).
        browser.set_window_size(1100, 800)
        playable(meetings / names[1])
        browser.execute_script(f"location.hash = '#/meeting/{names[1]}'")
        ready = wait_for(browser, lambda b: b.execute_script("return document.getElementById('meeting').dataset.name") == names[1]
                         and b.execute_script("return !!document.getElementById('play')?.checkVisibility()"), 10)
        browser.execute_script("document.getElementById('play')?.focus()")
        held = browser.execute_script("return document.activeElement.id")
        (meetings / names[1] / "local.wav").unlink()
        browser.execute_script("refresh()")
        gone = wait_for(browser, lambda b: b.execute_script("return !document.getElementById('play') && !!document.getElementById('meeting-details')"), 10)
        wait_for(browser, lambda b: b.execute_script("return document.activeElement !== document.body"), 2)
        got = browser.execute_script("return [document.activeElement.id || document.activeElement.tagName, document.getElementById('meeting-details').open]")
        check("the player gone under the focus, « Détails » folded: the focus on its summary, never lost on what it folds",
              ready and held == "play" and gone and got == ["meeting-details-summary", False], (ready, held, gone, got))
    with Window(meetings, "en_US.UTF-8") as browser:
        browser.set_window_size(1100, 800)
        browser.execute_script(f"location.hash = '#/meeting/{names[0]}'")
        wait_for(browser, lambda b: b.execute_script(DETAILS) and b.execute_script(PILL), 10)
        cased("in English, 1100 px", True)
        details, pill = browser.execute_script(DETAILS), browser.execute_script(PILL)
        check("in English: « Meeting details », the pill « Confidential »",
              bool(details) and details["summary"] == "Meeting details" and bool(pill) and pill["name"] == "Confidential", (details, pill))


def sidebar_folded(now: dt.datetime) -> None:
    """AE. The sidebar folded by the user, and brought back; the window opened again as it was left (D61)."""
    print("AE. the sidebar folded by its button or Ctrl+B outside a text field, kept by the settings (D61)")
    meetings = WORK / "folding"
    for day in range(3):
        session(meetings / f"2026-10-2{day}_10-00", now - dt.timedelta(days=3 - day), 20, {"local.wav": 1000})
    shown = lambda b, id_: b.find_element(By.ID, id_).is_displayed()
    focused = lambda b: b.execute_script("return document.activeElement.id")
    ctrl_b = lambda b: ActionChains(b).key_down(Keys.CONTROL).send_keys("b").key_up(Keys.CONTROL).perform()
    window = Window(meetings, "fr_FR.UTF-8", "reminder = false\n")
    with window as browser:
        browser.set_window_size(1100, 800)
        wait_for(browser, lambda b: shown(b, "meeting"), 10)
        fold = browser.find_element(By.ID, "fold")
        check("the sidebar's button to fold it, named with its shortcut", shown(browser, "fold") and not shown(browser, "unfold")
              and fold.get_attribute("aria-label") == "Masquer la barre latérale" and fold.get_attribute("title") == "Masquer la barre latérale (Ctrl+B)",
              (fold.get_attribute("aria-label"), fold.get_attribute("title")))
        press(browser, "fold")
        folded = wait_for(browser, lambda b: not shown(b, "sidebar"), 5)
        pane = browser.execute_script("const r = document.getElementById('pane').getBoundingClientRect(); return [r.left, r.right, window.innerWidth]")
        check("folded: the pane takes the whole width", folded and pane[0] == 0 and abs(pane[1] - pane[2]) <= 1, pane)
        check("a button brings it back, the focus on it", shown(browser, "unfold") and focused(browser) == "unfold", focused(browser))
        saved = wait_for(browser, lambda b: "folded = true" in window.file.read_text(), 5)
        check("the settings keep it folded", saved, window.file.read_text())
        press(browser, "unfold")
        back = wait_for(browser, lambda b: shown(b, "sidebar") and not shown(b, "unfold"), 5)
        check("brought back by its button, the focus on the one that folds it", back and focused(browser) == "fold", focused(browser))
        check("and the settings keep it open", wait_for(browser, lambda b: "folded = false" in window.file.read_text(), 5), window.file.read_text())
        browser.execute_script("document.activeElement.blur()")
        ctrl_b(browser)
        check("Ctrl+B outside a text field folds it", wait_for(browser, lambda b: not shown(b, "sidebar"), 5))
        ctrl_b(browser)
        check("Ctrl+B again brings it back", wait_for(browser, lambda b: shown(b, "sidebar"), 5))
        browser.find_element(By.ID, "find").click()
        ctrl_b(browser)
        time.sleep(0.5)
        check("Ctrl+B in a text field leaves it as it is", shown(browser, "sidebar"))
        browser.execute_script("document.activeElement.blur()")
        ctrl_b(browser)
        wait_for(browser, lambda b: "folded = true" in window.file.read_text(), 5)
        browser.set_window_size(420, 400)
        browser.execute_script("location.hash = '#/'")
        narrow = wait_for(browser, lambda b: shown(b, "sidebar") and not shown(b, "pane"), 5)
        check("under 840 px, folded or not, the list is shown alone, with no button to fold it",
              narrow and not shown(browser, "fold") and not shown(browser, "unfold"))
    again = Window(meetings, "fr_FR.UTF-8", "reminder = false\nfolded = true\n")
    with again as browser:
        browser.set_window_size(1100, 800)
        opened = wait_for(browser, lambda b: shown(b, "meeting") and not shown(b, "sidebar") and shown(b, "unfold"), 10)
        check("the window opens again as it was left: folded", opened)
