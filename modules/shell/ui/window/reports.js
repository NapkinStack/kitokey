"use strict";
// The error reports, in Settings, « Privacy »: the last one, read in full and copied by one press (D261); in a Kitokey with
// an address, their sending, the banner once the person turned it off (D265), and a problem the person tells of a meeting
// (D269). With no address, none of it is there.

// What a report's code is, said in a word, by its place in `report_kinds`: the code itself is under it.
function reportKind(code) {
  if (/^(fault|killed|gone)/.test(code)) return 1;
  if (code.startsWith("sound.")) return 3;
  if (code === "told") return 4;
  return code.startsWith("not_started") ? 2 : 0;
}

// The reasons a problem is told for, as they are sent, in the order of their words (`told::REASONS`).
const TOLD = ["told.voices_mixed", "told.words_wrong", "told.words_missing", "told.summary_wrong", "told.summary_incomplete",
  "told.sound_missing", "told.screen_other"];

// The report's parts, once: what is drawn is what is copied, line for line. A line with nothing to say is not there.
function reportParts(report, words) {
  const when = new Intl.DateTimeFormat(words.locale, { dateStyle: "long", timeStyle: "medium" }).format(new Date(report.time));
  const line = (at, said) => (said ? [fill(words.report_lines[at], said)] : []);
  const { graphics } = report;
  return [
    [words.report_heads[0], [
      `Kitokey ${report.version}`,
      ...line(0, [report.system, report.system_version].filter(Boolean).join(" ")),
      ...line(1, report.memory_gb),
    ]],
    [words.report_heads[1], [
      when,
      ...line(2, words.report_kinds[reportKind(report.code)]),
      // Its kind says it already of a problem told.
      ...line(3, report.code !== "told" && report.code),
      ...line(11, report.step),
      ...line(4, report.program),
      ...line(5, report.ended),
      ...line(6, report.place),
      ...line(7, report.count),
      ...line(8, graphics?.card),
      ...line(9, graphics && `${graphics.driver} ${graphics.version}`),
      ...line(10, report.model),
      ...(report.reasons ?? []).map((code) => fill(words.problem_reason, words.problem_reasons[TOLD.indexOf(code)], code)),
      ...line(12, report.model_transcript),
      ...line(13, report.model_voices),
      ...line(14, report.model_summary),
    ]],
  ];
}

// Where a report is read, named by `named`; filled by `drawReport`.
function reportRead(named) {
  const read = element("div", "report");
  read.id = "report";
  read.tabIndex = 0;
  read.setAttribute("role", "region");
  read.setAttribute("aria-labelledby", named);
  return read;
}

function drawReport(read, parts) {
  read.replaceChildren(...parts.flatMap(([head, lines]) => {
    const list = element("ul");
    list.setAttribute("role", "list");
    list.append(...lines.map((line) => element("li", "", line)));
    return [element("h3", "", head), list];
  }));
}

// What became of a report, by its place in the words: 0 sent, 1 to leave by itself, 2 not sent.
const reportLeft = (report) => ({ sent: 0, waits: 1, asked: 1 })[report.state] ?? 2;

// `reports` read in full. `kind`: « offer », what the banner's button would send; « example », Settings' example; else the last
// report, with what became of it when there is a `host` to send it to.
function reportDialog(reports, words, host = null, kind = null) {
  const back = document.activeElement;
  const [report] = reports;
  const parts = reports.flatMap((one) => reportParts(one, words));
  const dialog = element("dialog", "dialog report-dialog");
  const heading = element("h2", "", { example: words.report_example_title, offer: words.report_offer_title }[kind] ?? words.report_title);
  heading.id = "report-title";
  const saysOf = (left) => fill(words.report_left_says[left], host);
  const says = element("p", "says", kind === "example" ? fill(words.report_example_says, host) : kind === "offer" ? saysOf(2)
    : host ? saysOf(reportLeft(report)) : words.report_says);
  says.id = "report-says";
  dialog.setAttribute("aria-labelledby", heading.id);
  dialog.setAttribute("aria-describedby", says.id);
  const read = reportRead(heading.id);
  drawReport(read, parts);
  const said = element("p", "report-said", host && !kind ? fill(words.report_left_hint[reportLeft(report)], host) : words.report_hint);
  said.id = "report-said";
  said.setAttribute("role", "status");
  const tell = (state, glyph, sentence) => {
    said.dataset.state = state;
    said.replaceChildren(icon(glyph), element("span", "", sentence));
  };
  const close = () => {
    dialog.close();
    dialog.remove();
    // Settings may have been drawn again under it.
    (back?.isConnected ? back : document.getElementById(back?.id || "report-open"))?.focus();
  };
  const shut = guidedButton("report-close", words.report_close, false);
  shut.addEventListener("click", close);
  const actions = element("div", "actions");
  actions.append(shut);
  if (!kind) {
    const copy = guidedButton("report-copy", "", false);
    copy.classList.add("with-icon");
    copy.append(icon("copy"), element("span", "", words.report_copy));
    copy.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(parts.map(([head, lines]) => [head, ...lines].join("\n")).join("\n\n"));
        tell("done", "check", words.report_copied);
      } catch {
        getSelection().selectAllChildren(read);
        read.focus();
        tell("failed", "triangle-alert", words.report_not_copied);
      }
    });
    actions.append(copy);
  }
  // This report alone, the switch as it is. Not reached, it leaves by itself later: never a failure to deal
  // with; refused for good, it is said, and stays here to be copied.
  if (host && !kind && reportLeft(report) === 2) {
    const send = element("button", "button primary", words.report_send);
    send.type = "button";
    send.id = "report-send";
    send.addEventListener("click", async () => {
      if (send.getAttribute("aria-disabled")) return;
      send.setAttribute("aria-disabled", "true");
      said.textContent = words.report_send_said[0];
      let left;
      try {
        left = reportLeft({ state: await window.__TAURI__.core.invoke("report_sent", { report }) });
      } catch (why) {
        send.removeAttribute("aria-disabled");
        return tell("failed", "triangle-alert", why);
      }
      // What would leave has left: the sentence follows, its height kept.
      says.style.minHeight = `${says.offsetHeight}px`;
      says.textContent = saysOf(left);
      if (left === 0) tell("done", "check", words.report_send_said[1]);
      else if (left === 1) said.textContent = words.report_send_said[2];
      else tell("failed", "triangle-alert", words.report_send_said[3]);
      if (document.activeElement === send) shut.focus();
      send.remove();
      refresh();
    });
    actions.append(send);
  }
  dialog.append(heading, says, read, ...(host ? [element("p", "says report-ip", words.report_ip)] : []), ...(kind ? [] : [said]), actions);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    close();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  shut.focus();
}

// « Report a problem », of a meeting (D269; D247's drawings 24 to 29): a result that is wrong and that Kitokey cannot see.
// Reasons from a closed list, and what leaves drawn as they are ticked; the switch is neither read nor changed.
async function problemDialog(name, words) {
  const back = document.activeElement;
  let shown;
  try {
    shown = await window.__TAURI__.core.invoke("problem_shown", { name });
  } catch (why) {
    return pageRefused(sentenceOf(String(why)));
  }
  if (!shown) return;
  const { host, report } = shown;
  const dialog = element("dialog", "dialog report-dialog tell-dialog");
  const heading = element("h2", "", words.problem_tell);
  heading.id = "tell-title";
  const says = element("p", "says", words.problem_says);
  says.id = "tell-says";
  dialog.setAttribute("aria-labelledby", heading.id);
  dialog.setAttribute("aria-describedby", says.id);
  const reasons = element("fieldset", "tell-reasons");
  reasons.append(element("legend", "", words.problem_ask));
  const boxes = words.problem_reasons.map((said, at) => {
    const label = element("label");
    const box = element("input");
    box.type = "checkbox";
    box.id = `tell-reason-${at}`;
    box.value = TOLD[at];
    label.append(box, element("span", "", said));
    reasons.append(label);
    return box;
  });
  const head = element("p", "tell-leaves", fill(words.problem_leaves, host));
  head.id = "tell-leaves";
  const read = reportRead(head.id);
  const said = element("p", "report-said");
  said.id = "tell-said";
  said.setAttribute("role", "status");
  const close = () => {
    dialog.close();
    dialog.remove();
    (back?.isConnected ? back : document.getElementById("more-open"))?.focus();
  };
  const cancel = guidedButton("tell-cancel", words.trash_cancel, false);
  cancel.addEventListener("click", close);
  const send = element("button", "button primary", words.report_send);
  send.type = "button";
  send.id = "tell-send";
  send.setAttribute("aria-describedby", said.id);
  const ticked = () => boxes.filter((box) => box.checked).map((box) => box.value);
  const drawn = () => {
    // The problem first: what a tick changes is in view.
    drawReport(read, reportParts({ ...report, reasons: ticked() }, words).reverse());
    send.disabled = !ticked().length;
    delete said.dataset.state;
    said.textContent = words.problem_said[send.disabled ? 0 : 1];
  };
  // While it leaves, nothing it holds changes; the button keeps the focus.
  const leaving = (is) => {
    if (is) send.setAttribute("aria-disabled", "true");
    else send.removeAttribute("aria-disabled");
    for (const box of boxes) box.disabled = is;
  };
  const failed = (why) => {
    said.dataset.state = "failed";
    said.replaceChildren(icon("triangle-alert"), element("span", "", why));
  };
  send.addEventListener("click", async () => {
    if (send.getAttribute("aria-disabled")) return;
    leaving(true);
    said.textContent = words.problem_said[2];
    let left;
    try {
      left = reportLeft({ state: await window.__TAURI__.core.invoke("problem_told", { reasons: ticked() }) });
    } catch (why) {
      leaving(false);
      return failed(why);
    }
    // Refused for good: said here, with nothing more to send.
    if (left === 2) {
      cancel.focus();
      send.remove();
      return failed(words.problem_said[5]);
    }
    if (dialog.isConnected) close();
    say(words.problem_said[3 + left]);
  });
  const actions = element("div", "actions");
  actions.append(cancel, send);
  dialog.append(heading, says, reasons, head, read, element("p", "says report-ip", words.report_ip), said, actions);
  dialog.addEventListener("change", drawn);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    close();
  });
  drawn();
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  boxes[0].focus();
}

// Settings' card: the sending, then when the last problem was, and its report; with none yet, that alone. `saved` asks the
// shell for a change, says it when it fails, and draws Settings again.
function reportsCard({ report, reports_sending: sending, unreadable }, words, saved) {
  const card = element("section", "card group");
  card.id = "report-settings";
  card.append(element("h2", "", words.report_settings), ...(sending ? reportsSending(sending, report, words, unreadable !== null, saved) : []));
  const row = element("div", "row");
  row.id = "report-row";
  const said = element("span", "said");
  const when = report && new Intl.DateTimeFormat(words.locale, { dateStyle: "long", timeStyle: "short" }).format(new Date(report.time));
  const kept = sending && report ? words.report_left[reportLeft(report)] : words.report_kept;
  said.append(element("span", "name", words.report_title), element("span", "says", report ? fill(kept, when) : words.report_none));
  row.append(said);
  if (report) {
    const see = guidedButton("report-open", words.report_see, false);
    see.addEventListener("click", () => reportDialog([report], words, sending?.host));
    row.append(see);
  }
  card.append(row);
  return card;
}

// The switch, on until the person turns it off; what leaves and what never does; an example.
function reportsSending({ host, on, example }, report, words, locked, saved) {
  const row = element("div", "row");
  row.id = "report-auto-row";
  const said = element("label", "said");
  said.htmlFor = "report-auto";
  said.append(element("span", "name", words.report_auto[0]), element("span", "says", fill(words.report_auto[1], host)));
  const box = element("input");
  box.type = "checkbox";
  box.id = "report-auto";
  box.setAttribute("role", "switch");
  box.checked = on;
  box.disabled = locked;
  box.addEventListener("change", async () => {
    const waited = !box.checked && report && reportLeft(report) === 1;
    if (await saved(() => window.__TAURI__.core.invoke("reports_turned", { on: box.checked, waiting: false })) && waited) say(words.report_auto_off);
  });
  row.append(said, box);
  const both = element("div", "report-both");
  for (const [head, lines, glyph] of [[words.report_leaves, words.report_leaves_all, "check"], [words.report_never, words.report_never_all, "lock"]]) {
    const part = element("div");
    const list = element("ul");
    list.setAttribute("role", "list");
    for (const line of lines) {
      const item = element("li");
      item.append(icon(glyph), element("span", "", line));
      list.append(item);
    }
    part.append(element("h3", "", head), list);
    both.append(part);
  }
  const see = guidedButton("report-example", words.report_example, false);
  see.addEventListener("click", () => reportDialog([example], words, host, "example"));
  const line = element("div", "report-line");
  line.append(see);
  return [row, both, element("p", "says report-ip", words.report_ip), line];
}

// An error, the sending turned off by the person: one banner above the page, once, nothing blocked and the focus untouched.
// One press sends this report and those not sent, and turns the sending on again: said before it.
// Its press looks as its refusal does: the page's one main action stays « Record » (D206).
async function offerReports() {
  const offered = await window.__TAURI__.core.invoke("reports_offered").catch(() => null);
  if (!offered) return;
  const { host, reports } = offered;
  const live = document.getElementById("offer-live");
  const banner = element("div", "banner info");
  banner.id = "offer-banner";
  const settled = () => {
    live.replaceChildren();
    document.getElementById("record").focus();
  };
  const says = element("p", "", fill(words.report_offer[reports.length > 1 ? 2 : 1], host));
  says.id = "offer-says";
  const said = element("div", "offer-said");
  said.append(element("p", "offer-title", words.report_offer[0]), says);
  const button = (id, look, text, press) => {
    const one = element("button", look, text);
    one.type = "button";
    one.id = id;
    one.addEventListener("click", press);
    return one;
  };
  const see = button("offer-see", "button ghost", words.report_offer_does[0], () => reportDialog(reports, words, host, "offer"));
  const no = button("offer-no", "button secondary", words.report_offer_does[1], () => {
    settled();
    say(words.report_offer_said[1]);
  });
  const yes = button("offer-yes", "button secondary", words.report_offer_does[2], async () => {
    try {
      await window.__TAURI__.core.invoke("reports_turned", { on: true, waiting: true });
    } catch {
      // Said in the sentence's place, its height kept: nothing under the banner moves.
      says.style.minHeight = `${says.offsetHeight}px`;
      says.textContent = words.report_offer_said[2];
      says.classList.add("offer-wrong");
      return;
    }
    settled();
    say(words.report_offer_said[0]);
    if (location.hash.startsWith("#/settings")) refresh();
  });
  for (const one of [no, yes]) one.setAttribute("aria-describedby", says.id);
  const does = element("div", "offer-does");
  does.append(see, no, yes);
  banner.append(icon("info"), said, does);
  live.replaceChildren(banner);
}
