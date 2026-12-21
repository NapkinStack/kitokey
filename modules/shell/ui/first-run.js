// D227: the first run, D218's accepted screens 5, 6 and 7. (1) The promise: everything stays on this computer, the
// engines asked for at once (`model_fetch`) and how far they came, recording already possible; « Continue » alone.
// (2) The sound: the microphone and the call's sound, each « Heard » once its meter moved — the meters Settings'
// « Check the sound » reads (`sound_check_*`), listened to only while the screen shows —; both heard, the check is
// done with no button pressed; one silent, said by name, the person let go on. Back, Skip, Continue. (3) The window,
// ready (`firstRunEnded`, the empty pane). No screen asks a question: the engines, confidentiality, sharing and what
// follows a recording stay Settings'. Settings' « Run setup again » opens it again (`#/welcome/again`).
// It uses the window's own `element`, `fill`, `icon`, `size`, `emptyPicture`, `levelTrack`, `paintLevel`, `testSound`
// and `firstRunEnded` (window.js).

// Where the user is among the screens, as D218 draws it: three dots over the actions, « Step 1 of 3 » to a screen reader.
function firstSteps(words, at) {
  const steps = element("span", "first-steps");
  steps.id = "first-steps";
  steps.setAttribute("role", "img");
  steps.setAttribute("aria-label", fill(words.first_step, at));
  steps.append(...[1, 2, 3].map((step) => element("i", step <= at ? "on" : "")));
  return steps;
}

// The ready screen's picture (D126 3c), drawn by the window's empty pane: the recording bar into a summary, in the
// tokens alone, so both themes follow; decorative, hidden from a screen reader; its motion over within 5 s (WCAG 2.2
// SC 2.2.2), none under reduced motion (window.css). Screen (1)'s is the empty pane's « Direction 1 » (`emptyPicture`,
// D163, D228).
function firstPicture() {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("class", "illus");
  svg.setAttribute("viewBox", "0 0 320 128");
  svg.setAttribute("aria-hidden", "true");
  svg.dataset.step = 3;
  svg.innerHTML = `<rect class="doc" x="12" y="44" width="184" height="40" rx="20"/>
    <circle class="dot" cx="34" cy="64" r="6" fill="var(--color-record)"/>
    <path d="M52 58q8-7 16 0t16 0 16 0 16 0 16 0" fill="none" stroke="var(--color-voice-you)" stroke-width="3" stroke-linecap="round"/>
    <path d="M52 71q8 7 16 0t16 0 16 0 16 0 16 0" fill="none" stroke="var(--color-voice-others)" stroke-width="3" stroke-linecap="round"/>
    <rect x="160" y="52" width="24" height="24" rx="7" fill="var(--color-sunken)" stroke="var(--color-divider)"/><rect x="167" y="59" width="10" height="10" rx="2" fill="var(--color-text)"/>
    <line x1="206" y1="64" x2="226" y2="64" stroke="var(--color-edge)" stroke-width="3" stroke-linecap="round" stroke-dasharray="0 8"/>
    <rect class="doc" x="236" y="24" width="72" height="84" rx="12"/>
    <line class="ln" x1="252" y1="46" x2="292" y2="46"/><line class="ln" x1="252" y1="60" x2="284" y2="60"/><line class="ln" x1="252" y1="74" x2="292" y2="74"/>
    <line x1="252" y1="90" x2="266" y2="90" stroke="var(--color-voice-you)" stroke-width="4" stroke-linecap="round"/><line x1="274" y1="90" x2="288" y2="90" stroke="var(--color-voice-others)" stroke-width="4" stroke-linecap="round"/>
    <circle cx="304" cy="26" r="12" fill="var(--color-accent)"/>`;
  // The window's own glyph (`icon`), placed and coloured as v5 places its sprite's.
  const glyph = icon("check");
  for (const [key, value] of Object.entries({ x: 296, y: 18, width: 16, height: 16 })) glyph.setAttribute(key, value);
  glyph.style.cssText = "width: 16px; height: 16px; stroke: var(--color-on-accent); stroke-width: 2";
  svg.append(glyph);
  return svg;
}

function firstButton(id, className, text, act) {
  const one = element("button", className, text);
  one.type = "button";
  one.id = id;
  one.addEventListener("click", act);
  return one;
}

// How far the engines came, read from the shell while a screen of the first run shows (`makings`): screen (1)'s
// progress and its sizes, screen (2)'s chip. Come whole, said whole.
function firstFetching(words) {
  const { invoke } = window.__TAURI__.core;
  let last = null;
  const poll = setInterval(async () => {
    if (!document.querySelector("#welcome > .first-run")) return clearInterval(poll);
    const read = await invoke("makings").catch(() => null);
    if (!read) return;
    if (read.model_fetching) last = read.model_fetching;
    const fetching = read.model_fetching ?? (last && { held: last.bytes, bytes: last.bytes });
    if (!fetching) return;
    const { held, bytes } = fetching;
    const share = Math.min(100, Math.floor((100 * held) / Math.max(bytes, 1)));
    const bar = document.getElementById("first-progress");
    if (bar) {
      bar.setAttribute("aria-valuenow", String(share));
      bar.firstChild.style.width = `${share}%`;
      const said = document.getElementById("first-progress-said");
      said.textContent = fill(words.first_got, size(held, words), size(bytes, words));
      bar.setAttribute("aria-valuetext", said.textContent);
    }
    const chip = document.getElementById("first-engines");
    if (chip) {
      chip.textContent = fill(words.first_engines, share);
      chip.hidden = false;
    }
  }, 250);
}

// Screen (1). Drawn once; « Back » from (2) puts it back as it was, its focus on its heading.
async function showFirstRun(words) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const offered = await invoke("models_offered", { name: null }).catch(() => null);
  const fetching = offered?.auto_hearing.state === "download";
  const made = element("section", "card welcome first-run");
  made.id = "first-promise";
  const heading = element("h1", "", words.first_title);
  heading.id = "welcome-heading";
  heading.tabIndex = -1;
  made.append(emptyPicture(), heading, element("p", "says", words.first_lead));
  // The engines coming, and that recording does not wait for them.
  const getting = element("div", "progress");
  getting.setAttribute("role", "group");
  getting.setAttribute("aria-labelledby", "first-getting");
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
  getting.append(task, bar, record);
  getting.hidden = !fetching;
  const actions = element("div", "welcome-actions");
  actions.append(firstButton("first-next", "button primary", words.first_next, () => showFirstSound(words, () => {
    page.replaceChildren(made);
    heading.focus();
  })));
  made.append(getting, firstSteps(words, 1), actions);
  page.replaceChildren(made);
  heading.focus();
  // What « Auto » needs to hear, asked for at once: what Settings would fetch (`model_fetch`, D221).
  if (fetching) {
    invoke("model_fetch").catch(() => {});
    firstFetching(words);
  }
}

// Screen (2): the sound checked while the engines come. `back` draws screen (1) again.
function showFirstSound(words, back) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const made = element("section", "card welcome first-run");
  made.id = "first-sound";
  const chip = element("span", "chip accent", "");
  chip.id = "first-engines";
  chip.hidden = true;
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
  // The test sound, Settings' own (D88): never while a call holds a microphone, it would go into the call.
  const play = firstButton("first-play", "button secondary small", words.check_play, async () => {
    play.disabled = true;
    const { marked } = await invoke("sound_check_mark").catch(() => ({ marked: false }));
    if (marked) await testSound();
    play.disabled = false;
  });
  play.disabled = true;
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
    play.disabled = held || listened.ended;
    const missing = [near, far].filter((line) => line.row.dataset.heard !== "true");
    made.dataset.checked = String(missing.length === 0);
    const gone = far.row.dataset.heard === "true" && !play.hidden;
    // The test sound pressed, then hidden: its focus goes to « Continue », never to the body (WCAG 2.4.3, ines's F1).
    const focused = gone && (document.activeElement === play || document.activeElement === document.body);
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
