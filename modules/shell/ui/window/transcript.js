"use strict";
// A line's time (D75), the shell's own mark: a small link that opens its passage and plays from that
// second. Nothing to play, it opens the passage and says that alone; nothing to open either, it
// stays quiet text: the time as said, no link that leads nowhere. Once, on the gesture: the page
// does not follow what plays (D26).
function lineTimes(body, session, transcript, words) {
  const plays = player?.name === nameOf(session);
  const passages = transcript.state === "present" && transcript.segments.length > 0;
  for (const time of body.querySelectorAll("time")) {
    const second = Number(time.dataset.second);
    // As the transcript and the player write it, past the hour too.
    time.textContent = clock(second);
    if (!plays && !passages) continue;
    const link = element("button", "line-time", clock(second));
    link.type = "button";
    link.setAttribute("aria-label", fill(plays ? words.time_listen : words.time_passage, clock(second)));
    link.title = link.getAttribute("aria-label");
    link.addEventListener("click", () => {
      const lines = document.querySelector("#meeting .lines");
      // A segment holds its second from its start cut to whole, as the contract counts it.
      const all = lines ? [...lines.children] : [];
      const line = all.findLast((one) => Math.floor(Number(one.dataset.start)) <= second) ?? all[0];
      // Under 1400 px the transcript is a tab (D121 4b): chosen, as an in-page link to content in another tab opens it, and the
      // focus taken to the line, the link it left now hidden (WAI-ARIA APG: focus follows an in-page link).
      const tabbed = Boolean(lines?.closest("[role=tabpanel]")?.hidden);
      if (tabbed) document.getElementById("meeting-tabs-tab-transcript")?.click();
      if (line?.hidden) {
        const search = document.getElementById("search");
        search.value = "";
        search.dispatchEvent(new Event("input"));
      }
      roam(lines, line);
      // The line's time when it takes the focus (a player there), else the transcript's panel.
      if (tabbed) (line?.querySelector("button.at") ?? lines.closest("[role=tabpanel]"))?.focus({ preventScroll: true });
      // In view already, the page stays as it is; else its passage comes with what is around it.
      const box = line?.getBoundingClientRect();
      if (box && (box.top < 0 || box.bottom > innerHeight)) line.scrollIntoView({ block: "center" });
      if (player?.name === nameOf(session)) {
        document.getElementById("not-played").textContent = "";
        player.seek(second);
        player.play();
      } else {
        // No playback to mark it: marked here, the line asked for alone.
        for (const one of all) one.classList.toggle("now", one === line);
      }
    });
    time.replaceWith(link);
  }
}

// The minutes' actions as rows (D46): « what — who — by when », as `minutes/v1` writes them, shown
// Qui · Quoi · Pour quand, who in its voice's colour — the user's, « You » or the name `me` they gave themself,
// apart from everyone else's (D289) —, by when in monospace, the cells named for assistive
// technology alone; an item that does not split in three is shown as written, in its place. A
// line's time is none of the three (`minutes/v3`). `at` is the actions' section, counted from one, as
// the shell read it: v1 to v4's second, v5's named by its id (D111); none, no rows.
function actionRows(body, words, at, me) {
  // Every second-level title, as the shell's reader counts them.
  const titles = body.querySelectorAll("h2");
  // Each row split in three whose by when is said, for « Dates mentionnées » (D115).
  const mentioned = [];
  if (!at || titles.length < at) return mentioned;
  const next = titles[at] ?? null;
  let list = titles[at - 1].nextElementSibling;
  while (list && list !== next && !["UL", "OL"].includes(list.tagName)) list = list.nextElementSibling;
  if (!list || list === next) return mentioned;
  const table = element("table", "actions");
  const head = element("thead");
  const named = element("tr");
  for (const cell of words.actions_cells) named.append(element("th", "", cell));
  head.append(named);
  const rows = element("tbody");
  const unsettled = (text) => [words.unsettled, "non précisé", "not specified"].includes(text.toLowerCase());
  // The user, whichever of the two languages the minutes were written in.
  const own = (text) => [words.here, "Vous", "You", me].includes(text);
  for (const item of list.children) {
    const time = item.querySelector("time");
    const held = time?.parentElement;
    time?.remove();
    const parts = item.querySelector("ul, ol") ? [] : item.textContent.trim().split(" — ").map((part) => part.trim());
    const row = element("tr");
    if (parts.length === 3 && parts.every((part) => part !== "")) {
      const [what, who, when] = parts;
      // `place`, the action's row in the minutes from one: part of its event's identity in an `.ics` (D115, #1860).
      if (!unsettled(when)) mentioned.push({ what, who: unsettled(who) ? null : who, when, second: time ? Number(time.dataset.second) : null, place: rows.children.length + 1, action: true });
      for (const [text, kind] of [[who, "who"], [what, "what"], [when, "when"]]) {
        // Short, on one line; long, back to the line between words, never pushing the card wider.
        const long = kind !== "what" && text.length > 18 ? " long" : "";
        const side = kind === "who" && own(text) ? " local" : "";
        const cell = element("td", (unsettled(text) ? `${kind} unsettled` : kind) + side + long, text);
        if (kind === "what" && time) cell.append(" ", time);
        row.append(cell);
      }
    } else {
      const cell = element("td", "written");
      cell.colSpan = 3;
      if (time) held.append(time);
      cell.append(...item.childNodes);
      row.append(cell);
    }
    rows.append(row);
  }
  table.append(head, rows);
  list.replaceWith(table);
  return mentioned;
}

// The lines of every other section, for the dates they name (D260): each paragraph and each item, on one line, without
// the items under it nor its times. `at` as in `actionRows`; the shell reads which offer a date.
function otherLines(body, at) {
  const titles = body.querySelectorAll("h2");
  const from = at ? titles[at - 1] : null, to = at ? titles[at] : null;
  const after = (one, title) => Boolean(title && title.compareDocumentPosition(one) & Node.DOCUMENT_POSITION_FOLLOWING);
  return [...body.querySelectorAll("p, li")]
    .filter((one) => !(after(one, from) && !after(one, to)))
    .map((one) => {
      const own = one.cloneNode(true);
      const time = one.querySelector("time");
      for (const under of own.querySelectorAll("p, ul, ol, time")) under.remove();
      const said = own.textContent.replace(/\s+/g, " ").trim();
      return { what: said, who: null, when: said, second: time?.closest("p, li") === one ? Number(time.dataset.second) : null, action: false };
    })
    .filter((line) => line.what)
    .map((line, index) => ({ ...line, place: index + 1 }));
}

const folded = (text) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

// The word sought marked where it is found, accents and case aside as the search reads (#1078): `<mark>`, the
// HTML element for a run of text highlighted for its relevance to what the user is doing. Marks before are
// taken away first; nothing sought, none. Several words sought apart (D127a's results), each is marked where it is.
function marking(root, wanted) {
  for (const old of root.querySelectorAll("mark")) old.replaceWith(old.textContent);
  root.normalize();
  const words = [wanted].flat().filter(Boolean);
  if (words.length === 0) return;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, {
    acceptNode: (node) => (node.parentElement.closest("svg, select, button") ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT),
  });
  const texts = [];
  while (walker.nextNode()) texts.push(walker.currentNode);
  for (const node of texts) {
    // Each folded character points back to where its own character starts in the text.
    let flat = "";
    const at = [];
    for (let i = 0; i < node.data.length; ) {
      const char = String.fromCodePoint(node.data.codePointAt(i));
      for (const one of folded(char)) {
        flat += one;
        at.push(i);
      }
      i += char.length;
    }
    at.push(node.data.length);
    const found = [];
    for (const word of words)
      for (let from = flat.indexOf(word); from !== -1; from = flat.indexOf(word, from + word.length)) found.push([at[from], at[from + word.length]]);
    // In the text's order, a word inside another's mark left to it.
    let reached = -1;
    const apart = found.sort((a, b) => a[0] - b[0]).filter(([start, end]) => start >= reached && (reached = end, true));
    let rest = node;
    for (const [start, end] of apart.reverse()) {
      const tail = rest.splitText(start);
      tail.splitText(end - start);
      const mark = document.createElement("mark");
      tail.replaceWith(mark);
      mark.append(tail);
    }
  }
}

// The one line of a transcript in the order of Tab: this one, the others reached by the arrows.
function roam(lines, line) {
  if (!line?.querySelector("button.at")) return;
  for (const other of lines.children) {
    const time = other.querySelector("button.at");
    if (!time) continue;
    time.tabIndex = other === line ? 0 : -1;
    // Its pencil follows it in the order of Tab: one line, one pencil reached by Tab (D62).
    const pencil = other.querySelector(".edit");
    if (pencil) pencil.tabIndex = time.tabIndex;
    // And its speaker's button (D131).
    const who = other.querySelector("button.who");
    if (who) who.tabIndex = time.tabIndex;
  }
}

// When a version was made, in the system's language and local time: the day without its year, then
// the hour — "13 nov. à 09:42", "Nov 13 at 9:42 AM" (D93, #1075). An instant not read, nothing.
function madeOn(words, made) {
  const at = made && dayOf({ instant: Date.parse(made) / 1000 || null });
  if (!at) return "";
  const day = new Intl.DateTimeFormat(words.locale, { day: "numeric", month: "short" }).format(at);
  return `${day} ${words.at} ${new Intl.DateTimeFormat(words.locale, hours(words)).format(at)}`;
}

// What a version's making took, after its model (D97): how long, then what the service said it cost
// (D51) — each only when its file says it; the shell gives a cost and its currency both or neither.
// A time in whole seconds, at least one, then minutes and seconds, then hours and minutes:
// "en 3 s", "en 2 min 05 s", "en 1 h 02 min".
function tookAndCost(read, words) {
  let said = "";
  if (read.made_in !== null && read.made_in !== undefined) {
    const s = Math.max(1, Math.round(read.made_in));
    const two = (n) => String(n).padStart(2, "0");
    const took = s < 60 ? `${s} s` : s < 3600 ? `${Math.floor(s / 60)} min ${two(s % 60)} s` : `${Math.floor(s / 3600)} h ${two(Math.floor(s / 60) % 60)} min`;
    said += ` · ${fill(words.made_in, took)}`;
  }
  if (read.cost !== null && read.cost !== undefined) said += ` · ${new Intl.NumberFormat(words.locale, { style: "currency", currency: read.currency, maximumSignificantDigits: 2 }).format(read.cost)}`;
  return said;
}

// Who said a line, as the page names them: the track — by the name the user gave its side (#1205), else the
// page's word —, and the voice within it when one was told.
function whoSaid(segment, words, names) {
  // A voice a person gave the line, by its name (D131).
  const given = names?.voices?.[`${segment.track}/${segment.voice}`];
  if (given) return given;
  // A voice the voices step told on the call's track, « Voix 1 », « Voix 2 »… (PDR-0011 3, D202).
  if (voiceTold(segment)) return fill(words.voice_told, segment.voice);
  const side = segment.track === "local" ? names?.me ?? words.here : names?.others ?? words.remote;
  return segment.voice === null ? side : `${side} · ${fill(words.voice, segment.voice)}`;
}

// A voice of the call's track that the voices step told, not one a person gave (`#…`).
const voiceTold = (segment) => segment.track === "remote" && segment.voice !== null && !segment.voice.startsWith("#");

// A line's speaker said: its words, and on its button (D131) the name that says what pressing it does.
function sayWho(who, segment, words, names) {
  // Each told voice also marked by a shape, never by its colour alone (D201's drawing, WCAG 1.4.1): a dot, a ring, a square.
  const mark = voiceTold(segment) ? element("i", "voice-mark") : null;
  mark?.setAttribute("aria-hidden", "true");
  if (mark) mark.dataset.shape = String((Math.max(1, parseInt(segment.voice, 10) || 1) - 1) % 3);
  who.replaceChildren(...(mark ? [mark] : []), whoSaid(segment, words, names), ...(who.tagName === "BUTTON" ? [icon("chevron-down")] : []));
  if (who.tagName !== "BUTTON") return;
  who.setAttribute("aria-label", fill(words.who_change, who.textContent, clock(segment.start)));
  who.title = who.getAttribute("aria-label");
}

// Who speaks on one line, named by the user (D131), in a field under it: that line alone, or every line of its voice
// (Fireflies', Otter's two scopes). Enter saves, Escape or « Annuler » closes it as it was, the focus back on the
// line's speaker; a name not kept is said under the field, what was typed kept. The names offered are the meeting's.
function whoPanel(card, read, segment, who, words, session, names) {
  // One at a time: another line's closes.
  document.getElementById("voice-panel")?.remove();
  for (const open of card.querySelectorAll("button.who[aria-expanded=true]")) open.setAttribute("aria-expanded", "false");
  const panel = element("form", "fields speakers-panel voice-panel");
  panel.id = "voice-panel";
  panel.setAttribute("aria-label", words.who_field);
  const close = () => {
    panel.remove();
    who.setAttribute("aria-expanded", "false");
    who.focus();
  };
  const [row, input] = guidedField("voice-name", words.who_field, "text", "", false);
  input.maxLength = 60;
  input.autocomplete = "off";
  input.placeholder = who.textContent;
  const known = element("datalist");
  known.id = "voice-names";
  for (const name of new Set([names.me, names.others, ...Object.values(names.voices ?? {})].filter(Boolean))) {
    const option = element("option");
    option.value = name;
    known.append(option);
  }
  input.setAttribute("list", "voice-names");
  const scope = element("div", "voice-scope");
  const choice = (id, text, checked) => {
    const label = element("label", "choice");
    const radio = element("input");
    radio.type = "radio";
    radio.name = "voice-scope";
    radio.id = id;
    radio.checked = checked;
    label.append(radio, element("span", "", text));
    scope.append(label);
    return radio;
  };
  // A line with a voice names every line of it by default, their number said (D201's drawing, 4; Otter's, Fireflies' default).
  const voiced = segment.voice !== null;
  const many = read.segments.filter((one) => one.track === segment.track && one.voice === segment.voice).length;
  choice("voice-line", words.who_line_only, !voiced);
  const everywhere = choice("voice-all", fill(words.who_everywhere, many), voiced);
  const said = element("p", "note warn", "");
  said.id = "voice-said";
  said.setAttribute("role", "alert");
  said.hidden = true;
  const save = element("button", "button primary", words.speakers_save);
  save.type = "submit";
  save.id = "voice-save";
  const cancel = element("button", "", words.speakers_cancel);
  cancel.type = "button";
  cancel.id = "voice-cancel";
  cancel.addEventListener("click", close);
  const choices = element("div", "speakers-choices");
  choices.append(save, cancel);
  panel.append(row, known, scope, said, choices);
  // Its own keys and clicks: never the line's, which plays the meeting from it.
  for (const kind of ["click", "keydown"]) panel.addEventListener(kind, (event) => event.stopPropagation());
  panel.addEventListener("keydown", (event) => {
    if (event.key !== "Escape") return;
    event.preventDefault();
    close();
  });
  // Enter saves what is typed, the names offered shown or not: WebKit gives Enter to its list while it holds one, even
  // with none of them chosen, and the form is not submitted (#1779). One chosen by the arrows is taken first (APG).
  let chosen = false;
  input.addEventListener("input", () => { chosen = false; });
  input.addEventListener("keydown", (event) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") chosen = true;
    // 229: the Enter that ends a composition, which WebKit says once it is over (Japanese, Chinese).
    if (event.key !== "Enter" || event.isComposing || event.keyCode === 229) return;
    if (!chosen) {
      event.preventDefault();
      if (!save.disabled) panel.requestSubmit();
    }
    chosen = false;
  });
  panel.addEventListener("submit", async (event) => {
    event.preventDefault();
    // Nothing but spaces: said under the field, what was typed kept, nothing asked of the shell.
    if (input.value.trim() === "") {
      said.textContent = words.who_empty;
      said.hidden = false;
      return input.focus();
    }
    save.disabled = true;
    try {
      const asked = { name: nameOf(session), track: segment.track, start: segment.start, who: input.value };
      await window.__TAURI__.core.invoke(everywhere.checked ? "voice_named" : "line_named", asked);
      // The names and voices as the meeting now holds them: every line, and what a copy takes, says them.
      const now = await window.__TAURI__.core.invoke("opened", { name: nameOf(session) });
      Object.assign(names, now.speakers ?? {}, { voices: now.voices ?? {} });
      const fresh = now.transcript.state === "present" ? now.transcript.segments : [];
      const lines = card.querySelectorAll(".lines li");
      read.segments.forEach((one, index) => {
        const same = fresh[index];
        if (same && same.track === one.track && same.start === one.start) one.voice = same.voice;
        const shown = lines[index]?.querySelector(".who");
        if (shown) sayWho(shown, one, words, names);
      });
      peoplePainted(read, words, names);
      voicesServed?.(nameOf(session), { other: now.voices_told_other });
      close();
    } catch (why) {
      said.textContent = fill(words.who_failed, why);
      said.hidden = false;
    } finally {
      save.disabled = false;
    }
  });
  who.closest(".said").append(panel);
  who.setAttribute("aria-expanded", "true");
  input.focus();
}

// The button that opens the speakers' names, and its panel under the card's top (#1205): Enter saves, Escape or
// « Annuler » closes it as it was; a name refused or not kept is said under the fields, what was typed kept.
function speakersButton(card, names, read, words, session) {
  const open = iconButton("user-pen", words.speakers_open, "speakers-open");
  open.setAttribute("aria-expanded", "false");
  open.setAttribute("aria-controls", "speakers-panel");
  const close = () => {
    document.getElementById("speakers-panel")?.remove();
    open.setAttribute("aria-expanded", "false");
    open.focus();
  };
  open.addEventListener("click", () => {
    if (document.getElementById("speakers-panel")) return close();
    const panel = element("form", "fields speakers-panel");
    panel.id = "speakers-panel";
    panel.setAttribute("aria-label", words.speakers_open);
    // Settings' own fields (guidedField): labelled by their side, the page's word as the placeholder.
    const field = (id, label, value, placeholder) => {
      const [row, input] = guidedField(id, label, "text", value, false);
      input.maxLength = 60;
      input.placeholder = placeholder;
      input.autocomplete = "off";
      return [row, input];
    };
    const [meRow, me] = field("speaker-me", words.here_described, names.me, words.here);
    const [othersRow, others] = field("speaker-others", words.remote_described, names.others, words.remote);
    const hint = element("p", "note", words.speakers_hint);
    hint.id = "speakers-hint";
    me.setAttribute("aria-describedby", "speakers-hint");
    others.setAttribute("aria-describedby", "speakers-hint");
    const said = element("p", "note warn", "");
    said.id = "speakers-said";
    said.setAttribute("role", "alert");
    said.hidden = true;
    const save = element("button", "button primary", words.speakers_save);
    save.type = "submit";
    save.id = "speakers-save";
    const cancel = element("button", "", words.speakers_cancel);
    cancel.type = "button";
    cancel.id = "speakers-cancel";
    cancel.addEventListener("click", close);
    const choices = element("div", "speakers-choices");
    choices.append(save, cancel);
    panel.append(meRow, othersRow, hint, said, choices);
    panel.addEventListener("keydown", (event) => {
      if (event.key !== "Escape") return;
      event.stopPropagation();
      close();
    });
    panel.addEventListener("submit", async (event) => {
      event.preventDefault();
      save.disabled = true;
      try {
        const kept = await window.__TAURI__.core.invoke("speakers_named", { name: nameOf(session), me: me.value, others: others.value });
        names.me = kept.me;
        names.others = kept.others;
        // Every line, and what a copy takes, names them now.
        const lines = card.querySelectorAll(".lines li");
        read.segments.forEach((segment, index) => {
          const who = lines[index]?.querySelector(".who");
          if (who) sayWho(who, segment, words, names);
        });
        peoplePainted(read, words, names);
        close();
      } catch {
        said.textContent = words.speakers_not_saved;
        said.hidden = false;
      } finally {
        save.disabled = false;
      }
    });
    card.querySelector(".top").after(panel);
    open.setAttribute("aria-expanded", "true");
    me.focus();
  });
  return tipped(open, words.speakers_open);
}

const namesHeld = (speakers, voices) => (speakers ? { ...speakers, voices: { ...(voices ?? {}) } } : null);

function transcriptCard(read, words, session, previous, speakers, voices, voicesLost) {
  // The sides' names as kept (#1205), and the voices' a person gave lines (D131): none where the meeting cannot
  // hold them; renamed in place below.
  const names = namesHeld(speakers, voices);
  const card = element("aside", "card transcript");
  card.setAttribute("aria-label", words.transcript_title);
  const top = element("div", "top");
  top.append(element("h2", "label", words.transcript_title));
  card.append(top);
  // What is being made for it, or why it was not (D25).
  const state = element("p", "making-state");
  state.id = "transcript-state";
  state.dataset.name = nameOf(session);
  state.dataset.made = String(makings?.transcripts_made[nameOf(session)] ?? 0);
  state.setAttribute("role", "status");
  state.hidden = true;
  card.append(state);
  if (read.state !== "present") {
    const none = session.state === "recording" ? words.transcript_at_stop : words.no_transcript;
    card.append(element("p", "none", read.state === "absent" ? none : words.unreadable));
    if (read.state === "absent" && session.audio > 0 && session.state !== "recording") {
      offer(card, words.make_transcript, "make-transcript", "transcript_asked", session, words);
    }
    return card;
  }
  const search = element("input", "search");
  search.type = "search";
  search.id = "search";
  search.placeholder = words.search;
  search.setAttribute("aria-label", words.search);
  // Its icon in the field, as the sidebar's search (D89).
  const finding = element("div", "finding");
  finding.append(icon("search"), search);
  // Copied in one click, each line with when and who said it, as the page names them (D109); said by the
  // toast, a failure in place, as the minutes' copy is.
  const copy = iconButton("copy", words.copy_transcript, "copy-transcript");
  const copied = element("span", "says copied");
  copied.id = "transcript-copied";
  copied.setAttribute("role", "status");
  let said = 0;
  copy.addEventListener("click", async () => {
    const mine = ++said;
    const lines = read.segments.map((segment) => fill(words.transcript_copied_line, clock(segment.start), whoSaid(segment, words, names), segment.text));
    try {
      await navigator.clipboard.writeText(`${lines.join("\n")}\n`);
      if (mine === said) copied.textContent = "";
      say(words.minutes_copied);
    } catch {
      copied.textContent = words.transcript_not_copied;
    }
  });
  top.append(finding, copied, tipped(copy, words.copy_transcript));
  // Nommer les intervenants… (#1205), once complete: the two sides' names in two labelled fields, as Otter and
  // Zoom rename a speaker from the transcript; kept with the meeting, every line following at once.
  if (names && read.complete) top.append(speakersButton(card, names, read, words, session));
  const heard = element("div", "made");
  // A service names its host as who heard (D43): said as the minutes' maker is, never « on this
  // computer » — a host of one word (`http://transcriber/v1`) is a service too. This computer's
  // engines name themselves: whisper.cpp, SpeechAnalyzer; none named, nothing is claimed.
  const service = read.engine && !["whisper.cpp", "SpeechAnalyzer"].includes(read.engine);
  // Made whole at a time it says (D93): that time first, then its model, as the minutes say theirs;
  // a transcript that does not say it, its model alone, as before.
  const when = madeOn(words, read.made);
  const by = service ? (read.model || "—") + fill(words.written_via, read.engine) : read.model ? spoken(read.model) : read.engine || "";
  // A chip once its model is named (D160); none named, the line alone.
  const heardSaid = (when ? fill(words.transcribed_on, when) + (by ? ` · ${by}` : "") : fill(service ? words.written_by : words.heard_by, by || "—"))
    + tookAndCost(read, words) + (ranOn(words, read.ran_on) ? ` · ${ranOn(words, read.ran_on)}` : "");
  const model = service ? read.model || "—" : read.model ? spoken(read.model) : read.engine;
  heard.append(by ? metaLine(heardSaid, model, service ? "service" : "here", service ? read.engine : "", when, ranOn(words, read.ran_on)) : element("p", "maker", heardSaid));
  card.append(heard);
  if (!read.complete) card.append(element("p", "note", words.being_made));
  if (read.unread > 0) card.append(element("p", "note", fill(words.unread, read.unread)));
  const lines = element("ol", "lines");
  // What a correction met, said where a screen reader hears it.
  const said_ = element("p", "says");
  said_.id = "correction-said";
  said_.setAttribute("role", "status");
  card.append(said_);
  // Lines a person named that a redo found no line for (D131): said, never dropped; the earlier version keeps them.
  if (voicesLost > 0) {
    const lost = element("p", "note", voicesLost === 1 ? words.voices_lost_one : fill(words.voices_lost, voicesLost));
    lost.id = "voices-lost";
    lost.setAttribute("role", "status");
    card.append(lost);
  }
  // Once the voices step told some of the call's lines, one it told no voice for says « Les autres » subdued (D201, 3).
  const told = read.segments.some(voiceTold);
  for (const segment of read.segments) {
    const line = element("li");
    line.dataset.track = segment.track;
    line.dataset.start = String(segment.start);
    // A click on a line, or on its time, plays the meeting from it (D26).
    const from = () => {
      if (!player || player.name !== nameOf(session)) return;
      player.seek(segment.start);
      player.play();
    };
    line.addEventListener("click", () => {
      roam(lines, line);
      from();
    });
    // By the keyboard, its time is the button (#1409: a button's children are presentational in WAI-ARIA,
    // so a line holding its pencil is no button): one line's time in the order of Tab, the arrows to the
    // others; Enter or Space plays from it, its click reaching the line's.
    const time = element(player?.name === nameOf(session) ? "button" : "span", "at", clock(segment.start));
    if (time.tagName === "BUTTON") {
      time.type = "button";
      time.setAttribute("aria-label", fill(words.time_listen, clock(segment.start)));
      time.tabIndex = lines.children.length === 0 ? 0 : -1;
      time.addEventListener("keydown", (event) => {
        // Enter held down: the first press alone plays.
        if (event.key === "Enter" && event.repeat) event.preventDefault();
        // The next line shown: one a search hides is passed over.
        let next = { ArrowDown: line.nextElementSibling, ArrowUp: line.previousElementSibling }[event.key];
        while (next?.hidden) next = event.key === "ArrowDown" ? next.nextElementSibling : next.previousElementSibling;
        if (!next) return;
        event.preventDefault();
        roam(lines, next);
        next.querySelector("button.at")?.focus();
      });
    }
    const who = whoSaid(segment, words, names);
    const said = element("div", "said");
    const text = element("span", "text", segment.text);
    // Its speaker, once complete in a meeting that holds names: a button that names who speaks there (D131).
    const quiet = told && segment.track === "remote" && segment.voice === null;
    const whoOf = element(read.complete && names ? "button" : "span", quiet ? "who subdued" : `who ${segment.track}`, who);
    if (whoOf.tagName === "BUTTON") {
      whoOf.type = "button";
      whoOf.id = `who-${segment.track}-${segment.start}`;
      whoOf.setAttribute("aria-expanded", "false");
      whoOf.setAttribute("aria-controls", "voice-panel");
      whoOf.tabIndex = time.tagName === "BUTTON" ? time.tabIndex : 0;
      sayWho(whoOf, segment, words, names);
      whoOf.addEventListener("keydown", (event) => event.stopPropagation());
      whoOf.addEventListener("click", (event) => {
        event.stopPropagation();
        if (whoOf.getAttribute("aria-expanded") === "true") {
          document.getElementById("voice-panel")?.remove();
          whoOf.setAttribute("aria-expanded", "false");
          return;
        }
        whoPanel(card, read, segment, whoOf, words, session, names);
      });
    }
    said.append(whoOf, text);
    if (segment.edited) said.append(element("span", "edited", words.corrected));
    line.append(time, said);
    // Corrected by whoever listens, once complete (D62): the line becomes a field; Enter or leaving
    // it keeps what is typed, Escape leaves it as it was.
    if (read.complete) {
      const pencil = element("button", "edit");
      pencil.append(icon("pencil"));
      pencil.type = "button";
      // Its own id, the line's track and start — never its place —: found again once drawn anew (D101).
      pencil.id = `correct-${segment.track}-${segment.start}`;
      pencil.dataset.name = nameOf(session);
      pencil.setAttribute("aria-label", fill(words.correct_line, clock(segment.start)));
      pencil.tabIndex = time.tagName === "BUTTON" ? time.tabIndex : 0;
      // Its own keys: Enter on it opens the field, never plays the line it sits in.
      pencil.addEventListener("keydown", (event) => event.stopPropagation());
      pencil.addEventListener("click", (event) => {
        event.stopPropagation();
        const field = element("input", "correcting");
        field.type = "text";
        field.value = text.textContent;
        field.setAttribute("aria-label", pencil.getAttribute("aria-label"));
        // A line break pasted is a space: a field of one line would drop it, gluing two words.
        field.addEventListener("paste", (event) => {
          const pasted = event.clipboardData?.getData("text/plain");
          if (!pasted || !/[\r\n]/.test(pasted)) return;
          event.preventDefault();
          field.setRangeText(pasted.replace(/[\r\n]+/g, " "), field.selectionStart, field.selectionEnd, "end");
        });
        let done = false;
        const leave = (kept) => {
          done = true;
          if (kept !== null) text.textContent = kept;
          field.replaceWith(text);
          pencil.hidden = false;
        };
        const keep = async () => {
          // Drawn again while open, it is a new field that holds what is typed (#1403): this one, gone, saves nothing.
          if (done || "redrawn" in field.dataset) return;
          if (field.value === text.textContent) return leave(null);
          if (field.value.replace(/[\r\n]+/g, " ").trim() === "") {
            said_.textContent = words.correction_empty;
            return field.focus();
          }
          done = true;
          try {
            await window.__TAURI__.core.invoke("transcript_corrected", { name: nameOf(session), track: segment.track, start: segment.start, text: field.value });
            said_.textContent = "";
            if (!said.querySelector(".edited")) said.append(element("span", "edited", words.corrected));
            // The line the page holds too: what a copy and a date take, what « Refaire » warns of, before any redraw.
            segment.text = field.value.replace(/[\r\n]+/g, " ").trim();
            segment.edited = new Date().toISOString();
            leave(segment.text);
          } catch (why) {
            said_.textContent = fill(words.correction_failed, why);
            leave(null);
          }
        };
        for (const kind of ["click", "keydown"]) field.addEventListener(kind, (event) => event.stopPropagation());
        field.addEventListener("keydown", (event) => {
          if (event.key === "Enter") {
            event.preventDefault();
            keep().then(() => pencil.focus());
          } else if (event.key === "Escape") {
            event.preventDefault();
            said_.textContent = "";
            leave(null);
            pencil.focus();
          }
        });
        field.addEventListener("blur", () => keep());
        text.replaceWith(field);
        pencil.hidden = true;
        field.focus();
      });
      line.append(tipped(pencil, pencil.getAttribute("aria-label")));
    }
    lines.append(line);
  }
  const nothing = element("p", "none", words.no_match);
  nothing.hidden = true;
  search.addEventListener("input", () => {
    const wanted = folded(search.value.trim());
    let shown = 0;
    for (const line of lines.children) {
      line.hidden = wanted !== "" && !folded(line.querySelector(".text").textContent).includes(wanted);
      marking(line.querySelector(".text"), line.hidden ? "" : wanted);
      shown += line.hidden ? 0 : 1;
    }
    nothing.hidden = shown > 0;
    // The line in the order of Tab hidden: the first one shown takes its place.
    const stop = [...lines.children].find((line) => line.querySelector("button.at")?.tabIndex === 0);
    if (stop?.hidden) roam(lines, [...lines.children].find((line) => !line.hidden));
  });
  card.append(lines, nothing);
  return card;
}

