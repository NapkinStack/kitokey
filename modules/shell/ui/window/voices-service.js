"use strict";
// Who tells the voices, in Settings (D239, D218's boards 1 and 10): this computer, saved at once, or a service —
// OpenRouter, Mistral, or an address of one's own under « Avancé » —, tried before it is saved, a warning read first.

// What « Vérifier et enregistrer » said last, and whether it still asks: kept while Settings are drawn again.
let voicesTry = { said: "", asking: false };

// The voices' two cards and the service's form. `here`: this computer's card, as `placeCards` takes it.
function voicesPlaces(shown, words, locked, save, here) {
  const { invoke } = window.__TAURI__.core;
  const { chosen, answers } = guided.voices;
  const saved = shown.voices_service;
  // Come from « Refaire les voix »: the service is that meeting's alone (D250).
  const awaiting = redoAwaits?.step === "voices" ? redoAwaits : null;
  const preset = shown.telling.findIndex((service) => service.address === saved?.address);
  const own = saved !== null && preset < 0;
  const setup = guidedButton("voices-setup", words.place_set_up, locked);
  setup.classList.add("small");
  const [cards, hereRadio, awayRadio] = placeCards({
    job: "voices", path: "voices", words, locked, here, way: chosen.way ?? (saved ? "online" : "here"),
    online: saved ? { state: "ready", model: modelSaid(saved.model), button: setup, leaves: !isHere(keyHost(saved.address)) } : { state: "setup", button: setup },
  });

  const [serviceWrap, servicePick] = guidedList("voices-service", words.service_name, locked);
  shown.telling.forEach((service, index) => guidedOption(servicePick, String(index), service.name));
  servicePick.value = chosen.service ?? String(Math.max(preset, 0));
  const service = () => shown.telling[Number(servicePick.value)];
  serviceMarked(servicePick, () => service()?.name);
  const [keyWrap, key] = guidedField("voices-key", words.service_key, "password", "", locked);
  key.autocomplete = "off";
  const [modelsWrap, models] = guidedList("voices-models", words.service_model, locked);
  chosenKeeps("voices", models, () => servicePick.value);
  const listSaid = element("p", "says");
  listSaid.id = "voices-list-said";
  listSaid.setAttribute("role", "status");
  const [addressWrap, address] = guidedField("voices-provider", words.service_address, "url", own ? saved.address : "", locked);
  const [modelWrap, model] = guidedField("voices-model", words.service_model, "text", own ? saved.model : "", locked);
  for (const input of [address, model]) typedKept("voices", input);
  const [toggle, advanced] = guidedAdvanced("voices", words, own, [addressWrap, modelWrap]);
  // « Avancé » folded, what it hides is not what is saved (#963): the service above is, with its model chosen.
  const typedAddress = () => (guided.voices.advanced ? address.value.trim() : "");
  const provider = () => typedAddress() || service().address;
  const named = () => (guided.voices.advanced && model.value.trim()) || (typedAddress() ? "" : models.value);
  const keyNow = () => keyFor(typedAddress(), service().address, servicePick.value);
  const keyed = keysTyped("voices", key, keyNow);

  // The models that tell voices, read once the form is open: the service's own list, or its cause and what to do.
  const listed = () => {
    const answer = answers.get(servicePick.value);
    listSaid.textContent = answer?.said ?? "";
    const names = answer?.models ?? [];
    const kept = saved && preset === Number(servicePick.value) && !names.includes(saved.model) ? [saved.model] : [];
    models.replaceChildren();
    for (const id of [...kept, ...names]) guidedOption(models, id, modelSaid(id));
    chosenKept("voices", models, servicePick.value, saved?.model);
    modelsWrap.hidden = models.length === 0;
    address.placeholder = service().address;
  };
  const read = async () => {
    listed();
    const asked = servicePick.value;
    if (!awayRadio.checked || locked || answers.has(asked)) return;
    answers.set(asked, { said: words.voices_listing, models: null });
    listed();
    let answer;
    try {
      answer = { said: "", models: await invoke("voices_models", { index: Number(asked) }) };
    } catch (why) {
      answer = { said: why, models: null };
    }
    answers.set(asked, answer);
    // Said on the page as it is now, drawn again meanwhile or not.
    document.getElementById("voices-service")?.dispatchEvent(new Event("listed"));
    // Not read: asked again the next time the form opens or the service is chosen.
    if (answer.models === null) answers.delete(asked);
  };
  servicePick.addEventListener("listed", listed);

  const said = element("p", "says");
  said.id = "voices-service-said";
  said.setAttribute("role", "status");
  said.textContent = voicesTry.said;
  const sends = element("p", "says");
  sends.id = "voices-test-sends";
  const paintSends = () => (sends.textContent = isHere(keyHost(provider())) ? words.test_sends_here : fill(words.test_sends, keyHost(provider())));
  const cancel = guidedButton("voices-cancel", words.trash_cancel, locked);
  const check = guidedButton("voices-check", words.voices_check, locked);
  waiting(check, voicesTry.asking);
  const says = (sentence, asking = false) => {
    voicesTry = { said: sentence, asking };
    const line = document.getElementById("voices-service-said");
    if (line) line.textContent = sentence;
    const button = document.getElementById("voices-check");
    if (button) waiting(button, asking);
  };
  check.addEventListener("click", async () => {
    if (!named()) {
      says(words.service_model_named);
      return (typedAddress() || modelsWrap.hidden ? model : models).focus();
    }
    const keyId = keyNow();
    const asked = { provider: provider(), model: named(), key: keyed.typed(keyId) };
    says(words.testing, true);
    let warned;
    try {
      warned = await invoke("voices_tried", asked);
    } catch (why) {
      return says(why);
    }
    says("");
    // Settings left meanwhile: nothing is asked over another page, and nothing is saved.
    if (!document.getElementById("voices-check")) return;
    if (!awaiting && warned && !(await voicesWarned(shown, words, asked.provider))) return;
    let notKept;
    try {
      notKept = awaiting ? await redoKeeps(words, awaiting, asked.provider, asked.model, asked.key, (address) => voicesWarned(shown, words, address))
        : await settingsSaved(() => invoke("voices_saved", { ...asked, agreed: warned }));
    } catch (why) {
      return says(fill(words.not_saved, why));
    }
    if (notKept === undefined) return;
    if (notKept === null) {
      keyed.forget(keyId);
      delete chosen.typed;
    }
    delete chosen.way;
    voicesTry.said = notKept === null ? "" : fill(words.key_not_kept, notKept);
    await refresh();
    if (notKept === null) redoBack("voices");
  });

  const form = element("div", "fields");
  form.id = "voices-away";
  const actions = element("div", "actions");
  actions.append(cancel, check);
  form.append(...(awaiting ? [redoForOne(words, "voices", servicePick)] : []), serviceWrap, keyWrap, modelsWrap, listSaid, toggle, advanced, sends, said, actions);
  const drawWhere = () => {
    form.hidden = !awayRadio.checked;
    setup.hidden = awayRadio.checked;
    if (awayRadio.checked) read();
  };
  servicePick.addEventListener("change", () => {
    chosen.service = servicePick.value;
    says("");
    keyed.shown();
    read();
    paintSends();
  });
  address.addEventListener("input", () => {
    keyed.shown();
    paintSends();
  });
  toggle.addEventListener("click", () => {
    keyed.shown();
    paintSends();
  });
  setup.addEventListener("click", () => {
    awayRadio.click();
    servicePick.focus();
  });
  awayRadio.addEventListener("change", () => {
    chosen.way = "online";
    drawWhere();
  });
  const forgotten = () => {
    typedForgotten("voices");
    says("");
  };
  const hereChanged = waySaved(cards, hereRadio, chosen, () => {
    forgotten();
    if (saved) save({ here: "voices" });
  });
  hereRadio.addEventListener("change", () => {
    drawWhere();
    hereChanged();
  });
  // « Annuler »: what is saved is shown again, the focus on the card it chose; nothing was kept.
  cancel.addEventListener("click", async () => {
    forgotten();
    for (const kept of ["way", "service", "models"]) delete chosen[kept];
    guided.voices.advanced = null;
    (saved ? awayRadio : hereRadio).focus();
    await refresh();
  });
  drawWhere();
  paintSends();
  return [cards, form];
}

// The warning before a service first gets a call's sound (D239, ADR-0013): to which address, whose voices, what never
// leaves, and what Kitokey cannot promise. True once accepted.
function voicesWarned(shown, words, address, confirm = words.voices_warn_accept) {
  const says = [words.voices_warn_sound];
  if (address === shown.telling[0].address) says.push(words.voices_warn_openrouter);
  says.push(words.voices_warn_terms);
  return ask({ title: fill(words.voices_warn_title, keyHost(address)), says, cancel: words.trash_cancel, confirm });
}
