---
goal: "Everything the stores' listing shows is finished, and Kitokey is there: a meeting's page helps to read it again (its voices, their names, its title, its dates), an online service can be chosen for one meeting alone, the screenshots are made once, a crash can be told to us, and testers on the Mac install from TestFlight"
status: proposed          # accepted by the decider on 2026-12-24; cycle 19's closure starts it (C5)
appetite_weeks: 2         # confirmed by the decider, 2026-12-24
start: 2026-12-24         # moves to the day cycle 19 is closed
end: 2027-01-07           # start + appetite: the circuit breaker; moves with the start
accepted_on: 2026-12-24   # the decider accepted the proposal, its appetite, its lots and the framer's three recommendations, in their conversation with the coordinator
deliverables:
  - id: D247
    title: "Spike: how does a meeting's page look when it helps to read the meeting again, before it is built?"
    module: null
    state: ready
    acceptance:
      - "Given D218's boards and the page as it is, when the drawing is made, then `docs/project/drawings/D247-a-meeting-read-again/` holds, dated and frozen, in French and English and in light and dark: « Redo the voices » with each reason it is not offered, a name proposed for a voice beside the line it was read in, accepted or set aside, the button that proposes a title and what it says with no minutes, the player's speed, and, in the calendar's panel as it is, a line that comes from another section than the actions, and D261's crash report: offered at the start, read in full, and opened from Settings; with no new token nor colour"
      - "Given the drawing, when the decider reads it in its pull request, then their answer is recorded there: accepted, or what to change; nothing of D254 to D257, nor of D261, that draws a screen is built before"
  - id: D248
    title: "A meeting can be transcribed by Mistral's own service: the program asks for the times it needs"
    module: transcription
    state: ready
    acceptance:
      - "Given a service that gives segments only when `timestamp_granularities` asks for them, as Mistral's does, when `kitokey-transcription` sends it a span, then the request asks for the segments' times and the answer's segments are read with them; held by the module's tests on a fake service that refuses or leaves out the times without that field, red on main today"
      - "Given OpenRouter or a server of the person's own, when it is asked, then its transcript is made as before, a server that ignores the field included; held by the module's tests"
      - "Given the voices' bench (`.github/workflows/voices-bench.yml`, `modules/transcription/voices/scripts/bench.py`), when a run takes more than 11 % of the call's length, then the time and its share are reported and the run does not fail for it, `--most` gone; its other failures stay (turns that differ from one run to the next, a segment or a voice missed, under 80 % of the segments on the right voice); held by the bench's own run and the sheet reading the diff"
      - "Given a service that still gives no times, when it is tested or asked, then the failure is `provider.no_times`, as today; held by the module's tests"
  - id: D249
    title: "Spike: can transcribe.cpp hear with Parakeet v3, and tell the voices, on the graphics card of the computers Kitokey supports?"
    module: null
    state: ready
    acceptance:
      - "Given the question, when the study starts, then its thresholds are written in #129 before the first run: it builds and runs on Linux, Windows and macOS; it falls back to the processor when no graphics card answers; it gives a time for each segment, or what a segment can be made from; its licence and its models' are ones the GPL accepts; and published measurements, each with its source and date, put its French and its English no lower than the Whisper model Kitokey recommends"
      - "Given those thresholds, when the study ends, then #129 answers yes or no to each, for the transcription and for the voices apart, beside the same reading of sherpa-onnx, which Kitokey already ships; what could not be run here is said « not run here » and never counts as a no (`rules/always.md`, 4)"
      - "Given a yes, when it is recorded, then an ADR is proposed for the engine; given a no, then one line of #129 closes the question with its reason; in both cases no product code changes"
  - id: D250
    title: "An online service can be chosen for one meeting alone, and the next ones stay as Settings say"
    module: shell
    state: ready
    issues: ["#1794"]
    acceptance:
      - "Given Settings that keep every step on this computer, when a service is set up from a meeting's « Redo… » and that meeting is made with it, then that meeting alone is made there, Settings' choice is the same before and after, and the next meeting is made on this computer; held by the e2e and the shell's tests, red on main today"
      - "Given that service, when it is chosen for the meeting, then the warning that names the address and what is sent is read and accepted before anything leaves; declined, nothing is sent and nothing is kept; held by the e2e on a fake service that counts what it receives"
      - "Given a meeting marked confidential, when its « Redo… » opens, then no service can be chosen for it, as today; held by the e2e"
      - "Given a service set up for one meeting, when its key is kept, then it is in the system's keyring under the service's host, as Settings' are, and in no file; the service can be used again for another meeting and forgotten in Settings; held by the shell's tests"
  - id: D251
    title: "A service offers only the transcription models that give times, and Mistral is one of the services offered"
    module: shell
    state: ready
    issues: ["#1857", "#1756"]
    acceptance:
      - "Given OpenRouter's list of transcription models, when Settings offer them, then only those that declare the times of segments are offered, and `openai/whisper-1`, which stops on 2027-02-26, is not; held by the shell's tests on a fake list of 40 models, red on main today"
      - "Given a person who had chosen a model no longer offered, when Settings or a meeting's « Redo… » opens, then it says that this model is no longer offered and proposes one that is; nothing is replaced nor sent without their gesture; held by the shell's tests and the e2e"
      - "Given the services offered for the transcription, when the list is drawn, then Mistral is among them with its models, and a key is tested before it is kept; held by the e2e on a fake service, once D248 is merged"
      - "Given Settings' switch rows, when the sources are read, then one shared helper draws them all and the inline copies are gone, their names, sentences and keyboard use unchanged; held by the e2e's scenarios that reach them"
  - id: D261
    title: "When Kitokey crashes, it says so at the next start and offers a report, which leaves only by the person's gesture"
    module: shell
    state: ready          # observability, asked by the decider before the publication, 2026-12-24
    acceptance:
      - "Given Kitokey stopped by an error of its own, when the local log is read, then one line says the time, the version, the system and the place in the code, and never the error's sentence, which may quote a meeting; held by the shell's tests, which stop it on a sentence holding a marked word, red on main today"
      - "Given Kitokey gone without closing, by a fault no code of ours could log, when it starts again, then the report is offered; closed by the person, by the end of the session or by the computer switched off, nothing is offered; held by the shell's tests and the e2e"
      - "Given a crash, when Kitokey starts again, then the report is offered once and shown in full before any gesture; the person copies it, or opens it in their own mail program, addressed to `support@kitokey.com`; Kitokey itself opens no connection; set aside, it does not come back for that crash; held by the e2e, red on main today"
      - "Given the program of the transcription, of the voices or of the minutes stopped abruptly, when the log and the report are read, then they name that program and how it ended, and the meeting's page says its failure as today; held by the shell's tests on programs that stop themselves"
      - "Given Settings, when the report is asked for, then the same report opens, with or without a crash; held by the e2e"
      - "Given a meeting whose words, title, names, folder and service are marked, when any report is made, then none of the marks is in it, nor a key; held by the shell's tests"
      - "Given the report, offered or opened from Settings, when axe-core reads it and the keyboard alone is used, then no violation is found and every action is reached; held by the e2e"
  - id: D252
    title: "The contract of the minutes' program says how a name is proposed for a voice, with the line that shows it"
    module: contracts
    state: ready
    acceptance:
      - "Given `contracts/summarising/v1/`, when it is read, then it says how the program is asked to propose names, and what it answers for each voice: one name with the line of the transcript it was read in, or nothing; with examples of both; held by the contracts' tests, which refuse a name with no line"
      - "Given a consumer written for the contract as it is today, when it reads the new one, then nothing it relies on has changed; held by the contracts' comparator, which reports an addition alone"
  - id: D253
    title: "Kitokey reads in a meeting who is called what, and proposes a name for a voice only with the line that shows it"
    module: summary
    state: ready
    acceptance:
      - "Given a meeting whose voices are told apart, when names are asked for, then each voice gets at most one name with the line it was read in, as D252 says, and a voice nothing names gets none; held by the module's tests on a fake model, red on main today"
      - "Given a model that answers a name that is not in the line it cites, a line that is not in the transcript, or a voice that does not exist, when its answer is read, then that proposal is dropped and the others are kept; held by the module's tests"
      - "Given a provider that is not on this computer, when names are asked for, then the program refuses and sends nothing; held by the module's tests on a fake service that counts what it receives"
      - "Given an invented meeting in which people are called by their names, when the program asks the engine Kitokey ships, then proposals in the contract's form come back; the sheet records which were right, on the right voice, and no figure of quality is claimed from it"
  - id: D254
    title: "The voices of a meeting can be told again from its page, and when they cannot, the page says why"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting whose voices were told, when « Redo the voices » is pressed and a number given, then the voices alone are made again, the transcript's file is the same byte for byte, and the names the person gave are kept as PDR-0011 says; held by the e2e with a fake voices step"
      - "Given a meeting whose voices cannot be told — the step is off, the transcript carries no date of its own making, or the call's side holds no speech —, when its page is drawn, then it says which of the three it is, in one sentence that says what to do when something can be done; held by the e2e for each of the three and by `tests/words.rs`, red on main today"
      - "Given each of these states, when axe-core reads the page and the keyboard alone is used, then no violation is found and every action is reached; held by the e2e"
  - id: D255
    title: "Kitokey proposes a name for a voice, shows the line it read it in, and the person confirms it"
    module: shell
    state: ready
    acceptance:
      - "Given D253's proposals, when the meeting's page shows a voice without a name, then the name is shown as proposed, with the line it was read in, and one gesture accepts it for all the lines of that voice or sets it aside; held by the e2e with a fake program, red on main today"
      - "Given a proposal nobody accepted, when `speakers.json`, the transcript, the minutes, an export and a send are read, then the name is in none of them; held by the shell's tests"
      - "Given a voice the person already named, when names are proposed, then that name is neither replaced nor questioned; a proposal set aside does not come back for that voice until its voices are told again; held by the shell's tests"
      - "Given a meeting whose minutes are written by an online service, when its page is drawn, then no name is asked of that service; held by the e2e on a fake service that counts what it receives"
  - id: D256
    title: "« Kitokey proposes a title »: the title the minutes gave is offered again, and the person's own comes back in one click"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting the person named, whose minutes hold a title, when the button is pressed, then the minutes' title takes its place at once, no model is asked, and one click gives the person's title back; held by the e2e, red on main today"
      - "Given a meeting with no minutes, when the button is pressed, then the page says that a title comes with the minutes and offers to write them; held by the e2e and `tests/words.rs`"
  - id: D257
    title: "A meeting is played faster or slower, and Kitokey remembers it"
    module: shell
    state: ready
    issues: ["#936"]
    acceptance:
      - "Given a meeting's player, when the speed is chosen with the mouse or the keyboard, then the sound plays at that speed, the highlighted line follows it, its name says the speed to a screen reader, and the choice is kept for the next meeting; held by the e2e, red on main today"
  - id: D260
    title: "A clear date in any section of the minutes is offered to the calendar, not the actions' alone"
    module: shell
    state: ready          # added on the coordinator's word, 2026-12-24
    issues: ["#1878"]
    acceptance:
      - "Given a format with a section of the person's own, whose line names one clear date, when the meeting's page is drawn, then « Calendar » counts it, and its panel shows the line, the date in full and its passage, nothing ticked; held by the e2e, red on main today"
      - "Given the same event named by an action and by another section, when the panel opens, then it is offered once; held by the shell's tests and the e2e"
      - "Given a line with no clear date, or with two, when the minutes are read, then it offers nothing; held by the shell's tests"
      - "Given a calendar file saved again after the minutes changed, when a calendar reads it, then no event replaces the event of another line (`contracts/exporting/v1`, `id`); held by the shell's tests"
  - id: D258
    title: "The stores show Kitokey as it is: the screenshots made once, on the finished screens"
    module: install
    state: ready          # cycle 19's D246, criterion 4, made a deliverable on the decider's word, 2026-12-24
    acceptance:
      - "Given the stores' four shots, when the screens of D250, D251 and D254 to D257, and D260's, are merged, or cut, then they are made once, in French and English, for Windows and the Mac, from an invented meeting, at the sizes each store asks for; until then a pull request makes one again only when a test of the shots fails; held by the sheet, and the decider's approval of `docs/store/`"
      - "Given the listings, when their files are read, then every shot they name exists at its size, in both languages, and no sentence promises what the shots do not show; held by the test of the listings' files and the sheet"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: ready          # back from cycle 19 (deferred at its closure) under its id, criteria unchanged; TestFlight alone in this cycle (the decider, 2026-12-24)
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D259
    title: "The secrets that publish Kitokey are given only to `main` and to a release's tag"
    module: install
    state: ready
    issues: ["#1784"]
    acceptance:
      - "Given each workflow that reads a secret to sign, upload or publish (Apple, Launchpad, Copr, Windows), when it is read, then the job that uses the secret names a GitHub environment and no other job reads it; held by a test that reads the workflows, red on main today"
      - "Given those environments, limited to `main` and to `v*` tags, when a run starts from another branch, then it receives none of these secrets, and a run on `main` still publishes; held by the sheet, which links a run of each"
  - id: D262
    title: "A crash reported by a store can be read: each published version's symbols are kept and given to the stores"
    module: install
    state: ready          # observability, asked by the decider before the publication, 2026-12-24
    acceptance:
      - "Given a version that is published, when its packages are made for Linux, Windows and the Mac, then the symbols of each program of ours are kept with the release, under its version and its system, and the packages still hold none; held by a test that reads the same identifier in a program and in its symbols, red on main today, and by the sheet, which links a run of each system"
      - "Given the Microsoft Store, when its upload file is made, then it is an `.msixupload` that holds the package and its symbols (`.appxsym`); held by a test that opens the file"
      - "Given the Mac's package, made without Xcode, when it is sent to App Store Connect, then its symbols go with it if App Store Connect takes them that way; if it does not, or if no upload could be made in this cycle, they are kept beside it and the page of the third criterion says so; held by the sheet"
      - "Given a crash seen in a store, when the written procedure is followed, then it says where each store shows it, what the person must have agreed to, and how the kept symbols give the names back; it is tried on a crash made on purpose with a published version's program, and what was not seen on a store's own report is written « not verified »; held by the sheet"
---

# Cycle 20 — Kitokey complete for the stores

> The framework's words: `.nstack/handbook/glossary.md`.

## Goal

Cycle 19 made Kitokey ready by itself. The stores will show a meeting's page: what is on it must be finished before it
is photographed. Three things are missing there. The voices cannot be told again, and nothing says why. A name is typed
by hand although someone said it aloud. A meeting can go to an online service only by sending every meeting there. This
cycle finishes them, then makes the screenshots once and puts Kitokey in the hands of testers on the Mac. Once it is
sold, nobody can be asked what went wrong: a crash must be able to reach us, and only if the person sends it.

```mermaid
flowchart LR
    Z["0 · Drawing<br/>D247"]:::free --> D
    A["A · Transcription<br/>D248, D249"]:::free --> B["B · Services, crashes<br/>D250, D251, D261"]:::shell
    Z -. "D261 alone" .-> B
    C["C · Names<br/>D252, then D253"]:::free --> D["D · The meeting's page<br/>D254, D255, D256, D257, D260"]:::shell
    B --> D
    D --> E2["E · Screenshots<br/>D258"]:::store
    E1["E · Secrets, TestFlight, symbols<br/>D259, D140, D262"]:::free --> E2
    classDef free fill:#065f46,color:#fff
    classDef shell fill:#1e3a8a,color:#fff
    classDef store fill:#7c2d12,color:#fff
```

**Legend** — green: starts the first day · blue: the shell, one lot after the other · red-brown: last · an arrow: must
be merged, or answered, before · dotted: holds one deliverable of the lot, not the lot.

## Lots

One lot, one pull request, one sheet; lot C is two, a contract being merged before what uses it. Sizes are the framer's
estimates, in written lines.

| Lot | Deliverables | Module | Size | Main risk |
|---|---|---|---|---|
| 0 | D247 | none | a drawing | A late answer holds lot D, and D261's screens |
| A | D248, D249 | transcription; none | 200, and a proposed ADR | No real call without the decider's key; the bench's workflow is a path the decider approves |
| B | D250, D251, D261 | shell | 1,600 | What may leave the computer: nothing without a gesture; about 100 lines over the limit |
| C | D252, then D253 | contracts, then summary | 150, then 500 | A right name on the wrong voice: hence the line shown |
| D | D254, D255, D256, D257, D260 | shell | 1,400 | It waits for the drawing, B and C; about 100 lines left |
| E | D258, D140, D259, D262 | install | 600, the shots apart | Gestures of the decider's, and Apple |

**A lot holds six deliverables at most** (`lot_size`, four until this pull request; decided by the decider, 2026-12-24). What
is read again stays the limit: 1,500 lines and 60 files. **Lot B's estimate passes it by about 100 lines**: if the count
confirms it, #1756, the switch rows' shared helper (about 100 lines, nothing waits for it), leaves the lot first.
D260 took the place of #1578 and #1326, about 350 lines, which are in *Later*.
**D261's screens are coded only once the decider has answered D247**; what it logs is not held. If the answer is late, D261
leaves lot B for a lot of its own, with a third whole run: it is not cut.

**Whole end-to-end runs: two**, one for B and one for D. A, C and E need none.

**The appetite, counted again**: about 4,450 written lines against 3,750 before D261 and D262, 19 % more, with the same runs.
The two weeks still hold *(the framer's estimate)*, with no room left: a lot late is answered by the order of the cuts.

## Deliverables

### D247

The screens are drawn once, from D218's components. D260 changes no screen: a board shows, in the calendar's panel as it is,
a line that comes from another section. The fourth reason a meeting has no voices, that nobody gave their number, is the
question the page already asks.

### D248, D249

D248 is small and comes first: `src/online.rs` asks for `verbose_json` alone, and the shell does not offer Mistral for that
reason (`src/providers.rs`, `hearing`). A call to the real service is the decider's (*What needs a person*). Its pull request
also takes the 11 % out of the voices' bench, a limit ADR-0023 no longer sets: decided on 2026-12-24, the time is reported and
never fails a run.

D249 answers one question for two steps, because one library covers both. transcribe.cpp runs Parakeet v3 and has models
that tell voices [1]. It moves fast: 14 releases from 2026-08-17 to 2026-12-07, v0.6.0 the last [2]. The engine a « yes »
would choose is built in a later cycle.

### D250, D251

They share `redo.js` with lot D, so they are merged before it. D250 changes neither what is the default nor
PDR-0012: a service is still set up in one form, its warning read before its first sending. D251's list is the one
OpenRouter publishes with what each model declares [3]: 40 models on 2026-12-24. The four Voxtral Transcribe 3.0 and 3.1
declare the times of segments; `gpt-transcribe`, `gpt-4o-transcribe` and `gpt-4o-mini-transcribe` declare `json` alone.

### D261, D262

Asked by the decider on 2026-12-24, before the publication: free, and reliable. Read on main at 224de239: the log says each
step and never a meeting's words (ADR-0007), but no line is written when Kitokey itself crashes, and the only diagnostic is a
meeting's, in developer mode. No symbols are kept, on any system.

- **The error's sentence is never kept.** Rust's own may quote the text it failed on: a meeting's words. Its place in the code
  is enough, as for the page's errors today (`src/log.rs`, `page_failed`).
- **Nothing is sent by Kitokey**, so PDR-0003 is not opened: the person's own mail program sends, or nothing does.

What the stores give, read on 2026-12-24:

| Store | What is written by its publisher | Not verified |
|---|---|---|
| Microsoft | An upload file may hold an `.appxsym`; without it, « no crash analytic or debugging information will be available » [9]. The *Health report* shows crashes, and stack traces « where applicable » [10] | That it does so for a desktop program in an MSIX: [10] is titled for GDK games. What the person must have agreed to |
| Apple | Symbols may go with the upload; without them the reports come without names [11]. The person agrees through « Share with app developers » [12]. A tester's crash is in App Store Connect, *TestFlight* → *Feedback* → *Crashes*, for 120 days [13] | That symbols can go with a `.pkg` made without Xcode |

[9] [Packaging an MSIX](https://learn.microsoft.com/en-us/windows/msix/package/packaging-uwp-apps) ·
[10] [Health report](https://learn.microsoft.com/en-us/windows/apps/publish/health-report) ·
[11] [Debugging information](https://developer.apple.com/documentation/xcode/building-your-app-to-include-debugging-information) ·
[12] [Share analytics, Mac](https://support.apple.com/guide/mac-help/share-analytics-information-mac-apple-mh27990/mac) ·
[13] [Tester feedback](https://developer.apple.com/help/app-store-connect/test-a-beta-version/view-tester-feedback).

### D252, D253, D255

Decided by the decider on 2026-12-24: Kitokey proposes a name with the line it was read in, and the person confirms. PDR-0011
decision 5 is amended in this pull request. Three limits bind the three deliverables:

- **On this computer alone.** No online service is asked who is called what.
- **No proof, no proposal.** The line is checked by the program, not believed from the model.
- **Nothing is written before the gesture.** `speakers.json` takes a confirmed name as it takes a typed one.

A name can be right and belong to another voice: « Thank you, Claire » is said to Claire, not by her. The line is shown for
that reason *(the framer's judgement; no published measure was found or is cited)*.

### D254

The reasons are read in `src/telling.rs`, `asked`: the step off, a transcript with no `made`, no segment on the call's track.

### D256

No model and no contract: the minutes' title stays in `minutes.md`, the person's is in `title.txt` and is read first
(`src/sessions.rs`, `title_of`).

### D257, D260

D257 takes up what is left of #936. D260 entered on 2026-12-24; its causes are in #1878. The example meeting's missing day
(#1877) is a separate defect, corrected outside this cycle.

### D258, D140, D259

D258 is what was left of D246. It comes last, so that no screen is photographed twice. D140 goes as far as TestFlight:
selling on the Mac waits for the trial (D139), first in the next cycle. D259 and D140's code start the first day.

## The models read against the market

Rule 1 of [the framing's rules](../rules/framing.md), read on 2026-12-24 against D242's tables in
[cycle 19](19-kitokey-ready-by-itself.md#d241-d242-d243). **The signed list does not change.**

| Step | What was read | What follows |
|---|---|---|
| Transcription, online | Voxtral Transcribe 3.1, Mini [4] and Small [5], is out, in public preview; the name `latest` is given on the pages of 3.0 [6] [7] | Offered through D251. OpenAI's `whisper-1` leaves OpenRouter's offer before 2027-02-26 |
| Transcription, on this computer | transcribe.cpp v0.6.0 runs Parakeet v3 [1] | D249 |
| Voices, on this computer | transcribe.cpp lists two models that tell voices [1]. **No published comparison was read** | D249 reads them |
| Minutes, on this computer | Qwen4: a reported defect, wrong grammar and foreign words in French and in Polish, is open, with no answer from a maintainer [8]. Vectara's figures are those of 2026-11-30, unchanged. **EuroEval's date was not read again** | Nothing: Qwen4 stays out on cycle 19's two conditions |

Sources, read 2026-12-24: [1] [transcribe.cpp's README at v0.6.0](https://github.com/handy-computer/transcribe.cpp/blob/v0.6.0/README.md) ·
[2] [its releases](https://github.com/handy-computer/transcribe.cpp/releases) ·
[3] [OpenRouter's transcription models](https://openrouter.ai/api/v1/audio/transcriptions/models) ·
[4] [Mini 3.1](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-1) ·
[5] [Small 3.1](https://docs.mistral.ai/models/voxtral-small-transcribe-3-1) ·
[6] [Mini 3](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-0) ·
[7] [Small 3](https://docs.mistral.ai/models/voxtral-small-transcribe-3-0) ·
[8] [llama.cpp's issue 34491](https://github.com/ggml-org/llama.cpp/issues/34491).

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve, on the forge, the pull request that closes cycle 19 and starts this one; it also amends PDR-0011 and ADR-0023 |
| D247 | the decider | read the boards in the drawing's pull request and answer there: accepted, or what to change |
| D248, D251 | the decider | once both are in a test build: *Settings* → *Engines* → *Transcription* → « Online service or your server », choose Mistral, paste your key, read the warning and accept it; transcribe a meeting whose people agreed, and say to the coordinator whether the lines carry their times |
| D259 | the decider | in the repository's *Settings* → *Environments*, create the environments the pull request names, limit each to `main` and to `v*` tags, and move into them the secrets it lists |
| D140 | the decider | say to the coordinator whether Apple validated the developer account; once it is: in App Store Connect, *Users and Access* → *Integrations* → *App Store Connect API* → generate a key (role App Manager), and give the key, the distribution certificate and the provisioning profile as the repository secrets D134 names; then *TestFlight* → a group of internal testers |
| D140 | the testers | install from TestFlight, record a real call, check that both sides are heard and that the minutes come with nothing installed, and answer in #426 |
| D262 | the decider | in Partner Center, at the next submission, give the `.msixupload` in place of the `.msix`; once people use that version, follow the written procedure and say to the coordinator whether its crashes show their stack |
| D258 | the decider | look at the screenshots in the pull request and approve it: `docs/store/` is yours |

Cycle 19's trials not answered at its closure are listed in its *Closure*; they hold nothing here.

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| D247's answer comes late | the decider | lot D, then the screenshots; D261 leaves lot B | the cycle's third day |
| Apple's validation of the developer account | Apple | D140's upload; the rest of lot E goes on | none given; D140 deferred again if not by the cycle's tenth day |
| Lot B is late | the team | lot D, which changes the same files | the cycle's sixth day |
| Few names are said aloud in a meeting | — | nothing: a voice without a name stays « Voice 1 » | none |
| OpenAI stops `whisper-1` | OpenAI | nothing once D251 is released | 2027-02-26 |

## Out of scope

The Mac App Store's sale and its trial (D139); a name proposed by an online service, from a calendar or from a call's
platform; a voice remembered from one meeting to the next (#1230); a new transcription or voices engine built; a change of
the signed list of models.

## Later

- **D139, the Mac App Store's trial: first in cycle 21**, before the paid release on macOS.
- #1578, one way to write durations, and #1326, « Show » after an export: left lot D for D260.
- #1866 (*ring* deprecated, four modules) and #1155 (dependencies audited, six modules): one lot of dependencies.
- #1437, what is left of the long meetings' tasks since #1864 and #1873.
- #1215, a meeting left as WAV; #1454, the search heard by a screen reader on Linux; #1798, an 8 GB computer.
- #1841 and #1442, two tests of the shell.
- The engine D249 would choose. Qwen4, on cycle 19's two conditions.
- **A crash report sent by itself**: after the publication, off unless the person turns it on (PDR-0003), and only if D261 and
  D262 are not enough. Candidates: GlitchTip, Bugsink, Sentry.
- The design backlog, but for what D247 draws again.

## Open questions

**Blocking:** none.

**Not blocking:** none.

**If the cycle runs short**, cut in this order, settled on 2026-12-24: D257, D249, D260, then D255 with D252 and D253.
D261 and D262 are not cut.

## Closure

<Written at the end.>

**Documents brought current:** <at closure>
