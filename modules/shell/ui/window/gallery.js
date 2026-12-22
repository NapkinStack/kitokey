"use strict";
// The design system's gallery (D120, `#/gallery`, linked from nowhere): each component in each of its states,
// in the window's language and theme, as `components.css` draws it — for the eye and for the e2e (CT).
function showGallery(words) {
  const page = document.getElementById("gallery");
  const [buttons, banners, dialogs, engines, chips, options, progresses, toasts, tabsPart] = words.gallery_parts;
  const specimen = (made, component, state) => {
    made.dataset.component = component;
    made.dataset.state = state;
    return made;
  };
  const button = (kind, label, state, glyph) => {
    const made = element("button", `button ${kind}${["hover", "pressed", "focus"].includes(state) ? ` ${state}` : ""}`, glyph ? undefined : label);
    made.type = "button";
    if (glyph) {
      made.setAttribute("aria-label", label);
      made.title = label;
      made.append(icon(glyph));
    }
    if (state === "disabled") made.disabled = true;
    return specimen(made, "button", state);
  };
  const section = (title, ...parts) => {
    const part = element("section", "gallery-part");
    part.append(element("h2", "", title), ...parts);
    return part;
  };
  const row = (...parts) => {
    const made = element("div", "gallery-row");
    made.append(...parts);
    return made;
  };
  const banner = (tone, glyph, said) => {
    const made = element("div", `banner ${tone}`);
    made.append(icon(glyph), element("p", "", said));
    return specimen(made, "banner", tone);
  };
  const shown = (state, title, says, cancel, confirm, destructive) => {
    const made = element("div", "dialog");
    made.setAttribute("role", "group");
    made.setAttribute("aria-label", title);
    const actions = element("div", "actions");
    const no = element("button", "button secondary", cancel);
    const yes = element("button", `button ${destructive ? "destructive" : "primary"}`, confirm);
    for (const answer of [no, yes]) answer.type = "button";
    actions.append(no, yes);
    made.append(element("h2", "", title), element("p", "", says), actions);
    return specimen(made, "dialog", state);
  };
  const opener = element("button", "button secondary", words.trash_meeting);
  opener.type = "button";
  opener.id = "gallery-dialog-open";
  opener.addEventListener("click", () =>
    ask({ title: words.trash_ask, says: words.trash_restore, cancel: words.trash_cancel, confirm: words.trash_confirm, destructive: true }));
  const destination = "Atlas";
  page.replaceChildren(
    element("h1", "", words.gallery_title),
    section(buttons,
      row(button("primary", words.record_start, "primary"), button("secondary", words.open_folder, "secondary"),
        button("ghost", words.trash_cancel, "ghost"), button("icon", words.copy_minutes, "icon", "copy"),
        button("destructive", words.trash_confirm, "destructive")),
      row(button("secondary", words.open_folder, "hover"), button("secondary", words.open_folder, "pressed"),
        button("secondary", words.open_folder, "focus"), button("primary", words.record_starting, "disabled"))),
    section(banners, banner("info", "info", words.trash_restore), banner("private", "lock", words.confidential_says),
      banner("warning", "triangle-alert", words.minutes_ai)),
    section(dialogs,
      shown("confirm", fill(words.send_to, destination), fill(words.send_confidential_ask, destination), words.send_cancel, words.send_confirm, false),
      shown("destructive", words.trash_ask, words.trash_restore, words.trash_cancel, words.trash_confirm, true),
      row(opener)),
    section(engines, ...galleryEngines(words)),
    section(chips, row(...galleryChips(words))),
    section(options, galleryOptions(words)),
    section(progresses, galleryProgress(words)),
    section(toasts, row(...[["copied", words.minutes_copied]].map(([state, said]) => {
      const made = element("div", "toast");
      made.setAttribute("role", "status");
      made.append(icon("check"), element("span", "", said));
      return specimen(made, "toast", state);
    }))),
    section(tabsPart, galleryTabs(words)));
}

// D123's tabs, in the gallery: three of Settings', each its panel and a sentence of it.
function galleryTabs(words) {
  const [recording, listening, sharing] = words.settings_tabs;
  const made = tabsOf("gallery-tabs", tabsPart(words), [
    ["recording", recording, element("p", "says", words.check_sound_says)],
    ["listening", listening, element("p", "says", words.engine_auto_says)],
    ["sharing", sharing, element("p", "says", words.destinations_none)],
  ]);
  const box = element("div", "tab-box");
  box.dataset.component = "tabs";
  box.dataset.state = "chosen";
  box.append(made.list, ...made.panels);
  return box;
}
const tabsPart = (words) => words.gallery_parts[8];

// D123's component, the design system's tabs: WAI-ARIA APG's Tabs, automatic activation. A list named by `label`,
// each item [its key, its words, what its panel holds]; the chosen tab the only stop of Tab, ← → Home End moving
// and choosing — ← from the first to the last —, its panel next in Tab's order. `changed` hears each choice.
function tabsOf(id, label, items, chosen = items[0][0], changed = () => {}) {
  const list = element("div", "tabs");
  list.setAttribute("role", "tablist");
  list.setAttribute("aria-label", label);
  const tabs = [];
  const panels = [];
  for (const [key, text, holds] of items) {
    const tab = element("button", "tab", text);
    tab.type = "button";
    tab.id = `${id}-tab-${key}`;
    tab.dataset.key = key;
    tab.setAttribute("role", "tab");
    const panel = element("div", "tab-panel");
    panel.id = `${id}-panel-${key}`;
    panel.setAttribute("role", "tabpanel");
    panel.setAttribute("aria-labelledby", tab.id);
    panel.tabIndex = 0;
    if (holds) panel.append(...[holds].flat());
    tab.setAttribute("aria-controls", panel.id);
    tabs.push(tab);
    panels.push(panel);
  }
  const choose = (key, focus = false) => {
    tabs.forEach((tab, at) => {
      const on = tab.dataset.key === key;
      tab.setAttribute("aria-selected", String(on));
      tab.tabIndex = on ? 0 : -1;
      panels[at].hidden = !on;
      if (on && focus) tab.focus();
    });
    changed(key);
  };
  for (const tab of tabs) tab.addEventListener("click", () => choose(tab.dataset.key));
  list.addEventListener("keydown", (event) => {
    const at = tabs.indexOf(document.activeElement);
    const to = at < 0 ? undefined : { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: tabs.length - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    choose(tabs[(to + tabs.length) % tabs.length].dataset.key, true);
  });
  list.append(...tabs);
  choose(chosen);
  return { list, panels, choose };
}

// D120 2b's chip in its five tones, each with words it says in the window.
function galleryChips(words) {
  return [["neutral", words.transcript], ["accent", words.engine_default], ["success", words.engine_ready, "check"],
    ["private", words.confidential_chip, "lock"], ["warning", words.chip_failed, "triangle-alert"]].map(([tone, said, glyph]) => {
    const made = element("span", `chip ${tone}`);
    if (glyph) made.append(icon(glyph));
    made.append(said);
    made.dataset.component = "chip";
    made.dataset.state = tone;
    return made;
  });
}

// D120 2b's option card: where the summary engine runs (its sentences true there, #1355), a radio group of two, the first chosen; a third at rest kept focused.
function galleryOptions(words) {
  const box = element("div", "option-cards");
  box.setAttribute("role", "radiogroup");
  box.setAttribute("aria-label", words.engine_write);
  const card = (state, glyph, title, says, checked) => {
    const made = element("label", `option-card${state === "focus" ? " focus" : ""}`);
    const radio = element("input");
    radio.type = "radio";
    radio.name = "gallery-option";
    radio.checked = checked;
    const tile = element("span", "tile");
    tile.append(icon(glyph));
    const text = element("span");
    text.append(element("span", "title", title), element("span", "says", says));
    made.append(radio, tile, text);
    made.dataset.component = "option-card";
    made.dataset.state = state;
    return made;
  };
  box.append(card("checked", "hard-drive", words.engine_here, words.engine_here_says, true),
    card("rest", "globe", words.engine_online, words.engine_online_says, false),
    card("focus", "globe", words.engine_online_kind, words.engine_online_says, false));
  return box;
}

// D120 2b's progress, as D232 draws it (D218's screen 11): its voices being told apart, about two minutes left, its
// cancel; its transcript done, its summary next.
function galleryProgress(words) {
  const made = element("div", "progress");
  made.dataset.component = "progress";
  made.dataset.state = "running";
  const label = element("div", "task");
  const cancel = element("button", "button ghost", words.making_cancel);
  cancel.type = "button";
  label.append(icon(STEP_ICONS.voices), element("b", "", words.voices_making), element("span", "left", fill(words.making_left, 2)), cancel);
  const steps = element("ol", "steps");
  // A list said as one where WebKit drops it for `list-style: none` under VoiceOver (#1770 F2).
  steps.setAttribute("role", "list");
  steps.append(stageOf("transcript", "done"), stageOf("voices", "running"), stageOf("minutes", "next"));
  made.append(label, steps);
  return made;
}

// The engine cards as D122 draws them (`engines.js`), from invented offers: their states, and three groups
// side by side — a radio chosen in one leaves the others' as they were. Then as `placeCards` draws them (D223): a step
// with two cards, a step done here alone.
function galleryEngines(words) {
  const offered = (writing) => ({
    auto_hearing: { model: "ggml-small.bin", state: "ready", bytes: 487601967 },
    auto_writing: { model: "Qwen3-8B-Q4_K_M.gguf", provider: "http://127.0.0.1/kitokey-llm", state: writing, bytes: 5225376000 },
    whisper: [], apple: false, service: null, engine: "whisper", model: "ggml-small.bin",
    minutes_provider: null, minutes_model: null, confidential: false, chosen: {},
  });
  const step = (name, title, here, online) => {
    const path = `gallery-${name}`;
    const heading = element("h3", "", title);
    heading.id = `${path}-title`;
    const [cards] = placeCards({ job: path, path, words, way: "here", here, online });
    return [heading, cards];
  };
  return [
    engineCards({ job: "transcribe", offered: offered("download"), words, scope: "first" }).box,
    engineCards({ job: "write", offered: offered("download"), words, scope: "first" }).box,
    engineCards({ job: "write", offered: offered("ready"), words, scope: "settings" }).box,
    ...step("transcribe", words.transcription, { state: "download", bytes: 487601967, model: "Whisper small" }, { state: "setup" }),
    ...step("voices", words.voices_step, { state: "ready", model: "3D-Speaker CAM++" }),
  ];
}

