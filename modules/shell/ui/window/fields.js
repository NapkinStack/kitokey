"use strict";
// A name refused while its field stays open, until the page is left.
let nameRefused = null;
// What the service's button last said, and whether it is still asking: Settings are drawn anew under
// it by a model come or the window coming back, the answer still to arrive (D72).
let serviceAnswer = null;
// The service's save under way: the shell writes the service, then its key, and a keyring may be slow.
let serviceSaving = null;
async function serviceSaved(saving) {
  serviceSaving = saving;
  const said = await saving;
  if (serviceSaving === saving) serviceSaving = null;
  return said;
}
// « Tester » asks after it, its key there; what it refused stays said, nothing asked.
async function serviceKept() {
  const refused = await serviceSaving;
  if (refused) throw refused;
}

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
  // By Enter the focus goes back to the name with it, before the page is read again (`refresh` keeps it); gone elsewhere
  // meanwhile, it stays there.
  const back = () => {
    const here = [field, document.body].includes(document.activeElement);
    leave();
    if (here) document.getElementById("rename")?.focus();
  };
  const keep = async (gone = leave) => {
    if (done) return;
    if (field.value.trim() === (session.title ?? "")) return gone();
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
      gone();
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
      keep(back);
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
for (const path of ["minutes", "voices", "transcription"]) guided[path] = { advanced: null, answers: new Map(), chosen: {} };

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

function guidedButton(id, text, locked) {
  const one = element("button", "button secondary", text);
  one.type = "button";
  one.id = id;
  one.disabled = locked;
  return one;
}

// #1592: the native radios check as an arrow moves the focus, and the way saved at once — this computer — clears the
// step's service, so an arrow only passing through it saves nothing: it is saved when chosen by a click, by Space or
// Enter, or when the focus leaves the cards' radios with it still checked, for a card's own button too — what the page
// shows is then what is saved (WAI-ARIA APG, Radio Group: the selection follows the focus only where that costs nothing;
// macOS's segmented control and GNOME's toggle buttons choose on Space). A press on the cards is judged once released,
// its click heard: WebKit gives a pressed label or radio no focus, nor WKWebView a button, and the press may choose the
// other card. Returns its change handler; `chosen` keeps it shown over a drawing.
function waySaved(group, radio, chosen, commit) {
  let arrowed = false;
  let pointed = false;
  let waiting = chosen.way === radio.value;
  const save = () => {
    waiting = false;
    delete chosen.way;
    commit();
  };
  const released = () => {
    pointed = false;
    if (waiting && radio.checked) save();
  };
  group.addEventListener("pointerdown", () => {
    arrowed = false;
    pointed = true;
    // The click comes after the release, in the same task: judged in the next one. A press the system takes back, for a
    // scroll by touch, chooses nothing: it only ends.
    const over = new AbortController();
    const ended = (then) => () => (over.abort(), then());
    document.addEventListener("pointerup", ended(() => setTimeout(released)), { signal: over.signal });
    document.addEventListener("pointercancel", ended(() => (pointed = false)), { signal: over.signal });
  });
  group.addEventListener("keydown", (event) => {
    arrowed = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key);
    if ((event.key === " " || event.key === "Enter") && waiting && event.target === radio) {
      event.preventDefault();
      save();
    }
  });
  // After the radio's own handler: the arrow that checked it is spent.
  group.addEventListener("change", (event) => {
    if (event.target !== radio) waiting = false;
    arrowed = false;
  });
  group.addEventListener("focusout", (event) => {
    const to = event.relatedTarget;
    if (waiting && radio.checked && !pointed && !(group.contains(to) && to.type === "radio")) save();
  });
  return () => {
    if (!arrowed) return save();
    waiting = true;
    chosen.way = radio.value;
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
  const { shown, typed, forget } = keysTyped(path, key, keyFor);
  servicePick.addEventListener("change", shown);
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
// The key field alone, for a step whose service is tried as it is saved too (the voices, D239).
function keysTyped(path, key, keyFor) {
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
  const typed = (id) => (id === keyFor() ? key.value : keys()[id]) || null;
  // Saved: no longer needed in the page; the field says a key is kept (#964).
  const forget = (id) => {
    const { [id]: _, ...rest } = keys();
    guided[path].chosen.keys = rest;
  };
  return { shown, typed, forget };
}

// This computer's own host needs no agreement: nothing of the meeting leaves it. The whole host, its port aside:
// `localhost.example` or `127.example` is elsewhere. The shell judges again (`providers::local`); this only spares the
// agreement where none is needed.
const isHere = (host) => /^(localhost|127(\.\d{1,3}){3}|\[::1\])(:\d+)?$/i.test(host);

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

// A field of « Avancé » typed and not yet saved — an address, a model's name —: kept across a drawing as the key is,
// in the page's memory alone (#1843). Its `defaultValue` stays what is saved: `choosing` still tells the two apart.
function typedKept(path, input) {
  input.value = guided[path].chosen.typed?.[input.id] ?? input.value;
  input.addEventListener("input", () => {
    guided[path].chosen.typed = { ...guided[path].chosen.typed, [input.id]: input.value };
  });
}
// The form closed, this computer chosen: what was typed in it goes, its key too, on the page as in its memory (#1843).
function typedForgotten(path) {
  const { chosen } = guided[path];
  delete chosen.keys;
  for (const input of document.querySelectorAll(`#${path}-away input:not([type=checkbox])`)) {
    input.value = input.defaultValue;
    input.dispatchEvent(new Event("input"));
  }
  delete chosen.keys;
  delete chosen.typed;
}

// The minutes' block (D223): its two cards, this computer's saved at once by `hereChosen`, the service's by its form's
// « Enregistrer »; under them this computer's model to download, or that form.
function minutesRow(minutes, words, locked, hereChosen) {
  const online = minutes.online.findIndex((service) => service.address === minutes.provider);
  const savedHere = !!minutes.provider && minutes.provider === minutes.llm_provider;
  const own = !!minutes.provider && !savedHere && online < 0;
  // None named, or Kitokey's own engine by its marker (a version before D223): this computer.
  const savedWay = minutes.provider && !savedHere ? "online" : "here";
  const chosenWay = guided.minutes.chosen.way ?? savedWay;
  // « Changer de modèle » (D224): the models of the place in use — a service's asked with its key kept, those of an
  // address of one's own a list alone —; the one chosen is saved at once, the recommended one as no choice at all.
  const change = guidedButton("minutes-change", words.place_change, locked);
  change.setAttribute("aria-haspopup", "dialog");
  change.addEventListener("click", async () => {
    waiting(change, true);
    const place = hereRadio.checked ? "here" : "online";
    const offered = await minutesOffered(minutes, place, minutes.provider).catch((why) => {
      changeSaid.textContent = why;
      return null;
    });
    waiting(change, false);
    if (!offered || !change.isConnected) return;
    const { cards, others } = offered;
    changeSaid.textContent = "";
    const chosen = await chooseModel(words, { cards, others, deletes: place === "here", used: place === "here" ? minutes.llm_model : minutes.model });
    if (chosen === null) return;
    if (place === "here" && cards.find((model) => model.id === chosen)?.recommended) return hereChosen();
    save(place === "here" ? minutes.llm_provider : minutes.provider, chosen, null);
  });
  // Why a service's models could not be asked, under the cards: its form is folded then.
  const changeSaid = element("p", "says");
  changeSaid.id = "minutes-change-said";
  changeSaid.setAttribute("role", "status");
  const setup = guidedButton("minutes-setup", words.place_set_up, locked);
  for (const button of [change, setup]) button.classList.add("small");
  const [way, hereRadio, awayRadio] = placeCards({
    job: "write", path: "minutes", words, locked, way: chosenWay,
    here: { state: minutes.llm_here ? "ready" : "download", bytes: minutes.llm_offer?.bytes, model: modelSaid(minutes.llm_model), button: change },
    online: savedWay === "online" && minutes.model
      ? { state: "ready", model: modelSaid(minutes.model), button: setup, leaves: !minutes.provider_local }
      : { state: "setup", button: setup },
  });
  const fields = element("div", "fields");
  const field = (id, text, type, value) => guidedField(id, text, type, value, locked);
  const listed = (id, text) => guidedList(id, text, locked);
  const option = guidedOption;
  const button = (id, text) => guidedButton(id, text, locked);
  // Come from one meeting's « Refaire… »: its form saved, the service is that meeting's alone (D250).
  const awaiting = redoAwaits?.step === "minutes" ? redoAwaits : null;
  // Saved or not, the page is drawn again from what the shell holds; a failure stays said.
  const save = async (provider, model, key, keyId) => {
    let failed = null;
    const one = keyId ? awaiting : null;
    try {
      const notKept = one ? await redoKeeps(words, one, provider, model, key)
        : await settingsSaved(() => window.__TAURI__.core.invoke("minutes_saved", { provider, model, key }));
      if (notKept === undefined) return;
      if (notKept !== null) failed = fill(words.key_not_kept, notKept);
    } catch (why) {
      failed = fill(words.not_saved, why);
    }
    if (failed === null && keyId) {
      keyed.forget(keyId);
      delete guided.minutes.chosen.typed;
    }
    notSaved = failed;
    await refresh();
    if (failed === null && one) redoBack("minutes");
  };
  // A service: named, its key tested at once — its models asked with it —, then one of them (D95).
  const [serviceWrap, servicePick] = listed("minutes-service", words.service_name);
  minutes.online.forEach((service, index) => option(servicePick, String(index), service.name));
  servicePick.value = guided.minutes.chosen.service ?? String(Math.max(online, 0));
  serviceMarked(servicePick, () => minutes.online[Number(servicePick.value)]?.name);
  const [keyWrap, key] = field("minutes-key", words.key, "password", "");
  key.autocomplete = "off";
  const keyTest = button("minutes-key-test", words.key_test);
  const keySaid = element("p", "says");
  keySaid.id = "minutes-key-said";
  keySaid.setAttribute("role", "status");
  const [modelsWrap, modelsPick] = listed("minutes-models", words.model_name);
  const onlineSave = button("minutes-online-save", words.save);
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
  for (const input of [address, model]) typedKept("minutes", input);
  const ownSave = button("minutes-own-save", words.save);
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
  if (awaiting) away.append(redoForOne(words, "minutes", servicePick));
  away.append(serviceWrap, keyWrap, keyTest, keySaid, modelsWrap, onlineSave, toggle, advanced);
  // The model Kitokey's own engine writes the minutes with (D143, D219): offered while it is not here; one that is here
  // is deleted from its card, in « Changer de modèle » (D222, D224). The one in use left the signed list: the newer one,
  // said and offered; then each that left it and is still here (D241).
  const here = element("ul", "offered");
  here.id = "minutes-offered";
  here.setAttribute("aria-labelledby", "minutes-title");
  const { llm_newer: newer, llm_offer: offer } = minutes;
  const writer = newer?.file ?? minutes.llm_model;
  const row = element("li", "row");
  row.id = `row-${writer}`;
  Object.assign(row.dataset, { offered: writer, by: "engine", name: modelSaid(writer) });
  if (newer ?? offer) row.dataset.bytes = (newer ?? offer).bytes;
  const said = element("div", "said");
  said.append(element("span", "name", row.dataset.name), element("span", "says", newer ? words.model_newer : words.offered_llm_good));
  row.append(said, element("span", "state"));
  here.append(row);
  here.append(...leftRows(minutes.llm_left, "engine", modelSaid));
  paintOffered(here.children);
  const draw = () => {
    // On the card checked, before it is saved too: the next stop of Tab after its radio (#1592). None on a service's
    // before one is set up.
    change.hidden = awayRadio.checked && !(savedWay === "online" && minutes.model);
    if (!change.hidden) way.querySelector(`[data-where=${hereRadio.checked ? "here" : "online"}] .model b`).after(change);
    row.hidden = !hereRadio.checked || (minutes.llm_here && !newer);
    here.hidden = row.hidden && !minutes.llm_left.length;
    away.hidden = !awayRadio.checked;
    setup.hidden = awayRadio.checked;
  };
  setup.addEventListener("click", () => {
    awayRadio.click();
    servicePick.focus();
  });
  awayRadio.addEventListener("change", () => {
    guided.minutes.chosen.way = "online";
    draw();
  });
  const hereChanged = waySaved(way, hereRadio, guided.minutes.chosen, () => {
    typedForgotten("minutes");
    if (savedWay === "online") hereChosen();
  });
  hereRadio.addEventListener("change", () => {
    draw();
    hereChanged();
  });
  draw();
  fields.append(changeSaid, here, away);
  const box = placeBlock("minutes", words.minutes_step, words.minutes_step_says, way, fields);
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
  if (Object.hasOwn(modelNames, model)) return modelNames[model];
  // What people say of a model the list gives no name: the last part of its id, without what only machines read — a
  // file's extension, a tag "latest", a date of release, a quantisation (q4_K_M, fp16, qat…).
  let name = model.split("/").filter(Boolean).pop() ?? model;
  name = name.replace(/\.(gguf|bin)$/i, "").replace(/[-:]latest$/i, "");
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

