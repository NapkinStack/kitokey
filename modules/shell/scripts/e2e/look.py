"""The window's e2e: look (moved from e2e_window.py, D234)."""
from __future__ import annotations
import hashlib
import json
import os
import re
import subprocess
import time
from contextlib import contextmanager
from pathlib import Path
from selenium.webdriver.common.action_chains import ActionChains
from selenium.webdriver.common.keys import Keys
from e2e.report import check
from e2e.standins import PRIVATE, WORK
from e2e.window import Window, wait_for


# Whatever of Settings goes past its card or the window: each element's box measured, and a box
# whose text spills past it — not the page's scroll alone, which saw nothing at 420 px (#782).
SETTINGS_OVERFLOW = """const out = [], width = document.documentElement.clientWidth;
for (const card of document.querySelectorAll('#settings > *')) {
  if (!card.getClientRects().length) continue;
  const c = card.getBoundingClientRect();
  if (c.left < -0.5 || c.right > width + 0.5) out.push(`card ${card.id || card.className}: ${Math.round(c.left)}–${Math.round(c.right)} of ${width}`);
  for (const e of card.querySelectorAll('*')) {
    if (e.tagName === 'OPTION' || !e.getClientRects().length) continue;
    const r = e.getBoundingClientRect();
    // A box that holds more than its width — spilling, hidden or scrolled —, but a field, which scrolls its own text.
    const spills = !['INPUT', 'SELECT', 'TEXTAREA'].includes(e.tagName) && e.clientWidth > 0 && e.scrollWidth > e.clientWidth + 1;
    if (r.width > 0 && (r.left < c.left - 0.5 || r.right > c.right + 0.5) || spills)
      out.push(`${e.id || e.className || e.tagName}: ${Math.round(r.left)}–${Math.round(r.right)} in ${Math.round(c.left)}–${Math.round(c.right)}${spills ? ', spills' : ''}`);
  }
}
return out.slice(0, 12)"""


# The page's ground in each theme: light, `--ground`; dark, the canvas (`--color-canvas`, #0F1115), one step under a
# card's surface (D170, `ui/window.css`).
GROUND = {"light": "rgb(242, 244, 247)", "dark": "rgb(15, 17, 21)"}


TOKEN_COLOUR = ("const token = (name, inside = document.body) => { const t = document.createElement('i');"
                " t.style.color = 'var(' + name + ')'; inside.append(t); const c = getComputedStyle(t).color; t.remove(); return c; };")


def empty_led(browser, name: str, ready: bool = False) -> None:
    """D150 (the UX audit's M5): the empty pane, with no meeting or at the first run's end, leads with one primary
    action, « Enregistrer », the design system's `.button.primary`; the example a secondary button beside it (D163, was D155's ghost); its card's words holding no
    folder, said apart, under it (v5's `p-empty`; Granola's home: one call to action). `ready`, the first run's end: no
    card and no line of the folder (D218's board 7)."""
    led = browser.execute_script(
        "const e = document.getElementById('empty'), c = document.getElementById('none')?.parentElement, f = document.getElementById('empty-folder');"
        " if (!e || e.hidden || !c) return null; const x = document.getElementById('empty-example');"
        " return {primary: [...e.querySelectorAll('.button.primary')].filter((b) => b.checkVisibility()).map((b) => b.id),"
        " example: x ? [x.classList.contains('secondary') && !x.classList.contains('ghost'), x.classList.contains('button')] : null,"
        " card: c.classList.contains('card'), folder: !!f && !c.contains(f) && e.contains(f), folderShown: !!f && f.checkVisibility(), said: f?.textContent ?? null, words: e.textContent}")
    # No path anywhere in the pane's words: no « / » nor « \\ » between two names, no « Dossier personnel », no « ~ ».
    path = led is not None and bool(re.search(r"\w\s?[/\\]\s?\w|Dossier personnel|Home folder|~", led["words"]))
    check(f"{name}: one primary action in the pane, « Enregistrer », the example a secondary button (D163), {'no card, no line of the folder (D218 7)' if ready else 'under the card that the meetings stay on this computer'}, no path in the pane (D150, v5's p-empty)",
          led is not None and led["primary"] == ["empty-record"] and led["example"] == [True, True] and led["folder"] and not path
          and led["card"] != ready and led["folderShown"] != ready
          and (ready or led["said"] in ("Vos réunions restent sur cet ordinateur.", "Your meetings stay on this computer.")), led)
    # D171 (the audit's V2; Linear's and Notion's empty states: an action says it is one): the example a secondary button
    # with a leading glyph, hidden from a screen reader, its words in the text's colour at 4.5:1 at least on its ground,
    # light then dark (WCAG 2.2 SC 1.4.3).
    read = (TOKEN_COLOUR + "const x = document.getElementById('empty-example'); if (!x || !x.checkVisibility()) return null;"
            " const text = token('--color-text');"
            " const g = x.firstElementChild, s = getComputedStyle(x);"
            " return {glyph: !!g && g.tagName.toLowerCase() === 'svg' && g.getAttribute('aria-hidden') === 'true' && g.getBoundingClientRect().width > 0"
            "  && g.getBoundingClientRect().right <= (x.querySelector('span')?.getBoundingClientRect().left ?? 0) + 0.5,"
            " colour: s.color, text, ground: s.backgroundColor}")
    rgb = lambda text: [float(n) for n in re.findall(r"[\d.]+", text)[:3]]
    seen = {}
    for theme in ("light", "dark"):
        forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
        if forced:
            browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
            # The button's ground is a transition: read once it has ended, not as it passes (1.14:1 read on a loaded runner).
            wait_for(browser, lambda b: b.execute_script("return !document.getElementById('empty-example')?.getAnimations().length"), 3)
        got = browser.execute_script(read)
        if got:
            got["ratio"] = round(contrast(rgb(got["colour"]), rgb(got["ground"])), 2)
        seen[theme] = got
        if forced:
            browser.execute_script("document.documentElement.style.cssText = ''")
    check(f"{name}: the example a secondary button with a leading glyph, its words in the text's colour at 4.5:1 at least, light and dark (D171, criterion 1)",
          all(g and g["glyph"] and g["colour"] == g["text"] and g["ratio"] >= 4.5 for g in seen.values()), seen)


def tabs_underlined(browser, root: str, name: str) -> None:
    """D154: the one tab component, as v5 draws the meeting's tabs, read in each theme from the computed styles — the
    list a 1 px `--color-divider` line under it and no ground, the chosen tab a 2 px `--color-accent` line, no tab a
    side border (WCAG 2.2 SC 1.4.11: the chosen state on a line of 3:1 at least, not on a band of 1.05:1)."""
    read = (TOKEN_COLOUR + "const l = document.querySelector(arguments[0] + ' [role=tablist]'); if (!l) return null;"
            " const role = (r) => token(r, l);"
            " const s = getComputedStyle(l), tabs = [...l.querySelectorAll('[role=tab]')];"
            " const side = (t) => { const c = getComputedStyle(t); return [c.borderLeftStyle === 'none' || parseFloat(c.borderLeftWidth) === 0, c.borderRightStyle === 'none' || parseFloat(c.borderRightWidth) === 0]; };"
            " const under = (t) => { const c = getComputedStyle(t); return c.borderBottomStyle === 'none' ? [0, null] : [parseFloat(c.borderBottomWidth), c.borderBottomColor]; };"
            " return {shown: l.getClientRects().length > 0, list: [parseFloat(s.borderBottomWidth), s.borderBottomStyle, s.borderBottomColor === role('--color-divider'), s.backgroundColor, s.backgroundImage],"
            " chosen: tabs.filter((t) => t.getAttribute('aria-selected') === 'true').map((t) => { const [w, c] = under(t); return [w, c === role('--color-accent')]; }),"
            " sides: tabs.map(side).flat().every(Boolean)}")
    was = browser.execute_script("return document.documentElement.getAttribute('data-theme')")
    got = {}
    for theme in ("light", "dark"):
        browser.execute_script("document.documentElement.setAttribute('data-theme', arguments[0])", theme)
        got[theme] = browser.execute_script(read, root)
    browser.execute_script("const r = document.documentElement; if (arguments[0] === null) r.removeAttribute('data-theme'); else r.setAttribute('data-theme', arguments[0])", was)
    check(f"{name}: one tab component in both themes, its list a 1 px divider line and no ground, the chosen tab a 2 px accent line, no side border (D154, WCAG 1.4.11)",
          all(g and g["shown"] and g["list"] == [1.0, "solid", True, "rgba(0, 0, 0, 0)", "none"] and g["chosen"] == [[2.0, True]] and g["sides"]
              for g in got.values()), got)


def buttons_fit(browser, root: str, name: str) -> None:
    """WCAG 2.2 SC 1.4.10, reflow (#1544, the v5 audit's B1): at a narrow width, each button shown under `root` holds its
    words — none runs out of its own box nor out of its card's — and the page scrolls no way but down."""
    got = browser.execute_script(
        "const root = document.querySelector(arguments[0]); if (!root) return null;"
        " const out = [...root.querySelectorAll('.button')].filter(b => b.getClientRects().length && b.checkVisibility()).flatMap(b => {"
        "  const box = b.getBoundingClientRect(), card = (b.closest('.card') || document.documentElement).getBoundingClientRect(), bad = [];"
        "  if (b.scrollWidth > b.clientWidth + 1) bad.push('its words run out ' + b.scrollWidth + ' > ' + b.clientWidth);"
        "  if (box.left < card.left - 0.5 || box.right > card.right + 0.5) bad.push('out of its card ' + Math.round(box.right) + ' > ' + Math.round(card.right));"
        "  return bad.length ? [(b.id || b.textContent.trim()) + ': ' + bad.join(', ')] : []; });"
        " const page = document.scrollingElement;"
        " if (page.scrollWidth > page.clientWidth) out.push('the page scrolls sideways ' + page.scrollWidth + ' > ' + page.clientWidth);"
        " return out;", root)
    check(f"{name}: at {browser.get_window_size()['width']} px each button holds its words inside its card, the page never scrolls sideways (WCAG 2.2 SC 1.4.10)",
          got == [], got)


def fetch_measured(browser, at: str, seconds: float = 6, risen=lambda: None) -> dict:
    """D165 criterion 2: the button `at` (a CSS selector) read at rest, reached and pressed, then read each 0.1 s while its
    fetch comes — its role, name, value, box, the words beside it and whether it holds the focus — until it is gone or
    `seconds` have passed. `risen`: called once two values were read, or at the end — what a server that keeps the
    file's last bytes until then waits for, the page reading each second and a half whatever the server's pace."""
    read = ("const e = document.querySelector(arguments[0]); if (!e) return null; const r = e.getBoundingClientRect();"
            " const says = document.getElementById(e.getAttribute('aria-describedby') || '');"
            " return {tag: e.tagName.toLowerCase(), role: e.getAttribute('role'), label: e.getAttribute('aria-label'),"
            " now: e.getAttribute('aria-valuenow'), box: [r.x + scrollX, r.y + scrollY, r.width, r.height], text: e.textContent.trim(),"
            " says: says ? says.textContent : null, focused: document.activeElement === e}")
    rest = browser.execute_script(read, at)
    browser.execute_script("const e = document.querySelector(arguments[0]); e.focus(); e.click()", at)
    seen, start = [], time.monotonic()
    while time.monotonic() < start + seconds:
        got = browser.execute_script(read, at)
        if got is None:
            break
        if got["role"] == "progressbar":
            seen.append(dict(got, t=round(time.monotonic() - start, 2)))
            if len({s["now"] for s in seen}) >= 2:
                risen()
        time.sleep(0.1)
    risen()
    return {"rest": rest, "seen": seen}


def measured_where_asked(got: dict, task: str, rising: bool = True) -> bool:
    """D165 criterion 2: pressed, the button's box (± 1 px in x, y, width and height) became a progressbar named by its
    task, its value rising, the bytes said beside it; the focus that pressed it on it, never on the page's start
    (WCAG 2.2 SC 2.4.3, D101; ines on #1572)."""
    rest, seen = got["rest"], got["seen"]
    values = [int(s["now"]) for s in seen if s["now"] is not None]
    return (bool(rest) and rest["tag"] == "button" and rest["role"] is None and bool(seen)
            and all(s["label"] == task and abs(a - b) <= 1 for s in seen for a, b in zip(s["box"], rest["box"]))
            and len(values) == len(seen) and values == sorted(values) and (not rising or len(set(values)) >= 2)
            and all(s["says"] and re.match(r"\d[\d,.]* \S+ (sur|of) \d", s["says"]) for s in seen)
            and all(s["focused"] for s in seen))


def nothing_private(browser, name: str) -> None:
    """Before a screenshot: the window's words hold no folder of the machine's."""
    text = browser.execute_script("return document.body.innerText")
    found = [private for private in PRIVATE if private in text]
    check(f"{name}: no folder of the machine's in the window's words", not found, found)


# D157: nothing drawn over anything else. After every `shot()`, the page as drawn is measured with getBoundingClientRect,
# the approach of Galen Framework's « near / inside / no overlap » layout specs (axe has no such rule):
#  - overlaps: two visible boxes (controls, labels, chips, headings, paragraphs, the text a card draws: D195) that intersect, neither inside the
#    other nor a label and its own control, both on the same layer (a menu, a toast, a tooltip over the page is meant);
#  - rings: in an open dialog, each focusable focused in turn under the keyboard's [data-keys], its outline box
#    (width + offset, on the card that draws it) against the boxes around it, and against an ancestor that clips it;
#    on a page, the element that has the focus only. The focus and [data-keys] are put back as they were;
#  - glued: a label's words closer than 8 px (--sp-2) to its control on one line, or 4 px (--sp-1) above it;
#  - gaps: in an open dialog, the vertical space between its visible rows, flagged under 12 px (--sp-3);
#  - cards: sibling engine or option cards whose same parts do not sit at the same height (more than 1 px apart);
#  - doubles: in an open dialog, a focused control drawing its own ring inside a box that rings it too (the audit's S4).
# Not measured: a closed <details>' content outside its summary (WebKitGTK gives it boxes), what checkVisibility() calls
# unrendered. The probe and its triage: the design audit of 2026-12-06 (§4, S1–S8).
LAYOUT_AUDIT = r"""
const dialog = document.querySelector('dialog[open]');
const root = dialog || document.body;
const LAYERED = '.menu, .toast, [role=tooltip], .tip, dialog[open], [role=menu], [role=listbox]';
const SEL = 'button, a[href], input:not([type=hidden]), select, textarea, label, [role=tab], [role=radio], [role=slider],'
  + ' summary, .chip, h1, h2, h3, h4, p, :is(.engine-card, .option-card) span';
const name = (e) => (e.id ? '#' + e.id : e.tagName.toLowerCase()
    + (typeof e.className === 'string' && e.className.trim() ? '.' + e.className.trim().split(/\s+/).join('.') : ''))
  + ' «' + (e.getAttribute('aria-label') || e.textContent || e.value || '').trim().replace(/\s+/g, ' ').slice(0, 32) + '»';
const meet = (a, b) => ({ left: Math.max(a.left, b.left), top: Math.max(a.top, b.top),
  right: Math.min(a.right, b.right), bottom: Math.min(a.bottom, b.bottom) });
const empty = (r) => r.right - r.left < 1 || r.bottom - r.top < 1;
const clipOf = (e) => {
  let r = { left: 0, top: 0, right: innerWidth, bottom: innerHeight };
  for (let p = e.parentElement; p && p !== document.documentElement; p = p.parentElement) {
    const s = getComputedStyle(p);
    if (s.overflowX !== 'visible' || s.overflowY !== 'visible') r = meet(r, p.getBoundingClientRect());
  }
  return r;
};
const shown = (e) => {
  // Folded away: a closed <details>' content (WebKitGTK 2.54 gives it boxes; the 9f5f1af run flagged 61 such overlaps),
  // or what the engine says is not rendered (checkVisibility, WebKit ≥ 2.44).
  const fold = e.closest('details:not([open])');
  if (fold && !e.closest('summary')) return null;
  if (e.checkVisibility && !e.checkVisibility({ contentVisibilityAuto: true, opacityProperty: true, visibilityProperty: true })) return null;
  const s = getComputedStyle(e);
  if (s.visibility === 'hidden' || Number(s.opacity) === 0 || s.display === 'contents') return null;
  const own = e.getBoundingClientRect();
  if (own.width < 1 || own.height < 1) return null;
  const seen = meet(own, clipOf(e));
  return empty(seen) ? null : seen;
};
const cuts = (a, b) => Math.min(a.right, b.right) - Math.max(a.left, b.left) > 0.5
  && Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 0.5;
const related = (a, b) => a.contains(b) || b.contains(a) || (a.tagName === 'LABEL' && a.control === b)
  || (b.tagName === 'LABEL' && b.control === a);
const layer = (e) => e.closest(LAYERED);
const boxes = [...root.querySelectorAll(SEL)].map((e) => [e, shown(e)]).filter(([, r]) => r);
const out = { root: dialog ? name(dialog) : 'page', boxes: boxes.length, overlaps: [], rings: [], clipped: [], glued: [], gaps: [], cards: [], doubles: [] };
const px = (n) => Math.round(n * 10) / 10;
for (let i = 0; i < boxes.length; i++) {
  for (let j = i + 1; j < boxes.length; j++) {
    const [a, ra] = boxes[i], [b, rb] = boxes[j];
    if (related(a, b) || layer(a) !== layer(b)) continue;
    if (cuts(ra, rb)) out.overlaps.push([name(a), name(b), px(Math.min(ra.right, rb.right) - Math.max(ra.left, rb.left)) + 'x'
      + px(Math.min(ra.bottom, rb.bottom) - Math.max(ra.top, rb.top))]);
  }
}
// Rings: focus each focusable of the dialog (or the page's focused element), read the outline its owner draws.
const keyed = document.documentElement.hasAttribute('data-keys');
const back = document.activeElement;
const focusables = dialog
  ? [...dialog.querySelectorAll('button, a[href], input:not([type=hidden]), select, textarea, summary, [tabindex]:not([tabindex="-1"])')].filter((e) => shown(e) && !e.disabled)
  : (back && back !== document.body && shown(back) ? [back] : []);
document.documentElement.setAttribute('data-keys', '');
for (const f of focusables) {
  if (f !== document.activeElement) f.focus({ preventScroll: true });
  const owner = f.matches('.engine-card input, .option-card input') ? f.closest('.engine-card, .option-card') : f;
  // One ring per focus: a box around the control that rings it, and the control's own ring as well, is two.
  const drawn = (e) => { const t = getComputedStyle(e); return t.outlineStyle !== 'none' && parseFloat(t.outlineWidth) > 0; };
  if (drawn(f)) {
    for (let up = f.parentElement; up && up !== dialog && up !== document.body; up = up.parentElement) {
      if (drawn(up)) { out.doubles.push([name(up), name(f), 'two rings']); break; }
    }
  }
  const s = getComputedStyle(owner);
  // A window without the system's focus draws no :focus ring: the design system's (2 px + 2 px offset) assumed then.
  const assumed = s.outlineStyle === 'none' && !document.hasFocus();
  if (s.outlineStyle === 'none' && !assumed) continue;
  const reach = assumed ? 4 : parseFloat(s.outlineWidth) + parseFloat(s.outlineOffset);
  if (!(reach > 0)) continue;
  // A control its scroll box holds partly out of sight is scrolled in by its focus: its ring is judged there, as the
  // keyboard's user sees it (D264), against its box and against its neighbours, the page then put back.
  const holders = [];
  for (let p = owner.parentElement; p; p = p.parentElement) if (p.scrollHeight > p.clientHeight || p.scrollWidth > p.clientWidth) holders.push([p, p.scrollLeft, p.scrollTop]);
  const own = owner.getBoundingClientRect(), seen = meet(own, clipOf(owner));
  const brought = seen.bottom - seen.top < own.height - 0.5 || seen.bottom + reach > clipOf(owner).bottom || seen.top - reach < clipOf(owner).top;
  if (brought) owner.scrollIntoView({ block: 'nearest', behavior: 'instant' });
  const at = owner.getBoundingClientRect(), box = clipOf(owner);
  const cut = at.left - reach < box.left - 0.5 || at.top - reach < box.top - 0.5 || at.right + reach > box.right + 0.5 || at.bottom + reach > box.bottom + 0.5;
  const ring = { left: at.left - reach, top: at.top - reach, right: at.right + reach, bottom: at.bottom + reach };
  if (cut)
    out.clipped.push([name(owner), 'ring ' + px(reach) + ' px cut by its scroll or overflow box']);
  for (const [b, before] of boxes) {
    if (owner.contains(b) || b.contains(owner) || related(f, b) || layer(b) !== layer(owner)) continue;
    const rb = brought ? shown(b) : before;
    if (rb && cuts(ring, rb)) out.rings.push([name(owner), name(b), 'ring ' + px(reach) + ' px' + (assumed ? ' (assumed)' : '')]);
  }
  for (const [p, left, top] of holders) p.scrollTo({ left, top, behavior: 'instant' });
}
if (back && back.focus) back.focus({ preventScroll: true });
if (!keyed) document.documentElement.removeAttribute('data-keys');
// Glued: a label's own words against its control.
for (const label of root.querySelectorAll('label')) {
  const control = label.control;
  if (!control || !shown(label) || !shown(control)) continue;
  const words = label.contains(control)
    ? [...label.children].find((c) => !c.contains(control) && c.textContent.trim() && shown(c))
    : label;
  if (!words || words.closest('.engine-card, .option-card')) continue;
  const w = words.getBoundingClientRect(), c = control.getBoundingClientRect();
  const sameLine = Math.min(w.bottom, c.bottom) - Math.max(w.top, c.top) > 0;
  const gap = sameLine ? Math.max(c.left - w.right, w.left - c.right) : c.top - w.bottom;
  // Judged on the whole pixel a screen at 1x draws, said to 0.1 px: WebKit lays out in 1/64 px, and a gap of --sp-2
  // read 7.98 (#1533, green6), then 7.9 once main moved (green8b) — both drawn as 8.
  if (Math.round(gap) < (sameLine ? 8 : 4)) out.glued.push([name(words), name(control), (sameLine ? 'beside ' : 'above ') + px(gap) + ' px']);
}
// Gaps: an open dialog's rows.
if (dialog) {
  const rows = [...dialog.children].filter((e) => shown(e));
  // A row with no ground of its own is seen from what it holds: its padding is space (D264, a dialog whose dates scroll
  // between its head and its buttons).
  const inside = (e, side) => { const s = getComputedStyle(e); return s.backgroundColor === 'rgba(0, 0, 0, 0)' && parseFloat(s.borderLeftWidth) === 0 ? parseFloat(s[`padding${side}`]) : 0; };
  for (let i = 1; i < rows.length; i++) {
    const gap = rows[i].getBoundingClientRect().top + inside(rows[i], 'Top') - rows[i - 1].getBoundingClientRect().bottom + inside(rows[i - 1], 'Bottom');
    out.gaps.push([name(rows[i - 1]), name(rows[i]), px(gap)]);
  }
  out.gaps = out.gaps.filter(([, , g]) => g < 12);
}
// Cards: the same part at the same height across siblings.
for (const group of root.querySelectorAll('.engine-cards, .option-cards')) {
  const cards = [...group.querySelectorAll('.engine-card, .option-card')].filter((c) => shown(c));
  const rows = new Map();
  for (const c of cards) {
    const top = c.getBoundingClientRect().top;
    for (const part of c.querySelectorAll('.name, .title, .where, .state, .says, details')) {
      if (!shown(part)) continue;
      const key = part.matches('details') ? 'details' : part.className.split(' ')[0];
      if (!rows.has(key)) rows.set(key, []);
      rows.get(key).push([name(c), px(part.getBoundingClientRect().top - top)]);
    }
  }
  for (const [key, at] of rows) {
    const tops = at.map(([, t]) => t);
    const sameRow = new Set(cards.map((c) => Math.round(c.getBoundingClientRect().top))).size === 1;
    if (sameRow && tops.length > 1 && Math.max(...tops) - Math.min(...tops) > 1) out.cards.push([key, at]);
  }
}
return out;
"""


# What is meant to touch, each with its reason (D157; the coordinator's or the decider's word for any other entry): an
# item whose two boxes are these is not a fault. A selector is an id (« #x ») or a class (« .x ») of the box's element.
LAYOUT_ALLOWED = [
    # The palette's field and its list are one surface, the list drawn flush under the field (D128b).
    ("#palette-list", ".palette-field"),
    # The small bar's context field holds its clear button inset, as a search field does.
    ("#small-context-clear", "#small-next-context"),
]


def layout_is(said: str, selector: str) -> bool:
    """Whether a box LAYOUT_AUDIT names (« tag.class.class «words» » or « #id «words» ») is the selector's."""
    box = said.split(" «")[0]
    return box == selector if selector.startswith("#") else selector[1:] in box.split(".")[1:]


# The page at rest, for what measures it: a promise kept once every CSS animation and transition that ends has ended. Those
# that loop for ever (a recording's beat) are not waited for, nor a paused one, nor one on an element drawn nowhere:
# WebKitGTK leaves the `finished` promise of a transition inside a closed <details> pending for ever, its time running past
# its end (D156: « Détails de la réunion »'s buttons, then folded, their ground's 90 ms at 3049 ms, VE's axe timed out
# twice), and what is not rendered cannot change what is measured. Told by `checkVisibility()` (CSSOM View), not by a box:
# WebKitGTK gives buttons folded away a client rect all the same (D156's diag3: 1 rect, checkVisibility false).
# Two frames more once something has moved: at its end, WebKitGTK says « finished » a dialog it still reads near the size it
# popped in from, for one frame (12 px read 11.81 at 331 ms of its 320, then 12).
AT_REST = ("(async () => { const moving = document.getAnimations().filter((a) => ['running', 'finished'].includes(a.playState) && a.effect?.getTiming().iterations !== Infinity"
           " && (!(a.effect?.target instanceof Element) || a.effect.target.checkVisibility()));"
           " await Promise.all(moving.map((a) => a.finished.catch(() => null)));"
           " if (moving.length) await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn))); })()")


def layout_found(browser) -> dict:
    """What LAYOUT_AUDIT finds on the page at rest: a dialog popping in is drawn from 98 % of its size, and its rows
    12 px apart then read 11.76 to 11.99, never at rest (e2e 51946432709: 11.9)."""
    return browser.execute_script(f"return {AT_REST}.then(() => {{ {LAYOUT_AUDIT} }})")


def layout_audit(browser, name: str) -> None:
    """D157: the shot's layout measured (LAYOUT_AUDIT), one check per shot naming each fault, LAYOUT_ALLOWED's pairs left out."""
    found = layout_found(browser)
    allowed = lambda item: any((layout_is(item[0], a) and layout_is(item[1], b)) or (layout_is(item[0], b) and layout_is(item[1], a))
                               for a, b in LAYOUT_ALLOWED)
    faults = {kind: [item for item in found[kind] if kind in ("clipped", "cards", "doubles") or not allowed(item)]
              for kind in ("overlaps", "rings", "clipped", "glued", "gaps", "cards", "doubles")}
    faults = {kind: items for kind, items in faults.items() if items}
    check(f"{name}: nothing drawn over anything else — no overlap, no ring reaching a box or cut, one ring per focus, no glued"
          " label, a dialog's rows 12 px apart, sibling cards aligned (D157)", not faults, faults)


# Boxes of a page taller and wider than the window, a button in each: flush in a box that hides what passes it, half out of
# a box that scrolls both ways, another button just under that box, half under the window's foot, and two 2 px apart. What
# its rings reach is read among its own boxes: the page's lie under it.
RING_WITNESS = """const w = document.createElement('div'); w.id = 'ring-witness';
w.style.cssText = 'position:absolute;left:0;top:0;width:calc(100vw + 400px);height:calc(100vh + 400px)';
const box = (id, style, inner) => { const b = document.createElement('div'); b.style.cssText = 'position:absolute;' + style;
  const c = document.createElement('button'); c.id = id; c.style.cssText = 'position:absolute;margin:0;width:60px;height:30px;outline:2px solid;outline-offset:2px;scroll-margin:8px;' + inner; b.append(c); w.append(b); return b; };
box('ring-cut', 'left:40px;top:40px;width:60px;height:30px;overflow:hidden', 'left:0;top:0');
const s = box('ring-scrolled', 'left:200px;top:40px;width:120px;height:80px;overflow:auto', 'left:95px;top:65px');
const room = document.createElement('div'); room.style.cssText = 'width:400px;height:400px'; s.append(room);
box('ring-under', 'left:200px;top:124px;width:120px;height:30px', 'left:60px;top:0');
box('ring-near', 'left:400px;top:40px;width:60px;height:30px', 'left:0;top:0');
box('ring-beside', 'left:462px;top:40px;width:60px;height:30px', 'left:0;top:0');
box('ring-foot', 'left:40px;top:calc(100vh - 15px);width:200px;height:200px', 'left:20px;top:0');
document.body.append(w); s.scrollTo({ left: 5, top: 3, behavior: 'instant' });"""


def ring_audit_sees(browser, name: str) -> None:
    """LAYOUT_AUDIT's own witness (D264): a ring its box really cuts is still flagged, as one that reaches a neighbour; one a
    scroll box or the window holds partly out of sight is not, nor said to reach what is past that box, where it is never
    drawn; and every scroll is put back, the document's too."""
    scrolls = ("const s = document.getElementById('ring-scrolled').parentElement, d = document.scrollingElement, at = document.getElementById(arguments[0]).getBoundingClientRect();"
               " return [s.scrollLeft, s.scrollTop, d.scrollLeft, d.scrollTop, document.body.scrollLeft, document.body.scrollTop, at.left, at.top]")
    got = {}
    try:
        browser.execute_script(RING_WITNESS)
        for one in ("ring-cut", "ring-scrolled", "ring-foot", "ring-near"):
            browser.execute_script("document.getElementById(arguments[0]).focus({ preventScroll: true })", one)
            before = browser.execute_script(scrolls, one)
            found = browser.execute_script(LAYOUT_AUDIT)
            cut = [item for item in found["clipped"] if item[0].startswith(f"#{one} ")]
            reached = [item for item in found["rings"] if item[0].startswith(f"#{one} ") and item[1].startswith("#ring-")]
            got[one] = [len(cut), len(reached), browser.execute_script(scrolls, one) == before]
    finally:
        browser.execute_script("document.getElementById('ring-witness')?.remove()")
    check(f"{name}: the audit of the rings sees one really cut and one on its neighbour, none that its focus scrolls into sight, and puts each scroll back (D264)",
          got == {"ring-cut": [1, 0, True], "ring-scrolled": [0, 0, True], "ring-foot": [0, 0, True], "ring-near": [0, 1, True]}, got)


# A dialog of the window's own look, just opened, so popping in: its rows 11, then 12 px apart.
ROWS_WITNESS = """const d = document.createElement('dialog'); d.id = 'rows-witness'; d.className = 'dialog';
for (const [id, apart] of [['rows-first', 0], ['rows-near', 11], ['rows-apart', 12]]) { const p = document.createElement('div');
  p.id = id; p.textContent = id; p.style.cssText = 'height:20px;margin-top:' + apart + 'px'; d.append(p); }
d.style.gap = '0'; document.body.append(d); d.showModal(); return d.getAnimations().length;"""


def rows_audit_sees(browser, name: str) -> None:
    """LAYOUT_AUDIT's own witness for a dialog's rows: read while the dialog pops in, those really 11 px apart are flagged, as
    11, and those 12 px apart are not."""
    try:
        moving = browser.execute_script(ROWS_WITNESS)
        gaps = [[*(one.split(" ")[0] for one in item[:2]), item[2]] for item in layout_found(browser)["gaps"]]
    finally:
        browser.execute_script("document.getElementById('rows-witness')?.remove()")
    check(f"{name}: the audit of a dialog's rows reads them at rest, though asked while it pops in: 11 px apart is flagged, 12 is not (D157)",
          [moving, gaps] == [1, [["#rows-first", "#rows-near", 11]]], [moving, gaps])


# D206 (#1236): the primary buttons a view shows — the top modal dialog's when one is open, else the page's outside any
# modal dialog —, by their id or words; null on the gallery (#/gallery), which shows every variant on purpose. Named VIEW_:
# the header's PRIMARIES, defined further down, once shadowed it, and every shot read the sidebar alone (probe 3d6d888a).
VIEW_PRIMARIES = ("if (location.hash.startsWith('#/gallery')) return null;"
                  " const shown = (e) => e.getClientRects().length > 0 && e.checkVisibility({ visibilityProperty: true, opacityProperty: true });"
                  " const modal = [...document.querySelectorAll('dialog[open]')].filter((d) => d.matches(':modal')).pop();"
                  " return [...(modal || document).querySelectorAll('.button.primary')]"
                  "   .filter((b) => shown(b) && (modal || !b.closest('dialog[open]:modal')))"
                  "   .map((b) => b.id || b.textContent.trim())")


def shot(browser, name: str, outside: str | None = None) -> None:
    """The page as it is, saved where KITOKEY_SCREENSHOTS says: for an eye against D11's boards. One
    whose name says its theme is measured: a light one light, a dark one dark (D89), its mean
    lightness read by ImageMagick, 0 black to 1 white — outside the box of `outside` when given, a part drawn
    in the other theme's colours on purpose (the toast, D120). Never one showing a folder of the machine's."""
    folder = os.environ.get("KITOKEY_SCREENSHOTS")
    if folder:
        nothing_private(browser, name)
        Path(folder).mkdir(parents=True, exist_ok=True)
        browser.save_screenshot(str(Path(folder) / f"{name}.png"))
        layout_audit(browser, name)
        primaries = browser.execute_script(VIEW_PRIMARIES)
        check(f"{name}: at most one primary action in the view — the open modal dialog, else the page (D206, #1236; GNOME HIG,"
              " Apple HIG: one default action)", primaries is None or len(primaries) <= 1, primaries)
        theme = next((theme for theme in ("light", "dark") if theme in name.split("-")), None)
        if theme:
            # The recording bar's window clear around its pill (D230): WebKitGTK's screenshot has no alpha and draws
            # that room black, so the bar is measured on its pill's box alone.
            image = str(Path(folder) / f"{name}.png")
            pill = browser.execute_script(
                "const e = document.body.classList.contains('small-window') && document.getElementById('small'); if (!e) return null;"
                " const r = e.getBoundingClientRect(), d = devicePixelRatio; return [r.x * d, r.y * d, r.width * d, r.height * d].map(Math.round)")
            crop = ["-crop", f"{pill[2]}x{pill[3]}+{pill[0]}+{pill[1]}", "+repage"] if pill else []
            said = subprocess.run(["magick", image, *crop, "-colorspace", "Gray", "-format", "%[fx:mean]", "info:"],
                                  capture_output=True, text=True).stdout.strip()
            mean = float(said) if said.replace(".", "", 1).isdigit() else None
            if pill:
                said = f"{mean} in the pill {pill}"
            box = browser.execute_script(
                "const e = arguments[0] && document.querySelector(arguments[0]); if (!e || !e.getClientRects().length) return null;"
                " const r = e.getBoundingClientRect(), d = devicePixelRatio; return [r.x * d, r.y * d, r.width * d, r.height * d].map(Math.round)", outside)
            if mean is not None and box:
                # The whole image's mean less the box's, weighed by their pixels (#1582: the toast's own ground, at
                # whatever moment of its pop-in, no longer moves the page's).
                size = subprocess.run(["magick", image, *crop, "-format", "%w %h", "info:"], capture_output=True, text=True).stdout.split()
                part = subprocess.run(["magick", image, "-crop", f"{box[2]}x{box[3]}+{box[0]}+{box[1]}", "+repage",
                                       "-colorspace", "Gray", "-format", "%[fx:mean] %w %h", "info:"], capture_output=True, text=True).stdout.split()
                whole, cut = int(size[0]) * int(size[1]), int(part[1]) * int(part[2])
                mean = (mean * whole - float(part[0]) * cut) / (whole - cut) if whole > cut else None
                said = f"{mean} outside {outside} {box}"
            check(f"{name}: the screenshot is {theme}", mean is not None and (mean >= 0.6 if theme == "light" else mean <= 0.4), said)


def tokens(theme: str) -> str:
    """A theme's roles as `ui/tokens.css` sets them: the light ones in its `:root` blocks — the design
    system's and the window's older names (#1298) —, the dark ones under Settings' dark (the same list
    as the system's, held by tests/look.rs). Without the blocks' color-scheme: `shot_themed` says it."""
    css = re.sub(r"/\*.*?\*/", "", (Path(__file__).parent.parent.parent / "ui" / "tokens.css").read_text(), flags=re.S)
    opening = ":root {" if theme == "light" else ':root[data-theme="dark"] {'
    blocks = [part.split("}", 1)[0] for part in css.split(opening)[1:]]
    return " ".join(re.sub(r"color-scheme:[^;]*;", "", " ".join(blocks)).split())


@contextmanager
def themed(browser, theme: str):
    """The page in a theme: the system's, or, where the desktop shows the other one, the theme's
    roles put on the page itself — a dark one on a light desktop as a light one on a dark desktop (D89).
    On the element's own style, as Settings' choice (D98) is not: the page applying that choice again
    meanwhile changes nothing."""
    forced = (theme == "dark") != browser.execute_script("return matchMedia('(prefers-color-scheme: dark)').matches")
    if forced:
        browser.execute_script("document.documentElement.style.cssText = arguments[0] + '; color-scheme: ' + arguments[1]", tokens(theme), theme)
        time.sleep(0.3)
    yield
    if forced:
        browser.execute_script("document.documentElement.style.cssText = ''")


def shot_themed(browser, name: str, theme: str) -> None:
    """A screenshot in its theme."""
    with themed(browser, theme):
        shot(browser, name)


# The focus ring fitted to each control (D162, option A; the decider's revisions, item 7): every control a person reaches
# by Tab belongs to exactly one family, named here by selector, never guessed from its look. OUTSIDE, a control with a
# shape of its own (a filled or bordered button, play, a chip, a card that holds its radio): its ring 2 px
# --color-accent, 2 px out, following its radius. INSIDE, one without (a ghost or icon button, a tab, a row, a link):
# its ring 2 px in, on --color-tint. FIELD: its 1 px border and a 1 px inset shadow, 2 px of --color-accent together.
# The same lists as the rules of components.css; a control in none, or in two, is a fault of its own. A menu's items,
# reached by the arrows (tabindex -1, WAI-ARIA APG's roving focus), are among them.
RING_OUTSIDE = (".button.primary, .button.secondary, .button.destructive, .privpill, button.setting,"
                " .setting select, input[type=checkbox], input[type=radio], .drawing")


RING_INSIDE = (".button.ghost, .button.icon:not(.primary, .secondary, .destructive),"
               " button:not(.button, .privpill, .setting), a[href]:not(.button), summary, [role=tab]:not(button)")


# PANEL, a tab's panel, in the Tab order as WAI-ARIA APG's tabs pattern has it, and a text that scrolls, an error
# report's (D261): its ring 2 px in with no tint — a
# deliberate exception to INSIDE's, a whole panel never tinted (a tinted one is a fault: ines's mP1) —, at 3:1 against
# the page's ground under it.
RING_PANEL = "[role=tabpanel], .report"


RING_FIELD = "input:not([type=checkbox], [type=radio], [type=button], [type=submit]), select:not(.setting select), textarea"


# What holds the ring of a control drawn inside another's shape: a radio's card, row, tile or segmented control (D157, D149),
# a setting's select its pill.
RING_HOLDER = ".engine-card, .option-card, .choice, .kinds .tile, .seg, .setting"


# Every control shown and enabled in `arguments[0]`, focused in turn after a key (the keyboard's modality), in the
# page's current theme: its family's ring (WCAG 2.2 SC 2.4.7, 2.4.11, 2.4.13), at least 3:1 against the ground under it
# (the first opaque ancestor out, the tint in, the field's own ground), no sticky element over its four corners, its box
# the same focused or not (± 0 px). Says how many were focused and, for each other one, what it drew; the focus given
# back to nothing and each pane's scroll as it was. A control in a closed disclosure is not reached.
RINGS = (TOKEN_COLOUR + "const [scope, OUT, IN, PANEL, FIELD, HOLDER] = arguments, root = document.querySelector(scope) ?? document;"
         " const accent = token('--color-accent'), tint = token('--color-tint');"
         " const rgba = (c) => { const n = (c.match(/[\\d.]+/g) || []).map(Number); return n.length < 3 ? null : [n[0], n[1], n[2], n.length > 3 ? n[3] : 1]; };"
         " const lum = (c) => { const [r, g, b] = c.slice(0, 3).map((x) => { x /= 255; return x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };"
         " const ratio = (a, b) => { const [x, y] = [lum(rgba(a)), lum(rgba(b))].sort((m, n) => n - m); return Math.round((x + 0.05) / (y + 0.05) * 100) / 100; };"
         " const ground = (e) => { for (let a = e; a; a = a.parentElement) { const c = rgba(getComputedStyle(a).backgroundColor); if (c && c[3] >= 1) return getComputedStyle(a).backgroundColor; }"
         "  return getComputedStyle(document.documentElement).backgroundColor; };"
         " const scrolled = [...document.querySelectorAll('*')].filter((e) => e.scrollHeight > e.clientHeight || e.scrollWidth > e.clientWidth).map((e) => [e, e.scrollTop, e.scrollLeft]);"
         " const [wx, wy] = [scrollX, scrollY];"
         " const all = [...root.querySelectorAll('button, a[href], input, select, textarea, summary, [tabindex], [role=tab], [role=slider]')].filter((b) => (b.tabIndex >= 0 || b.matches('[role=menuitem]'))"
         "  && b.getClientRects().length && !b.disabled && b.type !== 'hidden' && getComputedStyle(b).visibility !== 'hidden'"
         "  && !(b.closest('details:not([open])') && !b.closest('details:not([open]) > summary')));"
         " const box = (e) => { const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; };"
         " const off = all.map((b) => {"
         "  const name = b.id || b.getAttribute('aria-label') || b.className || b.tagName.toLowerCase();"
         "  const kin = [['outside', OUT], ['inside', IN], ['panel', PANEL], ['field', FIELD]].filter(([, sel]) => b.matches(sel)).map(([k]) => k);"
         "  if (kin.length !== 1) return [name, 'family', kin, b.tagName.toLowerCase(), b.className];"
         "  const family = kin[0], h = (b.matches('input[type=radio], .setting select') && b.closest(HOLDER)) || b;"
         "  b.focus(); document.activeElement?.blur(); const rest = box(h); b.focus(); const s = getComputedStyle(h), at = box(h);"
         "  s.outlineColor; for (const a of h.getAnimations?.() ?? []) a.finish();"
         "  const faults = [];"
         "  if (!(document.activeElement === b && b.matches(':focus-visible'))) faults.push(['not focused by the keyboard', document.activeElement?.id]);"
         "  if (rest.some((v, i) => Math.abs(v - at[i]) > 0.01)) faults.push(['box moved', rest, at]);"
         "  const corners = [[at[0] + 1, at[1] + 1], [at[0] + at[2] - 1, at[1] + 1], [at[0] + 1, at[1] + at[3] - 1], [at[0] + at[2] - 1, at[1] + at[3] - 1]];"
         "  const covered = corners.map(([x, y]) => document.elementFromPoint(x, y)).filter((e) => !(e && (h.contains(e) || e.contains(h))));"
         "  if (covered.length) faults.push(['covered', covered.map((e) => e ? (e.id || e.className || e.tagName) : null)]);"
         "  if (family === 'field') {"
         "   const sides = ['Top', 'Right', 'Bottom', 'Left'].map((k) => [s['border' + k + 'Width'], s['border' + k + 'Color']]);"
         "   const inset = /inset/.test(s.boxShadow) && rgba(s.boxShadow) && s.boxShadow.startsWith(accent) ? parseFloat((s.boxShadow.match(/(-?[\\d.]+)px/g) || [])[3] ?? 0) : 0;"
         "   const ring = sides.every(([w, c]) => c === accent) ? parseFloat(sides[0][0]) + inset : 0;"
         "   const under = rgba(s.backgroundColor)?.[3] >= 1 ? s.backgroundColor : ground(h.parentElement);"
         "   if (ring !== 2 || (s.outlineStyle !== 'none' && parseFloat(s.outlineWidth) > 0) || ratio(accent, under) < 3)"
         "    faults.push(['field', sides, s.boxShadow, s.outlineStyle, s.outlineWidth, ratio(accent, under)]);"
         "  } else {"
         "   const way = family === 'outside' ? '2px' : '-2px',"
         "    under = family === 'outside' ? ground(h.parentElement) : family === 'panel' ? ground(h) : s.backgroundColor;"
         "   if (!(s.outlineStyle === 'solid' && s.outlineWidth === '2px' && s.outlineColor === accent && s.outlineOffset === way)"
         "    || (family === 'inside' && s.backgroundColor !== tint) || (family === 'panel' && s.backgroundColor === tint) || ratio(accent, under) < 3)"
         "    faults.push([family, s.outlineStyle, s.outlineWidth, s.outlineColor, s.outlineOffset, s.backgroundColor, ratio(accent, under)]);"
         "  }"
         "  return faults.length ? [name, family, ...faults] : null; }).filter(Boolean);"
         " document.activeElement?.blur(); for (const [e, t, l] of scrolled) { e.scrollTop = t; e.scrollLeft = l; } scrollTo(wx, wy);"
         " return {focused: all.length, accent, tint, off}")


def rings_off(browser, scope: str) -> dict:
    """RINGS read in `scope`, after a Tab: the keyboard used, so a script's focus is drawn as the keyboard's (D155)."""
    ActionChains(browser).send_keys(Keys.TAB).perform()
    time.sleep(0.2)
    return browser.execute_script(RINGS, scope, RING_OUTSIDE, RING_INSIDE, RING_PANEL, RING_FIELD, RING_HOLDER)


def rings_in(browser, scope: str, key: str = Keys.TAB) -> dict:
    """rings_off in a dialog, a menu or a sheet (D155, every screen): after `key`, the focus given back where it was,
    so that the scenario goes on as it would have."""
    browser.execute_script("window.__ringsWas = document.activeElement")
    ActionChains(browser).send_keys(key).perform()
    time.sleep(0.2)
    got = browser.execute_script(RINGS, scope, RING_OUTSIDE, RING_INSIDE, RING_PANEL, RING_FIELD, RING_HOLDER)
    browser.execute_script("window.__ringsWas?.focus({preventScroll: true}); delete window.__ringsWas")
    return got


def contrast(one: list[float], other: list[float]) -> float:
    """WCAG 2.2's contrast ratio of two sRGB colours, 0–255 each."""
    def luminance(colour):
        linear = [c / 255 / 12.92 if c / 255 <= 0.04045 else ((c / 255 + 0.055) / 1.055) ** 2.4 for c in colour]
        return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
    light, dark = sorted((luminance(one), luminance(other)), reverse=True)
    return (light + 0.05) / (dark + 0.05)


def drawn_ring(browser) -> dict:
    """The focused control's inside ring as the page draws it, read on a screenshot by ImageMagick, not from the computed
    style (#1582: a style read was not what was drawn): at its middle height, the ring 1 px in from its box's left edge,
    its neighbour inside 3.5 px in, its neighbour outside 1 px out, the ground beyond 3 px out; with the ring's contrast
    against each neighbour — a ring inside the edge contrasts with both (WCAG 2.2 Understanding 1.4.11)."""
    x, y, d = browser.execute_script("const r = document.activeElement.getBoundingClientRect(); return [r.left, r.top + r.height / 2, devicePixelRatio]")
    png = WORK / "drawn-ring.png"
    browser.save_screenshot(str(png))
    channel = lambda at, c: f"%[fx:int(255*p{{{round(at * d)},{round(y * d)}}}.{c}+0.5)]"
    said = {name: subprocess.run(["magick", str(png), "-format", ",".join(channel(at, c) for c in "rgb"), "info:"],
                                 capture_output=True, text=True).stdout.strip() for name, at in (("ring", x + 1), ("inside", x + 3.5), ("outside", x - 1), ("ground", x - 3))}
    rgb = {name: [float(n) for n in value.split(",")] if value.count(",") == 2 else None for name, value in said.items()}
    if None in rgb.values():
        return {"read": said}
    return {"read": said, "on_inside": round(contrast(rgb["ring"], rgb["inside"]), 2), "on_outside": round(contrast(rgb["ring"], rgb["outside"]), 2)}


# axe-core, vendored for the e2e alone (D106; its README beside it), checked by its SHA-256 before it is
# injected into the page under test: never one that differs.
AXE = Path(__file__).resolve().parent.parent / "vendor" / "axe-core-4.14.0" / "axe.min.js"


AXE_SHA256 = "20c09fe157a8a34a30e241aaa1fcdade657734f08ab379ecfbeb7d45cc46e878"


# WCAG 2.2's A and AA rules as axe tags them; its best practices are no failure here.
AXE_TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"]


def axe_themed(browser, theme: str) -> list:
    """`axe_violations` in a theme."""
    with themed(browser, theme):
        return axe_violations(browser)


def axe_violations(browser) -> list:
    """The page as it is now, by axe-core's WCAG 2.2 A and AA rules: each violation as its rule, its impact,
    how many nodes, and the first three of them."""
    source = AXE.read_bytes()
    if hashlib.sha256(source).hexdigest() != AXE_SHA256:
        raise RuntimeError(f"{AXE} is not the axe-core pinned by its SHA-256 (D106)")
    if not browser.execute_script("return typeof axe !== 'undefined'"):
        browser.execute_script(source.decode())
    said = lambda kind: (f"r.{kind}.map((v) => [v.id, v.impact, v.nodes.length,"
                         " v.nodes.slice(0, 3).map((n) => n.target.join(' '))])")
    # The page at rest: axe's color-contrast composes each colour with its ancestors' opacity, so a dialog still
    # fading in (D120's « pop », 320 ms) is measured below its contrast (#1345: 0.66 at 60 ms, a violation on its
    # destructive button): AT_REST is waited for.
    # #1357: what moved while axe ran, kept for the diagnosis below — each animation as its name, state, start and target.
    moving = ("document.getAnimations().map((a) => [a.animationName || a.transitionProperty || a.constructor.name, a.playState,"
              " Math.round(a.startTime ?? -1), a.effect?.target?.id || String(a.effect?.target?.className || a.effect?.target?.tagName || '')])")
    # #1357: and what would start moving while axe runs — a part of the page shown again, a dialog's pop begun late
    # under load — is held still for as long as it measures (Playwright's `animations: "disabled"`), then let go, the
    # finite motions that letting go starts again finished at once: the page as it rests, measured, and left so.
    # A rule put in the window's own sheet: its CSP (default-src 'self') refuses a <style> written by a script.
    result = browser.execute_script(
        "let t0 = 0; const sheet = document.styleSheets[document.styleSheets.length - 1]; let still = -1;"
        " const letGo = () => { if (still >= 0) sheet.deleteRule(still); void document.body.offsetWidth; for (const a of document.getAnimations())"
        " if (a.effect?.getTiming().iterations !== Infinity) a.finish(); };"
        f" return {AT_REST}"
        f".then(() => {{ t0 = Math.round(document.timeline.currentTime); still = sheet.insertRule('*, *::before, *::after {{ animation: none !important; transition: none !important; }}', sheet.cssRules.length); return axe.run(document, {{runOnly: {{type: 'tag', values: arguments[0]}}, resultTypes: ['violations', 'incomplete']}}); }})"
        ".finally(letGo)"
        f".then((r) => ({{passes: r.passes.length, violations: {said('violations')}, incomplete: {said('incomplete')},"
        f" t0, t1: Math.round(document.timeline.currentTime), moving: {moving},"
        " related: r.violations.concat(r.incomplete).flatMap((v) => v.nodes.slice(0, 3).map((n) => [v.id, n.target.join(' '),"
        " [...n.any, ...n.all, ...n.none].flatMap((c) => (c.relatedNodes || []).slice(0, 2).map((x) => x.target.join(' ')))]))}))",
        AXE_TAGS)
    # What axe judged, and what it left to a person (« incomplete »: a contrast over an image or a
    # gradient, say): a clean page with nothing judged would pass for nothing.
    print(f"    axe: {result['passes']} rule(s) passed; left to a person: {result['incomplete']}")
    if result["violations"]:
        axe_diagnosis(browser, result)
    return result["violations"] if result["passes"] else [("axe judged no rule", None, 0, [])]


def axe_diagnosis(browser, result: dict) -> None:
    """A finding of axe, said with what the page was doing (#1357): a check that fails now and then under load
    names its cause in its own log. Nothing here changes the check's verdict."""
    print(f"    axe diagnosis: ran {result['t0']}–{result['t1']} ms; animations then: {result['moving']}")
    print(f"    axe diagnosis: related nodes: {result['related']}")
    # Each failing node's colour, and its ancestors' opacity, transform and first backgrounds, as the engine has them now.
    chain = ("return arguments[0].map((sel) => { const n = document.querySelector(sel); if (!n) return [sel, null]; let o = 1, moved = [], bgs = [];"
             " for (let e = n; e; e = e.parentElement) { const s = getComputedStyle(e); o *= Number(s.opacity);"
             " if (s.transform !== 'none') moved.push((e.id || e.tagName) + ' ' + s.transform);"
             " if (s.backgroundColor !== 'rgba(0, 0, 0, 0)' && bgs.length < 2) bgs.push((e.id || e.tagName) + ' ' + s.backgroundColor); }"
             " return [sel, getComputedStyle(n).color, Number(o.toFixed(3)), moved, bgs] })")
    print(f"    axe diagnosis: nodes now: {browser.execute_script(chain, [t for v in result['violations'] for t in v[3]])}")
    time.sleep(1)
    again = browser.execute_script(
        "return axe.run(document, {runOnly: {type: 'tag', values: arguments[0]}}).then((r) => r.violations.map((v) => [v.id, v.nodes.length]))",
        AXE_TAGS)
    print(f"    axe diagnosis: axe again 1 s later: {again}")


# The sidebar's primary actions shown, by their ids: one at a time (D69).
PRIMARIES = "return [...document.querySelectorAll('#sidebar .button.primary')].filter(b => b.offsetParent).map(b => b.id)"


LESS_MOTION = "return matchMedia('(prefers-reduced-motion: reduce)').matches"


# From here on, whatever starts to move, in the running page.
WATCH_MOTION = ("window.__moved = []; for (const kind of ['animationstart', 'transitionrun'])"
                " document.addEventListener(kind, (e) => window.__moved.push(`${kind} ${e.animationName ?? e.propertyName} ${e.target.className || e.target.id}`), true)")


# What moved so far, and every element or pseudo-element that would move by its computed style.
MOVING = ("const moves = [...window.__moved], some = (t) => t.split(',').some((d) => parseFloat(d) > 0);"
          "for (const e of document.querySelectorAll('*')) for (const p of [null, '::before', '::after']) {"
          " const c = getComputedStyle(e, p), named = `${e.tagName}.${e.className.baseVal ?? e.className}#${e.id}${p ?? ''}`;"
          " if (c.animationName !== 'none' && some(c.animationDuration)) moves.push(`animation ${c.animationName} ${named}`);"
          " if (c.transitionProperty !== 'none' && some(c.transitionDuration)) moves.push(`transition ${c.transitionProperty} ${c.transitionDuration} ${named}`); }"
          "return moves")


def played_to(window: "Window") -> set[str]:
    """The outputs the sound of this window — its web view, under its driver — is linked to."""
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
    nodes = {o["id"]: (o.get("info") or {}).get("props") or {} for o in objects if o.get("type") == "PipeWire:Interface:Node"}
    streams = {i for i, props in nodes.items() if props.get("media.class") == "Stream/Output/Audio"
               and under(int(props.get("application.process.id") or 0))}
    return {nodes.get(o["info"]["input-node-id"], {}).get("node.name", "?") for o in objects
            if o.get("type") == "PipeWire:Interface:Link" and o["info"]["output-node-id"] in streams}


# D163: the empty pane as it is now — its picture, the colours it names, its region and title, its sentence, its actions'
# and the shortcut's boxes, the order of the two actions, whether the first run's picture is there, what of it moves.
# D168: the check panel's two buttons, their boxes' tops and heights (one line, the small size of 28 px).
CHECK_BUTTONS = ("return ['check-play', 'check-record'].map((id) => { const r = document.getElementById(id)?.getBoundingClientRect();"
                 " return r ? [Math.round(r.top), Math.round(r.height)] : null })")


def check_buttons_whole(browser, what: str) -> None:
    """D168 1: « Jouer un son de test » and the recording's start on one line (tops within 1 px), each 28 px high."""
    got = browser.execute_script(CHECK_BUTTONS)
    check(f"{what}: the check panel's two buttons on one line, each 28 px high (D168, Primer and Fluent's small size)",
          all(got) and abs(got[0][0] - got[1][0]) <= 1 and got[0][1] == 28 and got[1][1] == 28, got)


def composed(colours: list[list[float]]) -> list[float]:
    """The colour seen behind a mark: its grounds from the nearest out, each laid over the next, the last opaque."""
    seen = [255.0, 255.0, 255.0]
    for colour in reversed(colours):
        alpha = colour[3]
        seen = [colour[at] * alpha + seen[at] * (1 - alpha) for at in range(3)]
    return seen


# D172 1: the padlock and the bar of actions on one line or wrapped together, the padlock never alone on its line.
PADLOCK_LINE = ("const p = document.getElementById('confidential-switch'), a = document.getElementById('meeting-actions');"
                " if (!p || !a || !p.getClientRects().length) return null; const r = p.getBoundingClientRect();"
                " const mid = (e) => { const b = e.getBoundingClientRect(); return (b.top + b.bottom) / 2; };"
                " const peers = [...a.querySelectorAll('button')].filter((b) => b.getClientRects().length && b.getBoundingClientRect().width > 0);"
                " return {top: Math.round(r.top), peers: peers.filter((b) => mid(b) >= r.top - 1 && mid(b) <= r.bottom + 1).map((b) => b.id),"
                " tops: peers.map((b) => Math.round(b.getBoundingClientRect().top)), wide: document.documentElement.scrollWidth <= innerWidth}")


def padlock_not_alone(browser, what: str) -> None:
    """D172 1: at the width set, the padlock shares its line with a button of the bar of actions."""
    lined = wait_for(browser, lambda b: bool((b.execute_script(PADLOCK_LINE) or {}).get("peers")), 5)
    got = browser.execute_script(PADLOCK_LINE)
    check(f"{what}: the padlock never alone on its line, the bar's buttons beside it, nothing sideways (D172)", lined and got.get("wide"), got)
