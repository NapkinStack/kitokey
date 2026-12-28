"use strict";
// A meeting's language its page could not save: said on every drawing of that page until the next
// choice, saved or refused, and gone once the page is left — as Settings' refusal (#655, #841).
let languageRefused = null;

// The language a meeting is spoken in (D65): the settings' own, or one of its own — its next
// transcript heard in it. Written at once by `save`; refused, said, the choice put back. The same
// row in the bar's options (D99), its ids its own. `held`: the meeting whose page it is, its refusal said
// again on each drawing of that page (#841); the bar's, none.
// A list put back by script after a refusal: WebKit's select still holds the refused value as the
// last one it fired `change` for, so that value chosen again fires none (#843). A fresh copy holds
// none: it takes the list's place, its value and the focus, and the caller listens to it again.
function putBack(pick, value) {
  const fresh = pick.cloneNode(true);
  const focused = document.activeElement === pick;
  pick.replaceWith(fresh);
  fresh.value = value;
  if (focused) fresh.focus();
  return fresh;
}

function languageRow(save, language, languages, words, settled, apple, system, id = "meeting-language", saidId = "language-said", held = null) {
  // A setting of the meeting's row (D89): its icon, its name, its list.
  const row = element("label", "setting language");
  row.htmlFor = id;
  let pick = element("select");
  pick.id = id;
  const add = (value, text) => {
    const option = element("option", "", text);
    option.value = value;
    pick.append(option);
  };
  // What « as in Settings » means, said: the language they name, or detected — by SpeechAnalyzer
  // never: it hears French or English, the system's when none is named (D64).
  const heard = apple ? languages.filter(([code]) => code === "fr" || code === "en") : languages;
  const named = (code) => languages.find(([known]) => known === code)?.[1] ?? code;
  // Said as the result, in Settings' own words (#1074): « Détection automatique », or « Français, selon les Réglages ».
  const settledSaid = apple ? named(heard.some(([code]) => code === settled) ? settled : system) : settled ? named(settled) : null;
  add("", settledSaid ? fill(words.language_default, settledSaid) : words.language_detected);
  for (const [code, said] of heard) add(code, said);
  // A language of its own SpeechAnalyzer does not hear — written while Whisper heard —: kept, said as heard.
  if (language && !heard.some(([code]) => code === language)) add(language, apple ? fill(words.language_heard_as, named(language), named(system)) : named(language));
  pick.value = language ?? "";
  const said = element("p", "says");
  said.id = saidId;
  said.setAttribute("role", "status");
  said.textContent = held !== null && languageRefused?.name === held ? languageRefused.said : "";
  let kept = pick.value;
  const changed = async () => {
    try {
      await save(pick.value || null);
      kept = pick.value;
      if (held !== null) languageRefused = null;
      said.textContent = "";
    } catch (why) {
      pick = putBack(pick, kept);
      pick.addEventListener("change", changed);
      said.textContent = fill(words.language_not_saved, why);
      if (held !== null) languageRefused = { name: held, said: said.textContent };
    }
  };
  pick.addEventListener("change", changed);
  // Its value and a chevron, as board 4 draws the list: the system's own box not drawn.
  const chevron = icon("chevron-down");
  chevron.classList.add("chevron");
  row.append(icon("languages"), element("span", "name", fill(words.labelled, words.language_label)), pick, chevron);
  return [row, said];
}

// The switch on a meeting's page, a setting of its row (D89): the file written or removed at once;
// what had left said under the row. Its lock open while it is off, as board 4 draws it. Drawn again in place
// after a confirmed send, which it then names (D119).
let confidentialShown = null;
// « Confidentielle », a toggle pill of the meeting's header (D121 4b, mock-up v5): one button, aria-pressed, its lock and
// its word its name, violet when on (PDR-0008); the only control that says it on the page.
const confidentialPressed = () => {
  const pill = document.getElementById("confidential-switch");
  return pill ? pill.getAttribute("aria-pressed") === "true" : null;
};
function confidentialCard(session, confidential, words) {
  const name = nameOf(session);
  const card = element("button", "privpill");
  card.type = "button";
  card.id = "confidential-switch";
  // What it means, read with it by a screen reader as the tooltip shows it to the pointer; outside the button, which
  // would make it part of its name.
  const described = element("span", "unseen", words.confidential_says);
  described.id = "confidential-described";
  card.setAttribute("aria-describedby", described.id);
  // What had left (D159 4): a chip of 24 px, the cloud alone, its sentence its name in the design system's tooltip (APG
  // Tooltip, WCAG 2.2 SC 1.4.13); focusable, so that the keyboard reads it too, and no native title, never shown on focus.
  const cloud = element("button", "button ghost icon");
  cloud.type = "button";
  cloud.id = "confidential-left";
  cloud.append(icon("cloud"));
  const left = tipped(cloud, "");
  const leftTip = left.querySelector(":scope > .tooltip");
  const paint = (shown) => {
    card.setAttribute("aria-pressed", String(shown.on));
    card.classList.toggle("on", shown.on);
    card.querySelector("svg")?.remove();
    const drawn = shown.on ? lock() : icon("lock-open");
    drawn.classList.add("lock");
    card.prepend(drawn);
    // Its sentence wrapped at 24ch (window.css), anchored at the chip's end: whole inside a window of 420 px (WCAG 2.2 SC 1.4.10).
    leftTip.replaceChildren(element("span", "tip-says", leftSaid(words, shown.left)));
    left.hidden = leftTip.textContent === "";
  };
  card.addEventListener("click", async () => {
    const on = card.getAttribute("aria-pressed") !== "true";
    // Pressed at once, as a switch moves under the finger; put back if the save is refused.
    card.setAttribute("aria-pressed", String(on));
    waiting(card, true);
    pageRefused("");
    try {
      const shown = await window.__TAURI__.core.invoke("confidential_set", { name, on });
      paint(shown);
      voicesServed?.(name, { service: shown.voices_service });
      // Its lists read again, in place: no service offered once said confidential (D91, D93).
      if (pageOffered?.name === name) pageOffered.again();
      // Said confidential: an open send panel closed; its sends are asked again from now on (D119).
      if (shown.on) document.getElementById("send-panel")?.remove();
    } catch {
      card.setAttribute("aria-pressed", String(!on));
      pageRefused(words.confidential_not_saved);
    }
    waiting(card, false);
    readMakings();
  });
  // D144, criterion 2: on, a chip, its padlock and its word; off, its padlock alone, its word kept as its name (window.css).
  card.append(element("span", "name", words.confidential_chip));
  paint(confidential);
  confidentialShown = { name, paint };
  // Its name in the design system's tooltip, what it means after it, shown only: a screen reader hears it as the
  // description (D144, criterion 3; no native title).
  const held = tipped(card, words.confidential_chip);
  held.classList.add("private-tip");
  // Named by the tooltip's name alone, its meaning outside the name: computed with it, glued to it, the name would no
  // longer hold the word shown on the chip (WCAG 2.5.3, axe's label-content-name-mismatch).
  const tip = held.querySelector(":scope > .tooltip");
  const named = element("span", "tip-name", words.confidential_chip);
  named.id = "confidential-switch-name";
  const means = element("span", "tip-says", words.confidential_says);
  means.setAttribute("aria-hidden", "true");
  tip.replaceChildren(named, means);
  card.setAttribute("aria-labelledby", named.id);
  return [held, left, described];
}

// A session's folder name: what the window calls it, and the only date it says when its start
// cannot be read.
const nameOf = (session) => session.folder.split(/[\\/]/).pop();
// Whether the meeting shown has no channel to send to (D121): « Partager »'s send then adds one.
let shareAddsChannel = false;
// A sentence the shell told, begun with its capital where the page says it alone (« le fichier… » → « Le fichier… »).
const sentenceOf = (told) => told.charAt(0).toUpperCase() + told.slice(1);

// An hour as each language writes it (#1075): US English « 2:30 PM », with no zero before the hour; French « 09:30 ».
const hours = (words) => ({ hour: words.locale === "en" ? "numeric" : "2-digit", minute: "2-digit" });

// A day as a leaf of a calendar, a person as an initial or a voice's number (D264): drawn for the eye, the day said in
// full beside it, the name in its words.
function dayLeaf(date, words) {
  const part = (options) => new Intl.DateTimeFormat(words.locale, options).format(date).replace(".", "");
  const leaf = element("span", "leaf");
  leaf.setAttribute("aria-hidden", "true");
  leaf.append(element("span", "", part({ weekday: "short" })), element("b", "", part({ day: "numeric" })), element("span", "", part({ month: "short" })));
  return leaf;
}
function personMark(name, mark) {
  const initial = element("i", "initial", mark ?? [...name.trim()][0].toLocaleUpperCase());
  initial.setAttribute("aria-hidden", "true");
  const person = element("span", "person");
  person.append(initial, element("span", "", name));
  return person;
}
const longDay = (words) => new Intl.DateTimeFormat(words.locale, { weekday: "long", day: "numeric", month: "long", year: "numeric" });

function heading(session, words) {
  const day = dayOf(session);
  if (day === null) return nameOf(session);
  const date = new Intl.DateTimeFormat(words.locale, { weekday: "short", day: "numeric", month: "short" }).format(day);
  const time = new Intl.DateTimeFormat(words.locale, hours(words)).format(day);
  return `${date} · ${time}`;
}

// A titled meeting's date, beneath its name in its row and above it on its page; its title Kitokey's guess from the
// summary (D127), said so beside it: on the page in words, in the row — narrow — by the sparkles a summary written
// shows (D126), named and in its tooltip: a title the model wrote is a guess (#1240). The user's own name, nothing.
function guessedOn(session, words, said) {
  const on = element("span", "on", heading(session, words));
  if (!session.guessed) return on;
  const mark = element("span", "guessed");
  mark.append(icon("sparkles"));
  // On the page its words say it; in the row, its name and its tooltip — never the words twice to a screen reader.
  if (said) mark.append(words.title_guessed);
  else {
    mark.title = words.title_guessed;
    mark.setAttribute("role", "img");
    mark.setAttribute("aria-label", words.title_guessed);
  }
  on.append(" ", mark);
  return on;
}

// What a meeting holds. A list's row and a meeting's header say only what is not at rest —
// recording, cut, its audio freed, a step being made —: the row's marks and the page's cards say
// the rest, where each step ran with them (D89).
function holdings(session, words, compact = false) {
  const holds = document.createElement("div");
  holds.className = "holds";
  // Said confidential (D60): the lock and its word, first — never the lock alone.
  if (session.confidential && !compact) holds.append(lockedChip(words));
  if (session.state === "recording") holds.append(stateChip(chip(words.recording, "live"), recordDot()));
  if (session.state === "interrupted") holds.append(stateChip(chip(words.interrupted, "cut"), icon("triangle-alert")));
  if (session.minutes && !compact) {
    const made = iconChip(words.minutes, "file-text");
    // Turned from what was being made: said by one small pop, once (D69).
    if (chipsMaking.delete(nameOf(session))) made.classList.add("turned");
    holds.append(made);
  }
  if (session.transcript && !compact) holds.append(iconChip(words.transcript, "captions"));
  if (session.audio > 0 && !compact) holds.append(iconChip(fill(words.audio, size(session.audio, words)), "audio-lines"));
  // Freed is said of a meeting no longer recorded: one being recorded may have no track written yet, its
  // microphone waiting (`session-audio/v2`, a track gained later) — nothing was deleted (#1054).
  if (session.audio === 0 && session.state !== "recording") holds.append(chip(words.audio_freed, "gone"));
  // What is being made for it, in the background (D25): painted from `makings`.
  const making = chip("", "making");
  making.dataset.name = nameOf(session);
  // Minutes there already, made again: the chip that follows has not turned from anything.
  making.dataset.first = String(!session.minutes);
  making.hidden = true;
  holds.append(making);
  return holds;
}

