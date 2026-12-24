"""The end-to-end scenario of the window's frame as D218's board 1 draws it: Settings' menu and the sidebar's words."""
from __future__ import annotations
import datetime as dt
import struct
import subprocess
import time
import zlib
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.keys import Keys
from e2e.look import axe_themed, contrast, shot_themed, themed
from e2e.report import check
from e2e.standins import WORK
from e2e.window import Window, session, wait_for


# Settings' menu as it is laid out: its list and the panel shown, each tab's box, whether its words are cut, what is chosen.
MENU = ("const l = document.querySelector('#settings [role=tablist]'), p = document.querySelector('#settings [role=tabpanel]:not([hidden])');"
        " if (!l || !p) return null; const box = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map(Math.round); };"
        " const t = [...l.querySelectorAll('[role=tab]')];"
        " return {list: box(l), panel: box(p), tabs: t.map(box), names: t.map((x) => x.textContent.trim()), said: l.getAttribute('aria-orientation'),"
        " cut: t.filter((x) => x.scrollWidth > x.clientWidth + 1 || x.scrollHeight > x.clientHeight + 1).map((x) => x.textContent),"
        " chosen: t.filter((x) => x.getAttribute('aria-selected') === 'true').map((x) => x.dataset.key), focus: document.activeElement?.dataset.key ?? null,"
        " wide: document.scrollingElement.scrollWidth > innerWidth}")


# The sidebar's frame: the recording's glyphs seen, its words, the search's, Settings' link and what is cut in it.
FRAME = ("const seen = (e) => !!e && e.getClientRects().length > 0; const r = document.getElementById('record'), f = document.getElementById('find'),"
         " s = document.getElementById('settings-link'); const words = s.querySelector('span');"
         " return {record: r.innerText.trim(), mic: seen(r.querySelector('.glyph')), dot: seen(r.querySelector('.dot')), find: f.placeholder,"
         " settings: seen(words) ? words.textContent : null, glyph: seen(s.querySelector('svg')), cut: [r, s].filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => e.id)}")


# The pane's width, and the tops of the two cards of each step that has a choice.
PAIRS = ("const top = (e) => Math.round(e.getBoundingClientRect().top);"
         " return [document.querySelector('.pane').clientWidth, [...document.querySelectorAll('#settings [role=tabpanel]:not([hidden]) .engine-cards.two')]"
         ".map((g) => [...g.querySelectorAll('.engine-card')].map(top)).filter((t) => t.length === 2)]")


# What the page's scrollbar takes from the window, what stands beside the pane, and the pane.
ROOM = ("const e = document.documentElement, p = document.querySelector('.pane').clientWidth;"
        " return {bar: innerWidth - e.clientWidth, side: e.clientWidth - p, pane: p, inner: innerWidth, scrolls: e.scrollHeight > innerHeight}")


# What a tab of Settings holds: the title of each of its cards, in order, read once the formats' own cards are drawn.
HOLDS = ("const p = document.getElementById(`settings-panel-${arguments[0]}`); if (!p || p.hidden || !document.querySelector('#formats .format-card')) return null;"
         " return [...p.querySelectorAll('h2')].filter((t) => t.checkVisibility()).map((t) => t.textContent.trim())")


def pixels(png: bytes) -> list[list[tuple[int, int, int]]]:
    """An element's own screenshot, 8 bits a channel, as its rows of colours: what is drawn, whatever the styles say."""
    at, data, head = 8, b"", None
    while at < len(png):
        size, kind = struct.unpack(">I4s", png[at:at + 8])
        body = png[at + 8:at + 8 + size]
        head = struct.unpack(">IIBBBBB", body) if kind == b"IHDR" else head
        data += body if kind == b"IDAT" else b""
        at += size + 12
    width, height, depth, colour = head[:4]
    if depth != 8 or colour not in (2, 6) or head[6]:
        raise RuntimeError(f"a screenshot this reader does not know: {head}")
    raw, step, rows = zlib.decompress(data), 3 if colour == 2 else 4, []
    above = bytearray(width * step)
    for y in range(height):
        start = y * (width * step + 1)
        kind, line = raw[start], bytearray(raw[start + 1:start + 1 + width * step])
        for x in range(len(line)):
            left, up, corner = line[x - step] if x >= step else 0, above[x], above[x - step] if x >= step else 0
            near = min((left, up, corner), key=lambda v: abs(left + up - corner - v))
            line[x] = (line[x] + (0, left, up, (left + up) // 2, near)[kind]) & 255
        rows.append([tuple(line[x:x + 3]) for x in range(0, len(line), step)])
        above = line
    return rows


def one_side_for_every_tab(meetings: Path, short: str, language: str, to) -> None:
    """At one size of the window the menu is on one side, whatever the tab, long enough to scroll or not (#1876): read where
    a scrollbar more or less moves the pane across the 800 px its column starts at. The scrollbar takes a place, as GNOME's
    « always show scrollbars » has it: this session's setting, read at the window's start, then put back."""
    setting = ["org.gnome.desktop.interface", "overlay-scrolling"]
    try:
        subprocess.run(["gsettings", "set", *setting, "false"], check=True, timeout=10)
        with Window(meetings, language, "reminder = false\n") as browser:
            browser.set_window_size(1100, 800)
            to(browser, "listening")
            room = browser.execute_script(ROOM)
            check(f"{short}, scrollbars always shown: « listening » scrolls, and the scrollbar takes its width from the page: what the next checks need (#1876)",
                  room["scrolls"] and room["bar"] > 0, room)
            for past in (0, room["bar"] // 2, room["bar"] - 1, room["bar"]):
                width, seen = 800 + room["side"] + past, {}
                browser.set_window_size(width, 800)
                wait_for(browser, lambda b: b.execute_script("return innerWidth") == width, 5)
                for key in ("recording", "listening", "after", "sharing", "storage", "general"):
                    to(browser, key)
                    menu, now = browser.execute_script(MENU), browser.execute_script(ROOM)
                    seen[key] = ["left" if menu["list"][2] <= menu["panel"][0] else "top", now["pane"], now["scrolls"], now["inner"]]
                print(f"        {short}, scrollbars always shown, {width} px: {seen}")
                check(f"{short}, scrollbars always shown, {width} px: the menu on one side for its six tabs, some scrolled and some not (#1876)",
                      {one[3] for one in seen.values()} == {width} and len({one[0] for one in seen.values()}) == 1
                      and {one[2] for one in seen.values()} == {True, False}, seen)
                if past == room["bar"] // 2:
                    for key in ("listening", "general"):
                        to(browser, key)
                        shot_themed(browser, f"eh-one-side-{key}-{short}-dark", "dark")
    finally:
        subprocess.run(["gsettings", "reset", *setting], check=False, timeout=10)


def settings_menu_beside(now: dt.datetime) -> None:
    """EH. D246: Settings' menu a column beside its panel where the pane holds both, a row above it at 420 px, « Après un
    enregistrement » a tab of its own, with « Formats » under it, « Moteurs » its three blocks alone; ↑ ↓ or → ← as it is laid out, `aria-orientation` saying so (WAI-ARIA APG's Tabs); the
    sidebar's « Enregistrer », « Chercher une réunion » and « Réglages » in words; the radio of a row to choose, and the
    chosen tab's line, at 3:1 on the drawn pixels (WCAG 2.2 SC 1.4.11). French and English, light and dark, 1280 and 420 px."""
    print("EH. Settings' menu in a column, a row at 420 px; the sidebar's words; the rows' radios at 3:1 (D246)")
    meetings = WORK / "menu-beside"
    session(meetings / (now - dt.timedelta(hours=2)).strftime("%Y-%m-%d_%H-%M"), now - dt.timedelta(hours=2), 3, {"local.wav": 1000})
    said = {
        "fr": ("fr_FR.UTF-8", ["Enregistrement", "Moteurs", "Après un enregistrement", "Partage", "Confidentialité", "Général"],
               ["Enregistrer", "Chercher une réunion", "Réglages"]),
        "en": ("en_US.UTF-8", ["Recording", "Engines", "After a recording", "Sharing", "Privacy", "General"],
               ["Record", "Search meetings", "Settings"]),
    }
    to = lambda b, key: (b.execute_script("location.hash = arguments[0]", f"#/settings/{key}"),
                         wait_for(b, lambda b: (b.execute_script(MENU) or {}).get("chosen") == [key], 10))
    pressed = lambda b, key: (ActionChains(b).send_keys(key).perform(), time.sleep(0.2), b.execute_script(MENU))[2]
    steps = {"fr": ["Transcription", "Voix", "Compte rendu"], "en": ["Transcription", "Voices", "Summary"]}

    def held_apart(browser, short: str, width: int) -> None:
        """« Engines » its three blocks and nothing else, « Formats » under « After a recording »; both read in each theme."""
        name = said[short][1][2]
        for key, titles in (("listening", steps[short]), ("after", [name, "Formats"])):
            to(browser, key)
            wait_for(browser, lambda b: b.execute_script(HOLDS, key) is not None, 5)
            got = browser.execute_script(HOLDS, key)
            check(f"{short}, {width} px: the tab « {key} » holds {titles}, in that order and nothing else (D246, D218's board 1)", got == titles, got)
            for theme in ("light", "dark"):
                browser.execute_script("document.activeElement?.blur()")
                shot_themed(browser, f"eh-{key}-{width}-{short}-{theme}", theme)
                if key == "after":
                    # The shot's layout audit measures what the window shows: the formats, under the fold, brought into it.
                    browser.execute_script("document.getElementById('formats').scrollIntoView({block: 'start'})")
                    shot_themed(browser, f"eh-formats-{width}-{short}-{theme}", theme)
                    browser.execute_script("scrollTo(0, 0)")
                found = axe_themed(browser, theme)
                check(f"{short}, {theme}, {width} px: the tab « {key} », no violation of axe's WCAG 2.2 A and AA rules (D246)", found == [], found)

    held = lambda got, key: got["chosen"] == [key] and got["focus"] == key
    for short, (language, names, words) in said.items():
        with Window(meetings, language, "reminder = false\n") as browser:
            size = browser.get_window_size()
            browser.set_window_size(1280, 900)
            to(browser, "after")
            wait_for(browser, lambda b: (b.execute_script(MENU) or {}).get("said") == "vertical", 3)
            wide = browser.execute_script(MENU)
            lefts, tops = {t[0] for t in wide["tabs"]}, [t[1] for t in wide["tabs"]]
            check(f"{short}, 1280 px: Settings' menu a column of 180 px on the left, its panel beside it from the same top; its six tabs under"
                  " one another, in order, no word cut (D246, D218's board 1)",
                  wide["names"] == names and len(lefts) == 1 and all(a[3] <= b[1] for a, b in zip(wide["tabs"], wide["tabs"][1:]))
                  and tops == sorted(tops) and abs(wide["list"][2] - wide["list"][0] - 180) <= 1 and wide["list"][2] <= wide["panel"][0]
                  and abs(wide["list"][1] - wide["panel"][1]) <= 1 and wide["cut"] == [] and not wide["wide"] and wide["said"] == "vertical", wide)
            inside = browser.execute_script(
                "const p = document.getElementById('after-title')?.closest('[role=tabpanel]');"
                " return [p?.id, p?.querySelectorAll('input[name=after]').length, document.querySelectorAll('#settings h2#after-title').length]")
            check(f"{short}: « {names[2]} » is a tab of its own, its three choices in it, said once (D246)", inside == ["settings-panel-after", 3, 1], inside)
            frame = browser.execute_script(FRAME)
            check(f"{short}: the sidebar says « {words[0]} » with a microphone, no dot at rest, « {words[1]} », and « {words[2]} » in words with its icon (D246)",
                  frame == {"record": words[0], "mic": True, "dot": False, "find": words[1], "settings": words[2], "glyph": True, "cut": []}, frame)
            # The window back in front draws the list anew: seen at the search's words, emptied here and written again by it.
            browser.execute_script("const s = document.getElementById('settings-link'); window.pressedParts = [...s.children];"
                                   " document.getElementById('find').placeholder = ''; window.dispatchEvent(new Event('focus'))")
            again = wait_for(browser, lambda b: b.execute_script("return document.getElementById('find').placeholder") == words[1], 5)
            kept = browser.execute_script("const now = [...document.getElementById('settings-link').children];"
                                          " return [now.length, now.length === pressedParts.length && now.every((e, i) => e === pressedParts[i])]")
            check(f"{short}: the window back in front, « {words[2]} » keeps its icon and its words' elements: a press begun on them is a click (D246)",
                  bool(again) and kept == [2, True], [bool(again), kept])
            browser.execute_script("document.querySelector('#settings [role=tab][data-key=after]').focus({focusVisible: true})")
            down, up = pressed(browser, Keys.ARROW_DOWN), pressed(browser, Keys.ARROW_UP)
            across = pressed(browser, Keys.ARROW_RIGHT)
            last, first = pressed(browser, Keys.END), pressed(browser, Keys.HOME)
            check(f"{short}, in the column: ↓ the next tab, ↑ back, → nothing, End the last, Home the first (WAI-ARIA APG)",
                  held(down, "sharing") and held(up, "after") and held(across, "after") and held(last, "general") and held(first, "recording"),
                  [[got["chosen"], got["focus"]] for got in (down, up, across, last, first)])
            to(browser, "after")
            for theme in ("light", "dark"):
                browser.execute_script("document.activeElement?.blur()")
                with themed(browser, theme):
                    drawn = {what: pixels(browser.execute_script(f"return document.querySelector(\"{one}\")").screenshot_as_png)
                             for what, one in (("radio", "#settings .choice input:not(:checked)"), ("tab", "#settings [role=tab][aria-selected=true]"))}
                # The corner of each box is out of its rounded shape: the ground it stands on.
                ratios = {what: round(max(contrast(rows[0][0], dot) for dot in rows[len(rows) // 2][:4]), 2) for what, rows in drawn.items()}
                print(f"        {short}, {theme}: the unchecked radio's ring {ratios['radio']}:1, the chosen tab's line {ratios['tab']}:1")
                check(f"{short}, {theme}: a row's unchecked radio and the chosen tab's line at 3:1 at least on the drawn pixels (WCAG 2.2 SC 1.4.11)",
                      all(ratio >= 3 for ratio in ratios.values()), ratios)
            held_apart(browser, short, 1280)
            # Each side of the width the column starts at, the pane 800 px: 1100 px is the window's first size.
            to(browser, "listening")
            sides = {}
            for width, way in ((1100, "vertical"), (1080, "vertical"), (1070, "horizontal")):
                browser.set_window_size(width, 800)
                wait_for(browser, lambda b: (b.execute_script(MENU) or {}).get("said") == way, 5)
                sides[width] = [browser.execute_script(MENU)["said"], *browser.execute_script(PAIRS)]
                if width == 1100:
                    shot_themed(browser, f"eh-menu-1100-{short}-light", "light")
            check(f"{short}: the menu a column from a pane of 800 px, the window's first size included, a row under it; the two cards of a step side"
                  " by side in each (D246, #944)",
                  [sides[width][0] for width in sides] == ["vertical", "vertical", "horizontal"] and sides[1080][1] >= 800 > sides[1070][1]
                  and all(pairs and all(top == other for top, other in pairs) for _, _, pairs in sides.values()), sides)
            browser.set_window_size(1100, 800)
            wait_for(browser, lambda b: (b.execute_script(MENU) or {}).get("said") == "vertical", 5)
            browser.execute_script("scrollTo(0, 600)")
            time.sleep(0.3)
            scrolled, by = browser.execute_script(MENU), browser.execute_script("return Math.round(scrollY)")
            check(f"{short}: the panel scrolled, the column of the menu stays whole in the window (D246)",
                  by > 0 and all(0 <= t[1] and t[3] <= 800 for t in scrolled["tabs"]) and scrolled["panel"][1] < 0, [by, scrolled])
            browser.execute_script("scrollTo(0, 0)")
            to(browser, "after")
            browser.set_window_size(420, 700)
            wait_for(browser, lambda b: (b.execute_script(MENU) or {}).get("said") == "horizontal", 5)
            narrow = browser.execute_script(MENU)
            check(f"{short}, 420 px: the menu a row above its panel, its six tabs inside the page, no word cut (D246, WCAG 1.4.10)",
                  narrow["names"] == names and narrow["said"] == "horizontal" and narrow["list"][3] <= narrow["panel"][1] and narrow["cut"] == []
                  and not narrow["wide"] and all(0 <= t[0] and t[2] <= 420 for t in narrow["tabs"]) and len({t[1] for t in narrow["tabs"]}) < 6, narrow)
            browser.execute_script("document.querySelector('#settings [role=tab][data-key=after]').focus({focusVisible: true})")
            on, back, under = pressed(browser, Keys.ARROW_RIGHT), pressed(browser, Keys.ARROW_LEFT), pressed(browser, Keys.ARROW_DOWN)
            check(f"{short}, in the row: → the next tab, ← back, ↓ nothing (WAI-ARIA APG)",
                  held(on, "sharing") and held(back, "after") and held(under, "after"), [[got["chosen"], got["focus"]] for got in (on, back, under)])
            held_apart(browser, short, 420)
            browser.set_window_size(size["width"], size["height"])
    for short, (language, _, _) in said.items():
        one_side_for_every_tab(meetings, short, language, to)
