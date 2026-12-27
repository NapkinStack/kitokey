"use strict";
// The language just chosen in Settings (D64): focused again once the page is drawn in it.
let focusLanguage = false;
// « Après un enregistrement » asked by the first summary's offer (D227): brought in view, its choice focused, once drawn.
let afterAsked = false;
function afterFocused() {
  const title = afterAsked && document.getElementById("after-title");
  afterAsked = false;
  if (!title) return;
  title.closest("section").scrollIntoView();
  document.querySelector("#settings [aria-labelledby=after-title] input:checked")?.focus({ preventScroll: true });
}
// The tab `#/settings/<tab>` asks for, the first otherwise (D123).
const SETTINGS_TABS = ["recording", "listening", "after", "sharing", "storage", "general"];
function settingsTab() {
  const asked = location.hash.match(/^#\/settings\/([a-z]+)$/)?.[1];
  return SETTINGS_TABS.includes(asked) ? asked : SETTINGS_TABS[0];
}

// A field shown to be typed in — a folder's path, a number of days — saved as it is left, when it says something new: its
// own `change` never comes once the page was drawn again under it (WebKit). Another window come forward is not leaving it,
// nor is the page drawn again, its row moved: Chromium sends `blur` then (`redrawn`, as a line's correction, #1403).
function savedAsLeft(field, save) {
  field.addEventListener("blur", () => {
    if ("redrawn" in field.dataset || document.activeElement === field) return;
    if (field.value !== field.defaultValue || field.validity.badInput) save();
  });
}

function showSettings(shown, minutes, words, engines = null) {
  const page = document.getElementById("settings");
  const locked = shown.unreadable !== null;
  // Saved or not, the page is drawn again from what the shell holds; a failure stays said.
  const saved = async (asked) => {
    let failed = null;
    try {
      await settingsSaved(asked);
    } catch (why) {
      failed = fill(words.not_saved, why);
    }
    notSaved = failed;
    await refresh();
    return failed === null;
  };
  const save = (change) => saved(() => window.__TAURI__.core.invoke("settings_saved", { change }));
  // The page's name, as the board heads every page (D151, the UX audit's m7).
  const top = element("div", "page-top");
  top.append(element("h1", "", words.settings));
  const parts = [top];
  if (locked) {
    const unreadable = element("p", "card note warn", shown.unreadable);
    unreadable.id = "settings-unreadable";
    parts.push(unreadable);
  }
  const failed = element("p", "card note warn");
  failed.id = "not-saved";
  // What the last save could not do, said on every drawing of the page until the next save (#655).
  failed.textContent = notSaved ?? "";
  failed.hidden = notSaved === null;
  parts.push(failed);
  // What is left of the trial, on a trial licence alone (D83): said first, nothing to change — a state above the tabs,
  // whichever is open (D123); « Général »'s place for the licence waits for controls to buy one (ux-ia §2).
  if (shown.trial !== null) {
    const trial = element("section", "card group state");
    trial.id = "trial-left";
    const trialSaid = element("div", "said");
    trialSaid.append(element("span", "name", words.trial), element("span", "says", shown.trial));
    trial.append(trialSaid);
    if (shown.sells) storeControls(trial, words);
    parts.push(trial);
  }

  const after = element("section", "card group");
  const afterTitle = element("h2", "", words.after_title);
  afterTitle.id = "after-title";
  // The radios alone in the group named by the heading: the folder and the sound kept follow them.
  const made = element("div", "choices");
  made.setAttribute("role", "radiogroup");
  made.setAttribute("aria-labelledby", "after-title");
  after.append(afterTitle, made);
  // The voices step after a call, and its question (ADR-0023, D202): on by default, under the engine that tells them (D223).
  const told = element("label", "row");
  const toldBox = element("input");
  toldBox.type = "checkbox";
  toldBox.id = "voices-told";
  toldBox.setAttribute("role", "switch");
  toldBox.checked = shown.voices;
  toldBox.disabled = locked;
  toldBox.addEventListener("change", () => save({ voices: toldBox.checked }));
  const toldSaid = element("span", "said");
  toldSaid.append(element("span", "name", words.voices_told[0]), element("span", "says", words.voices_told[1]));
  told.append(toldSaid, toldBox);
  for (const [value, said] of [["nothing", words.after_nothing], ["transcript", words.after_transcript], ["minutes", words.after_minutes]]) {
    const one = choice("after", value, said, shown.after === value, locked);
    one.querySelector("input").addEventListener("change", () => save({ after: value }));
    made.append(one);
  }

  // Where a summary can be sent (D110, PDR-0007), a part of « Après un enregistrement » — Settings keep
  // their three groups (D95): each destination by its name, its kind, and its address as its host and
  // the end of its path — never whole; one added is judged before it is kept.
  const sending = element("div", "sending");
  {
    sending.append(element("h3", "", words.destinations_title), element("p", "says", words.destinations_said));
    const kinds = { webhook: 0, discord: 1, slack: 2 };
    const kept = element("ul", "lines");
    kept.id = "destinations";
    const none = element("p", "says", shown.destinations.length ? "" : words.destinations_none);
    none.id = "destinations-said";
    shown.destinations.forEach((destination, index) => {
      const row = element("li", "row");
      const rowSaid = element("span", "said");
      rowSaid.append(element("span", "name", destination.name), element("span", "says", `${words.destination_kinds[kinds[destination.kind]]} · ${destination.shown}`));
      const forget = element("button", "button secondary", words.destination_forget);
      forget.type = "button";
      forget.id = `destination-forget-${index}`;
      forget.disabled = locked;
      forget.addEventListener("click", () =>
        window.__TAURI__.core.invoke("destination_forgotten", { name: destination.name }).then(refresh, (why) => {
          none.textContent = fill(words.not_saved, why);
        }),
      );
      row.append(kindMark(destination.kind), rowSaid, forget);
      kept.append(row);
    });
    // The add form apart from the list, its fields the Settings' own (guidedField, guidedList); the
    // address on a whole line, long enough to read back what was pasted.
    const { adding, kind } = destinationForm(words, locked, "destination", (name) =>
      refresh().then(() => {
        const said = document.getElementById("destination-said");
        if (said) said.textContent = fill(words.destination_added, name);
      }),
    );
    // Folded at first: a disclosure (ARIA APG), as « Avancé »; unfolded by a click, the focus goes to
    // its first field. Escape does not fold it: a half-filled form is not lost by a key.
    const opening = element("button", "disclose-advanced");
    opening.type = "button";
    opening.id = "destination-open";
    opening.setAttribute("aria-controls", "destination-adding");
    opening.append(icon("chevron-right"), element("span", "", words.destination_open));
    const unfoldAdding = (now) => {
      destinationOpen = now;
      opening.setAttribute("aria-expanded", String(now));
      opening.firstChild.replaceWith(icon(now ? "chevron-down" : "chevron-right"));
      adding.hidden = !now;
    };
    opening.addEventListener("click", () => {
      unfoldAdding(!destinationOpen);
      if (destinationOpen) kind.focus();
    });
    unfoldAdding(destinationOpen);
    sending.append(kept, none, opening, adding);
  }

  // The first run's assistant again, the current setting chosen (D58).
  const redo = element("div", "row");
  const redoSaid = element("span", "said");
  redoSaid.append(element("span", "name", words.welcome_again[0]), element("span", "says", words.welcome_again[1]));
  const redoButton = element("button", "button secondary", words.welcome_again[0]);
  redoButton.type = "button";
  redoButton.id = "welcome-again";
  redoButton.disabled = locked;
  redoButton.addEventListener("click", () => (location.hash = "#/welcome/again"));
  redo.append(redoSaid, redoButton);
  // Who hears (D95): on this computer — a Whisper model, or Apple's SpeechAnalyzer — or a service
  // named, its key tested at once, then one of its models; an address of one's own under « Avancé ».
  // The services that hear, offered by name as the minutes' are (D63); any other, an address of the user's.
  const presetOf = (text) => shown.hearing.findIndex((hearing) => hearing.address === text);
  const preset = shown.engine === "service" ? presetOf(shown.transcription_provider) : -1;
  const own = shown.engine === "service" && preset < 0;
  const hostOf = (text) => { try { return new URL(text).host; } catch { return ""; } };
  // Two cards (D223), this computer's saved at once, the service's by its form's « Enregistrer ».
  const savedWay = shown.engine === "service" ? "online" : "here";
  const apple = shown.engine === "speechanalyzer";
  const file = shown.model.split(/[\\/]/).pop();
  const chosen = shown.models.find((model) => model.path === shown.model);
  const listed = shown.offered.find((model) => model.file === file);
  // « Changer de modèle »: this computer's models and those to download, folded at rest, left as the person leaves them.
  const change = guidedButton("transcription-change", words.place_change, locked);
  change.setAttribute("aria-controls", "transcription-on-computer");
  // « Configurer… »: the card chosen, its form opened in place, the focus on its first field.
  const setup = guidedButton("transcription-setup", words.place_set_up, locked);
  for (const button of [change, setup]) button.classList.add("small");
  const [hearWay, hereRadio, awayRadio] = placeCards({
    job: "transcribe", path: "transcription", words, locked, way: guided.transcription.chosen.way ?? savedWay,
    here: { state: apple || chosen ? "ready" : listed ? "download" : "none", bytes: listed?.bytes, model: apple ? words.engine_apple : spoken(file), button: change },
    online: savedWay === "online" && shown.transcription_model
      ? { state: "ready", model: modelSaid(shown.transcription_model), button: setup, leaves: !isHere(hostOf(shown.transcription_provider)) }
      : { state: "setup", button: setup },
  });
  const row = element("div", "row");
  const label = element("label", "name", words.model_name);
  label.htmlFor = "model";
  const pick = element("select");
  pick.id = "model";
  pick.disabled = locked;
  // The model chosen, not here yet: said so in the choice, never shown as another (D37).
  if (!shown.models.some((model) => model.path === shown.model)) {
    const missing = element("option", "", fill(words.model_chosen_missing, spoken(shown.model.split("/").pop())));
    missing.disabled = true;
    missing.selected = true;
    pick.append(missing);
    // Cut by the list on a narrow window (#868): whole as its tooltip too, and said under it by `#model-state`.
    pick.title = missing.textContent;
  }
  for (const model of shown.models) {
    const named = `${spoken(model.name)} (${fill(words.installed, size(model.bytes, words))})`;
    const option = element("option", "", model.name === engines?.auto_hearing.model ? fill(words.place_recommended, named) : named);
    option.value = model.path;
    option.selected = model.path === shown.model;
    pick.append(option);
  }
  // Apple's SpeechAnalyzer among who hears, where this Mac offers it (D42): asked away from the
  // page; its model fetched by macOS on the click alone, then it is who hears.
  const speech = element("div", "speech");
  speech.id = "speech";
  const speechSaid = element("p", "says");
  speechSaid.setAttribute("role", "status");
  const fetchApple = element("button", "button secondary", words.speech_fetch);
  fetchApple.type = "button";
  fetchApple.id = "speech-fetch";
  fetchApple.hidden = true;
  fetchApple.addEventListener("click", async () => {
    waiting(fetchApple, true);
    speechSaid.textContent = words.speech_fetching;
    const fetched = await window.__TAURI__.core.invoke("speech_installed").then(() => true, () => false);
    // Chosen only while it is still the user's choice: Settings may have been drawn again meanwhile.
    if (fetched && document.getElementById("model")?.value === "speechanalyzer") return save({ engine: "speechanalyzer" });
    if (fetched) return;
    waiting(fetchApple, false);
    speechSaid.textContent = words.speech_failed;
    // Not fetched: who hears is still the Whisper model, and the choice says so.
    if (shown.models.some((model) => model.path === shown.model)) pick.value = shown.model;
  });
  speech.append(fetchApple, speechSaid);
  let appleHere = false;
  window.__TAURI__.core.invoke("speech_shown").then((status) => {
    if (!status?.offered) return;
    appleHere = status.installed;
    const option = element("option", "", status.installed ? words.speech_option : `${words.speech_option} (${words.speech_missing})`);
    option.value = "speechanalyzer";
    option.selected = shown.engine === "speechanalyzer";
    pick.append(option);
  }).catch(() => {});
  // On this computer, chosen at once.
  const chooseHere = () => {
    if (pick.value !== "speechanalyzer") return save({ model: pick.value });
    if (appleHere) return save({ engine: "speechanalyzer" });
    // Not chosen until its model is on the Mac: the gesture comes first, never the download.
    fetchApple.hidden = false;
    fetchApple.focus();
  };
  pick.addEventListener("change", chooseHere);
  // A service (D43): nothing sent of a meeting before the user agreed to its host; a host on this computer needs no
  // agreement. Come from one meeting's « Refaire… », that meeting's own warning asks it instead (D250).
  const awaiting = redoAwaits?.step === "transcription" ? redoAwaits : null;
  // Said above the cards until the person chooses: the service chosen transcribes no more, and what hears in its place
  // (#1802); or that service no longer offers the model chosen (D251).
  const noLonger = shown.transcription_withdrawn
    ? noLongerRow("transcription-withdrawn", fill(words.transcription_withdrawn[0], shown.transcription_withdrawn, spoken(file)), words.transcription_withdrawn[1], locked, () => {
      hereRadio.focus();
      save({ here: "transcribe" });
    })
    : hearingGone(shown, words, preset >= 0 && !awaiting, locked);
  const agreement = (id) => {
    const wrap = element("label", "row");
    const box = element("input");
    box.type = "checkbox";
    box.id = id;
    // A box ticked is no text being typed: the page still comes back when the window does.
    box.defaultValue = box.value;
    box.disabled = locked;
    const said = element("span", "says");
    wrap.append(box, said);
    // Shown where the form asks for it, and only for a host elsewhere: none is owed on this computer (#859).
    let wanted = true;
    let here = false;
    const paint = () => { wrap.hidden = !wanted || here || awaiting !== null; };
    // Ticked only for the host already agreed to.
    const hostIs = (host) => {
      said.textContent = fill(words.service_agree, host || "—");
      box.checked = !!shown.transcription_agreed && shown.transcription_agreed === host;
      here = isHere(host);
      paint();
    };
    const shownIs = (now) => { wanted = now; paint(); };
    return [wrap, box, hostIs, shownIs];
  };
  const [serviceWrap, servicePick] = guidedList("transcription-service", words.service_name, locked);
  shown.hearing.forEach((hearing, index) => guidedOption(servicePick, String(index), hearing.name));
  servicePick.value = guided.transcription.chosen.service ?? String(Math.max(preset, 0));
  serviceMarked(servicePick, () => shown.hearing[Number(servicePick.value)]?.name);
  const hearing = () => shown.hearing[Number(servicePick.value)];
  const [keyWrap, serviceKey] = guidedField("transcription-key", words.service_key, "password", "", locked);
  serviceKey.autocomplete = "off";
  const keyTest = guidedButton("transcription-key-test", words.key_test, locked);
  const keySaid = element("p", "says");
  keySaid.id = "transcription-key-said";
  keySaid.setAttribute("role", "status");
  const [modelsWrap, serviceModels] = guidedList("transcription-models", words.service_model, locked);
  chosenKeeps("transcription", serviceModels, () => servicePick.value);
  const [agreeWrap, agreeBox, agreeHost, agreeShown] = agreement("transcription-agreed");
  const saveService = guidedButton("transcription-save", words.service_save, locked);
  // One « Enregistrer » and one agreement at a time (#860): the service's, « Avancé » folded; unfolded,
  // its own, which saves what the page shows.
  let listedShown = false;
  const paintSaves = () => {
    const open = guided.transcription.advanced;
    saveService.hidden = !listedShown || open;
    agreeShown(listedShown && !open);
  };
  // The model saved with the service the form shows.
  const savedThere = () => (preset >= 0 && Number(servicePick.value) === preset ? shown.transcription_model : null);
  // The models listed with its key, the one saved chosen.
  const shownListed = (models) => {
    serviceModels.replaceChildren();
    // The one saved there, no longer in its list: shown still, not to be chosen again, never another in its place (D251).
    const gone = savedThere() && !models.includes(savedThere()) ? [savedThere()] : [];
    for (const id of [...gone, ...models]) guidedOption(serviceModels, id, modelSaid(id));
    if (gone.length) serviceModels.options[0].disabled = true;
    chosenKept("transcription", serviceModels, servicePick.value, shown.transcription_model);
    modelsWrap.hidden = models.length === 0;
    listedShown = models.length > 0;
    paintSaves();
  };
  // This service's last answer, said again; else the model saved with it — the others come with its key.
  const shownSaved = () => {
    const saved = savedThere();
    agreeHost(hostOf(hearing().address));
    const answer = guided.transcription.answers.get(servicePick.value);
    keySaid.textContent = answer?.said ?? "";
    if (answer?.models) return shownListed(answer.models);
    serviceModels.replaceChildren();
    if (saved) guidedOption(serviceModels, shown.transcription_model, modelSaid(shown.transcription_model));
    modelsWrap.hidden = !saved;
    listedShown = !!saved;
    paintSaves();
  };
  shownSaved();
  // « Avancé »: an address of one's own, OpenAI's way of asking, its model named by hand.
  const [addressWrap, address] = guidedField("transcription-provider", words.service_address, "url", own ? shown.transcription_provider : "", locked);
  const [modelWrap, serviceModel] = guidedField("transcription-model", words.service_model, "text", own ? shown.transcription_model : "", locked);
  for (const input of [address, serviceModel]) typedKept("transcription", input);
  const [ownAgreeWrap, ownAgreeBox, ownAgreeHost] = agreement("transcription-own-agreed");
  // Its address left empty: the service chosen above, with a model it does not list — a new release,
  // an id of its own — named by hand; the field shows that address as it stands in.
  const ownAddress = () => address.value.trim() || hearing().address;
  const standsIn = () => {
    address.placeholder = hearing().address;
    ownAgreeHost(hostOf(ownAddress()));
  };
  standsIn();
  // « Avancé » folded, its address is not what the key is typed for: the service's is (#963).
  const keyNow = () => keyFor((guided.transcription.advanced ?? own) ? address.value : "", hearing().address, servicePick.value);
  const keyed = guidedKeyTested("transcription", words, locked, { servicePick, key: serviceKey, keyTest, keySaid, modelsPick: serviceModels },
    (index, typed) => window.__TAURI__.core.invoke("transcription_models", { index: Number(index), key: typed }), shownSaved, keyNow);
  address.addEventListener("input", () => {
    ownAgreeHost(hostOf(ownAddress()));
    ownAgreeBox.checked = false;
    keyed.shown();
  });
  const ownSave = guidedButton("transcription-own-save", words.service_save, locked);
  const [hearToggle, hearAdvanced] = guidedAdvanced("transcription", words, own, [addressWrap, modelWrap, ownAgreeWrap, ownSave]);
  hearToggle.addEventListener("click", () => {
    paintSaves();
    keyed.shown();
  });
  paintSaves();
  // What « Avancé »'s « Enregistrer » saves: its model typed, or else — its address left empty, the
  // service chosen above — the model chosen in that service's list (#860).
  const ownModel = () => serviceModel.value.trim() || (address.value.trim() ? "" : serviceModels.value);
  const serviceSaid = element("p", "says");
  serviceSaid.id = "transcription-said";
  serviceSaid.setAttribute("role", "status");
  const saveHearing = async (provider, model, key, keyId, box, addressField, modelField) => {
    const { invoke } = window.__TAURI__.core;
    if (!/^https?:$/.test((() => { try { return new URL(provider.trim()).protocol; } catch { return ""; } })()) || !hostOf(provider.trim())) {
      serviceSaid.textContent = words.service_address_bad;
      return addressField?.focus();
    }
    if (!model.trim()) {
      serviceSaid.textContent = words.service_model_named;
      return modelField.focus();
    }
    if (!awaiting && !box.checked && !isHere(hostOf(provider))) {
      serviceSaid.textContent = fill(words.service_agree_first, hostOf(provider) || "—");
      return box.focus();
    }
    const saved = await serviceSaved((awaiting ? redoKeeps(words, awaiting, provider, model, key)
      : invoke("transcription_saved", { provider, model, key: key || null, agreed: box.checked })).then((notKept) => {
      if (notKept === undefined) return null;
      // Another service hears, its key kept or not: the one withdrawn is said no more (#1802).
      if (!awaiting) noLonger.hidden = true;
      if (notKept !== null) return fill(words.key_not_kept, notKept);
      // Saved: the key no longer kept in the page (#964). A setting: it applies at once and says nothing (#1487).
      keyed.forget(keyId);
      delete guided.transcription.chosen.typed;
      return "";
    }, (why) => fill(words.not_saved, why)));
    // A Tester still asking stays: its answer comes after this, the button its own.
    serviceAnswer ??= { said: "", asking: false };
    serviceAnswer.said = serviceSaid.textContent = saved ?? "";
    if (saved === "") redoBack("transcription");
  };
  const serviceKeyId = () => `service:${servicePick.value}`;
  saveService.addEventListener("click", () => saveHearing(hearing().address, serviceModels.value, keyed.typed(serviceKeyId()), serviceKeyId(), agreeBox, null, serviceModels));
  ownSave.addEventListener("click", () => saveHearing(ownAddress(), ownModel(), keyed.typed(keyNow()), keyNow(), ownAgreeBox, address, serviceModel));
  const testService = element("button", "button secondary", words.service_test);
  testService.type = "button";
  testService.id = "transcription-test";
  testService.disabled = locked;
  // Drawn anew while it asks: waiting still, never `disabled` (#886).
  waiting(testService, serviceAnswer?.asking === true);
  serviceSaid.textContent = serviceAnswer?.said ?? "";
  testService.addEventListener("click", async () => {
    const mine = (serviceAnswer = { said: "", asking: true });
    waiting(testService, true);
    serviceSaid.textContent = "";
    // The service asked, as saved: an answer for one no longer saved is no answer for what is.
    const asking = async () => {
      const { transcription_provider, transcription_model } = await window.__TAURI__.core.invoke("settings_shown");
      return JSON.stringify([transcription_provider, transcription_model]);
    };
    try {
      await serviceKept();
      const asked = await asking();
      let answer;
      try {
        await window.__TAURI__.core.invoke("transcription_tested");
        answer = words.service_tested;
      } catch (why) {
        answer = why;
      }
      if ((await asking()) === asked) mine.said = answer;
    } catch (why) {
      mine.said = why;
    }
    mine.asking = false;
    // Said on the page as it is now; another address or another service: nothing to say any more.
    if (serviceAnswer !== mine) return;
    const said = document.getElementById("transcription-said");
    if (said) said.textContent = mine.said;
    const button = document.getElementById("transcription-test");
    if (button) {
      waiting(button, false);
      button.disabled = locked;
    }
  });
  // Another service chosen: what was said of the last goes at once, its button given back.
  servicePick.addEventListener("change", () => {
    guided.transcription.chosen.service = servicePick.value;
    serviceAnswer = null;
    serviceSaid.textContent = "";
    waiting(testService, false);
    shownSaved();
    standsIn();
  });
  const service = element("div", "fields");
  service.id = "transcription-away";
  service.append(...(awaiting ? [redoForOne(words, "transcription", servicePick)] : []), serviceWrap, keyWrap, keyTest, keySaid, modelsWrap, agreeWrap, saveService, hearToggle, hearAdvanced, testService, serviceSaid);
  row.append(label, pick);
  // The language meetings are spoken in, unless one says its own (D65): detected by default.
  const spokenRow = element("div", "row");
  const spokenLabel = element("label", "name", words.meetings_language);
  spokenLabel.htmlFor = "meetings-language";
  const spokenPick = element("select");
  spokenPick.id = "meetings-language";
  spokenPick.disabled = locked;
  const spokenAdd = (value, text) => {
    const option = element("option", "", text);
    option.value = value;
    spokenPick.append(option);
  };
  // SpeechAnalyzer hears French and English and detects none: those two, or the system's (D64).
  const heard = shown.languages.filter(([code]) => !apple || code === "fr" || code === "en");
  spokenAdd("", apple ? words.language_as_system : words.language_detected);
  for (const [code, said] of heard) spokenAdd(code, said);
  // One it does not hear, chosen while Whisper heard: kept, said as heard (D65).
  const spokenChosen = shown.meeting_language;
  const spokenName = shown.languages.find(([code]) => code === spokenChosen)?.[1] ?? spokenChosen;
  if (spokenChosen && !heard.some(([code]) => code === spokenChosen)) {
    spokenAdd(spokenChosen, apple ? fill(words.language_heard_as, spokenName, words.language_as_system.toLowerCase()) : spokenName);
  }
  spokenPick.value = shown.meeting_language ?? "";
  spokenPick.addEventListener("change", () => save({ meeting_language: spokenPick.value }));
  spokenRow.append(spokenLabel, spokenPick);
  const [spokenToggle, spokenPanel] = languageFolded(words, spokenRow, spokenPick);
  // The transcription model not here: said, and offered, by paintModel — a line of this step, no card of its own (D95,
  // #782). Here, its card says « Prêt »: once (D223).
  const state = element("div", "row state");
  const stateSaid = element("div", "said");
  stateSaid.append(element("span", "name", words.model_state), element("span", "says"));
  state.append(stateSaid);
  state.id = "model-state";
  if (!chosen && !apple) state.dataset.missing = "true";
  paintModel(state);
  const hereBox = element("div");
  hereBox.id = "transcription-on-computer";
  hereBox.append(row, speech);
  const drawWhere = () => {
    const open = guided.transcription.chosen.open === true;
    change.setAttribute("aria-expanded", String(open));
    change.hidden = !hereRadio.checked;
    hereBox.hidden = !hereRadio.checked || !open;
    service.hidden = !awayRadio.checked;
    setup.hidden = awayRadio.checked;
    state.hidden = awayRadio.checked || !state.dataset.missing;
  };
  change.addEventListener("click", () => {
    guided.transcription.chosen.open = guided.transcription.chosen.open !== true;
    drawWhere();
  });
  setup.addEventListener("click", () => {
    awayRadio.click();
    servicePick.focus();
  });
  awayRadio.addEventListener("change", () => {
    guided.transcription.chosen.way = "online";
    drawWhere();
  });
  const hereChanged = waySaved(hearWay, hereRadio, guided.transcription.chosen, () => {
    typedForgotten("transcription");
    if (savedWay === "online") save({ here: "transcribe" });
  });
  hereRadio.addEventListener("change", () => {
    drawWhere();
    hereChanged();
  });
  drawWhere();
  // The short list of models to download, each said by what it is good for (D37).
  const offered = element("ul", "offered");
  offered.id = "offered";
  offered.setAttribute("aria-label", words.offered_title);
  for (const model of shown.offered) {
    const item = element("li", "row");
    // Its own box to come back to: a control of its row gone, the focus stays in the row (D222, WCAG 2.4.3).
    item.id = `row-${model.file}`;
    item.dataset.offered = model.file;
    item.dataset.here = String(model.here);
    // D222: its name alone, its size beside its control, no host (the hosts are `docs/privacy.md`'s, security rule 1).
    item.dataset.name = spoken(model.file);
    item.dataset.bytes = String(model.bytes);
    item.dataset.size = size(model.bytes, words);
    item.dataset.used = String(model.used);
    item.dataset.recommended = String(model.recommended);
    const said_ = element("div", "said");
    said_.append(element("span", "name", item.dataset.name));
    if (model.good) said_.append(element("span", "says", model.good));
    item.append(said_, element("span", "state"));
    offered.append(item);
  }
  // The list read again when Settings open, with no button (D221): refused, said here once, under
  // the panel's fold so that it is seen folded too (#826).
  const refreshed = element("p", "says", listRefused ? words.offered_refresh_failed : "");
  refreshed.id = "offered-refreshed";
  refreshed.setAttribute("role", "status");
  // Folded at first (#782): a disclosure (ARIA APG), as « Avancé », left as the user leaves it when
  // the page is drawn again — a download running in it goes on either way.
  const offeredToggle = element("button", "disclose-advanced");
  offeredToggle.type = "button";
  offeredToggle.id = "offered-toggle";
  offeredToggle.setAttribute("aria-controls", "offered");
  offeredToggle.append(icon("chevron-right"), element("span", "", words.offered_title));
  const offeredPanel = [offered];
  const unfoldOffered = (now) => {
    offeredOpen = now;
    offeredToggle.setAttribute("aria-expanded", String(now));
    offeredToggle.firstChild.replaceWith(icon(now ? "chevron-down" : "chevron-right"));
    for (const part of offeredPanel) part.hidden = !now;
  };
  offeredToggle.addEventListener("click", () => unfoldOffered(!offeredOpen));
  unfoldOffered(offeredOpen);
  hereBox.append(offeredToggle, ...offeredPanel, refreshed);
  paintOffered(offered.children);
  // The voices' two files, on the meeting's page's own control (#1795): its size beside it, never twice on the card.
  const { name: voicesModel, here: voicesHere, left: voicesGone } = shown.voices_model;
  const voicesFetched = element("span", "voices-offer");
  const voicesFailed = element("p", "says");
  voicesFailed.id = "voices-fetch-said";
  voicesFailed.setAttribute("role", "status");
  const [voicesCards, voicesForm] = voicesPlaces(shown, words, locked, save, { state: voicesHere ? "ready" : "download", model: voicesModel, button: voicesFetched });
  paintVoicesCard(voicesFetched, voicesFailed);
  const minutesBlock = minutesRow(minutes, words, locked, () => save({ here: "write" }));
  minutesBlock.append(element("p", "says", words.models_note), ...servicesKept("minutes", shown, minutes.online, words, locked));
  // A block for each step (D223): who hears, who tells the voices apart — their question under their card —, who writes.
  const engineBlocks = [
    placeBlock("transcription", words.transcription, words.transcription_says, noLonger, hearWay, state, hereBox, service, spokenToggle, spokenPanel, ...servicesKept("transcription", shown, shown.hearing, words, locked)),
    placeBlock("voices", words.voices_step, words.voices_step_says, voicesCards, voicesFailed, voicesForm, voicesLeft(voicesGone, voicesModel), ...servicesKept("voices", shown, shown.telling, words, locked), told),
    minutesBlock,
  ];

  const more = element("section", "card group");
  more.append(element("h2", "", words.general_title));
  const remind = element("label", "row");
  const box = element("input");
  box.type = "checkbox";
  box.id = "reminder";
  box.setAttribute("role", "switch");
  box.checked = shown.reminder;
  box.disabled = locked;
  box.addEventListener("change", () => save({ reminder: box.checked }));
  const remindSaid = element("span", "said");
  remindSaid.append(element("span", "name", words.reminder[0]), element("span", "says", words.reminder[1]));
  remind.append(remindSaid, box);
  // J, K and « ? » (D128): a single key each, the user's to turn off (WCAG 2.2 SC 2.1.4).
  const single = element("label", "row");
  const singleBox = element("input");
  singleBox.type = "checkbox";
  singleBox.id = "single-keys";
  singleBox.setAttribute("role", "switch");
  singleBox.checked = shown.single_keys;
  singleBox.disabled = locked;
  singleBox.addEventListener("change", () => {
    singleKeys = singleBox.checked;
    save({ single_keys: singleBox.checked });
  });
  const singleSaid = element("span", "said");
  singleSaid.append(element("span", "name", words.single_keys[0]), element("span", "says", words.single_keys[1]));
  single.append(singleSaid, singleBox);
  // When another application takes the microphone (D30), as board 4 has it: offer to record,
  // or do nothing.
  const offer = element("div", "row");
  const offerSaid = element("label", "said");
  offerSaid.htmlFor = "offer";
  offerSaid.append(element("span", "name", words.offer[0]), element("span", "says", words.offer[1]));
  const offerPick = element("select");
  offerPick.id = "offer";
  offerPick.disabled = locked;
  for (const [value, text] of [["offer", words.offer_choices[0]], ["nothing", words.offer_choices[1]]]) {
    const option = element("option", "", text);
    option.value = value;
    offerPick.append(option);
  }
  offerPick.value = shown.offer ? "offer" : "nothing";
  offerPick.addEventListener("change", () => save({ offer: offerPick.value === "offer" }));
  offer.append(offerSaid, offerPick);
  // Started with the user's session (D32): the desktop's own entry, turned on or off here.
  const start = element("label", "row");
  const startBox = element("input");
  startBox.type = "checkbox";
  startBox.id = "autostart";
  startBox.setAttribute("role", "switch");
  startBox.checked = shown.autostart;
  // On Windows, held by the user or a policy (D84): shown as Windows holds it, never moved here.
  const held = { user: words.autostart_held[0], policy: words.autostart_held[1] }[shown.autostart_held];
  startBox.disabled = locked || held !== undefined;
  startBox.addEventListener("change", () => save({ autostart: startBox.checked }));
  const startSaid = element("span", "said");
  startSaid.append(element("span", "name", words.autostart[0]), element("span", "says", held ?? words.autostart[1]));
  start.append(startSaid, startBox);
  const keep = element("div", "row");
  const keepSaid = element("label", "said");
  keepSaid.htmlFor = "keep";
  keepSaid.append(element("span", "name", words.keep_audio[0]), element("span", "says", words.keep_audio[1]));
  const keepPick = element("select");
  keepPick.id = "keep";
  keepPick.disabled = locked;
  const days = new Set([7, 30, 90, 365]);
  if (shown.keep_audio !== "always") days.add(shown.keep_audio.days);
  const options = [
    ["always", words.keep_always],
    ...[...days].sort((a, b) => a - b).map((n) => [String(n), fill(words.keep_days, n)]),
    ["other", words.keep_other],
  ];
  for (const [value, text] of options) {
    const option = element("option", "", text);
    option.value = value;
    option.selected = shown.keep_audio === "always" ? value === "always" : value === String(shown.keep_audio.days);
    keepPick.append(option);
  }
  // Any number of days the file allows, typed when the list has not the one wanted.
  const other = element("input");
  other.id = "keep-other";
  other.type = "number";
  other.min = "1";
  other.max = "36500";
  other.hidden = true;
  other.disabled = locked;
  other.setAttribute("aria-label", words.keep_other);
  savedAsLeft(other, () => {
    const days = Number(other.value);
    if (other.value !== "" && Number.isInteger(days) && days >= 1 && days <= 36500) return save({ keep_audio: { days } });
    const said = document.getElementById("not-saved");
    said.textContent = fill(words.not_saved, fill(words.keep_not_days, other.value || "—"));
    said.hidden = false;
  });
  other.addEventListener("keydown", (event) => {
    if (event.key === "Enter") other.blur();
  });
  keepPick.addEventListener("change", () => {
    if (keepPick.value === "other") {
      other.hidden = false;
      other.focus();
      return;
    }
    save({ keep_audio: keepPick.value === "always" ? "always" : { days: Number(keepPick.value) } });
  });
  const keepPicks = element("div", "picks");
  keepPicks.append(keepPick, other);
  keep.append(keepSaid, keepPicks);
  // Where the sessions go: typed, or chosen in the system's own dialog.
  const where = element("div", "row folder");
  const whereSaid = element("label", "said");
  whereSaid.htmlFor = "sessions";
  whereSaid.append(element("span", "name", words.sessions_folder[0]), element("span", "says", words.sessions_folder[1]));
  const path = element("input");
  path.id = "sessions";
  path.type = "text";
  path.defaultValue = shown.sessions_said;
  path.disabled = locked;
  path.spellcheck = false;
  path.hidden = true;
  // Shown as the board says it — Dossier personnel / Kitokey —; a click makes it a path to type.
  const folderShown = pathShown(folderSaid(shown.sessions_said, words), shown.sessions_said, "sessions-shown");
  folderShown.type = "button";
  whereSaid.id = "sessions-label";
  folderShown.setAttribute("aria-labelledby", "sessions-label sessions-shown");
  folderShown.id = "sessions-shown";
  folderShown.disabled = locked;
  folderShown.addEventListener("click", () => {
    folderShown.hidden = true;
    path.hidden = false;
    path.focus();
    path.select();
  });
  savedAsLeft(path, () => save({ sessions: path.value.trim() }));
  // Enter says the folder is typed: the field lets go, which saves it.
  path.addEventListener("keydown", (event) => {
    if (event.key === "Enter") path.blur();
  });
  const choose = element("button", "button secondary", words.choose);
  choose.type = "button";
  choose.id = "choose-sessions";
  choose.disabled = locked;
  choose.addEventListener("click", async () => {
    const chosen = await window.__TAURI__.core.invoke("choose_folder");
    if (chosen !== null) save({ sessions: chosen });
  });
  where.append(whereSaid, folderShown, path, choose);
  // Every new summary written to a folder too (D109), typed or chosen as the meetings' folder is;
  // none, nowhere else. « Ne plus exporter » forgets it.
  const exporting = element("div", "row folder");
  const exportSaid = element("label", "said");
  exportSaid.htmlFor = "export-folder";
  exportSaid.id = "export-label";
  const exportHelp = element("span", "says", words.export_folder[1]);
  exportHelp.id = "export-help";
  exportSaid.append(element("span", "name", words.export_folder[0]), exportHelp);
  const exportPath = element("input");
  exportPath.id = "export-folder";
  exportPath.type = "text";
  exportPath.defaultValue = shown.export_said ?? "";
  exportPath.disabled = locked;
  exportPath.spellcheck = false;
  exportPath.hidden = true;
  const exportShown =
    shown.export_said === null ? element("button", "path none", words.export_none)
    : pathShown(folderSaid(shown.export_said, words), shown.export_said, "export-shown");
  exportShown.type = "button";
  exportShown.id = "export-shown";
  exportShown.setAttribute("aria-labelledby", "export-label export-shown");
  exportShown.disabled = locked;
  exportShown.addEventListener("click", () => {
    exportShown.hidden = true;
    exportPath.hidden = false;
    exportPath.focus();
    exportPath.select();
  });
  savedAsLeft(exportPath, () => save({ export: exportPath.value.trim() }));
  exportPath.addEventListener("keydown", (event) => {
    if (event.key === "Enter") exportPath.blur();
  });
  const exportChoose = element("button", "button secondary", words.choose);
  exportChoose.type = "button";
  exportChoose.id = "choose-export";
  exportChoose.disabled = locked;
  exportChoose.addEventListener("click", async () => {
    const chosen = await window.__TAURI__.core.invoke("choose_folder");
    if (chosen !== null) save({ export: chosen });
  });
  const exportStop = element("button", "button secondary", words.export_stop);
  exportStop.type = "button";
  exportStop.id = "export-stop";
  exportStop.disabled = locked;
  exportStop.hidden = shown.export_said === null;
  exportStop.addEventListener("click", () => save({ export: "" }));
  exporting.append(exportSaid, exportShown, exportPath, exportChoose, exportStop);
  // The shortcut: the desktop's to grant and to change; the page says which keys, and where.
  const keys = element("div", "row");
  const keysSaid = element("span", "said");
  keysSaid.append(element("span", "name", words.shortcut[0]), element("span", "says", `${words.shortcut[1]} ${words.shortcut_where}`));
  const granted = element("kbd", "keys", shown.shortcut ?? words.shortcut_none);
  granted.id = "shortcut";
  keys.append(keysSaid, granted);
  if (shown.shortcut_settings) {
    const open = element("button", "button secondary", words.shortcut_open);
    open.type = "button";
    open.id = "shortcut-settings";
    open.addEventListener("click", () =>
      window.__TAURI__.core.invoke("shortcut_settings").catch((why) => {
        keysSaid.lastChild.textContent = why;
      }),
    );
    keys.append(open);
  }
  // The language Kitokey speaks (D64): the system's by default, each other named in its own.
  const speaks = element("div", "row");
  const speaksSaid = element("label", "said");
  speaksSaid.htmlFor = "app-language";
  speaksSaid.append(element("span", "name", words.app_language[0]), element("span", "says", words.app_language[1]));
  const speaksPick = element("select");
  speaksPick.id = "app-language";
  speaksPick.disabled = locked;
  for (const [value, text] of [["", words.app_language_system], ...shown.languages.filter(([code]) => code === "fr" || code === "en")]) {
    const option = element("option", "", text);
    option.value = value;
    speaksPick.append(option);
  }
  speaksPick.value = shown.language ?? "";
  speaksPick.addEventListener("change", () => {
    // Drawn again in the language chosen: the choice keeps the focus.
    focusLanguage = true;
    save({ language: speaksPick.value });
  });
  speaks.append(speaksSaid, speaksPick);
  // The appearance (D98): the system's by default, or light or dark whatever the system says —
  // taken at once here, by the bar at its next look.
  const looks = element("div", "row");
  const looksSaid = element("label", "said");
  looksSaid.htmlFor = "appearance";
  looksSaid.append(element("span", "name", words.appearance[0]), element("span", "says", words.appearance[1]));
  const looksPick = element("select");
  looksPick.id = "appearance";
  looksPick.disabled = locked;
  ["system", "light", "dark"].forEach((value, at) => {
    const option = element("option", "", words.appearance_choices[at]);
    option.value = value;
    looksPick.append(option);
  });
  looksPick.value = shown.appearance;
  looksPick.addEventListener("change", () => {
    takeAppearance(looksPick.value);
    save({ appearance: looksPick.value });
  });
  looks.append(looksSaid, looksPick);
  // « Vérifier le son » (D88): the microphone and the meeting's sound, before a recording — the panel
  // the bar opens too.
  const check = element("div", "row");
  const checkSaid = element("span", "said");
  checkSaid.append(element("span", "name", words.check_sound), element("span", "says", words.check_sound_says));
  const checkButton = element("button", "button secondary with-icon");
  checkButton.type = "button";
  checkButton.id = "check-sound-open";
  checkButton.append(icon("audio-lines"), element("span", "", words.check_sound));
  checkButton.addEventListener("click", () => checkSound(words, checkButton));
  check.append(checkSaid, checkButton);
  // Outside Windows' package, no startup task: nothing offered (D84).
  // The single-key shortcuts (D128) are the whole window's, as its language and its look: « Général ».
  more.append(speaks, looks, single, ...(shown.autostart_offered ? [start] : []));


  // Last, for whoever looks into a failure: the developer mode (D29), folded at the bottom of
  // « Général » (D95) — a disclosure (ARIA APG), as the redo panel's « Avancé ».
  const toggle = element("button", "disclose-advanced");
  toggle.type = "button";
  toggle.id = "general-advanced";
  toggle.setAttribute("aria-controls", "general-advanced-panel");
  toggle.append(icon("chevron-right"), element("span", "", words.advanced_title));
  const advanced = element("div", "general-advanced");
  advanced.id = "general-advanced-panel";
  const unfold = (now) => {
    generalAdvanced = now;
    toggle.setAttribute("aria-expanded", String(now));
    toggle.firstChild.replaceWith(icon(now ? "chevron-down" : "chevron-right"));
    advanced.hidden = !now;
  };
  toggle.addEventListener("click", () => unfold(!generalAdvanced));
  unfold(generalAdvanced);
  const developer = element("label", "row");
  const developerBox = element("input");
  developerBox.type = "checkbox";
  developerBox.id = "developer";
  developerBox.setAttribute("role", "switch");
  developerBox.checked = shown.developer;
  developerBox.disabled = locked;
  developerBox.addEventListener("change", () => save({ developer: developerBox.checked }));
  const developerSaid = element("span", "said");
  developerSaid.append(element("span", "name", words.developer[0]), element("span", "says", words.developer[1]));
  developer.append(developerSaid, developerBox);
  advanced.append(developer);
  if (shown.developer) {
    // The logs' level, read at Kitokey's next start by the shell and its programs.
    const level = element("div", "row");
    const levelSaid = element("label", "said");
    levelSaid.htmlFor = "log-level";
    levelSaid.append(element("span", "name", words.log_level[0]), element("span", "says", words.log_level[1]));
    const levelPick = element("select");
    levelPick.id = "log-level";
    levelPick.disabled = locked;
    for (const [value, text] of [["info", words.log_info], ["debug", words.log_debug]]) {
      const option = element("option", "", text);
      option.value = value;
      option.selected = shown.log === value;
      levelPick.append(option);
    }
    levelPick.addEventListener("change", () => save({ log: levelPick.value }));
    level.append(levelSaid, levelPick);
    const logs = element("div", "row");
    const logsSaid = element("span", "said");
    logsSaid.setAttribute("role", "status");
    logsSaid.append(element("span", "name", words.logs[0]), element("span", "says", words.logs[1]));
    const openLogs = element("button", "button secondary", words.open_logs);
    openLogs.type = "button";
    openLogs.id = "open-logs";
    openLogs.addEventListener("click", () =>
      window.__TAURI__.core.invoke("open_logs").catch(() => {
        logsSaid.lastChild.textContent = words.logs_not_opened;
      }),
    );
    logs.append(logsSaid, openLogs);
    advanced.append(level, logs);
  }
  // « Refaire la configuration », for whoever wants the first run's questions again: under « Avancé » (D123).
  advanced.prepend(redo);
  // « À propos », last of « Général » (D123): the version, as `--version` says it (#1089), for support; the licence
  // and its source (PDR-0001); the components' licences (#1331); the privacy policy; how the updates come here.
  // Each link a closed address the shell opens (`about_open`): the page never hands it one.
  const about = element("section", "about");
  about.id = "about";
  const version = element("p", "says", `${words.version_said} ${shown.version}`);
  version.id = "app-version";
  about.append(element("h3", "", words.about_title), version, element("p", "says", words.about_licence));
  const links = element("div", "about-links");
  // A link not opened: why, said under them, as the calendar's link says it.
  const linkSaid = element("p", "says", "");
  linkSaid.setAttribute("role", "status");
  for (const [at, which] of ["source", "licences", "privacy"].entries()) {
    const link = element("button", "button secondary", words.about_links[at]);
    link.type = "button";
    link.id = `about-${which}`;
    link.addEventListener("click", async () => {
      linkSaid.textContent = "";
      try {
        await window.__TAURI__.core.invoke("about_open", { which });
      } catch (why) {
        linkSaid.textContent = why;
      }
    });
    links.append(link);
  }
  about.append(links, linkSaid);
  if (shown.updates) about.append(element("p", "says", words.about_updates[shown.updates === "store" ? 0 : 1]));
  more.append(toggle, advanced, about);
  // A row whose field is open and being typed in — a folder's path, a number of days — stays the one it is (#1843).
  const typedIn = document.activeElement?.matches("#sessions, #export-folder, #keep-other") ? document.activeElement : null;
  if (typedIn) typedIn.dataset.redrawn = "";
  const underTyping = (row) => typedIn && row.querySelector(`#${typedIn.id}`) ? typedIn.closest(".row") : row;
  // D123: a tab per subject, each setting of today in its own (ux-ia §2); « After a recording » its own, the formats under it (D246, D218's board 1). A tab its address, `#/settings/<tab>`,
  // followed by `replaceState`: no step in the history, and opening Settings rewrites nothing that is asked.
  const card = (title, ...rows) => {
    const made = element("section", "card group");
    made.append(element("h2", "", title), ...rows);
    return made;
  };
  const [recordingName, listeningName, afterName, sharingName, storageName, generalName] = words.settings_tabs;
  const tabs = tabsOf(
    "settings",
    words.settings,
    [
      ["recording", recordingName, card(recordingName, remind, check, offer, keys)],
      ["listening", listeningName, engineBlocks],
      ["after", afterName, [after, formatsSection(words, locked)]],
      ["sharing", sharingName, card(sharingName, sending, underTyping(exporting))],
      ["storage", storageName, [card(words.storage_title, underTyping(where), underTyping(keep)), reportsCard(shown, words, saved)]],
      ["general", generalName, more],
    ],
    settingsTab(),
    (key) => {
      // The first tab, opened as `#/settings`, keeps that address: only another tab writes its own.
      const asked = key === SETTINGS_TABS[0] && location.hash === "#/settings" ? "#/settings" : `#/settings/${key}`;
      if (location.hash === asked || !location.hash.startsWith("#/settings")) return;
      // The page drawn is the same: its address follows, so that the next drawing gives the focus back there (D101).
      if (drawnAddress === location.hash) drawnAddress = asked;
      history.replaceState(null, "", asked);
    },
  );
  const beside = element("div", "tabs-beside");
  beside.append(tabs.list, ...tabs.panels);
  parts.push(beside);
  const caretBack = caretKept("#settings .fields input");
  page.replaceChildren(...parts);
  if (typedIn) delete typedIn.dataset.redrawn;
  caretBack();
  if (focusLanguage) {
    focusLanguage = false;
    tabs.choose("general");
    document.getElementById("app-language")?.focus();
  }
}

