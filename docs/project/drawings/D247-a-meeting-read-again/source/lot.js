"use strict";
// D263's drawing (the whole row of a meeting's steps) and D264's (« Agenda », « Détails de la réunion »), in the window's own elements. A board, not the product's code.
const LW = {
  fr: spaced({
    state: { todo: "à faire", next: "ensuite", running: "en cours", off: "coupées dans les Réglages", none: "personne à distinguer", failed: "échec" },
    done: ["faite", "faites", "fait"], stale: "à refaire", again: "Refaire", retry: "Réessayer",
    againName: ["Refaire la transcription", "Refaire les voix", "Refaire le compte rendu"], retryName: ["Réessayer la transcription", "Réessayer les voix", "Réessayer le compte rendu"],
    why: { never: "Rien n’est encore fait. La transcription vient en premier.", version: "Le compte rendu a été fait sur une autre version de la transcription.", corrected: "La transcription a été corrigée après le compte rendu.",
      voices: "Les voix ont été distinguées sur une autre version de la transcription.", both: "Les voix et le compte rendu ont été faits sur une autre version de la transcription.",
      minutes_failed: "Le compte rendu n’a pas pu être rédigé. La transcription n’a pas changé.", voices_failed: "Les voix n’ont pas pu être distinguées. La transcription n’a pas changé." },
    ready: "Tout est à jour.", row: "Étapes de la réunion",
    dates: "{} dates", all: "Tout choisir", nothing: "Ne rien choisir", later: ["et 1 plus tard", "et {} plus tard"], google: ["Ouvrir dans Google Agenda", "Ouvrir 1 date dans Google Agenda", "Ouvrir {} dates dans Google Agenda"], ics: "Fichier d’agenda (.ics)",
    heard: "Ce qui a été dit", opened: "Ouverte dans Google Agenda", saved: "Enregistrée dans {}", from: "De {} à {}", live: "Depuis {}, enregistrement en cours",
    spoke: ["1 personne a parlé", "{} personnes ont parlé"], others: "Les autres", othersCount: ["et 1 autre", "et {} autres"], unheard: "Les personnes qui ont parlé s’afficheront ici après la transcription.", voice: "Voix {}",
  }),
  en: {
    state: { todo: "to do", next: "next", running: "in progress", off: "off in Settings", none: "nobody to tell apart", failed: "failed" },
    done: ["done", "done", "done"], stale: "out of date", again: "Redo", retry: "Try again",
    againName: ["Redo the transcript", "Redo the voices", "Redo the summary"], retryName: ["Try again: the transcript", "Try again: the voices", "Try again: the summary"],
    why: { never: "Nothing is made yet. The transcript comes first.", version: "The summary was made from another version of the transcript.", corrected: "The transcript was edited after the summary was written.",
      voices: "The voices were told apart on another version of the transcript.", both: "The voices and the summary were made from another version of the transcript.",
      minutes_failed: "The summary couldn’t be written. The transcript is unchanged.", voices_failed: "The voices couldn’t be told apart. The transcript is unchanged." },
    ready: "Everything is up to date.", row: "The meeting’s steps",
    dates: "{} dates", all: "Select all", nothing: "Select none", later: ["and 1 later", "and {} later"], google: ["Open in Google Calendar", "Open 1 date in Google Calendar", "Open {} dates in Google Calendar"], ics: "Calendar file (.ics)",
    heard: "What was said", opened: "Opened in Google Calendar", saved: "Saved in {}", from: "{} to {}", live: "Since {}, recording now",
    spoke: ["1 person spoke", "{} people spoke"], others: "The others", othersCount: ["and 1 other", "and {} others"], unheard: "The people who spoke will show here after the transcript.", voice: "Voice {}",
  },
}[BOARD.lang];

// D263. Each step in one state: todo, next, running, done, stale (no longer matching), failed, off, none.
const ROW = ["transcript", "voices", "minutes"];
function rowOf(name) {
  const busy = makings && (makings.transcript?.name === name || makings.minutes?.name === name || (makings.voices ?? []).includes(name));
  const shell = makings?.steps?.[name] ?? (busy || rowShown ? { transcript: "done", voices: "done", minutes: "done", why: null } : null);
  if (!shell) return null;
  const states = { transcript: shell.transcript, voices: shell.voices, minutes: shell.minutes };
  const running = { transcript: makings.transcript?.name === name, voices: (makings.voices ?? []).includes(name), minutes: makings.minutes?.name === name };
  for (const step of ROW) if (running[step]) states[step] = "running";
  // What follows a step that runs says so.
  if (running.transcript) for (const step of ["voices", "minutes"]) if (states[step] === "todo" || (step === "voices" && states[step] === "done")) states[step] = "next";
  const on = ROW.find((step) => running[step] && step !== "voices") ?? (running.voices ? "voices" : null);
  const matches = ROW.every((step) => ["done", "off", "none"].includes(states[step]));
  return { states, on, why: on ? null : shell.why, matches };
}
function discOf(state, step) {
  const disc = element("span", "disc");
  disc.append(icon({ done: "check", stale: "rotate-ccw", failed: "triangle-alert" }[state] ?? STEP_ICONS[step]));
  if (state === "running") disc.append(makingRing());
  return disc;
}
let foldsAt = null;
let rowShown = false;
let rowFor = null;
function foldRow(bar) {
  // Read or used: it waits.
  if (bar.matches(":hover") || bar.contains(document.activeElement)) return void (foldsAt = setTimeout(() => foldRow(bar), 1000));
  foldsAt = null;
  rowShown = false;
  const [tall, left] = [bar.getBoundingClientRect().height + parseFloat(getComputedStyle(bar).marginBottom || 0), scrollY];
  const gone = () => { bar.hidden = true; bar.style.height = bar.style.overflow = ""; };
  // Scrolled past, what is read stays under the eyes; at the top, the card closes.
  const before = document.querySelector("#meeting .columns").getBoundingClientRect().top;
  if (left > tall || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    gone();
    const moved = document.querySelector("#meeting .columns").getBoundingClientRect().top - before;
    if (left > 0 && scrollY === left) scrollBy(0, moved);
    return;
  }
  bar.animate([{ height: `${bar.offsetHeight}px`, opacity: 1, overflow: "hidden" }, { height: 0, opacity: 0, paddingBlock: 0, overflow: "hidden" }], { duration: 200, easing: "ease-out" }).finished.then(gone, gone);
}
paintBar = function () {
  const bar = document.getElementById("making");
  if (!bar || document.getElementById("meeting").hidden) return;
  const name = bar.dataset.name;
  // Another meeting's page starts with its own row.
  if (rowFor !== name) { clearTimeout(foldsAt); foldsAt = null; rowShown = false; rowFor = name; }
  const row = rowOf(name);
  bar.classList.add("whole");
  const settled = !row || row.matches && !row.on;
  if (settled && !rowShown) return void (bar.hidden = true);
  if (settled && !row) return void (rowShown = false, bar.hidden = true);
  if (settled) foldsAt ??= setTimeout(() => foldRow(document.getElementById("making")), 4000);
  else { clearTimeout(foldsAt); foldsAt = null; rowShown = true; }
  bar.hidden = false;
  bar.dataset.tone = settled ? "ready" : row.on ? "running" : ROW.some((step) => row.states[step] === "failed") ? "failed" : ROW.some((step) => row.states[step] === "stale") ? "stale" : "todo";
  bar.setAttribute("aria-busy", String(row.on !== null));
  const step = document.getElementById("making-step");
  const said = settled ? LW.ready : row.on ? { transcript: words.transcript_making, voices: words.voices_making, minutes: words.minutes_making }[row.on] : LW.why[row.why];
  if (step.textContent !== said) step.textContent = said;
  const glyph = bar.querySelector(".task > .glyph");
  const wants = settled ? "check" : row.on ? STEP_ICONS[row.on] : { failed: "triangle-alert", stale: "rotate-ccw", todo: "info" }[bar.dataset.tone];
  if (glyph.getAttribute("data-icon") !== wants) glyph.replaceWith(icon(wants));
  const left = bar.querySelector(".left");
  const minutesLeft = makings.left?.[name];
  const known = row.on !== null && minutesLeft !== undefined;
  left.textContent = known ? fill(words.making_left, minutesLeft) : "";
  left.hidden = !known;
  const list = bar.querySelector(".steps");
  list.setAttribute("aria-label", LW.row);
  ROW.forEach((one, at) => {
    const state = row.states[one];
    let tile = list.children[at];
    if (!tile) {
      tile = element("li", "stage");
      tile.dataset.step = one;
      const text = element("span", "told");
      text.append(element("span", "name", [words.transcript, words.step_voices, words.minutes][at]), " ", element("small", "state"));
      const box = element("span", "tile");
      box.append(element("span", "disc"), text);
      tile.append(box);
      list.append(tile);
    }
    if (tile.dataset.state === state) return;
    // The same tile, its disc alone drawn again: the change is seen, and a button in it keeps nothing it should not.
    const moved = tile.dataset.state !== undefined;
    tile.dataset.state = state;
    const disc = discOf(state, one);
    if (moved) disc.classList.add("arrives");
    tile.querySelector(".disc").replaceWith(disc);
    tile.querySelector(".state").textContent = state === "done" ? LW.done[at] : state === "stale" ? LW.stale : LW.state[state];
    const had = tile.querySelector(".button");
    const focused = had === document.activeElement;
    had?.remove();
    if (state === "stale" || state === "failed") {
      const again = small(`step-again-${one}`, state === "stale" ? LW.again : LW.retry);
      again.setAttribute("aria-label", (state === "stale" ? LW.againName : LW.retryName)[at]);
      again.addEventListener("click", async () => { waiting(again, true); await window.__TAURI__.core.invoke("step_again", { name, step: one }); await readMakings(); });
      tile.querySelector(".tile").append(again);
    }
    // Its « Refaire » gone from under the focus: to « Annuler » when the step has one, else the row itself.
    if (focused) requestAnimationFrame(() => (document.getElementById("making-cancel") ?? (bar.tabIndex = -1, bar)).focus());
  });
  const card = document.getElementById(row.on === "transcript" ? "transcript-state" : "minutes-state");
  const holder = bar.querySelector(".cancel");
  if (!row.on || row.on === "voices" || !card) holder.replaceChildren();
  else if (holder.dataset.for !== row.on || !holder.firstChild) {
    holder.dataset.for = row.on;
    holder.replaceChildren(tipped(cancelButton(card, "making-cancel", "button ghost icon", "x"), words.making_cancel));
  }
};

// D264. What both share: a date as a leaf of a calendar, a person as an initial. Drawn for the eye, said beside in full.
function dayLeaf(date) {
  const part = (options) => new Intl.DateTimeFormat(words.locale, options).format(date).replace(".", "");
  const leaf = element("span", "leaf");
  leaf.setAttribute("aria-hidden", "true");
  leaf.append(element("span", "leaf-day", part({ weekday: "short" })), element("b", "", part({ day: "numeric" })), element("span", "leaf-month", part({ month: "short" })));
  return leaf;
}
function personMark(name, voice) {
  const mark = element("i", "initial", voice ?? [...name.trim()][0].toLocaleUpperCase());
  mark.setAttribute("aria-hidden", "true");
  const who = element("span", "person");
  who.append(mark, element("span", "", name));
  return who;
}
const dayAt = (iso) => new Date(`${iso}T12:00:00`);
const isoOf = (date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;

// What was done with a date, said on its card when the panel is opened again.
const datesDone = new Map();
datesPanel = function (mentioned, made, session, transcript, words, back) {
  const name = nameOf(session);
  const dialog = element("dialog", "dialog dates");
  dialog.id = "dates";
  dialog.setAttribute("aria-labelledby", "dates-title");
  const head = element("div", "check-head");
  const title = element("h2", "", words.dates_open);
  title.id = "dates-title";
  const close = iconButton("x", words.check_close, "dates-close");
  head.append(title, tipped(close, words.check_close));
  const day = element("input");
  Object.assign(day, { type: "date", id: "dates-day" });
  const dayLabel = element("label", "dates-day", words.dates_day);
  dayLabel.htmlFor = day.id;
  dayLabel.append(day);
  const later = element("span", "dates-later");
  const strip = element("div", "strip");
  strip.setAttribute("aria-hidden", "true");
  const weeks = element("div", "dates-weeks");
  const weeksHead = element("div", "dates-line");
  weeksHead.append(dayLabel, later);
  weeks.append(weeksHead, strip);
  const count = element("b", "dates-count");
  const all = small("dates-all", LW.all, "ghost");
  const listHead = element("div", "dates-line");
  listHead.append(count, all);
  const list = element("ul", "dates-list");
  list.id = "dates-list";
  list.setAttribute("role", "list");
  const body = element("div", "dates-body");
  body.append(weeks, listHead, list);
  const google = element("button", "button primary", LW.google[0]);
  const ics = element("button", "button secondary", LW.ics);
  Object.assign(google, { type: "button", id: "dates-google" });
  Object.assign(ics, { type: "button", id: "dates-ics" });
  const said = element("p", "note warn");
  said.id = "dates-said";
  said.setAttribute("role", "status");
  const asking = element("div", "send-panel");
  asking.hidden = true;
  const goes = element("div", "actions");
  goes.append(ics, google);
  dialog.append(head, element("p", "note", words.dates_says), body, asking, said, goes);
  const full = new Intl.DateTimeFormat(words.locale, { weekday: "long", day: "numeric", month: "long", year: "numeric" });
  let shown = [];
  const chosen = () => shown.filter((item) => item.box.checked);
  const painted = () => {
    const now = chosen();
    google.disabled = ics.disabled = now.length === 0;
    google.textContent = fill(LW.google[Math.min(now.length, 2)], now.length);
    const every = now.length === shown.length;
    all.textContent = every ? LW.nothing : LW.all;
    for (const cell of strip.children) cell.classList.toggle("is-chosen", now.some((item) => item.date === cell.dataset.day));
  };
  all.addEventListener("click", () => {
    const every = chosen().length === shown.length;
    for (const item of shown) item.box.checked = !every;
    painted();
  });
  const doneSaid = (item) => {
    const done = datesDone.get(`${name}/${item.action.place}`);
    item.done.replaceChildren(...(done ? [icon("check"), element("span", "", done)] : []));
    item.done.hidden = !done;
  };
  const draw = async (asked) => {
    const resolved = await window.__TAURI__.core.invoke("dates_resolved", { name, whens: mentioned.map((m) => m.when), day: asked }).catch(() => null);
    if (!resolved) return;
    day.value = resolved.day;
    const found = datesOnce(mentioned, resolved.dates).map((date, index) => date && { date, action: mentioned[index] }).filter(Boolean).sort((a, b) => a.date.localeCompare(b.date));
    // Two weeks from the Monday of the meeting's: what was said in it falls there most of the time.
    const monday = weekOf(dayAt(resolved.day));
    const days = Array.from({ length: 14 }, (_, at) => isoOf(new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + at)));
    strip.replaceChildren(...days.map((iso) => {
      const cell = element("span", "strip-day");
      cell.dataset.day = iso;
      cell.classList.toggle("is-meeting", iso === resolved.day);
      cell.classList.toggle("has-date", found.some((one) => one.date === iso));
      cell.append(element("small", "", new Intl.DateTimeFormat(BOARD.lang, { weekday: "narrow" }).format(dayAt(iso))), element("b", "", String(dayAt(iso).getDate())));
      return cell;
    }));
    const after = found.filter((one) => one.date > days[13]).length;
    later.textContent = after ? fill(LW.later[after === 1 ? 0 : 1], after) : "";
    count.textContent = fill(LW.dates, found.length);
    listHead.hidden = found.length < 2;
    shown = found.map(({ date, action }, at) => {
      const box = element("input");
      Object.assign(box, { type: "checkbox", id: `dates-box-${at}` });
      box.addEventListener("change", painted);
      const card = element("li", "dates-item");
      const label = element("label", "dates-what");
      const text = element("span", "dates-text");
      text.append(element("span", "unseen", `${full.format(dayAt(date))}, `), element("b", "", action.what));
      if (action.who) text.append(" ", personMark(action.who));
      label.append(dayLeaf(dayAt(date)), text, box);
      card.append(label);
      const passage = passageAt(transcript, action.second);
      if (passage) {
        const details = element("details", "dates-heard");
        const summary = element("summary", "", LW.heard);
        summary.prepend(disclosureGlyph());
        details.append(summary, element("blockquote", "dates-passage", passage));
        card.append(details);
      }
      const done = element("p", "dates-done");
      done.setAttribute("role", "status");
      card.append(done);
      const item = { box, date, action, passage, card, done };
      doneSaid(item);
      return item;
    });
    list.replaceChildren(...shown.map((item) => item.card));
    painted();
  };
  day.addEventListener("change", () => day.value && draw(day.value));
  const end = () => {
    dialog.close();
    dialog.remove();
    // The page drawn again meanwhile has another « Agenda »: the same id.
    (back.isConnected ? back : document.getElementById(back.id))?.focus();
  };
  // Done with: said on the card, its tick taken off, so that a second press opens nothing twice.
  const mark = (item, sentence) => {
    datesDone.set(`${name}/${item.action.place}`, sentence);
    item.box.checked = false;
    doneSaid(item);
  };
  ics.addEventListener("click", async () => {
    said.textContent = "";
    const to = await window.__TAURI__.core.invoke("dates_file_chosen", { name }).catch(() => null);
    if (!to) return;
    const file = to.split(/[\\/]/).pop();
    try {
      await window.__TAURI__.core.invoke("dates_ics", { name, to, dates: chosen().map(({ date, action, passage }) => ({ date, what: action.what, who: action.who, passage })) });
      for (const item of chosen()) mark(item, fill(LW.saved, file));
      end();
      say(fill(words.dates_saved, file));
    } catch (why) {
      said.textContent = fill(words.not_saved, why);
    }
  });
  const toGoogle = async (confirmed) => {
    said.textContent = "";
    for (const item of chosen()) {
      try {
        await window.__TAURI__.core.invoke("date_google", { name, item: item.action, confirmed });
        mark(item, LW.opened);
      } catch (why) {
        said.textContent = why;
        break;
      }
    }
    painted();
    // The button just pressed is off now: the focus to the cards, never lost (WCAG 2.4.3).
    if (google.disabled) (shown[0].box).focus();
  };
  google.addEventListener("click", () => {
    if (confidentialPressed() !== true) return toGoogle(false);
    const question = element("p", "note send-confidential", words.dates_confidential_ask);
    question.id = "dates-confidential";
    const yes = small("dates-confirm", words.bar_last_open, "primary");
    const no = small("dates-cancel", words.send_cancel);
    yes.setAttribute("aria-describedby", question.id);
    const answered = (go) => { asking.hidden = true; goes.hidden = false; asking.replaceChildren(); google.focus(); if (go) toGoogle(true); };
    yes.addEventListener("click", () => answered(true));
    no.addEventListener("click", () => answered(false));
    const choices = element("div", "send-choices");
    choices.append(no, yes);
    asking.replaceChildren(question, choices);
    asking.hidden = false;
    goes.hidden = true;
    no.focus();
  });
  close.addEventListener("click", end);
  dialog.addEventListener("cancel", (event) => { event.preventDefault(); end(); });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  draw(null);
};

// Who spoke, from the lines themselves: never who was invited, never how many were in the room.
function spokenBy(transcript, voices) {
  if (transcript.state !== "present") return null;
  const said = transcript.segments;
  const people = said.some((s) => s.track === "local") ? [{ name: words.here, you: true }] : [];
  const others = [...new Set(said.filter((s) => s.track === "remote").map((s) => s.voice))];
  if (others.includes(null)) return { people: [...people, { name: LW.others, group: true }], count: null };
  others.forEach((voice, at) => {
    const named = voices?.[`remote/${voice}`];
    const number = voice.replace(/\D/g, "") || at + 1;
    people.push(named ? { name: named } : { name: fill(LW.voice, number), voice: String(number) });
  });
  return { people, count: people.length };
}
const PEOPLE_MOST = 5;
function detailsCard({ session, transcript, voices }, settings) {
  const card = element("section", "meeting-details");
  card.id = "meeting-details";
  const title = element("h2", "unseen", words.meeting_details);
  title.id = "meeting-details-title";
  card.setAttribute("aria-labelledby", title.id);
  const start = new Date(session.instant * 1000);
  const time = (at) => at.toLocaleTimeString(words.locale, hours(words));
  const when = element("div", "details-when");
  const text = element("div", "details-text");
  const live = session.state === "recording";
  text.append(element("b", "", sentenceOf(new Intl.DateTimeFormat(words.locale, { weekday: "long", day: "numeric", month: "long", year: "numeric" }).format(start))),
    element("span", "says", live ? fill(LW.live, time(start)) : `${fill(LW.from, time(start), time(new Date((session.instant + session.seconds) * 1000)))} · ${length(session.seconds)}`));
  when.append(dayLeaf(start), text);
  const who = element("div", "details-who");
  const spoken = spokenBy(transcript, voices);
  if (!spoken) who.append(element("p", "says", LW.unheard));
  else {
    if (spoken.count) who.append(element("span", "says", fill(LW.spoke[spoken.count === 1 ? 0 : 1], spoken.count)));
    const list = element("ul", "people");
    list.setAttribute("role", "list");
    const shown = spoken.people.length > PEOPLE_MOST + 1 ? spoken.people.slice(0, PEOPLE_MOST) : spoken.people;
    for (const one of shown) {
      const item = element("li");
      const mark = personMark(one.name, one.voice);
      if (one.group) mark.querySelector(".initial").replaceChildren(icon("users"));
      item.append(mark);
      list.append(item);
    }
    const rest = spoken.people.length - shown.length;
    if (rest) list.append(element("li", "says", fill(LW.othersCount[rest === 1 ? 0 : 1], rest)));
    who.append(list);
  }
  card.append(title, when, who, settings);
  return card;
}
