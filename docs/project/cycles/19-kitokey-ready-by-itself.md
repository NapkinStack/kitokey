---
goal: "Kitokey is ready by itself: its own engines and default models with no gesture and no Ollama, one way to choose an engine everywhere, a first run of three screens, all built once to a mock-up the decider accepted, and builds testers install from the Microsoft Store and TestFlight"
status: accepted          # on the decider's word of 2026-12-18; started by cycle 18's early closure, 2026-12-18 (C5)
appetite_weeks: 2         # the framer's proposal, to confirm
start: 2026-12-18         # cycle 18's early closure
end: 2027-01-01           # start + appetite: the circuit breaker
accepted_on: 2026-12-18   # the decider's word in their conversation with the coordinator; cycle 18's closure starts it
deliverables:
  - id: D202
    title: "After a call, one tap gives the number of people who spoke, and the meeting's lines show « Voix 1 », « Voix 2 »"
    module: shell
    state: ready          # back from cycle 18 (deferred at its early closure, 2026-12-18) under its id, criteria unchanged; part (a) in #1722, part (b) on its branch, merged first
    acceptance:
      - "Given a recording just ended whose call's track holds a segment and whose voices step is on, when the window shows the meeting, then it asks once, without blocking anything, how many people spoke (1, 2, 3, 4, 5 or more), the answer kept with the meeting and changeable later from the meeting's page; ignored, nothing is split and the lines keep « Les autres »; held by the e2e"
      - "Given a `voices.json` read as D200 says, when the meeting's page draws the lines of the call's track, then each shows its voice as « Voix 1 », « Voix 2 »… in both languages, and naming one voice names all its lines (D113); held by the e2e with a fake voices step"
      - "Given the screens of the question, the lines and Settings' step, when axe-core reads them in both languages and themes, then it finds no violation, the question is reachable and answered by keyboard, and the layout audit finds no overlap (D157); held by the e2e"
      - "Given D201's drawing accepted, when the screens are compared with it, then they follow it; held by the e2e's shots, set beside the drawing in the pull request"
  - id: D208
    title: "« À propos » opens the components' licences shipped with Kitokey, with no network"
    module: shell
    state: ready          # back from cycle 18 (deferred at its early closure, 2026-12-18) under its id; its criterion amended by #1720 (#1716); #1720, merged first
    acceptance:
      - "Given Kitokey installed from its package on Linux (`/usr/share/licenses/kitokey/`), macOS (`Contents/Resources/`) or Windows (the notices `windows/notices.py` lays), when « Licences des composants » is pressed, then the shell opens the notice installed beside it, and the GitHub address only when none is found (a build run from the tree); held by the shell's tests on each layout, the paths as modules/install's README lays them; closes #1331"
  - id: D130
    title: "The formats a summary is written in are managed in Settings: made, duplicated, renamed, changed, deleted, the built-in ones hidden only, one the default"
    module: shell
    state: ready          # back from cycle 18 (deferred at its early closure, 2026-12-18) under its id, criteria unchanged; part 1 in #1719, part 2 on its branch, merged first
    acceptance:
      - "Given the shell's commands for the formats, when each change `formats.rs` keeps is asked (made, duplicated, renamed, changed, deleted, hidden, shown again, made the default), then it is written to the settings file, read back after a restart, and `formats_offered` returns it at once; a change `formats::Refused` refuses returns its reason and changes nothing; held by the shell's tests, red on main today (no command changes a format)"
      - "Given Settings' « Écoute et rédaction » tab, when it opens, then a « Formats » section lists the six built-in formats and the person's own in the order « Refaire… » offers them, the default marked, a hidden built-in one shown as hidden; with no format of their own, it says in one line what a format is and offers to make one; held by the e2e, red on main today"
      - "Given that section, when the person makes, duplicates, renames or changes a format (a name; one to six sections, each a title and what it holds; the one holding the actions), or deletes one after a confirmation (PDR-0008), then the list follows and « Refaire… » offers the result without a restart; a built-in format is duplicated, hidden and shown again, never renamed, changed or deleted; one is made the default, and the default is never hidden; a refused field is named beside it in both languages and what was typed is kept; held by the e2e"
      - "Given the editor, when a format is made or changed, then it says, without refusing the format, that a summary should not judge a person, as the built-in « Entretien » never does (#1309's follow-up: assessing a candidate or an employee is high-risk under the AI Act, Annex III 4); held by the e2e"
      - "Given the section, the editor and the confirmation, when axe-core reads them in both languages and both themes, then it finds no violation, every action is reached and done by keyboard, the confirmation holds the focus and Escape cancels it, and the layout audit finds no overlap (D157); held by the e2e"
      - "Given D201's formats drawing accepted, when the screens are compared with it, then they follow it; held by the e2e's shots, set beside the drawing in the pull request"
  - id: D218
    title: "Spike: how do Kitokey's screens look once it gets ready by itself and chooses an engine one way, drawn once and accepted before anything is built?"
    module: null
    state: ready
    acceptance:
      - "Given PDR-0012, PDR-0013, ADR-0025 and the decider's review of 2026-12-18, when the mock-up is made, then `docs/project/drawings/D218-kitokey-ready-by-itself/` holds, dated, its `board.html` (reading the shell's `ui/tokens.css` and `ui/components.css`) and a picture per screen in both themes, in French and English where the screen has words: Settings › Engines with its three blocks (transcription, voices, minutes); the minutes' model in two steps; « Refaire… »; the first run's three screens with the « Direction 1 » illustration; the download control (to fetch, fetching, cancelled, failed, on disk, deleted after a confirmation) and the sidebar while models arrive; a service « To set up »; the steps' progress after a recording; the recording bar; each with the states `ux.md` names that apply"
      - "Given the mock-up, when the decider reads it, then their answer is recorded in the pull request that freezes it, accepted or amended, before any deliverable that draws a screen is built; what they accept becomes those deliverables' layout, each citing the screen it builds; held by that answer"
  - id: D219
    title: "Kitokey writes the minutes on this computer with its own engine only: nothing of the shell looks for, prefers, installs or names Ollama"
    module: shell
    state: ready
    issues: ["#1460"]
    acceptance:
      - "Given an Ollama answering on 127.0.0.1:11434 with a model, and no server named in Settings, when a meeting's minutes are written on this computer, then `kitokey-llm` writes them and no request reaches port 11434; held by the shell's e2e (DQ) with a fake Ollama listening on the port `KITOKEY_OLLAMA` names and on 127.0.0.1:11434 when that port is free, red on main today"  # amended 2026-12-18 by D219's author: a running window is what prefers an engine, so the e2e holds it, not a unit test
      - "Given Ollama's address named by the person as their server, when the minutes are written, then they go to it through OpenAI's protocol as to any service, its models listed by `/v1/models`; held by the shell's tests with a fake server"
      - "Given `modules/shell/src`, `modules/shell/ui` and `modules/shell/tests`, when they are read, then no function, sentence, style or test names Ollama — its install invitation, its pull, its `/api/tags` listing, its words (`words.rs`'s « qwen3:8b … with an external engine » among them) and their tests are deleted, none left unreachable; held by a test of the shell that reads its sources, red on main today, and clippy's dead-code lint in the module's check"
      - "Given `docs/support.md`, `docs/privacy.md`, `docs/store/listing.md` and `docs/store/private-audience-test.md`, when they are read after the merge, then none says Kitokey uses, detects or needs Ollama, in either language; held by the sheet's scenario that reads them"
  - id: D220
    title: "Kitokey's own writer answers Kitokey only: a key drawn at each launch"
    module: shell
    state: ready
    issues: ["#1441"]
    acceptance:
      - "Given `kitokey-llm` started by the shell, when a request reaches it without that launch's key, then it is refused, `/health` alone answering, and `summary`, given the key, writes the minutes; held by the shell's tests against a stand-in that applies llama.cpp's key check, red on main today, and the sheet's explored row against the built `kitokey-llm`"  # amended 2026-12-18 by D220's author: the built server is not on the test machines
      - "Given two launches, when their keys are compared and the logs and the settings file read, then the keys differ and neither is written anywhere; held by the shell's tests"
  - id: D221
    title: "The default models arrive by themselves at the first start, and the list of models is read again when Settings opens, an older one refused"
    module: shell
    state: ready
    issues: ["#826"]
    acceptance:
      - "Given a first start with no model on disk, when the first screen (D218) is shown, then it says the total size to download and its primary button is « Download (x GB) », on the three systems; pressed once, the default transcription model, the « Recommended » minutes model and the voices' files are fetched in the background, from the signing worker then R2, Hugging Face when they refuse (D192), each kept only whole with the signed list's SHA-256, and a recording can start and end meanwhile; nothing else on that screen changes; held by the shell's tests against a local fake host, and the e2e"  # amended 2026-12-19, decided by the decider on the coordinator's recommendation: App Store Review Guidelines 4.2.3(ii), https://developer.apple.com/app-store/review/guidelines/, asks an app that downloads resources at initial launch to disclose the size and prompt first
      - "Given a download cancelled, or Kitokey quit during one, when it stops, then no partial file is taken for a model; a cancelled one comes back only on a click, one cut by quitting resumes at the next start; held by the shell's tests"
      - "Given Settings opened, when the signed list is read again, then no button asks it; a list signed with an older timestamp than the one held is refused, said once, and the held one kept; a newer one is taken; held by `tests/registry_fetch.rs` with a test key, red on main today"
      - "Given the merge, when `docs/privacy.md` is read in both languages, then its diagram and its table say the first start's downloads and Settings' read of the list, with their hosts, as ADR-0025 decision 8 and security rule 1 say them, and its date is the merge's; held by the sheet's scenario that reads it"
  - id: D222
    title: "A model's download is one control that becomes its own progress and can be cancelled, a model on disk can be deleted, no host is shown, and a service not set up says « To set up »"
    module: shell
    state: ready
    acceptance:
      - "Given a model to fetch, when it is drawn and fetched, then the control is D218's accepted one: its verb and pictogram with the size beside; pressed, the same box shows the progress in percent and size, with « Cancel »; announced as a progress bar; no host, address or file name on the screen; held by the e2e, its shots beside D218's in the pull request"
      - "Given a model on disk, when « Delete » is pressed, then a confirmation opens, « Cancel » focused, its button destructive (PDR-0008); confirmed, the file leaves the disk; the model in use says first that « Recommended » takes its place; held by the e2e and the shell's tests"
      - "Given downloads running, when the window is shown, then the sidebar says what is left and that recording already works, until they end; held by the e2e"
      - "Given no service set up, when the online card is drawn, then it says « To set up » in a neutral role, in both languages, and never « Key missing »; a server set up with no key is ready; held by `tests/words.rs` and the e2e, red on main today"
  - id: D223
    title: "Settings › Engines draws transcription, voices and minutes the same way: two cards, « On this computer » or « Online service or your server », the model inside"
    module: shell
    state: ready
    issues: ["#975"]
    acceptance:
      - "Given Settings › Engines, when it opens, then its three blocks are D218's accepted screen: two cards each for the transcription and the minutes, « On this computer » checked by default with its model menu opening on « Recommended »; the installed model said once; no minutes model in the transcription's block; the voices' block drawn like the two others, with « On this computer » alone until D239 is delivered; no « Refresh list » button; an address or a model's id only under « Advanced »; held by the e2e, its shots beside D218's, red on main today"
      - "Given a settings file that chose « Auto » for a step, when it is read, then the step is « On this computer », « Recommended »; a service the person named stays chosen; held by `tests/settings.rs`"
      - "Given the place where a key is kept, when it is said, then each system's own word is used: Keychain on macOS, keyring on Linux, Credential Manager on Windows, in both languages; held by `tests/words.rs` for each system"
      - "Given the change, when the shell's sources are read, then the three-card choice's code, sentences and styles are deleted, « Auto » offered as an engine nowhere; held by `tests/words.rs`, clippy's dead-code lint, and the sheet listing what was deleted"
  - id: D224
    title: "The minutes' model is chosen in two steps: where, then 3 to 5 model cards, every other model in a list, none made for code"
    module: shell
    state: ready
    acceptance:
      - "Given `modules/shell/registry/models.json`, when it is read, then it holds the curated minutes models, on this computer and for each service Settings offers, each with its size, its speed and its quality as keys whose sentences are in `words.rs`, one recommended per place; the registry's tests refuse an entry without them; `providers::RECOMMENDED` is gone from the code; held by `tests/registry.rs`"
      - "Given « Change model » in Settings' minutes block, when it is pressed, then D218's accepted cards step shows 3 to 5 cards with name, size, speed, quality and one « Recommended », and « Other models » lists the rest of what the engine offers, no model whose id names code (`code`, `coder`) among them; held by the e2e with a fake service listing twenty models, three of them for code, red on main today"
      - "Given a server of the person's own whose models the list does not curate, when the step opens, then its models are the list alone, the one in use selected; held by the e2e"
  - id: D225
    title: "« Refaire… » offers the same two cards, the meeting's model selected, and never asks an address or a key"
    module: shell
    state: ready
    issues: ["#969"]
    acceptance:
      - "Given a meeting's « Refaire… », when it opens, then it is D218's accepted screen: the two cards of PDR-0012, the meeting's engine and model selected, « Default » on the one Settings use; « Change model » opens D224's cards; no field takes an address or a key, and « Add a service… » opens Settings at the engine and comes back with the service offered; held by the e2e, red on main today"
      - "Given a meeting whose model is no longer offered, when its page is drawn, then it names the model that stands in and where it runs, « on this computer » or the service's name; held by the e2e, with Settings' model on this computer and then online"
      - "Given the change, when the shell's sources are read, then the dialog's former cards and their sentences are deleted; held by clippy's dead-code lint and the sheet listing what was deleted"
  - id: D226
    title: "« Recommended » is chosen for the machine: a computer with less memory gets a smaller minutes model of the signed list"
    module: shell
    state: ready
    acceptance:
      - "Given the signed list, when it is read, then each minutes model on this computer says the memory it needs; given a computer reporting less than Qwen3-8B's entry needs, « Recommended » is the smaller entry, and it is what the first start fetches (D221); held by the shell's tests, the memory stood in"
      - "Given the signed list, when it is read, then it holds three minutes models on this computer, Qwen3-4B, Qwen3-8B and Qwen3-14B (Q4_K_M, from Qwen's official repositories) — save one with a known defect of quality, seen in a run or reported, that does not depend on the computer, and the pull request then says so —, each with its bytes and SHA-256 read at the source and the memory it needs, calculated in writing (weights, context, margin); Qwen3-8B is « Recommended », and Qwen3-4B where the computer reports less memory than Qwen3-8B needs; held by the registry's tests, the memory stood in"  # amended 2026-12-22, decided by the decider: a measure on one machine no longer rules out a proven model
  - id: D227
    title: "The first run is three screens, each skippable: the promise while the models arrive, the sound checked by itself, ready"
    module: shell
    state: ready
    acceptance:
      - "Given a first start, when the first run opens, then it is D218's accepted three screens: the first starts the downloads by its button « Download (x GB) », their total size said first and nothing fetched before it is pressed (D221), or is skipped without them, and says, in positive words, that recording already works; no screen asks an engine, a confidentiality, a sharing or an after-a-recording question, nor shows a host, an address or a model's id; held by the e2e, red on main today"  # amended 2026-12-21, on the coordinator's word, so that it says what D221's criterion 1, as amended 2026-12-19, says; approved with D221's pull request
      - "Given the sound screen, when both meters have moved, then the check is done without a button pressed and the next is « Continue »; one silent, it says which and lets the person go on; held by the e2e with the recorder's stand-in"
      - "Given any screen, when « Skip » is pressed, then the next one shows, or the window opens ready; Settings offer to run the first run again; held by the e2e"
      - "Given a first summary written, when its page is drawn, then it offers once « Change what happens after a recording », opening Settings at that section; held by the e2e"
      - "Given the change, when the shell's sources are read, then the former first run's engine question, « It works » and « Details » are deleted; axe-core finds no violation in both languages and themes, every screen is done by keyboard, and the layout audit finds no overlap (D157); held by the e2e and clippy's dead-code lint"
  - id: D228
    title: "The first run's illustration is « Direction 1 », in the app's own voice colours, and « Les autres » wears one colour everywhere"
    module: shell
    state: ready
    acceptance:
      - "Given the first screen, when its illustration is drawn, then it is D218's accepted « Direction 1 »: two voices' sound bars and a document marked K, its colours read from `--color-voice-you` and `--color-voice-others` in both themes, no colour value of its own; held by `tests/look.rs`, which reads its rules"
      - "Given its animation, when the screen shows, then it stops within 5 s (WCAG 2.2.2), does not move under `prefers-reduced-motion`, and moves nothing else on arrival; held by the e2e, reduced motion emulated, and the layout audit"
      - "Given every mark of « Les autres » in the window — the legend, the waveform, the meters, the lines —, when its colour is read, then it is `--color-voice-others`; held by `tests/look.rs`, which names each rule"
  - id: D229
    title: "Windows testers install Kitokey from the Microsoft Store's private audience: a release builds the package Partner Center takes and keeps it with the release"
    module: install
    state: ready
    acceptance:
      - "Given a release (a tag, or `workflow_dispatch` naming one), when `windows-app.yml` runs, then it builds the MSIX with Partner Center's identity (D102), its version the release's with a fourth part 0, and attaches it with the certification kit's report to the GitHub release, not as a 7-day artefact; held by CI's Windows job, its run linked in the pull request"
      - "Given `docs/store/private-audience-test.md`, when it is read, then it says what a tester does with this cycle's build: sign in with the personal Microsoft account whose address the decider added (a work or school account cannot), install from the private link, record a call, get the minutes with nothing else to install, and answer in the issue it names; held by the sheet's scenario that reads it"
  - id: D134
    title: "The macOS app is built for the Mac App Store: sandboxed, its entitlements each with its reason, signed for distribution and uploaded by CI — the chain proven today without the account, the upload waiting on it"
    module: install
    state: ready          # back from cycle 13 (deferred) under its id, criteria unchanged, on the decider's word of 2026-12-18: Windows and macOS in this cycle for testers
    acceptance:
      - "Given CI's macOS job, when `macos-app.yml` builds the app, then it is sandboxed with the entitlements of a file of the repository — `com.apple.security.app-sandbox`, `com.apple.security.device.audio-input`, `com.apple.security.network.client`, and no other unless its reason is written —, each with its reason beside it, `codesign -d --entitlements :-` shows exactly those, and its `Info.plist` carries the microphone's and the system sound's usage sentences in Kitokey's words; held by CI's macOS job"
      - "Given the sandboxed app, when it starts on CI's runner, then its process lives 10 s without a crash and its helper programs start inside the sandbox; the microphone and the system's sound actually recorded by Kitokey in the sandbox are a person's, on the TestFlight build (*What needs a person*); held by CI's macOS job"
      - "Given an Apple distribution identity, its provisioning profile and App Store Connect API key secrets, when they are set, then the job signs the app with them, packages it with Xcode's tools as App Review 2.4.5 (ii) asks, and uploads it to App Store Connect, the build number with the commit in the run's summary; proven without the account by an identity the run makes, the signature checked with `codesign --verify --deep --strict`; when the secrets are not set, the upload is named in the run's summary as not run, and why; held by CI's macOS job"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: ready          # back from cycle 13 (deferred) under its id, criteria unchanged, on the decider's word of 2026-12-18: Windows and macOS in this cycle for testers
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D230
    title: "The recording bar is a pill: icon buttons of 32 px, one filled Stop, an opaque surface with a soft shadow"
    module: shell
    state: ready
    acceptance:
      - "Given the recording bar, when it is drawn, then it is D218's accepted bar: a pill whose radius is half its height, icon buttons of 32 px each with its tooltip (D207) and its accessible name, one primary action filled, « Stop » (D206), an opaque surface and a soft shadow from the design system's tokens, no transparency; held by `tests/look.rs` (no value outside the tokens) and the e2e's shots beside D218's"
      - "Given the change, when the styles are read, then the bar's rules live in `components.css`, the former ones in `window.css` deleted; axe-core finds no violation, its text 4.5:1 against its surface in both themes; held by `tests/look.rs` and the e2e"
  - id: D231
    title: "On Windows and macOS the bar opens where it was left, on a screen, kept by Tauri's window-state plugin"
    module: shell
    state: ready
    issues: ["#749"]
    acceptance:
      - "Given the bar moved on Windows or macOS, when Kitokey starts again, then it opens at that place, restored by `tauri-plugin-window-state` for the small window alone, its prior art and its licence and advisories in the pull request (`security.md`, a new dependency); `bar_at`, `bar_moved` and `on_a_screen` are deleted; held by the shell's tests on the Windows and macOS runners"
      - "Given the screen it was on gone, when Kitokey starts, then the bar opens whole on a screen present; held by the plugin's own behaviour, read in its sources and named in the pull request, and a tester's answer on a computer with two screens"
  - id: D232
    title: "The steps after a recording show as D218 drew them, each named, with the time left"
    module: shell
    state: ready
    acceptance:
      - "Given a recording ended, when the steps run, then the progress is D218's accepted screen: each step named — transcription, voices, minutes — with its pictogram, a check and the word once done, no logo, and the time left once a step has run 10 s; held by the e2e with fake steps, its shots beside D218's"
  - id: D233
    title: "No source file of the shell grows past 1000 lines, and the ones past it today only shrink"
    module: shell
    state: ready
    acceptance:
      - "Given `modules/shell`'s `src`, `ui`, `scripts` and `tests` sources, when the module's tests run, then each file is at most 1000 lines, but for the files a committed baseline names with their count of the day; a new file over 1000, or a named file over its count, fails; a named file under its count fails until its line is lowered or removed, so the list only shrinks, as ESLint's bulk suppressions do (pylint's `max-module-lines` default, 1000); held by a test of the shell, red on a stand-in file of 1001 lines"
      - "Given the layout the split follows, when `modules/shell/AGENTS.md` is read, then its internal conventions say it: one folder per area (`src/app/`, `src/words/`, `ui/window/`, `scripts/e2e/`), each file named after the screen or the responsibility it holds, none under about 100 lines, no catch-all such as `utils`; held by the review"
  - id: D234
    title: "The window's end-to-end scenarios live in one file per screen, the runner alone in `e2e_window.py`, the suite unchanged"
    module: shell
    state: ready
    acceptance:
      - "Given the split, when `scripts/e2e_only.py --asked` and `scripts/e2e_shards.py` run at main and at the head, then they give the same scenario names in the same order and the same shards; held by both outputs in the pull request and `tests/e2e_only.rs`, `tests/e2e_shards.rs`"
      - "Given a scenario or a helper moved to `scripts/e2e/`, when the diff is read with `git diff --color-moved`, then its lines are moved, not changed, but for imports and the paths the shell's tests read; the tests that run top-level names of `e2e_window.py` (`e2e_left`, `e2e_sections`, `e2e_ports`, `e2e_themed`, `e2e_entered`, `e2e_volume`, `e2e_tray`, `e2e_played`) read them where they now live; held by the shell's tests and the full end-to-end run green at the head"
      - "Given the split, when D233's test runs, then every file of `scripts/e2e/` is under 1000 lines and `e2e_window.py`'s baseline line is lowered to its new count; held by D233's test"
  - id: D235
    title: "The window's script is one classic script per screen, loaded in order, the page unchanged"
    module: shell
    state: ready
    acceptance:
      - "Given `ui/window.js` split into `ui/window/<screen>.js` (settings, meeting, bar, search, player, dialogs, gallery…), when `ui/index.html` loads them, then they are classic `defer` scripts in a fixed order sharing one scope, as `engines.js` and `first-run.js` are — not ES modules, which would hide the functions the end-to-end suite calls; held by the full end-to-end run and axe-core green at the head"
      - "Given the tests that read `ui/window.js` by path (`formats`, `model_said`, `meter`, `silence`, `words`, `look`, `toast`), when they run, then they read the files that now hold what they check, `silence` reading every script of the page; and the module's check runs `node --check` on every script of `ui/`, `first-run.js` included; held by the shell's tests and its check"
      - "Given the split, when the diff is read with `git diff --color-moved`, then functions are moved, not changed; held by the review and D233's test"
  - id: D236
    title: "`main.rs` holds the start alone, the commands one file per area, their names unchanged"
    module: shell
    state: ready
    acceptance:
      - "Given `src/main.rs`, when it is split, then the commands and their helpers live in `src/app/<area>.rs` (windows, meetings, minutes, settings, recording, models…), registered by path in `generate_handler!` with the same names, so no `invoke` of the page changes; `main.rs` keeps the start and the shared state; held by `cargo test`, clippy and the full end-to-end run green at the head"
      - "Given the tests that read `src/main.rs` as text (`main_thread`, `voices_wired`, `bar`, `canvas`), when they run, then they read the files that now hold their functions, the callers' search covering all of them; held by the shell's tests"
  - id: D237
    title: "The sentences live in one file per topic, each sentence and its key unchanged"
    module: shell
    state: ready
    acceptance:
      - "Given `src/words.rs` split into `src/words/` by topic (notices and menu, the window, failures, minutes and downloads) and re-exported by `pub use`, when the page's words and every sentence are produced in English and French, then each public function's output is byte for byte that of main, and `words::window` gives the same keys with the same values in each language, key order free to change; held by a comparison of `words::window`'s JSON as a map and of each public function's output at main and at the head, in the pull request, and the shell's tests"
      - "Given `tests/words.rs`, which reads `src/words.rs` as text, when it runs, then it reads every file of `src/words/` with the same rules (the voice guide, `NOT_SAID`, `WITHOUT_COMMENT`); held by the shell's tests"
  - id: D238
    title: "The voices can be told apart by an online service, pyannoteAI, behind the interface the local engine uses, the contract unchanged"
    module: transcription
    state: ready          # entered 2026-12-22, decided by the decider, as a choice of the person's
    acceptance:
      - "Given a meeting whose `voices.json` holds a number of 2 or more, when the voices step runs with the service's address and model, its key read from the environment as transcription's is (ADR-0013), then the service is asked for that number of voices, its turns go through the one alignment, and `voices.json` is valid `voices/v1` naming the service and its model; `transcript.jsonl` is the same byte for byte and no file of `contracts/voices/v1` changes; held by the module's tests against a fake service, red on main today"
      - "Given every request the fake service and its upload address received, when they are read, then they hold the call's track and the number of voices alone: no sound of the microphone's track, no name, title, context, transcript nor folder name; the key goes to the service's address only, never to the upload address, a file or a log; an address without TLS is refused unless it is this computer's; held by the module's tests"
      - "Given the service's answer read, or the job failed, when the step ends, then it has asked the service to delete the uploaded sound and the job's result; a deletion refused is logged and does not undo the voices told; given no answer in time, it asks for the same deletions, and one refused because the job still runs (HTTP 409) is logged and not asked again: the service deletes the sound itself within 48 hours, as it does when the step is stopped midway; held by the module's tests, the fake service answering 409"
      - "Given a service that tells another number of voices than the one asked, when the step ends, then the voices are written as told, and the program's `written` line says how many there are, the service's own warning noted in the log without its text; held by the module's tests"
      - "Given a key refused, no subscription, too many requests, no answer in time, a failed job or an answer that cannot be read, when the step ends, then it fails with a reason of its own for each, `voices.json` keeps the number given and the transcript is whole; run again, it tells the voices; held by the module's tests"
  - id: D239
    title: "Settings › Engines offers the online service for the voices, its warning read first, its key in the system's keyring"
    module: shell
    state: ready          # entered 2026-12-22, decided by the decider, as a choice of the person's; after D223 and D238
    acceptance:
      - "Given Settings' voices block, when it opens, then its second card is D218's board 1 but for two sentences — its title says « Online service », no address of the person's own being offered, and « Only the sound leaves. » says that the call's sound and the number of voices leave —, « On this computer » still checked by default and « To set up » while no key is kept; held by the e2e, its shots beside D218's, red on main today"
      - "Given the service chosen, when it is not agreed yet, then a warning says, before the choice takes effect and anything is sent, that the call's sound — the other participants' voices — and the number of voices are sent, never the microphone's sound nor a name, names the service and its hosts, says that the sound is kept in the EEA and may be processed outside it, and that Kitokey asks for the sound and the result to be deleted at once, the service deleting them itself within 48 and 24 hours otherwise; declined, the voices stay told on this computer and no request leaves; held by the e2e with a fake service and `tests/words.rs` in both languages"
      - "Given a meeting said confidential, when its voices are told, then they are told on this computer whatever Settings chose, and the fake service receives nothing (D60); held by the shell's tests and by the e2e"
      - "Given the service failing for any of D238's reasons, when the meeting's page is shown, then it says so in one sentence with what to do, the transcript is whole, its lines keep « Les autres » and the step can be run again; nothing is sent to another place instead; the sentence is announced without moving the focus (WCAG 4.1.3); held by the e2e"
      - "Given another number of voices told than the one asked, when the meeting's page is shown, then it says both numbers in one sentence; held by the e2e with the fake service"
      - "Given the key, when it is kept, then it is in the system's keyring under an account of its own and nowhere in the settings file or the logs; held by the shell's tests"
      - "Given the merge, when `docs/privacy.md` and `docs/store/listing.md` are read in both languages, then the first names the service, its hosts, what is sent and how long it is kept, and the second says nothing it makes untrue; held by the sheet's scenario that reads them"
      - "Given the card, the key's field and the warning, and the failure's sentence on the meeting's page, when axe-core reads them in both languages and themes, then it finds no violation, each is done by keyboard, the focus goes into the warning as it opens and back to the control that opened it as it closes (WCAG 2.4.3), and the layout audit finds no overlap (D157); held by the e2e"
---

# Cycle 19 — Kitokey ready by itself

> The framework's words: `.nstack/handbook/glossary.md`.

> Proposed by the cycle-19 framer on 2026-12-18 from the decider's review of the app, an independent UX audit of it
> and the coordinator's consolidation, all of the same day. The decider accepted it the same day in their
> conversation with the coordinator, with its decisions: [PDR-0012](../../pdr/0012-an-engine-is-chosen-in-two-places-the-same-way-everywhere.md),
> [PDR-0013](../../pdr/0013-the-first-run-is-three-screens-and-kitokey-gets-ready-by-itself.md),
> [ADR-0025](../../adr/0025-kitokey-runs-its-own-engines-and-fetches-their-default-models-itself.md), and security rule 1
> amended. On their word of the same day, every screen is drawn first in one mock-up they accept (D218), so that each
> is built once.

```mermaid
flowchart LR
    D218["D218 the mock-up,<br/>accepted, frozen"]:::draw
    subgraph A["Lots A: the local proven"]
      A1["A1 · D219 D220<br/>own writer, no Ollama"]:::lot
      A2["A2 · D221 D222<br/>models by themselves,<br/>the download control"]:::lot
    end
    subgraph B["Lots B: one engine choice"]
      B1["B1 · D223 D224<br/>Settings, model cards"]:::lot
      B2["B2 · D225 D226<br/>Refaire, Recommended"]:::lot
    end
    C["C · D227 D228<br/>first run, illustration"]:::lot
    W["W · D229 D134 D140<br/>Windows and Mac testers"]:::ship
    E["E · D230 D231 D232<br/>the bar, the steps"]:::later
    R["R · D233 to D237<br/>the shell's big files split"]:::clean
    S["S · D202 D208 D130<br/>from cycle 18, merged first"]:::carried
    V["V · D238 then D239<br/>voices by an online service"]:::online
    S --> R
    R --> A1
    R --> B1
    R --> C
    R --> E
    A1 --> A2 --> C
    A1 --> B1 --> B2
    B1 --> V
    D218 -.-> A2
    D218 -.-> B1
    D218 -.-> C
    D218 -.-> E
    classDef draw fill:#92400e,color:#fff
    classDef lot fill:#065f46,color:#fff
    classDef ship fill:#1e3a8a,color:#fff
    classDef later fill:#374151,color:#fff
    classDef clean fill:#5b21b6,color:#fff
    classDef carried fill:#115e59,color:#fff
    classDef online fill:#9f1239,color:#fff
```

**Legend** — amber: the drawing every screen waits on · green: the lots that make Kitokey ready by itself · blue:
the testers' builds, independent · grey: the window's polish, first to cut · violet: the shell's big files split
first, behaviour unchanged · teal: cycle 18's three, carried with their pull requests open · crimson: what sends the
call's sound out, only on the person's choice; its D238 alone does not wait for B1. A plain arrow: merged
before; dotted: built to its accepted screens.

## Goal

The decider's review of 2026-12-18 found what a buyer sees first: a first run that asks who writes the summaries,
shows `localhost:11434` and an orange « Key missing », and needs Ollama or a 5 GB click before any minutes; Settings
that offer three cards for two places, drawn two ways; a « Refaire… » of more than ten cards. The promise sold,
nothing leaves this computer (PDR-0009), is true and the screens make it doubtful. This cycle makes Kitokey ready by
itself on its own engines, gives the engine one shape everywhere, cuts the first run to three screens, and puts the
result in testers' hands on Windows and macOS. Every screen is drawn first, once, in D218.

Every deliverable cleans as it goes: what it replaces — code, sentences, styles, tests, documents — is deleted or
brought current in its own pull request, never left unreachable or said twice (the decider, 2026-12-18).

## Lots proposed

A lot is up to 4 deliverables of one module, one pull request inside the 800-line budget, one verifier (the team's
practice since cycle 15). Sizes are the framer's estimates; who takes a lot is a hold (`nstack claim`).

| Lot | Deliverables | Module | What they share | Expected size |
|---|---|---|---|---|
| S (from cycle 18) | D202, D208, D130 | shell | their pull requests open at cycle 18's closure: #1722, #1720, #1719, and the parts on their branches | as built in cycle 18 |
| drawing (no pull request of code) | D218 | none | every screen of the cycle, in one mock-up | a drawing |
| A1 | D219, D220 | shell | the one writer on this computer; mostly deletions | 800 lines, most of them deleted |
| A2 | D221, D222 | shell | models arriving, cancelled, deleted, said | 750 lines |
| B1 | D223, D224 | shell | Settings' engines and the minutes' model cards | 750 lines |
| B2 | D225, D226 | shell | « Refaire… », « Recommended » for the machine | 500 lines |
| C | D227, D228 | shell | the first run | 650 lines |
| W | D229, D134, D140 | install | the builds testers install | 500 lines |
| E | D230, D231, D232 | shell | the bar and the steps' progress | 500 lines |
| R1 | D233 | shell | the size limit | one pull request (#1750) |
| R | D234, D235, D236, D237 | shell | the end-to-end suite, the page's script, `main.rs`, the sentences split | one pull request, lines moved; over budget, mechanical |
| V1 | D238 | transcription | the online engine behind `Diarizer` | 500 lines |
| V2 | D239 | shell | the voices' online card; the coordinator names the shell lot it joins | 450 lines |

Order: D202, D208 and D130, carried from cycle 18 with their pull requests open, merge first, before R1 or R splits a
file they change. Then R1, then R: its four splits on one branch, one pull request, one sheet and one attest (the decider,
2026-12-20: one pull request per lot), merged while no open pull request changes a file it splits; a lot that touches a
file branches after the split is merged. D218 first, the coordinator's mock-up, answered by the decider before any screen is built. A1 starts the first
day (no screen of its own) and merges before A2 and B1; A2's D221 needs no screen and starts after A1, its D222 once
D218 is answered. B2 after B1. C after A2 (it shows A2's downloads). W is independent and starts the first day. E
needs D218, and D232 needs D202 merged. V1 is another module and waits for no lot; V2
comes after V1 and B1. Six shell lots share the window's end-to-end slot: A1, A2, B1 and C take it first.

## Deliverables

### D202, D208, D130

Back from cycle 18 under their ids, criteria unchanged, deferred at its early closure of 2026-12-18 with their pull
requests open (#1722, #1720, #1719): they waited only their merge turn, and cycle 19's independent lots started
without waiting for them. Their notes stay in cycle 18's file, D201's drawings are their layout as there; their holds
ended with cycle 18, and their authors take them again here (`nstack claim`).

### D218

A drawing, frozen once answered (`framing.md` §2), as D201 was. The coordinator makes the mock-up on the decider's
word of 2026-12-18 and freezes the accepted round in the folder; a new round is a new folder. The decider's review
and the audit's verdicts are its brief: the illustration « Direction 1 » (`new_flow`), the market's download bar
(`download_bar`, #1544's), the auditor's two-card choice, the cards step of 3 to 5. Screen-level details live in the
drawing, not here: the criteria of D222 to D232 hold behaviour and cite the drawing.

### D219

ADR-0025 decisions 1 and 8. About 340 lines of the shell name Ollama today; A1 may pass 800 lines in deletions alone,
the over-budget label then placed by the coordinator as for any mechanical change. `summary`'s reading of an Ollama
server's window stays: another module, and protocol compatibility for a server the person names, not a preference.
#1460 is covered: its card goes.

### D220

#1441's mitigation, llama.cpp's own `--api-key`. The key reaches `summary` as a service's key does today; no contract
changes.

### D221

ADR-0025 decisions 2, 5 and 8, and security rule 1 as this cycle's framing amends it. #826 joins it because a list read
with no gesture makes a rollback reachable without one: the timestamp minisign already signs (trusted comment) is
compared, no new format. The voices' files come from D200's registry entry.

### D222

Apple HIG, *Progress indicators* (read 2026-12-18): a determinate indicator, a Cancel button. The bar is #1544's
market bar, which the decider asked for in their review. « To set up » is the audit's 3d: `ui/engines.js:55,70`.

### D223

PDR-0012 decisions 1, 2, 5 and 6. #975's choice is the framer's, to confirm with this cycle: each system's own word,
as the issue's option 2 and each platform's guide name it. The list's read moves to D221.

Two departures from D218's screen 1, decided by the coordinator on 2026-12-22. The transcription's second card says
« The meeting's sound and its context leave. », where the drawing says that only the sound does: the context the person
wrote is sent too (`docs/privacy.md`, *A service to transcribe*), and the drawing's sentence promised less than what
leaves. The minutes' card keeps its sentence. « After a recording » stays in the tab, under the engines: its own tab,
which the drawing shows, comes with D224 and D225.

### D224

PDR-0012 decision 3 and ADR-0025 decision 4. The curated list is the signed one: adding a card is the decider's
signature, as any model. Speed and quality are keys with sentences, as ADR-0010's `recommended` and `faster`.

### D225

PDR-0012 decision 4, Apple HIG *Modality* (read 2026-12-18). #969 joins it: with one engine choice everywhere, a
meeting says where its stand-in runs. It replaces the « Refaire » dialog's rows the design backlog named (2026-11-30).

### D226

ADR-0025 decision 3, the audit's 1d. Its second criterion was amended on 2026-12-22, decided by the decider: it asked
that a smaller model pass the minutes' bench on one laptop before it is listed. One laptop does not stand for the
computers Kitokey is sold for, so a time measured on it no longer removes a model. A known defect of quality, seen in
a run or reported, that does not depend on the computer still does: gemma-3-4b stays out (it repeats itself and gives
no valid time). No run of the bench is asked for each model: the market has tried them. Not measured:
Qwen3-14B has never been run by the project. The files in the bucket and the list's signature are the decider's
gestures (*What needs a person*).

### D227

PDR-0013. « Add a channel » at the first « Partager » already exists (D121); « Change what happens after a recording »
is the only offer added after a first use.

### D228

PDR-0013 decision 5 and PDR-0008 decision 1: the app's voice tokens are blue for « Vous », teal in the light theme and
golden amber in the dark one for « Les autres ». « Direction 1 » draws the others in a teal close to the light token;
it takes the tokens, so one colour code holds in both themes. The audit saw a green legend beside amber bars (5d): the
third criterion holds every mark.

### D229, D134, D140

The decider put Windows and macOS in this cycle on 2026-12-18 so that testers can install them. Windows: D102 gave the
package Partner Center's identity (cycle 15); a private audience sees and installs only through its private link,
signed in with a personal Microsoft account, and pays the price set
([Microsoft, *Visibility options*](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/visibility-options),
read 2026-12-18). macOS: D134 and D140 come back from cycle 13 under their ids, criteria unchanged; D134 is proven
without Apple's account, D140's upload waits on it. TestFlight takes up to 100 internal testers and 10,000 external,
the first external build reviewed, each build tested 90 days
([Apple, *TestFlight overview*](https://developer.apple.com/help/app-store-connect/test-a-beta-version/testflight-overview/),
read 2026-12-18). D139 (the Store's trial) stays deferred: testers do not buy.

### D230 to D232

The audit's 6a and 6b; 6c's transparency is refused for now (no reliable blur under WebKitGTK, contrast not
guaranteed; NN/g on glassmorphism, Apple HIG *Materials*, cited by the audit, not reopened), on the decider's word of
2026-12-18. #749 joins E because testers on Windows and macOS are the first to run that code. #936 stays open: its
other points are not the bar's shape. D232 adds to D202 (cycle 18) only what D218 changes and the time left (NN/g,
progress indicators, cited by the audit).

### D233 to D237

Added on the decider's word of 2026-12-18: a 24 000-line file is not acceptable, the code must be structured and
readable, big files cost the agents' context; split by the field's conventions, behaviour unchanged, no files
scattered. The four files: `scripts/e2e_window.py` (24 076 lines), `ui/window.js` (8 757), `src/main.rs` (6 592),
`src/words.rs` (5 041), against about 1000 for the largest of the other modules. Prior art, read the same day:
ESLint's `max-lines` with bulk suppressions and pylint's `max-module-lines` for the limit (Clippy's `too_many_lines`
counts a function, not a file); the Rust Book's thin `main.rs` and Tauri v2's commands in modules; classic scripts
kept, the end-to-end suite calling the page's functions; Selenium's page objects for the suite's helpers; Fluent's
per-feature catalogues for the sentences. D233 in its own pull request, the four splits in one (lot R), lines moved
only: its size is the files', under the `over-budget` label, read with `git diff --color-moved`. The split is mechanical: its author works at a lighter
model's cost; its verifier is one of the team's.

### D238, D239

Added on 2026-12-22, decided by the decider in their conversation with the coordinator: telling the voices apart
online enters the cycle at the person's choice, as transcription and the minutes have it; the end date does not move.
ADR-0023 left the place (« a diarization service » behind `Diarizer`), PDR-0011 decision 6 the warning. D223 draws the
voices' block with « On this computer » alone until D239 adds the second card. A meeting's « Refaire… » follows Settings
for the voices; a choice per meeting is not in D239.

One service first, **pyannoteAI**, `precision-3` *(framer, to confirm)*. Both read at the source on 2026-12-22:

| | pyannoteAI | Mistral, Voxtral Mini Transcribe 3 |
|---|---|---|
| Takes the number of voices, which Kitokey asks | Yes, `numSpeakers`; a warning when it cannot honour it [1] | No such field found [5] |
| What it returns | Turns only, also without overlap (`exclusive`) [1]: what `Diarizer` answers | A transcript, its segments with a speaker, a field given as optional [5]: the call transcribed a second time |
| Longest audio | 24 h, 1 GiB [2] | 3 h, said for the version before [6] |
| Where | API and storage in the EEA; the computing in any region by default, in the EEA only once the person sets it in their account [3] | Any location by default; an EU address exists, transcription there not confirmed [7] |
| Kept | Sound 48 h at most, result 24 h, both deletable at once [3] | No period of its own for the sound: personal data for the agreement's duration [9]; zero retention excludes preview models, which this one is [8] |
| Trains on it | Never [3] | Allowed on personal data by its addendum unless the customer opts out [9] |
| Price | about 0.11 € an hour, in a plan from 19 € a month [4] | $0.21 an hour, no plan found [10] |

Against pyannoteAI: a monthly plan, one more account to open, and a region of computing Kitokey can neither set nor
read, so the warning says the sound, stored in the EEA, may be processed outside it. Not measured by the project: its quality on French calls.

Sources: [1] [diarize](https://docs.pyannote.ai/api-reference/diarize) ·
[2] [file limits](https://docs.pyannote.ai/file-limits) · [3] [data retention](https://docs.pyannote.ai/data-retention) ·
[4] [pricing](https://www.pyannote.ai/pricing) ·
[5] [transcriptions](https://docs.mistral.ai/api/endpoint/audio/transcriptions) ·
[6] [Voxtral Transcribe 2](https://mistral.ai/news/voxtral-transcribe-2) ·
[7] [regional inference](https://docs.mistral.ai/inference/regional-inference) ·
[8] [zero data retention](https://docs.mistral.ai/admin/monitor-comply/zero-data-retention),
[the model](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-0) ·
[9] [data processing addendum](https://legal.mistral.ai/terms/data-processing-addendum), §2.3 ·
[10] [pricing](https://docs.mistral.ai/inference/pricing).

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve, on the forge, the pull request that closes cycle 18 and starts this one (#1727); PDR-0012, PDR-0013, ADR-0025, the four records they amend and security rule 1 were approved with #1710 |
| D202 | the decider | later, on your word: record a real call of three or more people, give the number, and say in #129 whether the voices read right |
| D218 | the decider | read the mock-up the coordinator sends and answer in its pull request: accepted, or what to change; nothing that draws a screen is built before |
| D221, D224, D226 | the decider | once the author pushes a changed `modules/shell/registry/models.json`, sign it in your own terminal with the command the author gives in the pull request, as for D200's list; put each new model file in the bucket with the upload script the coordinator hands you |
| D239 | the decider | open a trial account at [pyannoteAI](https://dashboard.pyannote.ai), create an API key, and run in your own terminal the command the author gives, which asks for an upload address and prints its host alone: it sends no sound, and the key stays with you |
| D229 | the decider | in [Partner Center](https://partner.microsoft.com/dashboard), Kitokey → *Start your submission* → *Packages*: upload the MSIX attached to the release; *Pricing and availability* → *Visibility* → *Private audience* → *Create a new group* with each tester's personal Microsoft account address; submit; once published, send testers the link of *App identity* → *URL if your app is only visible to certain people* |
| D140 | the decider | say to the coordinator whether Apple validated the developer account; once it is: in App Store Connect, *Users and Access* → *Integrations* → *App Store Connect API* → generate a key (role App Manager), and give the key, the distribution certificate and the provisioning profile as the repository secrets D134 names; then *TestFlight* → a group of internal testers |
| D229, D140, D231 | the testers | install from the private link or TestFlight, record a real call, check the minutes come with nothing installed, and answer in #482 (Windows) or #426 (Mac) |

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| D218's answer comes late | the decider | D222 to D232's screens; A1, D221, D220 and W go on | the cycle's third day |
| Apple's validation of the developer account (created 2026-11-29) | Apple | D140's upload, D134's signing with a real identity | none given; D140 deferred again if not by the cycle's fifth day |
| Partner Center's certification of the private-audience submission | Microsoft | testers on Windows | days, known at submission |
| App Review reads downloaded models against 2.4.5 (iv) | Apple | the first external TestFlight build | at its review |
| The address pyannoteAI has the sound uploaded to is not in its documentation | the decider's trial key (*What needs a person*) | D239's warning and `docs/privacy.md`, which name every host; D238 goes on | before D239's pull request |
| A1 over 800 lines in deletions | the budget | A1's single pull request | A1's first day |

## Out of scope

A native window material for the bar (Mica, vibrancy); one illustration per first-run screen; an engine question,
sharing or « after a recording » in the first run; the Mac App Store's trial (D139); a
confidential meeting written online (#1335); `summary`'s handling of an Ollama server's window.

## Later

- One illustration per first-run screen, in « Direction 1 »'s family (the audit's 2d, P3).
- The bar's native material where the system gives it, once Tauri's per-system support is read (6c).
- D139, the Mac App Store's trial, before the paid release on macOS.
- The rest of #936: playback speed, the double header under GNOME, the bar's first frame.
- The design backlog's other lines; gemma-4-12B against Qwen3-8B on the minutes' bench (cycle 18's *Later*).

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: two weeks *(framer, to confirm)*. At the circuit breaker, cut in this order: D231, D230, D232,
   D226, D239 then D238 — both when D239 is cut before D238 is merged, which alone gives the person nothing —
   *(framer, to confirm)*, D140 (deferred again without Apple's validation), D228's third criterion, D224 (the model then chosen in the
   card's menu), D225's second criterion.
2. #975: each system's own word for where a key is kept *(framer, to confirm)*.
3. PDR-0012 decision 5: « modèle » said again for the AI chosen inside an engine, amending PDR-0008 decision 5 — the
   framer's reading of the decider's « model cards » *(to confirm)*.
4. The private audience pays the price set (Microsoft): the decider sets « Free » for the testers' submission, or
   testers run on the trial (PDR-0005).

## Closure

<Written at the end.>

**Documents brought current:** <at closure>
