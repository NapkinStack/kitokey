"use strict";
// What a meeting holds, at a row's end (boards 2 and 4): an icon each, its word its name and tooltip.
function marks(session, words) {
  const held = element("span", "marks");
  for (const [on, glyph, name, kind] of [
    [session.confidential, "lock", words.confidential_chip, "locked"],
    [session.minutes, "file-text", words.minutes, "made"],
    [session.transcript, "captions", words.transcript, "heard"],
  ]) {
    if (!on) continue;
    const mark = element("span", `mark ${kind}`);
    mark.setAttribute("role", "img");
    mark.setAttribute("aria-label", name);
    mark.title = name;
    mark.append(icon(glyph));
    // Turned from what was being made: said by one small pop, once (D69).
    if (kind === "made" && chipsMaking.delete(nameOf(session))) mark.classList.add("turned");
    held.append(mark);
  }
  return held;
}

function row(session, words) {
  const item = document.createElement("li");
  const link = document.createElement("a");
  link.className = "card session";
  link.href = `#/meeting/${encodeURIComponent(nameOf(session))}`;
  link.dataset.state = session.state;
  const when = document.createElement("div");
  when.className = "when";
  const title = document.createElement("span");
  title.className = "day";
  // Named by its minutes (D48): the name whole in its tooltip, the date beneath it.
  title.textContent = session.title ?? heading(session, words);
  meetingSaid.set(nameOf(session), title.textContent);
  if (session.title) title.title = session.title;
  if (session.title) when.append(guessedOn(session, words, false));
  else when.append(title);
  if (session.seconds !== null) {
    const lasted = document.createElement("span");
    lasted.className = "length";
    lasted.textContent = length(session.seconds);
    when.append(lasted);
  }
  // In the sidebar (D61, D89): the date and length, what it holds at their end; a state not at rest below.
  const line = element("div", "line");
  line.append(when, marks(session, words));
  // A name has the row's whole width, its date under it.
  if (session.title) link.append(title);
  link.append(line, holdings(session, words, true));
  item.append(link);
  return item;
}

// A button's words, written only when they change: WebKit gives no click to a press whose words were written again
// under it, were they the same, and the header is painted every second and a half.
function relabel(button, text) {
  if (button.textContent !== text) button.textContent = text;
}

// The header's button, as the shell says the recording is — or as the user just asked it to be,
// until the command has answered (D68).
let recordAsked = null;
let recordRefocus = false;
// The shortcut, said in the recording's tooltip rather than on a line under it (D89).
let recordKeys = null;
function paintRecord(recording, stopping) {
  const live = recordAsked ?? recording;
  // Ending, it waits: *Arrêt…*, a click then would ask nothing.
  const ending = recordAsked === false || (recordAsked === null && stopping);
  const said = ending ? words.record_stopping : live ? words.record_stop : words.record_start;
  relabel(document.getElementById("record-said"), said);
  // Ctrl+R in the window (D128); the desktop's own shortcut beside it, which works from anywhere.
  document.getElementById("record").title = `${said} (${[keysHeld()[0], recordKeys].filter(Boolean).join(" · ")})`;
  document.getElementById("record").classList.toggle("live", live);
  // The name says it too (D89): its dot red and larger while recording, the cut around it following.
  document.querySelector(".brand").classList.toggle("live", live);
  for (const id of ["name-dot", "name-gap"]) {
    const circle = document.getElementById(id);
    circle.setAttribute("r", live ? circle.dataset.live : circle.dataset.rest);
  }
  // Disabled, it loses the focus: given back with the button, for whoever stopped by the keyboard.
  const button = document.getElementById("record");
  if (ending && document.activeElement === button) recordRefocus = true;
  button.disabled = ending;
  if (!ending && recordRefocus) {
    recordRefocus = false;
    if (document.activeElement === document.body) button.focus();
  }
}

// A start refused, the trial over (D83): no failure, said as information; buying, the one action
// left, holds the primary style unless the pane shows its own (paintLead, D206), the recording's gesture its secondary one until bought (D69).
let selling = false;
function paintRefused(refused) {
  refusedNow = refused;
  paintLead();
  const said = document.getElementById("refused");
  said.textContent = words.trial_over;
  said.hidden = !refused;
  const buy = document.getElementById("buy");
  relabel(buy, words.buy);
  buy.hidden = !refused;
  // The Mac's store gives a purchase back on the person's gesture (App Review Guidelines, 3.1.1).
  const restore = document.getElementById("restore");
  relabel(restore, words.restore);
  restore.hidden = !refused || !selling;
  if (!refused) document.getElementById("store-said").hidden = true;
}

// One primary action per view (D206, #1236; GNOME HIG's one suggested action, Apple HIG's one default button): the
// pane's own when it shows one — the empty pane's « Enregistrer » (D150, kept by cycle 14's amendment of 2026-12-08),
// « Réessayer », a meeting's « Transcrire », a page's « Envoyer » —, and the sidebar's « Démarrer » then takes the
// secondary style, as Linear's and Notion's sidebars keep their « New » quiet beside a page's own action; else the
// sidebar's leads. The trial over, « Acheter » takes the sidebar's place under the same rule (D69 under D206): primary
// when the pane shows no action of its own, secondary and still shown beside one (« Transcrire »). Read again at each
// change of the pane.
let refusedNow = false;
function paintLead() {
  document.getElementById("empty-record").classList.toggle("primary", !refusedNow);
  document.getElementById("empty-record").classList.toggle("secondary", refusedNow);
  const led = [...document.getElementById("pane").querySelectorAll(".button.primary")].some((b) => b.checkVisibility());
  const record = document.getElementById("record");
  record.classList.toggle("primary", !refusedNow && !led);
  record.classList.toggle("secondary", refusedNow || led);
  document.getElementById("buy").classList.toggle("primary", !led);
  document.getElementById("buy").classList.toggle("secondary", led);
}
// Read once a frame, when the frame lays out anyway: a layout forced at each change of the pane slows the page.
let leadAsked = false;
new MutationObserver(() => {
  if (leadAsked) return;
  leadAsked = true;
  requestAnimationFrame(() => {
    leadAsked = false;
    paintLead();
  });
}).observe(document.getElementById("pane"),
  { subtree: true, childList: true, attributes: true, attributeFilter: ["hidden", "class", "open"] });

// The list as it was last drawn, before what is painted on its rows since: the search, the meeting open, a making.
let drawnList = "";
// A first run just ended (D126): its third screen is the empty window, said ready, until a meeting is there.
let firstRunEnded = false;

function show({ words, folder, sessions, recording, stopping, shortcut, folded, single_keys, zoom, unreadable, refused, sells }) {
  document.documentElement.lang = words.locale;
  // D175: the full window at the zoom left, over GNOME's text scale, read once at its first drawing.
  if (!zoomTaken && zoomed()) {
    zoomTaken = true;
    zoomKept = zoom ?? 1;
    zoomApply();
    window.__TAURI__.core.invoke("text_scale").then((scale) => {
      textScale = scale;
      zoomApply();
    }).catch(() => {});
  }
  // The header's gesture, as the board has it: start or stop, with the shortcut beside.
  // The sidebar's secondary actions: icons, each with its tooltip and its name (D69, D89); Settings in words, and the
  // recording's microphone at rest, its dot while it runs (D246, D218's board 1).
  for (const [id, glyph, name] of [["free-link", "hard-drive", words.free], ["small-link", "picture-in-picture-2", words.small]]) {
    const button = document.getElementById(id);
    if (!button.firstChild) button.append(icon(glyph));
    button.title = name;
    button.setAttribute("aria-label", name);
  }
  // D128: Settings' and the recording's own shortcuts, in the tooltip and to a screen reader.
  const settingsLink = document.getElementById("settings-link");
  // Drawn once, its words alone changed after: a click that also brings the window back keeps what it pressed.
  if (!settingsLink.firstChild) settingsLink.append(icon("sliders-vertical"), element("span"));
  relabel(settingsLink.querySelector("span"), words.settings);
  settingsLink.title = `${words.settings} (${keysHeld()[2]})`;
  settingsLink.setAttribute("aria-keyshortcuts", "Control+Comma");
  const record = document.getElementById("record");
  if (!record.querySelector(".glyph")) record.prepend(icon("mic"));
  record.setAttribute("aria-keyshortcuts", "Control+R");
  singleKeys = single_keys;
  document.getElementById("free-link").hidden = sessions.length === 0;
  // At rest too: the small window is the user's to choose (D35).
  document.getElementById("small-link").hidden = false;
  recordKeys = shortcut ?? null;
  paintRecord(recording, stopping);
  selling = sells;
  paintRefused(refused);
  const keys = document.getElementById("empty-keys");
  keys.textContent = shortcut ?? "";
  keys.hidden = !shortcut;
  document.getElementById("sidebar").setAttribute("aria-label", words.meetings);
  document.getElementById("sections").setAttribute("aria-label", words.sections);
  document.getElementById("pane-back").replaceChildren(icon("chevron-left"), words.back);
  // Folded as the user left it (D61), each button named with its shortcut.
  document.body.classList.toggle("folded", folded);
  const folding = /Mac/.test(navigator.platform) ? "⌘B" : "Ctrl+B";
  for (const [id, name, glyph] of [["fold", words.fold, "panel-left-close"], ["unfold", words.unfold, "panel-left-open"]]) {
    const button = document.getElementById(id);
    if (!button.firstChild) button.append(icon(glyph));
    button.setAttribute("aria-label", name);
    button.title = `${name} (${folding})`;
  }
  const find = document.getElementById("find");
  find.placeholder = words.find_meetings;
  find.setAttribute("aria-label", words.find_meetings);
  // Ctrl+K said where the eye looks for a search (D128b): in its tooltip, a screen reader's description. Not its
  // aria-keyshortcuts: those name what focuses this field, and Ctrl+K focuses the palette's.
  find.title = `${words.palette[0]} (${keysHeld()[5]})`;
  // The search field's icon in it, as the board draws it (D89); the field and it hidden with no meeting.
  if (!find.previousElementSibling) find.before(icon("search"));
  find.hidden = find.parentElement.hidden = sessions.length === 0;
  document.getElementById("none-found").textContent = words.none_found;
  document.getElementById("seeking").textContent = words.seeking;
  const weight = document.getElementById("weight");
  weight.hidden = sessions.length === 0;
  // A folder that cannot be read is no empty list: said, and tried again (D67).
  // Once a meeting is there, the first run is over for good: removed again, the window says its ordinary words.
  if (sessions.length > 0) firstRunEnded = false;
  const ready = firstRunEnded && !unreadable && sessions.length === 0;
  document.getElementById("none").textContent = unreadable ? fill(words.list_unread, folderSaid(folder, words)) : ready ? words.ready_title : words.none;
  // Where Kitokey looks, said under the action, never in the sentence (#775): a path is no title.
  document.getElementById("empty-folder").textContent = unreadable || ready ? "" : words.none_folder;
  document.getElementById("empty-folder").hidden = unreadable || ready;
  document.getElementById("none-do").textContent = unreadable ? words.list_unread_do : ready ? words.ready_says : words.none_do;
  // Ready, the first run's third screen (D218's board 7): the words and the two actions centred in the pane, no card.
  document.getElementById("empty").classList.toggle("first-ready", ready);
  document.getElementById("none").parentElement.classList.toggle("card", !ready);
  // No meeting, outside the first run: direction 1's picture (D163), drawn once, never again at each redraw of
  // the list: its motion is not started over.
  const plain = !ready && !unreadable && sessions.length === 0;
  const emptyPictured = document.querySelector("#empty .empty-picture");
  if (!plain) emptyPictured?.remove();
  else if (!emptyPictured) document.getElementById("none").before(emptyPicture());
  // Its words the sidebar's; its style the view's one primary action, the sidebar's then secondary (paintLead, D206).
  relabel(document.getElementById("empty-record"), words.record_start);
  document.getElementById("empty-record").hidden = recording || unreadable;
  // The example a newcomer tries (D126); its voices' licence is in the package's notices. A leading glyph, Lucide's
  // sparkles as the first run's summary written, says it is an action (D171; Linear's and Notion's empty states).
  document.getElementById("empty-example").replaceChildren(icon("sparkles"), element("span", "", words.example_try));
  document.getElementById("empty-example").hidden = recording || unreadable;
  relabel(document.getElementById("empty-again"), words.try_again);
  document.getElementById("empty-again").hidden = !unreadable;
  paintLead();

  const audio = sessions.reduce((sum, s) => sum + s.audio, 0);
  const text = sessions.reduce((sum, s) => sum + s.text, 0);
  document.getElementById("total").textContent = size(audio + text, words);
  const taken = sessions.length === 1 ? words.weight_one : words.weight;
  document.getElementById("taken").textContent = fill(taken, sessions.length);

  const now = new Date();
  const groups = document.getElementById("groups");
  // Drawn anew at each reading: the row that held the focus holds it again.
  const focused = document.activeElement?.closest?.("#groups .session")?.getAttribute("href");
  const fresh = document.createElement("div");
  let current = null;
  for (const session of sessions) {
    const name = group(dayOf(session), now, words);
    if (!current || current.name !== name) {
      const section = document.createElement("section");
      section.className = "group";
      const heading = document.createElement("h2");
      heading.textContent = name;
      const list = document.createElement("ol");
      section.append(heading, list);
      fresh.append(section);
      current = { name, list };
    }
    current.list.append(row(session, words));
  }
  // Read again and unchanged, the rows stay: one replaced under a press never gets its click (`relabel`).
  if (fresh.innerHTML !== drawnList) {
    drawnList = fresh.innerHTML;
    groups.replaceChildren(...fresh.childNodes);
  }
  rowStop();
  if (focused) groups.querySelector(`.session[href="${CSS.escape(focused)}"]`)?.focus({ preventScroll: true });
  sought();
  // The meetings' texts read for the search from the first list drawn (D127 c2), not only once its field is focused:
  // the first word typed finds them read. Off the window's thread; nothing waits on it.
  if (sessions.length > 0 && !searchWarmed) {
    searchWarmed = true;
    window.__TAURI__.core.invoke("search_warmed").catch(() => {});
  }
}
