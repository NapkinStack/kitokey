// D130: Settings' « Formats » — the shapes a summary is written in, a person's own then the six built in, each a card
// drawn from its own sections (D218 7b), its actions under ⋯; the editor, a dialog as « Refaire… » is (D201 boards 2
// and 3); a delete asked first (PDR-0008). Everything changes through `format_changed`, whose answer is drawn at once:
// « Refaire… » reads the same list, so it offers the result with no restart.
// Prior art: Granola, Fireflies, tl;dv and Jamie keep built-in templates apart from one's own, one the default, a
// template a few named sections with one instruction each (cycle 18, D130). Left out: importing and exporting a format.
// It uses the window's own `element`, `fill`, `chip`, `formatSaid`, `moreActions`, `iconButton`, `tipped`, `ask` and
// `roundTheDialog` (window.js).

// The limits `src/formats.rs` checks (#1324): a name of 40 characters, one to six sections. The page cuts a copy's
// name to fit and stops offering a seventh section; the shell refuses the rest, said under its field.
const FORMAT_NAME_MOST = 40;
const FORMAT_SECTIONS_MOST = 6;
// A section's title, trimmed, and what it holds: `one_line` in `src/formats.rs`.
const FORMAT_TITLE_MOST = 40;
const FORMAT_ABOUT_MOST = 200;

// What a section holds (#2011): one line of text, as `one_line` asks, read whole — a field as high as its words, two rows
// at least, again when its width changes. Enter adds no line; one pasted or dropped on several lines is laid on one.
// `field-sizing: content` would do it alone, but an older WebKitGTK Kitokey runs on lacks it.
function aboutField() {
  const area = element("textarea");
  area.rows = 2;
  const flat = (text) => text.replace(/\s*[\r\n]+\s*/g, " ");
  const fit = () => {
    const holder = area.closest("dialog");
    if (!holder) return;
    // Shortened to be measured, it would let the dialog scroll back.
    const at = holder.scrollTop;
    area.style.height = "auto";
    area.style.height = `${area.scrollHeight + area.offsetHeight - area.clientHeight}px`;
    holder.scrollTop = at;
  };
  area.addEventListener("beforeinput", (event) => {
    if (/^insert(LineBreak|Paragraph)$/.test(event.inputType)) event.preventDefault();
  });
  area.addEventListener("input", () => {
    if (/[\r\n]/.test(area.value)) {
      const caret = flat(area.value.slice(0, area.selectionEnd)).length;
      area.value = flat(area.value);
      area.setSelectionRange(caret, caret);
    }
    fit();
  });
  new ResizeObserver(() => requestAnimationFrame(fit)).observe(area);
  return area;
}

// A format's thumbnail (D218, accepted with the decider's thumbnails): a reduced page drawn from its real structure —
// a title, each section's own title, grey bars for what it will hold. Decorative: its card is named by its words.
// The one thumbnail of every screen that shows a format.
function formatPage(format) {
  const page = element("span", "format-page");
  page.setAttribute("aria-hidden", "true");
  page.append(element("span", "format-page-bar title"));
  for (const section of format.sections) {
    page.append(element("span", "format-page-section", section.title), element("span", "format-page-bar"), element("span", "format-page-bar short"));
  }
  return page;
}

// The formats the shell last offered: Settings drawn again (a setting changed) draws them at once, then the shell's
// answer, so the page never shrinks under its scroll for a moment and loses its place (#944, D101).
let formatsLastOffered = null;

// The section, drawn at once — empty the first time — and filled once the shell answers: a Settings page never waits for it.
function formatsSection(words, locked) {
  const section = element("section", "card group formats");
  section.id = "formats";
  const title = element("h2", "", words.formats_title);
  title.id = "formats-title";
  section.setAttribute("aria-labelledby", title.id);
  const body = element("div", "formats-body");
  // A refusal no field names, or a change not written: said here, until the next change.
  const wrong = element("p", "note warn");
  wrong.id = "formats-wrong";
  wrong.setAttribute("role", "status");
  wrong.hidden = true;
  section.append(title, element("p", "says", words.formats_intro), body, wrong);
  const said = (sentence) => {
    wrong.textContent = sentence ?? "";
    wrong.hidden = !sentence;
  };
  // A change asked: its answer, the list drawn again from it; a refusal returned to its asker when it names a field.
  const change = async (asked) => {
    said(null);
    let answer;
    try {
      answer = await window.__TAURI__.core.invoke("format_changed", { change: asked });
    } catch (why) {
      said(fill(words.not_saved, why));
      return null;
    }
    draw(answer.formats);
    return answer;
  };
  // The formats as the shell last told them: the delete's question reads which comes next.
  let formatsNow = [];
  // Where the focus goes once a change redrew the control it was on: its card's ⋯, or the tile.
  let focusAfter = null;
  const refocus = () => {
    const at = document.activeElement;
    if (focusAfter && (!at || at === document.body || !at.isConnected)) document.getElementById(focusAfter)?.focus();
    focusAfter = null;
  };
  // A change from the list: the focus, once it is drawn again, where the person goes on.
  const changed = (asked, after) => {
    focusAfter = after;
    return change(asked);
  };
  const draw = (formats) => {
    formatsNow = formatsLastOffered = formats;
    const name = (format) => formatSaid(words, format);
    const shown = formats.filter((format) => format.shown);
    const group = (key, heading, cards) => {
      const box = element("div", "formats-group");
      box.dataset.group = key;
      const named = element("h3", "", heading);
      named.id = `formats-${key}-title`;
      // The cards wrap (D218 7b's cards, never a sideways track: #868); the list named by its group.
      const track = element("ul", "format-track");
      track.setAttribute("aria-labelledby", named.id);
      track.append(...cards);
      box.append(named, track);
      return box;
    };
    const card = (format) => {
      const own = format.name !== null;
      const structure = format.structure;
      const item = element("li", "format-card");
      item.dataset.structure = structure;
      const actions = [];
      if (own) actions.push([`format-edit-${structure}`, words.format_actions[0], () => editor(format)]);
      if (!format.default) actions.push([`format-default-${structure}`, words.format_actions[1], () => changed({ change: "default", structure }, `format-more-${structure}`)]);
      actions.push([`format-duplicate-${structure}`, words.format_actions[2], () => duplicate(format)]);
      if (own) actions.push([`format-delete-${structure}`, words.format_actions[3], () => remove(format), true]);
      else if (!format.default) actions.push([`format-hide-${structure}`, words.format_actions[4], () => changed({ change: "hidden", structure, hidden: true }, `format-show-${structure}`)]);
      const row = element("div", "format-row");
      row.append(element("span", "format-name", name(format)),
        moreActions(actions, words, { id: `format-more-${structure}`, menuId: `format-menu-${structure}`, name: fill(words.format_more, name(format)) }));
      item.append(formatPage(format), row);
      if (format.default) item.append(chip(words.engine_default, "accent format-default"));
      return item;
    };
    const fresh = element("li", "format-card new");
    const make = element("button", "format-new");
    make.type = "button";
    make.id = "format-new";
    make.disabled = locked;
    make.append(icon("plus"), element("span", "", words.format_new));
    if (!formats.some((format) => format.name !== null)) make.append(element("small", "", words.format_new_says));
    // A new format starts from Standard's sections, as the board's tile says.
    make.addEventListener("click", () => editor(null, formats.find((format) => format.structure === "general")));
    fresh.append(make);
    const parts = [
      group("own", words.formats_groups[0], [...shown.filter((format) => format.name !== null).map(card), fresh]),
      group("built", words.formats_groups[1], shown.filter((format) => format.name === null).map(card)),
    ];
    const hidden = formats.filter((format) => !format.shown);
    if (hidden.length) {
      const line = element("p", "formats-hidden says", words.formats_hidden);
      line.id = "formats-hidden";
      for (const format of hidden) {
        const show = element("button", "button secondary small", fill(words.format_show, name(format)));
        show.type = "button";
        show.id = `format-show-${format.structure}`;
        show.addEventListener("click", () => changed({ change: "hidden", structure: format.structure, hidden: false }, `format-more-${format.structure}`));
        line.append(" ", show);
      }
      parts.push(line);
    }
    body.replaceChildren(...parts);
    refocus();
  };
  const duplicate = async (format) => {
    // « {} copy », the format's name cut so that the whole holds the name's limit.
    const named = [...formatSaid(words, format)];
    const over = [...fill(words.format_copy, named.join(""))].length - FORMAT_NAME_MOST;
    const copy = fill(words.format_copy, named.slice(0, named.length - Math.max(0, over)).join(""));
    const answer = await changed({ change: "duplicated", of: format.structure, name: copy }, `format-more-${format.structure}`);
    if (answer?.refused) said(answer.refused.refused === "name_taken" ? fill(words.format_refused_taken, copy) : words.format_refused_other);
  };
  const remove = async (format) => {
    const named = formatSaid(words, format);
    // The default deleted, the shell makes the first format offered the default: said before it is done.
    const next = format.default ? formatsNow.find((other) => other.shown && other.structure !== format.structure) : null;
    const yes = await ask({
      title: fill(words.format_delete[0], named),
      says: next ? `${words.format_delete[1]} ${fill(words.format_delete_default, formatSaid(words, next))}` : words.format_delete[1],
      cancel: words.send_cancel,
      confirm: words.format_delete[2],
      destructive: true,
    });
    if (!yes) return;
    const answer = await changed({ change: "deleted", structure: format.structure }, "format-new");
    if (answer?.refused) said(words.format_refused_other);
  };
  // The editor: one of the person's own, or a new one from `from`'s sections. Its answer drawn, the focus on the card.
  const editor = (format, from = format) =>
    formatEditor(words, format, from, async (asked) => {
      const answer = await change(asked);
      if (answer && !answer.refused) focusAfter = `format-more-${answer.structure}`;
      return answer;
    }, refocus);
  if (formatsLastOffered) draw(formatsLastOffered);
  // The shell's answer the same as the list drawn: nothing drawn anew. Settings drawn again had just put the page back
  // where it was; the section redrawn under it moved it again (#944, D101).
  window.__TAURI__.core.invoke("formats_offered").then(
    (formats) => JSON.stringify(formats) !== JSON.stringify(formatsNow) && draw(formats),
    (why) => said(fill(words.formats_not_read, why)),
  );
  return section;
}

// The editor (D201 board 2): a name; one to six sections, each a title and what it holds, moved by ↑ ↓ (never by
// dragging alone, WCAG 2.5.7); « This section holds the actions », one radio group across them, none checked allowed;
// the note on judging a person, always shown, never a refusal (#1309's follow-up). `format`: one of the person's own,
// or null for a new one from `from`'s sections. `asked(change)` answers as `format_changed` does; a refusal is said
// under its field (board 3), tied by aria-describedby, the focus on the first refused, nothing typed cleared.
function formatEditor(words, format, from, asked, closed) {
  const dialog = element("dialog", "dialog format-editor");
  const heading = element("h2", "", format ? words.format_edit_title : words.format_new);
  heading.id = "format-editor-title";
  dialog.setAttribute("aria-labelledby", heading.id);
  // A field and the refusal under it, hidden until said.
  const refusal = (id) => {
    const said = element("p", "format-refused", "");
    said.id = id;
    said.hidden = true;
    return said;
  };
  const nameField = element("label", "field");
  const name = element("input");
  name.type = "text";
  name.id = "format-name";
  name.value = format ? format.name : "";
  const nameRefused = refusal("format-name-refused");
  nameField.append(element("span", "name", words.format_fields[0]), name);
  const sectionsBox = element("fieldset", "format-sections");
  const legend = element("legend", "name", words.format_fields[1]);
  const list = element("ol", "format-section-list");
  const add = element("button", "button secondary format-add");
  add.type = "button";
  add.id = "format-add";
  sectionsBox.append(legend, list, add);
  // What is typed, read back from the fields before each redraw: a move or a removal keeps it.
  let rows = (from?.sections ?? []).map((section) => ({ ...section }));
  let actions = from?.actions ?? null;
  const read = () => {
    rows = rows.map((_, at) => ({ title: document.getElementById(`format-title-${at}`).value, about: document.getElementById(`format-about-${at}`).value }));
    const checked = list.querySelector("input[type=radio]:checked");
    actions = checked ? Number(checked.value) : null;
  };
  const drawRows = (focus) => {
    list.replaceChildren(...rows.map((row, at) => {
      const item = element("li", "format-section");
      const place = at + 1;
      const fields = element("div", "format-section-fields");
      const field = (key, label, value) => {
        const input = key === "about" ? aboutField() : element("input");
        if (key === "title") input.type = "text";
        input.id = `format-${key}-${at}`;
        input.value = value;
        input.setAttribute("aria-label", fill(label, place));
        return input;
      };
      const holds = element("label", "format-holds");
      const radio = element("input");
      radio.type = "radio";
      radio.name = "format-actions";
      radio.value = String(at);
      radio.checked = actions === at;
      holds.append(radio, element("span", "", words.format_holds_actions));
      fields.append(field("title", words.format_section_fields[0], row.title), field("about", words.format_section_fields[1], row.about), holds, refusal(`format-section-refused-${at}`));
      const tools = element("div", "format-section-tools");
      const [up, down, gone] = [["chevron-up", "up", -1], ["chevron-down", "down", 1], ["x", "remove", 0]].map(([glyph, key, by], which) => {
        const button = iconButton(glyph, fill(words.format_section_moves[which], place), `format-${key}-${at}`);
        button.addEventListener("click", () => {
          read();
          if (by) {
            [rows[at], rows[at + by]] = [rows[at + by], rows[at]];
            if (actions === at || actions === at + by) actions = actions === at ? at + by : at;
            drawRows(`format-${key}-${at + by}`);
          } else {
            rows.splice(at, 1);
            actions = actions === at ? null : actions > at ? actions - 1 : actions;
            drawRows(rows.length ? `format-title-${Math.min(at, rows.length - 1)}` : "format-add");
          }
        });
        return [button, tipped(button, fill(words.format_section_moves[which], place))];
      });
      up[0].disabled = at === 0;
      down[0].disabled = at === rows.length - 1;
      gone[0].disabled = rows.length === 1;
      tools.append(up[1], down[1], gone[1]);
      item.append(element("span", "format-section-place", String(place)), fields, tools);
      return item;
    }));
    add.textContent = fill(words.format_add, rows.length, FORMAT_SECTIONS_MOST);
    add.hidden = rows.length >= FORMAT_SECTIONS_MOST;
    // A move keeps the focus on its button, at the section's new place; one disabled there, the title instead.
    const target = document.getElementById(focus);
    (target && !target.disabled ? target : document.getElementById(focus?.replace(/^format-(up|down)-/, "format-title-")))?.focus();
  };
  add.addEventListener("click", () => {
    read();
    rows.push({ title: "", about: "" });
    drawRows(`format-title-${rows.length - 1}`);
  });
  const judging = element("div", "banner info");
  judging.id = "format-judging";
  judging.append(icon("info"), element("p", "", words.format_judging));
  const wrong = element("p", "note warn");
  wrong.id = "format-wrong";
  wrong.setAttribute("role", "status");
  wrong.hidden = true;
  const close = () => {
    // Closed, a dialog shown by showModal gives the focus back to what had it (HTML's dialog close steps).
    dialog.close();
    dialog.remove();
    closed();
  };
  const cancel = element("button", "button secondary", words.send_cancel);
  cancel.type = "button";
  cancel.id = "format-cancel";
  cancel.addEventListener("click", close);
  const save = element("button", "button primary", words.format_save);
  save.type = "button";
  save.id = "format-save";
  // Said under its field: the field marked, described by it, the first refused focused.
  const refuse = (field, said, sentence) => {
    said.textContent = sentence;
    said.hidden = false;
    for (const input of [field].flat()) {
      input.setAttribute("aria-invalid", "true");
      input.setAttribute("aria-describedby", said.id);
    }
    [field].flat()[0].focus();
  };
  save.addEventListener("click", async () => {
    read();
    for (const said of dialog.querySelectorAll(".format-refused")) said.hidden = true;
    for (const field of dialog.querySelectorAll("[aria-invalid]")) {
      field.removeAttribute("aria-invalid");
      field.removeAttribute("aria-describedby");
    }
    wrong.hidden = true;
    const typed = name.value;
    const sections = rows.map((row) => ({ ...row }));
    const steps = format
      ? [typed !== format.name && { change: "renamed", structure: format.structure, name: typed }, { change: "changed", structure: format.structure, sections, actions }]
      : [{ change: "made", name: typed, sections, actions }];
    save.disabled = cancel.disabled = true;
    for (const step of steps.filter(Boolean)) {
      const answer = await asked(step);
      if (answer?.refused) {
        save.disabled = cancel.disabled = false;
        const why = answer.refused;
        if (why.refused === "name") return refuse(name, nameRefused, words.format_refused_name);
        if (why.refused === "name_taken") return refuse(name, nameRefused, fill(words.format_refused_taken, typed));
        if (why.refused === "section") {
          // The field out of its limits alone is marked (WCAG 3.3.1), as `formats.rs` checks it: a title of 40
          // characters trimmed, what it holds of 200, each on one line, neither empty. Both within them, the
          // title is the one another section already holds.
          const at = why.at;
          const [title, about] = ["title", "about"].map((key) => document.getElementById(`format-${key}-${at}`));
          const outside = (text, most) => !text.trim() || /[\n\r]/.test(text) || [...text].length > most;
          const marked = [outside(title.value.trim(), FORMAT_TITLE_MOST) && title, outside(about.value, FORMAT_ABOUT_MOST) && about].filter(Boolean);
          return refuse(marked.length ? marked : title, document.getElementById(`format-section-refused-${at}`),
            fill(words.format_refused_section, at + 1));
        }
        wrong.textContent = words.format_refused_other;
        wrong.hidden = false;
        return;
      }
      if (!answer) {
        // Not written: said in the section under the dialog; the dialog stays, what was typed kept.
        save.disabled = cancel.disabled = false;
        wrong.textContent = document.getElementById("formats-wrong")?.textContent ?? "";
        wrong.hidden = !wrong.textContent;
        return;
      }
      if (format && step.change === "renamed") format = { ...format, name: typed };
    }
    close();
  });
  const buttons = element("div", "actions");
  buttons.append(cancel, save);
  dialog.append(heading, nameField, nameRefused, sectionsBox, judging, wrong, buttons);
  dialog.addEventListener("cancel", (event) => {
    event.preventDefault();
    if (!save.disabled) close();
  });
  document.body.append(dialog);
  drawRows(null);
  roundTheDialog(dialog);
  dialog.showModal();
  name.focus();
}
