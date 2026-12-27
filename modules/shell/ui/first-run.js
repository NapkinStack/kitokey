// D227: the first run, D218's accepted screens 5, 6 and 7. (1) The promise: the meetings stay on this computer,
// recording already possible; « Download (x GB) » asks for the default models (`first_fetch`, D221), nothing before it,
// then becomes « Continue » where it is, how far they came shown; « Skip » goes on without them.
// (2) The sound: the microphone and the call's sound, each « Heard » once its meter moved — the meters Settings'
// « Check the sound » reads (`sound_check_*`), listened to only while the screen shows —; both heard, the check is
// done with no button pressed; one silent, said by name, the person let go on. Back, Skip, Continue. (3) The window,
// ready (`firstRunEnded`, the empty pane). No screen asks a question: the engines, confidentiality, sharing and what
// follows a recording stay Settings'. Settings' « Run setup again » opens it again (`#/welcome/again`).
// It uses the window's own `element`, `fill`, `icon`, `size`, `emptyPicture`, `levelTrack`, `paintLevel`, `testSound`,
// `waiting` and `firstRunEnded` (window.js).

// « Later » pressed on the page before the Mac's trial (ui/window/store.js, D139): nothing records until it is started or
// Kitokey bought, and screen (1) does not say it does.
let offerPut = false;

// Where the user is among the screens, as D218 draws it: three dots over the actions, the
// current one filled, « Step 1 of 3 » to a screen reader.
function firstSteps(words, at) {
  const steps = element("span", "first-steps");
  steps.id = "first-steps";
  steps.setAttribute("role", "img");
  steps.setAttribute("aria-label", fill(words.first_step, at));
  steps.append(...[1, 2, 3].map((step) => element("i", step === at ? "on" : "")));
  return steps;
}

function firstButton(id, className, text, act) {
  const one = element("button", className, text);
  one.type = "button";
  one.id = id;
  one.addEventListener("click", act);
  return one;
}

// How far several files came as one total: what is no longer missing, and what came of the one being fetched. The
// sidebar's line counts so too (D222).
function cameOf(total, missing, coming) {
  const held = Math.min(total, Math.max(0, total - missing + (coming?.held ?? 0)));
  return { held, share: Math.floor((100 * held) / Math.max(total, 1)) };
}

// How far the engines came, of `total` bytes, read from the shell while a screen of the first run shows (`makings`):
// screen (1)'s progress and its sizes, screen (2)'s chip. `firstShare` is the last share read, null while nothing comes.
let firstShare = null;
function firstFetching(words, total) {
  firstShare = 0;
  const { invoke } = window.__TAURI__.core;
  const poll = setInterval(async () => {
    if (!document.querySelector("#welcome > .first-run")) return clearInterval(poll);
    const read = await invoke("makings").catch(() => null);
    if (!read) return;
    const { held, share } = cameOf(total, read.first_bytes, read.model_fetching);
    firstShare = share;
    const bar = document.getElementById("first-progress");
    if (bar) {
      bar.setAttribute("aria-valuenow", String(share));
      bar.firstChild.style.width = `${share}%`;
      const said = document.getElementById("first-progress-said");
      said.textContent = fill(words.first_got, size(held, words), size(total, words));
      bar.setAttribute("aria-valuetext", said.textContent);
    }
    const chip = document.getElementById("first-engines");
    if (chip) chip.textContent = fill(words.first_engines, share);
  }, 250);
}

// Screen (1). Drawn once; « Back » from (2) puts it back as it was, its focus on its heading.
async function showFirstRun(words) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const read = await invoke("makings").catch(() => null);
  const missing = read?.first_bytes ?? 0;
  firstShare = null;
  const made = element("section", "first-run");
  made.id = "first-promise";
  const heading = element("h1", "", words.first_title);
  heading.id = "welcome-heading";
  heading.tabIndex = -1;
  made.append(emptyPicture(), heading, element("p", "says", words.first_lead));
  // That recording does not wait for the engines; and, once they are asked for, how far they came.
  const getting = element("div", "progress");
  const task = element("div", "task");
  const label = element("b", "", words.first_getting);
  label.id = "first-getting";
  const said = element("span", "left", "");
  said.id = "first-progress-said";
  task.append(icon("download"), label, said);
  const bar = element("div", "first-progress");
  bar.id = "first-progress";
  bar.setAttribute("role", "progressbar");
  bar.setAttribute("aria-labelledby", label.id);
  bar.setAttribute("aria-valuemin", "0");
  bar.setAttribute("aria-valuemax", "100");
  bar.append(element("i"));
  const record = element("p", "says", words.first_can_record);
  record.id = "first-can-record";
  record.hidden = offerPut;
  getting.append(record);
  getting.hidden = missing === 0;
  const on = () => showFirstSound(words, () => {
    page.replaceChildren(made);
    heading.focus();
  });
  let asking = missing > 0 && !read.model_fetching;
  // The button changed under the focus is said by a status (WCAG 4.1.3): a new name alone may not be.
  const told = element("span", "unseen", "");
  told.setAttribute("role", "status");
  const skip = firstButton("first-skip", "button secondary", words.first_skip, on);
  const next = firstButton("first-next", "button primary", words.first_next, (event) => {
    // The second click of a double click on « Download » is not « Continue ».
    if (!asking) return event.detail > 1 ? null : on();
    asking = false;
    skip.remove();
    next.textContent = words.first_next;
    told.textContent = `${words.first_getting} · ${words.first_next}`;
    invoke("first_fetch").catch(() => {});
    coming();
  });
  // Held down, Enter repeats: « Download » and « Continue » would be one press.
  next.addEventListener("keydown", (event) => {
    if (event.repeat && event.key === "Enter") event.preventDefault();
  });
  const coming = () => {
    getting.setAttribute("role", "group");
    getting.setAttribute("aria-labelledby", label.id);
    getting.prepend(task, bar);
    firstFetching(words, missing);
  };
  const actions = element("div", "welcome-actions");
  actions.append(next);
  if (asking) {
    next.textContent = fill(words.first_download, size(missing, words));
    actions.prepend(skip);
  }
  made.append(getting, firstSteps(words, 1), actions, told);
  page.replaceChildren(made);
  heading.focus();
  if (missing > 0 && !asking) coming();
}

// Screen (2): the sound checked while the engines come. `back` draws screen (1) again.
function showFirstSound(words, back) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const made = element("section", "first-run");
  made.id = "first-sound";
  // Drawn with the screen, never after: it would push « Continue » down under the click (#1818).
  const chip = element("span", "chip accent", fill(words.first_engines, firstShare ?? 0));
  chip.id = "first-engines";
  chip.hidden = firstShare === null;
  const heading = element("h1", "", words.first_sound_title);
  heading.id = "first-sound-heading";
  heading.tabIndex = -1;
  made.append(chip, heading, element("p", "says", words.first_sound_lead));
  // A line per side, as D218 draws it: its name, whose colour, its meter (Settings' own, `levelTrack`), « Heard ».
  const rows = element("div", "first-rows");
  // « Heard » shown is said by a screen reader (WCAG 4.1.3, ines's F2 on #1788): the meters change no text.
  rows.setAttribute("aria-live", "polite");
  const side = (glyph, name, who, kind) => {
    const row = element("div", "first-row");
    row.dataset.side = kind;
    row.dataset.heard = "false";
    const said = element("span", "name");
    said.append(element("b", "", name), element("span", "", who));
    const track = levelTrack("first-meter", name);
    const heard = element("span", "chip success", "");
    heard.append(icon("check"), element("span", "", words.first_heard));
    heard.hidden = true;
    row.append(icon(glyph), said, track, heard);
    rows.append(row);
    return { row, track, heard, name, at: 0 };
  };
  const near = side("mic", words.small_mic, words.first_mic_who, "near");
  const far = side("volume-2", words.first_call, words.first_call_who, "far");
  // The test sound, Settings' own (D88): never while a call holds a microphone, it would go into the call. Held back by
  // `waiting`, never `disabled`: the focus stays on it while it plays (WCAG 2.4.3).
  let playing = false;
  const play = firstButton("first-play", "button secondary small", words.check_play, async () => {
    playing = true;
    waiting(play, true);
    const { marked } = await invoke("sound_check_mark").catch(() => ({ marked: false }));
    if (marked) await testSound();
    playing = false;
    waiting(play, false);
  });
  waiting(play, true);
  far.row.append(play);
  const silent = element("p", "says first-silent", "");
  silent.id = "first-silent";
  silent.setAttribute("role", "status");
  silent.hidden = true;
  made.append(rows, silent);
  const ready = () => end(() => {
    firstRunEnded = true;
    location.hash = "#/";
  });
  const actions = element("div", "welcome-actions");
  actions.append(
    firstButton("first-back", "button ghost", words.first_back, () => end(back)),
    firstButton("first-skip", "button secondary", words.first_skip, ready),
    firstButton("first-next", "button primary", words.first_next, ready),
  );
  made.append(firstSteps(words, 2), actions);
  page.replaceChildren(made);
  heading.focus();
  // Listened to only while this screen shows: left by its buttons, by another page, or hidden, it stops.
  let poll = null;
  let open = true;
  const end = async (then) => {
    // Already ended (the window hidden meanwhile): what the button asks is done all the same.
    if (!open) return then?.();
    open = false;
    clearInterval(poll);
    window.removeEventListener("hashchange", left);
    document.removeEventListener("visibilitychange", hidden);
    await invoke("sound_check_close").catch(() => {});
    then?.();
  };
  const left = () => end();
  // Hidden, the sound is no longer listened to; shown again, the screen is drawn again and listens again — its
  // « shown » listened for at once, drawn only once the close is done, so the two never overlap (#1325's attest).
  const hidden = () => {
    if (document.visibilityState !== "hidden") return;
    const closing = end();
    const shown = async () => {
      if (document.visibilityState !== "visible") return;
      document.removeEventListener("visibilitychange", shown);
      await closing;
      if (page.contains(made)) showFirstSound(words, back);
    };
    document.addEventListener("visibilitychange", shown);
  };
  window.addEventListener("hashchange", left);
  document.addEventListener("visibilitychange", hidden);
  // A side is heard once its meter passes the floor of a quiet room; nothing heard on one after a while, it is said
  // by name, and « Continue » still goes on.
  const started = performance.now();
  const paint = ({ heard: listened, call: held }) => {
    for (const [index, line] of [[0, near], [1, far]]) {
      paintLevel(line.track, listened.levels[index]);
      if (listened.levels[index] > HEARD_FLOOR && line.row.dataset.heard !== "true") {
        line.row.dataset.heard = "true";
        line.heard.hidden = false;
      }
    }
    waiting(play, playing || held || listened.ended);
    const missing = [near, far].filter((line) => line.row.dataset.heard !== "true");
    made.dataset.checked = String(missing.length === 0);
    const gone = far.row.dataset.heard === "true" && !play.hidden;
    // The test sound pressed, then hidden: its focus goes to « Continue », never to the body (WCAG 2.4.3, ines's F1).
    const focused = gone && document.activeElement === play;
    play.hidden = far.row.dataset.heard === "true";
    if (focused) document.getElementById("first-next")?.focus();
    const quiet = missing.length > 0 && performance.now() - started > SILENT_AFTER;
    // Written when it changes alone: a status rewritten each 100 ms may be said again (ines's F3).
    const sentence = quiet ? fill(words.first_silent, missing.map((line) => line.name.toLocaleLowerCase(words.locale)).join(", ")) : silent.textContent;
    if (sentence !== silent.textContent) silent.textContent = sentence;
    silent.hidden = !quiet;
  };
  invoke("sound_check_open").catch(() => ({ opened: false })).then(({ opened }) => {
    // Left while it opened: what opened is closed now.
    if (!open) return opened && invoke("sound_check_close").catch(() => {});
    poll = setInterval(async () => {
      const now = await invoke("sound_check_now").catch(() => null);
      if (open && now?.open) paint(now);
    }, 100);
  });
}

// A meter's reading above which a side is heard: a quiet room's floor (2 %), under any voice; and how long a side
// stays unheard before it is said silent (8 s, time to say a few words and play the test sound).
const HEARD_FLOOR = 0.02;
const SILENT_AFTER = 8000;
