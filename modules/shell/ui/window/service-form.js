"use strict";
// A step's service, set up in Settings (D294; D218's board 10): the transcription's, the voices' and the minutes' form are
// this one. « Vérifier et enregistrer » tries what the form shows — the address asked is the one written, with the key
// typed for it — and keeps it once it answered; « Annuler » leaves what was saved.

// What a check said, on the page as it is now, drawn again meanwhile or not.
function checkSays(path, tried) {
  guided[path].tried = tried;
  const line = document.getElementById(`${path}-service-said`);
  if (line) line.textContent = tried.said;
  const button = document.getElementById(`${path}-check`);
  if (button) waiting(button, tried.asking);
}

// A line's words, changed where they stand while the form changes height: replaced as `textContent` does, WebKitGTK lays the
// page out once with the line empty, and at the page's end it scrolls back by that line (#944, D101).
function wordsIn(line, text) {
  if (line.firstChild) line.firstChild.data = text;
  else line.textContent = text;
}

// The word a transcription's service asks for in its form (D43): nothing of a meeting is sent before the user agreed to its
// host; a host on this computer needs none (#859). Ticked only for the host already agreed to.
function hearingConsent(shown, words, locked) {
  const row = element("label", "row");
  const box = element("input");
  box.type = "checkbox";
  box.id = "transcription-agreed";
  // A box ticked is no text being typed: the page still comes back when the window does.
  box.defaultValue = box.value;
  box.disabled = locked;
  const said = element("span", "says");
  row.append(box, said);
  let asked = null;
  const host = (now) => {
    row.hidden = isHere(now);
    if (now === asked) return;
    asked = now;
    wordsIn(said, fill(words.service_agree, now || "—"));
    box.checked = !!shown.transcription_agreed && shown.transcription_agreed === now;
  };
  // An address that is none is the shell's to refuse, in its own words.
  const missing = (address) => {
    if (box.checked || isHere(asked) || keyHost(address) === address) return null;
    box.focus();
    return fill(words.service_agree_first, asked);
  };
  return { row, host, given: () => box.checked, missing };
}

// The form of `path`, under its two `cards`. `named`: the services offered by name, `saved`: the one in use, { address,
// model }, or null, `keyKept` when a key is kept for it. `list(index, key)`: a named service's models; `reads`: that list is public, read as the form opens,
// else asked with the key as it is checked. `first`: the model proposed of a list, where one is recommended.
// `consent`: a word asked in the form before anything is tried, { row, host(host), given(), missing(address) }.
// `warned(asked, answer)`: a warning read once the trial passed, false when declined. `drawn`: the cards' own drawing;
// `here`: this computer chosen back. Returns the form.
function serviceForm({ path, words, locked, named, saved, keyKept = false, cards, hereRadio, awayRadio, setup, list, reads = false, first = () => null, consent = null, warned = null, redoWarns, drawn = () => {}, here }) {
  const { invoke } = window.__TAURI__.core;
  const { chosen, answers } = guided[path];
  // Come from one meeting's « Refaire… »: the service is that meeting's alone (D250).
  const awaiting = redoAwaits?.step === path ? redoAwaits : null;
  const preset = named.findIndex((service) => service.address === saved?.address);
  const own = saved !== null && preset < 0;

  const [serviceWrap, servicePick] = guidedList(`${path}-service`, words.service_name, locked);
  named.forEach((service, index) => guidedOption(servicePick, String(index), service.name));
  // A server of one's own, after the services named (D295): its address and its model are asked, never « Avancé ».
  guidedOption(servicePick, "own", words.service_own);
  servicePick.value = chosen.service ?? (own ? "own" : String(Math.max(preset, 0)));
  const isOwn = () => servicePick.value === "own";
  const service = () => (isOwn() ? null : named[Number(servicePick.value)]);
  serviceMarked(servicePick, () => service()?.name);
  const [keyWrap, key] = guidedField(`${path}-key`, words.service_key, "password", "", locked);
  key.autocomplete = "off";
  const [modelsWrap, models] = guidedList(`${path}-models`, words.service_model, locked);
  chosenKeeps(path, models, () => servicePick.value);
  const listSaid = element("p", "says");
  listSaid.id = `${path}-list-said`;
  listSaid.setAttribute("role", "status");
  const [addressWrap, address] = guidedField(`${path}-provider`, words.service_address, "url", own ? saved.address : "", locked);
  const [modelWrap, model] = guidedField(`${path}-model`, words.service_model, "text", own ? saved.model : "", locked);
  for (const input of [address, model]) typedKept(path, input);
  address.placeholder = "https://";
  const [toggle, advanced, advancedShown] = guidedAdvanced(path, words, isOwn, [modelWrap]);
  // What is hidden is not what is asked (#963): a service named is asked at its own address, with its model chosen.
  const provider = () => (isOwn() ? address.value.trim() : service().address);
  const typedModel = () => (guided[path].advanced || isOwn() ? model.value.trim() : "");
  const keyNow = () => keyFor(provider(), named, servicePick.value);
  const keyed = keysTyped(path, key, keyNow);

  // The model saved with the service shown, and the one its list opens on: chosen there and not saved yet, else the one
  // saved — said still when the list names it no more, never another in its place (D251) —, else the one recommended.
  const savedThere = () => (saved && preset >= 0 && Number(servicePick.value) === preset ? saved.model : null);
  const opensOn = (names) => {
    const pending = chosen.models?.[servicePick.value];
    if (names.includes(pending)) return pending;
    return savedThere() ?? [first(service()), names[0]].find((id) => names.includes(id)) ?? "";
  };
  const listed = () => {
    const answer = answers.get(servicePick.value);
    listSaid.textContent = answer?.said ?? "";
    const names = isOwn() ? [] : answer?.models ?? [];
    const kept = !isOwn() && savedThere() && !names.includes(savedThere()) ? [savedThere()] : [];
    models.replaceChildren();
    for (const id of [...kept, ...names]) guidedOption(models, id, modelSaid(id));
    if (kept.length && names.length) models.options[0].disabled = true;
    if (models.length) models.value = opensOn(names);
    modelsWrap.hidden = models.length === 0;
  };
  // Said on the page as it is now, drawn again meanwhile or not.
  const answered = (index, answer) => {
    if (answer) answers.set(index, answer);
    else answers.delete(index);
    document.getElementById(`${path}-service`)?.dispatchEvent(new Event("listed"));
  };
  servicePick.addEventListener("listed", listed);
  const read = async () => {
    listed();
    const index = servicePick.value;
    if (!reads || !awayRadio.checked || locked || isOwn() || answers.has(index)) return;
    answered(index, { said: words.voices_listing, models: null });
    try {
      answered(index, { said: "", models: await list(Number(index), null) });
    } catch (why) {
      answered(index, { said: why, models: null });
      // Not read: asked again the next time the form opens or the service is chosen.
      answers.delete(index);
    }
  };

  const said = element("p", "says", guided[path].tried.said);
  said.id = `${path}-service-said`;
  said.setAttribute("role", "status");
  const sends = element("p", "says");
  sends.id = `${path}-test-sends`;
  const cancel = guidedButton(`${path}-cancel`, words.trash_cancel, locked);
  const check = guidedButton(`${path}-check`, words.voices_check, locked);
  waiting(check, guided[path].tried.asking);
  const says = (sentence) => checkSays(path, { said: sentence, asking: false });
  // What the form shows changed: its key, its models, its word asked and where the check goes.
  const paint = () => {
    addressWrap.hidden = !isOwn();
    advancedShown();
    key.placeholder = keyKept && provider() === saved?.address ? words.key_kept : "";
    keyed.shown();
    const host = keyHost(provider());
    wordsIn(sends, isHere(host) ? words.test_sends_here : fill(words.test_sends, host || "—"));
    consent?.host(host);
    if (consent && awaiting) consent.row.hidden = true;
  };

  check.addEventListener("click", async () => {
    const [index, keyId, mine] = [servicePick.value, keyNow(), { said: words.testing, asking: true }];
    const asked = { provider: provider(), model: typedModel(), key: keyed.typed(keyId) };
    const agreed = consent?.given();
    const missing = awaiting ? null : consent?.missing(asked.provider);
    const seen = modelsWrap.hidden ? "" : models.value;
    if (missing) return says(missing);
    // An answer for what the form shows no more, or for Settings left, says and keeps nothing.
    const over = () => guided[path].tried !== mine || !document.getElementById(`${path}-check`);
    if (isOwn() || reads) asked.model ||= isOwn() ? "" : models.value;
    if ((isOwn() || reads) && !asked.model) {
      says(words.service_model_named);
      return (modelsWrap.hidden ? model : models).focus();
    }
    checkSays(path, mine);
    let answer;
    try {
      // A named service's key first, by its list: refused, its trial is not asked for.
      if (!isOwn() && !reads) {
        let names;
        try {
          names = await list(Number(index), asked.key);
        } catch (why) {
          if (over()) return;
          answered(index, null);
          return says(why);
        }
        if (over()) return;
        answered(index, { said: "", models: names });
        // For one meeting, the form is left once kept: a model not seen yet is shown first, and kept by the next press (D295).
        if (awaiting && !asked.model && names.length && opensOn(names) !== seen) {
          says(words.service_model_choose);
          return document.getElementById(`${path}-models`)?.focus();
        }
        asked.model ||= opensOn(names);
        if (!asked.model) return says(words.service_model_named);
      }
      answer = await invoke(`${path}_tried`, asked);
    } catch (why) {
      if (!over()) says(why);
      return;
    }
    if (over()) return;
    says("");
    if (!awaiting && warned && !(await warned(asked, answer))) return;
    let notKept;
    try {
      notKept = awaiting ? await redoKeeps(words, awaiting, asked.provider, asked.model, asked.key, redoWarns)
        : await settingsSaved(() => invoke(`${path}_saved`, { ...asked, ...(consent || warned ? { agreed: agreed ?? answer } : {}) }));
    } catch (why) {
      return says(fill(words.not_saved, why));
    }
    if (notKept === undefined) return;
    if (notKept === null) {
      keyed.forget(keyId);
      delete chosen.typed;
    }
    for (const kept of ["way", "service", "models"]) delete chosen[kept];
    guided[path].tried.said = notKept === null ? "" : fill(words.key_not_kept, notKept);
    await refresh();
    if (notKept === null) redoBack(path);
  });

  const form = element("div", "fields");
  form.id = `${path}-away`;
  const actions = element("div", "actions");
  actions.append(cancel, check);
  form.append(...(awaiting ? [redoForOne(words, path, servicePick)] : []), serviceWrap, addressWrap, keyWrap, modelsWrap, listSaid, toggle, advanced,
    ...(consent ? [consent.row] : []), sends, said, actions);
  // Written again while a check asks: its answer is of what was there.
  form.addEventListener("input", () => guided[path].tried.asking && says(""));
  const place = () => {
    form.hidden = !awayRadio.checked;
    setup.hidden = awayRadio.checked;
    drawn();
    if (awayRadio.checked) read();
  };
  servicePick.addEventListener("change", () => {
    chosen.service = servicePick.value;
    paint();
    says("");
    read();
  });
  address.addEventListener("input", paint);
  setup.addEventListener("click", () => {
    awayRadio.click();
    servicePick.focus();
  });
  awayRadio.addEventListener("change", () => {
    chosen.way = "online";
    place();
  });
  const forgotten = () => {
    typedForgotten(path);
    says("");
  };
  const hereChanged = waySaved(cards, hereRadio, chosen, () => {
    forgotten();
    if (saved) here();
  });
  hereRadio.addEventListener("change", () => {
    place();
    hereChanged();
  });
  // « Annuler »: what is saved is shown again, the focus on the card it chose; nothing was kept.
  cancel.addEventListener("click", async () => {
    forgotten();
    for (const kept of ["way", "service", "models"]) delete chosen[kept];
    guided[path].advanced = null;
    (saved ? awayRadio : hereRadio).focus();
    await refresh();
  });
  paint();
  place();
  return form;
}
