"use strict";
// What Kitokey makes in the background (D25): read with the header, painted where it is shown.
let makings = null;
const chipsMaking = new Set();
// The meeting last stopped, as the header says it, and the bar's way to say it with its stage (D92).
let lastStopped = null;
let paintLast = null;

function minutesState(name) {
  if (makings === null) return null;
  if (makings.minutes?.name === name) return { kind: "making", ...makings.minutes };
  const waiting = makings.minutes_waiting.indexOf(name);
  if (waiting >= 0) return { kind: "waiting", before: waiting + 1 };
  if (makings.awaiting[name] !== undefined) return { kind: "awaiting", host: makings.awaiting[name] };
  // Waiting for a model of Kitokey's own engine, its own (D60, D219, D224): offered when it can be fetched (#1461).
  const offer = makings.llm_waiting[name];
  if (offer !== undefined) return { kind: "engine", busy: makings.model_fetching !== null, offer, llm: llmShown(offer) };
  if (makings.failed[name] !== undefined) return { kind: "failed", why: makings.failed[name], said: makings.failed_said[name] };
  // Cancelled by the user (D92): said, until it is made again.
  if (makings.stopped[name] === "minutes") return { kind: "stopped" };
  return null;
}

function transcriptState(name) {
  if (makings === null) return null;
  if (makings.transcript?.name === name) return { kind: "making", ...makings.transcript };
  const waiting = makings.transcripts_waiting.indexOf(name);
  // Nothing being made and the model not there: the line waits for it, not for a turn.
  if (waiting >= 0 && makings.transcript === null && makings.model_needed) {
    return { kind: "model", coming: makings.model_coming, busy: makings.model_fetching !== null && !makings.model_coming };
  }
  if (waiting >= 0) return { kind: "waiting", before: waiting + 1 };
  if (makings.transcripts_failed[name] !== undefined) return { kind: "failed", why: makings.transcripts_failed[name], said: makings.transcripts_failed_said[name] };
  if (makings.stopped[name] === "transcript") return { kind: "stopped" };
  return null;
}

// The card whose « Annuler » was pressed, and its meeting: once it says stopped and offers to make it
// again, the focus goes there — kept until then, the offer drawn only when the page is drawn anew.
let cancelledFrom = null;

// A refused « Annuler », said for the line `of` (D92): an alert, which a screen reader says as it
// is inserted — a status says its changes, not its arrival (WAI-ARIA, the APG's alert pattern).
function refusalNote(of, text) {
  const note = element("p", "note warn", text);
  note.dataset.refused = of;
  note.setAttribute("role", "alert");
  return note;
}

// « Annuler » (D92): what is made of the meeting ends within two seconds, or leaves the line.
function cancelButton(said, id, look = "button secondary", glyph = null) {
  const cancel = element("button", look, glyph ? "" : words.making_cancel);
  // An icon button (D165): its glyph alone, its name kept for assistive technologies and said by its tooltip.
  if (glyph) {
    cancel.append(icon(glyph));
    cancel.setAttribute("aria-label", words.making_cancel);
  }
  cancel.type = "button";
  if (id) cancel.id = id;
  // Its card read by its id when clicked: the page drawn again since has replaced it, not « Annuler » (#1502).
  const card = () => document.getElementById(said.id) ?? said;
  cancel.addEventListener("click", async () => {
    waiting(cancel, true);
    cancelledFrom = { id: said.id, name: said.dataset.name };
    // A refusal said before was the last gesture's: this one says its own.
    document.querySelector(`.note[data-refused="${said.id}"]`)?.remove();
    const ended = await window.__TAURI__.core.invoke("making_cancelled", { name: said.dataset.name }).then(() => true, (why) => {
      // Said beside the line, which is drawn again as the makings are read: kept until the next gesture.
      card().after(refusalNote(said.id, fill(words.making_cancel_failed, why)));
      cancelledFrom = null;
      waiting(cancel, false);
      return false;
    });
    // Asked: it ends within two seconds; read again until its line says it, not at the page's
    // next reading, a second and a half later (D92).
    for (let tries = 0; tries < (ended ? 15 : 1); tries++) {
      if (tries > 0) await new Promise((wait) => setTimeout(wait, 200));
      await readMakings();
      if (!card().classList.contains("making") && !card().classList.contains("waiting")) break;
    }
  });
  return cancel;
}

// One card's state, said where its content is: what makes it and for how long, its place in
// line, or the word it waits for (D25).
function paintState(said, shown, of) {
  said.hidden = shown === null;
  said.className = `making-state ${shown?.kind ?? ""}`;
  // Being made, waiting, or failed with Try again: not offered a second time. Stopped, it is.
  const offered = document.getElementById(of.offer);
  if (offered) offered.hidden = shown !== null && shown.kind !== "stopped";
  // Nor what fits in its place (D279): what is said of this computer stays while it writes.
  const fits = said.parentElement?.querySelector("#page-minutes-fit button");
  if (fits) fits.hidden = fits.textContent === "" || (shown !== null && shown.kind !== "stopped");
  // The engine offered: no model to choose on the page until it is here (#1461).
  const withLine = said.parentElement?.querySelector(".make-with");
  if (withLine) withLine.hidden = !!shown?.llm;
  // Drawn again only when it says something else — a link or a button under the pointer or the
  // keyboard's focus stays the same one —; while it is made, only its time moves.
  const { seconds, ...same } = shown ?? {};
  const key = shown === null ? "" : JSON.stringify(same);
  const minutes = `${Math.floor((seconds ?? 0) / 60)}:${String((seconds ?? 0) % 60).padStart(2, "0")}`;
  const by = shown?.kind !== "making" ? "" : shown.host === undefined ? spoken(shown.model) : `${modelSaid(shown.model)} · ${shown.host}`;
  if (said.dataset.key === key && said.childElementCount > 0) {
    const time = said.querySelector(".by");
    if (time) time.textContent = `${by} · ${minutes}`;
    // A fetch measured in its button (D165): its value moved in place.
    return measuredAgain(said, makings?.model_fetching);
  }
  said.dataset.key = key;
  return keepingFocus(said, () => drawState(said, shown, of, offered));
}
function drawState(said, shown, of, offered) {
  if (shown === null) return said.replaceChildren();
  // Being made, or failed: said by the page's one row of steps, not by its card (D92, D263, `paintBar`).
  if (shown.kind === "making" || shown.kind === "failed") {
    said.hidden = true;
    said.replaceChildren();
  } else if (shown.kind === "waiting") {
    said.replaceChildren(element("span", "what", fill(words.minutes_waiting, shown.before)), cancelButton(said));
  } else if (shown.kind === "stopped") {
    const stopped = element("span", "what", of.stopped);
    stopped.id = "making-stopped";
    said.replaceChildren(stopped);
    if (cancelledFrom?.id === said.id && cancelledFrom.name === said.dataset.name && offered && !offered.hidden) {
      tabHolding(offered);
      offered.focus();
      cancelledFrom = null;
    }
  } else if (shown.kind === "model") {
    // Coming: its offer measured in its own box (D165) — what it waits for said as before, so nothing before the
    // box moves; the progress says it comes. Fetched from elsewhere, no box: said coming in words.
    if (shown.coming && makings.model_fetching) said.replaceChildren(element("span", "what", words.transcript_model_needed), modelFetch(false, words.transcript_fetch_then, makings.model_fetching));
    else if (shown.coming) said.replaceChildren(element("span", "what", words.transcript_model_coming));
    else said.replaceChildren(element("span", "what", words.transcript_model_needed), modelFetch(shown.busy, words.transcript_fetch_then));
  } else if (shown.kind === "engine") {
    // Kitokey's own engine's model not here: offered, as Settings offer it — once it is there, the minutes are
    // made (D143, D219); not offered (not shipped, or not listed), the wait is said.
    if (shown.llm) {
      const lead = shown.llm.state === "failed" ? [] : [element("span", "what", words.llm_needed)];
      // Its button drawn anew by a later reading — a failure said after the click's own — keeps the focus it held (#1461).
      const held = said.contains(document.activeElement);
      said.replaceChildren(...lead, ...llmDrawn(shown.llm, "llm-fetch", shown.offer));
      // Become its progress, the focus on it (D101, D165): never left to the page's start.
      if (held) said.querySelector("button, .measured")?.focus();
    } else said.replaceChildren(element("span", "what", words.confidential_engine_missing));
  } else if (shown.kind === "awaiting") {
    const agree = element("a", "button secondary", words.agree_open);
    agree.id = "minutes-agree";
    agree.href = `#/agree/${said.dataset.name}`;
    said.replaceChildren(element("span", "what", fill(words.minutes_awaiting, shown.host)), agree);
  }
}

// A model's fetch measured where it was asked (D165): the button's own box becomes its progress, as the App Store's
// and GNOME Software's do (Apple HIG: « When possible, use a determinate progress indicator »). Its label, unseen,
// holds the box; the share done fills its foot and is said in it; the bytes beside, in its caption, then the time
// left once its speed is measured over 2 s (D143). Focusable by script alone: the focus that pressed it stays (D101).
let fetchSpeed = null;
// A model's fetch — its button or its progress — drawn, or gone, under the focus: the focus on what takes its place —
// the same id, else the nearest control left —, never the page's start (WCAG 2.2 SC 2.4.3, D101; ines on #1572).
// Only a fetch's: any other state of a card keeps its own way.
function keepingFocus(root, draw) {
  const at = document.activeElement;
  const fetch_ = at && root?.contains(at) && (at.matches(".measured") || at.id === "model-fetch" || at.id.startsWith("fetch-"));
  const place = fetch_ ? placeOf() : null;
  const drawn = draw();
  if (place) placeBack(place);
  return drawn;
}
// How far a fetch came, in whole percent.
const shareOf = (coming) => Math.min(100, Math.floor((100 * coming.held) / Math.max(coming.bytes, 1)));
function measure(bar, says, coming) {
  const share = shareOf(coming);
  bar.setAttribute("aria-valuenow", String(share));
  bar.querySelector(".done").style.width = `${share}%`;
  bar.querySelector(".share").textContent = fill(words.fetch_share, share);
  const now = Date.now();
  if (fetchSpeed?.file !== coming.file || coming.held < fetchSpeed.held) fetchSpeed = { file: coming.file, at: now, held: coming.held };
  const seconds = (now - fetchSpeed.at) / 1000;
  const rate = seconds >= 2 ? (coming.held - fetchSpeed.held) / seconds : 0;
  says.textContent = rate > 0 && coming.held < coming.bytes
    ? fill(words.first_got_left, size(coming.held, words), size(coming.bytes, words), length((coming.bytes - coming.held) / rate))
    : fill(words.first_got, size(coming.held, words), size(coming.bytes, words));
  // Heard as its share alone: the bytes are its description, the caption, said once (ines on #1572).
  bar.setAttribute("aria-valuetext", fill(words.fetch_share, share));
}
function progressbar(look, task) {
  const bar = element("div", look);
  bar.setAttribute("role", "progressbar");
  bar.setAttribute("aria-label", task);
  bar.setAttribute("aria-valuemin", "0");
  bar.setAttribute("aria-valuemax", "100");
  return bar;
}
function measured(button, says, task, coming) {
  const bar = progressbar(`${button.className} measured`, task);
  bar.id = button.id;
  bar.tabIndex = -1;
  if (says.id) bar.setAttribute("aria-describedby", says.id);
  const label = element("span", "held");
  label.append(...button.childNodes);
  bar.append(label, element("span", "share"), element("i", "done"));
  measure(bar, says, coming);
  return bar;
}
// Drawn again while its fetch comes: the same progress, its value moved — never a new one under the focus.
function measuredAgain(root, coming) {
  const bar = root?.querySelector(".measured");
  const says = bar && document.getElementById(bar.getAttribute("aria-describedby") ?? "");
  if (bar && says && coming) measure(bar, says, coming);
}

function fetchOnPress(button, fetch) {
  button.addEventListener("click", async () => {
    // Where the user is, read before the button goes: what says it coming takes its place (D101, #944).
    const place = placeOf();
    waiting(button, true);
    await fetch().catch(() => {});
    await readMakings();
    placeBack(place);
  });
}

// D222, D218's screen 8: a model's download, one control wherever a model is fetched — its pictogram and verb, its size
// beside; pressed, the same box its progress, the bytes beside, « Annuler » after it. The size alone: no host, address
// nor file name (the hosts are `docs/privacy.md`'s). Its last slot kept while idle: the box never moves (D174).
// `stop`: what « Annuler » asks, the one fetch on unless the control stands for more.
function downloadControl({ id, verb, bytes, coming = null, busy = false, task, fetch, stop = () => window.__TAURI__.core.invoke("model_cancel", { all: false }) }) {
  const button = element("button", "button secondary", verb);
  button.type = "button";
  button.id = id;
  button.prepend(icon("download"));
  button.disabled = busy;
  fetchOnPress(button, fetch);
  const says = element("span", "says fetch-size", size(bytes, words));
  says.id = `${id}-from`;
  button.setAttribute("aria-describedby", says.id);
  const control = element("span", "fetch");
  if (!coming) {
    // The slot kept for « Cancel », empty and inert: nothing to read nor to reach.
    const slot = element("span", "fetch-slot");
    slot.setAttribute("aria-hidden", "true");
    control.append(says, button, slot);
    return control;
  }
  const cancel = iconButton("x", words.making_cancel, `${id}-cancel`);
  cancel.addEventListener("click", async () => {
    waiting(cancel, true);
    await stop().catch(() => {});
    await readMakings();
    document.getElementById(id)?.focus();
  });
  control.append(says, measured(button, says, task, coming), cancel);
  return control;
}

// What follows a model's deletion: summaries need Kitokey's own; the one in use, « Recommended » takes its place — once
// downloaded when it is not here —, or, itself deleted, transcripts wait for it. Another, nothing.
function afterDeletion(item) {
  if (item.dataset.by === "engine") return words.model_delete_writes;
  if (item.dataset.by === "voices") return words.model_delete_tells;
  if (item.dataset.used !== "true") return "";
  if (item.dataset.recommended === "true") return words.model_delete_waits;
  const instead = document.querySelector('#offered [data-recommended="true"]');
  return instead?.dataset.here === "true" ? words.model_delete_in_use : words.model_delete_later;
}

// D222: a model on disk — its size, « In use » when it is, and its deletion, asked first (PDR-0008): « Cancel » focused,
// « Delete » destructive; it says what comes next.
function deleteControl(item, sizeSaid) {
  const control = element("span", "fetch");
  // Its size, and why a deletion was refused when it was: said where the person looks (WCAG 2.2, 4.1.3).
  const caption = element("span", "says fetch-size", sizeSaid);
  caption.setAttribute("role", "status");
  control.append(caption);
  if (item.dataset.used === "true") control.append(stateChip(chip(words.model_in_use, "success"), icon("check")));
  control.append(deleteButton(item, sizeSaid, caption, async () => {
    // The focus on the row while it is drawn again, then on its download; that one waiting for another to end, it
    // stays on the row, never on another model's deletion (WCAG 2.4.3).
    item.tabIndex = -1;
    item.focus({ preventScroll: true });
    await readMakings();
    await refresh();
    const row = document.getElementById(item.id);
    if (row && document.activeElement === row) row.querySelector(FOCUSABLE)?.focus({ preventScroll: true });
  }));
  return control;
}

// Its deletion alone (D222): asked, done, then `gone`; a refusal said in `caption`.
function deleteButton(item, sizeSaid, caption, gone) {
  const name = item.dataset.name;
  const remove = iconButton("trash-2", fill(words.model_delete_named, name), `delete-${item.dataset.offered}`);
  remove.classList.add("delete");
  remove.addEventListener("click", async () => {
    const frees = item.dataset.left ? words.model_left_frees : words.model_delete_frees;
    const says = `${fill(frees, sizeSaid)} ${afterDeletion(item)}`.trim();
    const yes = await ask({ title: fill(words.model_delete_ask, name), says, cancel: words.trash_cancel, confirm: words.model_delete_confirm, destructive: true });
    if (!yes) return;
    let refused = false;
    await window.__TAURI__.core.invoke("model_delete", { file: item.dataset.offered }).catch((why) => {
      refused = true;
      caption.textContent = fill(words.model_delete_refused, why);
    });
    if (refused) return remove.focus();
    await gone();
  });
  return remove;
}

// The tray's own fetch of the default model, offered where the window says it is missing (D36). On a meeting's page it
// names what follows, the transcript (#933); in Settings, the download alone.
function modelFetch(busy = false, said = words.model_offer, coming = null) {
  return downloadControl({ id: "model-fetch", verb: said, bytes: makings.model_offer_bytes, coming, busy, task: words.fetching_hearing,
    fetch: () => window.__TAURI__.core.invoke("model_fetch") });
}

// `kitokey-llm`'s summary engine (D143), offered while its model is not here: measured in its button while it
// comes (D165), or why it failed. `offer`: the one a meeting waits for, or a row's own (D224).
function llmShown(offer) {
  const coming = offer && makings.model_fetching?.file === offer.file ? makings.model_fetching : null;
  if (!offer) return null;
  if (coming) return { state: "far" };
  const busy = makings.model_fetching !== null;
  const failed = makings.llm_failed?.file === offer.file ? makings.llm_failed.said : null;
  return failed ? { state: "failed", said: failed, busy } : { state: "offer", busy };
}

// What `llmShown` says, drawn: how far, or the control that fetches it — after why it failed, Try again.
function llmDrawn(shown, id, offer) {
  const fetch = () => window.__TAURI__.core.invoke("llm_fetch", { file: offer.file });
  if (shown.state === "failed") {
    const again = element("button", "button secondary", words.try_again);
    again.type = "button";
    again.id = id;
    again.disabled = shown.busy;
    fetchOnPress(again, fetch);
    return [element("span", "what", shown.said), again];
  }
  const coming = shown.state === "far" ? makings.model_fetching : null;
  return [downloadControl({ id, verb: words.llm_offer, bytes: offer.bytes, coming, busy: shown.busy, task: words.fetching_writing, fetch })];
}

// A row for each model that left the signed list and is still on this computer (D241): its size and its deletion, D222's.
// `by`: what the one in use does; `named`: how a file is said.
function leftRows(left, by, named) {
  return left.map((model) => {
    const row = element("li", "row");
    row.id = `row-${model.file}`;
    Object.assign(row.dataset, { offered: model.file, left: "true", here: "true", used: String(model.used), name: named(model.file), size: size(model.bytes, words) });
    if (model.used) row.dataset.by = by;
    const said = element("div", "said");
    said.append(element("span", "name", row.dataset.name), element("span", "says", words.model_left));
    row.append(said, element("span", "state"));
    return row;
  });
}

// The voices' models that left it, in their block of Settings (D241), each said by the one name the step has.
function voicesLeft(gone, name) {
  const list = element("ul", "offered");
  list.id = "voices-left";
  list.setAttribute("aria-labelledby", "voices-title");
  list.hidden = !gone.length;
  list.append(...leftRows(gone, "voices", () => name));
  paintOffered(list.children);
  return list;
}

// Each model of Settings' lists, the transcription's, the voices' and the minutes': here, coming and how far, or offered — one
// fetch at a time (D37).
function paintOffered(rows = document.querySelectorAll("#offered > .row, #minutes-offered > .row, #voices-left > .row")) {
  if (makings === null) return;
  const coming = makings.model_fetching;
  for (const item of rows) {
    const far = coming?.file === item.dataset.offered ? shareOf(coming) : null;
    // Kitokey's own engine's model: here, or offered while it is not (D143) — never another engine's install (D219).
    const engine = item.dataset.by === "engine" && !item.dataset.left;
    const here = engine ? makings.llm_files.includes(item.dataset.offered) : item.dataset.here === "true";
    // Offered when drawn, and here now, its download seen to end by no reading: drawn again as here, once, its control
    // kept until then for the focus to be placed back.
    const came = engine ? here && item.dataset.bytes : !here && makings.hearing_files.includes(item.dataset.offered);
    if (came && item.isConnected) {
      if (engine) delete item.dataset.bytes;
      else item.dataset.here = "true";
      return void refresh();
    }
    const llm = engine && !here && item.dataset.bytes ? llmShown(offerOf(item)) : null;
    const kind = here && !engine ? "here" : llm ? `llm ${JSON.stringify(llm)}` : engine ? "unoffered" : far !== null ? "far" : coming ? "busy" : "offered";
    if (item.dataset.kind === kind) {
      measuredAgain(item.querySelector(".state"), coming);
      continue;
    }
    item.dataset.kind = kind;
    const state = item.querySelector(".state");
    keepingFocus(state, () => drawOffered(item, state, kind, llm, far, coming));
  }
}
// What a row of the engine's offers: its file and its bytes, as `llm_offer` says them.
const offerOf = (item) => ({ file: item.dataset.offered, bytes: Number(item.dataset.bytes) });
function drawOffered(item, state, kind, llm, far, coming) {
  if (kind === "here") state.replaceChildren(deleteControl(item, item.dataset.size));
  else if (llm) {
    const held = state.contains(document.activeElement);
    state.replaceChildren(...llmDrawn(llm, "offered-llm", offerOf(item)));
    if (held) state.querySelector("button, .measured")?.focus();
  }
  else if (kind === "unoffered") state.replaceChildren();
  else {
    // Its id, its progress's too: the focus that pressed it found again on each drawing (D101, ines on #1572).
    state.replaceChildren(downloadControl({ id: `fetch-${item.dataset.offered}`, verb: words.offered_fetch, bytes: Number(item.dataset.bytes),
      coming: far !== null ? coming : null, busy: kind === "busy", task: words.fetching_hearing,
      fetch: () => window.__TAURI__.core.invoke("model_offered_fetch", { file: item.dataset.offered }) }));
  }
}

// Settings' model, not on this computer: coming, offered, or one the user named — theirs (D36).
function paintModel(state = document.getElementById("model-state")) {
  if (!state?.dataset.missing || makings === null) return;
  const busy = makings.model_fetching !== null && !makings.model_coming;
  const kind = makings.model_coming ? "coming" : makings.model_needed ? (busy ? "needed busy" : "needed") : "named";
  if (state.dataset.kind === kind) return measuredAgain(state, makings.model_fetching);
  // Offered or coming, and now neither: the default model came — the page drawn as it now is,
  // once: the drawing paints the makings again, this card still in it.
  const came = kind === "named" && state.dataset.kind;
  state.dataset.kind = kind;
  if (came) return refresh();
  state.querySelector(".says").textContent = { coming: words.model_coming, named: words.model_named_missing }[kind] ?? words.model_missing;
  keepingFocus(state, () => {
    state.querySelector(".fetch")?.remove();
    // Another model coming: offered, not yet clickable — one fetch at a time (D37).
    if (kind.startsWith("needed")) state.append(modelFetch(busy));
    // Coming: its button measured in its own box (D165).
    else if (kind === "coming" && makings.model_fetching) state.append(modelFetch(false, words.model_offer, makings.model_fetching));
  });
}

// D222, D218's screen 9: the sidebar's line while the engines arrive — how far, « Cancel » —, its tooltip saying recording
// already works; any file asked for and stopped short, « Resume » (#1828). One total for every file coming,
// grown when another joins them, less one that stopped short: it did not come. The focus on its button stays on what
// replaces it; the line gone, on the control after.
const arriving = { total: 0, left: 0, short: 0 };
function paintArriving(line = document.getElementById("engines-arriving")) {
  if (!line || makings === null) return;
  const left = makings.coming_bytes;
  const kind = left > 0 ? "coming" : makings.short_bytes > 0 ? "stopped" : "";
  const short = Math.max(0, makings.short_bytes - arriving.short);
  arriving.total = left > 0 ? arriving.total - short + Math.max(0, left - arriving.left + short) : 0;
  Object.assign(arriving, { left, short: makings.short_bytes });
  const held = line.contains(document.activeElement);
  line.hidden = kind === "";
  if (line.dataset.kind !== kind) {
    line.dataset.kind = kind;
    line.title = kind === "coming" ? words.engines_record_now : "";
    const answer = kind === "coming" ? iconButton("x", words.making_cancel, "engines-cancel") : element("button", "button secondary", words.engines_resume);
    answer.type = "button";
    if (kind === "stopped") answer.id = "engines-resume";
    answer.addEventListener("click", async () => {
      waiting(answer, true);
      if (kind === "coming") await window.__TAURI__.core.invoke("model_cancel", { all: true }).catch(() => {});
      else await window.__TAURI__.core.invoke("models_resume").catch(() => {});
      await readMakings();
    });
    const bar = progressbar("track", words.engines_arriving);
    bar.append(element("i", "done"));
    const lead = icon(kind === "coming" ? "download" : "triangle-alert");
    // That recording already works: the line's tooltip, and its description and its « Cancel »'s, so a keyboard and a
    // screen reader reach it too — no hover there (WCAG 2.2, 1.4.13); D218's screen 9 draws no such words.
    line.removeAttribute("aria-describedby");
    if (kind === "coming") {
      const now = element("span", "", words.engines_record_now);
      now.id = "engines-record-now";
      now.hidden = true;
      line.setAttribute("aria-describedby", now.id);
      answer.setAttribute("aria-describedby", now.id);
      line.replaceChildren(lead, element("span", "what", words.engines_arriving), element("strong", "share"), answer, bar, now);
    } else if (kind === "stopped") line.replaceChildren(lead, element("span", "what", words.engines_stopped), answer);
    else line.replaceChildren();
    if (held) (kind ? answer : document.getElementById("settings-link")).focus();
  }
  // « Cancel » pressed: those that waited are no longer counted, the share stays where it was until the line changes.
  if (kind !== "coming" || line.querySelector('[aria-disabled="true"]')) return;
  const { share } = cameOf(arriving.total, left, makings.model_fetching);
  line.querySelector(".share").textContent = fill(words.fetch_share, share);
  line.querySelector(".track").setAttribute("aria-valuenow", String(share));
  line.querySelector(".track .done").style.width = `${share}%`;
}

// The model being fetched when the page was last painted: once it ends, Settings are drawn again.
let lastFetching = null;

// What is being made for a meeting, on its row and its page's header. A list drawn anew says it at once, as last read:
// never rows without their states until the shell has answered (#1996).
function paintChips(within) {
  for (const chip_ of within.querySelectorAll(".chip.making")) {
    // The minutes' state first; else the transcript's, which comes before them. Stopped: no chip.
    const chipped = (state) => (state?.kind === "stopped" ? null : state);
    const minutes = chipped(minutesState(chip_.dataset.name));
    const transcript = chipped(transcriptState(chip_.dataset.name));
    const state = minutes ?? transcript;
    // Said once: on its page, by the bar while it shows, never by the header's chip as well (D153).
    chip_.hidden = state === null || (chip_.closest("#meeting") !== null && rowOf(chip_.dataset.name)?.shows);
    if (state === null) continue;
    if (minutes && chip_.dataset.first === "true") chipsMaking.add(chip_.dataset.name);
    // On a row, minutes being written: a ring, not words (D159 3), as Linear's status icons; its name in its label
    // and the design system's tooltip. No share in the listing: the ring turns, it does not fill. Drawn once, so
    // that the header's reads do not start its turn over.
    const ringed = minutes?.kind === "making" && chip_.closest("#meeting") === null;
    chip_.classList.toggle("tipped", ringed);
    if (ringed) {
      // Among the row's marks, on its first line: the row keeps its height (± 0 px).
      const marks_ = chip_.closest(".session")?.querySelector(".marks");
      if (marks_ && chip_.parentElement !== marks_) marks_.append(chip_);
      if (!chip_.querySelector(":scope > .ring")) {
        chip_.replaceChildren(makingRing(), element("span", "tooltip", words.ring_making));
        chip_.setAttribute("role", "img");
        chip_.setAttribute("aria-label", words.ring_making);
        chip_.removeAttribute("title");
        // Escape's hush lifted as tipped() lifts it: the pointer gone, or the row's focus (SC 1.4.13; ines F1, #1584).
        const wake = () => chip_.classList.remove("hushed");
        chip_.addEventListener("mouseleave", wake);
        chip_.closest(".session")?.addEventListener("blur", wake);
      }
      continue;
    }
    // Back among the row's states once the ring is gone.
    if (chip_.parentElement?.classList.contains("marks")) chip_.closest(".session").querySelector(".holds")?.append(chip_);
    // Minutes kept, a redo of them failed (#772): said as the redo's failure, never as none made.
    const kept = chip_.dataset.first === "false";
    const said = minutes
      ? { making: words.chip_making, waiting: words.chip_waiting, engine: words.chip_waiting, awaiting: words.chip_awaiting, failed: kept ? words.chip_redo_failed : words.chip_failed }[state.kind]
      : { making: words.chip_transcribing, waiting: words.chip_waiting, model: words.chip_waiting, failed: words.chip_transcript_failed }[state.kind];
    chip_.classList.toggle("failed", state.kind === "failed");
    // Being made, its role's colour; failed, the warning's and its triangle (D159).
    // Its words written only when they change, its glyph with them (`relabel`).
    if (chip_.textContent !== said) {
      chip_.textContent = said;
      stateChip(chip_, state.kind === "failed" ? icon("triangle-alert") : null);
    }
  }
}

function paintMakings() {
  paintLast?.();
  // Drawn again first, never painted then drawn over: what is under the focus stays one drawing.
  const fetching = makings?.model_fetching?.file ?? null;
  const ended = lastFetching !== null && fetching === null;
  lastFetching = fetching;
  // The next one's speed is its own, the same file asked again included (D143).
  if (ended) fetchSpeed = null;
  if (ended && document.getElementById("offered")) return refresh();
  paintArriving();
  paintModel();
  paintOffered();
  paintVoicesCard();
  paintTitle();
  paintChips(document);
  const minutes = document.getElementById("minutes-state");
  if (minutes) {
    paintState(minutes, minutesState(minutes.dataset.name), { offer: "make-minutes", stopped: words.minutes_stopped });
  }
  // The summary not written to the export folder, or a confidential meeting's never (D109, D60).
  const exported = document.getElementById("export-said");
  if (exported) {
    const late = makings?.not_exported[exported.dataset.name];
    const kept = makings?.export && exported.dataset.confidential === "true";
    const text = late !== undefined ? (late ? words.export_too_long : words.export_failed) : kept ? words.export_confidential : "";
    if (exported.textContent !== text) exported.textContent = text;
    exported.hidden = text === "";
  }
  // No line corrected while the transcript is made or waits to be (D62): its pencils hidden.
  for (const pencil of document.querySelectorAll("#meeting .lines .edit")) {
    if (pencil.closest("li").querySelector(".correcting")) continue;
    const kind = transcriptState(pencil.dataset.name)?.kind;
    // Nor while its minutes are written: they read the transcript before (#528's verification).
    pencil.hidden = (kind !== undefined && kind !== "failed" && kind !== "stopped") || minutesState(pencil.dataset.name)?.kind === "making";
  }
  const transcript = document.getElementById("transcript-state");
  if (transcript) {
    paintState(transcript, transcriptState(transcript.dataset.name), { offer: "make-transcript", stopped: words.transcript_stopped });
  }
  paintVoicesOffer();
  paintContext();
  paintBar();
}

// The row of a meeting's steps (D92, D232, D263; D247's boards 12 to 15): its transcript, its voices, its summary, always
// the three, each saying where it stands. While one runs, its name, what is left and « Annuler »; at rest, a step that
// failed or no longer matches its transcript, why, and the gesture that makes it again beside it — nothing is made
// again without it. All made and matching, nothing is shown.
const ROW = ["transcript", "voices", "minutes"];
const STEP_ICONS = { transcript: "file-text", voices: "audio-lines", minutes: "notebook-pen" };
// Where the steps of the meeting shown stood when its page was drawn, and how many times each had been made then.
let stepsDrawn = null;
function stepsRead(name, transcript, voices, minutes, why) {
  if (rowLeft) rowSeen = null;
  rowLeft = false;
  const times = (counts) => counts?.[name] ?? 0;
  stepsDrawn = { name, transcript: transcript.state === "present" && transcript.complete ? "done" : "todo", voices, minutes: minutes.state !== "present" ? "todo" : why ? "stale" : "done", why,
    made: { transcript: times(makings?.transcripts_made), voices: times(makings?.voices_made), minutes: times(makings?.made) } };
}

function rowOf(name) {
  if (makings === null || stepsDrawn?.name !== name) return null;
  const { made, transcript, voices, minutes } = stepsDrawn;
  const states = { transcript, voices, minutes };
  let { why } = stepsDrawn;
  // Made since the page was drawn, which is drawn again only once nothing is typed in it: what was made before it
  // no longer matches.
  if ((makings.transcripts_made[name] ?? 0) > made.transcript) {
    states.transcript = "done";
    for (const step of ["voices", "minutes"]) if (states[step] === "done") states[step] = "stale";
    why = "version";
  }
  if ((makings.voices_made[name] ?? 0) > made.voices) states.voices = "done";
  if ((makings.made[name] ?? 0) > made.minutes) states.minutes = "done";
  // A step that waits — its turn, an agreement, a model — says for what in its card.
  const now = (state) => (state === null || state.kind === "stopped" ? null : state.kind === "making" ? "running" : state.kind === "failed" ? "failed" : "next");
  const heard = transcriptState(name);
  const writing = minutesState(name);
  states.transcript = now(heard) ?? states.transcript;
  // « next » only for a step that will follow: none is promised with nothing to tell the voices with (#1795, D239).
  if (makings.voices.includes(name)) states.voices = "running";
  else if (makings.voices_next.includes(name)) states.voices = "next";
  else if (makings.voices_untold.includes(name)) states.voices = "failed";
  states.minutes = makings.between.includes(name) ? "running" : now(writing) ?? (heard?.kind === "making" && heard.then ? "next" : states.minutes);
  // Its summary written, or about to be: its transcript is there, drawn with the page or not yet (D92).
  if (states.minutes === "running" && states.transcript === "todo") states.transcript = "done";
  // The voices step runs beside the summary, never waited for (ADR-0023): the summary's line first, which has « Annuler ».
  let on = ["transcript", "minutes", "voices"].find((step) => states[step] === "running") ?? null;
  // On their way with nothing else running, the voices start: said running already, or the row pressed would go for a
  // moment, the focus on it lost (WCAG 2.2 SC 2.4.3).
  if (on === null && states.voices === "next") {
    states.voices = "running";
    on = "voices";
  }
  const says = on ? "" : [
    states.transcript === "failed" && [words.transcript_not_made, heard.said].filter(Boolean).join(" "),
    // The minutes kept (#772): the redo failed, the ones shown are those before it. Its cause and gesture, when named (D29).
    states.minutes === "failed" && [minutes === "todo" ? words.minutes_not_made : words.minutes_redo_failed, writing.said].filter(Boolean).join(" "),
    states.voices === "failed" && words.voices_not_told,
    ...(states.voices === "stale" && states.minutes === "stale" && why === "version" ? [words.both_other_version]
      : [states.voices === "stale" && words.voices_other_version, states.minutes === "stale" && (why === "corrected" ? words.corrected_since : words.minutes_other_version)]),
  ].filter(Boolean).join(" ");
  const ready = ROW.every((step) => ["done", "off", "alone"].includes(states[step]));
  // What is offered to be made again, beside its step: nothing under a transcript being made.
  const again = ROW.filter((step) => !["running", "next"].includes(states.transcript) && ["stale", "failed"].includes(states[step]));
  return { states, on, says, ready, again, shows: on !== null || says !== "", shown: { transcript: heard, minutes: writing }[on] ?? null };
}

// A step in the row: a disc — its pictogram, a check once done —, its name, its state in words, never by a shade alone
// (WCAG 2.2 SC 1.4.1), and what makes it again.
function stageOf(step, now, again = null) {
  const at = ROW.indexOf(step);
  const stage = element("li", "stage");
  stage.dataset.step = step;
  stage.dataset.state = now;
  const said = now === "done" ? words.step_done[at]
    : { todo: words.step_todo, next: words.step_next, running: words.step_running, stale: words.step_stale, failed: words.step_failed, off: words.step_off, alone: words.step_alone }[now];
  const disc = element("span", "disc");
  disc.append(icon({ done: "check", stale: "rotate-ccw", failed: "triangle-alert" }[now] ?? STEP_ICONS[step]));
  if (now === "running") disc.append(makingRing());
  const told = element("span", "told");
  told.append(element("span", "name", [words.transcript, words.step_voices, words.minutes][at]), element("small", "state", said));
  const tile = element("span", "tile");
  tile.append(disc, told, ...(again ? [again] : []));
  stage.append(tile);
  return stage;
}

// « Refaire » beside a step no longer matching, « Réessayer » beside one that failed: its whole name says which.
function stepAgain(name, step, now) {
  const failed = now === "failed";
  const again = element("button", "button secondary small", failed ? words.try_again : words.step_again);
  again.type = "button";
  again.id = `step-again-${step}`;
  again.setAttribute("aria-label", failed ? { transcript: words.transcript_try_again, voices: words.voices_try_again, minutes: words.minutes_try_again }[step]
    : words.step_again_named[step === "voices" ? 0 : 1]);
  again.addEventListener("click", async () => {
    // Its voices ask something first — a service, named there, or a model to fetch: the person answers there, nothing
    // leaves nor comes on this press.
    const asks = step === "voices" && document.querySelector("#voices-asked :is(.voices-does, .voices-offer) button");
    if (asks) return asks.focus();
    waiting(again, true);
    pageRefused("");
    const [command, choice] = step === "transcript" ? ["transcript_again"] : step === "voices" ? ["voices_again"]
      : failed ? ["minutes_again"] : ["minutes_redo", { provider: null, model: null }];
    // Refused only when the meeting is gone, said there (D67); a later failure is in the row.
    await window.__TAURI__.core.invoke(command, { name, ...choice }).catch((why) => {
      pageRefused(fill(words.again_refused, why));
      waiting(again, false);
    });
    await readMakings();
  });
  return again;
}

// The row seen at work or with something to say, by its meeting: only then is it said ready, for four seconds.
let rowSeen = null;
// The address changed since: the page drawn next is opened, not drawn again, and starts afresh. Forgotten there, not as
// it is left: the page still shown may be painted once more.
let rowLeft = false;
let rowFolds = null;
const ROW_READY = 4000;
function foldRow() {
  const bar = document.getElementById("making");
  // Read or used: it waits.
  if (bar?.matches(":hover") || bar?.contains(document.activeElement)) return void (rowFolds = setTimeout(foldRow, 1000));
  rowSeen = rowFolds = null;
  if (!bar) return;
  // Scrolled past, what is read stays under the eyes: nothing animated, the page moved by what left.
  const past = bar.getBoundingClientRect().bottom < 0;
  const after = bar.nextElementSibling;
  const top = after.getBoundingClientRect().top;
  if (past || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    bar.hidden = true;
    if (past) scrollBy(0, after.getBoundingClientRect().top - top);
    return;
  }
  const folding = bar.animate([{ height: `${bar.offsetHeight}px`, opacity: 1, overflow: "hidden" }, { height: 0, opacity: 0, paddingBlock: 0, overflow: "hidden" }], { duration: 200, easing: "ease-out" });
  folding.onfinish = folding.oncancel = () => paintBar();
}

function paintBar() {
  const bar = document.getElementById("making");
  if (!bar || document.getElementById("meeting").hidden) return;
  const name = bar.dataset.name;
  const row = rowOf(name);
  if (row?.shows) rowSeen = name;
  const ready = !row?.shows && row?.ready && rowSeen === name;
  if (!ready) {
    clearTimeout(rowFolds);
    rowFolds = null;
  } else rowFolds ??= setTimeout(foldRow, ROW_READY);
  // Folding: its own animation hides it at its end.
  if (!row?.shows && !ready && bar.getAnimations().length) return;
  bar.hidden = !row?.shows && !ready;
  // Being made, said busy; at rest, not (D165).
  bar.setAttribute("aria-busy", String(!!row?.on));
  const holder = bar.querySelector(".cancel");
  // Nothing made: « Annuler » goes with its step, so the next making of the same meeting has a button of its own (#1502).
  if (bar.hidden) {
    rowSeen = null;
    holder.replaceChildren();
    return;
  }
  // The control pressed goes with its step's state: the focus on what takes its place, never the page's start (D101).
  const place = bar.contains(document.activeElement) ? placeOf() : null;
  const any = (state) => ROW.some((step) => row.states[step] === state);
  bar.dataset.tone = ready ? "ready" : row.on ? "running" : any("failed") ? "failed" : "stale";
  // The step running, its pictogram and its name, or the row's sentence, said by a polite live region: its text changes
  // only when what it says does.
  const step = document.getElementById("making-step");
  const said = ready ? words.steps_ready : row.on
    ? { transcript: words.transcript_making, voices: words.voices_making, minutes: row.shown?.loading ? words.minutes_loading : words.minutes_making }[row.on] : row.says;
  if (step.textContent !== said) step.textContent = said;
  const glyph = bar.querySelector(".task > .glyph");
  const leads = row.on ? STEP_ICONS[row.on] : { ready: "check", failed: "triangle-alert", stale: "rotate-ccw" }[bar.dataset.tone];
  if (glyph && glyph.getAttribute("data-icon") !== leads) glyph.replaceWith(icon(leads));
  // What is left, from the speeds measured here, once the step has run 10 s (D232; NN/g, progress indicators): none
  // known, nothing said — never a number made up (D92).
  const minutesLeft = makings.left?.[name];
  const left = bar.querySelector(".left");
  const known = row.on !== null && minutesLeft !== undefined && (row.shown?.seconds ?? 0) >= 10 && !row.shown?.loading;
  left.textContent = known ? fill(words.making_left, minutesLeft) : "";
  left.hidden = !known;
  // Each step drawn again only when one changes.
  const list = bar.querySelector(".steps");
  const key = JSON.stringify(row.states);
  if (list.dataset.key !== key) {
    list.dataset.key = key;
    list.replaceChildren(...ROW.map((one) => {
      const now = row.states[one];
      return stageOf(one, now, row.again.includes(one) ? stepAgain(name, one, now) : null);
    }));
  }
  // What the programs said, only in developer mode: the shell sends nothing else (D29).
  const details = [["transcript", makings.transcripts_failed[name]], ["minutes", makings.failed[name]]]
    .filter(([one, why]) => why && row.states[one] === "failed").map(([, why]) => fill(words.program_said, why)).join("\n");
  const detail = bar.querySelector(".detail");
  if (detail.textContent !== details) detail.textContent = details;
  detail.hidden = details === "";
  // « Annuler » for the step running, its card's: cancelled, said there, as before (D92, criterion 4). The voices step
  // has none: its `shown` is null.
  const card = document.getElementById(row.on === "transcript" ? "transcript-state" : "minutes-state");
  if (!row.shown || !card) holder.replaceChildren();
  else if (holder.dataset.for !== row.on || !holder.firstChild) {
    holder.dataset.for = row.on;
    holder.replaceChildren(tipped(cancelButton(card, "making-cancel", "button ghost icon", "x"), words.making_cancel));
  }
  if (place) placeBack(place);
}
