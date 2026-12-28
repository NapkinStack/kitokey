"use strict";
// A meeting to the trash from its page (D100, D121): once it went, the list focuses `trashedFocus`.
let trashedFocus = null;
// The bar of actions of the meeting drawn (D121): `datesOffer` puts « Agenda (n) » in it, before « Plus ».
let meetingBar = null;

// D121 4b: under 1400 px of window, the summary and the transcript are two tabs — D123's component, WAI-ARIA APG's
// Tabs —, « Compte rendu » first, the summary being what a meeting is opened for; from 1400 px side by side, the tabs
// gone and their panels plain boxes, nothing left for a screen reader to call a tab. The tab the user chose stays
// the meeting's while it is shown, through each redraw and each resize; a meeting without a summary yet opens on
// its transcript; one whose summary cannot be read, or did not start by itself, opens on it, where that is said (D67, D279).
const WIDE = matchMedia("(min-width: 1400px)");
// The meeting's tab holding an element chosen when that tab is hidden, before the element is focused: a focus given
// inside a hidden panel is lost on the page's body (D121 4b, D101).
function tabHolding(shown) {
  const panel = shown?.closest("#meeting [role=tabpanel]");
  if (panel?.hidden) document.getElementById(panel.getAttribute("aria-labelledby"))?.click();
}
let meetingTab = null;
let meetingLaidOut = null;
WIDE.addEventListener("change", () => meetingLaidOut?.());
function meetingTabs(columns, name, words, summary, transcript, summarised) {
  const first = meetingTab?.name === name ? meetingTab.key : summarised ? "minutes" : "transcript";
  // Opened on its summary, it stays there through a choice made in it (D279).
  if (first === "minutes") meetingTab = { name, key: first };
  let chosenByUser = false;
  const made = tabsOf("meeting-tabs", words.meeting_tabs, [["minutes", words.minutes_title, summary], ["transcript", words.transcript_title, transcript]],
    first, (key) => { if (chosenByUser) meetingTab = { name, key }; });
  chosenByUser = true;
  const laidOut = () => {
    const wide = WIDE.matches;
    made.list.hidden = wide;
    for (const panel of made.panels) {
      if (wide) {
        panel.removeAttribute("role");
        panel.removeAttribute("aria-labelledby");
        panel.removeAttribute("tabindex");
        panel.hidden = false;
      } else {
        panel.setAttribute("role", "tabpanel");
        panel.setAttribute("aria-labelledby", panel.id.replace("-panel-", "-tab-"));
        panel.tabIndex = 0;
      }
    }
    if (!wide) {
      const key = made.list.querySelector("[aria-selected=true]")?.dataset.key ?? first;
      made.panels.forEach((panel) => { panel.hidden = !panel.id.endsWith(`-panel-${key}`); });
    }
  };
  meetingLaidOut = laidOut;
  laidOut();
  columns.append(made.list, ...made.panels);
}

// Asked first in the platform's own dialog (D120's `ask`, PDR-0008): what the meeting holds, that the system's trash
// restores it, « Annuler » focused, the confirm destructive; Escape answers no, the focus back on « Plus ». Yes: sent
// as « Faire de la place » sends it, the whole folder to the system's trash; refused (being recorded or made), said.
async function trashAsked(session, transcript, minutes, words) {
  const name = nameOf(session);
  const held = [session.audio > 0, transcript.state === "present", minutes.state === "present"]
    .map((there, at) => (there ? words.trash_parts[at] : null))
    .filter(Boolean);
  const holds = held.length ? fill(words.trash_holds, new Intl.ListFormat(words.locale, { type: "conjunction" }).format(held)) : "";
  const yes = await ask({ title: words.trash_ask, says: [holds, words.trash_restore].filter(Boolean).join(" "),
    cancel: words.trash_cancel, confirm: words.trash_confirm, destructive: true });
  if (!yes) return;
  pageRefused("");
  try {
    await window.__TAURI__.core.invoke("freed", { names: [name], whole: true });
  } catch (why) {
    pageRefused(fill(words.trash_refused, why));
    return;
  }
  // The list next, the focus on the meeting after it — or before it, the last one —, or on the list.
  const links = [...document.querySelectorAll("#groups .session")];
  const at = links.findIndex((link) => link.getAttribute("href") === `#/meeting/${encodeURIComponent(name)}`);
  const next = at < 0 ? null : (links[at + 1] ?? links[at - 1] ?? null);
  trashedFocus = next ? next.getAttribute("href") : "";
  location.hash = "#/";
}

// After a drawing of the list: the focus a meeting gone to the trash asked for (D100).
// A making cancelled, its card saying it stopped: the page drawn anew offers to make it again, and the
// focus goes there once the drawing has given back its own place (D92, D101).
function cancelledFocused() {
  if (cancelledFrom === null) return;
  const said = document.getElementById(cancelledFrom.id);
  if (!said || said.dataset.name !== cancelledFrom.name || !said.classList.contains("stopped")) return;
  const offered = document.getElementById(said.id === "minutes-state" ? "make-minutes" : "make-transcript");
  if (!offered || offered.hidden) return;
  tabHolding(offered);
  offered.focus();
  cancelledFrom = null;
}

function trashedFocused() {
  if (trashedFocus === null || !(location.hash === "" || location.hash === "#/")) return;
  const to = trashedFocus;
  trashedFocus = null;
  const link = to ? document.querySelector(`#groups .session[href="${CSS.escape(to)}"]`) : null;
  const list = document.getElementById("list");
  if (link) link.focus();
  else if (list) {
    list.tabIndex = -1;
    list.focus();
  }
}

// D202 (PDR-0011 4): after a call, « Combien de personnes vous parlaient ? » — a region of the page, never a dialog, that
// takes no focus and is said politely; its answers the design system's segmented control (`.seg`) of native radios, one
// Tab stop. As D149's choice (#1592), the arrows move the check and never answer: a click, Space or Enter does, or the
// focus leaving with a number checked — an arrow passing through « 2 » would run the voices step on it. One answer folds
// it into « 3 personnes vous parlaient. Modifier »; « 5+ » asks the exact number in the same place, 5 to 20. Through a
// redraw of the same meeting, the same node, and what the person opened kept (`voicesOpen`).
let voicesOpen = null;
// The region drawn again for another service, or none — its meeting said confidential, or no longer (D239) —, or for
// another number of voices on the lines, one of them corrected (#2040).
let voicesServed = null;
// D239: `by`, the service that tells them and where it stands, and the number it told when it is not the one given. Not
// told yet, or failed, the live line says so and two buttons follow: ask the service, or tell them on this computer.
function voicesQuestion(session, given, words, same, by = { service: null, other: null }) {
  const name = nameOf(session);
  voicesServed = (of, changed) => of === name && document.getElementById("voices-asked")
    && voicesQuestion(session, given, words, true, { ...by, ...changed });
  const open = voicesOpen?.name === name ? voicesOpen.mode : given === null ? "ask" : "said";
  const key = JSON.stringify([given, open, by]);
  const kept = same && document.querySelector("#voices-asked:not(.names-card)");
  const region = kept || element("section", "voices-asked");
  region.dataset.name = name;
  // The voices made since this page was drawn: it is drawn again to show them (`readMakings`).
  region.dataset.made = String(makings?.voices_made[name] ?? 0);
  if (kept && kept.dataset.key === key) return kept;
  region.id = "voices-asked";
  region.dataset.key = key;
  // One live line, the same node from the question to its answer (ines' review of #1722): it asks, then says what was
  // kept, and only it is announced; the rest of the region is redrawn around it.
  const line = region.querySelector("#voices-line") || element("p");
  line.id = "voices-line";
  line.setAttribute("role", "status");
  const show = (said, ...rest) => {
    for (const child of [...region.children]) if (child !== line) child.remove();
    if (line.parentNode !== region) region.prepend(line);
    region.classList.toggle("is-said", said);
    region.append(...rest);
    return region;
  };
  const answer = async (hint) => {
    try {
      await window.__TAURI__.core.invoke("voices_given", { name, hint });
    } catch (why) {
      return pageRefused(sentenceOf(String(why)));
    }
    voicesOpen = { name, mode: "said" };
    voicesQuestion(session, hint, words, true, asked(by.service));
    document.getElementById("voices-change")?.focus();
  };
  // Asked of the service, or of none: nothing it said before holds.
  const asked = (service) => ({ service: service && { ...service, state: "chosen", said: null }, other: null });
  const told = async (command, service) => {
    try {
      await window.__TAURI__.core.invoke(command, { name });
    } catch (why) {
      return pageRefused(sentenceOf(String(why)));
    }
    voicesQuestion(session, given, words, true, asked(service));
    document.getElementById("voices-change")?.focus();
  };
  const reopen = (mode, focus) => {
    voicesOpen = { name, mode };
    voicesQuestion(session, given, words, true, by);
    document.getElementById(focus)?.focus();
  };
  if (open === "said") {
    const answered = element("span", "", given === 1 ? words.voices_given_one
      : by.other !== null ? fill(words.voices_told_other, given, by.other) : fill(words.voices_given, given));
    answered.id = "voices-said";
    const said = element("span");
    said.append(answered);
    line.replaceChildren(icon("users"), said);
    const change = element("button", "button secondary", words.voices_change);
    change.type = "button";
    change.id = "voices-change";
    change.setAttribute("aria-describedby", "voices-said");
    change.addEventListener("click", () => reopen("ask", given > 4 ? "voices-more" : given ? `voices-${given}` : "voices-1"));
    // One voice is told from none: nothing is offered for it (#1795).
    if (given === 1) return show(true, change);
    if (by.service) {
      const { host, state, said: why } = by.service;
      if (state === "chosen") return show(true, change);
      const failed = state === "failed";
      const need = fill(failed ? words.voices_service_failed : words.voices_service_offer, host);
      said.append(" ", element("span", "need", why ? `${need} ${why}` : need));
      const again = element("button", "button secondary", failed ? words.try_again : words.voices_service_do);
      again.id = "voices-again";
      again.addEventListener("click", () => told("voices_again", by.service));
      const here = element("button", "button secondary", words.engine_here);
      here.id = "voices-here";
      here.addEventListener("click", () => told("voices_on_this_computer", null));
      const does = element("div", "voices-does");
      for (const button of [again, here]) {
        button.type = "button";
        button.setAttribute("aria-describedby", "voices-line");
        does.append(button);
      }
      return show(true, change, does);
    }
    show(true, change, element("div", "voices-offer"));
    paintVoicesOffer(region);
    return region;
  }
  // The same words kept as they are: a status whose text is written again is said again (ines, #1722).
  if (line.textContent !== words.voices_asked) line.replaceChildren(words.voices_asked);
  const set = element("fieldset");
  set.setAttribute("aria-labelledby", "voices-line");
  if (open === "exact") {
    const field = element("input");
    field.type = "number";
    field.id = "voices-exact";
    field.min = "5";
    field.max = "20";
    field.value = given > 4 ? String(given) : "";
    field.setAttribute("aria-label", words.voices_exact);
    const hint = element("p", "hint", words.voices_exact_hint);
    hint.id = "voices-exact-hint";
    const refused = element("p", "note warn", words.voices_exact_refused);
    refused.id = "voices-exact-said";
    refused.setAttribute("role", "alert");
    refused.hidden = true;
    field.setAttribute("aria-describedby", "voices-exact-hint voices-exact-said");
    const ok = element("button", "button primary", words.voices_exact_do[0]);
    ok.type = "submit";
    const back = element("button", "button secondary", words.voices_exact_do[1]);
    back.type = "button";
    back.id = "voices-exact-back";
    back.addEventListener("click", () => reopen("ask", given > 4 || !given ? "voices-more" : `voices-${given}`));
    const form = element("form", "voices-exact");
    form.noValidate = true;
    form.append(field, ok, back);
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      const number = Number(field.value);
      if (!Number.isInteger(number) || number < 5 || number > 20 || field.value.trim() === "") {
        refused.hidden = false;
        field.setAttribute("aria-invalid", "true");
        return field.focus();
      }
      answer(number);
    });
    set.append(form, hint, refused);
    return show(false, set);
  }
  const hint = element("p", "hint", words.voices_asked_hint);
  hint.id = "voices-hint";
  // The service counts them itself, whether it takes the number or not (D239).
  if (by.service) hint.append(element("br"), fill(words.voices_service_number, by.service.host));
  set.setAttribute("aria-describedby", "voices-hint");
  const group = element("div", "seg");
  let arrowed = false;
  const radios = ["1", "2", "3", "4", "more"].map((value) => {
    const label = element("label");
    const radio = element("input");
    radio.type = "radio";
    radio.name = "voices-number";
    radio.value = value === "more" ? "5+" : value;
    radio.id = `voices-${value}`;
    radio.checked = value === "more" ? given > 4 : given === Number(value);
    label.append(radio, element("span", "", value === "more" ? words.voices_more : value));
    group.append(label);
    return radio;
  });
  const chosen = (radio) => (radio.id === "voices-more" ? reopen("exact", "voices-exact") : answer(Number(radio.value)));
  // A click on the answer already checked changes nothing, so no `change` comes: « 5+ » after « 7 » still opens the
  // exact number, « 3 » after « 3 » still answers.
  let checked = radios.find((radio) => radio.checked) ?? null;
  group.addEventListener("click", (event) => {
    if (event.target === checked && !arrowed) chosen(event.target);
  });
  group.addEventListener("pointerdown", () => (arrowed = false));
  group.addEventListener("keydown", (event) => {
    arrowed = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key);
    if ((event.key === " " || event.key === "Enter") && event.target.type === "radio") {
      event.preventDefault();
      event.target.checked = true;
      chosen(event.target);
    }
  });
  group.addEventListener("change", (event) => {
    checked = event.target;
    if (!arrowed) chosen(event.target);
    arrowed = false;
  });
  group.addEventListener("focusout", (event) => {
    const checked = radios.find((radio) => radio.checked && radio.id !== "voices-more");
    if (!group.contains(event.relatedTarget) && checked && Number(checked.value) !== given) answer(Number(checked.value));
  });
  set.append(hint, group);
  return show(false, set);
}

// #1795: under the number given, the voices' two files offered while they are not here — nothing is fetched before the
// press. What they are for, then why their fetch failed, is said by the region's one live line, with the number; the
// control is D222's, one for both files. Another model on its way first, it waits its turn, in words.
// Gone once they came, the focus it held on « Modifier », never the page's start (WCAG 2.2 SC 2.4.3).
function paintVoicesOffer(region = document.getElementById("voices-asked")) {
  const holder = region?.querySelector(".voices-offer");
  if (!holder || makings === null) return;
  const shown = makings.voices_offer;
  const focused = holder.contains(document.activeElement);
  if (!voicesDrawn(holder, shown, region.dataset.name)) return;
  const said = region.querySelector("#voices-said").parentElement;
  const need = shown && (shown.state === "failed" ? `${words.voices_not_fetched} ${shown.said}` : words.voices_needed);
  // The same words kept as they are: a status whose text is written again is said again (ines, #1722).
  if (!shown) while (said.childNodes.length > 1) said.lastChild.remove();
  else if (said.childElementCount === 1) said.append(" ", element("span", "need", need));
  else if (said.lastElementChild.textContent !== need) said.lastElementChild.textContent = need;
  if (focused) (document.getElementById("voices-fetch") ?? document.getElementById("voices-change"))?.focus();
}
// The same on the voices' card in Settings (D223), why it failed said under the card.
function paintVoicesCard(holder = document.querySelector("#settings .voices-offer"), failed = document.getElementById("voices-fetch-said")) {
  if (!holder || makings === null) return;
  const newer = makings.voices_newer;
  const shown = makings.voices_offer ?? newer;
  // The newer ones came: the page drawn again with what is now in use, once (D241).
  if (!shown && holder.dataset.newer) {
    delete holder.dataset.newer;
    return void refresh();
  }
  if (newer) holder.dataset.newer = "true";
  // Come between two readings, their download never seen to end: drawn again for its « Ready », once, before its
  // control goes — the focus on it is then placed back as after any drawing.
  if (!shown && holder.closest(".engine-card")?.dataset.state === "download" && holder.dataset.key !== "null") {
    holder.dataset.key = "null";
    return void refresh();
  }
  const focused = holder.contains(document.activeElement);
  if (!voicesDrawn(holder, shown)) return;
  failed.textContent = shown?.state === "failed" ? `${words.voices_not_fetched} ${shown.said}` : newer ? words.model_newer : "";
  if (focused) document.getElementById("voices-fetch")?.focus();
}
// The voices' files' control in `holder`, drawn when what it says changed; else its progress alone, and false.
function voicesDrawn(holder, shown, name = null) {
  const coming = shown?.state === "coming" ? { file: "voices", held: shown.held, bytes: shown.bytes } : null;
  const key = JSON.stringify(shown && [shown.state, shown.said, coming ? null : shown.missing]);
  if (holder.dataset.key === key) {
    measuredAgain(holder, coming);
    return false;
  }
  holder.dataset.key = key;
  holder.hidden = !shown;
  holder.replaceChildren(...(shown ? voicesFetch(shown, coming, name) : []));
  return true;
}
function voicesFetch(shown, coming, name) {
  if (shown.state === "waiting") {
    const waits = element("span", "says", words.voices_fetch_waiting);
    waits.id = "voices-fetch";
    waits.tabIndex = -1;
    return [waits];
  }
  const { invoke } = window.__TAURI__.core;
  return [downloadControl({ id: "voices-fetch", verb: shown.state === "failed" ? words.try_again : words.offered_fetch, bytes: shown.missing,
    coming, task: words.fetching_voices, fetch: () => invoke("voices_fetch", { name }), stop: () => invoke("voices_cancel") })];
}

// What each meeting's export said, kept by the meeting: coming back to the window — from the system's own dialog too —
// draws its page anew, and another meeting's page may be open when it ends. Said on its own page alone, and forgotten
// once read there and left.
const shareSaid = new Map();
function sayShared(name, text, { refused = "", making = false, done = false } = {}) {
  shareSaid.set(name, { text, refused, making, done, read: false });
  if (document.getElementById("meeting").dataset.name === name) sharePainted(name);
}
function sharePainted(name) {
  const kept = shareSaid.get(name);
  if (!kept) return;
  document.getElementById("share-said").textContent = kept.text;
  document.getElementById("share-show").hidden = !kept.done;
  // The banner keeps what it says through a redraw: said once.
  if (kept.refused && !kept.read) pageRefused(kept.refused);
  kept.read = !kept.making;
}

function showMeeting({ session, transcript, minutes, developer, listen: listened, context, confidential, language, languages, meeting_language, apple, system_language, models_gone, kept_minutes, kept_transcripts, minutes_other_version, speakers, voices, voices_lost, voices_asked, voices_blocked, voices_given, voices_told_other, voices_stage, voices_told_at, names, minutes_ran_on, after_offered, minutes_held_back, title_offered, title_kept, speed, speeds, problem_told }, words) {
  const page = document.getElementById("meeting");
  const top = element("div", "meeting-top");
  const name = nameOf(session);
  // One bar of actions (D121), each its words and its icon: « Partager », « Agenda (n) » once a date is found
  // (`datesOffer` puts it here), and the rarer ones behind « Plus »; redoing is each card's own (D160).
  const actions = element("div", "actions");
  actions.id = "meeting-actions";
  meetingBar = actions;
  const press = (id) => () => document.getElementById(id)?.click();
  // What an export became, said once in place (#1252): the file's name, or why it could not be written.
  const shared = element("p", "note");
  shared.id = "share-said";
  shared.setAttribute("role", "status");
  // Its folder opened in the system's file manager, as a browser offers it for a download (D282).
  const show = element("button", "button ghost", words.export_show);
  show.type = "button";
  show.id = "share-show";
  show.hidden = true;
  show.setAttribute("aria-describedby", shared.id);
  show.addEventListener("click", () => {
    pageRefused("");
    window.__TAURI__.core.invoke("open_exported", { name }).catch((why) => pageRefused(why));
  });
  const sharing = element("div", "sharing");
  sharing.append(shared, show);
  // « Partager »'s exports (D121): the summary alone, as a PDF or Markdown, where the user chooses in the system's
  // dialog, written by `kitokey-export` (exporting/v1). Nothing when the dialog is closed.
  const exportTo = (format) => async () => {
    sayShared(name, "");
    pageRefused("");
    const to = await window.__TAURI__.core.invoke("export_file_chosen", { name, format }).catch(() => null);
    if (!to) return;
    sayShared(name, words.export_making, { making: true });
    try {
      await window.__TAURI__.core.invoke("meeting_export", { name, format, to });
      sayShared(name, fill(words.export_done, to.split(/[\\/]/).pop()), { done: true });
    } catch (why) {
      sayShared(name, "", { refused: sentenceOf(String(why)) });
    }
  };
  // « Envoyer… » sends where a channel is set up; with none, the summary's card says so (`sending_of`) and the item
  // becomes « Ajouter un canal », Settings' form in a sheet of the page (D121, criterion 2).
  shareAddsChannel = false;
  // Never silent (D67): with no summary yet, or before the channels are read (or when they could not be), said in place.
  const shareSend = () => {
    if (document.getElementById("send-open")) return press("send-open")();
    if (shareAddsChannel) return channelSheet(words);
    pageRefused(minutes.state === "present" ? words.send_unread : words.send_nothing);
  };
  const share = moreActions([["share-send", words.send_open, shareSend], ["share-copy", words.copy_minutes, press("copy-minutes"), false, [keysHeld()[3], "Control+Shift+C"]],
    ["share-pdf", words.export_pdf, exportTo("pdf")], ["share-md", words.export_md, exportTo("md")]], words,
    { id: "share-open", menuId: "share-menu", glyph: "share", label: words.meeting_share, name: words.meeting_share, chevron: true });
  // A confidential meeting is shared explicitly, and the menu says how (PDR-0007, amended 2026-11-24): its line heard
  // as the menu's description, never a menu item.
  if (session.confidential) {
    const menu = share.querySelector(".menu");
    const note = element("p", "menu-note");
    note.append(icon("lock"), element("span", "", words.share_confidential));
    note.id = "share-confidential";
    note.setAttribute("role", "none");
    menu.prepend(note);
    menu.setAttribute("aria-describedby", note.id);
  }
  // One way to redo (D160): each card its own « Refaire… », opening D122's dialog set to its step, and its « Versions »
  // once a version is kept beside the one shown (D121 4a, D113, D189: every one, newest first) — never in the bar,
  // never a button that lists nothing.
  const previous_minutes = kept_minutes[0] ?? null;
  const previous_transcript = kept_transcripts[0] ?? null;
  const kept = [];
  if (kept_minutes.length && minutes.state === "present")
    kept.push({ step: "minutes", title: words.minutes_title, current: versionSaid(words, minutes, minutes.model ? modelSaid(minutes.model) : ""),
      previous: kept_minutes.map((seen) => ({ line: versionSaid(words, seen, seen.model ? modelSaid(seen.model) : ""), seen })) });
  if (kept_transcripts.length && transcript.state === "present")
    kept.push({ step: "transcript", title: words.transcript_title, current: versionSaid(words, transcript, heardBy(words, transcript.engine, transcript.model)),
      previous: kept_transcripts.map((seen) => ({ line: versionSaid(words, seen, heardBy(words, seen.provider, seen.model)), seen })) });
  const cardTools = (card, step, redo) => {
    const copy = card.querySelector(step === "minutes" ? "#copy-minutes" : "#copy-transcript");
    if (!copy) return card;
    const own = kept.filter((part) => part.step === step);
    // Each its name in the design system's tooltip (D144 3), before the copy's own.
    const tools = [];
    if (own.length) {
      const versions = iconButton("history", words.versions, `${step}-versions`);
      versions.addEventListener("click", () => versionsDialog(session, words, own, speakers));
      tools.push(tipped(versions, words.versions));
    }
    const again = iconButton("rotate-ccw", words.meeting_redo, `${step}-redo`);
    again.addEventListener("click", redo);
    tools.push(tipped(again, words.meeting_redo));
    // The voices alone, the transcript as it is (D254).
    if (step === "transcript" && (voices_asked || voices_blocked)) tools.push(voicesRedo(session, words));
    (copy.closest(".tipped") ?? copy).before(...tools);
    return card;
  };
  // The rarer actions, behind « Plus » (D89, board 4; D121): the name, as its heading clicked; the trash
  // last, asked in a dialog first, « Annuler » focused, its confirm destructive (PDR-0008).
  const rarer = [
    ["rename-item", words.rename_meeting, () => document.getElementById("rename")?.click()],
  ];
  // In developer mode: this meeting's logs, to send to whoever looks into it — nothing of the
  // meeting is in them (D29).
  if (developer) {
    // A failure said where a screen reader hears it; what it copied, by the toast.
    const copied = element("span", "says", "");
    copied.setAttribute("role", "status");
    rarer.push(["copy-diagnostic", words.copy_diagnostic, async () => {
      try {
        const lines = await window.__TAURI__.core.invoke("diagnostic", { name });
        await navigator.clipboard.writeText(lines);
        copied.textContent = "";
        say(lines ? words.diagnostic_copied : words.diagnostic_empty);
      } catch {
        copied.textContent = words.diagnostic_not_copied;
      }
    }]);
    top.append(copied);
  }
  if (problem_told) rarer.push(["problem-tell", words.problem_tell, () => problemDialog(name, words)]);
  rarer.push(["trash-meeting", words.trash_meeting, () => trashAsked(session, transcript, minutes, words), true]);
  actions.append(share, moreActions(rarer, words));
  // The way back is the pane's, under 840 px alone (D61).
  top.append(actions);
  // The meeting's header (D89, board 4): a bar of 56 px, its name, how long beside it — never how
  // heavy, a file's size (D145) —, its actions at their right.
  const head = element("div", "meeting-head");
  const title = element("section", "meeting-title");
  const named = element("div", "named");
  // Named by its minutes (D48): the date above the name.
  if (session.title) named.append(guessedOn(session, words, true));
  named.append(meetingName(session, words));
  const proposing = titleButton(session, { transcript, minutes, title_offered, title_kept }, words);
  // On the date's line; with no title the date is the name, and that line is the name's: the head stays 56 px (D89).
  if (proposing) (named.querySelector(".on") ?? named).append(proposing);
  named.classList.toggle("arrives", titleArrives);
  titleArrives = false;
  const lasts = element("span", "lasts");
  if (session.seconds !== null) lasts.append(element("span", "length", length(session.seconds)));
  const held = holdings(session, words, true);
  // While it records, said confidential (#1204, D60): the lock and its word first, beside « Enregistrement », as the
  // bar shows it; at rest, the page's own switch says it.
  if (session.confidential && session.state === "recording") held.prepend(lockedChip(words));
  title.append(named, lasts, held);
  // What an export became, on its own line under the bar (the audit of #1320 against v5): never beside it, where a long
  // file name would push the bar out of sight.
  head.append(title, top, sharing);
  const said = transcript.state === "present" ? transcript.segments : [];
  const total = session.seconds || said.reduce((end, s) => Math.max(end, s.end), 0) || 1;
  const drawn = element("section", "card drawn");
  const legend = element("div", "legend");
  // While it records (#1076): the time running in place of the range, read as the bar reads it.
  const live = session.state === "recording";
  // A legend names what is drawn: none before a transcript (#1116); while it records, the labels stand under the meters.
  if (transcript.state === "present") legend.append(element("span", "here", words.here_described), element("span", "remote", words.remote_described));
  if (!live) legend.append(element("span", "range", `${clock(0)} – ${clock(total)}`));
  const drawing = element("div", "drawing");
  if (live) {
    // Large in the who-spoke area while it records (#1112), as Voice Memos and Granola centre it, the meters under it.
    const time = element("span", "live-time", elapsed(0));
    time.id = "page-time";
    const now = element("div", "live-now");
    now.append(time, ...pageLevels(nameOf(session), time, words));
    drawing.append(now);
  } else if (transcript.state === "present" && session.audio > 0) {
    // Its sound's own shape (#1201), read by the shell as its transcript began and kept (D188): drawn at once, as
    // Descript, Riverside and Voice Memos open a recording. Not kept yet — recorded before, or still being read —, one
    // neutral placeholder holds the drawing's place at its height until the shape fades in; who spoke, from the
    // transcript, only where no track reads — never one drawing replaced by another (D188, reversing D158).
    // Read once for this page's life (ines, #1555): drawn again where it stands, its shape is there at once, no
    // fade again — the fade says the content arrived, not that the page was redrawn.
    const known = `${nameOf(session)}\n${session.audio}`;
    const shape = (peaks) => (peaks ? waveform(peaks, total) : relief(said, total, words));
    if (peaksRead.has(known)) drawing.append(shape(peaksRead.get(known)));
    else {
      const waiting = element("div", "wave-waiting");
      waiting.setAttribute("aria-hidden", "true");
      waiting.append(element("i"));
      drawing.append(waiting);
      const read = (peaks) => {
        if (peaks !== undefined) peaksRead.set(known, peaks);
        if (!waiting.isConnected) return;
        const drawn = shape(peaks ?? null);
        drawn.classList.add("arrives");
        waiting.replaceWith(drawn);
      };
      window.__TAURI__.core.invoke("peaks_of", { name: nameOf(session) }).then(read, () => read(undefined));
    }
  } else if (transcript.state === "present") drawing.append(relief(said, total, words));
  else {
    // No transcript yet (#1116, the decider): one line says when who spoke will appear, no blank canvas. Outside the
    // drawing (#1134), which is the player's slider once the sound plays: a slider's children are presentational
    // (WAI-ARIA 1.2). The drawing is then a bare track, as Voice Memos' and Otter's before their transcript.
    const later = element("p", "note", words.who_spoke_later);
    later.id = "who-spoke-later";
    drawn.append(later);
    drawing.classList.add("bare");
  }
  // While it records, the legend's labels stand under their meters; at rest, the legend in its place — none while
  // nothing is drawn to name or to scale (#1134): the header says the meeting's length.
  drawn.append(drawing);
  if (!live && transcript.state === "present") drawn.append(legend);
  // No player while it records (#1130), as Voice Memos and Granola play a meeting once it stops: the drawing,
  // made its slider, would make the meters inside it presentational (WAI-ARIA 1.2), and a press on the time a seek.
  // A sound that does not play has no card (D121 criterion 5, the audit of 2026-11-26: a card with nothing to play read
  // as a fault): one muted line says why in its place, above the tabs, as Otter and Granola draw no player without audio.
  const sound = live || listened ? drawn
    : playerBar(session, listened, total, words, drawing, { speed, speeds }, [transcript.state === "present", minutes.state === "present"]);
  if (!live && listened) drawn.append(playerBar(session, listened, total, words, drawing, { speed, speeds }));
  const columns = element("div", "columns");
  // The models each line offers, read once for both (D93).
  const onPage = pageModels(session);
  const written = minutesCard({ ...minutes, ran_on: minutes_ran_on }, words, session, transcript, onPage, previous_minutes, speakers?.me);
  // Under the first summary alone (D227, PDR-0013 decision 2): Settings' tab of that name (D246).
  if (after_offered) {
    const offer = element("a", "button ghost", words.after_offer);
    offer.id = "after-offer";
    offer.href = "#/settings/after";
    offer.addEventListener("click", () => (afterAsked = true));
    written.append(offer);
  }
  meetingTabs(columns, nameOf(session), words,
    cardTools(written, "minutes",
      () => redoDialog(session, words, "minutes")),
    cardTools(transcriptCard(transcript, words, session, previous_transcript, speakers, voices, voices_lost), "transcript",
      () => redoDialog(session, words, "transcription", transcript.segments.some((segment) => segment.edited))), minutes.state !== "absent" || minutes_held_back);
  // Shown again when the window comes forward: a search in progress in this meeting is kept.
  const searching = page.dataset.name === nameOf(session) ? (document.getElementById("search")?.value ?? "") : "";
  // A name being typed is kept the same way, with its refusal and where the caret was (D70).
  const naming = document.querySelector("#naming:not([data-saving])");
  const namingRefused = document.getElementById("naming-said")?.textContent ?? "";
  const same = page.dataset.name === nameOf(session);
  const typing = same && naming ? { value: naming.value, caret: naming.selectionStart, end: naming.selectionEnd, focused: document.activeElement === naming } : null;
  // And a line being corrected, found again by its pencil's id (D101): what is typed and its caret, the focus in it (#1403).
  // Left, it is saved and closes; one being saved is drawn from the file.
  const correcting = same ? document.querySelector("#meeting .lines .correcting") : null;
  const correction = correcting && document.activeElement === correcting
    ? { pencil: correcting.closest("li").querySelector(".edit").id, value: correcting.value, caret: correcting.selectionStart, end: correcting.selectionEnd }
    : null;
  if (correction) correcting.dataset.redrawn = "";
  // And the caret of a field the page always has — the context, the search —, its text put back with it (#1842).
  const caretBack = same ? caretKept("#context-text, #search, .name-does input") : null;
  page.dataset.name = nameOf(session);
  const [secret, left, secretDescribed] = confidentialCard(session, confidential, words);
  const [spoken, spokenSaid] = languageRow(
    (chosen) => window.__TAURI__.core.invoke("language_set", { name: nameOf(session), language: chosen }),
    language, languages, words, meeting_language, apple, system_language, "meeting-language", "language-said", nameOf(session),
  );
  // A model the meeting chose and cannot have now (D91): Settings' stands in, said, as Auto for a microphone.
  const gone = element("p", "note warn");
  gone.id = "models-gone";
  gone.textContent = models_gone.map((one) => standInSaid(words, one)).join(" ");
  gone.hidden = models_gone.length === 0;
  // The meeting's folder, in « Détails » (D121 4b): refused, said in the page's banner (`pageRefused`). On the row of the context
  // and the language, as they are drawn: its icon, its word, its own width (mock-up v5's folder, v5-accepted.html:733).
  const folderOpen = element("button", "setting");
  folderOpen.append(icon("folder"), element("b", "value", words.open_folder));
  folderOpen.type = "button";
  folderOpen.id = "open-folder";
  folderOpen.addEventListener("click", () => {
    pageRefused("");
    window.__TAURI__.core.invoke("open_folder", { name: nameOf(session) }).catch((why) => pageRefused(why));
  });
  const settings = contextCard(session, { context, transcript, minutes }, words, [spoken, folderOpen], [spokenSaid, gone]);
  const details = detailsCard(session, transcript, words, namesHeld(speakers, voices), settings);
  // The pill at the bar's end, as mock-up v5 draws it, in the bar's row (D172 1); off, an icon button at every width, its
  // lock alone, its word kept as its name (window.css).
  const privacy = element("div", "meeting-private");
  privacy.append(left, secret, secretDescribed);
  top.append(privacy);
  // The trash's question in its own card, under the head, as wide as the page's cards (D100).
  // Its making under its head (D92), painted with the makings: the design system's progress card (D153, D232), its
  // task line, then each step named with its state.
  const making = element("section", "progress");
  making.id = "making";
  // A status, busy while it is made (D165): its step said by its own live region, its clock never said.
  making.setAttribute("role", "status");
  // A status is atomic by default: any change in it — its clock's tick — would have it read whole (ines on #1576).
  making.setAttribute("aria-atomic", "false");
  // Named by what it says: it takes the focus of a step told again that has no « Annuler » (`placeBack`).
  making.setAttribute("aria-labelledby", "making-step");
  making.dataset.name = nameOf(session);
  making.hidden = true;
  // The same meeting drawn again — its transcript written, say —: its step's live region is the same
  // node, never one said anew, and the bar is painted before anything can show it missing.
  const step = (same && document.getElementById("making-step")) || element("b", "what");
  step.id = "making-step";
  step.setAttribute("aria-live", "polite");
  // « Annuler » in it the same node too: a keyboard user who has reached it keeps it (#1502).
  const cancel = (same && document.querySelector("#making .cancel")) || element("span", "cancel");
  const task = element("div", "task");
  task.append(icon(STEP_ICONS.transcript), step, element("span", "left"), cancel);
  // Its steps, each in words: their changes said by the step's own live region, never read again whole (D232).
  const steps = element("ol", "steps");
  // A list said as one where WebKit drops it for `list-style: none` under VoiceOver (#1770 F2).
  steps.setAttribute("role", "list");
  steps.setAttribute("aria-live", "off");
  steps.setAttribute("aria-label", words.steps_named);
  const detail = element("code", "detail");
  detail.hidden = true;
  making.append(task, steps, detail);
  stepsRead(nameOf(session), transcript, voices_stage, minutes, minutesStale(minutes, transcript, minutes_other_version));
  // The page's banner of refusals (`pageRefused`), above the tabs: the same node through a redraw of the same meeting, so
  // that what it says stays and is not announced again; another meeting starts with none.
  const banner = (same && document.getElementById("page-said")) || element("div", "banner warning");
  if (!banner.id) {
    banner.id = "page-said";
    banner.setAttribute("role", "alert");
    banner.append(icon("triangle-alert"), element("p", ""));
    banner.hidden = true;
  }
  // The question after a call (D202), under the making; the focus it held given back once the page is drawn again.
  const voicesHeld = document.activeElement?.closest?.("#voices-asked") ? document.activeElement.id : null;
  // Its voices told, the names proposed for them take its place (D255).
  const segments = transcript.state === "present" ? transcript.segments : [];
  const asking = namesStand(session, names, voices_told_at, voices, same) ? [namesCard(session, names, segments, { ...speakers, voices }, words)]
    : voices_asked ? [voicesQuestion(session, voices_given ?? null, words, same, { service: confidential.voices_service, other: voices_told_other })] : [];
  page.replaceChildren(head, making, ...asking, details, sound, banner, columns);
  sharePainted(nameOf(session));
  if (voicesHeld && document.activeElement?.id !== voicesHeld) document.getElementById(voicesHeld)?.focus();
  paintBar();
  // The line being said, marked while it plays; the page stays where the user left it (D26, the
  // decider, 2026-10-24: following the line was intrusive).
  if (player?.name === nameOf(session)) {
    const lines = [...page.querySelectorAll(".lines li")];
    let marked = null;
    // The player it follows, not the page's: a stopped one still says its last pause, after the
    // page let it go.
    const followed = player;
    followed.listeners.add((at) => {
      const now = lines.findLast((line) => Number(line.dataset.start) <= at) ?? null;
      if (now === marked) return;
      marked?.classList.remove("now");
      now?.classList.add("now");
      marked = now;
    });
    followed.listeners.forEach((listener) => listener(followed.time()));
  }
  const search = document.getElementById("search");
  if (search && searching) {
    search.value = searching;
    search.dispatchEvent(new Event("input"));
  }
  caretBack?.();
  if (typing) {
    const button = document.getElementById("rename");
    // Typed in, it takes the focus back; the user gone elsewhere, they are not brought back.
    nameField(button.parentElement, button, session, words, typing.value, namingRefused, typing.focused);
    if (typing.focused) document.getElementById("naming").setSelectionRange(typing.caret, typing.end);
  }
  const pencil = correction && document.getElementById(correction.pencil);
  if (pencil && !pencil.hidden) {
    pencil.click();
    const field = pencil.closest("li").querySelector(".correcting");
    field.value = correction.value;
    field.setSelectionRange(correction.caret, correction.end);
  }
  cued(page, nameOf(session));
}

