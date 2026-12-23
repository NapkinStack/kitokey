// Where each step runs, wherever an engine is offered — Settings, a meeting's « Refaire… » — (D223, D225): a fieldset per
// step, named by its title; each card a native radio in its label, its state on the card itself, its model and its
// button under it. The radios give the group and the arrow keys (WAI-ARIA APG, Radio Group: the native control first).
// It uses the window's own `element`, `fill`, `icon` and `size` (window.js).

// D223 (PDR-0012): where a step runs — this computer, or an online service or the person's own server —, the same cards
// for every step, in a fieldset named by the step's title. `here` and `online`: { state, bytes, model, button }, their
// button outside the label (nothing interactive nested in a radio's name); `online.locked`: no choice, its button alone
// can be used, `online.says` in place of what leaves. No `online` (the voices, until D239): one card, no radio and no
// « Par défaut » where nothing is chosen. `usual`: the card marked « Par défaut ». Returns the group and its two radios.
function placeCards({ job, path, words, here, online, way, locked, usual = "here" }) {
  const box = element("fieldset", "engine-cards two");
  box.id = `engine-cards-${job}`;
  box.dataset.job = job;
  box.setAttribute("aria-labelledby", `${path}-title`);
  const chips = {
    ready: () => words.engine_ready,
    download: (bytes) => (bytes ? fill(words.engine_download, size(bytes, words)) : words.engine_download_unsized),
    setup: () => words.engine_to_set_up,
  };
  const card = (at, name, where, { state = "none", bytes, model, button, locked: off = locked }) => {
    const made = element("div", online ? "engine-card" : "engine-card sole");
    Object.assign(made.dataset, { job, state, where: at });
    const label = online ? element("label") : made;
    const radio = online ? element("input") : null;
    if (radio) {
      Object.assign(radio, { type: "radio", name: `${path}-where`, value: at, id: `${path}-${at}`, checked: way === at, disabled: off });
      label.append(radio);
    }
    label.append(element("span", "name", name));
    if (radio && at === usual) label.append(element("span", "default chip accent", words.engine_default));
    label.append(element("span", "where", where));
    if (chips[state]) {
      const chip = element("span", `state chip ${state === "ready" ? "success" : "neutral"}`, chips[state](bytes));
      if (state === "ready") chip.prepend(icon("check"));
      label.append(chip);
    }
    if (radio) made.append(label);
    if (model || button) {
      const line = element("div", "model");
      if (model) line.append(element("b", "", model));
      if (button) line.append(button);
      made.append(line);
    }
    return [made, radio];
  };
  const [hereCard, hereRadio] = card("here", words.engine_here, words.place_nothing_leaves, here);
  box.append(hereCard);
  if (!online) return [box, null, null];
  // A server of the person's own on this computer: nothing leaves, whatever the card's kind.
  const leaves = online.says ? online.says : online.leaves === false ? words.place_nothing_leaves : job === "write" ? words.place_text_leaves : words.place_sound_leaves;
  const [onlineCard, onlineRadio] = card("online", words.place_online, leaves, online);
  box.append(onlineCard);
  return [box, hereRadio, onlineRadio];
}

// A step's block (D223): its title, what it does, its cards, then what they open.
function placeBlock(path, title, says, cards, ...rest) {
  const block = element("section", "card group");
  const heading = element("h2", "", title);
  heading.id = `${path}-title`;
  block.append(heading, element("p", "says", says), cards, ...rest);
  return block;
}
