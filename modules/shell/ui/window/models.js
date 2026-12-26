"use strict";
// A provider's host, as a model's line names it: `https://openrouter.ai/api/v1` is openrouter.ai.
function via(provider) {
  try {
    return new URL(provider).host;
  } catch {
    return provider;
  }
}

// What a meeting lacks, offered on its page and made on the user's word: once asked, said so.
function offer(card, label, id, command, session, words) {
  const button = element("button", "button primary", label);
  button.type = "button";
  button.id = id;
  button.addEventListener("click", async () => {
    waiting(button, true);
    try {
      await window.__TAURI__.core.invoke(command, { name: nameOf(session) });
      // Its state is said where it is made (D25).
      button.remove();
      readMakings();
    } catch (why) {
      button.replaceWith(element("p", "note warn", fill(words.not_saved, why)));
    }
  });
  card.append(button);
  return button;
}

// The six formats built in, in `formats::BUILT_IN`'s order: named by the page's words (D130).
const BUILT_IN = ["general", "one_to_one", "stand_up", "client_call", "interview", "project_review"];

// A format as a person reads it: a built-in one by the page's words, their own by its name.
function formatSaid(words, format) {
  const built = BUILT_IN.indexOf(format.structure);
  return built >= 0 ? words.format_names[built] : format.name ?? format.structure;
}

// *Refaire…*'s formats (D130): those offered, the default marked and chosen; the choice for that
// making alone. None read: no list, the making in the default.
function formatPick(words) {
  const row = element("label", "models-row");
  row.htmlFor = "redo-format";
  row.hidden = true;
  const pick = element("select");
  pick.id = "redo-format";
  row.append(element("span", "name", words.redo_format), pick);
  window.__TAURI__.core.invoke("formats_offered").then((formats) => {
    for (const format of formats.filter((format) => format.shown)) {
      const option = element("option", "", format.default ? fill(words.format_default, formatSaid(words, format)) : formatSaid(words, format));
      option.value = format.structure;
      option.selected = format.default;
      pick.append(option);
    }
    row.hidden = pick.options.length === 0;
  }, () => {});
  return [row, () => pick.value || null];
}

// D93, criterion 5: what a meeting's page offers to make it by — models_offered's answer, read once a
// page's opening by the first line that offers a choice, never at each drawing; shared by its two
// lines, which keep the meeting's own choice whole between them. Dropped once another meeting is
// shown and once it is said confidential or no longer (`at`); told by Refaire… of the choice it keeps.
// Said so while the page is open, its lines are not drawn again (D101): `again` reads it anew for them.
let pageOffered = null;

function pageModels(session) {
  const at = `${nameOf(session)}\n${session.confidential}`;
  if (pageOffered?.at === at) return pageOffered;
  const page = { at, name: nameOf(session), own: null, gone: [], asked: null, readers: new Set() };
  page.offered = () => (page.asked ??= window.__TAURI__.core.invoke("models_offered", { name: page.name }).then((offered) => {
    page.own = { transcription: offered.chosen.transcription ?? null, minutes: offered.chosen.minutes ?? null };
    page.gone = offered.gone.map((one) => one.step);
    return offered;
  }));
  page.again = () => {
    page.asked = null;
    page.readers.forEach((read) => read());
  };
  pageOffered = page;
  return page;
}

// A meeting's own model gone (D91): the one in Settings that takes its place, and where it runs — whether the meeting
// leaves this computer (D225, #969). `one`: meeting_models::StandIn.
function standInSaid(words, { step, model, place }) {
  const hearing = step === "transcription";
  const name = !hearing || place !== "here" ? modelSaid(model) : model === "speechanalyzer" ? words.engine_apple : spoken(model);
  const says = hearing ? words.models_gone_transcription : words.models_gone_minutes;
  return place === "here" ? fill(says[0], name) : place === "server" ? fill(says[2], name) : fill(says[1], name, place.service);
}

// A step's choice as one value, whatever order its fields came in.
function modelValue(step, chosen) {
  if (step === "minutes") return JSON.stringify({ provider: chosen.provider, model: chosen.model });
  if (chosen.engine === "service") return JSON.stringify({ engine: "service", provider: chosen.provider, model: chosen.model });
  return JSON.stringify(chosen.engine === "whisper" ? { engine: "whisper", model: chosen.model } : { engine: chosen.engine });
}

// Said before this computer writes a summary (D279): its memory does not hold the meeting with that model, and what fits,
// chosen in one press (`use`) or downloaded in Settings; else, that its processor writes, with the time measured here.
// `show`: for the model of this computer named, or null, another place: nothing.
function fitNote(words, id) {
  const box = element("div", "fit-note");
  box.id = id;
  box.setAttribute("role", "status");
  box.hidden = true;
  const show = (offered, model, use) => {
    const { models = {}, instead = null, processor = false } = offered?.minutes_fits ?? {};
    const fits = model === null ? undefined : models[model];
    const parts = [];
    let button = null;
    if (fits && !fits.held) {
      parts.push(fill(words.fit_too_large, modelSaid(model)));
      const here = instead && offered.minutes_here.some((one) => one.id === instead && one.here);
      if (here) {
        button = guidedButton(`${id}-use`, fill(words.fit_use, modelSaid(instead)), false);
        button.addEventListener("click", () => use(instead));
      } else if (instead) {
        parts.push(fill(words.fit_to_download, modelSaid(instead)));
        button = guidedButton(`${id}-settings`, words.voices_off_do, false);
        button.addEventListener("click", () => (location.hash = "#/settings/listening"));
      } else if (!offered.confidential) parts.push(words.fit_none);
      button?.classList.add("small");
    } else if (fits && processor) {
      parts.push(words.fit_processor);
      if (fits.minutes !== null) parts.push(fill(words.fit_processor_time, fits.minutes));
    }
    box.hidden = parts.length === 0;
    box.replaceChildren(...(box.hidden ? [] : [element("p", fits.held ? "note" : "note warn", parts.join(" "))]), ...(button ? [button] : []));
  };
  return { box, show };
}

// A version's line, its model's name a list in place (D93): the sentence around it as written.
const IN_LINE = "\u{E000}";
function lineWith(said, pick, kind = "maker") {
  const line = element("p", kind);
  const [before, after] = said.split(IN_LINE);
  line.append(before);
  if (after === undefined) return line;
  line.append(pick);
  // A list drawn as the language's setting's (#1094): its value, Lucide's chevron after it.
  if (pick.tagName === "SELECT") {
    const chevron = icon("chevron-down");
    chevron.classList.add("chevron");
    line.append(chevron);
  }
  line.append(after);
  return line;
}

// D93, criterion 5: a step's model, a list on the page itself — the one that made the version shown
// (`version`: what its line says of it, and which offered model it is), or for a step waiting, the
// one it will be made by. The same models as « Avancé » but Settings' entry (D91): a confidential
// meeting is offered none of a service. A choice starts nothing: kept as the meeting's own; `go`
// starts the making, naming it — for a version, shown (`box`) only while another model is chosen.
function modelOnPage(page, words, step, version, go, doing, fallback, box = go) {
  let pick = element("select", "page-model");
  pick.id = `page-${step}-model`;
  pick.setAttribute("aria-label", step === "minutes" ? words.models_minutes : words.models_transcription);
  // Until the models are read: the version's own alone.
  const first = element("option", "", version ? version.said : words.models_none);
  first.value = "";
  pick.append(first);
  const said = element("p", "note warn");
  said.setAttribute("role", "status");
  said.hidden = true;
  let made = "";
  let kept = "";
  let offers = null;
  const fit = fitNote(words, `page-${step}-fit`);
  const saidOf = (offered, value) => {
    const chosen = JSON.parse(value);
    if (step === "minutes") return modelSaid(chosen.model) + (chosen.provider === offered.auto_writing.provider ? "" : fill(words.written_via, via(chosen.provider)));
    if (chosen.engine === "service") return `${chosen.model}${fill(words.written_via, via(chosen.provider))}`;
    return chosen.engine === "whisper" ? spoken(chosen.model) : "SpeechAnalyzer";
  };
  const name = () => {
    const chosen = pick.value ? JSON.parse(pick.value) : null;
    const model = chosen && (chosen.engine === "whisper" ? spoken(chosen.model) : chosen.engine === "speechanalyzer" ? "SpeechAnalyzer" : modelSaid(chosen.model));
    go.textContent = model ? fill(doing, model) : fallback;
    if (version) box.hidden = pick.value === made;
    pick.title = pick.options[pick.selectedIndex]?.textContent ?? "";
    fitToChoice(pick);
    if (step !== "minutes" || version || !offers) return;
    // None named, « Auto » writes.
    const writes = chosen ?? offers.auto_writing;
    fit.show(offers, writes.provider === offers.auto_writing.provider ? writes.model : null, (model) => {
      const value = modelValue(step, { provider: offers.auto_writing.provider, model });
      if (![...pick.options].some((option) => option.value === value)) {
        const option = element("option", "", saidOf(offers, value));
        option.value = value;
        pick.append(option);
      }
      pick.value = value;
      changed().then(() => pick.focus());
    });
  };
  if (version) box.hidden = true;
  const listed = (offered) => {
    offers = offered;
    pick.replaceChildren(first);
    const values = [];
    if (step === "minutes") {
      // Kitokey's own engine, once its model is here, as Refaire offers it (D219).
      if (offered.auto_writing.state === "ready") values.push({ provider: offered.auto_writing.provider, model: offered.auto_writing.model });
      if (offered.minutes_provider && offered.minutes_model) values.push({ provider: offered.minutes_provider, model: offered.minutes_model });
    } else {
      values.push(...offered.whisper.map((model) => ({ engine: "whisper", model })));
      if (offered.apple) values.push({ engine: "speechanalyzer" });
      if (offered.service) values.push({ engine: "service", provider: offered.service[0], model: offered.service[1] });
    }
    // The meeting's own, offered or not — unless gone, Settings' then standing in, said by the page (D91).
    const own = page.own[step] && !page.gone.includes(step) ? modelValue(step, page.own[step]) : "";
    const options = [...new Set([...values.map((value) => modelValue(step, value)), ...(own ? [own] : [])])];
    made = version ? (options.find((value) => version.is(JSON.parse(value), offered)) ?? "") : "";
    const settings = !version && offered.minutes_provider && offered.minutes_model ? modelValue("minutes", { provider: offered.minutes_provider, model: offered.minutes_model }) : "";
    kept = own || made || settings;
    // The version's model no longer offered stays first, as its line says it: never silently another.
    const placeholder = version ? !made : !kept;
    if (!placeholder) first.remove();
    for (const value of options) {
      const option = element("option", "", saidOf(offered, value));
      option.value = value;
      pick.append(option);
    }
    pick.value = kept;
    name();
  };
  const read = () => page.offered().then(listed, (why) => {
    said.textContent = fill(words.models_not_read, why);
    said.hidden = false;
  });
  // Read again when `again` asks; a line no longer on the page, dropped instead.
  const reader = () => (pick.isConnected ? read() : page.readers.delete(reader));
  page.readers.add(reader);
  read();
  const changed = async () => {
    if (!page.own) return;
    const chosen = { ...page.own, [step]: pick.value ? JSON.parse(pick.value) : null };
    try {
      await window.__TAURI__.core.invoke("meeting_models_chosen", { name: page.name, chosen });
      page.own = chosen;
      page.gone = page.gone.filter((gone) => gone !== step);
      kept = pick.value;
      said.hidden = true;
    } catch (why) {
      // Put back as #926 puts the others: a fresh list, so the very model refused can be chosen again (#843).
      pick = putBack(pick, kept);
      pick.addEventListener("change", changed);
      said.textContent = fill(words.models_not_kept, why);
      said.hidden = false;
    }
    name();
  };
  pick.addEventListener("change", changed);
  name();
  return [pick, said, fit.box];
}

// A folder as the desktop's choosers show one (#1232): its icon, then its path on one line — the folders before its
// own cut with « … » when the line is short, its own name always whole —, the whole path its tooltip.
// A folder as people say it (#1232): from their home, « Dossier personnel / Kitokey », or from the root, « / mnt / … ».
function folderSaid(path, words) {
  const said = path.replace(/^~(?=\/|$)/, words.home).split("/").filter(Boolean).join(" / ");
  return path.startsWith("/") ? `/ ${said}` : said;
}

function pathShown(said, whole, id) {
  const shown = element("button", "path");
  shown.id = id;
  const cut = said.lastIndexOf(" / ");
  const [lead, last] = cut < 0 ? ["", said] : [said.slice(0, cut), said.slice(cut + 3)];
  // The separator before its own name its own, never eaten by the ellipsis: « … / pages ».
  const leadShown = element("span", "lead", lead);
  const drawn = element("span", "drawn-path");
  drawn.append(leadShown, element("span", "sep", cut < 0 ? "" : " / "), element("span", "last", last));
  shown.append(icon("folder"), drawn);
  // Its name what it shows (WCAG 2.5.3); the whole path its description, heard after it (ines, #1232) — an element
  // `hidden`, read by the description's reference, neither drawn nor measured.
  const heard = element("span", "", said);
  heard.id = `${id}-path`;
  heard.hidden = true;
  shown.setAttribute("aria-describedby", heard.id);
  shown.append(heard);
  shown.title = whole;
  // Cut in its middle to the room it has (#1232), as a path bar does — « / home / … / window » —: the folders after
  // the first dropped one by one, then all but « … »; nothing hidden past its box (D95's measure), re-cut at each size.
  const parts = lead.split(" / ");
  const fit = () => {
    if (!leadShown.isConnected) return;
    leadShown.textContent = lead;
    for (let dropped = 1; leadShown.scrollWidth > leadShown.clientWidth + 1 && dropped <= parts.length; dropped++)
      leadShown.textContent = dropped >= parts.length - 1 ? "…" : [parts[0], "…", ...parts.slice(dropped + 1)].join(" / ");
  };
  // At the next frame, never in the observer's own turn — a change of text there is reported by the browser as a
  // loop, an error of the page —; and once the page's fonts are in, which widen the text.
  new ResizeObserver(() => requestAnimationFrame(fit)).observe(shown);
  document.fonts.ready.then(fit);
  return shown;
}

// A list in a sentence as wide as the name it shows, never as its longest option (#1231): a native list takes its
// longest option's width, « m » then followed by a gap as wide as « Whisper large v3 turbo ». Narrower than its
// line, the CSS's max-width cuts it with an ellipsis. Measured once on the page, and again once its fonts are in.
const fitting = document.createElement("canvas").getContext("2d");
function fitToChoice(pick, frames = 10) {
  if (!pick.isConnected) {
    if (frames > 0) requestAnimationFrame(() => fitToChoice(pick, frames - 1));
    return;
  }
  const style = getComputedStyle(pick);
  fitting.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
  const text = pick.options[pick.selectedIndex]?.textContent ?? "";
  const room = ["paddingLeft", "paddingRight", "borderLeftWidth", "borderRightWidth"].reduce((sum, side) => sum + (parseFloat(style[side]) || 0), 0);
  pick.style.width = `${Math.ceil(fitting.measureText(text).width + room)}px`;
  if (document.fonts.status !== "loaded") document.fonts.ready.then(() => fitToChoice(pick, 0));
}

// A version's line of provenance (D160): a chip — this computer's a laptop, a service's a cloud and its host — with the
// model's name, then the date in the line's secondary colour. The whole sentence is the chip's name and tooltip, read
// as one (WCAG 1.1.1), the date silent beside it; nothing in the line to focus: the model is chosen in Refaire's dialog.
// `where`: "here", "service", or null when the file does not say, no icon then claiming either.
// Where this computer's engine ran (D186), in the voice guide's words, never the device's name; not said, nothing.
function ranOn(words, place) {
  return place ? (place === "processor" ? words.on_processor : words.on_graphics_card) : "";
}

function metaLine(sentence, model, where, host, when, ran = "") {
  const line = element("p", "maker");
  const chip = element("span", `model-chip${where ? ` ${where}` : ""}`);
  chip.setAttribute("role", "img");
  chip.setAttribute("aria-label", sentence);
  chip.title = sentence;
  if (where) chip.append(icon(where === "service" ? "cloud" : "laptop"));
  chip.append(host ? `${model} · ${host}` : model);
  line.append(chip);
  if (when) {
    const date = element("span", "when", when);
    date.setAttribute("aria-hidden", "true");
    line.append(date);
  }
  // Last, as its sentence ends: read with the chip's label, shown beside it (D186).
  if (ran) {
    const place = element("span", "ran-on", ran);
    place.setAttribute("aria-hidden", "true");
    line.append(place);
  }
  return line;
}

// The last version a redo replaced (D113): brought back by one button that names its time and model;
// the one left becomes the previous, so the same button brings it back.
// A version's line in « Versions » (D121 4a): when it was made, by what, how long it took and its cost when its
// file says (D93, D97) — as its card's line says them; nothing said of what is not known.
function versionSaid(words, version, by) {
  return [madeOn(words, version.made), by].filter(Boolean).join(" · ") + tookAndCost(version, words);
}

// What made a transcript, as its card says it: a service's model by its host, this computer's by its name.
function heardBy(words, engine, model) {
  const elsewhere = engine && !["whisper.cpp", "SpeechAnalyzer"].includes(engine);
  return elsewhere ? (model || "—") + fill(words.written_via, engine) : model ? spoken(model) : engine || "";
}

// « Refaire ▾ › Versions » (D121 4a): for the summary and the transcript, the version shown and every one kept (D113,
// D189), newest first, each its line; a kept row's buttons end with its place, `-0` the newest. A kept one is made
// current — said in the toast with « Annuler », which makes the one it replaced current again —
// or sent to the trash once asked, « Annuler » focused, its button destructive (PDR-0008); the current one is never
// deleted. A dialog of rows, each its title, its line and its buttons (GNOME HIG's boxed list); Escape closes it.
// The kept one is seen before it is made current (4b-2c, as Google Docs' and Notion's histories preview one): « Voir »,
// WAI-ARIA's disclosure, unfolds it under its row, read-only — said as the previous version, with its line —, its
// summary as its card draws it or its transcript's lines, « Revenir à cette version » at its foot; nothing in it acts on the
// current one.
function versionsDialog(session, words, kept, names) {
  const name = nameOf(session);
  const dialog = element("dialog", "dialog versions-dialog");
  const heading = element("h2", "", words.versions);
  heading.id = "versions-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const failed = element("p", "note warn");
  failed.setAttribute("role", "status");
  failed.hidden = true;
  // What was deleted, said where the dialog stays open for the next (D194): a polite live region, never a move. It is
  // drawn from the start, empty, and only its text changes: a region not in the accessibility tree before its change is
  // not reliably announced (MDN's ARIA live regions, WAI-ARIA 1.2 § aria-live; Orca and VoiceOver).
  const told = element("p", "note");
  told.id = "versions-said";
  told.setAttribute("role", "status");
  told.setAttribute("aria-live", "polite");
  // The focus back on the card's « Versions » that opened it, or, once no version is kept, on its « Refaire… » (D160):
  // found again by id, the page drawn again meanwhile.
  const opener = document.activeElement?.id ?? "";
  const step = kept[0]?.step === "transcript" ? "transcript" : "minutes";
  const refocus = () => (document.getElementById(opener) ?? document.getElementById(`${step}-redo`))?.focus();
  const close = () => {
    dialog.close();
    dialog.remove();
    refocus();
  };
  const said = (text, why) => {
    failed.textContent = fill(text, why);
    failed.hidden = false;
  };
  dialog.append(heading);
  for (const { step, title, current, previous } of kept) {
    const part = element("section", "versions-part");
    part.append(element("h3", "", title));
    const rows = [{ which: "current", line: current }, ...previous.map((one, place) => ({ which: "previous", place, ...one }))];
    for (const { which, line, seen, place } of rows) {
      const row = element("div", "version");
      row.dataset.step = step;
      row.dataset.which = which;
      const what = element("div", "what");
      const provenance = element("p", "provenance", line);
      what.append(element("p", "title", which === "current" ? words.version_current : words.version_previous), provenance);
      row.append(what);
      let panel = null;
      if (which === "previous") {
        const back = (id) => window.__TAURI__.core.invoke("previous_back", { name, step, id });
        const madeCurrent = (id, label) => {
          const made = element("button", "button secondary", label);
          made.id = id;
          made.type = "button";
          made.addEventListener("click", async () => {
            waiting(made, true);
            let replaced;
            try {
              replaced = await back(seen.id);
            } catch (why) {
              waiting(made, false);
              return said(words.previous_failed, why);
            }
            close();
            await refresh();
            refocus();
            say(words.version_back_said, { label: words.undo, act: () => back(replaced.id).then(() => refresh(), (why) => pageRefused(fill(words.previous_failed, why))) });
          });
          return made;
        };
        const made = madeCurrent(`${step}-made-current-${place}`, words.version_made_current);
        panel = element("section", "version-seen");
        panel.id = `${step}-seen-panel-${place}`;
        panel.hidden = true;
        const heading = element("h4", "", words.version_seen);
        heading.id = `${step}-seen-title-${place}`;
        panel.setAttribute("aria-labelledby", heading.id);
        const text = element("div", "seen-text");
        // Long, it scrolls in its own frame, reached by the keyboard too (WCAG 2.1.1).
        text.tabIndex = 0;
        // Named by the panel's heading, a scrollable region a screen reader announces at its Tab stop (WAI-ARIA APG).
        text.setAttribute("role", "region");
        text.setAttribute("aria-labelledby", heading.id);
        if (seen.body !== null) {
          text.innerHTML = seen.body;
          // The card's section titles are h2: inside the panel's h4 they become h5, so a heading list keeps them under
          // the kept version, never siblings of « Versions » (WCAG 1.3.1).
          for (const title of text.querySelectorAll("h2")) {
            const lower = element("h5", "", "");
            lower.append(...title.childNodes);
            title.replaceWith(lower);
          }
        } else for (const segment of seen.segments ?? [])
          text.append(element("p", "", fill(words.transcript_copied_line, clock(segment.start), whoSaid(segment, words, names), segment.text)));
        const foot = element("div", "actions");
        foot.append(madeCurrent(`${step}-seen-made-current-${place}`, words.version_seen_made_current));
        panel.append(heading, element("p", "provenance", line), text, foot);
        const see = element("button", "button secondary", words.version_see);
        see.id = `${step}-seen-${place}`;
        see.type = "button";
        see.setAttribute("aria-expanded", "false");
        see.setAttribute("aria-controls", panel.id);
        see.addEventListener("click", () => {
          panel.hidden = !panel.hidden;
          see.setAttribute("aria-expanded", String(!panel.hidden));
        });
        const forget = element("button", "button secondary", words.version_forget);
        forget.id = `${step}-forget-${place}`;
        forget.addEventListener("click", async () => {
          const yes = await ask({ title: words.version_forget_title, says: words.version_forget_says,
            cancel: words.send_cancel, confirm: words.version_forget_confirm, destructive: true });
          if (!yes) return;
          try {
            await window.__TAURI__.core.invoke("previous_forgotten", { name, step, id: seen.id });
          } catch (why) {
            return said(words.version_forget_failed, why);
          }
          // The dialog stays open, so that several are tidied in one visit (D194, #1646): the row gone, the focus on
          // the next row's first button, else the previous row's, else « Fermer » (WCAG 2.4.3; WAI-ARIA APG's listbox
          // deletion keeps the focus in the list).
          const deletable = [...dialog.querySelectorAll(".version[data-which=previous]")];
          const at = deletable.indexOf(row);
          const next = deletable[at + 1] ?? deletable[at - 1];
          row.remove();
          panel?.remove();
          await refresh();
          failed.hidden = true;
          told.textContent = fill(words.version_forgotten_said, line);
          (next?.querySelector("button") ?? shut).focus();
        });
        forget.type = "button";
        // With N rows, « Voir », « Revenir à cette version » and « Supprimer… » repeat: each button is described by
        // its own row's provenance line, its short visible name kept (WCAG 2.4.6, 2.5.3; WAI-ARIA APG).
        provenance.id = `${step}-line-${place}`;
        for (const button of [see, made, forget]) button.setAttribute("aria-describedby", provenance.id);
        const actions = element("div", "actions");
        actions.append(see, made, forget);
        row.append(actions);
      }
      part.append(row);
      if (panel) part.append(panel);
    }
    dialog.append(part);
  }
  const shut = element("button", "button secondary", words.versions_close);
  shut.id = "versions-close";
  shut.type = "button";
  shut.addEventListener("click", close);
  const actions = element("div", "actions");
  actions.append(shut);
  dialog.append(told, failed, actions);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    close();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  dialog.querySelector(".version button")?.focus();
}

// What a step can no longer be made with, said as a status, then the button that answers it. Empty, its button hidden, it
// takes no room and stays in the page: a status is read when its text comes (WCAG 2.2, 4.1.3).
function noLongerRow(id, text, label, locked, does) {
  const row = element("div", "row no-longer");
  row.id = id;
  const said = element("div", "said");
  said.setAttribute("role", "status");
  said.append(element("span", "says", text));
  const button = guidedButton(`${id}-seen`, label, locked);
  button.classList.add("small");
  button.hidden = text === "";
  button.addEventListener("click", does);
  row.append(said, button);
  return row;
}

// What the shell answered of a transcription model, by its service's address and its name: read again after an hour, not
// at each drawing.
const goneRead = new Map();

// A transcription model its service offers no more (D251): said, and the one proposed in its place, which `take` alone
// chooses. Nothing while it is offered, when no list says so, or with no service (`provider` null).
function modelGone(id, words, provider, model, locked, take) {
  let instead = null;
  const row = noLongerRow(id, "", "", locked, () => take(instead, says));
  const [says, button] = [row.querySelector(".says"), row.querySelector("button")];
  const paint = (answer) => {
    if (!answer) return;
    instead = answer.instead;
    says.textContent = fill(words.model_gone[0], modelSaid(model), answer.service, modelSaid(instead));
    button.textContent = fill(words.model_gone[1], modelSaid(instead));
    button.hidden = false;
  };
  if (provider === null) return row;
  const key = JSON.stringify([provider, model]);
  let read = goneRead.get(key);
  if (!read || Date.now() - read.at > 3600000) {
    read = { at: Date.now() };
    read.asked = window.__TAURI__.core.invoke("transcription_model_gone", { provider, model }).catch(() => null)
      .then((answer) => (read.answer = answer));
    goneRead.set(key, read);
  }
  // Known already: drawn with the page, so that its button keeps the focus.
  if (read.answer === undefined) read.asked.then(paint);
  else paint(read.answer);
  return row;
}

// Settings' own transcription model, no longer offered by the service in use, one offered by name (`named`): the model
// proposed is saved by its button, for the host already agreed to, its key left as it is.
function hearingGone(shown, words, named, locked) {
  const [provider, gone] = [shown.transcription_provider, shown.transcription_model];
  return modelGone("transcription-gone", words, named ? provider : null, gone, locked, async (model, says) => {
    const asked = { provider, model, key: null, agreed: shown.transcription_agreed === keyHost(provider) };
    try {
      await settingsSaved(() => window.__TAURI__.core.invoke("transcription_saved", asked));
    } catch (why) {
      says.textContent = fill(words.not_saved, why);
      return;
    }
    // What was chosen in the form or answered by « Tester » was of the model left.
    delete guided.transcription.chosen.models;
    serviceAnswer = null;
    await refresh();
    document.getElementById("transcription-online")?.focus();
  });
}
