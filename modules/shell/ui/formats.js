// D130: Settings' « Formats » — the shapes a summary is written in, a person's own then the six built in, each a card
// drawn from its own sections (D218 7b), its actions under ⋯: made the default, duplicated, hidden, shown again, one's
// own deleted once asked (PDR-0008).
// Everything changes through `format_changed`, whose answer is drawn at once: « Refaire… » reads the same list, so it
// offers the result with no restart.
// Prior art: Granola, Fireflies, tl;dv and Jamie keep built-in templates apart from one's own, one the default, a
// template a few named sections with one instruction each (cycle 18, D130). Left out: importing and exporting a format.
// It uses the window's own `element`, `fill`, `chip`, `formatSaid`, `moreActions` and `ask` (window.js).

// The name's limit `src/formats.rs` checks (#1324): the page cuts a copy's name to fit.
const FORMAT_NAME_MOST = 40;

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
function formatsSection(words) {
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
  // A change asked: its answer, the list drawn again from it, returned to its asker.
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
  // Where the focus goes once a change redrew the control it was on: its card's ⋯, its « Afficher », or the first card.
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
      if (!format.default) actions.push([`format-default-${structure}`, words.format_actions[0], () => changed({ change: "default", structure }, `format-more-${structure}`)]);
      actions.push([`format-duplicate-${structure}`, words.format_actions[1], () => duplicate(format)]);
      if (own) actions.push([`format-delete-${structure}`, words.format_actions[2], () => remove(format), true]);
      else if (!format.default) actions.push([`format-hide-${structure}`, words.format_actions[3], () => changed({ change: "hidden", structure, hidden: true }, `format-show-${structure}`)]);
      const row = element("div", "format-row");
      row.append(element("span", "format-name", name(format)),
        moreActions(actions, words, { id: `format-more-${structure}`, menuId: `format-menu-${structure}`, name: fill(words.format_more, name(format)) }));
      item.append(formatPage(format), row);
      if (format.default) item.append(chip(words.engine_default, "accent format-default"));
      return item;
    };
    const own = shown.filter((format) => format.name !== null);
    const parts = [
      ...(own.length ? [group("own", words.formats_groups[0], own.map(card))] : []),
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
    const first = formatsNow.find((other) => other.shown && other.structure !== format.structure);
    const answer = await changed({ change: "deleted", structure: format.structure }, first && `format-more-${first.structure}`);
    if (answer?.refused) said(words.format_refused_other);
  };
  if (formatsLastOffered) draw(formatsLastOffered);
  // The shell's answer the same as the list drawn: nothing drawn anew. Settings drawn again had just put the page back
  // where it was; the section redrawn under it moved it again (#944, D101).
  window.__TAURI__.core.invoke("formats_offered").then(
    (formats) => JSON.stringify(formats) !== JSON.stringify(formatsNow) && draw(formats),
    (why) => said(fill(words.formats_not_read, why)),
  );
  return section;
}
