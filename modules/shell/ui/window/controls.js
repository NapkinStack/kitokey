"use strict";
// A button of a meeting's bar (D121): its words beside its icon, in sentence case at the body's size (D144), never
// window.css's `.label` eyebrow; never an icon alone; a name for a screen reader
// only where it says more, and then beginning with the words shown (WCAG 2.5.3).
function actionButton(glyph, label, id, name) {
  const button = element("button", "button secondary bar-action");
  button.type = "button";
  button.id = id;
  button.append(icon(glyph), element("span", "words", label));
  if (name) button.setAttribute("aria-label", name);
  return button;
}

// A menu of actions behind one button (D89, D121), as WAI-ARIA's menu button has it — Enter, Space or ↓ open it
// on its first item, ↑ on its last; ↑ ↓ Home End move in it; Escape closes it, the focus back on its button; Tab or
// a click elsewhere closes it; an item chosen closes it, the focus back on the button before the item acts. An item
// marked destructive comes last, after a separator, as the platforms' menus put a deletion.
// With no words (D144, criterion 2: « ⋯ »), an icon button of the bar, named « Plus d'actions » by its tooltip.
function moreActions(items, words, { id = "more-open", menuId = "more-menu", glyph = "ellipsis", label = null, name = words.more_actions, chevron = false } = {}) {
  const more = element("div", "more");
  const button = label ? actionButton(glyph, label, id, name) : element("button", "button secondary icon bar-action");
  if (!label) {
    button.type = "button";
    button.id = id;
    button.setAttribute("aria-label", name);
    button.append(icon(glyph));
  }
  // A button that opens a menu says it with a chevron after its words (v5, « Partager ▾ »), as the platforms' menu buttons do.
  if (chevron) button.append(icon("chevron-down"));
  button.setAttribute("aria-haspopup", "menu");
  button.setAttribute("aria-controls", menuId);
  button.setAttribute("aria-expanded", "false");
  const menu = element("div", "menu");
  menu.id = menuId;
  menu.setAttribute("role", "menu");
  menu.setAttribute("aria-label", name);
  menu.hidden = true;
  const close = (back) => {
    menu.hidden = true;
    button.setAttribute("aria-expanded", "false");
    if (back) button.focus();
  };
  const entries = items.map(([id, said, act, destructive, keys]) => {
    const item = element("button", destructive ? "menu-item destructive" : "menu-item", said);
    item.type = "button";
    item.id = id;
    item.tabIndex = -1;
    item.setAttribute("role", "menuitem");
    // An entry with a shortcut shows it at its end, as D128's first criterion asks of a menu entry; a screen reader hears
    // it by aria-keyshortcuts (WAI-ARIA 1.2 §6.7 asks the shortcut shown to all too), the entry's name staying its words.
    if (keys) {
      const [shown, aria] = keys;
      const kbd = element("kbd", "menu-keys", shown);
      kbd.setAttribute("aria-hidden", "true");
      item.append(kbd);
      item.setAttribute("aria-keyshortcuts", aria);
    }
    item.addEventListener("click", () => {
      close(true);
      act();
    });
    return item;
  });
  const open = (at) => {
    menu.hidden = false;
    button.setAttribute("aria-expanded", "true");
    entries.at(at).focus();
  };
  button.addEventListener("click", () => (menu.hidden ? open(0) : close(true)));
  button.addEventListener("keydown", (event) => {
    const at = { ArrowDown: 0, ArrowUp: -1 }[event.key];
    if (at === undefined) return;
    event.preventDefault();
    open(at);
  });
  menu.addEventListener("keydown", (event) => {
    const now = entries.indexOf(document.activeElement);
    const last = entries.length - 1;
    const to = { ArrowDown: now === last ? 0 : now + 1, ArrowUp: now <= 0 ? last : now - 1, Home: 0, End: last }[event.key];
    if (to !== undefined) entries[to].focus();
    else if (event.key === "Escape") close(true);
    else if (event.key === "Tab") return close(false);
    else return;
    // Its own: neither a panel's Escape nor the page's keys hear it.
    event.preventDefault();
    event.stopPropagation();
  });
  // A press elsewhere: WebKit does not focus a button pressed, so the press is heard, not the focus.
  const elsewhere = (event) => {
    if (!more.isConnected) return document.removeEventListener("pointerdown", elsewhere, true);
    if (!menu.hidden && !more.contains(event.target)) close(false);
  };
  document.addEventListener("pointerdown", elsewhere, true);
  for (const entry of entries) {
    if (entry.classList.contains("destructive")) {
      const line = element("div", "menu-separator");
      line.setAttribute("role", "separator");
      menu.append(line);
    }
    menu.append(entry);
  }
  more.append(label ? button : tipped(button, name), menu);
  return more;
}

// A secondary action (D89): an icon, its tooltip and its name the same words.
// D156: the one glyph a `details > summary` leads with, Lucide's chevron, turned a quarter when open (window.css).
function disclosureGlyph() {
  const glyph = icon("chevron-right");
  glyph.classList.add("disclosure");
  return glyph;
}

// An icon button's name in its tooltip (D165; WAI-ARIA APG tooltip, WCAG 2.2 SC 1.4.13): the button named by the
// tooltip's words — `aria-labelledby`, as GitHub Primer's label tooltip, so that the name is never said twice —, shown on
// hover and on the keyboard's focus at once (components.css); Escape hides it, the focus kept. Returned wrapped. No
// native title beside it (D144, criterion 3): the platform's own would show a second tooltip, late, never by the keyboard.
// A shortcut shown after the name, as a menu entry shows it (D128), hidden from the name: aria-keyshortcuts says it.
function tipped(button, name, keys) {
  const holder = element("span", "tipped");
  const tip = element("span", "tooltip", name);
  tip.id = `${button.id}-tip`;
  tip.setAttribute("role", "tooltip");
  if (keys) {
    const kbd = element("kbd", "tip-keys", keys);
    kbd.setAttribute("aria-hidden", "true");
    tip.append(" ", kbd);
  }
  button.removeAttribute("title");
  button.setAttribute("aria-labelledby", tip.id);
  button.addEventListener("blur", () => holder.classList.remove("hushed"));
  wakeOnLeave(holder);
  holder.append(button, tip);
  return holder;
}

// Escape's hush under the pointer: the pointer stays within its control — the button and its tooltip's place, the
// tooltip hidden and a click let through to what lies under it — until it leaves both (SC 1.4.13 Dismissible; #1755).
// Hidden, the tooltip no longer holds the hover: WebKit's next reading of it, sooner or later by the load, left the
// control and lifted the hush.
let hushedUnder = null;
const underHush = (holder, event) => hushedUnder?.holder === holder
  && hushedUnder.places.some((r) => event.clientX >= r.left && event.clientX <= r.right && event.clientY >= r.top && event.clientY <= r.bottom);
function wakeOnLeave(holder) {
  holder.addEventListener("mouseleave", (event) => {
    if (!underHush(holder, event)) holder.classList.remove("hushed");
  });
}
document.addEventListener("pointermove", (event) => {
  if (!hushedUnder || underHush(hushedUnder.holder, event)) return;
  hushedUnder.holder.classList.remove("hushed");
  hushedUnder = null;
}, true);

// One tooltip at a time (D207, #1588; GitHub Primer, MUI): the pointer resting on a tooltip's control hushes any other
// shown, as Escape does; a focus's comes back when its control is focused again, as after Escape.
document.addEventListener("pointerover", (event) => {
  const holder = event.target instanceof Element ? event.target.closest(".tipped") : null;
  if (!holder) return;
  // Its own shown again when the pointer comes to it from outside: hushed while its focus stayed, the pointer asks for
  // it; moving within it keeps Escape's hush (WCAG 1.4.13, dismissible).
  if (!(event.relatedTarget instanceof Node && holder.contains(event.relatedTarget)) && !underHush(holder, event)) holder.classList.remove("hushed");
  for (const other of document.querySelectorAll(".tipped:not(.hushed)")) {
    const tip = other !== holder && !other.contains(holder) && other.querySelector(":scope > .tooltip");
    if (tip && getComputedStyle(tip).visibility === "visible") other.classList.add("hushed");
  }
}, true);

// Escape hides a tooltip shown — by the focus or by the pointer alone — and does nothing else: the page's own Escape
// waits, as it checks defaultPrevented (WCAG 2.2 SC 1.4.13 Dismissible; ines on #1576).
document.addEventListener("keydown", (event) => {
  if (event.key !== "Escape") return;
  // A modal dialog open: the page under it is inert, its tooltips left alone — its Escape is the dialog's.
  const modal = document.querySelector("dialog:modal");
  for (const holder of document.querySelectorAll(".tipped:not(.hushed)")) {
    if (modal && !modal.contains(holder)) continue;
    const tip = holder.querySelector(":scope > .tooltip");
    if (!tip || getComputedStyle(tip).visibility !== "visible") continue;
    event.preventDefault();
    if (holder.matches(":hover")) hushedUnder = {holder, places: [holder.getBoundingClientRect(), tip.getBoundingClientRect()]};
    else if (hushedUnder?.holder === holder) hushedUnder = null;
    holder.classList.add("hushed");
  }
}, true);

// The empty pane's picture (D163, the decider's direction 1, mocks §10): the player's two voices as bars, rising once,
// flowing into a page of minutes marked with the K, which slides in once; then nothing moves (D126's convention), and
// nothing at all under less motion (window.css). An empty state made of the product's own fragments, as Linear's and
// Notion's; the pattern AdwStatusPage's and ContentUnavailableView's. Hidden from a screen reader: the title says it.
function emptyPicture() {
  const ns = "http://www.w3.org/2000/svg";
  const shape = (tag, attributes) => {
    const one = document.createElementNS(ns, tag);
    for (const [key, value] of Object.entries(attributes)) one.setAttribute(key, String(value));
    return one;
  };
  const svg = shape("svg", { viewBox: "0 0 244 120", class: "empty-picture", "aria-hidden": "true" });
  svg.append(shape("line", { x1: 6, y1: 60.5, x2: 132, y2: 60.5, class: "centre" }));
  const you = [3, 11.4, 17.3, 18.9, 15.9, 9.1, 5.5, 13.4, 18.2, 18.6, 14.3, 6.7, 8, 15.2, 18.8, 17.8, 12.4, 4.2];
  const others = [17, 15.8, 12.3, 7.3, 4.5, 10.1, 14.4, 16.7, 16.7, 14.2, 9.9, 4.3, 7.5, 12.5, 15.9, 17, 15.7, 12.2];
  you.forEach((up, index) => {
    const column = shape("g", { class: "es-col", style: `animation-delay: ${index * 40}ms; opacity: ${(0.35 + (0.65 * index) / (you.length - 1)).toFixed(2)}` });
    const x = 8 + index * 7;
    column.append(shape("rect", { x, y: 59 - up, width: 3.5, height: up, rx: 1.75, class: "you" }),
      shape("rect", { x, y: 61, width: 3.5, height: others[index], rx: 1.75, class: "others" }));
    svg.append(column);
  });
  const card = shape("g", { class: "es-card" });
  card.append(shape("rect", { x: 138, y: 14, width: 94, height: 92, rx: 12, class: "page" }),
    shape("rect", { x: 150, y: 28, width: 46, height: 7, rx: 3.5, class: "head" }),
    ...[[44, 70], [55, 62]].map(([y, width]) => shape("rect", { x: 150, y, width, height: 5, rx: 2.5, class: "ln" })),
    ...[[74, 44], [88, 34]].flatMap(([y, width]) => [shape("circle", { cx: 153, cy: y, r: 3.5, class: "tick" }),
      shape("rect", { x: 162, y: y - 2.5, width, height: 5, rx: 2.5, class: "ln" })]),
    shape("rect", { x: 214, y: 6, width: 24, height: 24, rx: 7, class: "k" }),
    shape("path", { d: "M222 13v10M222 18.5 230 12M224 17l6 6", class: "k-arms" }));
  svg.append(card);
  return svg;
}

function iconButton(glyph, name, id) {
  const button = element("button", "icon-button");
  button.type = "button";
  button.id = id;
  button.title = name;
  button.setAttribute("aria-label", name);
  button.append(icon(glyph));
  return button;
}

// A brand's own mark where Kitokey names its service (#1238): Discord's, OpenRouter's and Hugging Face's, the files
// their owners give, unaltered (ui/brands/BRANDS.md) — OpenRouter's Ink on light and Cloud on dark, as its page says.
// Any other brand: an icon of the page's (`fallback`), its name in the words beside it. Decorative: the words name it.
const BRANDS = { discord: ["discord-symbol.svg"], openrouter: ["openrouter-glyph-ink.svg", "openrouter-glyph-cloud.svg"], huggingface: ["huggingface.svg"] };
function brandMark(brand, fallback) {
  const files = BRANDS[brand];
  if (!files) return icon(fallback);
  const mark = element("span", "brand-mark");
  files.forEach((file, index) => {
    const image = element("img", files.length > 1 ? (index ? "on-dark" : "on-light") : "");
    image.src = `brands/${file}`;
    image.alt = "";
    mark.append(image);
  });
  return mark;
}
// A destination's kind, its mark or the page's icon: a webhook, Slack's channel.
const kindMark = (kind) => brandMark(kind, kind === "slack" ? "hash" : "webhook");
// The service chosen in a list, its mark beside it (#1238): OpenRouter's own, any other an icon of the page's — its name
// the list's. Painted again at each choice.
function serviceMarked(pick, name) {
  const row = element("span", "with-mark");
  pick.replaceWith(row);
  const mark = element("span", "service-mark");
  const paint = () => mark.replaceChildren(brandMark((name() ?? "").toLowerCase().replace(/\s+/g, ""), "globe"));
  row.append(mark, pick);
  pick.addEventListener("change", paint);
  paint();
}

function readySaid(text) {
  const said = element("span", "ready");
  said.append(icon("check"), ` ${text}`);
  return said;
}

function lockedChip(words) {
  return stateChip(chip(words.confidential_chip, "locked"), lock());
}

// A state said by its role's colour and a shape of its own (D159, WCAG 2.2 SC 1.4.1): an image, its word its name and
// tooltip; its glyph first.
function stateChip(said, glyph) {
  said.setAttribute("role", "img");
  said.setAttribute("aria-label", said.textContent);
  said.title = said.textContent;
  if (glyph) said.prepend(glyph);
  return said;
}

// What a meeting holds, on its page's header (D159): an icon, its words its name and tooltip.
function iconChip(said, glyph) {
  const held = chip("");
  held.setAttribute("role", "img");
  held.setAttribute("aria-label", said);
  held.title = said;
  held.append(icon(glyph));
  return held;
}

// A row's ring while its minutes are written (D159 3): a track in the edge's colour, an arc in the accent's.
function makingRing() {
  const ns = "http://www.w3.org/2000/svg";
  const ring = document.createElementNS(ns, "svg");
  ring.setAttribute("viewBox", "0 0 16 16");
  ring.setAttribute("aria-hidden", "true");
  ring.classList.add("ring");
  for (const part of ["track", "arc"]) {
    const circle = document.createElementNS(ns, "circle");
    for (const [key, value] of Object.entries({ cx: 8, cy: 8, r: 6, class: part })) circle.setAttribute(key, String(value));
    ring.append(circle);
  }
  return ring;
}

// The recording's dot (D159): a disc of its own, beating while it records.
function recordDot() {
  const svg = icon("dot");
  svg.classList.add("dot");
  return svg;
}

// What had left before the meeting was said confidential, and to which host.
function leftSaid(words, left) {
  const said = { sound: words.confidential_left_sound, transcript: words.confidential_left_transcript, summary: words.confidential_left_summary };
  const each = left.map(({ what, host }) => fill(said[what], host));
  return each.length === 0 ? "" : fill(words.confidential_left, each.join(" · "));
}

