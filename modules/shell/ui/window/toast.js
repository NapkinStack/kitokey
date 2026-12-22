"use strict";
// D120, criterion 4: an action that succeeds is said by the window's one toast (`#toast`, a status from the first
// paint, components.css's `.toast`), never in place: the copies, the diagnostic, a version made current, a making
// ended elsewhere. A failure is never the toast's: it stays said in place, beside its cause, or in the page's banner.
// D161: one place, the content pane's foot, centred on it (GNOME HIG: « towards the bottom of their parent window…
// horizontally centered »); 5 s at rest, 10 s with an action; waiting while the pointer rests on it or the focus is in
// it (WCAG 2.2.1); closed by its « Fermer » or Escape (AdwToast « always ha[s] a close button »). The small window
// gives it a line of its bar.
let toastFor = null;
let toastLeft = 0;
let toastSince = 0;
// Where the focus came from into the toast: given back to it when the toast goes from under the focus.
let toastFrom = null;

function toastGone() {
  clearTimeout(toastFor);
  toastFor = null;
  const had = toast.contains(document.activeElement);
  toast.hidden = true;
  toast.replaceChildren();
  if (had && toastFrom?.isConnected) toastFrom.focus();
  toastFrom = null;
}

function toastHeld() {
  return toast.matches(":hover") || toast.contains(document.activeElement);
}

// Its time runs only while nobody reads it: paused under the pointer or the focus, resumed where it stopped.
function toastRuns() {
  if (toast.hidden || toastHeld()) return;
  clearTimeout(toastFor);
  toastSince = performance.now();
  toastFor = setTimeout(toastGone, toastLeft);
}

function toastWaits() {
  if (toastFor === null) return;
  clearTimeout(toastFor);
  toastFor = null;
  toastLeft = Math.max(0, toastLeft - (performance.now() - toastSince));
}

// With an action — « Annuler » after a version made current (D121 4a), « Ouvrir » —, its button after the words, as
// GNOME's and Material's toasts; pressed, the toast goes and the action runs. « Fermer » last, an icon button.
function say(text, action = null) {
  clearTimeout(toastFor);
  toastFor = null;
  // The focus in the toast it replaces: kept there, on its « Fermer », still given back where it came from (WCAG 2.4.3).
  const had = toast.contains(document.activeElement);
  const from = toastFrom;
  toast.replaceChildren(icon("check"), element("span", "", text));
  if (action) {
    const act = element("button", "button ghost", action.label);
    act.type = "button";
    act.addEventListener("click", () => {
      toastGone();
      action.act();
    });
    toast.append(act);
  }
  const close = element("button", "toast-close");
  close.type = "button";
  close.setAttribute("aria-label", words.toast_close);
  close.title = words.toast_close;
  close.append(icon("x"));
  close.addEventListener("click", toastGone);
  toast.append(close);
  toast.hidden = false;
  if (had) {
    close.focus();
    toastFrom = from;
  }
  toastLeft = action ? 10000 : 5000;
  toastRuns();
}

// Each reading of the makings numbered: an answer a later reading has overtaken is dropped — the
// latest wins, never a making said still made over the stop that followed it (D92).
let makingsAsked = 0;

// The meeting shown whose voices step ended, until its page is drawn again (D239).
let voicesEnded = null;

async function readMakings() {
  const asked = ++makingsAsked;
  const read = await window.__TAURI__.core.invoke("makings").catch(() => null);
  if (asked !== makingsAsked) return;
  const before = makings;
  makings = read;
  // Only the meeting shown: its page hidden, the last one opened is no longer in front.
  const opened = document.getElementById("meeting").hidden ? null : document.getElementById("minutes-state")?.dataset.name;
  // The minutes or the transcript of the meeting shown written since its page was drawn, however
  // quickly: drawn again, to show them — unless the user has a panel open there, or is typing in
  // it, which a redraw would take from under them; then once that is done.
  // Refaire's dialog (D121) is the page's too, though outside #meeting: its card's « Refaire… » to come back to.
  const busy = document.querySelector("#meeting input:focus, #meeting textarea:focus, dialog.redo-dialog[open]");
  const drawn = (id) => document.getElementById(id)?.dataset.made;
  const moved = opened && makings
    && ((String(makings.made[opened] ?? 0) !== drawn("minutes-state") && minutesState(opened)?.kind !== "making")
      || (String(makings.transcripts_made[opened] ?? 0) !== drawn("transcript-state") && transcriptState(opened)?.kind !== "making"));
  // A first transcript cancelled, its page drawn while it was made: no offer to make it again until
  // the page is drawn anew, which nothing made asks for — drawn once more, then (D92).
  const unoffered = cancelledFrom && !cancelledFrom.drawn && cancelledFrom.id === "transcript-state" && cancelledFrom.name === opened
    && transcriptState(opened)?.kind === "stopped" && !document.getElementById("make-transcript");
  // Its voices step ended, told or not: drawn again, to say so on its lines or under its number (D239).
  if (opened && before?.voices?.includes(opened) && !read?.voices?.includes(opened)) voicesEnded = opened;
  if (voicesEnded !== opened) voicesEnded = null;
  if ((moved || unoffered || voicesEnded) && !busy) {
    voicesEnded = null;
    if (unoffered) cancelledFrom.drawn = true;
    refresh();
  }
  paintMakings();
  saidMadeHere(before, read, opened);
}

// D161, criterion 4: a making that ends while this window has the focus — the desktop's notification is then not
// sent (main.rs, `tell_made`) — and its meeting is not the one shown, said by the toast naming the meeting, with
// « Ouvrir ». Its own page says it by its card. A failure stays its page's and its row's. A transcript its minutes
// follow is said once, when they are written.
const meetingSaid = new Map();

function saidMadeHere(before, now, opened) {
  // The bar names the meeting and its stage itself, « Ouvrir » beside it (D109): it says no toast for it.
  if (!before || !now || !document.hasFocus() || words === null || location.hash === "#/small") return;
  const more = (counts, name) => (now[counts]?.[name] ?? 0) > (before[counts]?.[name] ?? 0) && name !== opened;
  const open = (name) => ({ label: words.toast_open, act: () => { location.hash = `#/meeting/${encodeURIComponent(name)}`; } });
  for (const name of Object.keys(now.made ?? {})) {
    if (more("made", name)) say(fill(words.minutes_ready_here, meetingSaid.get(name) ?? name), open(name));
  }
  for (const name of Object.keys(now.transcripts_made ?? {})) {
    const following = now.minutes?.name === name || now.minutes_waiting?.includes(name) || now.between?.includes(name);
    if (more("transcripts_made", name) && !following) say(fill(words.transcript_ready_here, meetingSaid.get(name) ?? name), open(name));
  }
}

const element = (tag, className, text) => {
  const made = document.createElement(tag);
  if (className) made.className = className;
  if (text !== undefined) made.textContent = text;
  return made;
};
// The window's one toast (`say`, D120 criterion 4; D161), in index.html from the first paint.
const toast = document.getElementById("toast");
toast.addEventListener("pointerenter", toastWaits);
toast.addEventListener("pointerleave", () => setTimeout(toastRuns));
toast.addEventListener("focusin", (event) => {
  if (!toast.contains(event.relatedTarget)) toastFrom = event.relatedTarget;
  toastWaits();
});
toast.addEventListener("focusout", () => setTimeout(toastRuns));
toast.addEventListener("keydown", (event) => {
  if (event.key !== "Escape") return;
  event.stopPropagation();
  event.preventDefault();
  toastGone();
});

