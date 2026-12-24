"use strict";
// D261's and D250's boards: what the shell would answer, and Settings as they are on an ordinary computer.
// D265's boards: `offer…` after a problem, `send-…` in Settings, Confidentialité.
const offers = BOARD.state.startsWith("offer"), sendsSet = BOARD.state.startsWith("send-"), tells = BOARD.state.startsWith("tell") && !is("tell-no-address");
// New, D265: the address this Kitokey was built with, none for every other board. An example: the server is not chosen yet.
const REPORT_HOST = offers || sendsSet || tells ? "rapports.kitokey.com" : null;
// On as Kitokey is installed; `last`: what became of the last report. The banner's boards are those of a person who turned it off.
const sending = { auto: !(offers && !is("offer-silent")) && !BOARD.state.startsWith("send-one") && !is("send-last-unsent", "tell-offline"), last: is("send-last-waits", "send-settings-off", "offer-silent") ? "waits" : offers || is("send-last-unsent") || BOARD.state.startsWith("send-one") ? "unsent" : "sent", older: [] };
const stopped = is("stopped") || offers, forgets = BOARD.state.startsWith("forget"), reports = BOARD.state.startsWith("report");
const MODEL = "/example/.local/share/kitokey/models/ggml-large-v3-turbo-q8_0.bin";
const OPENROUTER = "https://openrouter.ai/api/v1", MISTRAL = "https://api.mistral.ai/v1";
WORDS[BOARD.lang].autostart_held ??= ["", ""];
// Proposed with D265: sentences that speak of the meetings, true with an online service too (words-nothing-leaves.md).
Object.assign(WORDS[BOARD.lang], FR ? { place_nothing_leaves: "Rien de vos réunions ne part pour cette étape.", confidential_says: "Cette réunion reste sur cet ordinateur", place_confidential: "Réunion confidentielle\u00a0: elle reste sur cet ordinateur." }
  : { place_nothing_leaves: "Nothing from your meetings leaves for this step.", confidential_says: "This meeting stays on this computer", place_confidential: "Confidential meeting: it stays on this computer." });
const settingsMock = { shortcut: null, shortcut_settings: false, sessions: "/example/Kitokey", sessions_said: "/example/Kitokey", export_said: null, after: "minutes", reminder: true, single_keys: true,
  voices: true, voices_model: { name: "3D-Speaker CAM++", here: true, left: [] }, voices_service: null, telling: [{ name: "OpenRouter", address: OPENROUTER, listed: true, models: [] }, { name: "Mistral", address: MISTRAL, listed: true, models: [] }],
  offer: true, autostart: true, autostart_offered: true, destinations: [], version: "1.1.0", updates: "packages", autostart_held: null, keep_audio: "always", model: MODEL, engine: "whisper",
  transcription_provider: null, transcription_model: null, transcription_agreed: null, transcription_withdrawn: null, models: [{ path: MODEL, name: "ggml-large-v3-turbo-q8_0.bin", bytes: 874e6 }],
  offered: [{ file: "ggml-large-v3-turbo-q8_0.bin", bytes: 874e6, good: null, here: true, used: true, recommended: true }], hearing: [{ name: "OpenRouter", address: OPENROUTER, listed: true, models: [] }],
  meeting_language: null, languages: [["fr", "Français"], ["en", "English"]], language: BOARD.lang, developer: false, log: "info", appearance: BOARD.theme, unreadable: null, trial: null };
const minutesMock = { llm_provider: LLM, llm_model: "Qwen3-8B-Q4_K_M.gguf", llm_here: true, llm_offer: null, llm_newer: null, llm_left: [], cards: { here: [] },
  online: [{ name: "OpenRouter", address: OPENROUTER, key_checked: true }, { name: "Mistral", address: MISTRAL, key_checked: true }], provider: null, model: null, key_kept: false, provider_local: false };
// New: the services set up for one meeting, by step. `shared`: another step or Settings use the same key.
const keptServices = { transcription: [], minutes: [] };
if (forgets) keptServices.transcription.push({ name: "OpenRouter", model: "Whisper Large v3 Turbo", shared: false });
if (["forget-many", "forget-shared"].includes(BOARD.state)) {
  keptServices.transcription.push({ name: "Mistral", model: "Voxtral Mini Transcribe", shared: false });
  keptServices.minutes.push({ name: "OpenRouter", model: "Claude Sonnet 5.6", shared: true });
  keptServices.transcription[0].shared = true;
}
// New: the last problem, PDR-0014's closed list alone, with the type, the code, the times, and the graphics card only for a program that computes on it: no language, no step, no sentence of the error, no meeting, no folder, no service. `model`: only one of Kitokey's own list.
const crash = !reports || is("report", "report-row", "report-copied", "report-copy-failed", "report-program");
const COMPUTER = { version: "1.1.0", system: "Fedora Linux 45, GNOME, Wayland", memory: 16, last: true };
const CARD = { card: "NVIDIA GeForce RTX 3060", driver: "NVIDIA 595.58" };
// A native fault: the place is a module and its offset.
const PROGRAM = { ...COMPUTER, at: new Date(2026, 11, 24, 9, 12, 41), program: "kitokey-transcription", kind: "fault", code: "fault", ended: "signal 11", place: "libggml-vulkan.so + 0x1a2f40", times: 1, ...CARD, model: "ggml-large-v3-turbo-q8_0" };
const REPORT = is("report-program") ? PROGRAM
  : is("offer-error") ? { ...COMPUTER, at: new Date(2026, 11, 24, 9, 12, 41), program: "kitokey-summary", kind: "step", code: "answer.not_minutes", ended: "code 1", times: 2, model: "Qwen3-8B-Q4_K_M" }
  : { ...COMPUTER, at: new Date(2026, 11, 24, 9, 12, 41), last: crash, program: "kitokey", kind: "inside", code: "panic", ended: "code 101", times: 3, place: "src/levels.rs:214", model: "Qwen3-8B-Q4_K_M", unread: is("report-unread") };
// Settings' example: every line there can be.
const EXAMPLE = { ...PROGRAM, times: 3 };
// « Signaler un problème »: the models that wrote this meeting, only those of Kitokey's own list; nothing else of the meeting.
const TOLD = { ...COMPUTER, at: new Date(2026, 11, 24, 9, 12, 41), kind: "told", heard: "ggml-large-v3-turbo-q8_0", told_apart: "3D-Speaker CAM++", written: "Qwen3-8B-Q4_K_M" };
if (is("offer-many", "offer-many-view")) sending.older.push({ ...PROGRAM, at: new Date(2026, 11, 22, 16, 40, 5) });
Object.assign(COMMANDS, {
  settings_shown: () => structuredClone(settingsMock), minutes_shown: () => structuredClone(minutesMock), registry_refresh: () => false, speech_shown: () => null,
  report_copied: () => { if (is("report-copy-failed")) throw "refused"; },
  report_set_aside: () => null,
  // Never refused: not reached, it waits and leaves by itself.
  report_sent: async () => { await later(is("send-one-sending", "tell-sending") ? 60000 : 600); sending.last = is("send-one-later", "tell-offline") ? "waits" : "sent"; },
  report_auto: ({ on, waiting }) => { if (is("offer-on-failed")) throw "refused"; sending.auto = on; if (waiting) sending.last = "waits"; if (!on && sending.last === "waits") sending.last = "unsent"; },
  service_forgotten: async ({ step, name }) => {
    await later(150);
    if (BOARD.state === "forget-failed") throw FR ? "le trousseau du système ne répond pas" : "the system’s keyring isn’t answering";
    keptServices[step] = keptServices[step].filter((one) => one.name !== name);
  },
});
if (stopped) history.replaceState(null, "", `${location.search}#/`);
if (reports) history.replaceState(null, "", `${location.search}#/settings/storage`);
if (sendsSet) history.replaceState(null, "", `${location.search}#/settings/storage`);
if (forgets) history.replaceState(null, "", `${location.search}#/settings/listening`);
