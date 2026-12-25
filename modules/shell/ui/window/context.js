"use strict";
// A meeting's context (D59): the field, its count, and the script it is written in. Never more
// than the shell takes, counted as it counts: in characters, not in UTF-16's units.
const CONTEXT_MOST = 400;
// Latin and Cyrillic are heard whole within the 400; another script — Greek, Arabic, Chinese… —
// may be cut by Whisper or refused by a service (#489).
const otherScript = /[^\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Common}\p{Script=Inherited}]/u;

function contextField(words, text, save, id) {
  const area = element("textarea", "context-text");
  area.id = id;
  area.value = text;
  const count = element("span", "context-count");
  count.id = `${id}-count`;
  // Announced as it changes, as a status is.
  count.setAttribute("role", "status");
  area.setAttribute("aria-describedby", count.id);
  const painted = () => {
    const left = CONTEXT_MOST - [...area.value].length;
    const leftSaid = fill(words.context_left[left <= 1 ? 0 : 1], left);
    const other = otherScript.test(area.value);
    count.textContent = other ? `${leftSaid} · ${words.context_script}` : `${fill(words.context_most, CONTEXT_MOST)} · ${leftSaid}`;
    count.classList.toggle("other-script", other);
  };
  // A character typed past the most is not taken; a paste or a drop too long is let in, then cut
  // to it below — refused whole, nothing of it would be taken.
  area.addEventListener("beforeinput", (event) => {
    if (/^insertFrom(Paste|Drop)/.test(event.inputType)) return;
    const data = event.data ?? (/^insert(LineBreak|Paragraph)$/.test(event.inputType) ? "\n" : null);
    if (data === null || !event.inputType.startsWith("insert")) return;
    const replaced = [...area.value.slice(area.selectionStart, area.selectionEnd)].length;
    if ([...area.value].length - replaced + [...data].length > CONTEXT_MOST) event.preventDefault();
  });
  area.addEventListener("input", () => {
    const typed = [...area.value];
    if (typed.length > CONTEXT_MOST) area.value = typed.slice(0, CONTEXT_MOST).join("");
    painted();
    save(area.value);
  });
  painted();
  return { area, count, painted };
}

// The context last typed on the page, and when it was written: `Infinity` until it is. Later than the page's last
// reading of its meeting, it is what a drawing shows, never the older text that was read (#1842). Refused, `over` is the
// text its file still held: while it does, a drawing shows what was typed, and writes it again.
let contextTyped = null;

// The meeting whose context was opened from its row: open still when its page is drawn again.
let contextOpen = null;

// The context on a meeting's page: shown and written, closed while a making of it runs or its
// transcript is left unfinished, and made again with it when what was made had another. Its row
// (D89, board 4): the context, opened by it, then the meeting's other settings; their sentences under it.
function contextCard(session, { context, transcript, minutes }, words, settings, sentences) {
  const name = nameOf(session);
  const card = element("section", "settings context");
  card.id = "context";
  card.dataset.name = name;
  card.dataset.changed = String(context.changed);
  // Unfinished, nothing making it: continued with another context, it would be refused.
  card.dataset.unfinished = String(transcript.state === "present" && !transcript.complete);
  const said = element("p", "says");
  said.id = "context-said";
  said.setAttribute("role", "status");
  const changed = element("div", "context-changed");
  changed.id = "context-changed";
  // It names what it starts (D113): the transcript, and the summary when one follows it — the meeting
  // has one, or Settings make it —, as the shell says each time it reads the context.
  const redo = element("button", "button secondary");
  const naming = (shown) => (redo.textContent = words.context_redo[shown.minutes_after ? 1 : 0]);
  naming(context);
  redo.type = "button";
  redo.id = "context-redo";
  redo.addEventListener("click", async () => {
    waiting(redo, true);
    await window.__TAURI__.core.invoke("context_redo", { name }).catch((why) => {
      said.textContent = fill(words.not_saved, why);
    });
    await readMakings();
    waiting(redo, false);
  });
  changed.append(element("p", "says", words.context_changed[minutes.state === "present" ? 1 : 0]), redo);
  const toggle = element("button", "setting context-toggle");
  toggle.type = "button";
  toggle.id = "context-toggle";
  toggle.setAttribute("aria-controls", "context-panel");
  const named = element("span", "name", fill(words.labelled, words.context_title));
  const value = element("b", "value");
  toggle.append(icon("message-square-text"), named, value);
  const valued = (text) => {
    named.hidden = text.trim() === "";
    value.textContent = text.trim() || words.context_add;
  };
  const panel = element("div", "context-panel");
  panel.id = "context-panel";
  const opened = (open) => {
    panel.hidden = !open;
    toggle.setAttribute("aria-expanded", String(open));
    contextOpen = open ? name : null;
  };
  const late = contextTyped?.name === name && contextTyped.text !== context.text
    && (contextTyped.written > meetingRead || contextTyped.over === context.text);
  const text = late ? contextTyped.text : context.text;
  if (late && contextTyped.over !== undefined) said.textContent = words.context_not_saved;
  // What its file holds, as far as this page knows.
  let kept = late && Number.isFinite(contextTyped.written) && contextTyped.over === undefined ? text : context.text;
  const save = async (text) => {
    valued(text);
    const typed = (contextTyped = { name, text, written: Infinity });
    // Written now: what it could not read back is no longer the last word.
    delete card.dataset.unread;
    try {
      const shown = await window.__TAURI__.core.invoke("context_saved", { name, text });
      typed.written = performance.now();
      kept = text;
      card.dataset.changed = String(shown.changed);
      naming(shown);
      said.textContent = "";
    } catch {
      typed.written = 0;
      typed.over = kept;
      said.textContent = words.context_not_saved;
    }
    paintContext();
  };
  const { area, count } = contextField(words, text, save, "context-text");
  area.rows = 3;
  area.placeholder = words.context_example;
  const label = element("label", "context-label", words.context_label);
  label.htmlFor = area.id;
  // Made again from its audio: a meeting whose audio was freed is not offered it.
  card.dataset.redo = String(session.audio > 0);
  toggle.addEventListener("click", () => {
    opened(panel.hidden);
    paintContext();
    if (!panel.hidden) area.focus();
  });
  valued(text);
  opened(contextOpen === name);
  const row = element("div", "settings-row");
  row.append(toggle, ...settings);
  panel.append(label, area, count, element("p", "says", words.context_why));
  card.append(row, ...sentences, said, changed, panel);
  // Read before it: whether what was made had this context is asked anew, by writing it again.
  if (late) save(text);
  return card;
}

// The context's field as the makings stand: closed and said while one of its meeting runs.
function paintContext() {
  const card = document.getElementById("context");
  if (!card) return;
  const name = card.dataset.name;
  const making = minutesState(name)?.kind === "making" || transcriptState(name)?.kind === "making";
  const closed = making ? words.context_making : card.dataset.unfinished === "true" ? words.context_unfinished : null;
  const area = document.getElementById("context-text");
  // A making of it ended: whether what is there now was made with this context is read again.
  if (card.dataset.making === "true" && !making) {
    window.__TAURI__.core
      .invoke("context_shown", { name })
      .then((shown) => {
        card.dataset.changed = String(shown.changed);
        const redo = document.getElementById("context-redo");
        if (redo) redo.textContent = words.context_redo[shown.minutes_after ? 1 : 0];
        delete card.dataset.unread;
        paintContext();
      })
      // Its flag and its text stay as they were, and that they could not be read back is said.
      .catch((why) => {
        card.dataset.unread = fill(words.context_not_read, why);
        paintContext();
      });
  }
  card.dataset.making = String(making);
  area.readOnly = closed !== null;
  const said = document.getElementById("context-said");
  if (closed !== null) said.textContent = closed;
  else if (card.dataset.unread) said.textContent = card.dataset.unread;
  else if (said.textContent !== words.context_not_saved) said.textContent = "";
  // Closed while a making runs: said with its field, not under the row, where each making would move the page (D264).
  said.hidden = said.textContent === "" || (closed !== null && document.getElementById("context-panel").hidden);
  document.getElementById("context-changed").hidden = closed !== null || card.dataset.changed !== "true" || card.dataset.redo !== "true";
}

// Who spoke, from the lines themselves (D264): never who was invited, nor how many were in the room. Counted once every
// line of the call has its voice; the microphone's side alone, or a line of nobody told, would make the count a guess.
const PEOPLE_MOST = 5;
function peoplePainted(transcript, words, names) {
  const who = document.getElementById("details-who");
  if (who) who.replaceChildren(...peopleSaid(transcript, words, names));
}
function peopleSaid(transcript, words, names) {
  if (transcript.state !== "present") return [element("p", "says", words.details_unheard)];
  const people = new Map();
  for (const segment of transcript.segments) {
    const name = whoSaid(segment, words, names);
    if (people.has(name)) continue;
    const side = segment.track === "remote" && segment.voice === null;
    const mark = personMark(name, voiceTold(segment) && !names?.voices?.[`remote/${segment.voice}`] ? segment.voice : null);
    if (side && !names?.others) mark.querySelector(".initial").replaceChildren(icon("users"));
    people.set(name, { mark, side });
  }
  const all = [...people.values()].sort((one, other) => one.side - other.side);
  const list = element("ul", "people");
  // A list said as one where WebKit drops it for `list-style: none` under VoiceOver (#1770 F2).
  list.setAttribute("role", "list");
  const row = (...inside) => { const item = element("li"); item.append(...inside); return item; };
  const shown = all.length > PEOPLE_MOST + 1 ? all.slice(0, PEOPLE_MOST) : all;
  list.append(...shown.map((one) => row(one.mark)));
  const more = all.length - shown.length;
  if (more) list.append(element("li", "says", fill(words.details_more[more === 1 ? 0 : 1], more)));
  const told = transcript.complete && transcript.segments.some((one) => one.track === "remote") && !all.some((one) => one.side);
  return [...(told ? [element("span", "says", fill(words.details_spoke[all.length === 1 ? 0 : 1], all.length))] : []), ...(all.length ? [list] : [])];
}

// « Détails de la réunion » (D121 4b, D264's board): its day as a calendar's leaf, when, who spoke; under them its context,
// its spoken language and its folder. Always shown: nothing in it waits for a press to be known.
function detailsCard(session, transcript, words, names, settings) {
  const card = element("section", "meeting-details");
  card.id = "meeting-details";
  const title = element("h2", "unseen", words.meeting_details);
  title.id = "meeting-details-title";
  card.setAttribute("aria-labelledby", title.id);
  const when = element("div", "details-when");
  const start = dayOf(session);
  const text = element("div", "details-text");
  if (start === null) text.append(element("b", "", nameOf(session)));
  else {
    const hour = (seconds) => new Intl.DateTimeFormat(words.locale, hours(words)).format(new Date((session.instant + seconds) * 1000));
    const lasted = session.state === "recording" ? fill(words.details_live, hour(0))
      : session.seconds > 0 ? `${fill(words.details_from, hour(0), hour(session.seconds))} · ${length(session.seconds)}` : hour(0);
    text.append(element("b", "", sentenceOf(longDay(words).format(start))), element("span", "says", lasted));
    when.append(dayLeaf(start, words));
  }
  when.append(text);
  const who = element("div", "details-who");
  who.id = "details-who";
  who.append(...peopleSaid(transcript, words, names));
  card.append(title, when, who, settings);
  return card;
}
