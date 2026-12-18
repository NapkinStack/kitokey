---
goal: "After a call, the person gives the number of people who spoke and Kitokey tells their voices apart on the transcript, on this computer; Whisper still writes the transcript when a graphics driver fails; and the window's focus, primary actions and tooltips follow one rule each, with the licences readable offline"
status: closed            # on the decider's word of 2026-12-14; started by cycle 17's early closure, 2026-12-15 (C5); closed early on 2026-12-18
appetite_weeks: 1         # the coordinator's proposal of 2026-12-14, accepted by the decider the same day
start: 2026-12-15         # cycle 17's early closure
end: 2026-12-22           # start + appetite: the circuit breaker, where the cycle is re-planned
accepted_on: 2026-12-14   # the decider accepted the whole proposal, its appetite and its cut order, in their conversation with the coordinator; their approval of this pull request is the gesture
outcome: shipped          # closed early, 2026-12-18, 4 days before its end: what is delivered ships; D202, D208 and D130, each with a pull request open and waiting only its merge turn, deferred into cycle 19, so that cycle 19's independent lots start today
ended_on: 2026-12-18
deliverables:
  - id: D198
    title: "The voices a step tells have a contract of their own, `voices/v1`, before any program writes them"
    module: contracts
    state: accepted
    acceptance:
      - "Given ADR-0023's `voices.json` (the transcript's `made` it was aligned on, the engine, the model, the hint, `ran_on`, `made`, `made_in`, `cost` and `currency` as `transcript/v1` says them, and `told`: a segment of `remote` known by its `start`, and its voice), when `contracts/voices/` is read, then it holds the schema, a README in the form of `transcript/`'s, and examples: a file that tells voices, a file of a number of one that tells none, and a file holding a hint and no `told` before the transcript is complete; held by the contracts' tests, which validate each example and refuse a file naming a segment of `local`, a label starting with `#`, or a `told` beside no `made`"
      - "Given `transcript/v1` and `session-audio/v3`, when the pull request is read, then neither changes; held by the contracts' comparator, which reports no change to either"
  - id: D199
    title: "A step of its own tells the voices of the call's track, on this computer, when the person gives their number"
    module: transcription
    state: accepted
    acceptance:
      - "Given a meeting whose transcript is complete and a number of 2 or more given, when the voices step runs with the registry's first entry (sherpa-onnx's segmentation 3.0 and 3D-Speaker CAM++ zh_en common advanced, threshold 0.5), then it writes `voices.json` valid against `voices/v1`, every segment of `remote` takes the label of the turn covering most of it, labels renumbered 1, 2… in order of first speech, and no segment of `local` is named; held by the module's tests on the bench's synthetic call of known voices"
      - "Given a number of 1, when the step runs, then it writes a `voices.json` that tells no voice and asks no engine; held by the module's tests"
      - "Given the step killed at any point and run again, when it ends, then `voices.json` is the same but for `made` (D93), `derived/turns.json` is read back when the engine, the model and the hint are the same, and `transcript.jsonl`'s bytes are the same before and after; held by the module's tests, the kill points listed in the pull request"
      - "Given any run, when the meeting's folder and Kitokey's data are read after it, then no file holds an embedding (#1230): `derived/turns.json` holds times and labels only; held by the module's tests, which read every file the step wrote"
      - "Given the bench's call on GitHub's Ubuntu runner, when the step runs on the processor three times, then its median time is at most 11 % of the call's length (D191's threshold, ADR-0023's success criterion) and the same turns come out each time; held by the module's tests, the times in the pull request"
  - id: D200
    title: "Kitokey runs the voices step after the transcript, with the number the person gave, and reads the voices in the order the ADR sets"
    module: shell
    state: accepted
    acceptance:
      - "Given `modules/shell/registry/models.json`, when it is read, then it holds a list `voices` whose first entry names the segmentation file and the embedding file (address, bytes, SHA-256, as ADR-0010's), the threshold and the hint `exact`; the registry's tests refuse a `voices` entry without SHA-256 or hint; the files are downloaded as D192's are, the worker first and Hugging Face behind; held by `tests/registry.rs` and the shell's tests against a local fake host"
      - "Given a number given before the transcript is complete, when the transcript completes, then the shell starts the voices step with it, as it starts transcription (ADR-0013); given while the step runs, then the step is stopped and started again with the new number; given again later, then the step runs again on the same audio and transcription is never run again; held by the shell's tests with a fake step"
      - "Given a segment's voice, when the meeting's page reads it, then it reads a `given` voice of `transcript.jsonl` first, then `voices.json` when it names the transcript's own `made`, then nothing, and a `voices.json` made on another transcript is not read; held by the shell's tests"
      - "Given the step turned off in Settings, or a meeting whose call's track holds no segment, when a recording ends, then no number is asked and no step runs; and in every case the minutes start without waiting for the voices; held by the shell's tests"
  - id: D201
    title: "Spike: how do the steps after a recording, the question of the number of people, the voices on the lines and the formats' screen look, before they are built?"
    module: null
    state: accepted
    acceptance:
      - "Given PDR-0011 and ADR-0023, when the drawing is made, then `docs/project/drawings/D201-after-a-recording/` holds, dated, the screens of: the end of a recording with its steps drawn as joined pills (transcript, voices, minutes) and the question of the number of people (1, 2, 3, 4, 5 or more; 1 splitting nothing), answered or ignored; a meeting's lines with « Voix 1 », « Voix 2 » and the naming of a voice (D113); Settings' voices step on and off; each in both languages and both themes, with the states `ux.md` names that apply (empty, running, done, failed)"
      - "Given the formats' store (#1324) and « Refaire… »'s choice (#1340), when the drawing is made, then `docs/project/drawings/D201-the-formats/` holds, dated, Settings' « Écoute et rédaction › Formats »: the list (the six built-in ones, the person's own, the default marked, a hidden one shown again), the editor (a name, one to six sections each a title and what it holds, the one holding the actions, the note on judging a person), the confirmation before a delete, no format of one's own yet, and a refused field; each in both languages and both themes"
      - "Given the drawing, when the decider reads it, then their answer is recorded in the pull request that carries it, accepted or amended, and what they accept becomes D202's layout (`D201-after-a-recording/`) and D130's (`D201-the-formats/`); held by that answer. A drawing refused is a delivered one: D202 and D130 are then built to the design system as it is"
  - id: D202
    title: "After a call, one tap gives the number of people who spoke, and the meeting's lines show « Voix 1 », « Voix 2 »"
    module: shell
    state: deferred       # at the early closure, 2026-12-18: part (a) in #1722, part (b) on its branch, not merged; continues in cycle 19 under its id, criteria unchanged
    acceptance:
      - "Given a recording just ended whose call's track holds a segment and whose voices step is on, when the window shows the meeting, then it asks once, without blocking anything, how many people spoke (1, 2, 3, 4, 5 or more), the answer kept with the meeting and changeable later from the meeting's page; ignored, nothing is split and the lines keep « Les autres »; held by the e2e"
      - "Given a `voices.json` read as D200 says, when the meeting's page draws the lines of the call's track, then each shows its voice as « Voix 1 », « Voix 2 »… in both languages, and naming one voice names all its lines (D113); held by the e2e with a fake voices step"
      - "Given the screens of the question, the lines and Settings' step, when axe-core reads them in both languages and themes, then it finds no violation, the question is reachable and answered by keyboard, and the layout audit finds no overlap (D157); held by the e2e"
      - "Given D201's drawing accepted, when the screens are compared with it, then they follow it; held by the e2e's shots, set beside the drawing in the pull request"
  - id: D203
    title: "The transcription program can be told to run Whisper on the processor"
    module: transcription
    state: accepted
    acceptance:
      - "Given the program started with `--processor` beside `--model`, when it transcribes, then whisper.cpp is started without a graphics device and the transcript's `ran_on` says the processor; without the option, it runs as today; held by the module's tests, the argument forms listed in `main.rs`'s match"
  - id: D204
    title: "If Whisper ends on the graphics card before it wrote a line, Kitokey starts it once more on the processor and the transcript is still written"
    module: shell
    state: accepted
    acceptance:
      - "Given a transcription program that ends with a failure before it wrote its first segment, having said it runs on a graphics device, when the shell sees it end, then it starts it once more with `--processor` (D203), logs that it fell back to the processor, and the transcript is written; held by the shell's tests with a fake program that ends unless `--processor` is given, red on main today"
      - "Given the second start failing as well, or a program that ends after it wrote a segment, or one that ran on the processor already, when it ends, then the failure is said once as today and no other start is made; held by the shell's tests"
  - id: D205
    title: "One focus ring for every field and option card, and one marker of the keyboard"
    module: shell
    state: accepted
    acceptance:
      - "Given a select, a check box, a text field, a text area, a radio card (`.choice`, `.kinds .tile`), when it takes the keyboard's focus, then it draws the same ring as a button (D155: width, colour token, offset), never window.css's 3 px `--accent` ring; held by `tests/look.rs`, which reads the rules, and the e2e's shots; forced colours stay as D196 drew them"
      - "Given the recording bar, when its ring is decided, then it reads `data-keys` on the root (`:root:not([data-keys]) #small .bar-row button:focus-visible`), the class `keyed` and its two listeners (`window.js:6843-6844`) are gone and no stylesheet or script of `ui/` names the class `keyed`; CP and CW (no ring at opening, none after a pointer start, one after Tab) and the gallery's card ring stay green; closes #1314; held by `tests/look.rs` and the e2e"
  - id: D206
    title: "One primary action per view"
    module: shell
    state: accepted
    acceptance:
      - "Given each view the e2e opens (the empty window, a meeting, Settings' tabs, each dialog), when its buttons are counted, then at most one is drawn as primary; the empty window's two « Démarrer un enregistrement » become one primary and one that is not; held by the e2e, which counts primary buttons in every view it shoots, red on main today; closes #1236"
  - id: D207
    title: "One tooltip at a time"
    module: shell
    state: accepted
    acceptance:
      - "Given a tooltip shown by the keyboard's focus on one control, when the pointer rests on another, then only the pointer's tooltip shows, and Escape hides the one shown without moving the focus (WCAG 1.4.13); held by the e2e, which counts visible tooltips, red on main today; closes #1588"
  - id: D208
    title: "« À propos » opens the components' licences shipped with Kitokey, with no network"
    module: shell
    state: deferred       # at the early closure, 2026-12-18: #1720 open, waiting its merge turn; continues in cycle 19 under its id, criteria unchanged
    acceptance:
      - "Given Kitokey installed from its package on Linux (`/usr/share/licenses/kitokey/`), macOS (`Contents/Resources/`) or Windows (the notices `windows/notices.py` lays), when « Licences des composants » is pressed, then the shell opens the notice installed beside it, and the GitHub address only when none is found (a build run from the tree); held by the shell's tests on each layout, the paths read from `modules/install` as it lays them; closes #1331"
  - id: D209
    title: "The .deb carries its changelog, as Debian asks"
    module: install
    state: accepted
    acceptance:
      - "Given the .deb built by `deb/build.sh`, when lintian reads it on `ubuntu-24.04`, then it reports no `no-changelog`: `usr/share/doc/kitokey/changelog.gz` is there in the form Debian Policy §12.7 asks for a native package, compressed with `gzip -9n`; held by `scripts/test.sh` on the install line and lintian in the PPA's run; closes #1128"
  - id: D210
    title: "A Word document says its language, so a screen reader reads it in that language"
    module: export
    state: accepted
    acceptance:
      - "Given `kitokey-export <folder> --format docx --lang fr` (and `en`), when the file's `word/styles.xml` is read back, then `w:docDefaults/w:rPrDefault/w:rPr` holds `<w:lang w:val=\"fr-FR\"/>` (`en-US` for `en`), the language `--lang` already gives `html` and `pdf` (`exporting/v1`); held by `tests/docx.rs`, red on main today; closes #1024"
  - id: D211
    title: "A Word document's lists are Word lists, announced as lists by a screen reader"
    module: export
    state: accepted
    acceptance:
      - "Given a summary whose Markdown holds a bulleted list, a numbered list and a list nested in one, when `docx` writes it, then each item is a paragraph with `w:numPr` (a bullet level and a decimal level, the nested item one level deeper) and no item's text begins with a literal « • » or « 1. »; held by `tests/docx.rs`, which reads `word/document.xml` and `word/numbering.xml` back, red on main today; closes #1152"
  - id: D212
    title: "A subtitle shows at most two lines of 42 characters, a long segment split into several cues"
    module: export
    state: accepted
    acceptance:
      - "Given a segment of 200 characters lasting 30 seconds, when `srt` and `vtt` write it, then it becomes several cues, each of at most two lines of at most 42 characters (the speaker's name counted where the cue carries it), lines broken between words, the cues in order and their times inside the segment's, in proportion to their characters; held by `tests/subtitles.rs`, read back by aspasia, red on main today; closes #1029"
      - "Given a segment that fits in one cue, when it is written, then its cue is as today; held by the existing tests of `tests/subtitles.rs`, unchanged"
  - id: D213
    title: "An export leaves its log under the making's id, as the contract promises"
    module: export
    state: accepted
    acceptance:
      - "Given `KITOKEY_TRACE` and a log's id in the environment (ADR-0007), when `kitokey-export` writes a file in any format, or fails, then a line under that id says the format and the outcome (`exporting/v1`'s error codes on failure), with no word of the meeting and no path beyond its folder's name; without `KITOKEY_TRACE`, nothing is logged; held by `tests/program.rs`, the log read back, red on main today; closes #1176"
  - id: D214
    title: "The transcription program says when a transcript was already whole and nothing was written"
    module: transcription
    state: accepted
    acceptance:
      - "Given a session whose transcript is already complete, when `kitokey-transcription` runs on it, then its output says the transcript was already whole (an event of its own, or `written` with a field saying nothing was written, the shell's reading of it unchanged) and its log line is not `transcription.written`; held by the module's tests, red on main today; closes #848"
  - id: D215
    title: "The step test tells a start passed down from one taken late"
    module: transcription
    state: accepted
    acceptance:
      - "Given `step::hear_since` handed a start 1.5 s in the past, when the step ends, then its `made_in` is at least 1.5; the mutant where `heard` takes its own `Instant::now()` fails the test and main passes it; held by `tests/step.rs`, the mutant's run listed in the pull request; closes #898"
  - id: D216
    title: "The install test catches kitokey-llm's notices losing llama.cpp's licence at their head"
    module: install
    state: accepted
    acceptance:
      - "Given `llm/build.sh`'s notices block, when `scripts/test.sh` reads it, then it finds llama.cpp's MIT statement and `$work/LICENSE` first; the mutant that removes that lead (A7 on #1445) fails `test.sh` without podman and main passes it; held by `scripts/test.sh`, the mutant's run listed in the pull request; closes #1451"
  - id: D217
    title: "A meeting whose audio was deleted says only what it still holds"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting not recording whose audio was deleted, when its page is drawn, then the note says the audio was deleted and names the transcript, the summary, both or neither as the meeting holds them, in both languages (`words.no_player`, `playerBar()` in `ui/window.js`); with neither, it promises nothing; held by the e2e on a meeting with no audio, no transcript and no summary, red on main today; closes #1229"
  - id: D130
    title: "The formats a summary is written in are managed in Settings: made, duplicated, renamed, changed, deleted, the built-in ones hidden only, one the default"
    module: shell
    state: deferred       # at the early closure, 2026-12-18: part 1 in #1719, part 2 on its branch, not merged; continues in cycle 19 under its id, criteria unchanged
    acceptance:
      - "Given the shell's commands for the formats, when each change `formats.rs` keeps is asked (made, duplicated, renamed, changed, deleted, hidden, shown again, made the default), then it is written to the settings file, read back after a restart, and `formats_offered` returns it at once; a change `formats::Refused` refuses returns its reason and changes nothing; held by the shell's tests, red on main today (no command changes a format)"
      - "Given Settings' « Écoute et rédaction » tab, when it opens, then a « Formats » section lists the six built-in formats and the person's own in the order « Refaire… » offers them, the default marked, a hidden built-in one shown as hidden; with no format of their own, it says in one line what a format is and offers to make one; held by the e2e, red on main today"
      - "Given that section, when the person makes, duplicates, renames or changes a format (a name; one to six sections, each a title and what it holds; the one holding the actions), or deletes one after a confirmation (PDR-0008), then the list follows and « Refaire… » offers the result without a restart; a built-in format is duplicated, hidden and shown again, never renamed, changed or deleted; one is made the default, and the default is never hidden; a refused field is named beside it in both languages and what was typed is kept; held by the e2e"
      - "Given the editor, when a format is made or changed, then it says, without refusing the format, that a summary should not judge a person, as the built-in « Entretien » never does (#1309's follow-up: assessing a candidate or an employee is high-risk under the AI Act, Annex III 4); held by the e2e"
      - "Given the section, the editor and the confirmation, when axe-core reads them in both languages and both themes, then it finds no violation, every action is reached and done by keyboard, the confirmation holds the focus and Escape cancels it, and the layout audit finds no overlap (D157); held by the e2e"
      - "Given D201's formats drawing accepted, when the screens are compared with it, then they follow it; held by the e2e's shots, set beside the drawing in the pull request"
---

# Cycle 18 — Kitokey tells the voices apart

> The framework's words: `.nstack/handbook/glossary.md`.

> Proposed by the coordinator on 2026-12-14, when cycle 17's last lot was in verification. The decider accepted it
> the same day in their conversation with the coordinator, with its appetite, its cut order and every point the
> framer had marked to confirm.

## Goal

D191 found what D187 had not: four local embeddings tell French voices apart within the threshold when the number of
voices is given, and none without it (#129). PDR-0011 and ADR-0023 decided how: a step of its own after the
transcript, its own file, the number asked after the call and never before, nothing of a voice kept on disk. This
cycle builds it, from the contract to the window, so a call with four colleagues reads as four voices.

Beside it, the rest of what the window still does in two ways (two focus rings, two primary buttons, two tooltips at
once), Whisper's fallback to the processor that D184 gave kitokey-llm, and two small items a paid release needs: the
licences readable offline and the .deb lintian accepts. And, in modules whose checks need no slot of the window's
end-to-end run (the team's bottleneck), what the export and transcription still owe their contracts and their tests.
And D130, deferred by cycle 12: the screen where a person manages the formats a summary is written in.

## Lots proposed

A lot is up to 4 deliverables of one module, one pull request inside the 800-line budget, one verifier (the team's
practice since cycle 15). Sizes are the framer's estimates; who takes a lot is a hold (`nstack claim`), never written here.

| Lot | Deliverables | Module | What they share | Expected size |
|---|---|---|---|---|
| C1 | D198 | contracts | `voices/v1`, first | 250 lines |
| T1 | D199 | transcription | the voices step; two pull requests if it passes 800 lines (binding and turns, then alignment and file) | 900 lines |
| T2 | D203, D214, D215 | transcription | Whisper on the processor on demand, what a run says, a step's start tested | 250 lines |
| S1 | D200, D204 | shell | the shell starting a step and starting it again | 650 lines |
| drawing (no pull request of code) | D201 | none | the screens after a recording | a drawing |
| S2 | D202, D208 | shell | the window's voices, the licences opened locally | 600 lines |
| S3 | D205, D206, D207, D217 | shell | one rule each: focus, primary action, tooltip; a note that promises only what is there | 500 lines |
| I1 | D209, D216 | install | the .deb's changelog, kitokey-llm's notices tested | 150 lines |
| E1 | D210, D211, D212, D213 | export | the Word document, the subtitles and the log the contract promises | 600 lines |
| S4 | D130 | shell | the formats' screen over the store #1324 keeps; two pull requests if it passes 800 lines (the commands, then the screen) | 750 lines |

Order: D198 first; D199 and D200 start once its pull request is open, against its schema, and merge after it. D201
starts the first day; D202 needs D200 merged and D201 answered. D203 merges before D204. S3, D208, I1 and E1 are
independent; T2 may ride on D199's first pull request when that one stays inside the budget. T2, I1 and E1 need no
slot of the window's end-to-end run: they go while the shell's lots wait for theirs. S4 is independent of the voices
work: its commands may start the first day, its screen once D201's formats drawing is answered. A lot's verifier is
never its author.

## Deliverables

### D198

ADR-0023 *Decision* fixes every field; this pull request writes them as a contract and changes no other. Delivered
in its own pull request before any program writes the file (ADR-0023, *Consequences*).

### D199

ADR-0023 leaves to this deliverable the program's name and arguments, the native binding to sherpa-onnx (its C API
or a Rust crate over it) and the segmentation file's licence, checked as ADR-0003 did for whisper.cpp. A new
dependency: `security.md` applies (licence, advisories, what it reaches). The binding builds on the three systems'
runners before the step is written; if it does not on one, the step ships where it does and the gap is recorded
. The processor's time is measured again on the runner, not the workstation (D191's 4.7 % was
on 8 threads).

### D200

The shell starts the step as it starts transcription (ADR-0013) and passes the engine, the model's files and the
number. The registry's hosts stay those D192 allows; if the first entry's files live only on GitHub's release host,
they are fetched from their Hugging Face mirror; no host is added (the coordinator's choice of 2026-12-14: the
allowed hosts stay D192's).

### D201

A drawing, frozen once answered (`framing.md` §2). It draws what ADR-0023 left to « the integrating deliverable, on a
board »: the chain of steps as joined pills and the question after the stop. Judged on the decider's bar: modern,
visual over text, no element over another, calm placeholders. Its second folder, `D201-the-formats/`, draws D130's
screen in the same round, so the decider reads both at once. A new round is a new folder, never an update of these
two.

### D130

Back in this cycle under its id, on the decider's word of 2026-12-14. Cycle 12 deferred it at its closure
(2026-12-04): its first criterion, the screen, was not built.

What main already holds. #1324 keeps the formats in the settings file (`src/formats.rs`: `made`, `duplicated`,
`renamed`, `changed`, `deleted`, `hide`, `default_to`, the checks `Refused` names; `src/settings.rs` reads and writes
them). #1340 makes « Refaire… » offer them, the default marked, writes the summary in the one chosen through
`summarising/v1`'s `--format` (D129) and names it on the summary's line. Only one command reads them,
`formats_offered` (`src/main.rs`); none changes them, and no screen shows them. This deliverable adds the commands
and the screen, and changes no contract: `format.schema.json` already holds what a person makes.

The note on judging a person is #1309's follow-up: a format a person makes may hold a section that judges, which the
built-in `interview` never does. The screen warns and does not refuse (the coordinator's choice of 2026-11-27).

Prior art. Granola, Fireflies, tl;dv and Jamie all ship built-in templates by meeting type and let a person make
their own; a template is named sections with one instruction each, one is the default, a change of template writes
the summary again ([Jamie](https://docs.meetjamie.ai/getting-started/templates),
[tl;dv](https://intercom.help/tldv/en/articles/9670088-meeting-templates), cycle 11's research;
[Granola](https://docs.granola.ai/help-center/taking-notes/customise-notes-with-templates),
[Fireflies](https://guide.fireflies.ai/articles/7796555530-how-to-create-and-manage-custom-summary-templates),
cycle 10's). Kitokey follows it, with « format » for the shape (PDR-0008). Importing and exporting a format as a file,
which cycle 11 named with the editor, does not fit this lot's budget: it goes to *Later*.

Built to D201's formats drawing once the decider answered it; with no answer by the cycle's fourth day, built to the
design system as it is, as D202. New code goes in a file of its own under `ui/`, as cycle 12
planned for Settings' formats, to keep off the other shell lots' lines in `window.js`.

### D202

Built to D201's drawing once the decider answered it; if no answer comes by the cycle's fourth day, built to the
design system as it is, and the drawing's differences go to *Later*.

### D204

D184's pattern for kitokey-llm (`llm.rs`), applied to the transcription program; the program's own option is D203's.
A program that already wrote segments is not restarted: its transcript is resumed as today (D93).

### D205

D155 left the fields' and the radio cards' rings to the design audit (`design-backlog.md`, 2026-12-07 and
2026-12-08). #1314's marker joins it: both are « the ring follows the keyboard ». It holds the focus rings of #1237, which stays open for its buttons and times. `keyed` is also the name of an
unrelated variable in `window.js` (`guidedKeyTested`); the criterion names the class.

### D210 to D213

Four debts the export kept since D108, each a few dozen lines: #1024 and #1152 make the Word document as accessible as
the page; #1029 follows the subtitle convention (two lines a cue; 42 characters a line is Netflix's Timed Text Style
Guide for French and English, which the author reads and links before the test pins it, as #1029 asks); #1176 is a
defect against `exporting/v1`. The module's own tests hold each; none needs the window.

### D214 to D217

#848 and #898 are a run's wording and a test gap a verifier found; #1451 is a test gap a verifier's mutant found on
#1445, in the notices a paid release ships. #1229 joins S3: the window saying one thing one way includes not
promising a transcript a meeting does not hold. #780 is mostly done on main (the cards say what comes at the stop)
and #642 is the Mac's start-up item, not the window: both stay out.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve the pull request that closes cycle 17 and starts this one, on the forge |
| D201 | the decider | read the drawing's two folders in its pull request and answer there: accepted, or what to change |
| D200 | the decider | once D200 is merged, put the voices model files in the bucket: with the upload script the coordinator hands you, in your own terminal, after the coordinator adds the two files to it; until then they come from Hugging Face |
| D202 | the decider | later, on your word: record a real call of three or more people, give the number, and say in #129 whether the voices read right |

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| sherpa-onnx's native binding does not build on one of the three runners | the build | D199 on that system | D199's first day |
| The step's time on a runner's processor passes 11 % of the length | the measure | D199's fifth criterion; then recorded and the threshold read with the decider | at D199's first run |
| D201's answer comes late | the decider | D202's and D130's layouts, not their delivery | the cycle's fourth day |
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
- A format imported and exported as a file (cycle 11's *Later*), after D130's screen: over S4's budget.

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: one week. At the circuit breaker, cut in this order: D207, D206, D130, D212, D211, D202's fourth
   criterion, then D202 itself (the step then runs only on a number given again from « Refaire »).
2. D203's option name, `--processor`, chosen to read as the transcript's `ran_on` does (the coordinator's choice of
   2026-12-14; `--device none` would repeat kitokey-llm's).
3. D199 in two pull requests if it passes the budget; the lot stays one deliverable.

## Closure

**Closed early, 2026-12-18**, 4 days before its end, at the coordinator's request, under the decider's standing
decision of 2026-10-29: dates are estimates, and work that waits only on its turn never holds a cycle back. The three
deliverables left each have a pull request open, waiting only its merge turn, while cycle 19's independent lots (D218's
drawing, lot W, R1's D233) can start today. The decider's approval of this pull request is their word for this
closure. Outcome **shipped**: what is delivered ships. Closed by the coordinator.

**Delivered and accepted (18 of 21)**: from their records (`nstack deliver --write-states`). Each line says only what
the records did not prove.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D198 | `voices/v1`, the voices' contract | #1699 | — |
| D199 | The voices step, on this computer | #1702, #1706, #1712, #1715 | Criterion 5 measured on the bench's headset draw alone (median 5.5 to 7.1 % of the call on GitHub's Ubuntu runner); the bench's other draws not timed |
| D200 | The shell runs the voices step and reads the voices | #1709, #1700 | The download against a local fake host, never the real worker; the voices' files reach the bucket by the decider's gesture (*What needs a person*) |
| D201 | Spike: the screens after a recording and the formats' screen | #1704 | — (the decider's answer, accepted, recorded in #1704) |
| D203 | Whisper on the processor on demand | #1705 | Not against a real graphics device; on macOS, run first by main's push after the merge |
| D204 | Whisper started again on the processor | #1701 | A real graphics device failing mid-run not tried; the tests are Unix-only, as the rest of the shell's transcription tests |
| D205 | One focus ring, one keyboard marker | #1714 | — |
| D206 | One primary action per view | #1714 | — |
| D207 | One tooltip at a time | #1714 | No screen reader heard the hidden tooltip |
| D209 | The .deb's changelog | #1703 | lintian's output read from its step's conclusion, not line by line |
| D210 | A Word document says its language | #1707 | No screen reader read the document; LibreOffice read it (the verifier's) |
| D211 | A Word document's lists | #1707 | As D210 |
| D212 | Subtitles of two lines of 42 | #1707 | Netflix's line-break preferences and cue durations, left to #1708 |
| D213 | An export's log under the making's id | #1707 | — |
| D214 | A whole transcript said unchanged | #1705 | — |
| D215 | A step's start passed down, tested | #1705 | — |
| D216 | kitokey-llm's notices tested | #1703 | — |
| D217 | A note that promises only what is there | #1714 | No screen reader heard the note |

**Deferred (3)**, each with its reason in the front matter, and carried into cycle 19 under their ids, criteria
unchanged: D202 (part a in #1722, part b on its branch), D208 (#1720) and D130 (part 1 in #1719, part 2 on its
branch). None waits on a person or on an outside party: each waits its merge turn. They merge first in cycle 19, before
R1 touches the files they change. D202's person's row (a real call of three or more) moves with it.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: none (`nstack plan`, C10). No accepted record's criterion names cycle 18; ADR-0017's
**2026-12-18** belongs to a superseded record (ADR-0022); the next dates are **2026-12-31** (ADR-0014, ADR-0020),
then **2027-01-31** (ADR-0022, ADR-0024, ADR-0025, PDR-0007) and **2027-03-31** (PDR-0011, ADR-0023, PDR-0008,
PDR-0012, PDR-0013).

**Documents brought current:** `contracts/voices/v1/README.md`, the voices' contract (D198, #1699); the
transcription module's README, AGENTS.md and manifest, the voices program and the contract it provides (D199, #1702,
#1706, #1712, #1715); the shell's manifest, the contract it consumes (D200, #1700); the export's manifest (#1707);
D201's two frozen drawings, `docs/project/drawings/D201-after-a-recording/` and `D201-the-formats/` (#1704); the
design system's READMEs (#1714) and the shell's AGENTS.md, a visual element is a component (#1724); PDR-0012,
PDR-0013, ADR-0025, the records they amend and security rule 1, with cycle 19's file (#1710, #1725). The front page
and the module map did not change: no module was created or moved. Cycle 19's file, started by this pull request.
