"use strict";
// A name refused while its field stays open, until the page is left.
let nameRefused = null;
// What the service's button last said, and whether it is still asking: Settings are drawn anew under
// it by a model come or the window coming back, the answer still to arrive (D72).
let serviceAnswer = null;

// A sentence in the pane, until the next address.
function paneSays(sentence) {
  const said = document.getElementById("pane-said");
  said.textContent = sentence;
  said.hidden = false;
}

// The meeting's heading (D70): clicked, a field. Enter or leaving it keeps what is typed, emptied
// its minutes' title or its date comes back; Escape leaves it as it was.
function meetingName(session, words) {
  const heading_ = element("h1");
  const button = element("button", "rename", session.title ?? heading(session, words));
  button.type = "button";
  button.id = "rename";
  button.title = words.rename_meeting;
  // Its description the gesture, never the name said twice to a screen reader (accname 1.2 §4.3.2: aria-description
  // before title).
  button.setAttribute("aria-description", words.rename_meeting);
  button.addEventListener("click", () => nameField(heading_, button, session, words, session.title ?? ""));
  heading_.append(button);
  return heading_;
}

function nameField(heading_, button, session, words, typed, refused = "", focused = true) {
  const field = element("input", "naming");
  field.type = "text";
  field.id = "naming";
  field.maxLength = 80;
  field.value = typed;
  field.placeholder = words.name_meeting;
  field.setAttribute("aria-label", words.name_meeting);
  const said = element("p", "says");
  said.id = "naming-said";
  said.setAttribute("role", "status");
  said.textContent = refused;
  said.hidden = refused === "";
  let done = false;
  const leave = () => {
    done = true;
    nameRefused = null;
    said.remove();
    field.replaceWith(button);
    heading_.style.flex = heading_.style.minHeight = "";
  };
  const keep = async () => {
    if (done) return;
    if (field.value.trim() === (session.title ?? "")) return leave();
    done = true;
    // Being saved, no longer being typed: a reading of the page meanwhile does not open it again.
    field.dataset.saving = "";
    // An earlier refusal is no longer the last word, nor a sentence for the next address.
    nameRefused = null;
    const asked = location.hash;
    try {
      await window.__TAURI__.core.invoke("title_saved", { name: nameOf(session), title: field.value });
      button.textContent = field.value.trim() || heading(session, words);
      // Named by the user: Kitokey's guess no longer names it, its mark goes with it (D127).
      if (field.value.trim()) heading_.parentElement?.querySelector(".on .guessed")?.remove();
      leave();
      await refresh();
    } catch (why) {
      done = false;
      delete field.dataset.saving;
      // Its page left or drawn anew meanwhile: said where it stays, never to no one.
      if (!field.isConnected || location.hash !== asked) return paneSays(fill(words.name_not_saved, why));
      said.textContent = fill(words.name_not_saved, why);
      said.hidden = false;
      // The page left next, by the click that took the focus from here: the pane says it then.
      nameRefused = said.textContent;
    }
  };
  field.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      keep().then(() => document.getElementById("rename")?.focus());
    } else if (event.key === "Escape") {
      event.preventDefault();
      leave();
      button.focus();
    }
  });
  // Another window come forward leaves the field where it was: only a click or a tab elsewhere keeps it.
  field.addEventListener("blur", () => {
    if (document.activeElement !== field) keep();
  });
  // The field takes the name's place and no more (#1418): on the name's line, as high as the name was, widened only
  // into that line's free room — never a line of its own that pushes the length and weight, then the page, down while
  // it is open and back up as it closes, under a pointer already on its way to the next target.
  const box = heading_.getBoundingClientRect();
  if (box.width > 0) {
    heading_.style.flex = `1 1 ${box.width}px`;
    heading_.style.minHeight = `${box.height}px`;
  }
  button.replaceWith(field);
  heading_.after(said);
  if (!focused) return;
  field.focus();
  field.select();
}

// The settings' page: each change saved at once; nothing offered over a file that cannot be read.
function choice(name, value, [label, says], checked, disabled) {
  const option = element("label", "choice");
  const input = element("input");
  input.type = "radio";
  input.name = name;
  input.value = value;
  // Its own id, from what it chooses — never its place —: found again once drawn anew (D101).
  input.id = `${name}-${value}`;
  input.checked = checked;
  input.disabled = disabled;
  const text = element("span", "said");
  text.append(element("span", "name", label), element("span", "says", says));
  option.append(input, text);
  return option;
}

// Who writes the minutes: Kitokey's own engine on this computer (D219), an online service, or the user's
// own address; a key goes to the system's keyring, and the page never receives one back.
let testing = false;
// Settings' « Avancé » unfolded: kept while Settings are drawn again, as a choice there redraws them.
let generalAdvanced = false;
// « Modèles à télécharger » unfolded by the user, kept over the page's drawings (#782).
let offeredOpen = false;
// The list read again at this opening of Settings was refused: said until Settings close (D221).
let listRefused = false;
// The form adding a destination unfolded (D110): folded at first, no address asked in the common
// case (E5); kept while Settings are drawn again, as a destination added redraws them.
let destinationOpen = false;
// Each guided path's own (D95), the summary's and the transcription's: « Avancé » unfolded, kept
// while Settings are drawn again; each service's last answer to « Vérifier la clé », by its place
// in the list — what it refused, or the models it listed —, and where and which service chosen,
// not yet saved: kept while Settings are drawn again by a model come or the window's width, until
// the user acts (ux.md: an error stays until corrected). Another address forgets these two.
const guided = {};
for (const path of ["minutes", "transcription"]) guided[path] = { advanced: null, answers: new Map(), chosen: {} };

// The guided path's pieces (D95), the same for the transcription and the summary.
function guidedField(id, text, type, value, locked) {
  const wrap = element("label", "field");
  wrap.htmlFor = id;
  const input = element("input");
  input.id = id;
  input.type = type;
  input.value = value || "";
  input.defaultValue = input.value;
  input.disabled = locked;
  wrap.append(element("span", "name", text), input);
  return [wrap, input];
}

function guidedList(id, text, locked) {
  const wrap = element("label", "field");
  wrap.htmlFor = id;
  const pick = element("select");
  pick.id = id;
  pick.disabled = locked;
  wrap.append(element("span", "name", text), pick);
  return [wrap, pick];
}

function guidedOption(pick, value, text) {
  const one = element("option", "", text);
  one.value = value;
  pick.append(one);
}

function guidedButton(id, text, primary, locked) {
  const one = element("button", primary ? "button primary" : "button secondary", text);
  one.type = "button";
  one.id = id;
  one.disabled = locked;
  return one;
}

// First: on this computer, or a service — one choice, named by the step's title; the way chosen
// kept as the path's own. `way` is the one shown checked.
function guidedWhere(path, words, way, locked) {
  const group = element("div", "choices");
  group.id = `${path}-where`;
  group.setAttribute("role", "radiogroup");
  group.setAttribute("aria-labelledby", `${path}-title`);
  const here = choice(`${path}-where`, "here", [words.welcome_on_this_computer, ""], way === "here", locked);
  const away = choice(`${path}-where`, "online", [words.where_service, ""], way === "online", locked);
  here.querySelector("input").id = `${path}-here`;
  away.querySelector("input").id = `${path}-online`;
  group.append(here, away);
  return [group, here.querySelector("input"), away.querySelector("input")];
}

// D149: Auto, on this computer or a service — one choice among three, as v5 draws listening: a segmented control
// (`.seg`) of native radios, the group and the arrow keys theirs (WAI-ARIA APG, Radio Group); the chosen one checked.
function guidedSeg(path, words, way, locked) {
  const group = element("div", "seg");
  group.id = `${path}-where`;
  group.setAttribute("role", "radiogroup");
  group.setAttribute("aria-labelledby", `${path}-title`);
  const radios = [["auto", words.engine_auto], ["here", words.engine_here], ["online", words.engine_online_kind]].map(([value, text]) => {
    const label = element("label");
    const radio = element("input");
    radio.type = "radio";
    radio.name = `${path}-where`;
    radio.value = value;
    radio.id = `${path}-${value}`;
    radio.checked = way === value;
    radio.disabled = locked;
    label.append(radio, icon("check"), element("span", "", text));
    group.append(label);
    return radio;
  });
  return [group, ...radios];
}

// D149 (#1592): the native radios check as an arrow moves the focus, and Auto saved clears the job's engine (main.rs),
// so an arrow only passing through Auto saves nothing: Auto is saved when chosen by a click, by Space or Enter, or
// when the focus leaves the choice with Auto still checked — what the page shows is then what is saved (WAI-ARIA
// APG, Radio Group: the selection follows the focus only where that costs nothing; macOS's segmented control and
// GNOME's toggle buttons choose on Space). Returns Auto's change handler; `chosen` keeps Auto shown over a drawing.
function autoSaved(group, autoRadio, chosen, commit) {
  let arrowed = false;
  let waiting = chosen.way === "auto";
  const save = () => {
    waiting = false;
    delete chosen.way;
    commit();
  };
  group.addEventListener("pointerdown", () => (arrowed = false));
  group.addEventListener("keydown", (event) => {
    arrowed = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key);
    if ((event.key === " " || event.key === "Enter") && waiting && event.target === autoRadio) {
      event.preventDefault();
      save();
    }
  });
  // After the radio's own handler: the arrow that checked it is spent.
  group.addEventListener("change", (event) => {
    if (event.target !== autoRadio) waiting = false;
    arrowed = false;
  });
  group.addEventListener("focusout", (event) => {
    if (waiting && autoRadio.checked && !group.contains(event.relatedTarget)) save();
  });
  return () => {
    if (!arrowed) return save();
    waiting = true;
    chosen.way = "auto";
  };
}

// D149: the meetings' language behind its own disclosure, its value in its button (GNOME's AdwExpanderRow), apart
// from « Avancé »; kept unfolded over the page's drawings as the user leaves it. `row`: its label and its list.
let languageOpen = false;
function languageFolded(words, row, pick) {
  const toggle = element("button", "disclose-advanced");
  toggle.type = "button";
  toggle.id = "meetings-language-toggle";
  toggle.setAttribute("aria-controls", "meetings-language-panel");
  toggle.append(icon("chevron-right"), element("span", "", `${words.meetings_language} · ${pick.selectedOptions[0]?.textContent ?? ""}`));
  const panel = element("div", "fields");
  panel.id = "meetings-language-panel";
  panel.append(row);
  const unfold = (now) => {
    languageOpen = now;
    toggle.setAttribute("aria-expanded", String(now));
    toggle.firstChild.replaceWith(icon(now ? "chevron-down" : "chevron-right"));
    panel.hidden = !now;
  };
  toggle.addEventListener("click", () => unfold(!languageOpen));
  unfold(languageOpen);
  return [toggle, panel];
}

// « Vérifier la clé »: the service's models asked with the key typed — or the one kept —, its
// answer kept as the path's own, said on the page as it is now: drawn again meanwhile, or another
// service chosen, the page says its own.
// `keyFor()`: what the key field is for now — the service chosen, or under « Avancé » an address on
// another host (`keyFor`'s `host:…`). Returns the key typed for one of them, and what to call when the
// address changes.
function guidedKeyTested(path, words, locked, { servicePick, key, keyTest, keySaid, modelsPick }, ask, shownSaved, keyFor) {
  // A key typed and not yet saved: kept across a drawing for what it was typed for, as the model chosen
  // with it — in the page's memory alone, never written nor logged, forgotten with the choices at
  // another address (#948). A key leaves only for the host it was typed for: another service or
  // another host shows its own, or none (#964; OWASP ASVS, a secret sent to its recipient alone).
  const keys = () => guided[path].chosen.keys ?? {};
  const shown = () => {
    key.value = keys()[keyFor()] ?? "";
  };
  shown();
  key.addEventListener("input", () => {
    guided[path].chosen.keys = { ...keys(), [keyFor()]: key.value };
  });
  servicePick.addEventListener("change", shown);
  const typed = (id) => (id === keyFor() ? key.value : keys()[id]) || null;
  // Saved: no longer needed in the page; the field says a key is kept (#964).
  const forget = (id) => {
    const { [id]: _, ...rest } = keys();
    guided[path].chosen.keys = rest;
  };
  keyTest.addEventListener("click", async () => {
    waiting(keyTest, true);
    keySaid.textContent = words.testing;
    const asked = servicePick.value;
    let models = null;
    let said = "";
    try {
      models = await ask(asked, typed(`service:${asked}`));
    } catch (why) {
      said = why;
    }
    guided[path].answers.set(asked, { said, models });
    const now = document.getElementById(`${path}-service`);
    if (now !== servicePick) return now?.dispatchEvent(new Event("change"));
    waiting(keyTest, false);
    if (servicePick.value !== asked) return;
    shownSaved();
    if (models !== null) modelsPick.focus();
  });
  return { shown, typed, forget };
}

// What a key is kept for: the service chosen, or an address of one's own on another host (#964).
function keyHost(address) {
  try {
    return new URL(address).host;
  } catch {
    return address;
  }
}
function keyFor(address, serviceAddress, index) {
  const own = address.trim();
  return own && keyHost(own) !== keyHost(serviceAddress) ? `host:${keyHost(own)}` : `service:${index}`;
}

// « Avancé », folded unless the path keeps it unfolded or `own` is saved: what it holds hidden.
function guidedAdvanced(path, words, own, contents) {
  const toggle = element("button", "disclose-advanced");
  toggle.type = "button";
  toggle.id = `${path}-advanced`;
  toggle.setAttribute("aria-controls", `${path}-advanced-panel`);
  toggle.append(icon("chevron-right"), element("span", "", words.advanced_title));
  const panel = element("div", "fields");
  panel.id = `${path}-advanced-panel`;
  panel.append(...contents);
  const unfold = (now) => {
    guided[path].advanced = now;
    toggle.setAttribute("aria-expanded", String(now));
    toggle.firstChild.replaceWith(icon(now ? "chevron-down" : "chevron-right"));
    panel.hidden = !now;
  };
  toggle.addEventListener("click", () => unfold(!guided[path].advanced));
  // Folded or unfolded by the user, kept across a drawing; else unfolded when what is saved is of its own (#948).
  unfold(guided[path].advanced ?? own);
  return [toggle, panel];
}

// A model chosen in a list that waits for « Enregistrer », not yet saved: kept across a drawing, as the
// way and the service above it are — Settings are drawn anew from what is saved whenever another
// control is (#948). `key`: which list of the step, read as it changes; else the one saved.
function chosenKept(path, list, key, saved) {
  const values = [...list.options].map((option) => option.value);
  const pending = guided[path].chosen.models?.[key];
  const kept = values.includes(pending) ? pending : values.includes(saved) ? saved : null;
  if (kept !== null) list.value = kept;
}
function chosenKeeps(path, list, key) {
  list.addEventListener("change", () => {
    guided[path].chosen.models = { ...guided[path].chosen.models, [key()]: list.value };
  });
}

function minutesRow(minutes, words, locked, engines = null, services = [], autoChosen = null) {
  const box = element("div", "step");
  const title = element("span", "name", words.minutes_step);
  title.id = "minutes-title";
  const online = minutes.online.findIndex((service) => service.address === minutes.provider);
  const savedHere = !!minutes.provider && minutes.provider === minutes.llm_provider;
  const own = !!minutes.provider && !savedHere && online < 0;
  // First (D95): on this computer, or a service — one choice; an address of one's own under « Avancé ». With the engines
  // read (D149, v5's p-settings): one row of three engine cards, Auto first — Auto chosen is saved at once, the others
  // show their setup, saved by its « Enregistrer »; else the two ways as before.
  const savedWay = savedHere ? "here" : minutes.provider ? "online" : engines ? "auto" : null;
  let way, autoRadio = null, hereRadio, awayRadio;
  if (engines) {
    const cards = engineCards({ job: "write", offered: engines, words, scope: "first", services });
    way = cards.box;
    way.id = "engine-cards-write";
    [autoRadio, hereRadio, awayRadio] = [...way.querySelectorAll("input[type=radio]")];
    for (const [radio, value] of [[autoRadio, "auto"], [hereRadio, "here"], [awayRadio, "online"]]) {
      radio.value = value;
      radio.id = `minutes-${value}`;
      radio.name = "settings-engine-write";
      radio.checked = (guided.minutes.chosen.way ?? savedWay) === value;
      radio.disabled = locked;
    }
    way.querySelectorAll(".engine-card summary").forEach((summary, at) => (summary.id = `engine-write-${at}-details`));
  } else {
    [way, hereRadio, awayRadio] = guidedWhere("minutes", words, guided.minutes.chosen.way ?? savedWay, locked);
  }
  // Auto chosen: what it uses today, by where, never by its model (D149; D145: an id behind « Détails »).
  const today = element("p", "says");
  today.id = "minutes-today";
  today.textContent = words.engine_auto_today;
  const where = element("p", "status");
  where.id = "minutes-status";
  const fields = element("div", "fields");
  const field = (id, text, type, value) => guidedField(id, text, type, value, locked);
  const listed = (id, text) => guidedList(id, text, locked);
  const option = guidedOption;
  const button = (id, text, primary) => guidedButton(id, text, primary, locked);
  // Saved or not, the page is drawn again from what the shell holds; a failure stays said.
  const save = async (provider, model, key, keyId) => {
    let failed = null;
    try {
      const notKept = await settingsSaved(() => window.__TAURI__.core.invoke("minutes_saved", { provider, model, key }));
      if (notKept !== null) failed = fill(words.key_not_kept, notKept);
    } catch (why) {
      failed = fill(words.not_saved, why);
    }
    if (failed === null && keyId) keyed.forget(keyId);
    notSaved = failed;
    await refresh();
  };
  // Chosen, not yet saved: who writes them meanwhile is said — going through a list, with the
  // keyboard's arrows too, never changes who does (D25).
  const unsaved = element("p", "says");
  unsaved.id = "minutes-unsaved";
  unsaved.textContent = minutes.provider && minutes.model ? fill(words.minutes_unsaved, modelSaid(minutes.model)) : words.minutes_unsaved_none;
  unsaved.hidden = true;
  // On this computer: Kitokey's own engine, saved by name — no other engine of this computer is looked for (D219).
  const hereSave = button("minutes-save", words.save, false);
  hereSave.addEventListener("click", () => save(minutes.llm_provider, minutes.llm_model, null));
  // A service: named, its key tested at once — its models asked with it —, then one of them (D95).
  const [serviceWrap, servicePick] = listed("minutes-service", words.service_name);
  minutes.online.forEach((service, index) => option(servicePick, String(index), service.name));
  servicePick.value = guided.minutes.chosen.service ?? String(Math.max(online, 0));
  serviceMarked(servicePick, () => minutes.online[Number(servicePick.value)]?.name);
  const [keyWrap, key] = field("minutes-key", words.key, "password", "");
  key.autocomplete = "off";
  const keyTest = button("minutes-key-test", words.key_test, false);
  const keySaid = element("p", "says");
  keySaid.id = "minutes-key-said";
  keySaid.setAttribute("role", "status");
  const [modelsWrap, modelsPick] = listed("minutes-models", words.model_name);
  const onlineSave = button("minutes-online-save", words.save, true);
  const service = () => minutes.online[Number(servicePick.value)];
  chosenKeeps("minutes", modelsPick, () => servicePick.value);
  // One « Enregistrer » at a time, as the transcription's (#860): the service's, « Avancé » folded;
  // unfolded, its own (#968).
  let listedShown = false;
  const paintSave = () => {
    onlineSave.hidden = !listedShown || (guided.minutes.advanced ?? own);
  };
  // The models listed with its key, the one saved chosen.
  const shownListed = (models) => {
    modelsPick.replaceChildren();
    for (const id of models) option(modelsPick, id, modelSaid(id));
    chosenKept("minutes", modelsPick, servicePick.value, minutes.model);
    modelsWrap.hidden = models.length === 0;
    listedShown = models.length > 0;
    paintSave();
  };
  // This service's last answer, said again; else the model saved with it — the others come with its key.
  const shownSaved = () => {
    const saved = online >= 0 && Number(servicePick.value) === online && minutes.model;
    key.placeholder = saved && minutes.key_kept ? words.key_kept : "";
    const answer = guided.minutes.answers.get(servicePick.value);
    keySaid.textContent = answer?.said ?? "";
    if (answer?.models) return shownListed(answer.models);
    modelsPick.replaceChildren();
    if (saved) option(modelsPick, minutes.model, modelSaid(minutes.model));
    modelsWrap.hidden = !saved;
    listedShown = !!saved;
    paintSave();
  };
  shownSaved();
  servicePick.addEventListener("change", () => {
    guided.minutes.chosen.service = servicePick.value;
    shownSaved();
    address.placeholder = service().address;
  });
  // « Avancé »: an address of one's own, OpenAI's way of asking, its model named by hand.
  const [addressWrap, address] = field("minutes-address", words.address, "url", own ? minutes.provider : "");
  const [modelWrap, model] = field("minutes-model", words.model_name, "text", own ? minutes.model : "");
  const ownSave = button("minutes-own-save", words.save, false);
  // Its address left empty: the service chosen above, with a model it does not list — a new release,
  // an id of its own — named by hand.
  address.placeholder = service().address;
  // « Avancé » folded, its address is not what the key is typed for: the service's is (#963).
  const keyNow = () => keyFor((guided.minutes.advanced ?? own) ? address.value : "", service().address, servicePick.value);
  const keyed = guidedKeyTested("minutes", words, locked, { servicePick, key, keyTest, keySaid, modelsPick },
    (index, typed) => window.__TAURI__.core.invoke("minutes_models", { provider: minutes.online[Number(index)].address, key: typed }), shownSaved, keyNow);
  address.addEventListener("input", keyed.shown);
  const serviceKeyId = () => `service:${servicePick.value}`;
  onlineSave.addEventListener("click", () => save(service().address, modelsPick.value, keyed.typed(serviceKeyId()), serviceKeyId()));
  ownSave.addEventListener("click", () => save(address.value.trim() || service().address, model.value, keyed.typed(keyNow()), keyNow()));
  const [toggle, advanced] = guidedAdvanced("minutes", words, own, [addressWrap, modelWrap, ownSave]);
  toggle.addEventListener("click", () => {
    paintSave();
    keyed.shown();
  });
  const away = element("div", "fields");
  away.id = "minutes-away";
  away.append(serviceWrap, keyWrap, keyTest, keySaid, modelsWrap, onlineSave, toggle, advanced);
  const here = element("div", "fields");
  here.id = "minutes-on-computer";
  // Its model not here yet: said so, with where it is downloaded; nothing to save.
  if (minutes.llm_here) here.append(element("p", "says", words.offered_llm_good), hereSave);
  else here.append(element("p", "says", words.engine_not_here));
  const draw = () => {
    const isHere = hereRadio.checked;
    const isAway = awayRadio.checked;
    here.hidden = !isHere;
    away.hidden = !isAway;
    today.hidden = !autoRadio?.checked;
    unsaved.hidden = !(isHere && minutes.llm_here && !savedHere);
    // Where the text goes, as saved: here, nothing leaves; else the service's host.
    where.textContent = "";
    where.className = "status";
    if (savedHere || (own && minutes.provider_local)) {
      where.className = "status here";
      where.textContent = words.on_this_computer;
    } else if (minutes.provider) {
      let host = minutes.provider;
      try {
        host = new URL(minutes.provider).host;
      } catch {}
      where.className = "status online";
      where.replaceChildren(words.where_online, element("code", "tag", host));
    }
  };
  for (const radio of [hereRadio, awayRadio]) {
    radio.addEventListener("change", () => {
      guided.minutes.chosen.way = radio.value;
      draw();
    });
  }
  if (autoRadio) {
    const autoChanged = autoSaved(way, autoRadio, guided.minutes.chosen, () => autoChosen?.("write"));
    autoRadio.addEventListener("change", () => {
      draw();
      autoChanged();
    });
  }
  draw();
  fields.append(here, away);
  box.append(title, way, today, where);
  box.append(fields, unsaved);
  // Tester: the choice saved, asked whether it answers — one sentence of Kitokey's, said first.
  // One test at a time, the page drawn again meanwhile or not. Kitokey's own engine is checked ready at
  // each start: nothing to test (D143).
  if (minutes.provider && minutes.model && !savedHere) {
    const test = element("div", "row");
    const button = element("button", "button secondary", words.test);
    button.type = "button";
    button.id = "minutes-test";
    button.disabled = locked || testing;
    const tested = element("p", "says");
    tested.id = "minutes-tested";
    tested.setAttribute("aria-live", "polite");
    let host = minutes.provider;
    try {
      host = new URL(minutes.provider).host;
    } catch {}
    tested.textContent = testing ? words.testing : minutes.provider_local ? words.test_sends_here : fill(words.test_sends, host);
    button.dataset.locked = String(locked);
    button.addEventListener("click", async () => {
      testing = true;
      waiting(button, true);
      tested.textContent = words.testing;
      let said;
      try {
        await window.__TAURI__.core.invoke("minutes_tested");
        said = words.test_answered;
      } catch (why) {
        said = why;
      }
      testing = false;
      // Said on the page as it is now: it may have been drawn again meanwhile.
      const now = document.getElementById("minutes-tested");
      if (now) now.textContent = said;
      const again = document.getElementById("minutes-test");
      if (again) {
        waiting(again, false);
        again.disabled = again.dataset.locked === "true";
      }
    });
    test.append(button, tested);
    box.append(test);
  }
  return box;
}

// A Whisper model's file named as people say it: `ggml-large-v3-turbo-q8_0.bin` is Whisper large
// v3 turbo. A file of another kind, or outside Kitokey's folder, keeps its own name.
// A provider's model named as people say it: `anthropic/claude-sonnet` is Claude Sonnet; its
// version and size stay as written (`mistral:7b` is Mistral 7b).
function modelSaid(model) {
  // What people say of a model: the last part of its id, without what only machines read — a
  // file's extension, a tag "latest", a date of release, a quantisation (q4_K_M, fp16, qat…).
  let name = model.split("/").filter(Boolean).pop() ?? model;
  name = name.replace(/\.(gguf|bin)$/i, "").replace(/:latest$/i, "");
  name = name.replace(/[-_:.](?:i?q\d(?:_[a-z0-9]+)*|b?fp?16|fp?32|int[48])$/i, "");
  name = name.replace(/[-_:](?:\d{8}|\d{4}-\d{2}-\d{2}|\d{2}-\d{4})$/, "");
  const machine = /^(?:i?q\d(?:_[a-z0-9]+)*|b?fp?16|fp?32|int[48]|qat|k|m|s|l)$/i;
  const words = name.split(/[-_:\s]+/).filter(Boolean);
  while (words.length > 1 && machine.test(words.at(-1))) words.pop();
  if (words.length === 0 || (words.length === 1 && machine.test(words[0]))) return model;
  const said = [];
  for (const word of words) {
    // A version written with dashes — claude-sonnet-4-5 — is said with its point.
    if (/^\d{1,2}$/.test(word) && /^\d{1,2}(\.\d{1,2})*$/.test(said.at(-1) ?? "")) said[said.length - 1] += `.${word}`;
    else said.push(word.toLowerCase() === "gpt" ? "GPT" : /^[a-z]/.test(word) ? word[0].toUpperCase() + word.slice(1) : word);
  }
  return said.join(" ");
}

function spoken(name) {
  const file = name.match(/^ggml-(.+?)(?:[-.](?:q\d+_\d+|f16|f32))?(?:\.bin)?$/i);
  return file ? `Whisper ${file[1].replace(/[-_]/g, " ")}` : name;
}

