"use strict";
// Who tells the voices, in Settings (D239, D218's boards 1 and 10): this computer, saved at once, or a service —
// OpenRouter, Mistral, or an address of one's own under « Avancé » —, tried before it is saved, a warning read first.

// The voices' two cards and the service's form. `here`: this computer's card, as `placeCards` takes it.
function voicesPlaces(shown, words, locked, save, here) {
  const saved = shown.voices_service;
  const setup = guidedButton("voices-setup", words.place_set_up, locked);
  setup.classList.add("small");
  const [cards, hereRadio, awayRadio] = placeCards({
    job: "voices", path: "voices", words, locked, here, way: guided.voices.chosen.way ?? (saved ? "online" : "here"),
    online: saved ? { state: "ready", model: modelSaid(saved.model), button: setup, leaves: !isHere(keyHost(saved.address)) } : { state: "setup", button: setup },
  });

  const form = serviceForm({
    path: "voices", words, locked, named: shown.telling, saved, cards, hereRadio, awayRadio, setup, here: () => save({ here: "voices" }),
    // The models that tell voices: a public list, read once the form is open.
    list: (index) => window.__TAURI__.core.invoke("voices_models", { index }), reads: true,
    warned: async (asked, owed) => !owed || (await voicesWarned(shown, words, asked.provider)),
    redoWarns: (address) => voicesWarned(shown, words, address),
  });
  return [cards, form];
}

// The warning before a service first gets a call's sound (D239, ADR-0013): to which address, whose voices, what never
// leaves, and what Kitokey cannot promise. True once accepted.
function voicesWarned(shown, words, address, confirm = words.voices_warn_accept) {
  const says = [words.voices_warn_sound];
  if (address === shown.telling[0].address) says.push(words.voices_warn_openrouter);
  says.push(words.voices_warn_terms);
  return ask({ title: fill(words.voices_warn_title, keyHost(address)), says, cancel: words.trash_cancel, confirm });
}
