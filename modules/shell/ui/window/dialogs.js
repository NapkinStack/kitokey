"use strict";
// A destination's form (D110, D121): its kind a tile each, its name, its address, « Ajouter »; Settings' own and the
// meeting page's sheet's, each its own ids from `prefix`. `added(name)` runs once it is kept, and says it.
function destinationForm(words, locked, prefix, added) {
  const kinds = { webhook: 0, discord: 1, slack: 2 };
  const adding = element("div", "fields adding");
  adding.id = `${prefix}-adding`;
  // Its kind a tile each (#1238), as a desktop offers a few kinds: its mark or the page's icon, its name; a radio group
  // the arrows move in, its first chosen at first, as the list's first was.
  // On a whole line, as the address: the three tiles side by side.
  const kindField = element("div", "field kinds whole");
  const kindName = element("span", "name", words.destination_fields[0]);
  kindName.id = `${prefix}-kind-name`;
  const tiles = element("div", "tiles");
  tiles.setAttribute("role", "radiogroup");
  tiles.setAttribute("aria-labelledby", kindName.id);
  for (const [value, index] of Object.entries(kinds)) {
    const tile = element("label", "tile");
    const input = element("input");
    input.type = "radio";
    input.name = `${prefix}-kind`;
    input.value = value;
    input.id = `${prefix}-kind-${value}`;
    input.checked = index === 0;
    input.disabled = locked;
    tile.append(input, kindMark(value), element("span", "", words.destination_kinds[index]));
    tiles.append(tile);
  }
  kindField.append(kindName, tiles);
  const kind = { get value() { return tiles.querySelector("input:checked")?.value ?? "webhook"; }, focus: () => tiles.querySelector("input:checked")?.focus() };
  const [namedField, named] = guidedField(`${prefix}-name`, words.destination_fields[1], "text", "", locked);
  named.maxLength = 40;
  named.autocomplete = "off";
  const [addressField, address] = guidedField(`${prefix}-address`, words.destination_fields[2], "url", "", locked);
  addressField.classList.add("whole");
  address.autocomplete = "off";
  address.spellcheck = false;
  address.setAttribute("aria-describedby", `${prefix}-address-said`);
  const addressSaid = element("p", "says", words.destination_address_said);
  addressSaid.id = `${prefix}-address-said`;
  const add = element("button", "button secondary", words.destination_add);
  add.type = "button";
  add.id = `${prefix}-add`;
  add.disabled = locked;
  const result = element("p", "says");
  result.id = `${prefix}-said`;
  result.setAttribute("role", "status");
  add.addEventListener("click", () => {
    add.disabled = true;
    window.__TAURI__.core
      .invoke("destination_added", { kind: kind.value, name: named.value, address: address.value })
      .then(
        () => {
          // Kept: the address leaves the page at once; whoever opened the form says it.
          const name = named.value.trim();
          address.value = "";
          return added(name);
        },
        (why) => {
          result.textContent = fill(words.destination_not_added, why);
          add.disabled = locked;
        },
      );
  });
  adding.append(
    kindField,
    namedField,
    addressField,
    addressSaid,
    add,
    result,
  );
  return { adding, kind, result, add };
}

// « Ajouter un canal » (D121, criterion 2): Settings' channel form in a sheet of the meeting's page, the platform's modal
// `<dialog>` (D120) — titled, the rest inert, Escape or « Annuler » closing it, nothing kept —, the focus on its first
// field and back where it was. A channel added closes it; the page, drawn again, sends to it, and says it once.
function channelSheet(words) {
  const back = document.activeElement;
  const dialog = element("dialog", "dialog sheet");
  const heading = element("h2", "", words.channel_add);
  heading.id = "channel-sheet-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const close = () => {
    dialog.close();
    dialog.remove();
    if (back instanceof HTMLElement && back.isConnected) back.focus();
  };
  const { adding, kind, add } = destinationForm(words, false, "channel", (name) => {
    close();
    return refresh().then(() => {
      const said = document.getElementById("share-said");
      if (said) said.textContent = fill(words.destination_added, name);
      document.getElementById("share-open")?.focus();
    });
  });
  const cancel = element("button", "button secondary", words.send_cancel);
  cancel.type = "button";
  cancel.addEventListener("click", close);
  // Its answers together, as the platform's dialogs and `ask()` put them: the safe one first, « Ajouter » the primary.
  add.className = "button primary";
  const actions = element("div", "actions");
  actions.append(cancel, add);
  dialog.append(heading, element("p", "says", words.destinations_said), adding, actions);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    close();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  kind.focus();
}

// « Refaire le compte rendu » and « Refaire la transcription » (D121, criterion 3; no ellipsis, the voice guide D124): a dialog of the page (D120) with D122's
// engine card for the meeting, its own choice checked — « Par défaut » being Settings' —, the panels' notes, « Annuler »
// then a button naming the making, never an engine. Another engine chosen is kept for the meeting first, as Refaire…
// keeps it (D93, D96); then the making starts, said where it is made (D25). Escape keeps everything as it was.
// The page's one banner of refusals (D121 4b-2b, criterion 5): the trash, the folder, an export, a send, « Confidentielle »,
// the models « Refaire » reads — a page's error in a banner, a field's beside its field, as GNOME's and Apple's HIG
// place them. An alert, one sentence at a time, the last replacing the one before; the focus left where it is; emptied
// when the next of these actions begins, never by a timer (WCAG 2.2.1). Successes are the toast's, never said here.
function pageRefused(sentence) {
  const banner = document.getElementById("page-said");
  if (!banner) return;
  banner.querySelector("p").textContent = sentence;
  banner.hidden = sentence === "";
}

// A question the platform asks (D120, PDR-0008): its own modal `<dialog>` — the rest of the window inert, Escape
// answering no —, its title, what it says, its safe answer first and focused, the other destructive when the
// action deletes. The focus back where it was. True if the user said yes.
function ask({ title, says, cancel, confirm, destructive = false }) {
  const back = document.activeElement;
  const dialog = element("dialog", "dialog");
  const heading = element("h2", "", title);
  heading.id = "ask-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  const no = element("button", "button secondary", cancel);
  const yes = element("button", `button ${destructive ? "destructive" : "primary"}`, confirm);
  for (const answer of [no, yes]) answer.type = "button";
  no.dataset.role = "cancel";
  const actions = element("div", "actions");
  actions.append(no, yes);
  dialog.append(heading, element("p", "", says), actions);
  document.body.append(dialog);
  return new Promise((answered) => {
    const close = (said) => {
      dialog.close();
      dialog.remove();
      if (back instanceof HTMLElement && back.isConnected) back.focus();
      answered(said);
    };
    no.addEventListener("click", () => close(false));
    yes.addEventListener("click", () => close(true));
    dialog.addEventListener("cancel", (event) => {
      event.preventDefault();
      close(false);
    });
    roundTheDialog(dialog);
    dialog.showModal();
    no.focus();
  });
}

// A modal dialog's Tab and Shift+Tab go round its controls (WAI-ARIA APG, Dialog (Modal)): past its last, its first;
// before its first, its last. The platform's `<dialog>` alone lets one Tab stop on the dialog itself (ines, after #1298).
function roundTheDialog(dialog) {
  dialog.addEventListener("keydown", (event) => {
    // WebKitGTK says Shift+Tab « Unidentified » (GTK's ISO_Left_Tab): its code is still « Tab ».
    if (event.key !== "Tab" && event.code !== "Tab") return;
    // A radio group is one stop, its checked one: the others are reached by the arrows, and Tab passes them by.
    const passed = (stop) => stop.type === "radio" && !stop.checked && dialog.querySelector(`input[type=radio][name="${CSS.escape(stop.name)}"]:checked`);
    const stops = [...dialog.querySelectorAll(FOCUSABLE)].filter((stop) => stop.getClientRects().length && !passed(stop));
    if (!stops.length) return;
    const [first, last] = [stops[0], stops[stops.length - 1]];
    const at = document.activeElement;
    if (event.shiftKey ? at === first || at === dialog : at === last || at === dialog) {
      event.preventDefault();
      (event.shiftKey ? last : first).focus();
    }
  });
}

