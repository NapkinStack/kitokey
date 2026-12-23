"use strict";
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

function minutesCard(read, words, session, transcript, onPage, previous, otherVersion = false) {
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
      const [pick, said] = modelOnPage(onPage, words, "minutes", null, ask, words.make_minutes_with, words.make_minutes);
      ask.before(lineWith(IN_LINE, pick, "make-with"), said);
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
          "text/html": new Blob([read.body], { type: "text/html" }),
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
  // Made on the other version of the transcript, not the one shown (#1070): said, never passed off as its own.
  if (otherVersion) {
    const other = element("p", "note", words.minutes_other_version);
    other.id = "minutes-other-version";
    card.append(other);
  }
  // The transcript corrected after they were written (D62): said, and made again only on a click.
  const corrected = transcript.state === "present" ? Math.max(0, ...transcript.segments.map((segment) => Date.parse(segment.edited ?? "") || 0)) : 0;
  if (corrected > (Date.parse(read.made ?? "") || 0)) {
    const since = element("div", "corrected-since");
    since.id = "corrected-since";
    const again = element("button", "button secondary", words.redo_corrections);
    again.type = "button";
    again.id = "redo-corrections";
    again.addEventListener("click", async () => {
      waiting(again, true);
      await window.__TAURI__.core.invoke("minutes_redo", { name: nameOf(session), provider: null, model: null }).catch((why) => {
        since.append(element("p", "note warn", fill(words.not_saved, why)));
      });
      readMakings();
    });
    since.append(element("p", "note", words.corrected_since), again);
    card.append(since);
  }
  // The minutes as written, rendered by the shell: raw HTML in them is text there, a link its words.
  const body = element("div", "body");
  body.innerHTML = read.body;
  sectionsSaid(body, words);
  const mentioned = actionRows(body, words, read.actions);
  lineTimes(body, session, transcript, words);
  card.append(body);
  datesOffer(card, mentioned, read.made, session, transcript, words);
  return card;
}

// « Dates mentionnées » (D115): the dates the actions' by when name, read by the shell against the meeting's day,
// offered to the user's calendar. Offered only when one names a date. Nothing is ticked, and nothing leaves this
// computer before an item is ticked and a destination chosen; a confidential meeting is offered no link (PDR-0007).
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
    .invoke("dates_resolved", { name: nameOf(session), whens: mentioned.map((m) => m.when), day: null })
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

function datesPanel(mentioned, made, session, transcript, words, back) {
  const name = nameOf(session);
  const dialog = element("dialog", "check-sound dates");
  dialog.id = "dates";
  dialog.setAttribute("aria-labelledby", "dates-title");
  const head = element("div", "check-head");
  const title = element("h2", "", words.dates_open);
  title.id = "dates-title";
  const close = iconButton("x", words.check_close, "dates-close");
  head.append(title, tipped(close, words.check_close));
  const day = element("input");
  day.type = "date";
  day.id = "dates-day";
  const dayLabel = element("label", "dates-day", words.dates_day);
  dayLabel.htmlFor = "dates-day";
  const list = element("ul", "dates-list");
  list.id = "dates-list";
  const google = element("button", "button primary", words.dates_google);
  google.type = "button";
  google.id = "dates-google";
  google.disabled = true;
  const ics = element("button", "button secondary", words.dates_ics);
  ics.type = "button";
  ics.id = "dates-ics";
  ics.disabled = true;
  const said = element("p", "note warn");
  said.id = "dates-said";
  said.setAttribute("role", "status");
  said.hidden = true;
  const asking = element("div", "send-panel");
  asking.hidden = true;
  const goes = element("div", "dates-goes");
  goes.append(ics, google);
  dayLabel.append(day);
  dialog.append(head, element("p", "note", words.dates_says), dayLabel, list, goes, asking, said);
  const full = new Intl.DateTimeFormat(document.documentElement.lang, { weekday: "long", day: "numeric", month: "long", year: "numeric", timeZone: "UTC" });
  let shown = [];
  const ticked = () => shown.filter((item) => item.box.checked);
  const draw = async (asked) => {
    const resolved = await window.__TAURI__.core.invoke("dates_resolved", { name, whens: mentioned.map((m) => m.when), day: asked }).catch(() => null);
    if (!resolved) return;
    day.value = resolved.day;
    shown = [];
    list.replaceChildren();
    for (const [index, date] of resolved.dates.entries()) {
      if (!date) continue;
      const action = mentioned[index];
      const item = element("li", "dates-item");
      const box = element("input");
      box.type = "checkbox";
      box.addEventListener("change", () => (google.disabled = ics.disabled = ticked().length === 0));
      const words_ = element("label", "dates-what");
      const when = element("span", "dates-when", full.format(new Date(`${date}T00:00:00Z`)));
      words_.append(box, when, element("span", "", action.who ? `${action.what} — ${action.who}` : action.what));
      const passage = passageAt(transcript, action.second);
      item.append(words_);
      if (passage) item.append(element("blockquote", "dates-passage", passage));
      list.append(item);
      shown.push({ box, date, action, passage });
    }
    google.disabled = ics.disabled = true;
  };
  day.addEventListener("change", () => day.value && draw(day.value));
  ics.addEventListener("click", async () => {
    said.hidden = true;
    const to = await window.__TAURI__.core.invoke("dates_file_chosen", { name }).catch(() => null);
    if (!to) return;
    // The action's row and when its summary was made (#1860): saved twice, the same event; the summary made again, its
    // rows are other actions, and none takes the event of one before.
    const making = Date.parse(made ?? "") || 0;
    const dates = ticked().map(({ date, action, passage }) => ({ id: `a${action.place}-${making}`, date, what: action.what, who: action.who, passage }));
    try {
      await window.__TAURI__.core.invoke("dates_ics", { name, to, dates });
      // A file written elsewhere (#1472's rule): the dialog closed, its work done, then said by the toast — a modal's
      // backdrop would hide it, its inert page keep it from being read (WCAG 4.1.3; GNOME's export: closed, then a toast).
      end();
      say(fill(words.dates_saved, to.split(/[\\/]/).pop()));
    } catch (why) {
      said.textContent = fill(words.not_saved, why);
      said.hidden = false;
    }
  });
  const toGoogle = async (confirmed) => {
    said.hidden = true;
    const meeting = document.querySelector("#meeting h1")?.textContent ?? name;
    for (const { date, action, passage } of ticked()) {
      const item = { date, what: action.what, who: action.who, passage, meeting };
      try {
        await window.__TAURI__.core.invoke("date_google", { name, item, confirmed });
      } catch (why) {
        said.textContent = why;
        said.hidden = false;
        return;
      }
    }
  };
  // A confidential meeting (PDR-0007 §4, #1319): asked again, each time, in one sentence saying what leaves and where;
  // « Annuler » focused, the safe one (PDR-0008). The switch is read at the press: it may have changed since.
  // Either answer gives the focus back to the button that asked (WAI-ARIA APG, dialog: the invoking control).
  const askDone = () => {
    asking.hidden = true;
    asking.replaceChildren();
    google.focus();
  };
  google.addEventListener("click", () => {
    if (confidentialPressed() !== true) return toGoogle(false);
    const ask = element("p", "note send-confidential", words.dates_confidential_ask);
    ask.id = "dates-confidential";
    const yes = element("button", "button primary", words.bar_last_open);
    yes.type = "button";
    yes.id = "dates-confirm";
    yes.setAttribute("aria-describedby", ask.id);
    yes.addEventListener("click", () => {
      askDone();
      toGoogle(true);
    });
    const no = element("button", "", words.send_cancel);
    no.type = "button";
    no.id = "dates-cancel";
    no.addEventListener("click", () => askDone());
    const choices = element("div", "send-choices");
    choices.append(yes, no);
    asking.replaceChildren(ask, choices);
    asking.hidden = false;
    no.focus();
  });
  const end = () => {
    dialog.close();
    dialog.remove();
    back.focus();
  };
  close.addEventListener("click", end);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    end();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  draw(null);
}

