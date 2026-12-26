"use strict";
// The last error report (D261), in Settings, « Privacy »: read in full, copied by one press. Kitokey sends none.

// What a report's code is, said in a word, by its place in `report_kinds`: the code itself is under it.
function reportKind(code) {
  if (/^(fault|killed|gone)/.test(code)) return 1;
  return code.startsWith("not_started") ? 2 : 0;
}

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
      ...line(3, report.code),
      ...line(4, report.program),
      ...line(5, report.ended),
      ...line(6, report.place),
      ...line(7, report.count),
      ...line(8, graphics?.card),
      ...line(9, graphics && `${graphics.driver} ${graphics.version}`),
      ...line(10, report.model),
    ]],
  ];
}

function reportDialog(report, words) {
  const back = document.activeElement;
  const parts = reportParts(report, words);
  const dialog = element("dialog", "dialog report-dialog");
  const heading = element("h2", "", words.report_title);
  heading.id = "report-title";
  const says = element("p", "says", words.report_says);
  says.id = "report-says";
  dialog.setAttribute("aria-labelledby", heading.id);
  dialog.setAttribute("aria-describedby", says.id);
  const read = element("div", "report");
  read.id = "report";
  read.tabIndex = 0;
  read.setAttribute("role", "region");
  read.setAttribute("aria-labelledby", heading.id);
  for (const [head, lines] of parts) {
    const list = element("ul");
    list.setAttribute("role", "list");
    list.append(...lines.map((line) => element("li", "", line)));
    read.append(element("h3", "", head), list);
  }
  const said = element("p", "report-said", words.report_hint);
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
    (back?.isConnected ? back : document.getElementById("report-open"))?.focus();
  };
  const shut = guidedButton("report-close", words.report_close, false);
  shut.addEventListener("click", close);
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
  const actions = element("div", "actions");
  actions.append(shut, copy);
  dialog.append(heading, says, read, said, actions);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    close();
  });
  document.body.append(dialog);
  roundTheDialog(dialog);
  dialog.showModal();
  shut.focus();
}

// Settings' card: when the last problem was, and its report; with none yet, that alone.
function reportsCard(report, words) {
  const card = element("section", "card group");
  card.id = "report-settings";
  const row = element("div", "row");
  row.id = "report-row";
  const said = element("span", "said");
  const when = report && new Intl.DateTimeFormat(words.locale, { dateStyle: "long", timeStyle: "short" }).format(new Date(report.time));
  said.append(element("span", "name", words.report_title), element("span", "says", report ? fill(words.report_kept, when) : words.report_none));
  row.append(said);
  if (report) {
    const see = guidedButton("report-open", words.report_see, false);
    see.addEventListener("click", () => reportDialog(report, words));
    row.append(see);
  }
  card.append(element("h2", "", words.report_settings), row);
  return card;
}
