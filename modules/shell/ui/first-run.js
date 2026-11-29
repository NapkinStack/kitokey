// D126: the first run, its screens (1) and (2) (mock-up v5's screens 1 and 1b, criterion 1 as #1280 amended it).
// (1) Who writes the summaries, as three cards by kind of engine (`engines.js`, scope "first"), « Auto » checked;
// what « Auto » needs to hear downloads at once, while the user reads — what needs an install (Ollama) is only said.
// « Je choisirai plus tard » keeps « Auto » and writes nothing. (2) The sound checked while it downloads: the two
// meters Settings' « Vérifier le son » reads (`sound_check_*`), listened to only while the screen shows, and under
// them how far the download came, its size and the time left; « Ça marche » ends on the ready screen (CU).
// « Refaire la configuration » keeps the assistant before it (`showWelcome`, D58) until D122b.
// It uses the window's own `element`, `fill`, `icon`, `size`, `length`, `levelTrack`, `paintLevel` and
// `firstRunEnded`, and Settings' `focusMinutes` (window.js).

// Where the user is among the screens, as v5 draws it: three marks, a screen reader told « Étape 1 sur 3 ».
function firstSteps(words, at) {
  const steps = element("span", "first-steps");
  steps.id = "first-steps";
  steps.setAttribute("role", "img");
  steps.setAttribute("aria-label", fill(words.first_step, at));
  steps.append(...[1, 2, 3].map((step) => element("i", step <= at ? "on" : "")));
  return steps;
}

// Each screen's picture, mock-up v5's illus(step): the app's own parts — the two voices into a page, the two meters and
// the download, the recording bar into a summary — in its tokens alone, so both themes follow. Decorative: hidden
// from a screen reader. Its motion is over within 5 s (WCAG 2.2 SC 2.2.2; v5's meters and dot looped forever), and
// none under reduced motion (window.css). Screen (3)'s is drawn by the window's empty pane.
function firstPicture(step, words) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("class", "illus");
  svg.setAttribute("viewBox", "0 0 320 128");
  svg.setAttribute("aria-hidden", "true");
  svg.dataset.step = step;
  const tint = (v) => `fill:color-mix(in srgb, var(${v}) 16%, transparent)`;
  const doc = `<rect class="doc" x="236" y="24" width="72" height="84" rx="12"/>
    <line class="ln" x1="252" y1="46" x2="292" y2="46"/><line class="ln" x1="252" y1="60" x2="284" y2="60"/><line class="ln" x1="252" y1="74" x2="292" y2="74"/>
    <line x1="252" y1="90" x2="266" y2="90" stroke="var(--color-voice-you)" stroke-width="4" stroke-linecap="round"/><line x1="274" y1="90" x2="288" y2="90" stroke="var(--color-voice-others)" stroke-width="4" stroke-linecap="round"/>
    <circle cx="304" cy="26" r="12" fill="var(--color-accent)"/>`;
  const glyphs = [];
  if (step === 1) {
    svg.innerHTML = `<text class="lbl you" x="12" y="24" fill="var(--color-voice-you)"></text><text class="lbl others" x="12" y="120" fill="var(--color-voice-others)"></text>
      <path class="w" stroke="var(--color-voice-you)" d="M12 44 C40 28 68 28 96 44 S152 60 180 50 S220 44 236 54"/>
      <path class="w o" stroke="var(--color-voice-others)" d="M12 86 C40 102 68 102 96 86 S152 70 180 80 S220 84 236 76"/>${doc}`;
    svg.querySelector(".you").textContent = words.here;
    svg.querySelector(".others").textContent = words.remote;
    glyphs.push(["sparkles", 296, 18, 16, "--color-on-accent", 2]);
  }
  if (step === 2) {
    const bars = (y, v, hs) => hs.map((h, i) => `<rect class="bar" style="animation-delay:${((i * 0.13) % 0.9).toFixed(2)}s" x="${66 + i * 12}" y="${y - h / 2}" width="5" height="${h}" rx="2.5" fill="var(${v})"/>`).join("");
    svg.innerHTML = `<circle cx="34" cy="42" r="18" class="tint" style="${tint("--color-voice-you")}"/>${bars(42, "--color-voice-you", [10, 18, 26, 14, 22, 30, 16, 24, 12, 20, 28, 14])}
      <circle cx="34" cy="88" r="18" class="tint" style="${tint("--color-voice-others")}"/>${bars(88, "--color-voice-others", [16, 24, 12, 28, 18, 10, 22, 30, 14, 20, 12, 24])}
      <circle cx="268" cy="64" r="28" fill="none" stroke="var(--color-sunken)" stroke-width="5"/><circle class="ring" cx="268" cy="64" r="28"/>
      <path d="M268 53v20M260 66l8 8 8-8" fill="none" stroke="var(--color-accent)" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>`;
    glyphs.push(["mic", 24, 32, 20, "--color-voice-you", 1.75], ["volume-2", 24, 78, 20, "--color-voice-others", 1.75]);
  }
  if (step === 3) {
    svg.innerHTML = `<rect class="doc" x="12" y="44" width="184" height="40" rx="20"/>
      <circle class="dot" cx="34" cy="64" r="6" fill="var(--color-record)"/>
      <path d="M52 58q8-7 16 0t16 0 16 0 16 0 16 0" fill="none" stroke="var(--color-voice-you)" stroke-width="3" stroke-linecap="round"/>
      <path d="M52 71q8 7 16 0t16 0 16 0 16 0 16 0" fill="none" stroke="var(--color-voice-others)" stroke-width="3" stroke-linecap="round"/>
      <rect x="160" y="52" width="24" height="24" rx="7" fill="var(--color-sunken)" stroke="var(--color-divider)"/><rect x="167" y="59" width="10" height="10" rx="2" fill="var(--color-text)"/>
      <line x1="206" y1="64" x2="226" y2="64" stroke="var(--color-edge)" stroke-width="3" stroke-linecap="round" stroke-dasharray="0 8"/>${doc}`;
    glyphs.push(["check", 296, 18, 16, "--color-on-accent", 2]);
  }
  // The window's own glyphs (`icon`), placed and coloured as v5 places its sprite's.
  for (const [name, x, y, side, colour, width] of glyphs) {
    const glyph = icon(name);
    for (const [key, value] of Object.entries({ x, y, width: side, height: side })) glyph.setAttribute(key, value);
    glyph.style.cssText = `width: ${side}px; height: ${side}px; stroke: var(${colour}); stroke-width: ${width}`;
    svg.append(glyph);
  }
  return svg;
}

function firstButton(id, className, text, act) {
  const one = element("button", className, text);
  one.type = "button";
  one.id = id;
  one.addEventListener("click", act);
  return one;
}

async function showFirstRun(words) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const offered = await invoke("models_offered", { name: null }).catch(() => null);
  const made = element("section", "card welcome first-run");
  made.id = "first-choice";
  const top = element("div", "welcome-top");
  top.append(document.querySelector("#sidebar .brand").cloneNode(true), firstSteps(words, 1));
  const heading = element("h1", "", words.first_title);
  heading.id = "welcome-heading";
  heading.tabIndex = -1;
  made.append(top, firstPicture(1, words), heading, element("p", "says", words.first_lead));
  const cards = offered ? engineCards({ job: "write", offered, words, scope: "first" }) : null;
  if (cards) made.append(cards.box);
  const said = element("p", "says welcome-said");
  said.setAttribute("role", "status");
  // Screen (2), and from it back to this one as it was left: its choice, its focus on its heading.
  const on = () => showFirstSound(words, offered, () => {
    page.replaceChildren(made);
    heading.focus();
  });
  const actions = element("div", "welcome-actions");
  actions.append(
    firstButton("first-later", "link", words.first_later, on),
    firstButton("first-next", "primary with-icon", words.first_next, async () => {
      const chosen = cards?.value() ?? "";
      // An online service: its key is asked where Settings ask it, nothing saved here. The first run ends all the
      // same: back from Settings, the window says ready (screen 3; lina, #1307).
      if (chosen === "online") {
        firstRunEnded = true;
        focusMinutes = true;
        location.hash = "#/settings";
        return;
      }
      // This computer, named: Ollama's model « Auto » resolves to, saved as Settings save it.
      if (chosen === "local") {
        try {
          await invoke("minutes_saved", { provider: offered.ollama_address, model: offered.auto_writing.model, key: null });
        } catch (why) {
          said.textContent = fill(words.not_saved, why);
          return;
        }
      }
      on();
    }),
  );
  // « Continuer » goes on: its chevron after its words, as v5 draws it, hidden from a screen reader.
  actions.lastChild.append(icon("chevron-right"));
  made.append(actions, said);
  page.replaceChildren(made);
  heading.focus();
  // What « Auto » needs to hear, downloaded at once: what Settings would fetch (`model_fetch`).
  if (offered?.auto_hearing.state === "download") invoke("model_fetch").catch(() => {});
}

// Screen (2): the sound checked while what « Auto » needs to hear downloads. `back` draws screen (1) again.
function showFirstSound(words, offered, back) {
  const page = document.getElementById("welcome");
  const { invoke } = window.__TAURI__.core;
  const made = element("section", "card welcome first-run");
  made.id = "first-sound";
  const top = element("div", "welcome-top");
  top.append(document.querySelector("#sidebar .brand").cloneNode(true), firstSteps(words, 2));
  const heading = element("h1", "", words.first_sound_title);
  heading.id = "first-sound-heading";
  heading.tabIndex = -1;
  made.append(top, firstPicture(2, words), heading, element("p", "says", words.first_sound_lead));
  // The two sides as the recording bar names them; each meter Settings' own (`levelTrack`).
  const meters = element("div", "first-meters");
  const side = (glyph, name, kind) => {
    const said = element("span", "first-side");
    said.append(icon(glyph), element("span", "", name));
    const track = levelTrack("first-meter", name);
    track.dataset.side = kind;
    meters.append(said, track);
    return track;
  };
  const near = side("mic", words.small_mic, "near");
  const far = side("volume-2", words.small_meeting, "far");
  made.append(meters);
  // What is prepared meanwhile: the engine that hears, how far it came, its size and the time left.
  const getting = element("div", "first-getting");
  const label = element("b", "", words.first_getting);
  label.id = "first-getting";
  const bar = element("div", "first-progress");
  bar.id = "first-progress";
  bar.setAttribute("role", "progressbar");
  bar.setAttribute("aria-labelledby", label.id);
  bar.setAttribute("aria-valuemin", "0");
  bar.setAttribute("aria-valuemax", "100");
  bar.append(element("i"));
  const got = element("span", "says", "");
  got.id = "first-progress-said";
  // Once, from where, and checked: the host it comes from, as the first run's assistant says it (v5's « Depuis … »).
  const once = element("span", "says first-once", words.first_once);
  getting.append(label, bar, got, once);
  getting.hidden = offered?.auto_hearing.state !== "download";
  made.append(getting);
  let first = null;
  let last = null;
  const paintGot = (fetching) => {
    if (!fetching) return;
    const { held, bytes } = fetching;
    const share = Math.min(100, Math.floor((100 * held) / Math.max(bytes, 1)));
    bar.setAttribute("aria-valuenow", String(share));
    bar.firstChild.style.width = `${share}%`;
    const now = performance.now();
    if (first === null || held < first.held) first = { held, at: now };
    // The time left from the speed seen here, once a second of it is known.
    const speed = now - first.at >= 1000 ? (held - first.held) / ((now - first.at) / 1000) : 0;
    got.textContent = speed > 0 && held < bytes
      ? fill(words.first_got_left, size(held, words), size(bytes, words), length((bytes - held) / speed))
      : fill(words.first_got, size(held, words), size(bytes, words));
    // Heard as it reads, its parts joined by a comma rather than a dot a screen reader would say.
    bar.setAttribute("aria-valuetext", got.textContent.replace(" · ", ", "));
  };
  const works = firstButton("first-works", "primary with-icon", words.first_works, () => end(() => {
    firstRunEnded = true;
    location.hash = "#/";
  }));
  works.prepend(icon("check"));
  const actions = element("div", "welcome-actions");
  actions.append(firstButton("first-back", "link with-icon", words.first_back, () => end(back)), works);
  actions.firstChild.prepend(icon("chevron-left"));
  made.append(actions);
  page.replaceChildren(made);
  heading.focus();
  // Listened to only while this screen shows: left by its buttons, by another page, or hidden, it stops.
  let polls = [];
  let open = true;
  const end = async (then) => {
    // Already ended (the window hidden meanwhile): what the button asks is done all the same.
    if (!open) return then?.();
    open = false;
    for (const poll of polls) clearInterval(poll);
    window.removeEventListener("hashchange", left);
    document.removeEventListener("visibilitychange", hidden);
    await invoke("sound_check_close").catch(() => {});
    then?.();
  };
  const left = () => end();
  // Hidden, the sound is no longer listened to; shown again, the screen is drawn again and listens again.
  // Its « shown » listened for at once, never once the close is done: a window shown again while the sound still
  // closes would be missed (#1325's attest). Drawn again only once the close is done, so the two never overlap.
  const hidden = () => {
    if (document.visibilityState !== "hidden") return;
    const closing = end();
    const shown = async () => {
      if (document.visibilityState !== "visible") return;
      document.removeEventListener("visibilitychange", shown);
      await closing;
      if (page.contains(made)) showFirstSound(words, offered, back);
    };
    document.addEventListener("visibilitychange", shown);
  };
  window.addEventListener("hashchange", left);
  document.addEventListener("visibilitychange", hidden);
  invoke("sound_check_open").catch(() => ({ opened: false })).then(({ opened }) => {
    // Left while it opened: what opened is closed now.
    if (!open) return opened && invoke("sound_check_close").catch(() => {});
    polls.push(setInterval(async () => {
      const now = await invoke("sound_check_now").catch(() => null);
      if (!open || !now?.open) return;
      paintLevel(near, now.heard.levels[0]);
      paintLevel(far, now.heard.levels[1]);
    }, 100));
  });
  if (!getting.hidden) {
    invoke("makings").then((read) => {
      if (read?.model_offer_host) once.textContent = `${words.first_once} ${fill(words.welcome_fetch_from, read.model_offer_host)}`;
    }).catch(() => {});
    polls.push(setInterval(async () => {
      const read = await invoke("makings").catch(() => null);
      if (!open || !read) return;
      // Come whole: said whole, and no longer asked.
      if (read.model_fetching) last = read.model_fetching;
      else if (last) paintGot({ held: last.bytes, bytes: last.bytes });
      if (read.model_fetching) paintGot(read.model_fetching);
    }, 250));
  }
}
