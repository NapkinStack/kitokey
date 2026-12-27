"use strict";
// The summary's own HTML as it is copied: its times, which the shell marks as the file writes them (`minutes::Minutes`), as
// the page writes them (#1578).
function minutesCopied(body) {
  return body.replace(/(<time data-second="(\d+)">)[^<]*/g, (_, mark, second) => mark + clock(Number(second)));
}

// A section made with nothing under it says so (#1234): a title alone reads as a summary cut short. One whose only
// words say there is nothing — « Rien », « Aucun », « None », « Nothing » — is said the same way (D151, m2).
function sectionsSaid(body, words) {
  const nothing = /^(rien|aucune?|none|nothing|n\/a)[.!]?$/i;
  for (const title of body.querySelectorAll("h2")) {
    const next = title.nextElementSibling;
    if (next && next.tagName !== "H2" && nothing.test(next.textContent.trim()) && (!next.nextElementSibling || next.nextElementSibling.tagName === "H2")) next.remove();
    if (!title.nextElementSibling || title.nextElementSibling.tagName === "H2") title.after(element("p", "empty-section", words.section_empty));
  }
}

// Why a summary no longer matches the transcript shown, for the row of steps (D263): made on another version of it
// (#1070), or before its last correction (D62); null, it does.
function minutesStale(read, transcript, otherVersion) {
  if (read.state !== "present") return null;
  if (otherVersion) return "version";
  const corrected = transcript.state === "present" ? Math.max(0, ...transcript.segments.map((segment) => Date.parse(segment.edited ?? "") || 0)) : 0;
  return corrected > (Date.parse(read.made ?? "") || 0) ? "corrected" : null;
}

function minutesCard(read, words, session, transcript, onPage, previous, me) {
  const card = element("article", "card minutes");
  // Its title, and Refaire… beside it: the state below them never sits under a button.
  const top = element("div", "top");
  top.append(element("h2", "label", words.minutes_title));
  card.append(top);
  // What is being made for them, or why they were not (D25).
  const state = element("p", "making-state");
  state.id = "minutes-state";
  state.dataset.name = nameOf(session);
  state.dataset.kept = String(read.state === "present");
  state.dataset.made = String(makings?.made[nameOf(session)] ?? 0);
  state.setAttribute("role", "status");
  state.hidden = true;
  card.append(state);
  // Whether its summary went to the export folder too (D109): said when it did not, painted below.
  const exported = element("p", "note warn");
  exported.id = "export-said";
  exported.dataset.name = nameOf(session);
  exported.dataset.confidential = String(!!session.confidential);
  exported.setAttribute("role", "status");
  exported.hidden = true;
  card.append(exported);
  if (read.state !== "present") {
    // While it records, what comes at the stop, never « none yet » (D150).
    const none = session.state === "recording" ? words.minutes_at_stop : words.no_minutes;
    card.append(element("p", "none", read.state === "absent" ? none : words.unreadable));
    if (read.state === "absent" && transcript.state === "present" && transcript.complete) {
      const ask = offer(card, words.make_minutes, "make-minutes", "minutes_asked", session, words);
      // The model it will be made by, a choice beside it, which the button names (D93).
      const [pick, said, fit] = modelOnPage(onPage, words, "minutes", null, ask, words.make_minutes_with, words.make_minutes);
      ask.before(lineWith(IN_LINE, pick, "make-with"), said, fit);
    }
    return card;
  }
  // Copied in one click, as written, to paste where the user writes (D45): said by the toast, a failure in place. As
  // rich text and as Markdown together, so that a document or a chat keeps its headings and lists, and
  // a plain field takes the Markdown (D109). Without ClipboardItem, the Markdown alone, as before.
  const copy = iconButton("copy", words.copy_minutes, "copy-minutes");
  copy.setAttribute("aria-keyshortcuts", "Control+Shift+C");
  const copied = element("span", "says copied");
  copied.id = "minutes-copied";
  copied.setAttribute("role", "status");
  let said = 0;
  copy.addEventListener("click", async () => {
    const mine = ++said;
    try {
      if (typeof ClipboardItem === "function" && navigator.clipboard.write) {
        await navigator.clipboard.write([new ClipboardItem({
          "text/html": new Blob([minutesCopied(read.body)], { type: "text/html" }),
          "text/plain": new Blob([read.markdown], { type: "text/plain" }),
        })]);
      } else {
        await navigator.clipboard.writeText(read.markdown);
      }
      if (mine === said) copied.textContent = "";
      say(words.minutes_copied);
    } catch {
      copied.textContent = words.minutes_not_copied;
    }
  });
  const actions = element("span", "minutes-actions");
  actions.append(copied, tipped(copy, words.copy_minutes, keysHeld()[3]));
  top.append(actions);
  sendPart(card, top, actions, session, words);
  // When they were made first, then who wrote them, the model as people say it (D93); what is not
  // known is left unsaid.
  const when = madeOn(words, read.made);
  // Written on this computer (`local`, minutes/v2): said so, never the contract's word (#1080).
  const from = read.provider === "local" ? `, ${words.on_computer}` : read.provider ? fill(words.written_via, read.provider) : "";
  const by = read.model ? modelSaid(read.model) + from : "";
  // A chip once its model is named (D160); none named, the line alone.
  const sentence = (when ? fill(words.minutes_of, when) + (by ? ` · ${by}` : "") : by ? fill(words.written_by, by) : fill(words.written_by, "—") + from)
    + tookAndCost(read, words) + (ranOn(words, read.ran_on) ? ` · ${ranOn(words, read.ran_on)}` : "");
  const where = read.provider === "local" ? "here" : read.provider ? "service" : null;
  card.append(by ? metaLine(sentence, modelSaid(read.model), where, where === "service" ? read.provider : "", when, ranOn(words, read.ran_on)) : element("p", "maker", sentence));
  // The format they were written in, named (D130): v5 names it; v1 to v4, none; one deleted since, none.
  // Read with the meeting (D158): drawn with its page, never shown later over the summary it would push down.
  const format = read.structure ? formatsRead?.find((format) => format.structure === read.structure) : null;
  if (format) {
    const named = element("p", "says", fill(words.minutes_format, formatSaid(words, format)));
    named.id = "minutes-format";
    card.append(named);
  }
  // A language model wrote them, said where they are read (Store Policies 11.16, #1092).
  const written = element("p", "note", words.minutes_ai);
  written.id = "minutes-ai";
  card.append(written);
  // The minutes as written, rendered by the shell: raw HTML in them is text there, a link its words.
  const body = element("div", "body");
  body.innerHTML = read.body;
  sectionsSaid(body, words);
  const rows = actionRows(body, words, read.actions, me);
  const mentioned = [...rows, ...otherLines(body, read.actions)];
  lineTimes(body, session, transcript, words);
  card.append(body);
  datesOffer(card, mentioned, read.made, session, transcript, words);
  return card;
}

// « Dates mentionnées » (D115): the dates the actions' by when and any other line (D260) name, read by the shell
// against the meeting's day, offered to the user's calendar. Offered only when one names a date. Nothing is ticked, and no date leaves
// before an item is ticked and a destination chosen; a confidential meeting is offered no link (PDR-0007).
// Granola, Otter and Fireflies list actions and leave their dates as words; Gmail and Apple Mail detect a date
// in a message and offer to make an event of it, one at a time: here the same, the date said in full, its passage
// beside it, the user choosing.
function datesOffer(card, mentioned, made, session, transcript, words) {
  if (mentioned.length === 0) return;
  // In the meeting's bar of actions (D121), « Agenda » and its count, before « Plus »: its words and a calendar.
  const button = actionButton("calendar", words.meeting_dates, "dates-open");
  button.hidden = true;
  const more = meetingBar?.querySelector("#more-open")?.closest(".more");
  if (more) more.before(button);
  else card.append(button);
  window.__TAURI__.core
    .invoke("dates_resolved", { name: nameOf(session), lines: mentioned, made, day: null })
    .then((resolved) => {
      // Its count beside the calendar (#1239), as a mail app counts what waits: how many dates, at a glance; its name
      // and tooltip begin with what it shows — « 2 dates mentionnées » (WCAG 2.5.3, Label in Name).
      const count = resolved?.dates.filter(Boolean).length ?? 0;
      button.hidden = count === 0;
      if (count === 0) return;
      const said = fill(words.dates_counted[count === 1 ? 0 : 1], count);
      button.title = said;
      // Its name begins with what it shows, « Agenda 2 », word for word (WCAG 2.5.3), then what the count is.
      button.setAttribute("aria-label", `${words.meeting_dates} ${count}, ${words.dates_open.toLocaleLowerCase(words.locale)}`);
      button.classList.add("counted");
      button.append(" ", element("span", "count", String(count)));
    })
    .catch(() => {});
  button.addEventListener("click", () => datesPanel(mentioned, made, session, transcript, words, button));
}

// What was said where an action was set: the segments from its second, two at most.
function passageAt(transcript, second) {
  if (second === null || transcript.state !== "present") return null;
  const said = transcript.segments.filter((s) => s.end > second).slice(0, 2).map((s) => s.text.trim());
  return said.length ? said.join("\n") : null;
}

// What was done with a date, said on its card when the panel is opened again, until Kitokey closes (D264).
const datesDone = new Map();

// « Agenda »'s panel (D115; D264's board): the two weeks of the meeting at a glance, then a card per date, by date,
// pressed whole — its day as a calendar's leaf, what and who, its passage folded under it —, and two destinations that say
// how many. The weeks and the leaves are drawn for the eye: each card's name says its date in full.
function datesPanel(mentioned, made, session, transcript, words, back) {
  const name = nameOf(session);
  const button = (id, label, family) => {
    const one = element("button", `button ${family}`, label);
    one.type = "button";
    one.id = id;
    return one;
  };
  const dialog = element("dialog", "dialog dates");
  dialog.id = "dates";
  dialog.setAttribute("aria-labelledby", "dates-title");
  const head = element("div", "dates-head");
  const title = element("h2", "", words.dates_open);
  title.id = "dates-title";
  head.append(title, tipped(iconButton("x", words.check_close, "dates-close"), words.check_close), element("p", "note dates-says", words.dates_says));
  const day = element("input");
  day.type = "date";
  day.id = "dates-day";
  const dayLabel = element("label", "dates-day", words.dates_day);
  dayLabel.htmlFor = day.id;
  dayLabel.append(day);
  const later = element("span", "dates-later");
  const weeksHead = element("div", "dates-line");
  weeksHead.append(dayLabel, later);
  const strip = element("div", "strip");
  strip.setAttribute("aria-hidden", "true");
  const weeks = element("div", "dates-weeks");
  weeks.append(weeksHead, strip);
  const count = element("b", "dates-count");
  const all = button("dates-all", words.dates_all[0], "ghost");
  const listHead = element("div", "dates-line");
  listHead.append(count, all);
  const list = element("ul", "dates-list");
  list.id = "dates-list";
  // A list said as one where WebKit drops it for `list-style: none` under VoiceOver (#1770 F2).
  list.setAttribute("role", "list");
  const body = element("div", "dates-body");
  body.append(weeks, listHead, list);
  const google = button("dates-google", words.dates_google[0], "primary");
  const ics = button("dates-ics", words.dates_ics, "secondary");
  const said = element("p", "note warn");
  said.id = "dates-said";
  said.setAttribute("role", "status");
  said.hidden = true;
  const asking = element("div", "dates-asking");
  asking.hidden = true;
  const goes = element("div", "actions");
  goes.append(ics, google);
  const making = element("p", "note");
  making.id = "dates-making";
  making.setAttribute("role", "status");
  dialog.append(head, body, asking, making, said, goes);
  let shown = [];
  const ticked = () => shown.filter((item) => item.box.checked);
  const painted = () => {
    const now = ticked();
    google.disabled = now.length === 0;
    // Never while its file is made: the focus is kept on it.
    ics.disabled = now.length === 0 && !ics.hasAttribute("aria-disabled");
    google.textContent = fill(words.dates_google[Math.min(now.length, 2)], now.length);
    all.textContent = words.dates_all[now.length === shown.length ? 1 : 0];
    for (const cell of strip.children) cell.classList.toggle("is-chosen", now.some((item) => item.date === cell.dataset.day));
  };
  all.addEventListener("click", () => {
    const every = ticked().length === shown.length;
    for (const item of shown) item.box.checked = !every;
    painted();
  });
  // By the event's identity, the shell's (`dates::offered`): the summary made again, none takes what was done with one before;
  // and by its date, which another day of the meeting moves.
  const doneOf = ({ id, date }) => `${name}/${id}/${date}`;
  const donePainted = (item) => {
    const sentence = datesDone.get(doneOf(item));
    item.done.replaceChildren(...(sentence ? [icon("check"), element("span", "", sentence)] : []));
  };
  // Done with: said on its card, its tick taken off, so that a second press sends nothing twice.
  const mark = (item, sentence) => {
    datesDone.set(doneOf(item), sentence);
    item.box.checked = false;
    donePainted(item);
  };
  // A day named by its date alone, at noon on this machine's clock: no change of hour moves it to another.
  const dayAt = (iso) => new Date(`${iso}T12:00:00`);
  const isoOf = (date) => [date.getFullYear(), date.getMonth() + 1, date.getDate()].map((part) => String(part).padStart(2, "0")).join("-");
  const full = longDay(words);
  const narrow = new Intl.DateTimeFormat(words.locale, { weekday: "narrow" });
  const cardOf = ({ id, date }, action, at) => {
    const box = element("input");
    box.type = "checkbox";
    box.id = `dates-box-${at}`;
    box.addEventListener("change", painted);
    const text = element("span", "dates-text");
    text.append(element("span", "unseen dates-when", `${full.format(dayAt(date))}, `), element("b", "", action.what));
    if (action.who) text.append(" ", personMark(action.who));
    const label = element("label", "dates-what");
    label.append(dayLeaf(dayAt(date), words), text, box);
    const card = element("li", "dates-item");
    card.append(label);
    const passage = passageAt(transcript, action.second);
    if (passage) {
      const heard = element("details", "dates-heard");
      const summary = element("summary", "", words.dates_heard);
      summary.prepend(disclosureGlyph());
      heard.append(summary, element("blockquote", "dates-passage", passage));
      card.append(heard);
    }
    const done = element("p", "dates-done");
    done.setAttribute("role", "status");
    card.append(done);
    const item = { box, id, date, action, passage, card, done };
    donePainted(item);
    return item;
  };
  const draw = async (asked) => {
    const resolved = await window.__TAURI__.core.invoke("dates_resolved", { name, lines: mentioned, made, day: asked }).catch(() => null);
    if (!resolved) return;
    day.value = resolved.day;
    const found = resolved.dates.map((offer, index) => ({ ...offer, action: mentioned[index] })).filter((one) => one.date).sort((one, other) => one.date.localeCompare(other.date));
    // From the Monday of the meeting's week: what is said in a meeting falls there most of the time.
    const monday = weekOf(dayAt(resolved.day));
    strip.replaceChildren(...Array.from({ length: 14 }, (_, at) => {
      const one = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + at);
      const cell = element("span", "strip-day");
      cell.dataset.day = isoOf(one);
      cell.classList.toggle("is-meeting", cell.dataset.day === resolved.day);
      cell.classList.toggle("has-date", found.some(({ date }) => date === cell.dataset.day));
      cell.append(element("small", "", narrow.format(one)), element("b", "", String(one.getDate())));
      return cell;
    }));
    const after = found.filter(({ date }) => date > strip.lastElementChild.dataset.day).length;
    later.textContent = after ? fill(words.dates_later[after === 1 ? 0 : 1], after) : "";
    count.textContent = fill(words.dates_count, found.length);
    listHead.hidden = found.length < 2;
    shown = found.map((one, at) => cardOf(one, one.action, at));
    list.replaceChildren(...shown.map((item) => item.card));
    painted();
  };
  day.addEventListener("change", () => day.value && draw(day.value));
  const end = () => {
    dialog.close();
    dialog.remove();
    // The page drawn again meanwhile has another « Agenda »: the same id.
    (back.isConnected ? back : document.getElementById(back.id))?.focus();
  };
  ics.addEventListener("click", async () => {
    said.hidden = true;
    waiting(ics, true);
    const to = await window.__TAURI__.core.invoke("dates_file_chosen", { name }).catch(() => null);
    if (!to) return waiting(ics, false);
    const chosen = ticked();
    const file = to.split(/[\\/]/).pop();
    making.textContent = words.export_making;
    try {
      await window.__TAURI__.core.invoke("dates_ics", { name, to, dates: chosen.map(({ id, date, action, passage }) => ({ id, date, what: action.what, who: action.who, passage })) });
      for (const item of chosen) mark(item, fill(words.dates_done[1], file));
      // A file written elsewhere (#1472's rule): the dialog closed, its work done, then said by the toast — a modal's
      // backdrop would hide it, its inert page keep it from being read (WCAG 4.1.3; GNOME's export: closed, then a toast).
      end();
      say(fill(words.dates_saved, file));
    } catch (why) {
      said.textContent = fill(words.not_saved, why);
      said.hidden = false;
      waiting(ics, false);
      painted();
      making.textContent = "";
    }
  });
  const toGoogle = async (confirmed) => {
    said.hidden = true;
    const meeting = document.querySelector("#meeting h1")?.textContent ?? name;
    for (const item of ticked()) {
      const { date, action, passage } = item;
      try {
        await window.__TAURI__.core.invoke("date_google", { name, item: { date, what: action.what, who: action.who, passage, meeting }, confirmed });
        mark(item, words.dates_done[0]);
      } catch (why) {
        said.textContent = why;
        said.hidden = false;
        break;
      }
    }
    painted();
    // Nothing left to open: the button pressed is off, the focus goes to the cards, never lost (WCAG 2.2 SC 2.4.3).
    if (google.disabled) shown[0]?.box.focus();
  };
  // A confidential meeting (PDR-0007 §4, #1319): asked again, each time, in one sentence saying what leaves and where;
  // « Annuler » focused, the safe one (PDR-0008). The switch is read at the press: it may have changed since.
  // Either answer gives the focus back to the button that asked (WAI-ARIA APG, dialog: the invoking control).
  const askDone = () => {
    asking.hidden = true;
    asking.replaceChildren();
    goes.hidden = false;
    google.focus();
  };
  google.addEventListener("click", () => {
    if (confidentialPressed() !== true) return toGoogle(false);
    const ask = element("p", "note", words.dates_confidential_ask);
    ask.id = "dates-confidential";
    const yes = button("dates-confirm", words.bar_last_open, "primary");
    yes.setAttribute("aria-describedby", ask.id);
    yes.addEventListener("click", () => {
      askDone();
      toGoogle(true);
    });
    const no = button("dates-cancel", words.send_cancel, "secondary");
    no.addEventListener("click", askDone);
    const choices = element("div", "actions");
    choices.append(no, yes);
    asking.replaceChildren(ask, choices);
    asking.hidden = false;
    goes.hidden = true;
    no.focus();
  });
  dialog.querySelector("#dates-close").addEventListener("click", end);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    end();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  draw(null);
}
