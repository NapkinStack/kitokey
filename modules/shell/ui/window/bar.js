"use strict";
// The recording bar (D90, replacing D35's small window; a pill since D230): one row of 48 px — the mark as its
// handle, « Enregistrer » at rest or, recording, the time and « Arrêter » —, its options under it once opened; the
// window as tall as it shows. The recording asked ten times a second.
function showSmall(words) {
  const page = document.getElementById("small");
  document.body.classList.add("small-window");
  // D218's pill (D230), a component; macOS clips the window to it and draws its shadow itself (`bar_rounded`), with no
  // room around it for the style's.
  page.classList.add("recording-bar");
  document.body.classList.toggle("system-shadow", /Mac/.test(navigator.platform));
  const invoke = (...asked) => window.__TAURI__.core.invoke(...asked);
  const full = (where) => invoke("full_window", { page: where ?? null });
  // As tall as it shows — « Vérifier le son »'s panel too, while it shows in place of the options.
  const fit = () => {
    const panel = document.getElementById("check-sound");
    const height = Math.max(page.getBoundingClientRect().height, panel?.open ? panel.getBoundingClientRect().height : 0);
    invoke("bar_fit", { height: Math.ceil(height) }).catch(() => {});
  };
  const fits = new ResizeObserver(fit);
  fits.observe(page);
  const toFull = iconButton("maximize-2", words.small_full, "small-full");
  toFull.addEventListener("click", () => full());
  const handle = element("span", "handle");
  handle.append(barMark());
  // « Enregistrer » and « Arrêter » (D90's second round): icons alone, their words the system's tooltip — with the
  // shortcut — and the name. The system's, not the page's (D230): the window is the pill, a tooltip under it would be cut.
  let keys = null;
  const named = (button, said) => {
    button.setAttribute("aria-label", said);
    button.title = keys ? `${said} (${keys})` : said;
  };
  // Its new state at once, disabled until the recording's own says otherwise (D68). Answered, a press
  // the shell took for the same one, or a start that failed, gives the button back.
  let unanswered = false;
  const asking = async (button, said, wanted, back) => {
    button.disabled = true;
    named(button, said);
    unanswered = true;
    await window.__TAURI__.core.invoke("record");
    unanswered = false;
    const header = await window.__TAURI__.core.invoke("header");
    if (header.recording !== wanted) {
      button.disabled = false;
      named(button, back);
    }
  };
  // Its one primary action, filled (D206, D230): « Enregistrer » at rest, « Arrêter » while it records.
  const start = element("button", "button primary icon record");
  start.type = "button";
  start.id = "small-record";
  start.append(icon("mic"));
  named(start, words.record_start);
  start.addEventListener("click", () => asking(start, words.record_starting, true, words.record_start));
  const stop = element("button", "button primary icon stop");
  stop.type = "button";
  stop.id = "small-stop";
  stop.append(element("span", "stop-square"));
  named(stop, words.record_stop);
  stop.addEventListener("click", () => asking(stop, words.record_stopping, false, words.record_stop));
  const time = element("span", "time", "00:00:00");
  // The context typed before the start (D91, board 5): in the row at rest, the shell keeps it for the
  // next recording until it is cleared — its ✕, or emptied —, said under the row while one is kept.
  // Enter in it starts the recording. Recording, the options' field is the meeting's own (D59).
  const nextField = element("span", "next-context");
  const nextText = element("input", "next-context-text");
  nextText.type = "text";
  nextText.id = "small-next-context";
  nextText.autocomplete = "off";
  nextText.placeholder = words.bar_context;
  // Named by what it shows (D168, WCAG 2.2 SC 2.5.3): the placeholder is its label on screen, its name says it too.
  nextText.setAttribute("aria-label", words.bar_context);
  nextText.setAttribute("aria-describedby", "small-context-kept");
  const clear = iconButton("x", words.bar_context_clear, "small-context-clear");
  nextField.append(nextText, clear);
  const keptNext = element("p", "says", words.bar_context_kept);
  keptNext.id = "small-context-kept";
  const paintNext = () => {
    clear.hidden = nextText.value === "";
    keptNext.hidden = recording !== false || nextText.value === "";
  };
  // Each change kept in turn: Enter starts once the last one is.
  let keeping = Promise.resolve();
  const keepNext = () => {
    const text = nextText.value;
    paintNext();
    keeping = keeping
      .then(() => invoke("next_context_kept", { text }))
      // Refused once a recording runs, the field gone with the rest: nothing to say then.
      .then(() => smallSaid("context", null), () => recording === false && smallSaid("context", words.context_not_saved));
  };
  // Never more than the shell takes, counted as it counts: in characters (D59).
  nextText.addEventListener("input", () => {
    const typed = [...nextText.value];
    if (typed.length > CONTEXT_MOST) nextText.value = typed.slice(0, CONTEXT_MOST).join("");
    keepNext();
  });
  nextText.addEventListener("keydown", async (event) => {
    if (event.key !== "Enter" || event.isComposing || start.hidden || start.disabled) return;
    event.preventDefault();
    await keeping;
    start.click();
  });
  clear.addEventListener("click", () => {
    nextText.value = "";
    keepNext();
    nextText.focus();
  });
  // « Plus d’options » (D90): what is rarer, under the row; Escape closes it.
  const more = iconButton("chevron-down", words.bar_more, "small-more");
  more.setAttribute("aria-controls", "small-options");
  // « Masquer la barre » (D90): hidden, a recording goes on; the tray brings it back, nothing else.
  const hide = iconButton("minus", words.bar_hide, "small-hide");
  hide.addEventListener("click", () => invoke("bar_hide"));
  const row = element("div", "bar-row");
  const space = element("span", "bar-space");
  // A line before ■ while it records (Round 4): drawn, never read.
  const separator = element("span", "bar-separator");
  separator.setAttribute("aria-hidden", "true");
  row.append(handle, nextField, time, space, start, separator, stop, more, toFull, hide);
  // No title bar (D90, board 8): the bar is moved by its handle, or its row anywhere but a control.
  row.addEventListener("mousedown", (event) => {
    if (event.button === 0 && !event.target.closest("button, input, textarea, select")) invoke("bar_drag");
  });
  const rest = element("div", "small-rest");
  // The focus on something shown, or else the state's own gesture — « Arrêter » recording, « Enregistrer » at rest (#754): after
  // each change of state, and once « Vérifier le son »'s panel has closed, whichever ends first. The
  // options never fold under a focus of theirs but at a change of state: Escape and their chevron leave
  // it on « Plus d’options ».
  const refocus = () => {
    const at = document.activeElement;
    if (!at || at === document.body || at.getClientRects().length === 0) (recording ? stop : start).focus();
  };
  let open = false;
  const unfoldOptions = (now, back) => {
    open = now;
    options.hidden = !open;
    more.setAttribute("aria-expanded", String(open));
    more.title = open ? words.bar_less : words.bar_more;
    more.setAttribute("aria-label", more.title);
    more.firstChild.replaceWith(icon(open ? "chevron-up" : "chevron-down"));
    if (back) more.focus();
  };
  more.addEventListener("click", () => unfoldOptions(!open, false));
  // Which microphone the next recording takes (D74): the name, opened on Auto and what capture lists,
  // over what is under it, as a menu is. Nothing is offered where capture lists none. Read when it
  // opens, never watched: a device arriving opens nothing.
  const microphone = element("div", "small-microphone");
  microphone.hidden = true;
  const pick = element("button", "button secondary disclose");
  pick.type = "button";
  pick.id = "small-microphone";
  pick.setAttribute("aria-expanded", "false");
  pick.setAttribute("aria-controls", "small-microphones");
  const pickName = element("span", "named");
  pick.append(pickName, element("span", "chevron", "▾"));
  const picks = element("div", "small-microphones");
  picks.id = "small-microphones";
  picks.setAttribute("role", "radiogroup");
  picks.setAttribute("aria-label", words.small_microphones);
  picks.hidden = true;
  microphone.append(pick, picks);
  let known = { chosen: null, list: [], unread: false };
  const paintPick = () => {
    const name = fill(words.small_microphone, known.chosen?.description ?? words.microphone_auto);
    pickName.textContent = name;
    pick.title = name;
  };
  const focusPick = () => picks.querySelector("input:checked")?.focus();
  const drawPicks = () => {
    const absent = known.chosen !== null && !known.list.some((one) => one.name === known.chosen.name);
    const each = [
      [null, words.microphone_auto, words.microphone_auto_says],
      ...known.list.map((one) => [one, one.description, ""]),
      ...(absent ? [[known.chosen, known.chosen.description, words.microphone_absent]] : []),
    ];
    picks.replaceChildren(...each.map(([one, label, says]) => {
      const option = choice("small-microphone-choice", one?.name ?? "", [label, says], (one?.name ?? null) === (known.chosen?.name ?? null), false);
      option.querySelector("input").addEventListener("change", () => choosePick(one));
      return option;
    }));
    if (known.unread) {
      const said = element("p", "says", words.microphones_unread);
      said.setAttribute("role", "status");
      picks.append(said);
    }
  };
  // Each choice made, and each the shell has answered: a list asked before a choice, or while one is
  // not yet kept, answers with the choice as it was then — never taken (#750).
  let choicesMade = 0;
  let choicesKept = 0;
  // The choice the shell last kept, as an optimistic update keeps it: a refusal goes back to it (#839).
  let confirmed = null;
  const choosePick = async (one) => {
    const mine = ++choicesMade;
    known = { ...known, chosen: one };
    paintPick();
    try {
      await invoke("microphone_chosen", { name: one?.name ?? null, description: one?.description ?? null });
      confirmed = one;
      smallSaid("microphone", null);
    } catch {
      // Put back only while it is the last choice made — a later one stands, refused or not yet —, and
      // to what the shell kept, never to a choice it was still to answer (#839).
      if (mine === choicesMade) {
        known = { ...known, chosen: confirmed };
        paintPick();
        drawPicks();
      }
      smallSaid("microphone", words.microphone_not_kept);
    } finally {
      choicesKept += 1;
    }
  };
  const closePicks = (back) => {
    if (picks.hidden) return;
    picks.hidden = true;
    pick.setAttribute("aria-expanded", "false");
    pick.lastChild.textContent = "▾";
    if (back) pick.focus();
  };
  const readPicks = async () => {
    const asked = choicesMade;
    const settled = choicesKept === choicesMade;
    const read = await invoke("microphones_listed").catch(() => null);
    if (read === null) return;
    const same = JSON.stringify(read.list) === JSON.stringify(known.list) && read.unread === known.unread;
    // The list and whether it read are taken; the choice, only if none was made since it was asked,
    // nor was waiting for the shell when it was.
    const taken = asked === choicesMade && settled;
    if (taken) confirmed = read.chosen;
    known = { ...read, chosen: taken ? read.chosen : known.chosen };
    microphone.hidden = known.list.length === 0 && !known.unread && known.chosen === null;
    paintPick();
    if (!picks.hidden && !same) {
      drawPicks();
      focusPick();
    }
  };
  pick.addEventListener("click", () => {
    if (!picks.hidden) return closePicks(true);
    picks.hidden = false;
    pick.setAttribute("aria-expanded", "true");
    pick.lastChild.textContent = "▴";
    drawPicks();
    focusPick();
    readPicks();
  });
  // As a menu button's list, or a select: the arrows, Home and End move the focus alone; Enter, Space or
  // a click chooses, and closes; Escape closes, the choice as it was.
  picks.addEventListener("keydown", (event) => {
    const inputs = [...picks.querySelectorAll("input")];
    const at = inputs.indexOf(document.activeElement);
    const to = { ArrowDown: at + 1, ArrowRight: at + 1, ArrowUp: at - 1, ArrowLeft: at - 1, Home: 0, End: inputs.length - 1 }[event.key];
    if (to !== undefined) {
      event.preventDefault();
      inputs[Math.max(0, Math.min(inputs.length - 1, to))]?.focus();
      return;
    }
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      if (at >= 0 && !inputs[at].checked) inputs[at].click();
      closePicks(true);
      return;
    }
    if (event.key === "Escape") {
      event.preventDefault();
      closePicks(true);
    }
  });
  // The row the focus is on, seen whole: the list scrolls to it.
  picks.addEventListener("focusin", (event) => event.target.closest(".choice")?.scrollIntoView({ block: "nearest" }));
  // A press keeps the focus here until its click has chosen; a click chooses and closes, as a menu does.
  picks.addEventListener("mousedown", (event) => event.preventDefault());
  picks.addEventListener("click", (event) => {
    if (event.detail > 0 && event.target.closest(".choice")) setTimeout(() => closePicks(true));
  });
  microphone.addEventListener("focusout", (event) => {
    if (!microphone.contains(event.relatedTarget)) closePicks(false);
  });
  document.addEventListener("click", (event) => {
    if (!microphone.contains(event.target)) closePicks(false);
  });
  // Recording, the microphone says the one recorded; a choice made then is for the next recording.
  const micNext = element("p", "says");
  micNext.id = "small-microphone-next";
  micNext.hidden = true;
  // « Vérifier le son » (D88), at rest alone: D88's panel in the bar, in place of the options. Never
  // while recording — capture does not listen then, and the row's meters say each side.
  const check = element("div", "small-check");
  const checkButton = element("button", "button secondary with-icon");
  checkButton.type = "button";
  checkButton.id = "small-check";
  checkButton.append(icon("audio-lines"), element("span", "", words.check_sound));
  checkButton.addEventListener("click", () => {
    checkSound(words, checkButton, refocus);
    const panel = document.getElementById("check-sound");
    if (!panel) return;
    fits.observe(panel);
    panel.addEventListener("close", fit);
  });
  check.append(checkButton, element("span", "says", words.check_sound_says));
  rest.append(microphone, check);
  const live = element("div", "small-live");
  // A thin meter for each side in the row (D90, board 5), named by its side and, in its tooltip, by
  // what it is recorded from (D33). Its health in a grey line under the row: a side silent for two
  // minutes, a microphone that sends nothing, a side with no device — never as an error (D49).
  const checks = [];
  const meter = (label, id, device, glyphs, says) => {
    const row = element("span", "meter");
    row.append(icon(glyphs[0]));
    const bar = levelTrack("track", label);
    bar.id = id;
    const named = element("span", "device unseen");
    named.id = device;
    row.append(bar, named);
    const sentence = element("p", "says check-says");
    const said = element("span");
    sentence.append(icon(glyphs[1]), said);
    sentence.setAttribute("role", "status");
    sentence.hidden = true;
    checks.push({ row, sentence, said, says, glyphs, quiet: false });
    return row;
  };
  // The reminder where the user looks, the recording's first seconds, its announcement one click
  // away (D50). Gone, its room stays: Arrêter never moves.
  const announce = element("div", "small-announce");
  announce.id = "small-announce";
  // Not offered before the first reading gives its sentence: a click would copy nothing.
  announce.hidden = true;
  const announced = element("button", "button ghost", words.copy_announcement);
  announced.type = "button";
  announced.id = "small-announce-copy";
  const said_copied = element("span", "says copied");
  said_copied.id = "small-announce-copied";
  said_copied.setAttribute("role", "status");
  announce.append(element("span", "says", words.small_announce), announced, said_copied);
  let announcement = null;
  announced.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(announcement);
      said_copied.textContent = "";
      say(words.minutes_copied);
    } catch {
      said_copied.textContent = words.announcement_not_copied;
      setTimeout(() => (said_copied.textContent = ""), 2000);
    }
  });
  const meters = element("span", "meters");
  meters.append(
    meter(words.small_mic, "level-me", "device-me", ["mic", "mic-off"], { silent: words.bar_silent_me, nothing: words.small_nothing, waiting: words.small_waiting_me }),
    meter(words.small_meeting, "level-others", "device-others", ["volume-2", "volume-x"], { silent: words.bar_silent_others, waiting: words.small_waiting_others }),
  );
  meters.hidden = true;
  time.after(meters);
  // Said confidential (D60, #1204, D125): one lock in the row while it records, a toggle button — pressed, nothing
  // of the meeting leaves this computer. Its name stays the same; its state is aria-pressed's, and its drawn lock's.
  const locked = iconButton("lock-open", words.confidential_name, "small-lock");
  locked.classList.add("bar-lock");
  locked.hidden = true;
  const pressLock = (on) => {
    locked.setAttribute("aria-pressed", String(on));
    locked.firstChild.replaceWith(icon(on ? "lock" : "lock-open"));
  };
  pressLock(false);
  meters.after(locked);
  const note = element("p", "says", words.small_note);
  note.id = "small-note";
  note.hidden = true;
  // The meeting's context (D59), in the options while recording: kept as it is typed, once the
  // meeting's folder holds its session.
  const meeting = { name: null, saved: null, typed: null, refused: null };
  // What could not be kept: it outlasts the recording (D67).
  const unkept = new Map();
  const unkeptSaid = element("p", "note warn small-said");
  unkeptSaid.id = "small-said";
  unkeptSaid.setAttribute("role", "status");
  unkeptSaid.hidden = true;
  const smallSaid = (what, sentence) => {
    if (sentence === null) unkept.delete(what);
    else unkept.set(what, sentence);
    unkeptSaid.textContent = [...unkept.values()].join("\n");
    unkeptSaid.hidden = unkept.size === 0;
  };
  const keep = async (last = false) => {
    const { name, typed } = meeting;
    if (name === null || typed === null || typed === meeting.saved) return;
    // Refused: tried again when it changes, and when the recording stops; each try is a line in the log.
    if (typed === meeting.refused && !last) return;
    try {
      await invoke("context_saved", { name, text: typed });
      meeting.saved = typed;
      smallSaid("context", null);
    } catch {
      meeting.refused = typed;
      smallSaid("context", words.context_not_saved);
    }
  };
  const field = contextField(words, "", (text) => {
    meeting.typed = text;
    keep();
  }, "small-context");
  field.area.rows = 2;
  field.area.placeholder = words.context_label;
  field.area.setAttribute("aria-label", words.context_label);
  const opened = element("div", "small-context");
  opened.append(field.area, field.count);
  // Kept as the lock is pressed, once the meeting's folder holds its session.
  const mark = { on: false, wanted: null, refused: 0 };
  const marked = async () => {
    if (meeting.name === null || mark.wanted === null) return;
    const wanted = mark.wanted;
    try {
      await invoke("confidential_set", { name: meeting.name, on: wanted });
      if (mark.wanted === wanted) mark.wanted = null;
      smallSaid("mark", null);
      pressLock(mark.on);
    } catch {
      // Said, the lock not pressed: pressed with nothing kept would promise what is not so. Asked again every
      // five seconds, not every tick: each try is a line in the log.
      mark.refused = Date.now();
      pressLock(false);
      smallSaid("mark", words.confidential_not_saved);
    }
  };
  // Pressed, it turns from what it shows: a refused « on » shows off, and a press then asks for on again.
  locked.addEventListener("click", () => {
    mark.on = locked.getAttribute("aria-pressed") !== "true";
    mark.wanted = mark.on;
    mark.refused = 0;
    pressLock(mark.on);
    marked();
  });
  live.append(opened, micNext, note);
  live.hidden = true;
  // At rest, the meeting last stopped and its stage (D92): one line under the row, cut by an ellipsis
  // where it is longer than the bar, the whole of it its tooltip; « Ouvrir » beside it once it is made,
  // stopped or failed, never focused by itself. Between two steps, the stage said stays. Said by a
  // polite live region of its own, unseen and always in the page — a region there before its first
  // words says them —, whose text changes only with the stage: never said again as the makings are read.
  const lastLive = element("span", "unseen");
  lastLive.id = "small-last-live";
  lastLive.setAttribute("aria-live", "polite");
  const lastLine = element("p", "says small-last");
  lastLine.id = "small-last";
  lastLine.hidden = true;
  const lastSaid = element("span");
  lastSaid.id = "small-last-said";
  const lastOpen = element("button", "button ghost", words.bar_last_open);
  lastOpen.type = "button";
  lastOpen.id = "small-last-open";
  lastOpen.hidden = true;
  lastOpen.addEventListener("click", () => full(`#/meeting/${encodeURIComponent(lastOpen.dataset.name)}`));
  lastLine.append(lastSaid, " ", lastOpen);
  const lastStage = (last) => {
    const heard = transcriptState(last.name);
    const minutes = minutesState(last.name);
    if (!last.ended) {
      if (heard && heard.kind !== "failed" && heard.kind !== "stopped") return { said: words.bar_last_hearing };
      if (minutes && minutes.kind !== "failed" && minutes.kind !== "stopped") return { said: words.bar_last_summary };
      return null;
    }
    if (heard?.kind === "failed") return { said: words.bar_last_failed, why: words.transcript_not_made, open: true };
    if (minutes?.kind === "failed") {
      return { said: words.bar_last_failed, why: minutes.said ? `${words.minutes_not_made} ${minutes.said}` : words.minutes_not_made, open: true };
    }
    if (heard?.kind === "stopped" || minutes?.kind === "stopped") return { said: words.bar_last_stopped, open: true };
    if (minutes) return { said: words.bar_last_summary };
    // Written, but not to the export folder (D109): said as its page says it.
    if (makings?.not_exported.includes(last.name)) return { said: words.bar_last_failed, why: words.export_failed, open: true };
    return { said: words.bar_last_ready, open: true };
  };
  // Painted with each reading of the makings, and as a recording starts or ends (`recording`, below).
  let lastShown = null;
  paintLast = () => {
    const last = recording === false ? lastStopped : null;
    const stage = last && lastStage(last);
    if (stage) lastShown = { name: last.name, text: fill(stage.said, last.said, stage.why ?? ""), open: !!stage.open, failed: stage.why !== undefined };
    else if (!last || lastShown?.name !== last.name) lastShown = null;
    const text = lastShown?.text ?? "";
    if (lastLive.textContent !== text) lastLive.textContent = text;
    lastSaid.textContent = text;
    lastSaid.title = text;
    lastOpen.hidden = !lastShown?.open;
    // A failure in two lines (D125): the meeting and its cause read, never cut in their first words.
    lastLine.classList.toggle("failed", !!lastShown?.failed);
    lastOpen.dataset.name = lastShown?.name ?? "";
    lastLine.hidden = text === "";
  };
  const lines = element("div", "bar-lines");
  lines.append(lastLine, keptNext, announce, ...checks.map((check) => check.sentence), unkeptSaid, toast);
  const options = element("div", "bar-options");
  options.id = "small-options";
  options.append(rest, live);
  options.hidden = true;
  // Escape anywhere in the bar folds them (board 5): the focus back on « Plus d’options » from inside
  // them, where it is from the row — a field's text left as it is.
  page.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || event.defaultPrevented || !open) return;
    event.preventDefault();
    unfoldOptions(false, options.contains(event.target));
  });
  page.replaceChildren(row, lines, options, lastLive);

  // The shortcut, in ●'s and ■'s tooltips, as the desktop grants it.
  const paintKeys = async () => {
    const header = await invoke("header").catch(() => null);
    // Chosen in Settings meanwhile: the bar takes it too (D98).
    if (header !== null) takeAppearance(header.appearance);
    if (header === null || header.shortcut === keys) return;
    keys = header.shortcut;
    named(start, start.getAttribute("aria-label"));
    named(stop, stop.getAttribute("aria-label"));
  };

  let recording = null;
  // Each reading numbered, as « Avancé »'s asks are (#815): readings every 100 ms may overlap, and one
  // answered after a later one is older than what is drawn — never drawn over it (#1166).
  let tickAsked = 0;
  let tickDrawn = 0;
  const tick = async () => {
    const asked = ++tickAsked;
    const now = await invoke("recording_now").catch(() => null);
    if (now === null || asked < tickDrawn) return;
    tickDrawn = asked;
    if (now.recording !== recording) {
      const first = recording === null;
      // What was typed last, kept before the field is emptied for the next recording.
      if (recording) {
        await keep(true);
        await marked();
        // Refused to the end: at rest no switch is left, and what remains is said as it is.
        smallSaid("mark", mark.wanted === true ? words.small_not_confidential : null);
      }
      // A new recording starts clean; one that ended keeps saying what it could not keep.
      if (now.recording) {
        smallSaid("context", null);
        smallSaid("mark", null);
      }
      closePicks(false);
      // Back at rest, and the first time: what capture lists now.
      if (!now.recording) readPicks();
      recording = now.recording;
      paintLast();
      start.disabled = false;
      named(start, words.record_start);
      stop.disabled = false;
      named(stop, words.record_stop);
      start.hidden = nextField.hidden = recording;
      // At rest, no lock: the next recording says its own — hidden with ■, in the same paint.
      stop.hidden = time.hidden = meters.hidden = space.hidden = locked.hidden = separator.hidden = !recording;
      // At rest, what the shell keeps for the next recording; taken by this one, recording (D91).
      if (!recording) nextText.value = (await invoke("next_context").catch(() => ({ text: "" }))).text;
      paintNext();
      // At rest, the bar is its row: the recording's lines go with it (the ticks stop at the stop).
      if (!recording) {
        for (const check of checks) check.sentence.hidden = true;
        announce.hidden = true;
      }
      handle.classList.toggle("live", recording);
      const dot = handle.querySelector(".dot");
      dot.setAttribute("r", recording ? "2.2" : "1.6");
      dot.setAttribute("cy", recording ? "6.2" : "5.6");
      // Each recording its own context: nothing of the one before.
      Object.assign(meeting, { name: null, saved: null, typed: null, refused: null });
      mark.wanted = null;
      mark.on = false;
      pressLock(false);
      field.area.value = "";
      field.painted();
      rest.hidden = recording;
      live.hidden = !recording;
      // A recording starts its traces from empty, never from the last one's last two seconds.
      if (recording) for (const id of ["level-me", "level-others"]) drawLevel(document.getElementById(id), levelShown(undefined, 0, 0, false, TRACE), 0);
      // The microphone in each state's options: recording, after the context, as board 6 has it.
      if (recording) opened.after(microphone);
      else rest.prepend(microphone);
      // No list where capture lists none: nothing to change, nothing said of it.
      micNext.hidden = !recording || microphone.hidden;
      // Each state opens closed: the row alone.
      unfoldOptions(false, false);
      if (!recording) paintKeys();
      // Opened at rest, the recording's gesture has the focus; after, a focus left on nothing — ● or ■
      // gone with its state, a control of the options hidden with them — follows to the state's own
      // gesture, as the full window's button gives it back (`paintRecord`).
      if (first && !recording) start.focus();
      else if (!first) refocus();
    }
    if (!recording) {
      // A start that failed late: the shell has let it go, and no recording will come to give it back.
      if (start.disabled && !unanswered && !(await window.__TAURI__.core.invoke("header")).recording) {
        start.disabled = false;
        named(start, words.record_start);
      }
      return;
    }
    // The microphone by the name the list gives it, never the system's id; none chosen, the default (D151).
    const device = now.devices[0], listed = known.list.find((one) => one.name === device) ?? (known.chosen?.name === device ? known.chosen : null);
    const recorded = device ? fill(words.bar_microphone_recorded, listed?.description ?? words.microphone_default) : words.bar_microphone_next;
    if (micNext.textContent !== recorded) micNext.textContent = recorded;
    const whole = Math.floor(now.seconds);
    time.textContent = [Math.floor(whole / 3600), Math.floor((whole % 3600) / 60), whole % 60].map((n) => String(n).padStart(2, "0")).join(":");
    for (const [index, id] of ["level-me", "level-others"].entries()) paintLevel(document.getElementById(id), now.levels[index]);
    // Written when it changes alone: a tick that rewrites text under a click loses it in WebKitGTK.
    for (const [index, check] of checks.entries()) {
      const device = now.devices[index] ?? "";
      const named = check.row.querySelector(".device");
      if (named.textContent !== device) named.textContent = device;
      if (check.row.title !== device) check.row.title = device;
      // Silent two minutes, said; a device's state at once; the microphone chosen gone says more (D74).
      const state = now.checks[index];
      const silent = state === "silent" && (now.silent_for[index] ?? 0) >= SILENT_SAID;
      const says = index === 0 && now.microphone_gone ? words.small_microphone_gone : state === "silent" && !silent ? "" : check.says[state] ?? "";
      if (check.said.textContent !== says) check.said.textContent = says;
      check.sentence.hidden = says === "" || !recording;
      const quiet = silent || state === "nothing" || state === "waiting";
      if (check.quiet !== quiet) {
        check.quiet = quiet;
        check.row.classList.toggle("quiet", quiet);
        check.row.firstChild.replaceWith(icon(check.glyphs[Number(quiet)]));
      }
    }
    announcement = now.announcement;
    announce.hidden = announcement === null || !recording;
    announce.classList.toggle("gone", now.seconds >= ANNOUNCED_FOR);
    stop.disabled ||= !now.recording;
    note.hidden = !now.transcript_follows;
    // The meeting's folder there: what it holds already is shown, what was typed before is kept.
    if (now.meeting !== meeting.name) {
      const another = meeting.name !== null;
      meeting.name = now.meeting;
      if (another) meeting.typed = null;
      if (now.meeting !== null) {
        const there = await invoke("context_shown", { name: now.meeting }).catch((why) => {
          smallSaid("context-read", fill(words.context_not_read, why));
          return null;
        });
        if (there !== null) smallSaid("context-read", null);
        meeting.saved = there?.text ?? "";
        if (meeting.typed === null && meeting.name === now.meeting) {
          field.area.value = meeting.saved;
          field.painted();
        }
      }
    }
    keep();
    // What the folder says, unless a press of the lock is still to be kept.
    if (mark.wanted === null && now.meeting !== null && mark.on !== now.confidential) {
      mark.on = now.confidential;
      pressLock(mark.on);
    }
    if (Date.now() - mark.refused >= 5000) marked();
  };
  setInterval(tick, 100);
  setInterval(() => recording === false && paintKeys(), 1500);
  tick();
}

