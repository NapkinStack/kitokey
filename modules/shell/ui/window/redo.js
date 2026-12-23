"use strict";
// A meeting's « Refaire… » (D225, PDR-0012 decisions 1 and 4; D218's screen 4): Settings' own two cards, the meeting's
// engine and its model chosen, « Par défaut » on the one Settings use. It acts and configures nothing (Apple HIG,
// Modality): no address, no key; « Ajouter un service… » opens Settings at the engine and comes back.

// What a step can be made by, from models_offered (`offered`): the choice of each place — null online while no service is
// set up —, Settings' own, and the place in use. The meeting's own first, unless it is gone, or a service while the
// meeting is confidential (D91, D60).
function redoChoices(offered, step) {
  const writing = step === "minutes";
  const auto = writing ? { provider: offered.auto_writing.provider, model: offered.auto_writing.model }
    : { engine: "whisper", model: offered.auto_hearing.model };
  const service = !writing && offered.service ? { engine: "service", provider: offered.service[0], model: offered.service[1] } : null;
  const settings = writing
    ? (offered.minutes_provider && offered.minutes_model ? { provider: offered.minutes_provider, model: offered.minutes_model } : auto)
    : offered.engine === "speechanalyzer" ? { engine: "speechanalyzer" }
    : offered.engine === "service" && service ? service : { engine: "whisper", model: offered.model };
  const usable = !offered.gone.some((one) => one.step === step) && !offered.unused.includes(step);
  const own = usable ? offered.chosen[step] ?? null : null;
  const placeOfChoice = (chosen) => ((writing ? chosen.provider === auto.provider : chosen.engine !== "service") ? "here" : "online");
  const first = (place, ...rest) => [own, settings, ...rest].find((chosen) => chosen && placeOfChoice(chosen) === place) ?? null;
  return { picks: { here: first("here", auto), online: first("online", service) }, settings, usual: placeOfChoice(settings), way: placeOfChoice(own ?? settings) };
}

// The models a place offers for a step, asked as « Changer de modèle » is pressed: { cards, others, id, said }, `others`
// the ids of a list. On this computer, a model not downloaded yet is shown and not chosen: Settings download it.
async function redoModels(words, offered, step, place, chosen) {
  const invoke = window.__TAURI__.core.invoke;
  if (step === "minutes") {
    const shown = await invoke("minutes_shown");
    const { cards, others } = await minutesOffered(shown, place, chosen.provider);
    return { cards: cards.map((model) => ({ ...model, locked: place === "here" && !model.here && model.id !== chosen.model })), others, used: chosen.model };
  }
  if (place === "here") {
    return { cards: [], others: [...offered.whisper, ...(offered.apple ? ["speechanalyzer"] : [])], used: chosen.model ?? chosen.engine, said: (id) => hearingSaid(words, id) };
  }
  const services = await invoke("services_offered", { name: offered.name });
  return { cards: [], others: services.find((service) => service.address === chosen.provider)?.models ?? [chosen.model], used: chosen.model };
}

// This computer's hearing model as people say it: Apple's, or a Whisper file.
function hearingSaid(words, id) {
  return id === "speechanalyzer" ? words.engine_apple : spoken(id);
}

// « Ajouter un service… » pressed: the meeting and the step to come back to, kept until a service is saved or Settings
// are left another way. `saved`: the way back asked, the dialog to open again. `due`: an address of its way asked, not
// drawn yet.
let redoAwaits = null;
// The dialog opened again by that way back: the service just added is checked, over the meeting's own choice.
let redoAdded = false;

// A service saved in Settings: back to the meeting « Ajouter un service… » was pressed in, if one was.
function redoBack(step) {
  if (redoAwaits?.step !== step) return;
  redoAwaits.saved = true;
  location.hash = `#/meeting/${encodeURIComponent(redoAwaits.name)}`;
}

// An address asked: Settings at the engine, its service's form open; any other but the meeting's own way back, forgotten.
function redoOnTheWay() {
  if (redoAwaits === null) return;
  redoAwaits.due = true;
  if (redoAwaits.saved) return;
  if (location.hash === "#/settings/listening") guided[redoAwaits.step].chosen.way = "online";
  else redoAwaits = null;
}

// The page of that address drawn, by whichever drawing came last, once: the form's first field, or the dialog opened
// again from the card's own button.
function redoArrived() {
  if (!redoAwaits?.due) return;
  redoAwaits.due = false;
  if (!redoAwaits.saved) return document.getElementById(`${redoAwaits.step}-service`)?.focus();
  const { name, step } = redoAwaits;
  redoAwaits = null;
  const again = document.getElementById(step === "minutes" ? "minutes-redo" : "transcript-redo");
  if (!again || document.getElementById("meeting").dataset.name !== name) return;
  again.focus();
  redoAdded = true;
  again.click();
  redoAdded = false;
}

async function redoDialog(session, words, step, corrected = false) {
  const back = document.activeElement;
  const added = redoAdded;
  const name = nameOf(session);
  // Not read: said in the page's banner, and no dialog opens.
  pageRefused("");
  const offered = await window.__TAURI__.core.invoke("models_offered", { name }).catch((why) => {
    pageRefused(fill(words.models_not_read, why));
    return null;
  });
  if (!offered) return;
  const writing = step === "minutes";
  offered.name = name;
  const { picks, settings, usual, way: used } = redoChoices(offered, step);
  let way = added && picks.online ? "online" : used;
  const title = writing ? words.redo_title : words.redo_transcript_title;
  const dialog = element("dialog", "dialog redo-dialog");
  const heading = element("h2", "", title);
  heading.id = "redo-dialog-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const engine = element("div", "models-row");
  const engineName = element("span", "name", writing ? words.engine_write : words.engine_transcribe);
  engineName.id = "redo-engine-title";
  const note = element("p", "says", writing ? words.redo_note : words.redo_transcript_note);
  note.id = "redo-dialog-note";
  // The summary's formats, the default chosen, for this making alone (D130).
  const [formatRow, formatChosen] = writing ? formatPick(words) : [null, () => null];
  const notes = writing ? [formatRow, note] : [note];
  // Made again, the transcript alone: the summary there is kept, said so (the decider, 2026-11-18, D113).
  if (!writing && session.minutes) {
    const kept = element("p", "says", words.redo_keeps_minutes);
    kept.id = "redo-dialog-keeps-minutes";
    notes.push(kept);
  }
  // What the meeting chose and cannot be made by now — gone, or a service while confidential —, and Settings not
  // read: said, « Par défaut » checked in its place, never silently another (D91).
  const models = element("p", "note warn");
  models.id = "redo-dialog-models-said";
  models.textContent = [
    offered.unreadable ?? "",
    ...offered.gone.filter((one) => one.step === step).map((one) => standInSaid(words, one)),
    offered.unused.includes(step) ? words.models_unused_confidential : "",
  ].filter(Boolean).join(" ");
  models.hidden = models.textContent === "";
  notes.push(models);
  // Made again, the transcript is another file: a person's corrections are not in it, said before it starts (ADR-0014).
  if (!writing && corrected) {
    const lost = element("p", "note warn", words.redo_loses_corrections);
    lost.id = "redo-dialog-loses-corrections";
    notes.push(lost);
  }
  const wrong = element("p", "note warn");
  wrong.id = "redo-dialog-wrong";
  wrong.setAttribute("role", "status");
  wrong.hidden = true;
  const close = () => {
    dialog.close();
    dialog.remove();
    if (back instanceof HTMLElement && back.isConnected) back.focus();
  };
  // Each place's model, and its « Changer de modèle »: what it answers is this making's, kept as « Refaire » is pressed.
  const change = (place) => {
    const button = guidedButton(`redo-${place}-change`, words.place_change, false);
    button.setAttribute("aria-haspopup", "dialog");
    button.classList.add("small");
    button.addEventListener("click", async () => {
      wrong.hidden = true;
      waiting(button, true);
      const models = await redoModels(words, offered, step, place, picks[place]).catch((why) => {
        wrong.textContent = why;
        wrong.hidden = false;
        return null;
      });
      waiting(button, false);
      if (models === null || !button.isConnected) return;
      const model = await chooseModel(words, { ...models, title: writing ? words.model_choice_title : words.model_state });
      if (model === null) return;
      picks[place] = model === "speechanalyzer" ? { engine: model } : writing || place === "online" ? { ...picks[place], model } : { engine: "whisper", model };
      way = place;
      draw();
      document.getElementById(button.id).focus();
    });
    return button;
  };
  const add = guidedButton("redo-add-service", words.place_add_service, false);
  add.classList.add("small");
  add.addEventListener("click", () => {
    close();
    redoAwaits = { name, step, saved: false };
    location.hash = "#/settings/listening";
  });
  // This computer's models to hear with, more than the one in use: else nothing to change.
  const hearings = [...offered.whisper, ...(offered.apple ? ["speechanalyzer"] : [])];
  const draw = () => {
    const { here, online } = picks;
    const auto = writing ? offered.auto_writing : offered.auto_hearing;
    const heard = here.model ?? here.engine;
    const ready = writing ? makings.llm_files.includes(here.model) : hearings.includes(heard);
    const onlineCard = online ? { state: "ready", model: modelSaid(online.model), button: change("online"),
      leaves: !(writing && (online.provider !== offered.minutes_provider || offered.minutes_local)) }
      : offered.confidential ? { says: words.place_confidential, locked: true } : { state: "setup", button: add, locked: true };
    const [cards, ...radios] = placeCards({
      job: writing ? "write" : "transcribe", path: "redo-engine", words, way, usual, locked: false,
      here: { state: ready ? "ready" : "download", bytes: writing ? offered.minutes_here.find((model) => model.id === here.model)?.bytes : null, model: writing ? modelSaid(here.model) : hearingSaid(words, heard),
        button: writing || hearings.some((id) => id !== heard) ? change("here") : null },
      online: onlineCard,
    });
    cards.id = "redo-engine-cards";
    for (const radio of radios) radio?.addEventListener("change", () => { way = radio.value; });
    engine.replaceChildren(engineName, cards);
  };
  draw();
  const cancel = element("button", "button secondary", words.send_cancel);
  cancel.type = "button";
  cancel.id = "redo-dialog-cancel";
  cancel.addEventListener("click", close);
  const go = element("button", "button primary", title);
  go.type = "button";
  go.id = "redo-dialog-do";
  go.addEventListener("click", async () => {
    // Asked, the dialog stays until the shell answers: a refusal is said in it, never in a dialog gone.
    go.disabled = cancel.disabled = true;
    try {
      const own = { transcription: offered.chosen.transcription ?? null, minutes: offered.chosen.minutes ?? null };
      // Settings' own choice is no choice of the meeting's: it follows them.
      const chosen = { ...own, [step]: modelValue(step, picks[way]) === modelValue(step, settings) ? null : picks[way] };
      if (JSON.stringify(chosen) !== JSON.stringify(own)) {
        await window.__TAURI__.core.invoke("meeting_models_chosen", { name, chosen });
        // The page's lists, still drawn, share this object: they keep this choice too, until the page is read anew.
        if (pageOffered?.name === name) Object.assign(pageOffered, { own: chosen, asked: null });
      }
      await (writing
        ? window.__TAURI__.core.invoke("minutes_redo", { name, provider: null, model: null, format: formatChosen() })
        : window.__TAURI__.core.invoke("transcript_redo_own", { name }));
      close();
      readMakings();
    } catch (why) {
      wrong.textContent = fill(words.redo_not_done, why);
      wrong.hidden = false;
      go.disabled = cancel.disabled = false;
      go.focus();
    }
  });
  const actions = element("div", "actions");
  actions.append(cancel, go);
  dialog.append(heading, engine, ...notes, wrong, actions);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    if (!go.disabled) close();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  engine.querySelector("input[type=radio]:checked").focus();
}

