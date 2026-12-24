"use strict";
// D247's boards: the shell played by this file. What the real commands answer (src/app/meetings.rs, minutes.rs at main
// 224de239), with the store's fixture meeting. `?lang=fr|en&theme=light|dark&state=<board>`.
const BOARD = Object.fromEntries(new URLSearchParams(location.search));
BOARD.lang = BOARD.lang === "en" ? "en" : "fr";
BOARD.theme = BOARD.theme === "dark" ? "dark" : "light";
BOARD.state = BOARD.state || "title";
document.documentElement.dataset.theme = BOARD.theme;
document.documentElement.lang = BOARD.lang;
const FR = BOARD.lang === "fr";
const LLM = "kitokey-llm";
const at = (d, h, m) => Math.floor(new Date(2026, 11, d, h, m).getTime() / 1000);
const TEXT = {
  fr: {
    titles: ["Point d’équipe hebdo", "Point individuel avec Hugo", "Atelier Lumen, cadrage du projet", "Atelier Lumen, devis et planning", "Comité de pilotage T4"],
    mine: "Lundi 10 h", guess: "Revue produit de la semaine",
    said: [["me", null, "On commence par la 2.4 : Hugo, où en sont les tests ?"], ["o", "1", "Tout passe depuis la correction du cache, les tests de charge aussi."],
      ["me", null, "Bien. Et l’export PDF, on le garde dans cette version ?"], ["o", "2", "Je préférerais le décaler d’une semaine, il reste deux cas à couvrir."],
      ["o", "2", "Les tableaux sur plusieurs pages, et les logos des clients."], ["o", "1", "D’accord, mais deux clients l’attendent pour leur clôture du mois."],
      ["me", null, "On peut leur ouvrir une version de test ?"], ["o", "2", "Oui, dès vendredi, si les tableaux tiennent."],
      ["o", "1", "Côté support, les tickets ont baissé de 15 % ce mois-ci."], ["me", null, "La moitié concerne encore la connexion SSO."],
      ["o", "1", "On a une piste, c’est le délai d’expiration du jeton."], ["o", "2", "Le taux d’activation passe de 41 à 48 %."],
      ["me", null, "Pour l’export, Hugo prévient le support dès demain."], ["o", "1", "Je leur écris aussi, ils préfèrent l’entendre de nous."],
      ["me", null, "Et les notes de version, Camille, tu les prends ?"], ["o", "2", "Oui, je les prépare pour mercredi."],
      ["me", null, "On se revoit lundi prochain pour la suite."], ["o", "1", "Lundi prochain, même heure, ça me va."]],
    plain: "Et les notes de version, qui les prend ?",
    names: ["Hugo", "Camille"],
    body: `<h2>Points saillants</h2><p>La 2.4 sort jeudi comme prévu ; l’export PDF suit la semaine d’après, le temps de couvrir deux cas. Les tickets du support baissent de 15 % ce mois-ci.</p>
<h2>Actions</h2><ul><li>Prévenir le support du report de l’export — Hugo — demain <time data-second="3622"></time></li><li>Préparer les notes de version — Camille — mercredi <time data-second="3702"></time></li><li>Ouvrir une version de test aux deux clients — Camille — vendredi <time data-second="1290"></time></li></ul>
<h2>Date</h2><ul><li>Réunion de suivi : lundi prochain <time data-second="3790"></time></li><li>Version de test : vendredi <time data-second="1290"></time></li><li>Point budget : mardi ou jeudi <time data-second="2100"></time></li></ul>`,
    whens: { demain: "2026-12-15", mercredi: "2026-12-16", vendredi: "2026-12-18", "lundi prochain": "2026-12-21" }, two: "mardi ou jeudi",
    denied: "le disque est plein",
  },
  en: {
    titles: ["Weekly team check-in", "1:1 with Hugo", "Lumen Studio, project kickoff", "Lumen Studio, quote call", "Steering committee Q4"],
    mine: "Monday 10 am", guess: "Weekly product review",
    said: [["me", null, "Let’s start with 2.4: Hugo, where are the tests?"], ["o", "1", "Everything passes since the cache fix, load tests included."],
      ["me", null, "Good. And the PDF export, do we keep it in this version?"], ["o", "2", "I’d rather move it a week, two cases are still uncovered."],
      ["o", "2", "Tables over several pages, and the customers’ logos."], ["o", "1", "Fine, but two customers need it for their month-end close."],
      ["me", null, "Can we give them a test version?"], ["o", "2", "Yes, from Friday, if the tables hold."],
      ["o", "1", "On support, tickets are down 15% this month."], ["me", null, "Half of them are still about SSO sign-in."],
      ["o", "1", "We have a lead, it is the token’s expiry."], ["o", "2", "Activation goes from 41 to 48%."],
      ["me", null, "For the export, Hugo tells support tomorrow."], ["o", "1", "I’ll write to them too, they prefer to hear it from us."],
      ["me", null, "And the release notes, Camille, can you take them?"], ["o", "2", "Yes, I’ll have them ready for Wednesday."],
      ["me", null, "Let’s meet again next Monday for the rest."], ["o", "1", "Next Monday, same time, works for me."]],
    plain: "And the release notes, who takes them?",
    names: ["Hugo", "Camille"],
    body: `<h2>Highlights</h2><p>2.4 ships on Thursday as planned; the PDF export follows the week after, to cover two more cases. Support tickets are down 15% this month.</p>
<h2>Actions</h2><ul><li>Tell support the export is delayed — Hugo — tomorrow <time data-second="3622"></time></li><li>Write the release notes — Camille — Wednesday <time data-second="3702"></time></li><li>Give the two customers a test version — Camille — Friday <time data-second="1290"></time></li></ul>
<h2>Date</h2><ul><li>Follow-up meeting: next Monday <time data-second="3790"></time></li><li>Test version: Friday <time data-second="1290"></time></li><li>Budget review: Tuesday or Thursday <time data-second="2100"></time></li></ul>`,
    whens: { tomorrow: "2026-12-15", "next monday": "2026-12-21", wednesday: "2026-12-16", friday: "2026-12-18" }, two: "tuesday or thursday",
    denied: "the disk is full",
  },
}[BOARD.lang];
if (FR) { const nb = (t) => t.replace(/ ([?!;])/g, "\u202f$1").replace(/ ([:%])/g, "\u00a0$1"); TEXT.said = TEXT.said.map(([w, v, t]) => [w, v, nb(t)]); TEXT.plain = nb(TEXT.plain); TEXT.body = nb(TEXT.body); }
const STARTS = [4, 12, 420, 431, 440, 452, 1280, 1290, 1900, 1912, 1921, 2100, 3622, 3630, 3694, 3702, 3782, 3790];
const NAME = "2026-12-14_10-00";
const is = (...states) => states.includes(BOARD.state);
const NO_MINUTES = is("title-none", "title-making");
const segments = TEXT.said.map(([who, voice, text], i) => ({ start: STARTS[i], end: STARTS[i] + 7, track: who === "me" ? "local" : "remote", voice,
  text: is("names-partial") && i === 14 ? TEXT.plain : text, edited: null }));
if (is("redo-alone")) for (const s of segments) Object.assign(s, { track: "local", voice: null });
const listed = (name, title, instant, seconds, more = {}) => ({ folder: `/example/Kitokey/${name}`, started: "", instant, seconds, state: "complete", transcript: true, minutes: true,
  title, guessed: true, confidential: false, audio: 31e6, text: 9e3, ...more });
const mine = listed(NAME, is("title-mine", "title", "title-unsaved", "title-none", "title-making") ? TEXT.mine : TEXT.guess, at(14, 10, 0), 3912,
  { guessed: !is("title-mine", "title", "title-unsaved", "title-none", "title-making"), minutes: !NO_MINUTES });
const sessions = [mine, ...TEXT.titles.map((title, i) => listed(`2026-12-${String(11 - i).padStart(2, "0")}_09-30`, title, at(11 - i, 9, 30), 1500 + 420 * i, { confidential: i === 2 || i === 3 }))];
const wave = (seed, quiet) => Array.from({ length: 400 }, (_, i) => { const x = Math.abs(Math.sin(i * 12.9898 + seed) * 43758.5453) % 1; return Math.sin(i / 23 + seed) > quiet ? 0.15 + 0.85 * x : 0.04 * x; });
const PEAKS = { local: wave(1, 0.1), remote: wave(4, -0.4), seconds: 3912 };
// What is new: the names read in the transcript, each with the line that says it and the voice's answer.
const proposal = (voice, said) => ({ voice, name: TEXT.names[voice - 1], said, answer: said + 1 });
const names = is("names-searching") ? { state: "searching", proposals: [] } : is("names-none") ? { state: "none", proposals: [] } : is("names-failed") ? { state: "failed", proposals: [] }
  : is("names", "names-confirmed", "names-arrived") ? { state: "found", proposals: [proposal(1, 0), proposal(2, 14)] } : is("names-partial") ? { state: "found", proposals: [proposal(1, 0)] } : null;
if (names) names.arrived = is("names-arrived");
const NAMED = names || is("redo-alone") ? {} : { "remote/#1": "Hugo", "remote/#2": "Camille" };
if (Object.keys(NAMED).length) for (const s of segments) if (s.voice) s.voice = `#${s.voice}`;
const minutes = NO_MINUTES ? { state: "absent" } : { state: "present", made: "2026-12-14T11:12:00+01:00", provider: "local", model: "Qwen3-8B-Q4_K_M.gguf", context: null, title: TEXT.guess, cost: null, currency: null,
  made_in: 94, body: TEXT.body, markdown: "", actions: 2, structure: null };
const opened = { session: mine, minutes, minutes_ran_on: null, developer: false, listen: `example/${BOARD.lang}/remote.flac`,
  transcript: { state: "present", engine: "whisper.cpp", model: "ggml-large-v3-turbo-q8_0", context: null, complete: true, made: is("redo-old") ? null : "2026-12-14T11:09:00+01:00", made_in: 171, cost: null, currency: null, ran_on: null, segments, unread: 0 },
  context: { text: "", changed: false, minutes_after: true }, confidential: { on: false, left: [], voices_service: null }, language: null, languages: [["fr", "Français"], ["en", "English"]], meeting_language: null,
  apple: false, system_language: BOARD.lang, models_gone: [], kept_minutes: [], speakers: { me: null, others: null }, voices: NAMED, voices_lost: 0,
  voices_asked: !is("redo-off", "redo-old", "redo-alone"), voices_given: is("redo-exact") ? 7 : 2, voices_told_other: null, kept_transcripts: [], minutes_other_version: false, after_offered: false,
  names, voices_blocked: is("redo-off") ? "off" : is("redo-old") ? "old" : is("redo-alone") ? "alone" : null };
const makings_ = { minutes: is("title-making") ? { name: NAME, model: "Qwen3-8B-Q4_K_M.gguf", host: "", seconds: 21 } : null, minutes_waiting: [], transcript: null, between: [], voices: is("redo-making") ? [NAME] : [], voices_next: [], voices_told: [], voices_made: {},
  voices_offer: null, voices_newer: null, transcripts_waiting: [], model_needed: false, model_coming: false, coming_bytes: 0, short_bytes: 0, model_offer_bytes: 0, first_bytes: 0, model_fetching: null,
  transcripts_failed: {}, transcripts_made: {}, failed: {}, failed_said: {}, awaiting: {}, made: {}, llm_waiting: {}, llm_failed: null, llm_files: ["Qwen3-8B-Q4_K_M.gguf"], hearing_files: ["ggml-large-v3-turbo-q8_0.bin"],
  stopped: {}, left: is("title-making", "redo-making") ? { [NAME]: 2 } : {}, export: false, not_exported: [] };
const offered = { engine: "whisper", model: "ggml-large-v3-turbo-q8_0.bin", transcription_provider: null, transcription_model: null, minutes_provider: LLM, minutes_model: "Qwen3-8B-Q4_K_M.gguf", minutes_local: true,
  minutes_here: [{ id: "Qwen3-8B-Q4_K_M.gguf", bytes: 5.03e9, size: null, speed: 1, quality: 1, recommended: true, graphics: null, here: true }], whisper: ["ggml-large-v3-turbo-q8_0.bin"], apple: false, service: null, confidential: false,
  chosen: { transcription: null, minutes: null }, gone: [], unused: [], unreadable: null, auto_hearing: { model: "ggml-large-v3-turbo-q8_0.bin" }, auto_writing: { provider: LLM, model: "Qwen3-8B-Q4_K_M.gguf" } };
const later = (ms, value) => new Promise((done) => setTimeout(() => done(value), ms));
const COMMANDS = {
  listed: () => ({ words: WORDS[BOARD.lang], model_names: { "Qwen3-8B-Q4_K_M.gguf": "Qwen3 8B" }, folder: "/example/Kitokey", sessions: structuredClone(sessions), shapes: sessions.map(() => null), recording: false, stopping: false, shortcut: null,
    folded: false, single_keys: false, appearance: BOARD.theme, zoom: 1, unreadable: false, settings_unread: false, settings_kept: false, refused: false }),
  header: () => ({ recording: false, stopping: false, shortcut: null, refused: false, appearance: BOARD.theme, last: null }),
  opened: ({ name }) => (name === NAME ? structuredClone(opened) : { ...structuredClone(opened), session: structuredClone(sessions.find((s) => s.folder.endsWith(name))), names: null }),
  makings: () => structuredClone(makings_), formats_offered: () => [], models_offered: () => structuredClone(offered), peaks_of: () => PEAKS, meeting_seen: () => null, busy_meetings: () => [],
  title_saved: ({ title }) => {
    if (is("title-unsaved")) throw TEXT.denied;
    mine.title = title.trim() || minutes.title;
    mine.guessed = !title.trim();
  },
  dates_resolved: ({ whens, day }) => ({ day: day ?? "2026-12-14", dates: whens.map((when) => { const w = when.toLowerCase(); return w.includes(TEXT.two) ? null : Object.entries(TEXT.whens).find(([said]) => w.includes(said))?.[1] ?? null; }) }),
  voice_named: async ({ start, who }) => {
    await later(120);
    const voice = segments.find((s) => s.start === start).voice;
    const key = `#n${voice}`;
    for (const s of segments) if (s.voice === voice) s.voice = key;
    opened.voices[`remote/${key}`] = who;
    return { voice: key, was: voice };
  },
  // New, for « Annuler » : the voice told again as the step told it.
  voice_unnamed: ({ voice, was }) => { for (const s of segments) if (s.voice === voice) s.voice = was; delete opened.voices[`remote/${voice}`]; },
  names_seen: () => { names.arrived = false; },
  voices_given: ({ hint }) => {
    if (is("redo-failed")) throw TEXT.denied;
    opened.voices_given = hint;
    makings_.voices = [NAME];
    makings_.left = { [NAME]: 1 };
    setTimeout(() => { makings_.voices = []; makings_.left = {}; makings_.voices_made = { [NAME]: 1 }; }, 6000);
  },
  export_file_chosen: ({ format }) => `/example/Documents/${TEXT.guess}.${format}`,
  meeting_export: () => later(150),
  export_shown: () => { if (is("export-failed")) throw FR ? "Impossible d’ouvrir le dossier." : "The folder couldn’t be opened."; },
  settings_saved: ({ change }) => { if (change.speed) try { localStorage.setItem("d247-speed", change.speed); } catch {} },
  minutes_asked: () => { makings_.minutes = { name: NAME, model: "Qwen3-8B-Q4_K_M.gguf", host: "", seconds: 0 }; },
};
window.__TAURI__ = {
  core: { invoke: async (command, args = {}) => { if (!COMMANDS[command]) { console.log("not mocked", command); return null; } return COMMANDS[command](args); } },
  webview: { getCurrentWebview: () => ({ label: "main", setZoom() {} }) },
};
if (!location.hash) history.replaceState(null, "", `${location.search}#/meeting/${NAME}`);
