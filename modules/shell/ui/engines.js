// D122: one engine card, wherever an engine is offered — Settings and the first run (« Auto » first),
// a meeting's Refaire (« Par défaut », Settings' own, first). Its markup is D120's (agreed with lina,
// 2026-11-26): a fieldset per job, its legend the job, each card a native radio in its label, the
// card's state and where it runs on the card itself, its id, address and size behind « Détails ».
// D145: a card's face says what it does and where — « Auto, sur cet ordinateur », the others by
// role —, a service's name in a caption; never a model's id, a host or an engine's name.
// The radios give the group and the arrow keys (WAI-ARIA APG, Radio Group: the native control first).
// Drawn from models_offered (`offered`) and services_offered's (`services`): nothing read here.
// It uses the window's own `element`, `fill`, `size`, `spoken`, `modelSaid` and `disclosureGlyph` (window.js).

// One card. `value` is what its radio stands for — "" for « Auto » or « Par défaut » —, `state` one of
// ready, download, key; `at`: here or online.
function engineCard(job, group, { engine, value, name, at, state, said, facts, mark, details, checked }) {
  const card = element("div", "engine-card");
  Object.assign(card.dataset, { engine, job, state, where: at });
  const label = element("label");
  const radio = element("input");
  radio.type = "radio";
  radio.name = group;
  radio.value = value;
  radio.checked = checked;
  label.append(radio, element("span", "name", name));
  // « Par défaut » and the state are D120's chips: the default in the accent, ready a success, any other neutral — a
  // service not set up is something to do, not a fault (D222).
  if (mark) label.append(element("span", "default chip accent", mark));
  // Where it runs, unless the card's name already says it (« Sur cet ordinateur », the coordinator's audit of #1307).
  const where = said.where ?? (at === "online" ? said.online : said.here);
  if (where !== name) label.append(element("span", said.caption ? "where caption" : "where", where));
  label.append(element("span", `state chip ${state === "ready" ? "success" : "neutral"}`, said.state));
  if (facts) label.append(element("span", "facts", facts));
  const more = element("details");
  // Its « Détails » led by the window's one disclosure glyph (D156), as « Détails de la réunion » is.
  const summary = element("summary", "", said.details);
  summary.prepend(disclosureGlyph());
  more.append(summary, ...details.filter(Boolean).map((line) => element("p", "detail", line)));
  card.append(label, more);
  return card;
}

// Each group of radios its own name: radios of one name with no form are one group in the whole
// document, and two groups on one page — a dialog over Settings — would uncheck each other.
let engineGroups = 0;

function engineCards({ job, offered, words, scope, services = [] }) {
  const group = `engine-${job}-${(engineGroups += 1)}`;
  const box = element("fieldset", "engine-cards");
  box.dataset.job = job;
  box.append(element("legend", "", job === "write" ? words.engine_write : words.engine_transcribe));
  const writing = job === "write";
  const stateSaid = (state, bytes) =>
    state === "ready" ? words.engine_ready
    : state === "download" ? (bytes ? fill(words.engine_download, size(bytes, words)) : words.engine_download_unsized)
    : words.engine_to_set_up;
  const said = (state, bytes, where, caption = false) => ({
    here: words.engine_here, online: words.engine_online, where, caption, state: stateSaid(state, bytes), details: words.engine_details,
  });
  const auto = writing ? offered.auto_writing : offered.auto_hearing;
  const autoSaid = said(auto.state, auto.bytes, words.engine_here);
  // Kitokey's own engine on this computer (D219); a service by its role, its name in the caption; an address no
  // service names is the person's own server.
  const ownEngine = (address) => writing && address === auto.provider;
  const served = (address) => {
    if (ownEngine(address)) return { name: words.engine_here, caption: null };
    const service = services.find((known) => known.address === address);
    return service ? { name: words.engine_online_kind, caption: service.name } : { name: words.engine_yours, caption: null };
  };
  // Behind « Détails », a server's address — never Kitokey's own engine's marker, the address of no server (D145, D219).
  const address = (provider) => (ownEngine(provider) ? null : provider);
  const autoDetails = [auto.model, writing ? address(auto.provider) : null, auto.bytes ? size(auto.bytes, words) : null];
  const cards = [];
  if (scope === "first") {
    // The first run: three cards by kind, no list of models (mock-up v6, the decider's).
    const online = services.length > 0 ? "ready" : "setup";
    cards.push(
      { engine: "auto", value: "", name: words.engine_auto, at: "here", state: auto.state, said: autoSaid, facts: words.engine_auto_says, mark: words.engine_default, details: autoDetails, checked: true },
      { engine: "local", value: "local", name: words.engine_here, at: "here", state: auto.state, said: said(auto.state, auto.bytes), facts: words.engine_here_says, details: autoDetails, checked: false },
      { engine: "online", value: "online", name: words.engine_online_kind, at: "online", state: online, said: said(online), facts: writing ? words.engine_online_says : words.engine_online_hears_says, details: services.map((service) => service.name), checked: false },
    );
  } else {
    // The meeting's own choice — unless it is gone, or a service while it is confidential: then « Par défaut », the
    // dialog saying why (D91).
    const step = writing ? "minutes" : "transcription";
    const usable = scope === "meeting" && !(offered.gone ?? []).some((one) => one.step === step) && !(offered.unused ?? []).includes(step);
    const own = usable ? (writing ? offered.chosen.minutes : offered.chosen.transcription) : null;
    const ownValue = own ? modelValue(writing ? "minutes" : "transcription", own) : "";
    // Settings' choice, as one value: none named is « Auto ».
    const settingsValue = writing
      ? (offered.minutes_provider && offered.minutes_model ? modelValue("minutes", { provider: offered.minutes_provider, model: offered.minutes_model }) : "")
      : offered.engine === "speechanalyzer" ? modelValue("transcription", { engine: "speechanalyzer" })
      : offered.engine === "service" && offered.transcription_model ? modelValue("transcription", { engine: "service", provider: offered.transcription_provider, model: offered.transcription_model })
      : offered.model === auto.model ? "" : modelValue("transcription", { engine: "whisper", model: offered.model });
    const chosen = scope === "meeting" ? ownValue : settingsValue;
    const card = (engine, value, name, at, state, details, extra = {}, caption = null) =>
      cards.push({ engine, value, name, at, state, said: caption ? said(state, null, caption, true) : said(state), details, checked: value === chosen, ...extra });
    // Settings' own engine, by its role (D145).
    const settingsRole = !writing ? (offered.engine === "speechanalyzer" ? { name: words.engine_apple } : offered.engine === "service" ? served(offered.transcription_provider) : { name: words.engine_here })
      : served(offered.minutes_provider);
    if (scope === "meeting") {
      // Settings' own, first, marked: what the meeting is made by when it chose none.
      const named = settingsValue === "" ? words.engine_auto : settingsRole.name;
      const at = writing && settingsValue !== "" && !ownEngine(offered.minutes_provider) ? "online" : "here";
      const settingsDetails = writing ? [offered.minutes_model, address(offered.minutes_provider)] : [offered.engine === "service" ? offered.transcription_model : offered.model];
      card(settingsValue === "" ? "auto" : "settings", "", named, at, settingsValue === "" ? auto.state : "ready", settingsValue === "" ? autoDetails : settingsDetails,
        { mark: words.engine_default, said: settingsValue === "" ? autoSaid : settingsRole.caption ? said("ready", null, settingsRole.caption, true) : said("ready") });
    } else {
      card("auto", "", words.engine_auto, "here", auto.state, autoDetails, { said: autoSaid, facts: words.engine_auto_says });
    }
    // Settings' own is offered once, as the first card — unless it is the meeting's own, kept as chosen.
    const listed = new Set(cards.map((c) => c.value));
    if (scope === "meeting" && settingsValue !== ownValue) listed.add(settingsValue);
    const add = (engine, value, name, at, state, details, caption = null) => {
      if (!listed.has(value) && !(offered.confidential && at === "online")) { listed.add(value); card(engine, value, name, at, state, details, {}, caption); }
    };
    if (writing) {
      // Kitokey's own engine, on this computer, once its model is here: the one engine here that writes (D219).
      if (auto.state === "ready") add("local", modelValue("minutes", { provider: auto.provider, model: auto.model }), words.engine_here, "here", "ready", [auto.model]);
      if (offered.minutes_provider && offered.minutes_model && !ownEngine(offered.minutes_provider)) {
        const role = served(offered.minutes_provider);
        add("service", settingsValue, role.name, "online", "ready", [offered.minutes_model, offered.minutes_provider], role.caption);
      }
      for (const service of services) for (const model of service.models) {
        add("service", modelValue("minutes", { provider: service.address, model }), words.engine_online_kind, "online", "ready", [model, service.address], service.name);
      }
    } else {
      for (const model of offered.whisper) add("whisper", modelValue("transcription", { engine: "whisper", model }), words.engine_here, "here", "ready", [model]);
      if (offered.apple) add("speechanalyzer", modelValue("transcription", { engine: "speechanalyzer" }), words.engine_apple, "here", "ready", ["SpeechAnalyzer"]);
      if (offered.service) {
        const [provider, model] = offered.service;
        const role = served(provider);
        add("service", modelValue("transcription", { engine: "service", provider, model }), role.name, "online", "ready", [model, provider], role.caption);
      }
      for (const service of services) for (const model of service.models) {
        add("service", modelValue("transcription", { engine: "service", provider: service.address, model }), words.engine_online_kind, "online", "ready", [model, service.address], service.name);
      }
    }
  }
  // A meeting's own choice no card offers now: « Par défaut » checked, never none.
  if (scope === "meeting" && !cards.some((card) => card.checked)) cards[0].checked = true;
  // A role named on more than one card: its model said in words in the caption, before the service's name (D96's
  // order), so that each card's accessible name is its own (D145; MacWhisper names a model only where there is one to choose).
  const named = (card) => `${card.name}|${card.said.caption ? card.said.where : ""}`;
  const times = new Map();
  for (const card of cards) times.set(named(card), (times.get(named(card)) ?? 0) + 1);
  for (const card of cards) {
    if (times.get(named(card)) < 2 || !card.details[0]) continue;
    // A Whisper file as Kitokey says it, any other id as people say a model (a service's « openai/whisper-… »).
    const id = card.details[0], model = !writing && spoken(id) !== id ? spoken(id) : modelSaid(id);
    card.said = { ...card.said, where: [model, card.said.caption ? card.said.where : null].filter(Boolean).join(" · "), caption: true };
  }
  for (const card of cards) box.append(engineCard(job, group, card));
  const told = [];
  box.addEventListener("change", (event) => {
    const radio = event.target;
    if (!(radio instanceof HTMLInputElement) || radio.type !== "radio") return;
    const state = radio.closest(".engine-card").dataset.state;
    for (const fn of told) fn({ value: radio.value, state });
  });
  return {
    box,
    value: () => box.querySelector("input[type=radio]:checked")?.value ?? "",
    onChange: (fn) => told.push(fn),
  };
}

// D223 (PDR-0012): where a step runs — this computer, or an online service or the person's own server —, the same cards
// for every step, in a fieldset named by the step's title. `here` and `online`: { state, bytes, model, button }, their
// button outside the label (nothing interactive nested in a radio's name). No `online` (the voices, until D239): one card,
// no radio and no « Par défaut » where nothing is chosen. Returns the group and its two radios.
function placeCards({ job, path, words, here, online, way, locked }) {
  const box = element("fieldset", "engine-cards two");
  box.id = `engine-cards-${job}`;
  box.dataset.job = job;
  box.setAttribute("aria-labelledby", `${path}-title`);
  const chips = {
    ready: () => words.engine_ready,
    download: (bytes) => (bytes ? fill(words.engine_download, size(bytes, words)) : words.engine_download_unsized),
    setup: () => words.engine_to_set_up,
  };
  const card = (at, name, where, { state = "none", bytes, model, button }) => {
    const made = element("div", online ? "engine-card" : "engine-card sole");
    Object.assign(made.dataset, { job, state, where: at });
    const label = online ? element("label") : made;
    const radio = online ? element("input") : null;
    if (radio) {
      Object.assign(radio, { type: "radio", name: `${path}-where`, value: at, id: `${path}-${at}`, checked: way === at, disabled: locked });
      label.append(radio);
    }
    label.append(element("span", "name", name));
    if (radio && at === "here") label.append(element("span", "default chip accent", words.engine_default));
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
  const leaves = online.leaves === false ? words.place_nothing_leaves : job === "write" ? words.place_text_leaves : words.place_sound_leaves;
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
