"use strict";
// The first run's assistant (D58): one question — two when the minutes may go online —, then the
// setting said plainly. Private unless the user says otherwise; from Settings (`#/welcome/again`)
// the current setting chosen, and nothing saved before the last screen's confirmation.
// Settings open at the minutes once, after « Choisir mon service ».
let focusMinutes = false;
// The language just chosen in Settings (D64): focused again once the page is drawn in it.
let focusLanguage = false;

async function showWelcome(again, words) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const [shown, minutes] = await Promise.all([invoke("settings_shown"), invoke("minutes_shown")]);
  // Apple's SpeechAnalyzer, asked aside: only the summary needs it.
  const speech = invoke("speech_shown").catch(() => null);
  const local = !minutes.provider || minutes.provider_local;
  // From Settings, the setting as it stands; at the first run, nothing chosen for the user.
  const state = { step: "question", private: again && minutes.provider ? (local ? "often" : "rarely") : null, writer: again && minutes.provider && !local ? "service" : null };
  const connected = () => state.private === "rarely" && state.writer === "service";
  const engine = shown.engine === "speechanalyzer" ? "speechanalyzer" : "whisper";
  const modelFile = shown.model.split(/[\\/]/).pop();
  const modelHere = shown.models.some((model) => model.path === shown.model);
  // The model the tray fetches is the list's first, the default: one the user named is theirs.
  const fetchable = !modelHere && shown.offered[0]?.file === modelFile ? shown.offered[0] : null;

  const card = (id) => {
    const made = element("section", "card welcome");
    made.id = id;
    const top = element("div", "welcome-top");
    top.append(document.querySelector("#sidebar .brand").cloneNode(true));
    made.append(top);
    return [made, top];
  };
  const heading = (text) => {
    const h1 = element("h1", "", text);
    h1.id = "welcome-heading";
    h1.tabIndex = -1;
    return h1;
  };
  const button = (id, className, text, act) => {
    const made = element("button", className, text);
    made.type = "button";
    made.id = id;
    made.addEventListener("click", act);
    return made;
  };
  const group = (name, labelled, options, chosen) => {
    const radios = element("div", "welcome-choices");
    radios.setAttribute("role", "radiogroup");
    radios.setAttribute("aria-labelledby", labelled);
    for (const [value, said] of options) {
      const one = choice(name, value, said, chosen === value, false);
      one.querySelector("input").addEventListener("change", () => (state[name] = value));
      radios.append(one);
    }
    return radios;
  };
  const said = element("p", "says welcome-said");
  said.id = "welcome-said";
  said.setAttribute("role", "status");
  const go = (step) => {
    state.step = step;
    draw();
  };
  // Confirmed: what the summary said, saved with Settings' own commands; refused, said, nothing more.
  const save = async () => {
    try {
      // Private: a service saved gives way to Kitokey's own engine (D219); « Auto » and a server of this computer stay.
      if (!connected() && minutes.provider && !minutes.provider_local) {
        await invoke("minutes_saved", { provider: minutes.llm_provider, model: minutes.llm_model, key: null });
      }
      // Private: the transcription comes back to this computer, the engine alone. Connected
      // changes nothing by itself: the service is chosen in Settings.
      if (!connected() && shown.engine !== engine) await invoke("settings_saved", { change: { engine } });
      return true;
    } catch (why) {
      said.textContent = fill(words.not_saved, why);
      return false;
    }
  };
  const done = (hash = "#/") => {
    // A first run's assistant answered: its third screen, the meetings' empty window said ready (D126).
    if (!again && hash === "#/") firstRunEnded = true;
    location.hash = hash;
  };

  const question = () => {
    const [made] = card("welcome-question");
    const examples = element("p", "says", words.welcome_examples);
    examples.id = "welcome-examples";
    const radios = group("private", "welcome-heading", [["often", words.welcome_often], ["rarely", words.welcome_rarely], ["unsure", words.welcome_unsure]], state.private);
    const actions = element("div", "welcome-actions");
    actions.append(
      again
        ? button("welcome-skip", "button ghost", words.welcome_cancel, () => done("#/settings"))
        : button("welcome-skip", "button ghost", words.welcome_skip, async () => {
          state.private = "often";
          if (await save()) done();
        }),
      // Nothing chosen is the most discreet: private.
      button("welcome-next", "button primary", words.welcome_next, () => go(state.private === "rarely" ? "writer" : "summary")),
    );
    radios.setAttribute("aria-describedby", "welcome-examples");
    made.append(element("p", "says welcome-eyebrow", words.welcome_title), heading(words.welcome_question), examples, radios, actions, said);
    return made;
  };

  const writer = () => {
    const [made] = card("welcome-writer");
    const title = heading(words.welcome_writer);
    const radios = group("writer", "welcome-heading", [["here", words.welcome_here], ["service", words.welcome_service]], state.writer);
    const actions = element("div", "welcome-actions");
    actions.append(button("welcome-back", "button ghost", words.welcome_back, () => go("question")), button("welcome-next", "button primary", words.welcome_next, () => go("summary")));
    made.append(title, radios, actions, said);
    return made;
  };

  const summary = async () => {
    const status = await speech;
    const [made, top] = card("welcome-summary");
    top.append(button("welcome-back", "button ghost", words.welcome_back, () => go(state.private === "rarely" ? "writer" : "question")));
    const online = connected();
    const [name, line] = online ? words.welcome_connected : words.welcome_private;
    const mode = element("div", `welcome-mode ${online ? "connected" : "private"}`);
    mode.append(heading(name), element("p", "", line));
    const facts = element("dl", "welcome-facts");
    const fact = (term, main, secondary) => {
      const value = element("dd");
      value.append(element("span", "name", main));
      if (secondary) value.append(element("span", "says", secondary));
      facts.append(element("dt", "", term), value);
    };
    const [transcription, minutesRow_, reminder] = words.welcome_rows;
    // Connected leaves who hears as it is: a service already chosen in Settings is said as one.
    let hearer = shown.transcription_provider ?? "";
    try {
      hearer = new URL(hearer).host;
    } catch {}
    if (online && shown.engine === "service") fact(transcription, words.service_option, hearer);
    else fact(transcription, words.welcome_on_this_computer, engine === "speechanalyzer" ? words.speech_option : spoken(modelFile));
    let host = "";
    try {
      host = new URL(minutes.provider).host;
    } catch {}
    // Online, chosen already (from Settings): its host; else the services Settings offer.
    const offered = new Intl.ListFormat(words.locale, { type: "disjunction" }).format(minutes.online.map((service) => service.name));
    if (online) fact(minutesRow_, local ? words.welcome_online : words.welcome_online_chosen, local ? offered : host);
    // Where it is written, never by what: no engine's name nor its id on the first run (D145).
    else fact(minutesRow_, words.welcome_on_this_computer);
    fact(reminder, shown.reminder ? words.welcome_reminder_on : words.welcome_reminder_off);
    made.append(mode, facts);
    // The minutes wait for Kitokey's own engine's model: said, with where it is downloaded (D219).
    if (!online && !minutes.llm_here) made.append(element("p", "says welcome-wait", words.engine_not_here));
    const actions = element("div", "welcome-actions");
    // The model still to fetch: « Plus tard » says the meetings will wait for it (#781).
    const waits = (engine === "speechanalyzer" && status?.offered && !status.installed) || (engine === "whisper" && fetchable);
    const later = button("welcome-later", "button ghost", waits ? words.welcome_later_waits : words.welcome_later, async () => {
      if (await save()) done();
    });
    let primary;
    let from = null;
    if (online) {
      primary = button("welcome-go", "button primary", words.welcome_choose, async () => {
        if (!(await save())) return;
        focusMinutes = true;
        done("#/settings/listening");
      });
    } else if (engine === "speechanalyzer" && status?.offered && !status.installed) {
      // Apple's model, fetched by macOS on this click, as Settings fetch it (D42).
      primary = button("welcome-go", "button primary", words.speech_fetch, async () => {
        if (!(await save())) return;
        invoke("speech_installed").catch((why) => pageFailed(why));
        done();
      });
    } else if (engine === "whisper" && fetchable) {
      // The tray's own fetch, its size and host shown first (D36); how far is said where Settings
      // and the tray say it.
      // Its verb alone; its size and host the caption beside it, never in the label (D174, as the App Store's « Obtenir »).
      primary = button("welcome-go", "button primary", words.welcome_fetch, async () => {
        if (!(await save())) return;
        await invoke("model_fetch").catch(() => {});
        done();
      });
      from = element("p", "says welcome-from", fill(words.fetch_once_from, size(fetchable.bytes, words), fetchable.host));
      from.id = "welcome-host";
    } else {
      primary = button("welcome-go", "button primary", words.welcome_done, async () => {
        if (await save()) done();
      });
    }
    actions.append(later, primary);
    made.append(actions);
    if (from) made.append(from);
    made.append(said);
    return made;
  };

  const draw = async () => {
    said.textContent = "";
    const made = state.step === "question" ? question() : state.step === "writer" ? writer() : await summary();
    page.replaceChildren(made);
    made.querySelector("#welcome-heading").focus();
  };
  await draw();
}

