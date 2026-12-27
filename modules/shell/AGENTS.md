# shell — local instructions

> Only what is **specific to this module**.
> Never duplicate a kernel rule (`/AGENTS.md`): that is wasted context and a source of
> divergence.
>
> Indicative budget: 100 lines.

## Responsibility

Puts Kitokey's four steps in the user's hands: a tray, a global shortcut, notifications, one window.

## What this module does not do

- It records, hears and writes nothing itself: each step is its module's program, started here. A feature that needs a step's code belongs to that step.
- It decides nothing about a session's files: it reads them as their contracts describe them.

## Internal conventions nobody could guess

- Every sentence the user reads is in `src/words/`, one file per topic, in each language the interface speaks — English and French, following the system's (the decider, 2026-10-13). They are the product's content: the one place where this repository holds another language than English. A sentence written anywhere else is a defect. They are written to the voice guide, [`docs/voice.md`](docs/voice.md): its principles, its lexicon, its templates and the comment each sentence carries.
- The Whisper models Settings offer are `registry/models.json`, built in (`src/registry.rs`, D40, ADR-0010): a model is added or removed there, never in the code. Each says what it is good for by a key whose sentence is in `src/words/`; a new key needs its sentence first. The shell's tests read the file: one that does not read, or names a host other than `registry::HOSTS`, fails them. Its first model stays this build's default (`model::DEFAULT`): a list read again that puts another first is refused, the default being what a transcript waits for and the tray fetches. Read again, a list is taken only signed by the decider's key (`registry::PUBLIC_KEY`, `28AD0E835D7AF31E`, D56). **A change to the file is signed by the decider**, in their own terminal — `minisign -Sm modules/shell/registry/models.json` —, and its `models.json.minisig` committed with it: an agent never holds, makes or asks for the private key, and never signs; until the decider's signature is there, the shell's tests refuse the change. `registry/.gitattributes` keeps the file's bytes as signed, on Windows too. Taken, it is kept with its signature in one file of the data folder, verified again before it is read at the next start, and rules every step — Whisper, minutes, voices, online — until a list signed later comes, read again or shipped (`registry::Held`, D241): ask `registry::list()`, never `registry::shipped()`, which model to use. A minutes' entry may give its `name`, said everywhere in place of the one its file's name gives (`words::model_said`, the page's `modelSaid`). It may say how `kitokey-llm` is started with it — `context`, `reasoning`, `sampling` — and the llama.cpp build it needs, `engine`: later than `llm::BUILD`, it is left out. A model that leaves the list, still on disk, serves until the recommended one is whole there (`llm::serving`, `telling::serving`), run as its entry said: the entries of every list that ruled are kept in `models.known`, unsigned, so nothing is ever fetched from it. **No source, page, test or script names a minutes model's file**: a test asks the list for one by its rule (recommended, smaller).
- The text size (D175): the zoom left by Ctrl + and Ctrl − is `settings.toml`'s `zoom`, the full window opened again at it; under GNOME the window starts at the desktop's `text-scaling-factor`, read through the portal's Settings (`src/zoom.rs`), the zoom kept laid over it and Ctrl 0 coming back to it. macOS and Windows keep the system's behaviour: no scale is read there.
- A visual element is a design-system component, never a page style (#1723, the decider's OK of 2026-12-18; GNOME HIG, Apple HIG and Fluent 2 draw controls from the system and lay them out on screens):
  1. An element the accepted mock-up draws, or one used in more than one place, lives in `ui/components.css` and reads only the tokens of `ui/tokens.css`. That the whole of `components.css` reads only the tokens is held by `tests/look.rs` `a_component_reads_roles_and_scales_alone` and `tests/design.rs` `each_variable_a_component_reads_is_a_token_of_the_design_system`; that an element lives there is held for the ten families `a_component_reads_roles_and_scales_alone` names, and for any other element by review.
  2. `python3 scripts/design-export.py` runs again in the same pull request — held by `tests/design.rs` `the_export_is_the_codes_own` and `the_export_is_made_again_the_same`.
  3. The page rules a component replaces leave `ui/window.css` in that pull request: no copy kept beside it (the decider's « healthy codebase », 2026-12-18: no duplicate, no dead code). Held for buttons by `tests/look.rs` `the_window_draws_no_button_of_its_own` (D155); for every other element, by review.
  4. The verifier blocks a page style that draws again what a component draws, as a failed criterion.
- No source file past 1000 lines (D233, the decider's word of 2026-12-18; pylint's `max-module-lines` default), held by `tests/file_size.rs`. The files past it today are named with their count in `tests/over-1000-lines.txt`, which only shrinks, as ESLint's bulk suppressions do: never add a line, split the file. A split follows the field's conventions, lines moved and behaviour unchanged: one folder per area — `src/app/` (a thin `main.rs`, Tauri's commands in modules, as the Rust Book and Tauri v2 do), `src/words/` (by topic, keys unchanged, re-exported; the window's words in `src/words/window/`, one file per screen, each its own `Window` flattened into the one object the page reads: a new sentence goes in the file of the screen that draws it), `ui/window/` (classic scripts in their order, the page's functions still global for the e2e), `scripts/e2e/` (one file per screen, the runner alone in `e2e_window.py`). Each file is named after the screen or the responsibility it holds, none under about 100 lines, and no catch-all such as `utils`.
- Every ureq agent is given `.tls_config(crate::tls::config())`: on the Mac, ureq's native-tls with the system's roots, neither rustls nor its cryptography linked there (`tests/tls.rs`, D140: the Mac App Store's export compliance); on Linux and Windows, rustls with aws-lc-rs alone, the provider ureq takes from 3.6 (D280). An agent without it fails on the Mac only, where rustls is absent.
- Decided before any code (ADR-0002, cycle 01 *D1*): Tauri v2; under GNOME the global shortcut and the window's coming forward go through the desktop's portal, not the toolkit's plugin; the tray's menu holds the actions themselves, since it cannot bring a window forward there.

## Business invariants

- No window opens without a gesture of the user.
- A recording never stops because the shell did.
- Nothing crosses the network before the user was shown what and where, and agreed.
- A log line holds steps, ids, hosts, models and failures — never a word of a meeting, a key, nor
  a session's path beyond its folder's name (`tests/log.rs`, the e2e).
- No self-update runs from a package (D102): a Store package is updated by the Store, and its
  files are not Kitokey's to rewrite. An updater, when one comes (ADR-0017's, for the Mac), starts
  only where `licence::read` answers `NotFromStore`; there is none today
  (`tests/self_updater.rs`; the Windows trial, #1082).

## Known traps

- `ashpd` is taken with its `async-io` feature, never `tokio`: with `tokio` the portal's library switches the desktop bus to that runtime, and every notification then panics inside the toolkit's own runtime ("cannot start a runtime from within a runtime").
- The microphones the small window lists are capture's answer (`recording/v1`, `microphones`, D74), never read from the sound server here; none, nothing is offered: that is what keeps macOS and Windows without a list, no check of the system's name. Whether the one chosen is there is what capture says of it, `microphone_gone` and `microphone_back`, never a description compared: two may share one.
- A notification is shown from the main thread or a plain thread, never from a task of the async runtime.
- The tray's icon is the mark on its tile — blue at rest, red while recording (the decider, 2026-11-08) —, never a glyph alone: a light glyph was invisible on the decider's desktop, whose bar is light, and a red dot on the blue tile is under 3:1. A tray icon is judged on a light bar, a grey one and a dark one. It is drawn by `scripts/icons.sh` from `icons/tray*.svg`, never edited as a PNG.
- A desktop entry whose `Exec` program is not found is no entry at all for the desktop: the portal answers "App info not found" and the shortcut is refused.
- The header's name is Montserrat 700 outlined into `ui/index.html` by `scripts/name.py`, never edited by hand (D89): the font's SIL Open Font License lets its outlines be drawn into the page, no font shipped; Lucide's icons keep their ISC notice in `ui/LUCIDE-LICENSE`.
- Tauri takes a build without its feature `custom-protocol` for a development one (#1849): it is on in `Cargo.toml`, never by a flag. With it, `tauri-build` compiles the Mac's program for `bundle.macOS.minimumSystemVersion`, 10.13 when absent: `null` leaves the one install packages it with (`tests/production.rs`).
- The toolkit writes `gen/` at each build: it is ignored. Files are added to a commit by name.
- A name declared twice in one function of a script of `ui/` is a syntax error that leaves the whole window blank, with nothing in the shell's own logs: `check` runs `node --check` on every script of `ui/` and `ui/window/` where Node is there.
- The window's script is one classic `defer` script per screen in `ui/window/`, loaded in `ui/index.html`'s order and sharing one scope, as `engines.js` is — never ES modules, which would hide the functions the e2e calls (D235). A file's top-level code runs at its load: it may call only what the files before it, or itself, declare.

## Areas not to change without approval

- None yet.

## Non-standard commands

- `nstack e2e shell` judges GitHub's run of the commit, started by the label « e2e-github » (`scripts/e2e_on_github.py`, ADR-0028); `KITOKEY_E2E=local` before it, or before `nstack attest`, plays the whole run here. A partial run is always played here.
- `KITOKEY_E2E_ONLY=<scenario>[,…] bash scripts/headless.sh`: the window's e2e scenarios named, by their function in `scripts/e2e_window.py`, played alone (`scripts/e2e_only.py`, as pytest's `-k`); the tray's and `main()`'s own are not. A red check is replayed so before a pull request is blamed for it. A name `main()` does not call is refused before anything is built or started; a blank value is a full run. Such a run says « partial run » first and last, and never exits 0: it is never the module's e2e.