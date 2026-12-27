"use strict";
let searchWarmed = false;
// D147: the list is one Tab stop (WAI-ARIA APG, roving tabindex; Apple Mail's, GNOME Files'), ↑ ↓ J K inside it:
// the row focused, else the meeting shown, else the first. 30 meetings are as many Tabs away from the page as 7.
// Only a row a filter left shown is the stop: a hidden one would leave the list out of Tab (WCAG 2.2 SC 2.1.1).
function rowStop(to = document.activeElement?.closest?.("#groups .session")) {
  const rows = [...document.querySelectorAll("#groups .session")];
  const shown = rows.filter((row) => !row.closest("li").hidden);
  const stop = to ?? shown.find((row) => row.getAttribute("aria-current") === "page") ?? shown[0];
  for (const row of rows) row.tabIndex = row === stop ? 0 : -1;
}
document.getElementById("groups").addEventListener("focusin", (event) => {
  const row = event.target.closest?.(".session");
  if (row) rowStop(row);
});

// The sidebar's search (D61, D127): the words typed go to the shell, whose answers replace the list (`found`). The
// list's rows are never touched one by one while it answers: hiding 500 rows one at a time took WebKitGTK 1.9 s and
// showing them again 2.1 s (D127 c2, measured on the release build) — the list is hidden whole, in one write.
function sought() {
  // Accents and case aside, as the transcript's own search reads.
  const value = document.getElementById("find").value;
  // A filter by title left by a shell that did not answer: undone, the rows as they were.
  if (rowsFiltered) titleFiltered("");
  found(value, folded(value.trim()));
}

// The rows filtered by what their row says, the others hidden, the words marked: only when the shell did not answer
// (the search as it was before D127). Whether a row is left.
let rowsFiltered = false;
function titleFiltered(typed) {
  rowsFiltered = typed !== "";
  let any = false;
  for (const section of document.querySelectorAll("#groups .group")) {
    let some = false;
    for (const item of section.querySelectorAll("li")) {
      item.hidden = typed !== "" && !folded(item.textContent).includes(typed);
      marking(item, item.hidden ? "" : typed);
      some ||= !item.hidden;
    }
    section.hidden = !some;
    any ||= some;
  }
  rowStop();
  return any;
}

// D127a: the words typed sought in the meetings' summaries and transcripts too, by the shell (`searched`): the results
// grouped by where they were found, in a fixed order as Spotlight and GNOME's search keep theirs — « Titres »,
// « Comptes rendus », « Transcriptions » —, each its passage, the words marked and, from a transcript, its time, as
// Otter shows a passage; one per meeting and group. Until they come, the rows filtered by their title stay; the last
// words typed win; the shell unread, the rows filtered by their title are what is shown, as before.
// D127 c2: the shell answers within its deadline with what it read, newest meetings first, and says whether it is
// complete; until then « Recherche… » is said and the window asks again, each answer's new results appended after
// those drawn — never drawn anew, so the focus and the place stay —; an answer for words replaced since is dropped.
// A group draws its first 50, a button the others.
let searchAsked = 0;
const FOUND_FIRST = 50;
// The meeting a result opened, until its page is drawn: its tab, and from a transcript its line.
let cue = null;
async function found(value, typed) {
  const asked = ++searchAsked;
  const box = document.getElementById("found");
  const groups = document.getElementById("groups");
  const seeking = document.getElementById("seeking");
  const none = document.getElementById("none-found");
  none.hidden = true;
  foundSaid(0);
  if (typed === "") {
    seeking.hidden = box.hidden = true;
    groups.hidden = false;
    box.replaceChildren();
    return;
  }
  // The list hidden whole, the results' box in its place; « Recherche… » said at once when nothing is shown yet,
  // before the shell is asked. Results already shown stay until the new ones come.
  groups.hidden = true;
  box.hidden = false;
  if (!box.firstChild) seeking.hidden = false;
  // By group, what came and what is drawn of it; none drawn yet: the box is emptied at the first answer.
  let drawn = null;
  for (;;) {
    let result = null;
    try {
      result = await window.__TAURI__.core.invoke("searched", { typed: value });
    } catch {
      if (asked === searchAsked) {
        // The shell unread: the rows filtered by their title, as before D127.
        seeking.hidden = box.hidden = true;
        box.replaceChildren();
        groups.hidden = false;
        none.hidden = titleFiltered(typed);
        foundSaid(groups.querySelectorAll("li:not([hidden]) > a.session").length);
      }
      return;
    }
    // Replaced, here or by the shell, or an answer for other words: the newer search draws.
    if (asked !== searchAsked || result === null || result.typed !== value) return;
    // The result that held the focus, given it back once drawn anew, as `show()` gives a row back; gone from the
    // answer, the first result, or the field: never the body (#1489).
    let held = null;
    if (drawn === null) {
      const had = document.activeElement?.closest?.("#found a.found");
      if (had) held = [had.closest(".found-group").getAttribute("aria-labelledby"), had.getAttribute("href")];
      drawn = new Map();
      box.replaceChildren();
      // A meeting is found by its name as its row says it too: an untitled one is named by its day, and the shell
      // knows titles alone (`screens-and-delight.md` §2 C; #1400, the list's own search before D127a). Every title
      // comes with the first answer.
      const titles = new Set(result.titles.map(nameOf));
      for (const one of groups.querySelectorAll("a.session")) {
        const day = one.querySelector(".day").textContent;
        const name = decodeURIComponent(one.getAttribute("href").slice("#/meeting/".length));
        if (!titles.has(name) && folded(day).includes(typed)) result.titles.push({ folder: name, passage: day, start: null });
      }
    }
    foundMore(box, groups, drawn, result, typed);
    if (held) ([...box.querySelectorAll(`.found-group[aria-labelledby="${held[0]}"] a.found`)].find((a) => a.getAttribute("href") === held[1])
      ?? box.querySelector("a.found") ?? document.getElementById("find")).focus({ preventScroll: true });
    seeking.hidden = result.complete;
    // « Nothing found » once every meeting is read, never while it reads.
    none.hidden = !result.complete || drawn.size > 0;
    if (result.complete) return foundSaid(new Set([...drawn.values()].flatMap((group) => group.hits.map(nameOf))).size);
  }
}

// How many meetings were found, said once every meeting is read (#1946): the results are in sight, so to a screen reader
// alone. Its status is always in the page: one shown with its words already in it is not announced (WCAG 2.2, ARIA22).
function foundSaid(count) {
  document.getElementById("found-said").textContent = count === 0 ? "" : fill(words.found_counted[count === 1 ? 0 : 1], count);
}

// An answer's results not yet come, appended to their group, the group made in its place when it has its first; a
// group's first 50 drawn, a button the others.
function foundMore(box, groups, drawn, result, typed) {
  [["titles", null], ["minutes", "minutes"], ["transcripts", "transcript"]].forEach(([key, tab], at) => {
    let group = drawn.get(key);
    const come = result[key].slice(group?.hits.length ?? 0);
    if (come.length === 0) return;
    if (!group) {
      const section = element("section", "group found-group");
      const heading = element("h2", "found-head", words.found[at]);
      heading.id = `found-${key}`;
      section.setAttribute("aria-labelledby", heading.id);
      const list = element("ol");
      const more = element("button", "button ghost found-more");
      more.type = "button";
      more.hidden = true;
      section.append(heading, list, more);
      group = { section, list, more, hits: [], shows: 0, all: false };
      more.addEventListener("click", () => {
        group.all = true;
        const first = group.shows;
        drawHits(group, groups, key, tab, typed);
        group.list.querySelectorAll("a.found")[first]?.focus();
      });
      drawn.set(key, group);
      // In the groups' fixed order: before the first drawn that comes after it.
      const after = ["titles", "minutes", "transcripts"].slice(at + 1).map((one) => drawn.get(one)?.section).find(Boolean);
      box.insertBefore(section, after ?? null);
    }
    group.hits.push(...come);
    drawHits(group, groups, key, tab, typed);
  });
}

// A group's results not yet drawn: up to its first 50, or all once asked; the button says how many are left.
function drawHits(group, groups, key, tab, typed) {
  const until = group.all ? group.hits.length : Math.min(group.hits.length, FOUND_FIRST);
  for (const hit of group.hits.slice(group.shows, until)) {
    const name = nameOf(hit);
    const link = element("a", "card session found");
    link.href = `#/meeting/${encodeURIComponent(name)}`;
    // The meeting it is in, named as its row names it: its title, or its day; beneath a title found, its day, the
    // passage already being its title.
    const row = groups.querySelector(`a.session[href="${link.getAttribute("href")}"]`);
    const of = key !== "titles" ? row?.querySelector(".day") : row?.querySelector(".on") ?? row?.querySelector(".length");
    const passage = element("span", "passage", hit.passage);
    marking(passage, typed.split(/\s+/));
    // From a transcript, its time before the passage, as the transcript sets a line's: never under a date, where
    // it would read as an hour.
    const said = element("span", "found-line");
    if (hit.start !== null) said.append(element("span", "at", clock(hit.start)));
    said.append(passage);
    link.append(said, element("span", "of", of?.textContent ?? name));
    link.addEventListener("click", () => (cue = { name, tab, start: hit.start }));
    const item = element("li");
    item.append(link);
    group.list.append(item);
  }
  group.shows = until;
  const left = group.hits.length - until;
  group.more.hidden = left === 0;
  if (left > 0) group.more.textContent = fill(words.found_more, left);
}
// ↓ from the search to the first result; ↓ and ↑ through them, ↑ from the first back to the search: the results a
// list the arrows walk, each a link Tab reaches too.
document.getElementById("find").addEventListener("keydown", (event) => {
  const first = document.querySelector("#found:not([hidden]) a.found");
  if (event.key === "ArrowDown" && first) {
    event.preventDefault();
    first.focus();
  }
});
document.getElementById("found").addEventListener("keydown", (event) => {
  if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
  const links = [...document.querySelectorAll("#found a.found")];
  const at = links.indexOf(document.activeElement);
  if (at === -1) return;
  event.preventDefault();
  const next = at + (event.key === "ArrowDown" ? 1 : -1);
  (next < 0 ? document.getElementById("find") : links[Math.min(next, links.length - 1)]).focus();
});
// The page a result opened, once drawn: on the tab holding what was found; from a transcript, its line in view and
// focused, the player cued there, not playing (D127a).
function cued(page, name) {
  if (cue?.name !== name) return;
  const { tab, start } = cue;
  cue = null;
  // The result pressed is gone with the search: the focus goes to what it opened, never the body (#1400). From a
  // summary, its tab where the page is tabbed; else the meeting's name, as a page opened says it (APG).
  const name_ = page.querySelector(".meeting-title h1");
  const toName = () => {
    if (!name_) return;
    name_.tabIndex = -1;
    name_.focus({ preventScroll: true });
  };
  const summary = document.getElementById("meeting-tabs-panel-minutes");
  if (tab === "minutes") tabHolding(summary);
  if (tab !== "transcript") {
    if (tab === "minutes" && summary?.getAttribute("role") === "tabpanel") summary.focus({ preventScroll: true });
    else toName();
    return;
  }
  const lines = page.querySelector(".lines");
  const line = lines && [...lines.children].find((one) => Number(one.dataset.start) === start);
  if (!line) return toName();
  tabHolding(line);
  roam(lines, line);
  (line.querySelector("button.at") ?? line.closest("[role=tabpanel]"))?.focus({ preventScroll: true });
  line.scrollIntoView({ block: "center" });
  if (player?.name === name) player.seek(start);
}

// How long a side is silent before the bar says it, in seconds (D90).
const SILENT_SAID = 120;

