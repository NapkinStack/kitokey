"use strict";
// Ctrl+B, ⌘B on a Mac, outside a text field: the convention of sidebars that fold.
document.addEventListener("keydown", (event) => {
  // The key where B is, whatever the layout writes there; held down, it folds once.
  if (!(event.ctrlKey || event.metaKey) || event.altKey || event.shiftKey || event.code !== "KeyB" || event.repeat) return;
  const typing = event.target.closest?.("textarea, select, [contenteditable], input:not([type=checkbox], [type=radio], [type=button])");
  if (typing || narrow.matches || document.getElementById("frame").hidden || document.body.classList.contains("small-window")) return;
  event.preventDefault();
  fold(!document.body.classList.contains("folded"));
});

// D128a: Kitokey by the keyboard. Ctrl+R records or stops, Ctrl+F reaches the page's search, Ctrl+, opens
// Settings, Ctrl+Maj+C copies the summary, Échap goes back; J and K the next and the previous meeting, « ? »
// the sheet that lists them — a single key each, turned off by Settings' « Raccourcis à une touche » (WCAG 2.2
// SC 2.1.4). None is taken while a dialog or a menu has the keys; a field keeps the single keys and Échap — what is
// typed is typed —, the Ctrl ones are the window's from anywhere (D147, GNOME HIG; VS Code's, Slack's, Linear's).
let singleKeys = true;
// D147: the address Échap went back from. Drawn, its row — from Settings, the ⚙ link — takes the focus the page
// left had, never the page itself (WCAG 2.2 SC 2.4.3; WAI-ARIA APG: back where the user came from).
let backFrom = null;
function backFocused() {
  if (backFrom === null) return;
  const from = backFrom;
  backFrom = null;
  if (document.activeElement && document.activeElement !== document.body) return;
  const to = from.startsWith("#/settings")
    ? document.getElementById("settings-link")
    : document.querySelector(`#groups .session[href="${CSS.escape(from)}"]`);
  if (to?.getClientRects().length) to.focus();
}
// The keys, in the sheet's order (words.keys_does says what each does): Maj and Échap in the user's language.
const keysHeld = () => ["Ctrl+R", "Ctrl+F", "Ctrl+,", `Ctrl+${words.keys_named[0]}+C`, "Ctrl+B", "Ctrl+K", words.keys_named[1], "J", "K", "?"];
function keysSheet() {
  const back = document.activeElement;
  const sheet = element("dialog", "dialog keys-sheet");
  sheet.id = "keys-sheet";
  const title = element("h2", "", words.keys_title);
  title.id = "keys-sheet-title";
  sheet.setAttribute("aria-labelledby", title.id);
  const table = element("table", "keys-table");
  // Its two columns named (WCAG 2.2 SC 1.3.1): what a screen reader says before each cell.
  const head = element("thead");
  const headRow = element("tr");
  for (const said of words.keys_heads) {
    const th = element("th", "", said);
    th.setAttribute("scope", "col");
    headRow.append(th);
  }
  head.append(headRow);
  table.append(head);
  for (const [at, keys] of keysHeld().entries()) {
    const does = words.keys_does[at];
    const row = element("tr");
    const held = element("td");
    held.append(element("kbd", "", keys));
    row.append(held, element("td", "", does));
    table.append(row);
  }
  const close = element("button", "button secondary", words.keys_close);
  close.type = "button";
  const actions = element("div", "actions");
  actions.append(close);
  sheet.append(title, table, actions);
  document.body.append(sheet);
  const gone = () => {
    sheet.remove();
    if (back instanceof HTMLElement && back.isConnected) back.focus();
  };
  close.addEventListener("click", () => sheet.close());
  sheet.addEventListener("close", gone);
  // Tab and Shift+Tab round its controls, never onto the <dialog> itself (#1312).
  roundTheDialog(sheet);
  sheet.showModal();
  close.focus();
}
// D128b: the command palette, Ctrl+K — WAI-ARIA APG's combobox, its listbox in a modal dialog, as VS Code's, Linear's
// and GNOME's own. It holds the actions at hand — recording, the open meeting's menus (« Partager », « Plus ») and
// each card's « Refaire… » and « Versions » (D160), each tab of Settings — then the meetings by their title, those that hold every word typed, accents
// and case aside. ↓ ↑ move the active option, the focus kept in the field; Entrée acts; Échap closes, the focus back
// where it was. D127's search joins it: the meetings that hold the words in what was said or written, each once.
function paletteItems() {
  const items = [];
  const record = document.getElementById("record");
  if (record && !record.disabled) items.push([0, [document.getElementById("record-said").textContent], () => record.click()]);
  if (!document.getElementById("meeting").hidden) {
    for (const menu of document.querySelectorAll("#meeting-actions .menu[role=menu]")) {
      for (const item of menu.querySelectorAll("[role=menuitem]")) items.push([0, [menu.getAttribute("aria-label"), item.textContent], () => item.click()]);
    }
    // Each card's « Refaire… » and « Versions » (D160), named by its button and its card: off the bar, still at hand.
    for (const [step, title] of [["minutes", words.minutes_title], ["transcript", words.transcript_title]]) {
      for (const tool of ["versions", "redo"]) {
        const button = document.getElementById(`${step}-${tool}`);
        if (button) items.push([0, [button.getAttribute("aria-label"), title], () => button.click()]);
      }
    }
  }
  SETTINGS_TABS.forEach((key, at) => items.push([0, [words.settings, words.settings_tabs[at]], () => reachTab(key)]));
  for (const row of document.querySelectorAll("#groups .session")) {
    items.push([1, [row.querySelector(".day")?.textContent ?? row.textContent], () => (location.hash = row.getAttribute("href")), row.getAttribute("href")]);
  }
  return items;
}
// A tab of Settings by its address (#1354), the focus on that tab once it is drawn, selected — APG's Tabs — and again on
// the tab drawn anew, should Settings be redrawn while they open, the focus then left on the page; for a second at most,
// never taken from elsewhere.
function reachTab(key) {
  location.hash = `#/settings/${key}`;
  const began = performance.now();
  let reached = false;
  const look = () => {
    const tab = document.querySelector(`#settings [role=tab][data-key="${key}"][aria-selected="true"]`);
    const lost = document.activeElement === document.body || document.activeElement === null;
    if (tab?.offsetParent && (!reached || lost)) {
      reached = true;
      tab.focus();
    }
    if (performance.now() - began < (reached ? 1000 : 3000)) requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
}
function palette() {
  if (document.getElementById("palette")) return;
  warmSearch();
  const back = document.activeElement;
  const dialog = element("dialog", "dialog palette");
  dialog.id = "palette";
  dialog.setAttribute("aria-label", words.palette[0]);
  const field = element("input", "palette-field");
  field.type = "text";
  field.autocomplete = "off";
  field.spellcheck = false;
  for (const [name, value] of [["role", "combobox"], ["aria-label", words.palette[0]], ["aria-autocomplete", "list"], ["aria-controls", "palette-list"]]) {
    field.setAttribute(name, value);
  }
  const list = element("div", "palette-list");
  list.id = "palette-list";
  list.setAttribute("role", "listbox");
  list.setAttribute("aria-label", words.palette[0]);
  const said = element("p", "note palette-none");
  said.setAttribute("role", "status");
  const items = paletteItems();
  let shown = [];
  let active = 0;
  let acted = false;
  let asked = 0;
  const mark = () => {
    shown.forEach(([option], at) => option.setAttribute("aria-selected", String(at === active)));
    if (!shown.length) return field.removeAttribute("aria-activedescendant");
    field.setAttribute("aria-activedescendant", shown[active][0].id);
    shown[active][0].scrollIntoView({ block: "nearest" });
  };
  const go = () => {
    const chosen = shown[active];
    if (!chosen) return;
    acted = true;
    dialog.close();
    chosen[1]();
  };
  // APG's grouped listbox: each group named by its title, which is no option.
  const group = (at, name) => {
    const box = element("div", "palette-group");
    box.setAttribute("role", "group");
    const title = element("div", "palette-title", name);
    title.id = `palette-group-${at}`;
    title.setAttribute("role", "presentation");
    box.setAttribute("aria-labelledby", title.id);
    box.append(title);
    return box;
  };
  const optionOf = (parts, act) => {
    // A menu's item or a section of Settings after its place, a chevron between them, as a path is drawn.
    const option = element("div", "palette-option");
    parts.forEach((part, at) => option.append(...(at ? [" ", icon("chevron-right"), " "] : []), part));
    // The chevron is hidden from a screen reader: the path read with its parts apart, « Réglages, Général ».
    if (parts.length > 1) option.setAttribute("aria-label", parts.join(", "));
    const at = shown.length;
    option.id = `palette-option-${at}`;
    option.setAttribute("role", "option");
    // A click keeps the focus in the field, then acts.
    option.addEventListener("mousedown", (event) => event.preventDefault());
    option.addEventListener("click", () => {
      active = at;
      go();
    });
    shown.push([option, act]);
    return option;
  };
  // `reading`: the shell not answered yet for the words typed, nothing is said — « Rien ne correspond » only once it has
  // answered, never a status taken back a moment later (WCAG 4.1.3).
  const told = (reading = false) => {
    field.setAttribute("aria-expanded", String(shown.length > 0));
    list.hidden = !shown.length;
    said.textContent = shown.length || reading ? "" : fill(words.palette[3], field.value.trim());
    mark();
  };
  const draw = () => {
    const typed = folded(field.value).split(/\s+/).filter(Boolean);
    list.replaceChildren();
    shown = [];
    active = 0;
    for (const [at, name] of [[0, words.palette[1]], [1, words.palette[2]]]) {
      const kept = items.filter(([of, parts]) => of === at && typed.every((word) => folded(parts.join(" ")).includes(word)));
      if (!kept.length) continue;
      const box = group(at, name);
      for (const [, parts, act] of kept) box.append(optionOf(parts, act));
      list.append(box);
    }
    told(typed.length > 0);
    // D127's search (D128 criterion 2): the meetings whose summary or transcript holds the words, after those named so,
    // each once, its passage beneath, as the sidebar shows a result (#1400); Entrée opens it there (`cue`). They come when
    // the shell answers, the active option kept: they only ever join the list's end. The shell answers in parts (D127 c2):
    // asked again while its answer is not complete, each part's new meetings appended, « Nothing matches » said only
    // once every meeting is read.
    const now = ++asked;
    if (!typed.length) return;
    const typedNow = field.value;
    const listed = new Set(items.filter(([of, parts]) => of === 1 && typed.every((word) => folded(parts.join(" ")).includes(word))).map(([, , , href]) => href));
    const part = (result) => {
      if (now !== asked || !dialog.open || !result) return;
      for (const [tab, hit] of [...result.minutes.map((hit) => ["minutes", hit]), ...result.transcripts.map((hit) => ["transcript", hit])]) {
        const href = `#/meeting/${encodeURIComponent(nameOf(hit))}`;
        const row = document.querySelector(`#groups a.session[href="${CSS.escape(href)}"]`);
        if (listed.has(href) || !row) continue;
        listed.add(href);
        const box = list.querySelector("#palette-group-1")?.parentElement ?? list.appendChild(group(1, words.palette[2]));
        const option = optionOf([row.querySelector(".day").textContent], () => {
          cue = { name: nameOf(hit), tab, start: hit.start };
          location.hash = href;
        });
        const passage = element("span", "palette-said");
        if (hit.start !== null) passage.append(element("span", "at", clock(hit.start)), " ");
        passage.append(hit.passage);
        marking(passage, field.value.trim().split(/\s+/));
        option.append(" ", passage);
        box.append(option);
      }
      told(!result.complete);
      if (!result.complete) ask();
    };
    const ask = () => window.__TAURI__.core.invoke("searched", { typed: typedNow }).then(part, () => now === asked && dialog.open && told());
    ask();
  };
  field.addEventListener("input", draw);
  field.addEventListener("keydown", (event) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step && shown.length) {
      event.preventDefault();
      active = Math.min(Math.max(active + step, 0), shown.length - 1);
      mark();
    } else if (event.key === "Enter") {
      event.preventDefault();
      go();
    }
  });
  dialog.append(field, list, said);
  document.body.append(dialog);
  dialog.addEventListener("close", () => {
    dialog.remove();
    if (!acted && back instanceof HTMLElement && back.isConnected) back.focus();
  });
  roundTheDialog(dialog);
  draw();
  dialog.showModal();
  field.focus();
}
document.addEventListener("keydown", (event) => {
  if (event.altKey || event.isComposing || event.defaultPrevented || document.body.classList.contains("small-window")) return;
  if (document.getElementById("frame").hidden) return;
  const typing = event.target.closest?.("textarea, select, [contenteditable], input:not([type=checkbox], [type=radio], [type=button])");
  // A dialog, a menu open or a panel of the meeting's own keeps its keys (Échap above all).
  const held = document.querySelector("dialog[open], .menu:not([hidden]), #meeting .redo");
  const ctrl = event.ctrlKey || event.metaKey;
  if ((typing && !ctrl) || held) return;
  const meeting = !document.getElementById("meeting").hidden;
  const press = (id) => document.getElementById(id)?.click();
  const acts = ctrl
    ? event.shiftKey
      ? { KeyC: () => meeting && press("copy-minutes") }[event.code]
      : {
          KeyR: () => press("record"),
          KeyK: palette,
          Comma: () => (location.hash = "#/settings"),
          KeyF: () => {
            const search = meeting ? document.getElementById("search") : null;
            if (search && !search.hidden) {
              tabHolding(search);
              return search.focus();
            }
            if (document.body.classList.contains("folded")) fold(false);
            document.getElementById("find").focus();
          },
        }[event.code]
    : event.shiftKey && event.key !== "?"
      ? undefined
      : event.key === "Escape"
        ? location.hash.startsWith("#/settings") || meeting
          ? () => {
              backFrom = location.hash;
              if (history.length > 1) history.back();
              else location.hash = "#/";
            }
          : undefined
        : !singleKeys
          ? undefined
          : event.key === "?"
            ? keysSheet
            : { j: 1, k: -1 }[event.key.toLowerCase()] && (() => {
                const rows = [...document.querySelectorAll("#groups li:not([hidden]) .session")];
                const at = rows.findIndex((row) => row.getAttribute("href") === location.hash);
                const next = rows[at < 0 ? 0 : at + { j: 1, k: -1 }[event.key.toLowerCase()]];
                if (!next) return;
                next.focus();
                location.hash = next.getAttribute("href");
              });
  if (!acts) return;
  event.preventDefault();
  if (event.repeat) return;
  acts();
});
