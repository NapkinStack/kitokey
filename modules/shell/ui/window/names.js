"use strict";
// The names Kitokey proposes for a meeting's voices (D255, D247's boards 5 and 6), in the place of « Combien de personnes
// vous parlaient ? »: sought, nobody named, failed, or a row a voice, with the line its name was read in. Nothing is
// written before « C'est … »; a row keeps its height once answered, and « Annuler » stays where the answer was given.

// The meeting shown, when its voices were told and, for them alone: its rows answered, by voice, each with its proof as it was read; the names typed
// and not given; whether the page said they were sought — found then, they wait folded in that line, nothing moves unasked.
const namesOf = (name, told) => ({ name, told, answered: new Map(), typed: new Map(), sought: false });
let namesOn = namesOf(null, null);

// Whether they take the question's place: something to say of them, or a row answered since the page was opened.
// Told again, « 1 » may be another person: nothing answered before holds. A name the person changed since is no longer
// this card's to take back.
function namesStand(session, names, told, voices, same) {
  const name = nameOf(session);
  if (!same || namesOn.name !== name || namesOn.told !== told) namesOn = namesOf(name, told);
  if (names?.state === "searching") namesOn.sought = true;
  const given = new Set(Object.values(voices));
  for (const [voice, answer] of namesOn.answered) if (answer.state === "named" && !given.has(answer.called)) namesOn.answered.delete(voice);
  return names !== null || namesOn.answered.size > 0;
}

function namesCard(session, names, segments, speakers, words) {
  const name = nameOf(session);
  const state = names?.state ?? "found";
  const voices = Object.keys(names?.proposals ?? {});
  // The question's own redrawing holds no more: these take its place.
  voicesServed = null;
  const folded = state === "found" && namesOn.sought && voices.length > 0;
  // The same live line through a redraw, never said anew with the same words (`voicesQuestion`).
  const line = document.getElementById("voices-line") ?? element("p");
  const region = element("section", "names-card");
  region.id = "voices-asked";
  region.dataset.made = String(makings?.voices_made[name] ?? 0);
  line.id = "voices-line";
  line.setAttribute("role", "status");
  const says = folded ? (voices.length === 1 ? words.names_heard[0] : fill(words.names_heard[1], voices.length))
    : { searching: words.names_searching, none: words.names_nobody, failed: words.names_failed, found: words.names_title }[state];
  if (line.textContent !== says || line.dataset.names !== `${state}${folded}`) {
    line.replaceChildren(...(state === "found" && !folded ? [] : [state === "searching" ? makingRing() : icon("users")]), says);
  }
  line.dataset.names = `${state}${folded}`;
  region.append(line);
  if (state !== "found" || folded) {
    region.classList.add("is-said");
    if (folded) region.append(namesButton("names-see", words.names_see, () => {
      namesOn.sought = false;
      region.replaceWith(namesCard(session, names, segments, speakers, words));
      document.querySelector("#voices-asked .is-it")?.focus();
    }));
    if (state === "failed") region.append(namesButton("names-again", words.try_again, async () => {
      try {
        await window.__TAURI__.core.invoke("names_again", { name });
      } catch (why) {
        return pageRefused(sentenceOf(String(why)));
      }
      refresh();
    }));
    return region;
  }
  const list = element("ul", "name-rows");
  list.setAttribute("role", "list");
  const rows = [...new Set([...voices, ...namesOn.answered.keys(), ...(names?.unheard ?? [])])];
  rows.sort((one, other) => voiceLabel(one).localeCompare(voiceLabel(other), undefined, { numeric: true }));
  for (const voice of rows) {
    const answer = namesOn.answered.get(voice);
    list.append(nameRow(name, voice, answer, answer?.read ?? nameRead(voice, names?.proposals[voice], segments, speakers, words), words));
  }
  region.append(element("p", "hint", words.names_hint), list);
  return region;
}

function namesButton(id, said, act) {
  const button = element("button", "button secondary", said);
  button.type = "button";
  button.id = id;
  button.setAttribute("aria-describedby", "voices-line");
  button.addEventListener("click", act);
  return button;
}

// « remote/1 », as the names are kept: its label, « 1 ».
const voiceLabel = (voice) => voice.slice(voice.indexOf("/") + 1);

// Where a line says a name as whole words, as the search reads it (`names.rs`, `says`): not « Anne » in « Annette »; −1, nowhere.
function nameSaid(text, name) {
  const goesOn = ([first, second]) => /[\p{Alphabetic}\p{N}]/u.test(first === "-" ? second ?? "" : first ?? "");
  for (let at = text.indexOf(name); at >= 0; at = text.indexOf(name, at + 1))
    if (!goesOn([...text.slice(0, at)].reverse()) && !goesOn([...text.slice(at + name.length)])) return at;
  return -1;
}

// What a row shows of a voice, read once: answered, its lines are no longer the step's.
function nameRead(voice, proposed, segments, speakers, words) {
  const of = (segment) => segment.track === "remote" && segment.voice === voiceLabel(voice);
  const lines = segments.filter(of);
  const read = { count: lines.length, start: lines[0]?.start, name: proposed?.name, proof: [] };
  if (!proposed) return read;
  const track = proposed.line.speaker === "me" ? "local" : "remote";
  const said = segments.find((one) => one.track === track && Math.abs(one.start - proposed.line.start) < 0.005);
  // The line that says the name, then what that voice says next: its answer, when it is not the one that said it.
  const next = said && !of(said) ? lines.find((one) => one.start > said.start) : null;
  read.proof = [said, next].filter(Boolean).map((one) => ({ start: one.start, track: one.track, who: whoSaid(one, words, speakers), text: one.text }));
  return read;
}

function nameRow(name, voice, answer, read, words) {
  const { invoke } = window.__TAURI__.core;
  const label = voiceLabel(voice);
  // The voices this row shows: the shell refuses an answer to them once they are told again.
  const { told } = namesOn;
  const row = element("li", "name-row");
  row.dataset.state = answer?.state ?? (read.name ? "open" : "unheard");
  const who = element("div", "name-who");
  const called = element("b", "who remote");
  sayWho(called, { track: "remote", voice: label }, words, null);
  who.append(called, element("span", "says", fill(words.names_lines[read.count === 1 ? 0 : 1], read.count)));
  row.append(who);
  if (!read.name) {
    row.append(element("p", "name-none says", words.names_unheard));
    return row;
  }
  const proof = element("div", "name-proof");
  const quote = element("blockquote");
  read.proof.forEach((one, at) => {
    const said = element("p");
    said.append(element("span", `who ${one.track}`, one.who), " ");
    const cut = at === 0 ? nameSaid(one.text, read.name) : -1;
    if (cut < 0) said.append(one.text);
    else said.append(one.text.slice(0, cut), element("mark", "", read.name), one.text.slice(cut + read.name.length));
    quote.append(said);
  });
  const at = playClock(read.proof[0]?.start ?? 0);
  // Its time plays it; nothing to play, it is a time alone.
  const plays = player?.name === name;
  const time = element(plays ? "button" : "span", plays ? "line-time" : "at", at);
  if (plays) {
    time.type = "button";
    time.setAttribute("aria-label", fill(words.time_listen, at));
    time.addEventListener("click", () => {
      player.seek(read.proof[0].start);
      player.play();
    });
  }
  proof.append(time, quote);
  row.append(proof);
  // Answered, then the page drawn again with it, the focus on what comes next: the first name still open, else « Annuler ».
  const settle = async (state, act) => {
    try {
      const given = await act();
      if (state) namesOn.answered.set(voice, { state, when: given?.when, read, called: namesOn.typed.get(voice)?.trim() ?? read.name });
      else namesOn.answered.delete(voice);
      if (!state) namesOn.typed.delete(voice);
    } catch (why) {
      // Drawn as it stands now, and why: the names shown may be of voices told again since.
      await refresh();
      return pageRefused(fill(words.who_failed, why));
    }
    pageRefused("");
    await refresh();
    const next = state ? document.querySelector("#voices-asked .name-row[data-state=open] .is-it") : document.getElementById(`name-is-${label}`);
    (next ?? document.getElementById(`name-undo-${label}`))?.focus();
  };
  const does = element("form", "name-does");
  if (answer) {
    const done = element("span", "name-done");
    done.setAttribute("role", "status");
    done.append(...(answer.state === "named" ? [icon("check"), element("b", "", answer.called)] : [words.names_dropped]));
    const undo = element("button", "button ghost small", words.undo);
    undo.type = "button";
    undo.id = `name-undo-${label}`;
    undo.setAttribute("aria-label", fill(words.names_undo_for, label));
    undo.addEventListener("click", () => settle(null, () => (answer.state === "named"
      ? invoke("name_taken_back", { name, told, voice: label, who: answer.called, when: answer.when })
      : invoke("name_set_aside", { name, told, voice, aside: false }))));
    does.append(done, undo);
  } else {
    const field = element("input");
    Object.assign(field, { type: "text", id: `name-field-${label}`, value: namesOn.typed.get(voice) ?? read.name, maxLength: 60, autocomplete: "off" });
    field.setAttribute("aria-label", fill(words.names_field, label));
    const yes = element("button", "button secondary small is-it");
    yes.type = "submit";
    yes.id = `name-is-${label}`;
    const word = element("span");
    yes.append(icon("check"), word);
    const typed = () => {
      const now = field.value.trim();
      word.textContent = now ? fill(words.names_is, now) : words.names_is_none;
      waiting(yes, !now);
    };
    field.addEventListener("input", () => {
      namesOn.typed.set(voice, field.value);
      typed();
    });
    typed();
    const no = iconButton("x", words.names_drop, `name-no-${label}`);
    no.addEventListener("click", () => settle("dropped", () => invoke("name_set_aside", { name, told, voice, aside: true })));
    does.addEventListener("submit", (event) => {
      event.preventDefault();
      const who = field.value.trim();
      if (who) settle("named", () => invoke("name_given", { name, told, start: read.start, who }));
    });
    does.append(field, yes, tipped(no, words.names_drop));
  }
  row.append(does);
  return row;
}
