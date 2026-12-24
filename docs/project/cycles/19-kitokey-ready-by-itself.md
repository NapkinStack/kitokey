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
    state: accepted          # back from cycle 18 (deferred at its early closure, 2026-12-18) under its id, criteria unchanged; part (a) in #1722, part (b) on its branch, merged first
    acceptance:
      - "Given a recording just ended whose call's track holds a segment and whose voices step is on, when the window shows the meeting, then it asks once, without blocking anything, how many people spoke (1, 2, 3, 4, 5 or more), the answer kept with the meeting and changeable later from the meeting's page; ignored, nothing is split and the lines keep « Les autres »; held by the e2e"
      - "Given a `voices.json` read as D200 says, when the meeting's page draws the lines of the call's track, then each shows its voice as « Voix 1 », « Voix 2 »… in both languages, and naming one voice names all its lines (D113); held by the e2e with a fake voices step"
      - "Given the screens of the question, the lines and Settings' step, when axe-core reads them in both languages and themes, then it finds no violation, the question is reachable and answered by keyboard, and the layout audit finds no overlap (D157); held by the e2e"
      - "Given D201's drawing accepted, when the screens are compared with it, then they follow it; held by the e2e's shots, set beside the drawing in the pull request"
  - id: D208
    title: "« À propos » opens the components' licences shipped with Kitokey, with no network"
    module: shell
    state: accepted          # back from cycle 18 (deferred at its early closure, 2026-12-18) under its id; its criterion amended by #1720 (#1716); #1720, merged first
    acceptance:
      - "Given Kitokey installed from its package on Linux (`/usr/share/licenses/kitokey/`), macOS (`Contents/Resources/`) or Windows (the notices `windows/notices.py` lays), when « Licences des composants » is pressed, then the shell opens the notice installed beside it, and the GitHub address only when none is found (a build run from the tree); held by the shell's tests on each layout, the paths as modules/install's README lays them; closes #1331"
  - id: D130
    title: "The formats a summary is written in are managed in Settings: made, duplicated, renamed, changed, deleted, the built-in ones hidden only, one the default"
    module: shell
    state: accepted          # back from cycle 18 (deferred at its early closure, 2026-12-18) under its id, criteria unchanged; part 1 in #1719, part 2 on its branch, merged first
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
    state: accepted
    acceptance:
      - "Given PDR-0012, PDR-0013, ADR-0025 and the decider's review of 2026-12-18, when the mock-up is made, then `docs/project/drawings/D218-kitokey-ready-by-itself/` holds, dated, its `board.html` (reading the shell's `ui/tokens.css` and `ui/components.css`) and a picture per screen in both themes, in French and English where the screen has words: Settings › Engines with its three blocks (transcription, voices, minutes); the minutes' model in two steps; « Refaire… »; the first run's three screens with the « Direction 1 » illustration; the download control (to fetch, fetching, cancelled, failed, on disk, deleted after a confirmation) and the sidebar while models arrive; a service « To set up »; the steps' progress after a recording; the recording bar; each with the states `ux.md` names that apply"
      - "Given the mock-up, when the decider reads it, then their answer is recorded in the pull request that freezes it, accepted or amended, before any deliverable that draws a screen is built; what they accept becomes those deliverables' layout, each citing the screen it builds; held by that answer"
  - id: D219
    title: "Kitokey writes the minutes on this computer with its own engine only: nothing of the shell looks for, prefers, installs or names Ollama"
    module: shell
    state: accepted
    issues: ["#1460"]
    acceptance:
      - "Given an Ollama answering on 127.0.0.1:11434 with a model, and no server named in Settings, when a meeting's minutes are written on this computer, then `kitokey-llm` writes them and no request reaches port 11434; held by the shell's e2e (DQ) with a fake Ollama listening on the port `KITOKEY_OLLAMA` names and on 127.0.0.1:11434 when that port is free, red on main today"  # amended 2026-12-18 by D219's author: a running window is what prefers an engine, so the e2e holds it, not a unit test
      - "Given Ollama's address named by the person as their server, when the minutes are written, then they go to it through OpenAI's protocol as to any service, its models listed by `/v1/models`; held by the shell's tests with a fake server"
      - "Given `modules/shell/src`, `modules/shell/ui` and `modules/shell/tests`, when they are read, then no function, sentence, style or test names Ollama — its install invitation, its pull, its `/api/tags` listing, its words (`words.rs`'s « qwen3:8b … with an external engine » among them) and their tests are deleted, none left unreachable; held by a test of the shell that reads its sources, red on main today, and clippy's dead-code lint in the module's check"
      - "Given `docs/support.md`, `docs/privacy.md`, `docs/store/listing.md` and `docs/store/private-audience-test.md`, when they are read after the merge, then none says Kitokey uses, detects or needs Ollama, in either language; held by the sheet's scenario that reads them"
  - id: D220
    title: "Kitokey's own writer answers Kitokey only: a key drawn at each launch"
    module: shell
    state: accepted
    issues: ["#1441"]
    acceptance:
      - "Given `kitokey-llm` started by the shell, when a request reaches it without that launch's key, then it is refused, `/health` alone answering, and `summary`, given the key, writes the minutes; held by the shell's tests against a stand-in that applies llama.cpp's key check, red on main today, and the sheet's explored row against the built `kitokey-llm`"  # amended 2026-12-18 by D220's author: the built server is not on the test machines
      - "Given two launches, when their keys are compared and the logs and the settings file read, then the keys differ and neither is written anywhere; held by the shell's tests"
  - id: D221
    title: "The default models arrive by themselves at the first start, and the list of models is read again when Settings opens, an older one refused"
    module: shell
    state: accepted
    issues: ["#826"]
    acceptance:
      - "Given a first start with no model on disk, when the first screen (D218) is shown, then it says the total size to download and its primary button is « Download (x GB) », on the three systems; pressed once, the default transcription model, the « Recommended » minutes model and the voices' files are fetched in the background, from the signing worker then R2, Hugging Face when they refuse (D192), each kept only whole with the signed list's SHA-256, and a recording can start and end meanwhile; nothing else on that screen changes; held by the shell's tests against a local fake host, and the e2e"  # amended 2026-12-19, decided by the decider on the coordinator's recommendation: App Store Review Guidelines 4.2.3(ii), https://developer.apple.com/app-store/review/guidelines/, asks an app that downloads resources at initial launch to disclose the size and prompt first
      - "Given a download cancelled, or Kitokey quit during one, when it stops, then no partial file is taken for a model; a cancelled one comes back only on a click, one cut by quitting resumes at the next start; held by the shell's tests"
      - "Given Settings opened, when the signed list is read again, then no button asks it; a list signed with an older timestamp than the one held is refused, said once, and the held one kept; a newer one is taken; held by `tests/registry_fetch.rs` with a test key, red on main today"
      - "Given the merge, when `docs/privacy.md` is read in both languages, then its diagram and its table say the first start's downloads and Settings' read of the list, with their hosts, as ADR-0025 decision 8 and security rule 1 say them, and its date is the merge's; held by the sheet's scenario that reads it"
  - id: D222
    title: "A model's download is one control that becomes its own progress and can be cancelled, a model on disk can be deleted, no host is shown, and a service not set up says « To set up »"
    module: shell
    state: accepted
    acceptance:
      - "Given a model to fetch, when it is drawn and fetched, then the control is D218's accepted one: its verb and pictogram with the size beside; pressed, the same box shows the progress in percent and size, with « Cancel »; announced as a progress bar; no host, address or file name on the screen; held by the e2e, its shots beside D218's in the pull request"
      - "Given a model on disk, when « Delete » is pressed, then a confirmation opens, « Cancel » focused, its button destructive (PDR-0008); confirmed, the file leaves the disk; the model in use says first that « Recommended » takes its place; held by the e2e and the shell's tests"
      - "Given downloads running, when the window is shown, then the sidebar says what is left and that recording already works, until they end; held by the e2e"
      - "Given no service set up, when the online card is drawn, then it says « To set up » in a neutral role, in both languages, and never « Key missing »; a server set up with no key is ready; held by `tests/words.rs` and the e2e, red on main today"
  - id: D223
    title: "Settings › Engines draws transcription, voices and minutes the same way: two cards, « On this computer » or « Online service or your server », the model inside"
    module: shell
    state: accepted
    issues: ["#975"]
    acceptance:
      - "Given Settings › Engines, when it opens, then its three blocks are D218's accepted screen: two cards each for the transcription and the minutes, « On this computer » checked by default with its model menu opening on « Recommended »; the installed model said once; no minutes model in the transcription's block; the voices' block drawn like the two others, with « On this computer » alone until D239 is delivered; no « Refresh list » button; an address or a model's id only under « Advanced »; held by the e2e, its shots beside D218's, red on main today"
      - "Given a settings file that chose « Auto » for a step, when it is read, then the step is « On this computer », « Recommended »; a service the person named stays chosen; held by `tests/settings.rs`"
      - "Given the place where a key is kept, when it is said, then each system's own word is used: Keychain on macOS, keyring on Linux, Credential Manager on Windows, in both languages; held by `tests/words.rs` for each system"
      - "Given the change, when the shell's sources are read, then the three-card choice's code, sentences and styles are deleted, « Auto » offered as an engine nowhere; held by `tests/words.rs`, clippy's dead-code lint, and the sheet listing what was deleted"
  - id: D224
    title: "The minutes' model is chosen in two steps: where, then 3 to 5 model cards, every other model in a list, none made for code"
    module: shell
    state: accepted
    acceptance:
      - "Given `modules/shell/registry/models.json`, when it is read, then it holds the curated minutes models, on this computer and for each service Settings offers, each with its size, its speed and its quality as keys whose sentences are in `words.rs`, one recommended per place; the registry's tests refuse an entry without them; `providers::RECOMMENDED` is gone from the code; held by `tests/registry.rs`"
      - "Given « Change model » in Settings' minutes block, when it is pressed, then D218's accepted cards step shows 3 to 5 cards with name, size, speed, quality and one « Recommended », and « Other models » lists the rest of what the engine offers, no model whose id names code (`code`, `coder`) among them; held by the e2e with a fake service listing twenty models, three of them for code, red on main today"
      - "Given a server of the person's own whose models the list does not curate, when the step opens, then its models are the list alone, the one in use selected; held by the e2e"
  - id: D225
    title: "« Refaire… » offers the same two cards, the meeting's model selected, and never asks an address or a key"
    module: shell
    state: accepted
    issues: ["#969"]
    acceptance:
      - "Given a meeting's « Refaire… », when it opens, then it is D218's accepted screen: the two cards of PDR-0012, the meeting's engine and model selected, « Default » on the one Settings use; « Change model » opens D224's cards; no field takes an address or a key, and « Add a service… » opens Settings at the engine and comes back with the service offered; held by the e2e, red on main today"
      - "Given a meeting whose model is no longer offered, when its page is drawn, then it names the model that stands in and where it runs, « on this computer » or the service's name; held by the e2e, with Settings' model on this computer and then online"
      - "Given the change, when the shell's sources are read, then the dialog's former cards and their sentences are deleted; held by clippy's dead-code lint and the sheet listing what was deleted"
  - id: D226
    title: "« Recommended » is chosen for the machine: a computer with less memory gets a smaller minutes model of the signed list"
    module: shell
    state: accepted
    acceptance:
      - "Given the signed list, when it is read, then each minutes model on this computer says the memory it needs; given a computer reporting less than Qwen3-8B's entry needs, « Recommended » is the smaller entry, and it is what the first start fetches (D221); held by the shell's tests, the memory stood in"
      - "Given the signed list, when it is read, then it holds three minutes models on this computer, Qwen3-4B, Qwen3-8B and Qwen3-14B (Q4_K_M, from Qwen's official repositories) — save one with a known defect of quality, seen in a run or reported, that does not depend on the computer, and the pull request then says so —, each with its bytes and SHA-256 read at the source and the memory it needs, calculated in writing (weights, context, margin); Qwen3-8B is « Recommended », and Qwen3-4B where the computer reports less memory than Qwen3-8B needs; held by the registry's tests, the memory stood in"  # amended 2026-12-22, decided by the decider: a measure on one machine no longer rules out a proven model
  - id: D227
    title: "The first run is three screens, each skippable: the promise while the models arrive, the sound checked by itself, ready"
    module: shell
    state: accepted
    acceptance:
      - "Given a first start, when the first run opens, then it is D218's accepted three screens: the first starts the downloads by its button « Download (x GB) », their total size said first and nothing fetched before it is pressed (D221), or is skipped without them, and says, in positive words, that recording already works; no screen asks an engine, a confidentiality, a sharing or an after-a-recording question, nor shows a host, an address or a model's id; held by the e2e, red on main today"  # amended 2026-12-21, on the coordinator's word, so that it says what D221's criterion 1, as amended 2026-12-19, says; approved with D221's pull request
      - "Given the sound screen, when both meters have moved, then the check is done without a button pressed and the next is « Continue »; one silent, it says which and lets the person go on; held by the e2e with the recorder's stand-in"
      - "Given any screen, when « Skip » is pressed, then the next one shows, or the window opens ready; Settings offer to run the first run again; held by the e2e"
      - "Given a first summary written, when its page is drawn, then it offers once « Change what happens after a recording », opening Settings at that section; held by the e2e"
      - "Given the change, when the shell's sources are read, then the former first run's engine question, « It works » and « Details » are deleted; axe-core finds no violation in both languages and themes, every screen is done by keyboard, and the layout audit finds no overlap (D157); held by the e2e and clippy's dead-code lint"
  - id: D228
    title: "The first run's illustration is « Direction 1 », in the app's own voice colours, and « Les autres » wears one colour everywhere"
    module: shell
    state: accepted
    acceptance:
      - "Given the first screen, when its illustration is drawn, then it is D218's accepted « Direction 1 »: two voices' sound bars and a document marked K, its colours read from `--color-voice-you` and `--color-voice-others` in both themes, no colour value of its own; held by `tests/look.rs`, which reads its rules"
      - "Given its animation, when the screen shows, then it stops within 5 s (WCAG 2.2.2), does not move under `prefers-reduced-motion`, and moves nothing else on arrival; held by the e2e, reduced motion emulated, and the layout audit"
      - "Given every mark of « Les autres » in the window — the legend, the waveform, the meters, the lines —, when its colour is read, then it is `--color-voice-others`; held by `tests/look.rs`, which names each rule"
  - id: D229
    title: "Windows testers install Kitokey from the Microsoft Store's private audience: a release builds the package Partner Center takes and keeps it with the release"
    module: install
    state: accepted
    acceptance:
      - "Given a release (a tag, or `workflow_dispatch` naming one), when `windows-app.yml` runs, then it builds the MSIX with Partner Center's identity (D102), its version the release's with a fourth part 0, and attaches it with the certification kit's report to the GitHub release, not as a 7-day artefact; held by CI's Windows job, its run linked in the pull request"
      - "Given `docs/store/private-audience-test.md`, when it is read, then it says what a tester does with this cycle's build: sign in with the personal Microsoft account whose address the decider added (a work or school account cannot), install from the private link, record a call, get the minutes with nothing else to install, and answer in the issue it names; held by the sheet's scenario that reads it"
  - id: D134
    title: "The macOS app is built for the Mac App Store: sandboxed, its entitlements each with its reason, signed for distribution and uploaded by CI — the chain proven today without the account, the upload waiting on it"
    module: install
    state: accepted          # back from cycle 13 (deferred) under its id, criteria unchanged, on the decider's word of 2026-12-18: Windows and macOS in this cycle for testers
    acceptance:
      - "Given CI's macOS job, when `macos-app.yml` builds the app, then it is sandboxed with the entitlements of a file of the repository — `com.apple.security.app-sandbox`, `com.apple.security.device.audio-input`, `com.apple.security.network.client`, and no other unless its reason is written —, each with its reason beside it, `codesign -d --entitlements :-` shows exactly those, and its `Info.plist` carries the microphone's and the system sound's usage sentences in Kitokey's words; held by CI's macOS job"
      - "Given the sandboxed app, when it starts on CI's runner, then its process lives 10 s without a crash and its helper programs start inside the sandbox; the microphone and the system's sound actually recorded by Kitokey in the sandbox are a person's, on the TestFlight build (*What needs a person*); held by CI's macOS job"
      - "Given an Apple distribution identity, its provisioning profile and App Store Connect API key secrets, when they are set, then the job signs the app with them, packages it with Xcode's tools as App Review 2.4.5 (ii) asks, and uploads it to App Store Connect, the build number with the commit in the run's summary; proven without the account by an identity the run makes, the signature checked with `codesign --verify --deep --strict`; when the secrets are not set, the upload is named in the run's summary as not run, and why; held by CI's macOS job"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: deferred       # at the closure: TestFlight waits on Apple's account and App Store Connect's key; back in cycle 20 under its id, criteria unchanged
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D230
    title: "The recording bar is a pill: icon buttons of 32 px, one filled Stop, an opaque surface with a soft shadow"
    module: shell
    state: accepted
    acceptance:
      - "Given the recording bar, when it is drawn, then it is D218's accepted bar: a pill whose radius is half its height, icon buttons of 32 px each with its tooltip (D207) and its accessible name, one primary action filled, « Stop » (D206), an opaque surface and a soft shadow from the design system's tokens, no transparency; held by `tests/look.rs` (no value outside the tokens) and the e2e's shots beside D218's"
      - "Given the change, when the styles are read, then the bar's rules live in `components.css`, the former ones in `window.css` deleted; axe-core finds no violation, its text 4.5:1 against its surface in both themes; held by `tests/look.rs` and the e2e"
  - id: D231
    title: "On Windows and macOS the bar opens where it was left, on a screen, kept by Tauri's window-state plugin"
    module: shell
    state: accepted
    issues: ["#749"]
    acceptance:
      - "Given the bar moved on Windows or macOS, when Kitokey starts again, then it opens at that place, restored by `tauri-plugin-window-state` for the small window alone, its prior art and its licence and advisories in the pull request (`security.md`, a new dependency); `bar_at`, `bar_moved` and `on_a_screen` are deleted; held by the shell's tests on the Windows and macOS runners"
      - "Given the screen it was on gone, when Kitokey starts, then the bar opens whole on a screen present; held by the plugin's own behaviour, read in its sources and named in the pull request, and a tester's answer on a computer with two screens"
  - id: D232
    title: "The steps after a recording show as D218 drew them, each named, with the time left"
    module: shell
    state: accepted
    acceptance:
      - "Given a recording ended, when the steps run, then the progress is D218's accepted screen: each step named — transcription, voices, minutes — with its pictogram, a check and the word once done, no logo, and the time left once a step has run 10 s; held by the e2e with fake steps, its shots beside D218's"
  - id: D233
    title: "No source file of the shell grows past 1000 lines, and the ones past it today only shrink"
    module: shell
    state: accepted
    acceptance:
      - "Given `modules/shell`'s `src`, `ui`, `scripts` and `tests` sources, when the module's tests run, then each file is at most 1000 lines, but for the files a committed baseline names with their count of the day; a new file over 1000, or a named file over its count, fails; a named file under its count fails until its line is lowered or removed, so the list only shrinks, as ESLint's bulk suppressions do (pylint's `max-module-lines` default, 1000); held by a test of the shell, red on a stand-in file of 1001 lines"
      - "Given the layout the split follows, when `modules/shell/AGENTS.md` is read, then its internal conventions say it: one folder per area (`src/app/`, `src/words/`, `ui/window/`, `scripts/e2e/`), each file named after the screen or the responsibility it holds, none under about 100 lines, no catch-all such as `utils`; held by the review"
  - id: D234
    title: "The window's end-to-end scenarios live in one file per screen, the runner alone in `e2e_window.py`, the suite unchanged"
    module: shell
    state: accepted
    acceptance:
      - "Given the split, when `scripts/e2e_only.py --asked` and `scripts/e2e_shards.py` run at main and at the head, then they give the same scenario names in the same order and the same shards; held by both outputs in the pull request and `tests/e2e_only.rs`, `tests/e2e_shards.rs`"
      - "Given a scenario or a helper moved to `scripts/e2e/`, when the diff is read with `git diff --color-moved`, then its lines are moved, not changed, but for imports and the paths the shell's tests read; the tests that run top-level names of `e2e_window.py` (`e2e_left`, `e2e_sections`, `e2e_ports`, `e2e_themed`, `e2e_entered`, `e2e_volume`, `e2e_tray`, `e2e_played`) read them where they now live; held by the shell's tests and the full end-to-end run green at the head"
      - "Given the split, when D233's test runs, then every file of `scripts/e2e/` is under 1000 lines and `e2e_window.py`'s baseline line is lowered to its new count; held by D233's test"
  - id: D235
    title: "The window's script is one classic script per screen, loaded in order, the page unchanged"
    module: shell
    state: accepted
    acceptance:
      - "Given `ui/window.js` split into `ui/window/<screen>.js` (settings, meeting, bar, search, player, dialogs, gallery…), when `ui/index.html` loads them, then they are classic `defer` scripts in a fixed order sharing one scope, as `engines.js` and `first-run.js` are — not ES modules, which would hide the functions the end-to-end suite calls; held by the full end-to-end run and axe-core green at the head"
      - "Given the tests that read `ui/window.js` by path (`formats`, `model_said`, `meter`, `silence`, `words`, `look`, `toast`), when they run, then they read the files that now hold what they check, `silence` reading every script of the page; and the module's check runs `node --check` on every script of `ui/`, `first-run.js` included; held by the shell's tests and its check"
      - "Given the split, when the diff is read with `git diff --color-moved`, then functions are moved, not changed; held by the review and D233's test"
  - id: D236
    title: "`main.rs` holds the start alone, the commands one file per area, their names unchanged"
    module: shell
    state: accepted
    acceptance:
      - "Given `src/main.rs`, when it is split, then the commands and their helpers live in `src/app/<area>.rs` (windows, meetings, minutes, settings, recording, models…), registered by path in `generate_handler!` with the same names, so no `invoke` of the page changes; `main.rs` keeps the start and the shared state; held by `cargo test`, clippy and the full end-to-end run green at the head"
      - "Given the tests that read `src/main.rs` as text (`main_thread`, `voices_wired`, `bar`, `canvas`), when they run, then they read the files that now hold their functions, the callers' search covering all of them; held by the shell's tests"
  - id: D237
    title: "The sentences live in one file per topic, each sentence and its key unchanged"
    module: shell
    state: accepted
    acceptance:
      - "Given `src/words.rs` split into `src/words/` by topic (notices and menu, the window, failures, minutes and downloads) and re-exported by `pub use`, when the page's words and every sentence are produced in English and French, then each public function's output is byte for byte that of main, and `words::window` gives the same keys with the same values in each language, key order free to change; held by a comparison of `words::window`'s JSON as a map and of each public function's output at main and at the head, in the pull request, and the shell's tests"
      - "Given `tests/words.rs`, which reads `src/words.rs` as text, when it runs, then it reads every file of `src/words/` with the same rules (the voice guide, `NOT_SAID`, `WITHOUT_COMMENT`); held by the shell's tests"
  - id: D238
    title: "The voices can be told apart by an online service, pyannoteAI, behind the interface the local engine uses, the contract unchanged"
    module: transcription
    state: accepted          # entered 2026-12-22, decided by the decider, as a choice of the person's; delivered (#1822), its engine then replaced by D240
    acceptance:
      - "Given a meeting whose `voices.json` holds a number of 2 or more, when the voices step runs with the service's address and model, its key read from the environment as transcription's is (ADR-0013), then the service is asked for that number of voices, its turns go through the one alignment, and `voices.json` is valid `voices/v1` naming the service and its model; `transcript.jsonl` is the same byte for byte and no file of `contracts/voices/v1` changes; held by the module's tests against a fake service, red on main today"
      - "Given every request the fake service and its upload address received, when they are read, then they hold the call's track and the number of voices alone: no sound of the microphone's track, no name, title, context, transcript nor folder name; the key goes to the service's address only, never to the upload address, a file or a log; an address without TLS is refused unless it is this computer's; held by the module's tests"
      - "Given the service's answer read, or the job failed, when the step ends, then it has asked the service to delete the uploaded sound and the job's result; a deletion refused is logged and does not undo the voices told; given no answer in time, it asks for the same deletions, and one refused because the job still runs (HTTP 409) is logged and not asked again: the service deletes the sound itself within 48 hours, as it does when the step is stopped midway; held by the module's tests, the fake service answering 409"
      - "Given a service that tells another number of voices than the one asked, when the step ends, then the voices are written as told, and the program's `written` line says how many there are, the service's own warning noted in the log without its text; held by the module's tests"
      - "Given a key refused, no subscription, too many requests, no answer in time, a failed job or an answer that cannot be read, when the step ends, then it fails with a reason of its own for each, `voices.json` keeps the number given and the transcript is whole; run again, it tells the voices; held by the module's tests"
  - id: D239
    title: "Settings › Engines offers an online service or the person's own server for the voices, its warning read first, its key in the system's keyring"
    module: shell
    state: accepted          # entered 2026-12-22, rewritten the same day, decided by the decider: any service, as transcription's; after D223 and D240
    acceptance:
      - "Given Settings' voices block, when it opens, then its second card is D218's board 1, « Online service or your server », but for one sentence — « Only the sound leaves. » says that it is the call's sound, never the microphone's —, and it is set up in board 10's form: OpenRouter, Mistral or an address of the person's own (HTTPS, or this computer's), a key, optional at an address of their own, and a model — of those OpenRouter lists as telling voices, of those Kitokey names for Mistral, or typed; « Check and save » runs D240's trial first, and a trial that fails keeps nothing and says why in the form, « this model tells no voices: choose another » among the reasons; « On this computer » is still checked by default and the card says « To set up » while no service is saved; held by the e2e with a fake service, its shots beside D218's, red on main today"
      - "Given a service not agreed to yet, when it is saved, then before the choice takes effect and anything of a meeting is sent, a warning names the address the call's sound goes to and says that this sound is the other participants' voices, sent with the number of voices where the service takes it, never the microphone's sound nor a name; that OpenRouter, when it is the one chosen, passes the sound on to the company that runs the model; and that how long the sound is kept, in which country, and whether it trains the service's models are the service's own terms, which Kitokey cannot promise; declined, the voices stay told on this computer and no request holds a sound; another address asks again, one of this computer asks nothing (ADR-0013); held by the e2e and by `tests/words.rs` in both languages"
      - "Given a meeting said confidential, when its voices are told, then they are told on this computer whatever Settings chose, not even by a server of this computer, and the fake service receives nothing (D60); said confidential while its sound is being sent, the sending stops, its page says to which address the sound had begun to leave and its voices are told here, as for its transcript; held by the shell's tests and by the e2e"
      - "Given a service chosen, when Kitokey starts, when the voices' files arrive on this computer, or when the service has just been chosen, then the fake service receives nothing of a meeting on which the person made no gesture since that choice — a number given, a transcript made again, « try again » —, and that meeting's page offers to tell its voices; held by the shell's tests and by the e2e, on meetings whose number was kept before"
      - "Given the service failing for any of D240's reasons, when the meeting's page is shown, then it says so in one sentence with what to do, and offers to try again or to tell the voices « On this computer », for this meeting alone, Settings unchanged; there, as for a confidential meeting, the voices' files missing are offered first with their size (#1795); the transcript is whole and its lines keep « Les autres »; after a failure nothing is sent, again or elsewhere, without a gesture; the sentence is announced without moving the focus (WCAG 4.1.3); held by the e2e"
      - "Given a service chosen, whether it takes the number or not, when a recording ends, then the meeting's page asks how many people spoke, as on this computer, and says beside the question that the service may tell another number; given another number told, then the page says both in one sentence; held by the e2e with the fake service"
      - "Given the key, when it is kept, then it is in the system's keyring under an account of the voices' own, filed under its host, and nowhere in the settings file or the logs; held by the shell's tests"
      - "Given the merge, when `docs/privacy.md` and the stores' listings (`docs/store/`) are read in both languages, then the first says what is sent for the voices and to which address (`openrouter.ai`, `api.mistral.ai` or the one typed) and that its keeping is under the service's own terms, and the others say nothing it makes untrue; held by the sheet's scenario that reads them"
      - "Given the card, its form, the warning, and the failure's sentence on the meeting's page, when axe-core reads them in both languages and themes, then it finds no violation, each is done by keyboard, the focus goes into the warning as it opens and back to the control that opened it as it closes (WCAG 2.4.3), and the layout audit finds no overlap (D157); held by the e2e"
  - id: D240
    title: "The voices can be told by any service that answers transcription's route with its voices, at the address, the key and the model the person gave; pyannoteAI's engine goes"
    module: transcription
    state: accepted          # entered 2026-12-22, decided by the decider: replaces the engine D238 delivered; after D244, before D239
    acceptance:
      - "Given a meeting whose `voices.json` holds a number of 2 or more, when the voices step runs with a service's address and model, its key, if any, read from the environment as transcription's is (ADR-0013), then one request asks for the voices at `<address>/audio/transcriptions`, and its turns go through the one alignment into a valid `voices/v1` naming the service's host and model, whether the voices come on `words[]` alone, on `segments[]` or on `speaker_segments[]`, as `speaker` or `speaker_id`, a number or a text; words, or segments, of one voice that follow each other within 0.8 s are one turn, so that a line takes the voice that covers it most and not that of its longest word; `transcript.jsonl` is the same byte for byte and no file of `contracts/voices/v1` changes; held by the module's tests against a fake service answering each shape, red on main today"
      - "Given the request the fake service received, when it is read, then it holds the call's track alone, as one FLAC that reads back to the same 16-bit samples (one WAV at Mistral's address, whose pages do not say that it takes FLAC), the model, and the fields that ask for voices — Mistral's own at Mistral's address, OpenRouter's at any other —, with the number of voices only at an address whose documentation takes it; no sound of the microphone's track, no name, title, context, language, transcript, folder name nor sample of a known voice; a number of 1 sends nothing; the key is in the request's header and in no file or log; an address without TLS is refused unless it is this computer's, and a redirect is not followed; held by the module's tests"
      - "Given the text the service wrote of the call, when the step ends, well or not, then no word of it is in the meeting's folder, the log or the program's output; held by the module's tests, which search for the fake service's words"
      - "Given an answer read whole where no voice is told, when the step ends, then it fails as `provider.no_voices`; given HTTP 413, HTTP 400 whose error type is Mistral's `invalid_request_prompt_too_long`, or a sound over the size known for the address, refused before anything is sent, as `provider.too_long`; given any other HTTP 400 or 422, as `provider.refused_request`, which names no cause, the service's own words in the log alone; given no answer in time, HTTP 408, 504 and 524 among them, as `provider.too_slow`; given an answer that cannot be read, a voice without its times among them, as `provider.failed`; given HTTP 404, as `provider.unknown_model`; given a redirect, as `provider.redirected`; given a key refused, no credit, too many requests or a service that is down, with the reason `transcript/v1` lists for it; each time nothing is sent again by itself, `voices.json` keeps the number given and the transcript is whole; run again, it tells the voices; held by the module's tests"
      - "Given `kitokey-voices --test` with a service's address and model, when it runs, then it sends a few seconds of speech of the program's own, nothing of a meeting, asks for voices as the step does, writes no file, and ends well only if a voice is told, else with the step's own reasons on its output's last line; held by the module's tests, red on main today"
      - "Given a service that tells another number of voices than the one given, when the step ends, then the voices are written as told, and the program's `written` line says how many there are; held by the module's tests"
      - "Given the merge, when the module's sources, tests, manifest and README are read, then nothing of pyannoteAI's service is left, its upload address, its job and its deletions with it, the local segmentation model keeping its name; and the README says of the `failed` line's reasons which are `transcript/v1`'s, which are this program's own, and that it departs from `transcript/v1` for HTTP 408, 504 and 524 and for a voice without its times; held by the sheet's scenario that reads them"
  - id: D241
    title: "A model is changed by the signed list alone: the list is kept, it rules every step, and a model that leaves it serves until its replacement is here"
    module: shell
    state: accepted          # entered 2026-12-22, decided by the decider: changing a model must be quick; after D243, and after D223 to D226 are merged
    acceptance:
      - "Given a newer signed list taken when Settings opens, when Kitokey is quit and started again with no network, then that list, kept on disk with its signature and verified again before it is read, rules the minutes', the voices' and the online models as it does Whisper's; when the kept list is missing, altered or does not read, or when the list shipped with an update was signed later, the shipped one rules; an older list is still refused (D221); held by the shell's tests with a test key, red on main today"
      - "Given a minutes model of the list on this computer, when `kitokey-llm` is started with it, then it is started for one request at a time, with that entry's own `context`, `sampling` and `reasoning` when it has them, and as today when it has none; an entry whose `engine` asks for a later llama.cpp than the one installed is neither offered nor recommended, and the rest of the list is kept; held by the shell's tests with a stand-in engine, red on main today"
      - "Given a list whose minutes' and online models are all others, when the shell's tests read it in place of the shipped one, then they pass, and no file of `src/`, `ui/`, `tests/` or `scripts/` names a local minutes model's file of the shipped list, and the size a screen says is the one its entry gives, never a sentence's own (« about 5 GB »); held by a test that searches for those names and one that reads the size said, red on main today"
      - "Given a minutes model or the voices' files on disk, when the list no longer recommends them and what it recommends is not whole on disk, then the step still runs with the ones on disk, the settings their entry gave kept with them, nothing waits and nothing is fetched without a gesture; once the new one is whole, the next meeting is made with it; held by the shell's tests and the e2e, red on main today"
      - "Given that a newer model is recommended and not here, when Settings' engines are drawn, then the step's block says once that a newer model is available, with its size and D222's download control, and a model file that left the list is shown with its size and can be deleted as D222 says, in both languages and by keyboard, axe-core finding no violation; held by the e2e and `tests/words.rs`, red on main today"
      - "Given a minutes model of the list whose entry gives a name to show, when the window or a sentence of the shell names it, then it says that name — « Gemma 4 12B » for `gemma-4-12b-it-qat-q4_0.gguf` —; given a local minutes model that left the list after its entry gave a name, then it keeps that name; given an entry without one, or a model the list never held, then it is said by today's rule, unchanged; held by `tests/model_said.rs`, which runs the page's reading and the shell's, red on main before #1863"  # entered 2026-12-23
  - id: D242
    title: "The minutes on this computer are written by Qwen3-4B, Gemma 4 12B or Gemma 4 26B-A4B, by the computer's memory"
    module: shell
    state: ready          # entered 2026-12-22, decided by the decider: models of the latest generation, chosen for the users' computers; by the list alone, after D241; amended 2026-12-23, decided by the decider: quality is read in published benchmarks, 8 GB keeps Qwen3-4B, French and English both count, and Qwen3-14B stays as a choice
    acceptance:
      - "Given the signed list, when it is read, then its minutes models on this computer are Qwen3-4B, Gemma 4 12B QAT and Gemma 4 26B-A4B QAT, each recommended, and Qwen3-14B, the person's own choice, never recommended, without Qwen3-8B; each with the bytes and the SHA-256 of its table row in this cycle, an address that names its revision and never `main`, and its row's `memory`; the pull request changes no file of `src/` nor `ui/`; held by the registry's tests, which refuse a minutes model whose address names no revision, red on main today, and the sheet reading the diff"
      - "Given a computer that reports 8, 16, 24 or 32 GB, when « Recommended » is read, then it is Qwen3-4B at 8 GB, Gemma 4 12B at 16 and 24 GB, and Gemma 4 26B-A4B at 32 GB, never Qwen3-14B; given a model file the store signs but does not hold (HTTP 404), then it comes from Hugging Face and no screen says so; held by the shell's tests, the memory and the hosts stood in"
      - "Given the pull request, when it is read, then a table gives, for each model of the list and each it replaces, what published benchmarks say of its summaries, in French and in English, each figure with its source and date, and names each model a benchmark does not hold; and it shows each new model compatible with the llama.cpp `kitokey-llm` ships, read at the source at that build: the file is published for llama.cpp by the model's publisher, the engine knows its architecture, its loader expects every tensor of the exact file and finds every one it requires, and the engine reads its conversation template and the options the list gives; given the invented meeting `modules/platform/bench/meeting.txt` as a transcript, when `kitokey-llm` is started with Gemma 4 12B and `kitokey-summary` asks it once, then complete minutes in the form of `minutes/v4` are written, neither their quality nor the time taken judged; an engine that refuses the file, or minutes left incomplete, keeps a model out; a computer short of memory never does; Gemma 4 26B-A4B is said « not run here », with what the 12B does not prove; held by the sheet, read before the list is signed"
      - "Given the merge, when the documents that name the minutes' model are read, then ADR-0020 carries the amendment said in this cycle's notes, the stores' listings, `docs/support.md` and `modules/install/README.md` say the new models and sizes, and the licences « À propos » opens name the new models' licence, Apache-2.0; held by the sheet's scenario that reads them"
  - id: D243
    title: "Qwen3's own settings are sent to Qwen3 alone, so that a later Qwen takes those the list gives"
    module: summary
    state: accepted          # entered 2026-12-22, the coordinator's proposal, to confirm: the one part of D241 outside the shell; before D241
    acceptance:
      - "Given an engine of this computer asked with a model named `Qwen3.5-4B-Q4_K_M.gguf` or `qwen3.5:4b`, when the request is read, then it holds none of the sampling values Qwen gives for Qwen3; with `Qwen3-8B-Q4_K_M.gguf` or `qwen3:8b`, it holds them as today; held by `tests/shaped.rs`, red on main today for the first two"
  - id: D244
    title: "Transcription's release leaves the voices' program for each system a package is made for, tried there, with what it owes, and needs no network once its sources are fetched"
    module: transcription
    state: accepted          # entered 2026-12-22, the coordinator's proposal, to confirm: a defect found that day that blocks the next release; before D240 and D245
    acceptance:
      - "Given Fedora 44 or Ubuntu 24.04, built in that system's container, or a Mac or Windows, built on the machine itself, when transcription is released, then its folder of `dist/` holds `kitokey-voices` beside `kitokey-transcription`, it says the version it was built for, and it links that system's own libraries alone; held by the release itself, which ends by running the program it leaves, on that system, on a meeting and models that do not exist, and fails unless the refusal is sherpa-onnx's own, as `voices/tests/binding.rs` reads it; red on main today"
      - "Given a tree where one script of the module has fetched what its build takes beyond its crates, each file's SHA-256 the one the repository records, when the module is released there with its crates vendored and no network, then it builds and calls no download; given a file missing or altered, it fails and names it; held by the module's tests, `curl` stood in by a program that fails, red on main today"
      - "Given the voices' program, when what it owes is read, then a page of its own, left beside it, names each crate linked into it and each C and C++ library inside sherpa-onnx's archive, which `cargo about` does not see, ONNX Runtime and its own third parties among them, each under its licence's text; held by a test that compares the page with `voices/Cargo.lock` and with the archive's list of libraries, so that a new version of either makes it red; red on main today"
  - id: D245
    title: "Every package ships the voices' program, signed and sandboxed on a Mac as the other helpers, built offline where the others are, and no package can miss a program the shell starts"
    module: install
    state: accepted          # entered 2026-12-22, the coordinator's proposal, to confirm: with D244, blocks the next release; after D244, before #1823 and D242
    acceptance:
      - "Given a package being made, of any of the formats, when the shell's built program names a program of Kitokey's that the package does not hold, then no package is made and the message names it; a name that is no program, or a program of another system alone, is listed with its reason, and any other is refused; held by `scripts/test.sh` on a stand-in shell that names an absent program, and by each package's own making; red on main today, on `kitokey-voices`"
      - "Given the .deb installed on Ubuntu 24.04, the rpm on Fedora 44, the Mac's app and Windows' zip, when `kitokey-voices` is run from each on a meeting and models that do not exist, then it answers with sherpa-onnx's own refusal, and it finds every library; the MSIX holds the same file; in the Mac's app it is signed with `helpers.entitlements` and links macOS' own libraries alone; held by `scripts/e2e.sh` given the package and by the jobs `Ubuntu app`, `macOS app` and `Windows app`, the rpm's run by the author since no job makes one; red on main today"
      - "Given the source packages `ppa/source.sh` and `copr/srpm.sh` make, when each is built without the network, then it builds and its package holds `kitokey-voices`: what D244's script fetches and the crates of every program are inside, sums checked before they are packed; held by the check « Built as Launchpad builds it, offline, and installed », red on main today, and by one build of Copr's source package in a Fedora 44 container without network, run by the author, its output in the pull request"
      - "Given each package, when its notices are read, then the voices' page is laid beside the others', `MPL-SOURCES.txt` says where Eigen's sources are, the .deb's copyright file names the page, and lintian reports no error, any new override carrying its reason; held by `scripts/test.sh` and the job `Ubuntu app`"
      - "Given `README.md`, when its installation part is read, then Ubuntu 24.04 installs from the PPA `napkinstack/kitokey` in two commands, and a package built from the repository is said for Debian 13 alone; held by the two commands run in an Ubuntu 24.04 container that never saw Kitokey, their output in the pull request"
  - id: D246
    title: "Settings' menu and the window's sidebar are drawn as D218's boards draw them: the menu in a column on the left, « Record » and « Settings » in words"
    module: shell
    state: ready          # entered 2026-12-22, decided by the decider: the mock-up is followed for the window's frame too; after D225, before the stores' last shots; amended 2026-12-24, decided by the decider: its fourth criterion, the stores' shots made once, becomes cycle 20's D258
    acceptance:
      - "Given Settings in a window 1,280 px wide, when it opens, then its tabs are a column on the left of the pane, in the order of D218's board 1, the open one marked as there; given the window at its smallest width, 420 px, they are a row above the pane and none is cut; every tab, field and sentence of today is still reached; held by the e2e, which reads their places at both widths, red on main today"
      - "Given the sidebar, when it is drawn, then its button says « Record » (« Enregistrer ») with a microphone, its search « Search meetings » (« Chercher une réunion »), and Settings is named in words at its foot; the space used and the bar's button, which the boards do not draw, stay; while a recording runs the button stops it, as today; held by the e2e and `tests/words.rs`, red on main today"
      - "Given both, when axe-core and the layout audit (D157) read them in both languages and both themes, then they find no violation nor overlap, and the arrows move between the tabs along the way they are drawn; held by the e2e"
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
    V["V · D238, D240, D239<br/>voices by an online service"]:::online
    M["M · D243, D241, D242<br/>the list rules, the models"]:::lot
    P["P · D244, D245<br/>the voices' program<br/>in every package"]:::ship
    S --> R
    R --> A1
    R --> B1
    R --> C
    R --> E
    A1 --> A2 --> C
    A1 --> B1 --> B2
    B1 --> V
    B2 --> M
    F["F · D246<br/>the frame as the mock-up,<br/>the stores' last shots"]:::lot
    B2 --> F
    D218 -.-> F
    P --> V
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
what people install, W for the testers, P what the next release waits for · grey: the window's polish, first to cut · violet: the shell's big files split
first, behaviour unchanged · teal: cycle 18's three, carried with their pull requests open · crimson: what sends the
call's sound out, only on the person's choice; in that order, and D239 alone waits for B1. In M, D243 waits for
nothing; of P, D244 alone goes before V. A plain arrow: merged before; dotted: built to its accepted screens.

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
| V1 | D238 | transcription | the first online engine behind `Diarizer`, one provider | delivered (#1822) |
| P1 | D244 | transcription | the voices' program released for each system, its sources and its notices | 400 lines, about 12 files, and its notices apart: about 5,000 lines generated and 6,500 copied as published |
| P2 | D245 | install | that program in every package, the check that none is missing, the offline builds | 500 lines, about 29 files, most of them a line or two |
| V2 | D240 | transcription | that engine replaced by any service of transcription's route | 1,200 lines, about half of them D238's engine and tests leaving |
| V3 | D239a | shell | the voices step by a service: what may leave and when, a confidential meeting, its failures and the number on the meeting's page | 900 lines |
| V4 | D239b | shell | Settings' card, its form, the trial, the warning, the key; `privacy.md` and the listings | 900 lines |
| M1 | D243 | summary | Qwen3's settings for Qwen3 alone | 40 lines |
| M2 | D241a | shell | the kept list, its fields, the tests by rule | 750 lines, about 20 files |
| M3 | D241b | shell | the model that leaves: it serves, the newer one is said, the old one deleted; the name an entry gives | 550 lines, about 15 files |
| M4 | D242 | shell | the list of four models, three of them recommended, the published benchmarks, each new model's compatibility, one run of the 12B, the documents | 350 lines, most of them documents |
| F | D246 | shell | Settings' menu in a column, the sidebar's words, the stores' last shots | 400 lines, about 15 files, the shots apart |

Order: D202, D208 and D130, carried from cycle 18 with their pull requests open, merge first, before R1 or R splits a
file they change. Then R1, then R: its four splits on one branch, one pull request, one sheet and one attest (the decider,
2026-12-20: one pull request per lot), merged while no open pull request changes a file it splits; a lot that touches a
file branches after the split is merged. D218 first, the coordinator's mock-up, answered by the decider before any screen is built. A1 starts the first
day (no screen of its own) and merges before A2 and B1; A2's D221 needs no screen and starts after A1, its D222 once
D218 is answered. B2 after B1. C after A2 (it shows A2's downloads). W is independent and starts the first day. E
needs D218, and D232 needs D202 merged. **P1, then P2, go first of all that is left**, and no release tag is pushed
before P2 is merged. #1823 comes after P2, which turns its Launchpad check green and shares its workflow files. V2 comes
after P1: both change the voices' lock file, notices and README. M4 comes after P2: both change install's README. P
shares no file with V3, V4, M2 or M3, which go on beside it. V3
comes after V2, V4 after V3 and B1. M1 is another module too and waits for no lot; M2 comes after B2 and M1, then M3,
then M4. V3, V4, M2 and M3 change the same files of the shell, so they are merged one after the other. Six shell lots share the window's end-to-end slot: A1, A2, B1 and C take it first.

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
which the drawing shows, comes with D246.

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
Qwen3-14B has never been run by the project; the decider tried it, convinced in French and in English, and nothing was
measured (2026-12-23). The files in the bucket and the list's signature are the decider's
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

### D238, D239, D240

D238 and D239 entered on 2026-12-22, decided by the decider in their conversation with the coordinator: telling the
voices apart online enters the cycle at the person's choice, as transcription and the minutes have it; the end date
does not move. The same day they decided that every step done by a model is configured the same way: the best local
one by default, or an online service the person sets up, never one provider alone, and no benchmark of providers
(PDR-0012 decision 2, PDR-0011 decision 6, ADR-0023, each amended). D238 was delivered by then with one provider,
pyannoteAI (#1822); its criteria stay as they were delivered. **D240 replaces its engine and D239 is rewritten on
D240**. No screen offers D238's engine, so nobody loses a choice. What D238 asked of deletions goes with it: no way to
delete a sound sent on this route was found in the pages below.

OpenRouter and Mistral are proposed, or an address of the person's own. What each one documents, read at the source
on 2026-12-22; no real call was made:

| Service | Asks for voices with | Gives them on | Takes their number | Longest sound | In Kitokey |
|---|---|---|---|---|---|
| OpenRouter [1] | `diarize=true`, `response_format=verbose_json`; HTTP 400 when the model cannot | each of `words[]`, a `speaker` number; on `segments[]` for some providers | No such field found | 25 MB; its providers stop at 60 s of processing | Proposed |
| Mistral [2] | `diarize=true`, `timestamp_granularities=segment` | `segments[]`, `speaker_id` | No such field found | 2 GB, and a window of 65,536 tokens [3]: over it, HTTP 400, type `invalid_request_prompt_too_long` [8], nothing cut | Proposed |
| Together [4] | `diarize=true` | `speaker_segments[]`, `speaker_id` | `min_speakers`, `max_speakers` | 80 MB sent directly | By its address |
| LocalAI, a server of one's own [5] | `diarize`, `response_format=verbose_json` | `segments[]`, `speaker` | No such field found on this route | None found | By its address |
| vLLM, a server of one's own [6] | `response_format=diarized_json` | `segments[]`, `speaker` | No such field found | 25 MB unless set otherwise | Later |
| OpenAI [7] | `response_format=diarized_json` | `segments[]`, `speaker` | No such field found | Not read | Not proposed: its one model with voices shuts down on 2027-02-26 |

Sources: [1] [speech to text](https://openrouter.ai/docs/guides/overview/multimodal/stt.md) ·
[2] [diarize speakers](https://docs.mistral.ai/studio/audio/speech-to-text/diarize-speakers) and the
[route](https://docs.mistral.ai/api/endpoint/audio/transcriptions) ·
[3] [limits](https://docs.mistral.ai/studio/audio/specs-and-limits/limits) ·
[4] [features](https://docs.together.ai/docs/inference/transcription/features.md) ·
[5] [audio to text](https://localai.io/docs/models/capabilities/audio/audio-to-text/) ·
[6] [speech to text](https://docs.vllm.ai/en/latest/serving/online_serving/speech_to_text/) ·
[7] [speech to text](https://developers.openai.com/api/docs/guides/speech-to-text.md),
[deprecations](https://developers.openai.com/api/docs/deprecations.md) ·
[8] [limits and errors](https://docs.mistral.ai/studio/audio/speech-to-text/bias-context-and-vocabulary#limits-and-errors).

- **The call is transcribed a second time.** These services give voices with a transcript of their own. Kitokey reads
  its times and its voices, and ignores its text: Kitokey's transcript is the only one written.
- **A long meeting may be refused, and is never cut in parts**: a service numbers the voices of each part afresh, and
  « Voix 1 » would change person midway. The sound goes as FLAC, no sample lost *(framer, to confirm)*. The module
  only reads FLAC today; it would write it with `libflac-sys`, which `capture` ships (ADR-0016) and this module's
  tests use. On the call's side of the app's two example meetings, at 16,000 samples a second, FLAC takes 6.8 and 8.1 kB
  a second against 32 (measured with ffmpeg, 2026-12-22): 25 MB hold about 50 to 60 minutes instead of 13. Those
  voices are synthetic and their silences clean, so a real call may hold less. Mistral's pages do not say that a
  file sent may be FLAC: WAV goes there, where a file may weigh 2 GB.
- **No proposed service is sure to take an hour.** OpenRouter's 60 s of processing may stop a long call before its size
  does. Mistral's pages disagree: they say that [more than an hour is supported](https://docs.mistral.ai/studio/audio/speech-to-text/transcribe-files),
  but their example counts 750 tokens for 34 s of sound, which would fill the 65,536 in about 50 minutes, and
  [the model's own page](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-0) gives a window of 32K. So a long
  meeting is tried, and a refusal is said.
- **The number of voices** is still asked, and giving it starts the step, as on this computer; a number of 1 sends
  nothing. Every service is asked after the same gesture, whether it takes the number or not: without the question, the
  step would never start. Of the addresses read, only Together's takes it *(framer, to confirm: sent there and nowhere
  else, an unknown field being a reason to refuse the request)*.
- **vLLM's `diarized_json`** waits for someone who asks *(framer, to confirm)*: such a server is asked as OpenRouter
  is, and its trial would fail.
- **Nothing leaves by catching up** *(framer, to confirm)*. Since #1826, Kitokey tells at each start, and when the voices'
  files arrive, the voices of every meeting whose number is kept. On this computer that costs nothing; with a service,
  old calls would leave unasked. So a gesture counts until Kitokey is quit or the service changes; after that, the
  meeting's page offers it again.
- **A request refused without a known cause is said so.** Only Mistral's error type names a meeting too long; no page
  read gives the body of a refusal for want of voices. The page then says that the service refused the request: the
  model may not tell voices, or the meeting may be too long.
- **The trial needs speech**: a tone, which `kitokey-transcription --test` sends, holds no voice to tell. The program
  sends a few seconds of synthetic speech, and a model that labels nobody is known before a meeting is sent *(framer, to
  confirm)*. Mistral's menu holds `voxtral-mini-transcribe-3` and `voxtral-small-transcribe-3`, named in Kitokey as the
  transcription's models are for a service that does not list them by what they do *(framer, to confirm)*.
- **Three reasons are new**, `provider.no_voices`, `provider.too_long` and `provider.refused_request`. The module's
  README lists them as this program's own, beside those it takes from `transcript/v1` *(framer, to confirm)*: no contract
  describes this program's lines, so none changes.
- **« On this computer » after a failure** is for that meeting alone. A meeting's « Refaire… » follows Settings for the
  voices; a choice of service per meeting is not in D239.
- **What OpenRouter does with the sound** is said in the warning because its own pages say it: the company that runs
  the model receives it, under [its own rules of logging and keeping](https://openrouter.ai/docs/guides/privacy/provider-logging.md).
  Mistral's [data processing addendum](https://legal.mistral.ai/terms/data-processing-addendum), §2.3, lets it train on
  personal data unless the customer opted out: the warning says that training is a matter of the service's terms
  *(framer, to confirm)*.
  OpenRouter's list of [transcription models](https://openrouter.ai/api/v1/audio/transcriptions/models) says which take
  `diarize`; the menu reads it.

Three pull requests: `transcription` first (D240), then the shell in two parts, D239a the step and the meeting's page,
D239b Settings *(framer, to confirm)*. D238 took 1,346 lines and #1826 took 1,037, for less than D239 asks: one pull
request of it would be near 1,800. D239a changes nothing for the person until D239b lets them choose a service. Not
known: how well any of these services tells French voices apart.

### D241, D242, D243

Entered on 2026-12-22, decided by the decider in their conversation with the coordinator: the models offered are of the
latest generation; changing one must be quick; the users' computers are the reference, not the team's laptop; Cloudflare
R2 keeps only the models most people download, under 10 GB in all, and the others come from Hugging Face; the large
local models may be offered from there. The end date does not move. What follows is the coordinator's proposal,
confirmed by the approval of this framing.

**What a change of model costs today** (read in #1821's head, 83e3717c). A list read again rules Whisper's models alone
and is forgotten when Kitokey quits. The minutes' and the voices' models are read from the list built in (`src/llm.rs`,
`src/app/models.rs`, `src/app/minutes.rs`); the online ones are in the list, and no code reads them before D224. The
context, 40,960 tokens, is Qwen3's, written in `src/llm.rs`. When « Recommended » changes, the minutes wait for the new
file, and the old one can no longer be deleted from Settings.

- **D241 is two pull requests**: the kept list, its fields and the tests (criteria 1 to 3), then the model that leaves
  (criteria 4 and 5) and the name an entry gives (criterion 6). No server, no catalogue, no download without a gesture.
  A name to show is optional; so are four other fields, each for a need met
  here: `context`, since Qwen3's is no longer everyone's; `reasoning`, since Qwen3.5 thinks by default and its thinking
  counts in the 4,096 tokens of an answer; `sampling`, since Qwen3.5's file carries none, where Gemma's do and the engine
  reads them; `engine`, for a model that needs a later llama.cpp. b12774 has the options they set [1].
- **One request at a time**: b12774 opens four by default. They share Qwen3's room, but each adds its own window with
  Gemma: about 1.0 GB more for the 12B (calculated).
- **The default Whisper model stays the build's own** (ADR-0010 decision 4) *(framer, to confirm)*: a list that puts
  another first is refused as today. Replacing Whisper needs a new engine, so a release, in any case.
- **The voices' model is changed by the list only for one that passed PDR-0011 decision 2's measured threshold** (#129): the
  list carries the answer, it does not replace the measure.
- **If D224 is cut**, D241 waits for D223, D225 and D226 alone.
- **D243 is apart because a deliverable has one module.** `modules/summary/src/provider.rs` sends Qwen3's sampling to
  every name that holds « qwen3 », Qwen3.5's too, and a request's values win over the engine's. About 40 lines.

**D242 amended on 2026-12-23**, decided by the decider: the quality of a model is read in published benchmarks, and the
project measures none. What lets a model in is that the engine shipped runs it, never that it fits a computer of the team's
(`rules/always.md`, 4). 8 GB keeps Qwen3-4B, and Qwen3.5-4B does not enter: its family
invents more in the one benchmark of it found (below). **French and English both count**, and **Qwen3-14B stays**, as the
person's own choice and never « Recommended »: the decider tried it, and it convinced them in both languages.

**The four models of D242**, read at the source on 2026-12-22, the two Qwen3 on 2026-12-23:

| Model | File, at its revision | Bytes | SHA-256 | Licence |
|---|---|---|---|---|
| Qwen3-4B [2], in the list already | `Qwen/Qwen3-4B-GGUF`, `bc640142c66e1fdd12af0bd68f40445458f3869b`, `Qwen3-4B-Q4_K_M.gguf` | 2,497,280,256 | `7485fe6f11af29433bc51cab58009521f205840f5b4ae3a32fa7f92e8534fdf5` | Apache-2.0 [5] |
| Qwen3-14B [10], in the list already | `Qwen/Qwen3-14B-GGUF`, `530227a7d994db8eca5ab5ced2fb692b614357fd`, `Qwen3-14B-Q4_K_M.gguf` | 9,001,752,960 | `500a8806e85ee9c83f3ae08420295592451379b4f8cf2d0f41c15dffeb6b81f0` | Apache-2.0 [10] |
| Gemma 4 12B QAT [3] | `google/gemma-4-12B-it-qat-q4_0-gguf`, `29d097773436b69ff9feafd636ab4cf873786537`, `gemma-4-12b-it-qat-q4_0.gguf` | 6,975,879,296 | `93567e57a8fe10b23569b9d9ec38cd005deedf71e29477c421a4b83f418a538b` | Apache-2.0 [6] |
| Gemma 4 26B-A4B QAT [4] | `google/gemma-4-26B-A4B-it-qat-q4_0-gguf`, `d1c082be9cf3c8a514acf63b8761f4b41935842e`, `gemma-4-26B_q4_0-it.gguf` | 14,439,363,584 | `3eca3b8f6d7baf218a7dd6bba5fb59a56ee25fe2d567b6f5f589b4f697eca51d` | Apache-2.0 [6] |

The memory each needs, **calculated, not measured**: its file, its context of 40,960 tokens at 16 bits for one request, and
3 GB for the system and the engine's buffers, rounded up to 0.1 GB. Gemma's context has two parts: the layers that see
the whole meeting, and a window of 1,536 places for the others.

| Model | File | Context (bytes a token, then the window) | With 3 GB more | `memory` in the list | « Recommended » | First download [7] | Comes from |
|---|---|---|---|---|---|---|---|
| Qwen3-4B | 2.50 GB | 6.04 GB (147,456) | 11.6 GB | 11.6 GB | 8 GB | 3.4 GB | Hugging Face |
| Gemma 4 12B | 6.98 GB | 0.67 GB (16,384), 0.50 GB | 11.2 GB | 12.0 GB | 16 and 24 GB | 7.9 GB | R2 |
| Gemma 4 26B-A4B | 14.44 GB | 0.84 GB (20,480), 0.31 GB | 18.6 GB | 26.0 GB | 32 GB and more | 15.3 GB | Hugging Face, decided |
| Qwen3-14B | 9.00 GB | 6.71 GB (163,840) | 18.8 GB | 18.8 GB | never: the person's choice | 9.9 GB | Hugging Face |

**« Recommended » does not change with Qwen3-14B in the list**, at any size of memory: `registry::recommended` chooses among
the entries marked recommended, and its entry is not.

**The 12B's `memory` is above its calculation on purpose** *(framer, to confirm)*. « Recommended » is the largest model whose
`memory` the computer holds and, below them all, the one with the smallest `memory` (`registry::recommended`). At 11.2 GB
the 12B would be that smallest one, under Qwen3-4B's 11.6, and a computer with 8 GB would be given the 12B. At 12.0 it is
Qwen3-4B, whose entry keeps its context and its `memory`. **12 GB changes**: a computer sold with 12 GB that reports 12.0 or
more (12 GiB are 12.88) is given the 12B; today it is given Qwen3-4B, since Qwen3-8B asks for 14.1.

**The names come from the list** (D241's sixth criterion, entered 2026-12-23). A name is read today from the model's file, by
one rule in the page (`modelSaid`) and in the shell (`model_said`): the two new files are said « Gemma 4 12b It » and
« Gemma 4 26B Q4 0 It ». A rule made longer for them would ask for a release at each new model, so the entry gives the
name. The list of D242 is signed only once a release carries D241: an app of before does not read that name.

**What 8 GB does not hold.** Qwen3-4B keeps 147,456 bytes a token. The engine is started for the meeting's length, not for
the whole context: a 37-minute meeting asks for 32,768 tokens, so 4.8 GB, and 10.3 GB with its file and the 3 GB
(calculated). A computer with 8 GB then writes to its disk, and is slow. It is so today, since D226.

The 26B's `memory` is above its calculation on purpose *(framer, to confirm)*: a computer sold with 24 GB reports up to
25.8, and keeps the 12B, so that the person's other programs keep their room. The 26B stays theirs to choose there.

- **Both Gemma are compatible with the engine shipped**, read on 2026-12-23 in llama.cpp's sources at b12774 and in the two
  files' headers:

  | What was read | Gemma 4 12B | Gemma 4 26B-A4B |
  |---|---|---|
  | Published for llama.cpp by | Google | Google |
  | Architecture and tokenizer, `gemma4`, both known [8] | yes | yes |
  | Tensors of the file, each expected by the loader at its shape | 667 of 667 | 658 of 658 |
  | Tensors the loader requires and the file lacks | none | none |
  | Conversation template: the same in both files, with its own reader in the engine [9] | yes | yes |
  | `reasoning`, read by the template as `enable_thinking`; temperature, top-p and top-k, read from the file [1] | yes | yes |

- **The 12B alone is run here**: it proves the `gemma4` path from the file to the minutes. **The 26B is not run here.** The
  12B does not prove its experts: 128, of which 8 are used for each token, chosen by a router, with the tensors and scales
  that go with them. It is tried during the testers' trials, on a computer with 32 GB; the signature does not wait for it.
- **Where a model comes from**: R2 holds the recommended models first, within 10 GB in all; Hugging Face serves the rest, and
  takes over when R2 does not answer; each step may offer other choices than the recommended one.
- **R2 holds 8.15 GB**: Gemma 4 12B, the two Whisper files (874,188,075 and 264,464,607 bytes) and the voices' two
  (34,274,078): 8,148,806,056 bytes. With Qwen3-4B it would be 10.65 GB, over the 10 allowed:
  Hugging Face serves it, as today.
- **What published benchmarks say, in French and in English.** [EuroEval](https://euroeval.com/leaderboards/Monolingual/french/),
  *Generative* leaderboards, updated 2026-12-11, read 2026-12-23. The *rank score* sums up every task of a language: the lower, the
  better. The summaries' score, `orange_sum` in French and `cnn_dailymail` in English, says how much a summary's words
  resemble a reference one's ([chrF](https://euroeval.com/tasks/summarization/)), never whether it invents: the higher, the better.

  | Model | French: rank score | French: summaries | English: rank score | English: summaries | Its place in D242 |
  |---|---|---|---|---|---|
  | Gemma 4 26B-A4B | 1.61 ± 0.23 | 38.92 ± 1.58 | 1.46 ± 0.12 | 42.17 ± 1.07 | 32 GB and more |
  | Gemma 4 12B | 1.68 ± 0.17 | 38.67 ± 1.33 | 1.51 ± 0.11 | 41.83 ± 0.89 | 16 and 24 GB |
  | Qwen3-14B | 1.94 ± 0.24 | 37.86 ± 0.44 | 1.68 ± 0.06 | 43.31 ± 0.45 | the person's choice |
  | Qwen3-8B | 2.12 ± 0.22 | 37.51 ± 0.99 | 1.76 ± 0.06 | 42.71 ± 0.32 | leaves the list |
  | Qwen3-4B | 2.24 ± 0.19 | 37.38 ± 0.73 | 1.89 ± 0.07 | 43.20 ± 0.53 | 8 GB |

  **The 12B is ahead of Qwen3-8B over all the tasks, in both languages.** On summaries alone, it is ahead in French and behind
  in English, by less than the margins. The models are not quantised; Qwen3 ran without thinking, as `#no-thinking` says.
  Gemma was scored on a smaller set, the validation one, Qwen3 on the test one: close figures do not rank the two families.

  [Vectara's leaderboard](https://github.com/vectara/hallucination-leaderboard) of 2026-11-30, read again on 2026-12-23: the share
  of summaries, of English texts, that invent something.

  | Model | Share | Its place in D242 |
  |---|---|---|
  | Qwen3-8B | 4.8 % | leaves the list |
  | Gemma 4 26B-A4B | 5.2 % | 32 GB and more |
  | Qwen3-14B | 5.4 % | the person's choice |
  | Qwen3-4B | 5.7 % | 8 GB |
  | Gemma 4 31B | 7.4 % | not offered; the 12B's nearest larger relative |
  | Qwen3.5, from 27B to 122B, and its two online models | 10.5 to 12.1 % | not offered |
  | **Gemma 4 12B, Qwen3.5-4B** | **absent** | 16 and 24 GB; not offered |

  Vectara asked Qwen3's models through their maker's online service, DashScope: its figures are not those of the
  quantised files Kitokey runs. So no gain in fidelity is claimed for the 12B. No published figure was found of what these
  models invent in French, nor on minutes of meetings.
- **A gap reported on the 12B's exact file** does not concern Kitokey, as far as it is known:
  [memra's issue 398](https://github.com/avifenesh/memra/issues/398), open, read 2026-12-23, is about another engine, memra, whose
  first token differs from llama.cpp's in 106 answers of 600. It takes llama.cpp's server, the one Kitokey ships, as its
  reference. It also finds that llama.cpp called as a library differs from its own server, unexplained; Kitokey uses the server.
- **Publishers**: the two Gemma files are Google's own, the two Qwen3's are Qwen's.
- **ADR-0020's amendment** is written in D242's pull request, since #1821 changes that record now: the list's four
  models, their publishers, the memory table above and the one request at a time replace its three Qwen3 of 2026-12-22.
  D226's criteria stay as they are delivered: the choice by memory is theirs, the names were of that day.

**Not in this cycle.**
- **Transcription and voices on newer models** through [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp):
  a new engine, with an ADR of its own, at the next framing.
- **Qwen4**: one size is open, [35B-A3B](https://huggingface.co/Qwen/Qwen4-35B-A3B). It enters on two conditions *(the
  coordinator's proposal)*: an engine at b12969 or later, the first with
  [its support](https://github.com/ggml-org/llama.cpp/pull/33626), checked on the three systems; and its
  [reported defect in French](https://github.com/ggml-org/llama.cpp/issues/34491) (wrong agreements, a missing verb, words
  of other languages; open, not confirmed by the maintainers) closed.
- **Voxtral 3 for online transcription**, before OpenAI's `whisper-1` stops on 2027-02-26: #1802, next to D240 in the
  same module. It is code, so it needs a deliverable: the next framing's, after D240 and before that date.

Sources: [1] [`arg.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/common/arg.cpp),
[`server.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/tools/server/server.cpp) and
[`common.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/common/common.cpp) at b12774 ·
[2] [file](https://huggingface.co/Qwen/Qwen3-4B-GGUF/tree/bc640142c66e1fdd12af0bd68f40445458f3869b) ·
[3] [file](https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/tree/29d097773436b69ff9feafd636ab4cf873786537) ·
[4] [file](https://huggingface.co/google/gemma-4-26B-A4B-it-qat-q4_0-gguf/tree/d1c082be9cf3c8a514acf63b8761f4b41935842e) ·
[5] [Qwen's page](https://huggingface.co/Qwen/Qwen3-4B) · [6] [Google's licence page](https://gemma.ai/resources/apache-2/) ·
[7] with the default Whisper model and the voices' files ·
[8] [`llama-arch.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/src/llama-arch.cpp) and
[`gemma4.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/src/models/gemma4.cpp) at b12774, and
[`llama-vocab.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/src/llama-vocab.cpp) ·
[9] [`chat.cpp`](https://github.com/ggml-org/llama.cpp/blob/b12774/common/chat.cpp) at b12774 ·
[10] [file](https://huggingface.co/Qwen/Qwen3-14B-GGUF/tree/530227a7d994db8eca5ab5ced2fb692b614357fd), its licence on the same page.

### D244, D245

Found on 2026-12-22 and entered as the coordinator's proposal *(to confirm by the approval of this framing)*. **They
block the next release.** Read on main at 0dfb7628:

- The shell starts `kitokey-voices` beside its own program (`src/telling.rs`), and no package holds it: transcription's
  `scripts/release.sh` tests it without copying it to `dist/`, does not build it at all in a container, and nothing in
  `modules/install` names it. A person would download the voices' files, 34 MB, and the step would then fail to start.
  1.0.0 is not affected: its shell does not start that program.
- The same script calls `curl`, and neither Launchpad's build nor Copr's has the network: the check « Built as
  Launchpad builds it » is red on it (run 51093882417). Past `curl`, it would fail on the crates: both source packages
  vendor those of `modules/*/Cargo.toml`, and `voices/Cargo.toml` is one folder deeper.

```mermaid
flowchart LR
    A["sherpa-onnx's archive,<br/>its sum recorded"]:::src --> T["Transcription's release<br/>(D244): built, then run<br/>on each system"]:::one
    C["The crates,<br/>vendored"]:::src --> T
    T --> G{"Does the package hold<br/>every program the<br/>shell names? (D245)"}:::two
    G -->|yes| K["rpm, .deb, Mac's app,<br/>Windows' zip and MSIX:<br/>the program run"]:::two
    G -->|no| X["No package"]:::stop
    classDef src fill:#374151,color:#fff
    classDef one fill:#065f46,color:#fff
    classDef two fill:#1e3a8a,color:#fff
    classDef stop fill:#7c2d12,color:#fff
```

**Legend** — grey: what is fetched beforehand, and travels inside the source packages · green: D244 · blue: D245 ·
red-brown: refused.

**sherpa-onnx is inside the program on every system**: its three archives hold static libraries only, ONNX Runtime among
them, so no library is shipped beside it. Read on 2026-12-22, with what stays unproven after D245:

| System | What the program still links | Proven by a check | Not proven before a release |
|---|---|---|---|
| Fedora | the C and C++ libraries (`ldd` on a debug build) | nothing in CI: the author's rpm and offline build | Copr's own build, which runs on a tag |
| Ubuntu 24.04 | expected the same; the link there was not tried yet | the .deb installed and run; the offline build | Launchpad's own builders, on a tag |
| Mac | libc++ and Foundation, by the crate's build script; the archive is compiled for macOS 11.0, the app asks for 14.6 | the app's signature; the program run from a copy signed without the sandbox, as `kitokey-llm` is | the voices told inside the sandbox; a Mac on 14.6; the Store's own reading |
| Windows | Windows' own; the C runtime is inside | the zip's program run; the MSIX holds it | the voices told from the installed MSIX |

No check tells voices with the real models from a package: `voices-bench.yml` does it from the source tree, on
Ubuntu. So before the tag, one meeting is told by hand from an installed rpm *(the framer's proposal, to confirm)*.

- **The prebuilt archive goes into the source packages** *(the coordinator's proposal, to confirm)*: 25 MB, its sum checked.
  No rule read forbids it. Copr asks for licences Fedora accepts, and says that its packages need not follow Fedora's
  packaging guidelines ([its page](https://docs.copr.fedorainfracloud.org/user_documentation.html)). Launchpad judges a PPA
  [by its licence](https://ubuntu.com/docs/launchpad/user/reference/launchpad-and-community/legal/launchpad-policies/),
  [refuses binary packages](https://ubuntu.com/docs/launchpad/user/reference/packaging/ppas/ppa/), and says
  nothing of a library inside a source package: that is a reading, not a written permission.
- **The missing program is looked for in the shell's built program**, not in its sources *(framer, to confirm)*: a module
  reads another's release artefacts, never its code (`B2`), and `windows/trial.ps1` already reads that file for an
  updater. The names are legible there: the seven programs 1.0.0 may start were found in the one installed from its rpm, and
  `kitokey-voices` in a debug build. The cleaner way, a list left by the shell's own release, is a third deliverable in a
  third module, about 40 lines: the one to take if this reading proves fragile.
- **Each package grows by about 18 MB** (a debug build, stripped, `gzip -9`); `windows/msix-size.json` is measured again
  at the release.
- **Its notices**: sherpa-onnx is Apache-2.0; ONNX Runtime is MIT, with 6,121 lines on its own third parties; Eigen,
  compiled in, is MPL-2.0. The archive carries no licence file: the texts come from each project, at the version built
  in. What is generated or copied is marked so in `.gitattributes`, whose line for notices does not reach `voices/`.
- **`kitokey.spec` names aarch64**, for which no package is built and no archive is pinned: it then says x86_64 alone.
- **The source scripts stay ignorant of a module's insides**: they run D244's script in each assembled module that has
  one, as they run its `release`, and vendor every `Cargo.toml` of those modules.

### D246

Entered on 2026-12-22, decided by the decider: the mock-up is the one source for the window's frame too. The boards of
D218 that show Settings draw its menu as a column on the left and name « Record » and « Settings »; no criterion said so, and the
window kept its tabs in a row, « Start recording » and an icon. What a board does not draw is not removed: the space
used, the bar's button, the fold of the sidebar. The layout at the smallest width is the coordinator's proposal *(to
confirm)*, since the boards are drawn at 1,280 px alone. It shares the shell's page with D224, D225 and D239b, so it comes
after the first two, and after D239b when that one is not cut. The stores' shots are made once, last: those on main date from 2026-12-14
and 2026-12-21, before this cycle's screens.

The tab « After a recording », which D218's board 1 draws, comes with the menu in a column: in French, six tabs in a row
take about 737 px where Settings' page is 720 px wide *(computed by D225's author, in Adwaita Sans at 15 px)*, and D123 holds them to one line.

The unchecked radio of the list rows (`.choice`) joins it: measured at 1.59:1 in light and 1.88:1 in dark on 2026-12-22, it is
raised to the 3:1 that the cards already keep (#1310). The row's own border, at 3.56:1 and 3.75:1, was enough until then.

**Amended on 2026-12-24**, decided by the decider: the stores' shots, its fourth criterion, become a deliverable of their own,
[cycle 20's D258](20-kitokey-complete-for-the-stores.md#d258-d140-d259), made once on the screens that cycle finishes. D246 is judged on its
three other criteria.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve, on the forge, the pull request that closes cycle 18 and starts this one (#1727); PDR-0012, PDR-0013, ADR-0025, the four records they amend and security rule 1 were approved with #1710 |
| D202 | the decider | later, on your word: record a real call of three or more people, give the number, and say in #129 whether the voices read right |
| D218 | the decider | read the mock-up the coordinator sends and answer in its pull request: accepted, or what to change; nothing that draws a screen is built before |
| D221, D224, D226 | the decider | once the author pushes a changed `modules/shell/registry/models.json`, sign it in your own terminal with the command the author gives in the pull request, as for D200's list; put each new model file in the bucket with the upload script the coordinator hands you, but not D226's Qwen3-4B and Qwen3-14B: with them the bucket passes 10 GB, and Hugging Face serves them |
| D239 | the decider | before the release that carries it, on that release's test build: *Settings* → *Engines* → *Voices* → « Online service or your server », choose OpenRouter or Mistral, paste your key, choose a model, read the warning and accept it; record a call of about ten minutes with two people or more who agreed, give their number, and say in #129 which service and model it was and whether the voices read right |
| D242 | the decider | once a release carries D241 and the pull request shows the benchmarks' table, each new model's compatibility and the 12B's run, in this order: (1) in the signing worker, take the `Qwen3-` files off its list of files, Qwen3-4B's and Qwen3-14B's too: Hugging Face serves them; (2) in Cloudflare, *R2* → `kitokey-models`, delete those files, before anything is added; (3) upload `gemma-4-12b-it-qat-q4_0.gguf` alone, with the upload script the coordinator hands you; (4) add that name to the worker's list; (5) in your own terminal, at the pull request's head: `minisign -Sm modules/shell/registry/models.json -s ~/.minisign/kitokey-models.key`, and give the coordinator the `.minisig` file. Between (1) and (4), Hugging Face serves what is asked |
| D229 | the decider | in [Partner Center](https://partner.microsoft.com/dashboard), Kitokey → *Start your submission* → *Packages*: upload the MSIX attached to the release; *Pricing and availability* → *Visibility* → *Private audience* → *Create a new group* with each tester's personal Microsoft account address; submit; once published, send testers the link of *App identity* → *URL if your app is only visible to certain people* |
| D140 | the decider | say to the coordinator whether Apple validated the developer account; once it is: in App Store Connect, *Users and Access* → *Integrations* → *App Store Connect API* → generate a key (role App Manager), and give the key, the distribution certificate and the provisioning profile as the repository secrets D134 names; then *TestFlight* → a group of internal testers |
| D229, D140, D231 | the testers | install from the private link or TestFlight, record a real call, check the minutes come with nothing installed, and answer in #482 (Windows) or #426 (Mac) |
| D242 | a tester with a computer of 32 GB | after the list is signed: in *Settings* → *Engines* → *Minutes*, take Gemma 4 26B-A4B, write the minutes of a meeting, and say to the coordinator whether they came whole |

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| A release tag pushed before D245 is merged: Launchpad's and Copr's builds fail, the other packages miss the voices' program | the coordinator, who pushes no tag before | the next release | until D245 is merged |
| Launchpad or Copr refuses a source package that holds a prebuilt library | Launchpad, Copr | the voices on that system | known at the first tag |
| D218's answer comes late | the decider | D222 to D232's screens; A1, D221, D220 and W go on | the cycle's third day |
| Apple's validation of the developer account (created 2026-11-29) | Apple | D140's upload, D134's signing with a real identity | none given; D140 deferred again if not by the cycle's fifth day |
| Partner Center's certification of the private-audience submission | Microsoft | testers on Windows | days, known at submission |
| App Review reads downloaded models against 2.4.5 (iv) | Apple | the first external TestFlight build | at its review |
| The services' answers are known from their documentation alone | the decider's real call (*What needs a person*) | the release that carries D239; its merge goes on, on the fake service | before that release |
| A call of an hour or so is refused: OpenRouter's 25 MB and 60 s of processing, Mistral's window | the services | nothing: said on the page, « On this computer » offered | none |
| OpenAI stops `whisper-1`, its only transcription model in Kitokey (#1802) | OpenAI | nothing here; the next framing takes it | 2027-02-26 |
| D242's gestures come late | the decider | D242 alone: the list can be signed after the cycle, with no release, once D241 is in an app | the cycle's twelfth day |
| A1 over 800 lines in deletions | the budget | A1's single pull request | A1's first day |

## Out of scope

A native window material for the bar (Mica, vibrancy); one illustration per first-run screen; an engine question,
sharing or « after a recording » in the first run; the Mac App Store's trial (D139); a
confidential meeting written online (#1335); `summary`'s handling of an Ollama server's window; sherpa-onnx and ONNX
Runtime built from their sources.

## Later

- One illustration per first-run screen, in « Direction 1 »'s family (the audit's 2d, P3).
- The bar's native material where the system gives it, once Tauri's per-system support is read (6c).
- D139, the Mac App Store's trial, before the paid release on macOS.
- The rest of #936: playback speed, the double header under GNOME, the bar's first frame.
- The voices by an online service: `diarized_json` for a vLLM server; Opus in place of FLAC, over two hours in
  OpenRouter's 25 MB by [its own count](https://openrouter.ai/docs/guides/overview/multimodal/stt.md), if long meetings
  are refused there: an encoder new to the project.
- The design backlog's other lines.
- Transcription and voices on newer models through transcribe.cpp; Qwen4; Voxtral 3 (#1802): D241 to D243's notes say when.

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: two weeks *(framer, to confirm)*. At the circuit breaker, cut in this order: D231, D230, D232,
   D226, D242, D239 then D240 — both when D239 is cut before D240 is merged, which alone gives the person nothing; D238's
   engine then stays unreached until a later cycle replaces it — *(framer, to confirm)*, D140 (deferred again without
   Apple's validation), D228's third criterion, D224 (the model then chosen in the card's menu), D225's second criterion.
   D242 goes early because it is the one that can be done later without a release; D241 and D243 are cut last of the
   deliverables entered on 2026-12-22, and D242 falls with them *(framer, to confirm)*.
   D246 is cut after D242 and before D239 *(the coordinator's proposal, to confirm)*; the stores' shots are then made without it.
   **D244 and D245 are not cut**: without them no release can be made *(the coordinator's proposal, to confirm)*.
   Whether they fit: D241 and D243 do if D223 to D226 are merged by 2026-12-26; D242 does only if its gestures follow
   at once. With D239 and D240 in the same days, there is no room for a second try.
2. #975: each system's own word for where a key is kept *(framer, to confirm)*.
3. PDR-0012 decision 5: « modèle » said again for the AI chosen inside an engine, amending PDR-0008 decision 5 — the
   framer's reading of the decider's « model cards » *(to confirm)*.
4. The private audience pays the price set (Microsoft): the decider sets « Free » for the testers' submission, or
   testers run on the trial (PDR-0005).

## Closure

**Prepared on 2026-12-24, not closed yet**: the cycle stays `accepted` until D242 and #1870 are merged. Closed early, with the
outcome **shipped**, under the decider's standing decision of 2026-10-29 that dates are estimates. The decider's approval of this
pull request is their word for it.

**To write on the day it closes**, unknown today:

- [ ] D242: its record, then its state and its row below
- [ ] D246: its record on its three criteria, then its state and its row below
- [ ] #1870: the pull request that corrects it, and the version it is released in
- [ ] `status`, `outcome`, `ended_on`; cycle 20's `status`, `start` and `end`
- [ ] The sorting of the open issues, read again if one is opened or closed until then
- [ ] The decisions due that day, by `nstack plan`: ADR-0014 and ADR-0020 are due on **2026-12-31**, if the cycle closes on that day or later

**Delivered and accepted (31 of 34 on 2026-12-24)**, from their records (`nstack deliver --write-states`). Each line says only
what the pull requests said was not proven; « a real Mac or Windows » means that nobody has looked at that screen there.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D202 | The number of people asked, the voices on the lines | #1722, #1760 | A real call of three or more; a screen reader; the marks in a Windows contrast theme |
| D208 | The licences opened with no network | #1720 | An installed package on each system |
| D130 | The summaries' formats in Settings | #1719, #1751, #1757 | — |
| D218 | The mock-up | #1749 | — |
| D219, D220 | Kitokey's own engine alone, its key | #1752, #1753 | — |
| D221 | The default models on one gesture, the signed list | #1796 | A real download from Kitokey's store; two mutants of the download queue survive |
| D222 | One download control | #1806, #1813 | A real download from Kitokey's store |
| D223, D224, D225 | Engines, model cards, « Redo… » | #1832, #1845, #1848 | A real Mac or Windows |
| D226 | « Recommended » by the computer's memory | #1821 | — |
| D227, D228 | The first run in three screens | #1788 | A real Mac or Windows |
| D229 | The testers' package for Windows | #1783 | The guard on a real published release |
| D134 | The Mac app sandboxed, signed, uploaded | #1759 | The microphone and the Mac's sound in the sandbox: a person's, on TestFlight |
| D230, D231 | The bar, a pill that opens where it was left | #1769 | A real Mac or Windows |
| D232 | The steps after a recording | #1770 | A screen reader |
| D233 to D237 | The shell's files bounded, then split | #1750, #1790 | — |
| D238 | A first online engine for the voices | #1822 | The real service; its engine was then replaced by D240 |
| D239 | The voices by a service of one's choice | #1861 | A call to a real service |
| D240, D244 | Any service for the voices; their program released | #1840 | A call to a real service |
| D241 | A model changed by the list alone | #1855 (criteria 1 to 3), #1863 (4 to 6) | A real model run with an entry's own settings |
| D243 | Qwen3's settings for Qwen3 alone | #1839 | Qwen3.5 was not run |
| D245 | The voices' program in every package | #1858 | The voices told in the Mac's sandbox and from the installed MSIX; Copr's builders |
| D242 | The minutes' models of the latest generation | *to write* | *to write* |
| D246 | Settings' menu, the sidebar | #1855, #1865 | *to write*; #1876, found on 2026-12-24, is open |

**D241's record is to be corrected before the closure**: it names #1863 for its six criteria, and #1855 held the first three. The
table above is right.

**Deferred (1)**: D140, back in cycle 20 under its id, its criteria unchanged.

**Amended (1)**: D246. Its fourth criterion is cycle 20's D258.

**The trials still owed by a person**, unless answered before the closure; none holds cycle 20: D202, a real call of three or
more people; D239, a real service for the voices; D242, a 32 GB computer for Gemma 4 26B-A4B; D229 and D231, the testers' real
call and the bar's place, on Windows (#482) and on a Mac (#426).

**The open issues**, sorted before cycle 20 was framed: none to close. Those kept are in cycle 20's deliverables or in its *Later*.

**Success criteria moved**: none recorded.

**Due at this closure, and read later**: `nstack plan` names ADR-0025, PDR-0012 and PDR-0013 because they mention this cycle's
testers. No tester has answered yet, so they are read on their own dates, **2027-01-31** for ADR-0025 and **2027-03-31** for the
two others: settled on 2026-12-24.

**Decisions amended with this closure**: PDR-0011, decision 5 (a name proposed by Kitokey, confirmed by the person); ADR-0023,
the voices' threshold without its limit on the processor's time.

**Documents brought current:** *to complete at the closure*. Cycle 20's file, PDR-0011 and ADR-0023, by this pull request.
