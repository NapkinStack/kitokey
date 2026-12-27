"use strict";
// « Refaire les voix » (D254, D247's boards 1 to 4): on a transcript's card, the number of people and the engine, for this
// meeting alone; the transcript stays as it is. When its voices cannot be told, the same button says the one reason why,
// with the button that settles it when one can. The dialog is `redoDialog`'s own, its cards the engines' (`placeCards`).

// The button, for a meeting whose voices are told or cannot be; none while its transcript is not whole.
function voicesRedo(session, words) {
  const button = iconButton("audio-lines", words.voices_redo, "voices-redo");
  button.setAttribute("aria-haspopup", "dialog");
  button.addEventListener("click", () => redoVoices(session, words));
  return tipped(button, words.voices_redo);
}

async function redoVoices(session, words) {
  const { invoke } = window.__TAURI__.core;
  const back = document.activeElement;
  const added = redoAdded;
  const name = nameOf(session);
  // Read as it is pressed: the number answered and the meeting said confidential since the page was drawn count.
  pageRefused("");
  let now, shown, offered;
  try {
    [now, shown, offered] = await Promise.all([invoke("opened", { name }), invoke("settings_shown"), invoke("models_offered", { name })]);
  } catch (why) {
    return pageRefused(sentenceOf(String(why)));
  }
  if (document.querySelector("dialog[open]")) return;
  const dialog = element("dialog", "dialog redo-dialog");
  const heading = element("h2", "", words.voices_redo);
  heading.id = "redo-voices-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const close = () => {
    dialog.close();
    dialog.remove();
    (back?.isConnected ? back : document.getElementById(back?.id))?.focus();
  };
  const press = (id, look, text, does) => {
    const button = element("button", look, text);
    button.type = "button";
    button.id = id;
    button.addEventListener("click", does);
    return button;
  };
  const actions = element("div", "actions");
  const cancel = press("redo-voices-cancel", "button secondary", now.voices_blocked === "alone" ? words.toast_close : words.send_cancel, close);
  actions.append(cancel);
  dialog.append(heading);
  const toSettings = () => {
    close();
    location.hash = "#/settings/listening";
  };
  const first = now.voices_blocked ? blocked() : asked();
  dialog.append(actions);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    if (!cancel.disabled) close();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  first.focus();

  // Why the voices cannot be told, and what settles it.
  function blocked() {
    const [why, does, settles] = {
      off: [words.voices_off, words.voices_off_do, toSettings],
      old: [words.voices_old, words.redo_transcript_title, () => {
        close();
        document.getElementById("transcript-redo")?.click();
      }],
      alone: [words.voices_alone],
    }[now.voices_blocked];
    const says = element("p", "says", why);
    says.id = "redo-voices-why";
    dialog.setAttribute("aria-describedby", says.id);
    dialog.classList.add("is-short");
    dialog.append(says);
    if (!does) return cancel;
    const go = press("redo-voices-settle", "button primary", does, settles);
    actions.append(go);
    return go;
  }

  // The number, the engine, and what changes.
  function asked() {
    const given = now.voices_given;
    const set = element("fieldset", "voices-number");
    const hint = element("p", "says", words.voices_redo_hint);
    hint.id = "redo-voices-hint";
    set.setAttribute("aria-describedby", hint.id);
    const group = element("div", "seg");
    const radios = ["1", "2", "3", "4", "5"].map((value) => {
      const label = element("label");
      const radio = element("input");
      const checked = value === "5" ? given > 4 : given === Number(value);
      Object.assign(radio, { type: "radio", name: "redo-voices-number", value, id: `redo-voices-${value}`, checked });
      radio.addEventListener("change", said);
      label.append(radio, element("span", "", value === "5" ? words.voices_more : value));
      group.append(label);
      return radio;
    });
    const chosen = () => radios.find((radio) => radio.checked);
    const exact = element("input");
    Object.assign(exact, { type: "number", min: "5", max: "20", id: "redo-voices-exact", value: given > 4 ? String(given) : "5" });
    exact.setAttribute("aria-label", words.voices_exact);
    exact.setAttribute("aria-describedby", "redo-voices-wrong");
    exact.addEventListener("keydown", (event) => {
      if (event.key === "Enter") go.click();
    });
    const line = element("div", "voices-number-line");
    line.append(group, exact);
    set.append(element("legend", "", words.voices_asked), line, hint);

    const engine = element("div", "models-row");
    const engineName = element("span", "name", words.voices_redo_engine);
    engineName.id = "redo-voices-engine-title";
    const { name: model, here } = shown.voices_model;
    const service = shown.voices_service;
    // The online card's: the one just added, the one this meeting's voices are told by, Settings', else the last kept (D250).
    const keeps = keptFor(offered, "voices");
    const its = now.confidential.voices_service;
    const kept = (added && keeps.at(-1)) || keeps.find((one) => one.address === its?.kept) || (service ? null : keeps.at(-1)) || null;
    const by = kept ?? service;
    const add = guidedButton("redo-voices-add", words.place_add_service, false);
    add.classList.add("small");
    add.addEventListener("click", () => {
      redoAwaits = { name, step: "voices", saved: false };
      toSettings();
    });
    // A confidential meeting's voices are told here alone (D60).
    const online = now.confidential.on ? { says: words.place_confidential, locked: true }
      : by ? { state: "ready", model: modelSaid(by.model), more: kept && add, leaves: !isHere(keyHost(by.address)) }
      : { state: "setup", button: add, locked: true };
    const [cards, , onlineRadio] = placeCards({ job: "redo-voices", path: "redo-voices-engine", words, locked: false,
      way: its || (added && by && !now.confidential.on) ? "online" : "here", usual: service ? "online" : "here",
      here: { state: here ? "ready" : "download", model }, online });
    engine.append(engineName, cards);

    const note = element("p", "says");
    note.id = "redo-voices-note";
    note.setAttribute("role", "status");
    const wrong = element("p", "note warn");
    wrong.id = "redo-voices-wrong";
    wrong.setAttribute("role", "alert");
    const refused = (why) => {
      wrong.textContent = why;
      wrong.hidden = why === "";
    };
    const go = press("redo-voices-do", "button primary", words.voices_redo, async () => {
      const hint = Number(chosen().value === "5" ? exact.value : chosen().value);
      if (chosen().value === "5" && !(Number.isInteger(hint) && hint >= 5 && hint <= 20)) {
        refused(words.voices_exact_refused);
        exact.setAttribute("aria-invalid", "true");
        return exact.focus();
      }
      refused("");
      const asked = onlineRadio.checked ? kept : null;
      // A service kept, not agreed to for this meeting: sent to it once its own warning is accepted (D250).
      const asks = asked !== null && !asked.agreed;
      if (asks && !(await voicesWarned(shown, words, asked.address, words.redo_warn_accept))) return;
      go.disabled = cancel.disabled = true;
      try {
        await invoke("voices_given", { name, hint, here: !onlineRadio.checked, kept: asked?.address ?? null, agreed: asks });
      } catch (why) {
        refused(fill(words.redo_not_done, why));
        go.disabled = cancel.disabled = false;
        return go.focus();
      }
      close();
      // The question's region says the number just given.
      voicesOpen = { name, mode: "said" };
      readMakings();
      refresh();
    });
    // No number yet: nothing to start (`waiting`: focusable, inert).
    function said() {
      waiting(go, !chosen());
      exact.classList.toggle("is-off", chosen()?.value !== "5");
      exact.removeAttribute("aria-invalid");
      note.textContent = chosen()?.value === "1" ? words.voices_redo_one : words.voices_redo_note;
      refused("");
    }
    said();
    actions.append(go);
    dialog.append(set, engine, note, wrong);
    return chosen() ?? radios[0];
  }
}
