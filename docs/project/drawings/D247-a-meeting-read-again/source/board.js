"use strict";
// D247's drawing: what is new on a meeting's page, in the window's own elements. A board, not the product's code.
const BW = {
  fr: {
    propose: "Proposer un titre", back: "Reprendre votre titre", proposed: "Titre proposé par Kitokey.", soon: "Titre à venir avec le compte rendu",
    noneTitle: "Pas encore de titre à proposer", noneSays: "Kitokey tire le titre du compte rendu, et cette réunion n’en a pas encore.", unsaved: "Le titre n’a pas été enregistré : {}. Le vôtre est gardé.",
    redo: "Refaire les voix", number: "Combien de personnes vous parlaient ?", numberHint: "Sans vous compter", exact: "Nombre de personnes, de 5 à 20", engine: "Moteur des voix",
    note: "La transcription ne change pas. Les lignes que vous avez nommées gardent leur nom.", one: "Avec une seule personne, il n’y a pas de voix à distinguer.",
    blocked: { off: ["Kitokey ne distingue pas les voix : ce choix est coupé dans les Réglages.", "Ouvrir les Réglages"], old: ["Cette transcription vient d’une ancienne version de Kitokey. Refaites-la d’abord, les voix suivront.", "Refaire la transcription"],
      alone: ["Personne d’autre que vous ne parle dans cette réunion.", null] },
    close: "Fermer", who: "Qui vous parlait ?", whoHint: "Des prénoms entendus dans la réunion. Rien n’est écrit sans votre accord.", searching: "Kitokey cherche leurs prénoms dans la transcription.",
    nobody: "Aucun prénom n’est dit clairement.", nobodyDo: "Nommez une voix depuis l’une de ses lignes, dans la transcription.", failed: "La recherche des prénoms n’a pas abouti.", voice: "Voix {}",
    lines: ["{} ligne", "{} lignes"], is: "C’est {}", isNobody: "C’est", drop: "Écarter ce prénom", field: "Prénom de la voix {}", dropped: "Prénom écarté", undo: "Annuler", undoFor: "Annuler pour la voix {}", heard: ["1 prénom entendu dans la réunion.", "{} prénoms entendus dans la réunion."], see: "Voir", hear: "Écouter à {}",
    unheard: "Pas de prénom dit clairement. Nommez-la depuis l’une de ses lignes.", speed: "Vitesse de lecture", show: "Afficher", notNamed: "Le nom n’a pas été enregistré : {}",
  },
  en: {
    propose: "Suggest a title", back: "Bring your title back", proposed: "Title suggested by Kitokey.", soon: "A title comes with the summary",
    noneTitle: "No title to suggest yet", noneSays: "Kitokey takes the title from the summary, and this meeting has none yet.", unsaved: "The title wasn’t saved: {}. Yours is kept.",
    redo: "Tell the voices apart again", number: "How many people were talking to you?", numberHint: "Not counting you", exact: "Number of people, from 5 to 20", engine: "Voices engine",
    note: "The transcript doesn’t change. Lines you named keep their name.", one: "With one person, there are no voices to tell apart.",
    blocked: { off: ["Kitokey isn’t telling voices apart: this is off in Settings.", "Open Settings"], old: ["This transcript comes from an older version of Kitokey. Write it again first, the voices will follow.", "Write the transcript again"],
      alone: ["Nobody but you speaks in this meeting.", null] },
    close: "Close", who: "Who was talking to you?", whoHint: "First names heard in the meeting. Nothing is written until you agree.", searching: "Kitokey is looking for their names in the transcript.",
    nobody: "No name is said clearly.", nobodyDo: "Name a voice from one of its lines, in the transcript.", failed: "The search for names didn’t finish.", voice: "Voice {}",
    lines: ["{} line", "{} lines"], is: "It’s {}", isNobody: "It’s", drop: "Dismiss this name", field: "Name of voice {}", dropped: "Name dismissed", undo: "Undo", undoFor: "Undo for voice {}", heard: ["1 name heard in the meeting.", "{} names heard in the meeting."], see: "Review", hear: "Play from {}",
    unheard: "No name said clearly. Name it from one of its lines.", speed: "Playback speed", show: "Show", notNamed: "The name wasn’t saved: {}",
  },
};
const spaced = (value) => (typeof value === "string" ? value.replace(/ ([?!;])/g, "\u202f$1").replace(/ :/g, "\u00a0:") : Array.isArray(value) ? value.map(spaced) : value && Object.fromEntries(Object.entries(value).map(([key, one]) => [key, spaced(one)])));
BW.fr = spaced(BW.fr);
const bw = () => BW[BOARD.lang];
const small = (id, text, look = "secondary") => {
  const button = element("button", `button small ${look}`, text);
  button.type = "button";
  if (id) button.id = id;
  return button;
};

// 1. The title. The model's title is in the summary already, and an emptied name brings it back (D70): nothing is asked of a
// model. The person's own title is one press away, on the same button, while the meeting is shown.
const titleKept = new Map();
function titleButton(session, minutes, words) {
  const name = nameOf(session);
  const kept = session.guessed ? titleKept.get(name) : undefined;
  if (session.state === "recording" || (session.guessed && kept === undefined)) return null;
  const label = kept === undefined ? bw().propose : bw().back;
  // Kitokey's mark says the title is its own; what brings the person's back is an icon beside it, named by its tooltip.
  const button = kept === undefined ? small("title-propose", label, "ghost") : iconButton("undo-2", label, "title-propose");
  if (kept === undefined) button.prepend(icon("sparkles"));
  const making = minutes.state !== "present" && makings?.minutes?.name === name;
  const save = async (title, done) => {
    try {
      await window.__TAURI__.core.invoke("title_saved", { name, title });
      done();
      titleMoves = true;
      await refresh();
    } catch (why) {
      pageRefused(fill(bw().unsaved, why));
    }
  };
  const back = (title) => save(title, () => titleKept.delete(name));
  button.addEventListener("click", async () => {
    pageRefused("");
    if (kept !== undefined) return toastGone(), back(kept);
    if (minutes.state !== "present") {
      if (await ask({ title: bw().noneTitle, says: bw().noneSays, cancel: words.send_cancel, confirm: words.make_minutes })) {
        await window.__TAURI__.core.invoke("minutes_asked", { name });
        await readMakings();
        refresh();
      }
      return;
    }
    const mine = session.title;
    await save("", () => titleKept.set(name, mine));
    if (titleKept.has(name)) say(bw().proposed, { label: words.undo, act: () => back(mine) });
  });
  if (making) {
    waiting(button, true);
    button.replaceChildren(makingRing(), bw().soon);
  }
  return kept === undefined ? button : tipped(button, label);
}
let titleMoves = false;

// 2. « Refaire les voix »: the redo dialog's own parts, the number in place of the format.
async function redoVoices(session, words, given, blocked) {
  const name = nameOf(session);
  const back = document.activeElement;
  const dialog = element("dialog", "dialog redo-dialog");
  const heading = element("h2", "", bw().redo);
  heading.id = "redo-voices-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const close = () => {
    dialog.close();
    dialog.remove();
    (document.getElementById(back?.id) ?? back)?.focus?.();
  };
  const cancel = element("button", "button secondary", blocked === "alone" ? bw().close : words.send_cancel);
  cancel.type = "button";
  cancel.addEventListener("click", close);
  const actions = element("div", "actions");
  dialog.append(heading);
  let first = cancel;
  if (blocked) {
    const [why, does] = bw().blocked[blocked];
    const says = element("p", "says", why);
    says.id = "redo-voices-why";
    dialog.setAttribute("aria-describedby", says.id);
    actions.append(cancel);
    if (does) {
      const go = element("button", "button primary", does);
      go.type = "button";
      go.addEventListener("click", () => {
        close();
        if (blocked === "old") document.getElementById("transcript-redo")?.click();
        else location.hash = "#/settings/listening";
      });
      actions.append(go);
      first = go;
    }
    dialog.classList.add("is-short");
    dialog.append(says, actions);
  } else {
    const set = element("fieldset", "voices-number");
    const legend = element("legend", "name", bw().number);
    const hint = element("p", "says", bw().numberHint);
    hint.id = "redo-voices-hint";
    set.setAttribute("aria-describedby", hint.id);
    const line = element("div", "voices-number-line");
    const group = element("div", "seg");
    const exact = element("input");
    Object.assign(exact, { type: "number", min: "5", max: "20", id: "redo-voices-exact", value: given > 4 ? String(given) : "5" });
    exact.setAttribute("aria-label", bw().exact);
    const note = element("p", "says", bw().note);
    note.setAttribute("role", "status");
    const radios = ["1", "2", "3", "4", "5+"].map((value) => {
      const label = element("label");
      const radio = element("input");
      Object.assign(radio, { type: "radio", name: "redo-voices-number", value, id: `redo-voices-${value}`, checked: value === "5+" ? given > 4 : String(given) === value });
      radio.addEventListener("change", () => said());
      label.append(radio, element("span", "", value === "5+" ? words.voices_more : value));
      group.append(label);
      return radio;
    });
    const chosen = () => radios.find((radio) => radio.checked);
    const wrong = element("p", "note warn");
    wrong.setAttribute("role", "alert");
    const said = () => {
      exact.classList.toggle("is-off", chosen()?.value !== "5+");
      note.textContent = chosen()?.value === "1" ? bw().one : bw().note;
      wrong.textContent = "";
    };
    line.append(group, exact);
    set.append(legend, line, hint);
    const engine = element("div", "models-row");
    const engineName = element("span", "name", bw().engine);
    engineName.id = "redo-voices-engine-title";
    const add = guidedButton("redo-voices-add", words.place_add_service, false);
    add.classList.add("small");
    const [cards] = placeCards({ job: "redo-voices", path: "redo-voices-engine", words, way: "here", locked: false, here: { state: "ready", model: "3D-Speaker CAM++" }, online: { state: "setup", button: add, locked: true } });
    engine.append(engineName, cards);
    const go = element("button", "button primary", bw().redo);
    go.type = "button";
    go.id = "redo-voices-do";
    go.addEventListener("click", async () => {
      const hint = chosen()?.value === "5+" ? Number(exact.value) : Number(chosen()?.value);
      if (!Number.isInteger(hint) || hint < 1 || hint > 20 || (chosen().value === "5+" && hint < 5)) {
        wrong.textContent = words.voices_exact_refused;
        exact.setAttribute("aria-invalid", "true");
        return exact.focus();
      }
      go.disabled = cancel.disabled = true;
      try {
        await window.__TAURI__.core.invoke("voices_given", { name, hint });
        close();
        readMakings();
      } catch (why) {
        wrong.textContent = fill(words.redo_not_done, why);
        go.disabled = cancel.disabled = false;
        go.focus();
      }
    });
    said();
    actions.append(cancel, go);
    dialog.append(set, engine, note, wrong, actions);
    first = chosen() ?? radios[1];
  }
  dialog.addEventListener("cancel", (event) => { event.preventDefault(); close(); });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  first.focus();
}

// 3. The names read in the transcript, one row a voice, in the question's own place. A row keeps its height once answered: nothing
// moves under the pointer, and « Annuler » stays where the answer was given.
const namesSettled = new Map();
const next0 = () => document.querySelector(".names-card .is-it")?.id;
function namesCard(session, names, given, said, words) {
  const name = nameOf(session);
  const region = element("section", "names-card");
  region.id = "voices-asked";
  region.dataset.made = String(makings?.voices_made[name] ?? 0);
  // Come while the page is read, they wait folded in the line that said they were sought: nothing moves before a press.
  const folded = names.state === "found" && names.arrived;
  const heard = names.proposals.length;
  const line = element("p", "", folded ? fill(bw().heard[heard === 1 ? 0 : 1], heard) : { searching: bw().searching, none: `${bw().nobody} ${bw().nobodyDo}`, failed: bw().failed, found: bw().who }[names.state]);
  line.id = "voices-line";
  line.setAttribute("role", "status");
  region.append(line);
  if (names.state !== "found" || folded) {
    region.classList.add("is-said");
    line.prepend(names.state === "searching" ? makingRing() : icon("users"));
    const does = element("button", "button secondary", folded ? bw().see : words.try_again);
    does.type = "button";
    does.id = folded ? "names-see" : "names-again";
    does.setAttribute("aria-describedby", line.id);
    if (folded) does.addEventListener("click", () => {
      window.__TAURI__.core.invoke("names_seen", { name });
      region.replaceWith(namesCard(session, { ...names, arrived: false }, given, said, words));
      document.getElementById(next0())?.focus();
    });
    if (folded || names.state === "failed") region.append(does);
    return region;
  }
  region.append(element("p", "hint", bw().whoHint));
  const list = element("ul", "name-rows");
  list.setAttribute("role", "list");
  const settled = namesSettled.get(name) ?? namesSettled.set(name, new Map()).get(name);
  const next = () => (list.querySelector(".name-row[data-state=open] .is-it") ?? list.querySelector(".name-row:last-child .name-undo"))?.id;
  for (let voice = 1; voice <= given; voice++) list.append(nameRow(session, names.proposals.find((one) => one.voice === voice), voice, said, words, settled, next));
  region.append(list);
  return region;
}
function nameRow(session, proposal, voice, said, words, settled, next) {
  const name = nameOf(session);
  const row = element("li", "name-row");
  const answered = settled.get(voice);
  row.dataset.state = answered ? answered.state : proposal ? "open" : "unheard";
  const mine = said.filter((s) => s.track === "remote" && (s.voice === String(voice) || (answered?.key && s.voice === answered.key)));
  const who = element("div", "name-who");
  const mark = element("i", "voice-mark");
  mark.dataset.shape = String((voice - 1) % 3);
  mark.setAttribute("aria-hidden", "true");
  const called = element("b", "who remote");
  called.append(mark, fill(bw().voice, voice));
  who.append(called, element("span", "says", fill(bw().lines[mine.length === 1 ? 0 : 1], mine.length)));
  row.append(who);
  if (!proposal) {
    row.append(element("p", "name-none says", bw().unheard));
    return row;
  }
  // The proof: the line that says the name, and the voice that answers it. Its time plays it.
  const proof = element("div", "name-proof");
  const [asks, answers] = [said[proposal.said], said[proposal.answer]];
  const time = element("button", "line-time", clock(asks.start));
  time.type = "button";
  time.setAttribute("aria-label", fill(bw().hear, clock(asks.start)));
  time.addEventListener("click", () => { if (player) { player.seek(asks.start); player.play(); } });
  const quote = element("blockquote");
  const first = element("p");
  const [before, after] = asks.text.split(proposal.name);
  first.append(element("span", "who local", words.here), " ", before, element("mark", "", proposal.name), after);
  const second = element("p");
  second.append(element("span", "who remote", fill(bw().voice, voice)), " ", answers.text);
  quote.append(first, second);
  proof.append(time, quote);
  row.append(proof);
  const does = element("form", "name-does");
  const settle = async (state, called, act) => {
    try {
      const kept = await act?.();
      settled.set(voice, { state, called, key: kept?.voice, was: kept?.was });
      row.replaceWith(nameRow(session, proposal, voice, said, words, settled, next));
      document.getElementById(next())?.focus();
      await refresh();
    } catch (why) {
      pageRefused(fill(bw().notNamed, why));
    }
  };
  if (answered) {
    const done = element("span", "name-done");
    done.setAttribute("role", "status");
    done.append(...(answered.state === "named" ? [icon("check"), element("b", "", answered.called)] : [bw().dropped]));
    const undo = small(`name-undo-${voice}`, bw().undo, "ghost");
    undo.classList.add("name-undo");
    undo.setAttribute("aria-label", fill(bw().undoFor, voice));
    undo.addEventListener("click", async () => {
      if (answered.key) await window.__TAURI__.core.invoke("voice_unnamed", { name, voice: answered.key, was: answered.was });
      settled.delete(voice);
      await refresh();
      document.getElementById(`name-is-${voice}`)?.focus();
    });
    does.append(done, undo);
  } else {
    const field = element("input");
    Object.assign(field, { type: "text", id: `name-field-${voice}`, value: proposal.name, maxLength: 60, autocomplete: "off" });
    field.setAttribute("aria-label", fill(bw().field, voice));
    const yes = small(`name-is-${voice}`, "", "secondary");
    yes.type = "submit";
    yes.classList.add("is-it");
    const word = element("span");
    yes.append(icon("check"), word);
    const typed = () => {
      const now = field.value.trim();
      word.textContent = now ? fill(bw().is, now) : bw().isNobody;
      waiting(yes, !now);
    };
    field.addEventListener("input", typed);
    typed();
    const no = iconButton("x", bw().drop, `name-no-${voice}`);
    no.addEventListener("click", () => settle("dropped"));
    does.addEventListener("submit", (event) => {
      event.preventDefault();
      const now = field.value.trim();
      if (now) settle("named", now, () => window.__TAURI__.core.invoke("voice_named", { name, track: "remote", start: mine[0].start, who: now }));
    });
    does.append(field, yes, tipped(no, bw().drop));
  }
  row.append(does);
  return row;
}

// 4. The player's speed, three native radios, kept for the next meeting; an export said by the window's toast (D120 4), « Afficher » on it.
const speedKept = () => { try { return Number(localStorage.getItem("d247-speed")) || 1; } catch { return 1; } };
let speed = Number(BOARD.speed) || speedKept();
function speedChoice(audio, words) {
  const set = element("div", "seg speeds");
  set.setAttribute("role", "radiogroup");
  set.setAttribute("aria-label", bw().speed);
  const run = () => { audio.defaultPlaybackRate = audio.playbackRate = speed; };
  for (const rate of [1, 1.5, 2]) {
    const label = element("label");
    const radio = element("input");
    Object.assign(radio, { type: "radio", name: "speed", value: String(rate), id: `speed-${rate * 10}`, checked: rate === speed });
    radio.addEventListener("change", () => {
      speed = rate;
      run();
      window.__TAURI__.core.invoke("settings_saved", { change: { speed } }).catch(() => {});
    });
    label.append(radio, element("span", "", `${new Intl.NumberFormat(words.locale).format(rate)}×`));
    set.append(label);
  }
  run();
  return set;
}
function exportSaid(name, to, words) {
  say(fill(words.export_done, to.split(/[\\/]/).pop()), { label: bw().show, act: () => window.__TAURI__.core.invoke("export_shown", { name, to }).catch((why) => pageRefused(why)) });
}

// 5. #1878: each line of the other sections, offered to the calendar when the shell reads one clear date in it; the same moment of
// the meeting naming the same day twice is one event, the action's.
function sectionDates(body, actions) {
  const lines = [];
  let section = 0;
  for (const node of body.children) {
    if (node.tagName === "H2") section += 1;
    if (section === 0 || section === actions || !["UL", "OL"].includes(node.tagName)) continue;
    [...node.children].forEach((item, row) => {
      const time = item.querySelector("time");
      const what = item.textContent.trim();
      lines.push({ who: null, what, when: what, second: time ? Number(time.dataset.second) : null, place: `s${section}-${row}` });
    });
  }
  return lines;
}
function datesOnce(mentioned, dates) {
  const seen = new Set();
  return dates.map((date, index) => {
    const { second } = mentioned[index];
    const event = `${date} ${second}`;
    if (!date || (second !== null && seen.has(event))) return null;
    seen.add(event);
    return date;
  });
}
