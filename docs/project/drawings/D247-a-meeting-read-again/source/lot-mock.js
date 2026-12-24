"use strict";
// D263's and D264's boards: what the shell would answer. `makings_.steps`: each step of a meeting, new; a meeting not in it has nothing to say.
const steps_ = is("title-making", "redo-making") || is("offer-error") || BOARD.state.startsWith("steps") ? { transcript: "done", voices: "done", minutes: "done", why: null } : null;
if (steps_) {
  Object.assign(steps_, {
    "steps-never": { transcript: "todo", voices: "todo", minutes: "todo", why: "never" }, "steps-first": { voices: "todo", minutes: "todo" }, "steps-minutes": {},
    "steps-stale": { minutes: "stale", why: "version" }, "steps-corrected": { minutes: "stale", why: "corrected" }, "steps-voices-stale": { voices: "stale", why: "voices" },
    "steps-both": { voices: "stale", minutes: "stale", why: "both" }, "steps-failed": { minutes: "failed", why: "minutes_failed" }, "offer-error": { minutes: "failed", why: "minutes_failed" }, "steps-failed-voices": { voices: "failed", why: "voices_failed" },
    "steps-off": { voices: "off" }, "steps-alone": { voices: "none" },
  }[BOARD.state]);
  makings_.steps = { [NAME]: steps_ };
}
const runs = {
  transcript: () => { makings_.transcript = { name: NAME, model: "ggml-large-v3-turbo-q8_0.bin", host: "", seconds: 34 }; makings_.left = { [NAME]: 3 }; },
  voices: () => { makings_.voices = [NAME]; makings_.left = {}; },
  minutes: () => { makings_.minutes = { name: NAME, model: "Qwen3-8B-Q4_K_M.gguf", host: "", seconds: 21 }; makings_.left = { [NAME]: 2 }; },
};
const ends = (step, state) => { Object.assign(makings_, step === "voices" ? { voices: [] } : { [step]: null }, { left: {} }); steps_[step] = state; };
const told = async (ms, act) => { await later(ms); act(); await readMakings(); };
if (is("steps-first", "steps-redo")) runs.transcript();
if (is("steps-voices", "steps-off", "steps-alone", "steps-minutes")) runs.minutes();
if (is("steps-voices")) runs.voices();
if (is("steps-never")) { opened.transcript = { state: "absent", segments: [] }; opened.minutes = { state: "absent" }; opened.voices_asked = false; mine.transcript = mine.minutes = false; }
if (is("steps-first")) { opened.transcript = { state: "absent", segments: [] }; opened.minutes = { state: "absent" }; opened.voices_asked = false; mine.transcript = mine.minutes = false; }
// Live: the transcript written again, the voices follow, the summary turns orange and waits for a press.
const playRedo = async () => {
  await told(5000, () => { ends("transcript", "done"); steps_.minutes = "stale"; steps_.why = "version"; runs.voices(); });
  await told(4000, () => ends("voices", "done"));
};
if (is("steps-done")) runs.minutes();

// D264: the calendar's dates and who spoke.
if (is("dates-none")) TEXT.whens = {};
if (is("dates-one")) TEXT.whens = Object.fromEntries(Object.entries(TEXT.whens).slice(0, 1));
if (is("dates-many")) {
  const more = FR ? [["Relire le contrat Lumen", "jeudi"], ["Envoyer les chiffres d’activation à la direction avant leur comité", "mardi 22"], ["Clôture du mois", "le 31 décembre"], ["Sortie de la 2.5", "le 14 janvier"], ["Bilan du trimestre", "le 2 février"]]
    : [["Read the Lumen contract again", "Thursday"], ["Send the activation figures to management before their committee", "Tuesday 22"], ["Month-end close", "31 December"], ["Release of 2.5", "14 January"], ["Quarterly review", "2 February"]];
  const days = ["2026-12-17", "2026-12-22", "2026-12-31", "2027-01-14", "2027-02-02"];
  more.forEach(([, when], at) => (TEXT.whens[when.toLowerCase()] = days[at]));
  minutes.body = minutes.body.replace(/<\/ul>$/, more.map(([what, when], at) => `<li>${what}${FR ? "\u00a0" : ""}: ${when} <time data-second="${[440, 1912, 452, 431, 1921][at]}"></time></li>`).join("") + "</ul>");
}
if (is("dates-confidential")) opened.confidential.on = mine.confidential = true;
let datesFail = is("dates-failed");
Object.assign(COMMANDS, {
  context_shown: () => structuredClone(opened.context),
  dates_file_chosen: () => `/example/Documents/${TEXT.guess}.ics`,
  dates_ics: async () => { await later(150); if (datesFail) throw TEXT.denied; },
  date_google: async () => { await later(80); },
  step_again: async ({ step }) => {
    steps_.why = null;
    steps_[step] = "done";
    runs[step]();
    told(5000, () => ends(step, "done"));
  },
  making_cancelled: async () => { Object.assign(makings_, { transcript: null, minutes: null, left: {} }); },
});
if (is("details-context")) opened.context.text = FR ? "La 2.4 et l’export PDF, avec Hugo Marchand et Camille Roy" : "Version 2.4 and the PDF export, with Hugo Marchand and Camille Roy";
if (is("details-unnamed")) { opened.voices = {}; for (const s of segments) if (s.voice) s.voice = s.voice.replace("#", ""); }
if (is("details-alone", "details-no-voices")) for (const s of segments) Object.assign(s, is("details-alone") ? { track: "local", voice: null } : { voice: null });
if (is("details-no-voices", "details-alone")) opened.voices_asked = false;
if (is("details-many")) {
  const all = ["Hugo", "Camille", "Inès", "Paul", "Aïcha", "Marguerite-Hélène de Saint-Aubin", "Tom", "Léa"];
  segments.filter((s) => s.track === "remote").forEach((s, at) => (s.voice = `#${1 + (at % all.length)}`));
  opened.voices = Object.fromEntries(all.map((who, at) => [`remote/#${at + 1}`, who]));
}
if (is("details-untranscribed")) { opened.transcript = { state: "absent", segments: [] }; opened.minutes = { state: "absent" }; opened.voices_asked = false; mine.transcript = mine.minutes = false; }
if (is("details-model-gone")) opened.models_gone = [{ step: "transcription", model: "ggml-large-v3-turbo-q8_0.bin", place: "here" }];
if (is("details-live")) {
  mine.state = "recording";
  opened.transcript = { state: "absent", segments: [] };
  opened.minutes = { state: "absent" };
  Object.assign(opened, { voices_asked: false, listen: null });
  Object.assign(mine, { transcript: false, minutes: false });
  const header = COMMANDS.header;
  COMMANDS.header = () => ({ ...header(), recording: true });
}
