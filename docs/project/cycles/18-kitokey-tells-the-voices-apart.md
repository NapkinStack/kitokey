---
goal: "After a call, the person gives the number of people who spoke and Kitokey tells their voices apart on the transcript, on this computer; Whisper still writes the transcript when a graphics driver fails; and the window's focus, primary actions and tooltips follow one rule each, with the licences readable offline"
status: proposed          # the decider accepts
appetite_weeks: 1         # the coordinator's proposal of 2026-12-15, as cycles 16 and 17 *(framer, to confirm)*
start: 2026-12-15         # moves to cycle 17's closure day when it is accepted while cycle 17 runs (C5)
end: 2026-12-22           # start + appetite: the circuit breaker, where the cycle is re-planned
deliverables:
  - id: D198
    title: "The voices a step tells have a contract of their own, `voices/v1`, before any program writes them"
    module: contracts
    state: ready
    acceptance:
      - "Given ADR-0023's `voices.json` (the transcript's `made` it was aligned on, the engine, the model, the hint, `ran_on`, `made`, `made_in`, `cost` and `currency` as `transcript/v1` says them, and `told`: a segment of `remote` known by its `start`, and its voice), when `contracts/voices/` is read, then it holds the schema, a README in the form of `transcript/`'s, and examples: a file that tells voices, a file of a number of one that tells none, and a file holding a hint and no `told` before the transcript is complete; held by the contracts' tests, which validate each example and refuse a file naming a segment of `local`, a label starting with `#`, or a `told` beside no `made`"
      - "Given `transcript/v1` and `session-audio/v3`, when the pull request is read, then neither changes; held by the contracts' comparator, which reports no change to either"
  - id: D199
    title: "A step of its own tells the voices of the call's track, on this computer, when the person gives their number"
    module: transcription
    state: ready
    acceptance:
      - "Given a meeting whose transcript is complete and a number of 2 or more given, when the voices step runs with the registry's first entry (sherpa-onnx's segmentation 3.0 and 3D-Speaker CAM++ zh_en common advanced, threshold 0.5), then it writes `voices.json` valid against `voices/v1`, every segment of `remote` takes the label of the turn covering most of it, labels renumbered 1, 2… in order of first speech, and no segment of `local` is named; held by the module's tests on the bench's synthetic call of known voices"
      - "Given a number of 1, when the step runs, then it writes a `voices.json` that tells no voice and asks no engine; held by the module's tests"
      - "Given the step killed at any point and run again, when it ends, then `voices.json` is the same but for `made` (D93), `derived/turns.json` is read back when the engine, the model and the hint are the same, and `transcript.jsonl`'s bytes are the same before and after; held by the module's tests, the kill points listed in the pull request"
      - "Given any run, when the meeting's folder and Kitokey's data are read after it, then no file holds an embedding (#1230): `derived/turns.json` holds times and labels only; held by the module's tests, which read every file the step wrote"
      - "Given the bench's call on GitHub's Ubuntu runner, when the step runs on the processor three times, then its median time is at most 11 % of the call's length (D191's threshold, ADR-0023's success criterion) and the same turns come out each time; held by the module's tests, the times in the pull request"
  - id: D200
    title: "Kitokey runs the voices step after the transcript, with the number the person gave, and reads the voices in the order the ADR sets"
    module: shell
    state: ready
    acceptance:
      - "Given `modules/shell/registry/models.json`, when it is read, then it holds a list `voices` whose first entry names the segmentation file and the embedding file (address, bytes, SHA-256, as ADR-0010's), the threshold and the hint `exact`; the registry's tests refuse a `voices` entry without SHA-256 or hint; the files are downloaded as D192's are, the worker first and Hugging Face behind; held by `tests/registry.rs` and the shell's tests against a local fake host"
      - "Given a number given before the transcript is complete, when the transcript completes, then the shell starts the voices step with it, as it starts transcription (ADR-0013); given while the step runs, then the step is stopped and started again with the new number; given again later, then the step runs again on the same audio and transcription is never run again; held by the shell's tests with a fake step"
      - "Given a segment's voice, when the meeting's page reads it, then it reads a `given` voice of `transcript.jsonl` first, then `voices.json` when it names the transcript's own `made`, then nothing, and a `voices.json` made on another transcript is not read; held by the shell's tests"
      - "Given the step turned off in Settings, or a meeting whose call's track holds no segment, when a recording ends, then no number is asked and no step runs; and in every case the minutes start without waiting for the voices; held by the shell's tests"
  - id: D201
    title: "Spike: how do the steps after a recording, the question of the number of people and the voices on the lines look, before they are built?"
    module: null
    state: ready
    acceptance:
      - "Given PDR-0011 and ADR-0023, when the drawing is made, then `docs/project/drawings/D201-after-a-recording/` holds, dated, the screens of: the end of a recording with its steps drawn as joined pills (transcript, voices, minutes) and the question of the number of people (1, 2, 3, 4, 5 or more; 1 splitting nothing), answered or ignored; a meeting's lines with « Voix 1 », « Voix 2 » and the naming of a voice (D113); Settings' voices step on and off; each in both languages and both themes, with the states `ux.md` names that apply (empty, running, done, failed)"
      - "Given the drawing, when the decider reads it, then their answer is recorded in the pull request that carries it, accepted or amended, and what they accept becomes D202's layout; held by that answer. A drawing refused is a delivered one: D202 is then built to the design system as it is"
  - id: D202
    title: "After a call, one tap gives the number of people who spoke, and the meeting's lines show « Voix 1 », « Voix 2 »"
    module: shell
    state: ready
    acceptance:
      - "Given a recording just ended whose call's track holds a segment and whose voices step is on, when the window shows the meeting, then it asks once, without blocking anything, how many people spoke (1, 2, 3, 4, 5 or more), the answer kept with the meeting and changeable later from the meeting's page; ignored, nothing is split and the lines keep « Les autres »; held by the e2e"
      - "Given a `voices.json` read as D200 says, when the meeting's page draws the lines of the call's track, then each shows its voice as « Voix 1 », « Voix 2 »… in both languages, and naming one voice names all its lines (D113); held by the e2e with a fake voices step"
      - "Given the screens of the question, the lines and Settings' step, when axe-core reads them in both languages and themes, then it finds no violation, the question is reachable and answered by keyboard, and the layout audit finds no overlap (D157); held by the e2e"
      - "Given D201's drawing accepted, when the screens are compared with it, then they follow it; held by the e2e's shots, set beside the drawing in the pull request *(framer, to confirm)*"
  - id: D203
    title: "The transcription program can be told to run Whisper on the processor"
    module: transcription
    state: ready
    acceptance:
      - "Given the program started with `--processor` beside `--model`, when it transcribes, then whisper.cpp is started without a graphics device and the transcript's `ran_on` says the processor; without the option, it runs as today; held by the module's tests, the argument forms listed in `main.rs`'s match *(framer, to confirm: the option's name)*"
  - id: D204
    title: "If Whisper ends on the graphics card before it wrote a line, Kitokey starts it once more on the processor and the transcript is still written"
    module: shell
    state: ready
    acceptance:
      - "Given a transcription program that ends with a failure before it wrote its first segment, having said it runs on a graphics device, when the shell sees it end, then it starts it once more with `--processor` (D203), logs that it fell back to the processor, and the transcript is written; held by the shell's tests with a fake program that ends unless `--processor` is given, red on main today"
      - "Given the second start failing as well, or a program that ends after it wrote a segment, or one that ran on the processor already, when it ends, then the failure is said once as today and no other start is made; held by the shell's tests"
  - id: D205
    title: "One focus ring for every field and option card, and one marker of the keyboard"
    module: shell
    state: ready
    acceptance:
      - "Given a select, a check box, a text field, a text area, a radio card (`.choice`, `.kinds .tile`), when it takes the keyboard's focus, then it draws the same ring as a button (D155: width, colour token, offset), never window.css's 3 px `--accent` ring; held by `tests/look.rs`, which reads the rules, and the e2e's shots; forced colours stay as D196 drew them"
      - "Given the recording bar, when its ring is decided, then it reads `data-keys` on the root (`:root:not([data-keys]) #small .bar-row button:focus-visible`), the class `keyed` and its two listeners (`window.js:6843-6844`) are gone and no stylesheet or script of `ui/` names the class `keyed`; CP and CW (no ring at opening, none after a pointer start, one after Tab) and the gallery's card ring stay green; closes #1314; held by `tests/look.rs` and the e2e"
  - id: D206
    title: "One primary action per view"
    module: shell
    state: ready
    acceptance:
      - "Given each view the e2e opens (the empty window, a meeting, Settings' tabs, each dialog), when its buttons are counted, then at most one is drawn as primary; the empty window's two « Démarrer un enregistrement » become one primary and one that is not; held by the e2e, which counts primary buttons in every view it shoots, red on main today"
  - id: D207
    title: "One tooltip at a time"
    module: shell
    state: ready
    acceptance:
      - "Given a tooltip shown by the keyboard's focus on one control, when the pointer rests on another, then only the pointer's tooltip shows, and Escape hides the one shown without moving the focus (WCAG 1.4.13); held by the e2e, which counts visible tooltips, red on main today"
  - id: D208
    title: "« À propos » opens the components' licences shipped with Kitokey, with no network"
    module: shell
    state: ready
    acceptance:
      - "Given Kitokey installed from its package on Linux (`/usr/share/licenses/kitokey/`), macOS (`Contents/Resources/`) or Windows (the notices `windows/notices.py` lays), when « Licences des composants » is pressed, then the shell opens the notice installed beside it, and the GitHub address only when none is found (a build run from the tree); held by the shell's tests on each layout, the paths read from `modules/install` as it lays them; closes #1331"
  - id: D209
    title: "The .deb carries its changelog, as Debian asks"
    module: install
    state: ready
    acceptance:
      - "Given the .deb built by `deb/build.sh`, when lintian reads it on `ubuntu-24.04`, then it reports no `no-changelog`: `usr/share/doc/kitokey/changelog.gz` is there in the form Debian Policy §12.7 asks for a native package, compressed with `gzip -9n`; held by `scripts/test.sh` on the install line and lintian in the PPA's run; closes #1128"
---

# Cycle 18 — Kitokey tells the voices apart

> The framework's words: `.nstack/handbook/glossary.md`.

> Proposed by the coordinator on 2026-12-15, when cycle 17's last lot was in verification. `*(framer, to confirm)*`
> marks what the framer proposes and the decider has not confirmed.

## Goal

D191 found what D187 had not: four local embeddings tell French voices apart within the threshold when the number of
voices is given, and none without it (#129). PDR-0011 and ADR-0023 decided how: a step of its own after the
transcript, its own file, the number asked after the call and never before, nothing of a voice kept on disk. This
cycle builds it, from the contract to the window, so a call with four colleagues reads as four voices.

Beside it, the rest of what the window still does in two ways (two focus rings, two primary buttons, two tooltips at
once), Whisper's fallback to the processor that D184 gave kitokey-llm, and two small items a paid release needs: the
licences readable offline and the .deb lintian accepts.

## Lots proposed

A lot is up to 4 deliverables of one module, one pull request inside the 800-line budget, one verifier (the team's
practice since cycle 15). Sizes and owners are the framer's estimates.

| Lot | Deliverables | Module | Owner | What they share | Expected size |
|---|---|---|---|---|---|
| C1 | D198 | contracts | nora | `voices/v1`, first | 250 lines |
| T1 | D199 | transcription | marc | the voices step; two pull requests if it passes 800 lines (binding and turns, then alignment and file) | 900 lines |
| T2 | D203 | transcription | marc | Whisper on the processor on demand | 100 lines |
| S1 | D200, D204 | shell | nora | the shell starting a step and starting it again | 650 lines |
| drawing (no pull request of code) | D201 | none | lina | the screens after a recording | a drawing |
| S2 | D202, D208 | shell | sam | the window's voices, the licences opened locally | 600 lines |
| S3 | D205, D206, D207 | shell | lina | one rule each: focus, primary action, tooltip | 450 lines |
| I1 | D209 | install | sam | the .deb's changelog | 80 lines |

Order: D198 first; D199 and D200 start once its pull request is open, against its schema, and merge after it. D201
starts the first day; D202 needs D200 merged and D201 answered. D203 merges before D204. S3, D208 and D209 are
independent. Verifiers: ines and lina, never on their own lot.

## Deliverables

### D198

ADR-0023 *Decision* fixes every field; this pull request writes them as a contract and changes no other. Delivered
in its own pull request before any program writes the file (ADR-0023, *Consequences*).

### D199

ADR-0023 leaves to this deliverable the program's name and arguments, the native binding to sherpa-onnx (its C API
or a Rust crate over it) and the segmentation file's licence, checked as ADR-0003 did for whisper.cpp. A new
dependency: `security.md` applies (licence, advisories, what it reaches). The binding builds on the three systems'
runners before the step is written; if it does not on one, the step ships where it does and the gap is recorded
*(framer, to confirm)*. The processor's time is measured again on the runner, not the workstation (D191's 4.7 % was
on 8 threads).

### D200

The shell starts the step as it starts transcription (ADR-0013) and passes the engine, the model's files and the
number. The registry's hosts stay those D192 allows; if the first entry's files live only on GitHub's release host,
they are fetched from their Hugging Face mirror; no host is added (the coordinator's choice of 2026-12-15: the
allowed hosts stay D192's).

### D201

A drawing, frozen once answered (`framing.md` §2). It draws what ADR-0023 left to « the integrating deliverable, on a
board »: the chain of steps as joined pills and the question after the stop. Judged on the decider's bar: modern,
visual over text, no element over another, calm placeholders.

### D202

Built to D201's drawing once the decider answered it; if no answer comes by the cycle's fourth day, built to the
design system as it is, and the drawing's differences go to *Later* *(framer, to confirm)*.

### D204

D184's pattern for kitokey-llm (`llm.rs`), applied to the transcription program; the program's own option is D203's.
A program that already wrote segments is not restarted: its transcript is resumed as today (D93).

### D205

D155 left the fields' and the radio cards' rings to the design audit (`design-backlog.md`, 2026-12-07 and
2026-12-08). #1314's marker joins it: both are « the ring follows the keyboard ». `keyed` is also the name of an
unrelated variable in `window.js` (`guidedKeyTested`); the criterion names the class.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve the pull request that closes cycle 17 and starts this one, on the forge |
| D201 | the decider | read the drawing in its pull request and answer there: accepted, or what to change |
| D200 | the decider | once D200 is merged, put the voices model files in the bucket: `bash ~/Bureau/workspace/kitokey-team/r2-models-upload.sh` in your own terminal, after the coordinator adds the two files to it; until then they come from Hugging Face |
| D202 | the decider | later, on your word: record a real call of three or more people, give the number, and say in #129 whether the voices read right |

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| sherpa-onnx's native binding does not build on one of the three runners | the build | D199 on that system | D199's first day |
| The step's time on a runner's processor passes 11 % of the length | the measure | D199's fifth criterion; then recorded and the threshold read with the decider | at D199's first run |
| D201's answer comes late | the decider | D202's layout, not its delivery | the cycle's fourth day |
| The first entry's files are hosted where the registry does not allow | the host | D200's first criterion | D200's first day |

## Out of scope

Voices remembered from one meeting to the next (PDR-0011); a number given as a range; an online diarization service;
splitting the microphone's track; the minutes and export reading the voices; live diarization; the voices of a
meeting recorded before its transcript had a `made`, except through « Refaire ».

## Later

- The minutes and the export reading the voices (ADR-0023, *its readers*), and naming voices across a meeting's
  minutes (#1205).
- A local model that meets the threshold without the number (a spike, then a registry entry).
- A person's name never drawn in a voice's colour (`design-backlog.md`, 2026-12-14), once the voices have colours.
- The design backlog's other lines: off-scale `calc()` values, the store shots, the « Refaire » dialog's rows.
- `cargo-deny` on every module's pull request (#1155): six modules and a tool installed on the workstation, which is
  the decider's gesture: a tooling review first (`tooling-review.md`).
- gemma-4-12B against Qwen3-8B on the minutes' bench.
- Open to outside contributors: `CONTRIBUTING.md`, lots written in the repository.
- The decider's self-hosted runner with a graphics card, and the Mac mini's (ADR-0024), when the decider reopens it.
- SpeechAnalyzer measured again on the Mac mini (D193 not measured on GitHub's runner).

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: one week. At the circuit breaker, cut in this order: D207, D206, D202's fourth criterion, then
   D202 itself (the step then runs only on a number given again from « Refaire ») *(framer, to confirm)*.
2. D203's option name, `--processor`, chosen to read as the transcript's `ran_on` does (the coordinator's choice of
   2026-12-15; `--device none` would repeat kitokey-llm's).
3. D199 in two pull requests if it passes the budget; the lot stays one deliverable.

## Closure

<Written at the end.>

**Documents brought current:** <at closure>
