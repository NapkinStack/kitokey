"use strict";
// « Changer de modèle » for the minutes (D224, PDR-0012 decision 3; D218's screens 2 and 3): the page's modal dialog, its
// first step the curated models of the place — a card each, one « Recommandé » —, its second every other model the engine
// offers, a list. A native radio group a step (WAI-ARIA APG); nothing is kept before « Utiliser ce modèle ».

// One model's card: its name, its facts, and on this computer whether it is on the disk, with its deletion (D222) beside
// the radio's label — nothing interactive nested in it —, or how much it downloads. `gone`: once deleted; none, no deletion.
function modelCard(words, model, checked, used, gone) {
  const card = element("div", "option-card model-card");
  const label = element("label");
  const radio = element("input");
  Object.assign(radio, { type: "radio", name: "model-suggested", value: model.id, id: `model-suggested-${model.id}`, checked, disabled: !!model.locked });
  const said = element("span", "said");
  const title = element("span", "title", modelSaid(model.id));
  if (model.recommended) title.append(" ", element("span", "chip accent", words.model_recommended));
  const facts = element("span", "facts");
  const measured = model.bytes === null ? words.model_sizes[model.size] : size(model.bytes, words);
  for (const fact of [measured, words.model_speeds[model.speed], words.model_qualities[model.quality]]) facts.append(element("span", "says", fact));
  if (model.graphics) facts.append(element("span", "says", fill(words.model_graphics, model.graphics)));
  said.append(title, facts);
  if (model.bytes !== null) {
    const state = element("span", `chip ${model.here ? "success" : "neutral"}`);
    if (model.here) state.append(icon("check"));
    state.append(model.here ? words.model_on_disk : fill(words.engine_download, measured));
    said.append(state);
  }
  label.append(radio, said);
  card.append(label);
  if (model.here && gone) {
    Object.assign(card.dataset, { offered: model.id, name: modelSaid(model.id) });
    // What follows is said for the one in use alone: summaries wait for a model.
    if (used) card.dataset.by = "engine";
    const refused = element("span", "says");
    refused.setAttribute("role", "status");
    said.append(refused);
    card.append(deleteButton(card, measured, refused, gone));
  }
  return card;
}

// What a place offers for the minutes, from minutes_shown (`shown`): its curated models the engine has, then the ids of
// the rest; on this computer, the curated ones alone. A service's are asked with its key kept.
async function minutesOffered(shown, place, provider) {
  if (place === "here") return { cards: shown.cards.here ?? [], others: [] };
  const curated = shown.cards[shown.online.find((service) => service.address === provider)?.name] ?? [];
  const listed = await window.__TAURI__.core.invoke("minutes_models", { provider, key: null });
  return { cards: curated.filter((model) => listed.includes(model.id)), others: listed.filter((id) => !curated.some((model) => model.id === id)) };
}

// `cards`: the place's curated models; `others`: the ids of the rest; `used`: the id in use. No card, the list alone.
// `said`: how an id of the list is named; `deletes`: whether a card deletes its model (Settings alone). Answers the id chosen, or null: closed, or the one in use kept.
function chooseModel(words, { cards, others, used, title = words.model_choice_title, said = modelSaid, deletes = false }) {
  const back = document.activeElement;
  let picked = used;
  // Two of the list read the same without their maker or their date: each then says its id under its name (WCAG 2.4.6).
  const named = others.map(said);
  const twice = (id) => named.filter((name) => name === said(id)).length > 1;
  let step = cards.length && !others.includes(used) ? 0 : 1;
  const dialog = element("dialog", "dialog model-choice");
  const heading = element("h2", "", title);
  heading.id = "model-choice-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const steps = element("p", "steps");
  const body = element("div", "models");
  body.setAttribute("role", "radiogroup");
  const button = (id, text, kind, does) => {
    const made = element("button", `button ${kind}`, text);
    Object.assign(made, { type: "button", id });
    made.addEventListener("click", does);
    return made;
  };
  const actions = element("div", "actions");
  const toOthers = button("model-choice-others", fill(words.model_choice_others, others.length), "ghost", () => draw(1));
  const toCards = button("model-choice-back", words.first_back, "secondary", () => draw(0));
  const use = button("model-choice-use", words.model_choice_use, "primary", () => close(picked === used ? null : picked));
  const cancel = button("model-choice-cancel", words.send_cancel, "secondary", () => close(null));
  toOthers.classList.add("first");
  toCards.classList.add("first");
  actions.append(toOthers, toCards, cancel, use);
  const draw = (to) => {
    step = to;
    steps.replaceChildren(...words.model_choice_steps.map((said, index) => {
      const one = element(index === step ? "b" : "span", "", `${index + 1} · ${said}`);
      if (index === step) one.setAttribute("aria-current", "step");
      return one;
    }));
    steps.hidden = !cards.length || !others.length;
    body.className = step === 0 ? "models option-cards two" : "models list";
    body.setAttribute("aria-label", words.model_choice_steps[step]);
    body.replaceChildren(...(step === 0 ? cards.map((model) => modelCard(words, model, model.id === picked, model.id === used, deletes && (async () => {
      model.here = false;
      draw(0);
      document.getElementById(`model-suggested-${model.id}`)?.focus();
      // The page behind says so too: this model to download again.
      await readMakings();
      await refresh();
    })))
      : others.map((id) => choice("model-other", id, [said(id), twice(id) ? id : ""], id === picked, false))));
    toOthers.hidden = step === 1 || !others.length;
    toCards.hidden = step === 0 || !cards.length;
    use.disabled = !body.querySelector("input:checked");
    (body.querySelector("input:checked") ?? body.querySelector("input:enabled") ?? cancel).focus();
  };
  body.addEventListener("change", (event) => {
    picked = event.target.value;
    use.disabled = false;
  });
  dialog.append(heading, steps, body, actions);
  document.body.append(dialog);
  let answered;
  const answer = new Promise((resolve) => (answered = resolve));
  const close = (said) => {
    dialog.close();
    dialog.remove();
    // The page may have been drawn again behind: the same button by its id (D101).
    const opener = back?.isConnected ? back : document.getElementById(back?.id);
    opener?.focus();
    // close() gave it the focus without scrolling, and focus() then does nothing: its ring brought whole into the window (D157).
    opener?.scrollIntoView({ block: "nearest" });
    answered(said);
  };
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    close(null);
  });
  roundTheDialog(dialog);
  dialog.showModal();
  draw(step);
  return answer;
}
