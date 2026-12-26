"use strict";
// ↑ and ↓ on the list: the meeting above or below shown in the pane, the focus on its row (D61).
document.getElementById("groups").addEventListener("keydown", (event) => {
  if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
  const rows = [...document.querySelectorAll("#groups li:not([hidden]) .session")];
  const at = rows.indexOf(event.target.closest(".session"));
  const next = rows[at + (event.key === "ArrowDown" ? 1 : -1)];
  if (at < 0 || !next) return;
  event.preventDefault();
  next.focus();
  location.hash = next.getAttribute("href");
});
// The empty pane's own gesture (D61's board 5): the sidebar's, offered where the eye is.
document.getElementById("empty-record").addEventListener("click", () => document.getElementById("record").click());
document.getElementById("empty-again").addEventListener("click", () => refresh());
// Placed as a meeting and opened: its page says it being heard, then written (D126).
document.getElementById("empty-example").addEventListener("click", async () => {
  const failed = document.getElementById("empty-failed");
  failed.hidden = true;
  try {
    const { name } = await window.__TAURI__.core.invoke("example_tried");
    location.hash = `#/meeting/${encodeURIComponent(name)}`;
  } catch (why) {
    failed.textContent = why;
    failed.hidden = false;
  }
});
// The purchase asked, then the licence read again by the shell: bought, nothing is said any more.
// One purchase at a time: « Acheter » is disabled until the Store has answered (D83).
document.getElementById("buy").addEventListener("click", async () => {
  const buy = document.getElementById("buy");
  if (buy.disabled) return;
  // On the Mac, Apple's answer is said under it (D139).
  if (selling) return storeFromSidebar("unlock");
  buy.disabled = true;
  try {
    paintRefused((await window.__TAURI__.core.invoke("buy")).refused);
  } finally {
    buy.disabled = false;
  }
});
document.getElementById("restore").addEventListener("click", () => storeFromSidebar("restore"));
async function storeFromSidebar(what) {
  const answer = await askStore(what, document.getElementById("store-said"));
  if (answer) paintRefused(answer.header.refused);
}
document.getElementById("pane-again").addEventListener("click", () => refresh());
// Its new state at once, the command answering after it; a second click meanwhile asks nothing.
// Answered, the shell's word: a press it took for the same one, or a start that failed, shows (D68).
document.getElementById("record").addEventListener("click", async () => {
  if (recordAsked !== null) return;
  recordAsked = !document.getElementById("record").classList.contains("live");
  paintRecord(recordAsked, false);
  try {
    await window.__TAURI__.core.invoke("record");
  } finally {
    recordAsked = null;
  }
  const { recording, stopping, refused, offered } = await window.__TAURI__.core.invoke("header");
  paintRecord(recording, stopping);
  paintRefused(refused);
  if (offered) return refresh();
  // The recording says it started, or stopped, a moment later: then the header follows.
  setTimeout(refresh, 1200);
});
// The header follows a recording started or stopped elsewhere — the tray, the shortcut — while
// the window is shown: asked lightly, every second and a half.
setInterval(async () => {
  if (document.hidden || words === null) return;
  const asked = await window.__TAURI__.core.invoke("header").catch(() => null);
  if (asked === null) return;
  lastStopped = asked.last ?? null;
  readMakings();
  const { recording, stopping, shortcut, refused, offered } = asked;
  // Bought or approved elsewhere, or a start refused from the tray: the page before the trial goes, or comes (D139).
  // Never taken away while Apple is asked from it: its answer draws the window anew.
  if (offered !== offerDrawn && (offered || !storeAsked)) refresh();
  takeAppearance(asked.appearance);
  // Where its banner is seen: neither the small window nor the first run's assistant (D265).
  if (asked.reports_due && document.querySelector(".frame").checkVisibility()) offerReports();
  // The shortcut, granted or changed meanwhile: in the recording's tooltip and the empty state (D89).
  recordKeys = shortcut ?? null;
  paintRecord(recording, stopping);
  paintRefused(refused);
  const keys = document.getElementById("empty-keys");
  keys.textContent = shortcut ?? "";
  keys.hidden = !shortcut;
}, 1500);
refresh();
// The window opened on Settings themselves: no address changed, the list is read again all the same (D221).
if (location.hash.startsWith("#/settings")) listReadAgain();
// Coming back to the window draws it anew — unless something is being chosen or typed there: that stays.
window.addEventListener("focus", () => {
  // Back from a list's menu, not from elsewhere: nothing drawn anew (#944).
  const menu = inMenu;
  inMenu = false;
  if (!choosing() && !menu) refresh();
});
window.addEventListener("hashchange", (event) => {
  // Settings opened from elsewhere, not a tab of theirs: the list read again (D221).
  if (location.hash.startsWith("#/settings") && !new URL(event.oldURL).hash.startsWith("#/settings")) listReadAgain();
  // « Réglages » asked while Settings are drawn at one of their tabs: the same page — its tab's address kept,
  // nothing drawn, what is typed stays (D123), as when Settings were one address. Only from that tab itself: from
  // another address asked meanwhile (a meeting still opening), Settings are drawn anew, and that meeting's late
  // answer is for an address left (AP).
  if (location.hash === "#/settings" && drawnAddress?.startsWith("#/settings/") && new URL(event.oldURL).hash === drawnAddress
    && !document.getElementById("settings").hidden) {
    history.replaceState(null, "", drawnAddress);
    return;
  }
  // Another address: the page still shown, or its agreement, acts on its own meeting: no press and
  // no focus there until what was asked is drawn — never one sent for a meeting left.
  leavePage();
  rowLeft = true;
  document.getElementById("pane-said").hidden = true;
  notShown(false);
  serviceAnswer = null;
  for (const path of Object.values(guided)) {
    path.answers = new Map();
    path.chosen = {};
    path.advanced = null;
  }
  if (nameRefused) paneSays(nameRefused);
  nameRefused = null;
  // Another address: the assistant, shown again, is drawn anew — even if the drawing that left it was cut short.
  delete document.getElementById("welcome").dataset.shown;
  redoOnTheWay();
  refresh();
  window.scrollTo(0, 0);
});
