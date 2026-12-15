---
goal: "Diarization is decided as an engine like the others and measured again with models trained on many languages; Kitokey's models come from its own store with Hugging Face behind it; the Mac's two engines are compared on numbers; the window's last rough edges are closed; and every step of the old device trials that a runner can hold runs in CI, leaving a person only what needs one"
status: closed            # on the decider's word of 2026-12-14; started by cycle 16's early closure, 2026-12-14 (C5); closed early on 2026-12-15
appetite_weeks: 1         # the coordinator's proposal of 2026-12-14, accepted by the decider the same day
start: 2026-12-14         # cycle 16's early closure
end: 2026-12-21           # start + appetite: the circuit breaker, where the cycle is re-planned
accepted_on: 2026-12-14   # the decider accepted the coordinator's recommendations in their conversation; their approval of this pull request is the gesture
outcome: completed        # closed early, 2026-12-15, 6 days before its end: 7 deliverables accepted from their records, D191 and D193 from their log lines
ended_on: 2026-12-15
deliverables:
  - id: D190
    title: "Diarization is an engine like transcription and the minutes: on this computer or online by the person's choice, Auto by default, its local model chosen by configuration, the number of voices given as an optional hint"
    module: null
    state: accepted
    acceptance:
      - "Given the research of 2026-12-14 and D187's result (#129), when the decision is written, then a PDR records what the person chooses and sees: diarization on this computer, online, or Auto as for the other engines; the number of voices as an optional hint (exact, or a range, or none), passed to an engine that accepts it and said as ignored by one that does not; names never sent as a hint, used only for naming after a person's gesture (`given`, #1244); a name or a voice sent online is personal data, sent only on an explicit, warned choice; no voice embedding written to disk (#1230); its prior art names Otter, Fireflies, Teams and pyannote's practice, each with its source"
      - "Given that PDR, when the technique is written, then an ADR records one diarization interface beside transcription's (`docs/adr/0003-…`): a track and the hints in, anonymous turns `{start, end, label}` out with their time and cost as `transcript/v1` carries them, aligned to the transcript's lines in one module; a transcription service that diarizes itself declares it and fills `voice` directly; the local engine's models are files listed in the models' registry (ADR-0010), so another model is a configuration change, not code; `transcript/v1`'s `voice` and `given` are read as they are and no contract changes; its success criterion is dated"
      - "Given the two records, when they are merged, then each is `Accepted` by the decider's approval of its pull request, and the cycle's *What needs a person* names that approval"
  - id: D191
    title: "Spike: does an embedding trained on many languages, with or without the number of voices given, tell voices apart on French calls well enough to name them?"
    module: null
    state: accepted          # at the closure, 2026-12-14, by hand: held by #129's line, comment 7706417473 (the processor's part read as the median, comment 7706464171); a result that goes is a delivered one
    acceptance:
      - "Given D187's program and its sets unchanged (the bench's four listening conditions, Simsamu at its pinned revision, the same excerpt of SUMM-RE, the decider's call of 2026-10-17 counted by voices and time alone), and the scoring unchanged (pyannote.metrics, no collar, overlapped speech counted), when it runs with sherpa-onnx's segmentation 3.0 and each of two embeddings trained on VoxCeleb, WeSpeaker ResNet34-LM and CAM++, each once with its clustering threshold fixed before the run and once with the reference's number of voices given (`num_clusters`), then #129 records for each combination and each set: the error rate, the voices found against the voices there, the time against the length, the models' sizes and licences"
      - "Given the local embeddings that can run through ONNX on the processor (at least those sherpa-onnx publishes: 3D-Speaker's ERes2Net and ERes2NetV2, NeMo's TitaNet, and WeSpeaker's other sizes), when a sourced analysis reads, for each, its training languages and corpora, its published speaker-verification or diarization error, its size, its time on a processor and its licence, then #129 records a ranked short list with its sources, and the two best not yet measured run under the first criterion's protocol; online services are not measured (the decider, 2026-12-14: Kitokey speaks to any OpenAI-compatible service, proven online models stay reachable, and the choice that matters is the local one)"
      - "Given that record, when it is read against the threshold set before the runs (a combination goes when, with the number of voices given, it finds it exactly in at least 80 % of the runs on the bench and on each annotated set, and its median error rate on Simsamu is 20 % or less; on the processor, at most 11 % of the length, as D187; every licence compatible with Kitokey's GPL, PDR-0001), then the framer proposes integrating the best that goes at the next framing; below it, what was missing is recorded. A refuted result is a delivered one"
      - "Given the spike's program, when it runs, then no voice embedding is written to disk and what it writes stays in `temp/`; held by the program read in #129's line"
  - id: D192
    title: "Kitokey downloads its models from its own store, behind the decider's signing worker, and falls back to Hugging Face for the same file when the store refuses"
    module: shell
    state: accepted
    acceptance:
      - "Given a model of the registry (`registry/models.json`), when it is downloaded, then the shell asks the decider's signing worker for an address in the `kitokey-models` bucket and receives the file from there; the signing secret is set at build from a CI secret, never written in the repository, and a build without it downloads from Hugging Face alone; held by the shell's tests against a local fake worker, never the real one"
      - "Given the worker refusing (an address it denies, a clock too far off, no answer within the download's own wait), when the download starts, then the same file is received from its Hugging Face address and checked against the same SHA-256 (`fetch_checked`, `src/model.rs:123`); a file whose sum differs is refused whichever host sent it; held by the shell's tests with a fake worker that refuses and a fake host that sends a wrong file"
      - "Given `docs/privacy.md`'s « What leaves your computer » in both languages, when it is read, then it names the worker's host, the bucket's host, Hugging Face and its file host after the redirect, and the IP address each receives, which closes #1506; held by review of the page against the hosts the tests reach"
      - "Given the e2e, when a model is downloaded there, then it reaches only a local fake, never the worker nor Hugging Face; held by the e2e"
  - id: D193
    title: "Spike: on a Mac, is Apple's SpeechAnalyzer as good as Whisper on Metal, so that it could be the default?"
    module: null
    state: accepted          # at the closure, 2026-12-14, by hand: not measured, held by #129's line, comment 7705889378; a result not measured is recorded, never guessed, and the default stays Whisper
    acceptance:
      - "Given GitHub's macOS runner with Whisper on Metal (D182) and SpeechAnalyzer through kitokey-speech, when both transcribe the bench's sessions (`modules/platform/bench`) in each language the runner offers to SpeechAnalyzer, then #129 records for each engine, language and listening condition: the words wrong (`bench/counts.py`), the words added on silence, and the time against the length; a language the runner does not offer is recorded as not measured, never guessed"
      - "Given that record, when it is read against the threshold set before the runs (the engines framing of 2026-12-12: SpeechAnalyzer the default only if its median words wrong is at most Whisper's plus one point in every language measured, no condition more than two points worse, and its time at most 0.25 of the length), then the default stays Whisper unless every measured language passes and French was measured; below it, what was missing is recorded. A refuted result is a delivered one"
  - id: D194
    title: "« Versions » stays open after a version is deleted, the focus on the next row, so several are tidied in one visit"
    module: shell
    state: accepted
    acceptance:
      - "Given « Versions » open on a meeting with three kept versions, when « Supprimer… » is confirmed on one, then the dialog stays open without that row, its status line says what was deleted, and the focus is on the next row's first button, or the previous row's when it was the last, or « Fermer » when none is left; held by the e2e, the files on disk read after each delete"
      - "Given « Revenir à cette version », when it is pressed, then the dialog closes as today and the toast offers « Annuler »; held by the e2e"
      - "Given the dialog after a delete, when axe-core reads it in both languages and themes, then it finds no violation and the status line is announced (`aria-live`); held by the e2e"
  - id: D124
    title: "No sentence the window shows holds « — »: a period, a comma or parentheses in its place"
    module: shell
    state: accepted             # back from cycle 12, where it was deferred; its other criteria were held by #1277, #1286, #1366 and cycle 14's D145; only the dash is left
    acceptance:
      - "Given every sentence of `src/words.rs` in both languages, when `tests/words.rs` reads them, then none holds « — » (U+2014); a title joined to its text is drawn by two elements, not joined by a dash; the exceptions, if any, named one by one with their reason (a window title the system draws, for instance); red on main today"
      - "Given the sentences rewritten, when they are read with the voice guide (`docs/voice.md`), then each keeps its meaning in both languages and the e2e that reads them still passes; held by the e2e and the verifier's reading of each rewrite listed in the pull request"
  - id: D195
    title: "An engine card draws its place and its model on two lines, never one over the other, and the layout audit measures the text cards draw"
    module: shell
    state: accepted
    acceptance:
      - "Given an engine card in Settings, the first run and « Refaire » (`engineCard`, `ui/engines.js`), when it shows both a place and a model, then each has its own line; held by the e2e's shots and the layout audit"
      - "Given the e2e's layout audit (`LAYOUT_AUDIT`, `scripts/e2e_window.py`), when it measures overlaps, then it also measures the elements that carry text inside a card or a row (their spans), so #1574's overlap is red on main's code and green after the fix; closes #1574"
  - id: D196
    title: "A field's focus stays visible in Windows' forced colours"
    module: shell
    state: accepted
    acceptance:
      - "Given `forced-colors: active`, when a text field, a list or a text area takes the focus, then it draws an outline in the system's `Highlight` colour, since a border colour and a shadow are replaced or removed there (CSS Color Adjust 1 §3.1); held by `tests/look.rs`, which reads the rules as D179 does; closes #1589"
      - "Given GNOME and macOS, which have no forced colours, when a field takes the focus, then it is drawn as today; held by the e2e's shots"
  - id: D197
    title: "Every step of the old device trials that a runner can hold runs on GitHub's Ubuntu, Windows and macOS runners; each trial keeps only what needs a person"
    module: install
    state: accepted
    acceptance:
      - "Given #255 (Ubuntu 24.04, one .deb), #482 (Windows, the zip), #795 (Windows, the package started with the session) and #426 (a Mac, the app), when each step is read against what CI already runs (`ppa.yml`, `windows-app.yml` and `modules/install/windows/trial.ps1`, `macos-app.yml`), then the pull request lists each step as held already, held by this deliverable, or a person's, with the reason; held by that table, read by the verifier against the issues"
      - "Given GitHub's runners, when the workflows run on a change to a program or its package, then they hold, at least: the .deb installed with apt on `ubuntu-24.04`, its desktop entry and icon in place, the app started with no error under a virtual display; the zip's `Kitokey.exe` started on `windows-latest` and still running after its first window; the package installed, its start-up task registered with Windows (the row Settings › Apps › Startup reads); the app opened on `macos-latest` and still running; each a step that fails the job; held by the workflows' runs, linked in the pull request"
      - "Given each of the four issues, when the runs are green, then its body keeps only the steps that need a person (a real call, earbuds, a sign-out and sign-in, Gatekeeper's first refusal), each naming what CI now holds instead; #449 (earbuds on Fedora) is left as it is: none of its steps runs without a person; held by the issues read after the merge"
---

# Cycle 17 — Kitokey: voices, downloads and runners

> The framework's words: `.nstack/handbook/glossary.md`.

> Proposed by the coordinator on 2026-12-14, after D187 was refuted on every set. The decider accepted the
> recommendations the same day in their conversation with the coordinator, and asked that the trials needing a person
> wait, and that GitHub's runners on each system be used where they can replace one. Started by cycle 16's early
> closure, 2026-12-14. `*(framer, to confirm)*` marks what the framer proposes and the decider has not confirmed.

## Goal

D187 refuted one combination, not diarization: sherpa-onnx with an embedding trained on Mandarin found the number of
voices in 7 of 24 bench runs, 0 of 61 Simsamu calls and 0 of 6 SUMM-RE meetings, and confused voices while its
segmentation held (#129). The decider wants diarization handled as the other engines are: on this computer or online
by choice, its model swappable, hints optional. This cycle writes that decision and measures the cheapest next
candidates on the same bench before any product code.

Beside it, three items cycle 16 put in *Later* (downloads from the decider's store, the Mac's engine bench) and the
window's rough edges the last verifications found (#1646, #1574, #1589, the dashes D124 left). And the old device
trials (#255, #482, #795, #426) have waited weeks for a person; GitHub's runners on Ubuntu, Windows and macOS can hold
most of their steps.

## Lots proposed

A lot is up to 4 deliverables of one module, one pull request inside the 800-line budget, one verifier (the team's
practice since cycle 15). Sizes are the framer's estimates.

| Lot | Deliverables | Module | What they share | Expected size |
|---|---|---|---|---|
| L1 | D194, D124, D195, D196 | shell | the window's rough edges: a dialog, the words, a card, a focus | 450 lines |
| alone (one pull request) | D192 | shell | where a model comes from | 500 lines |
| alone (one pull request) | D197 | install | the device trials moved to runners | 400 lines |
| records (one or two pull requests) | D190 | none | a PDR and an ADR | 250 lines of records |
| spikes (no pull request) | D191, D193 | none | measures; no merge carries them | their programs, outside the repository |

Order: D190's PDR and D191 start on the first day, independent of each other; the ADR is written knowing D191's
result when it comes first, and is not held by it. D193 needs nothing else. L1, D192 and D197 are independent. D192
and D197 change `.github/workflows/`, which `.github/CODEOWNERS` names: they wait for the decider's approval
(`always.md` rule 2).

## Deliverables

One section per deliverable; the criteria are in the front matter.

### D190

The decider, 2026-12-14: diarization matters, not necessarily automatic nor local; it is handled like the other
engines. The research of the same day (independent, sourced) found the field's convention: anonymous separation,
optional count hints, naming by a person, voiceprints as a paid option. Kitokey's contract already has the naming
(`given`, D113, #1244). A PDR for what the person chooses and sees, an ADR for the interface; neither picks the local
model, which D191 measures. A record whose product is a decision: `module: null`, held by the records.

### D191

D187's program and sets, with the one thing changed that the research isolated: the embedding. WeSpeaker ResNet34-LM
is the one pyannote 3.1 and community-1 use; CAM++ is the next sherpa-onnx publishes; both are trained on VoxCeleb,
CC BY 4.0, which the FSF lists as compatible with every GPL. Amended on the decider's word of 2026-12-14: no online
service is measured (any OpenAI-compatible one is reachable, and proven ones exist); a sourced analysis of the local
embeddings picks the next two to measure instead. Nothing leaves the machine. Held by a line of #129, as D187 was.

### D192

Decided in the engines framing of 2026-12-12 (the decider's bucket and signing worker), put in *Later* by cycle 16.
The registry's addresses are Hugging Face's today (`registry/models.json`; `src/registry.rs:25` allows that host
alone); the SHA-256 the registry carries stays the integrity check, whichever host answers. The secret's injection at
build is a CI secret the decider creates (*What needs a person*). `security.md` applies: a secret, an outside call,
personal data (the IP address) named in the privacy page.

### D193

Item 8 of the engines framing, after D182. GitHub's Mac runner hears no French through SpeechAnalyzer (`macos.yml`,
#1569): if that holds, French is recorded as not measured and the default stays Whisper, the decider's rule of
2026-12-12. The bench's synthetic sessions are the input; a person's real meetings are not used here. Held by a line
of #129.

### D194

#1646, found verifying D189: with every version kept, closing the dialog after each delete costs a keyboard user the
most. Lot L1.

### D124

Back from cycle 12, where it was deferred on 2026-12-04 with its dashes parked (#1373, closed on 2026-12-14, far
behind main). The decider's rule of 2026-11-25 for the product's copy: plain sentences, no typographic dash. About
forty sentences of `src/words.rs` hold one today. Written again from main. Lot L1.

### D195

#1574: two `span.where` in one grid row (`ui/engines.js`, `components.css:87`), and an audit blind to spans. Lot L1.

### D196

#1589, found verifying #1579: `outline: none` removes the one indicator forced colours keep. Lot L1.

### D197

The decider, 2026-12-14: runners on each system are available and should be used. Much already runs: the PPA's
package installed in a clean container (`ppa.yml`), the Windows package installed, upgraded and removed
(`trial.ps1`), the Mac app built and checked (`macos-app.yml`). What a runner cannot do stays a person's: a real call,
Bluetooth earbuds, a sign-out, Gatekeeper's first refusal of a downloaded app. If reading the issues shows a step
whose runner support is unknown, the author proves it on a branch first, and the lot is cut to what is proven
*(framer, to confirm)*.

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| The signing worker's secret as a CI secret | the decider | D192's first criterion (the tests use a fake; the build needs the secret) | before D192's pull request is ready |
| GitHub's Mac runner offers no French to SpeechAnalyzer | GitHub | D193's French row, not its delivery | at D193's first run |
| A virtual display on `ubuntu-24.04` may not start the app's tray | the runner | part of D197's second criterion, recorded as a person's | at D197's first run |
| No French diarization error rate is published for any candidate | the measure | D191's result, not its delivery | at the spike |

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve this pull request on the forge: it closes cycle 16 and starts cycle 17 |
| D190 | the decider | approve the PDR's and the ADR's pull request on the forge |
| D192 | the decider | create the Actions secret the pull request names (Settings › Secrets and variables › Actions › New repository secret), with the worker's signing key as its value; then approve the pull request: it changes `.github/workflows/` |
| D197 | the decider | approve the pull request on the forge: it changes `.github/workflows/` |
| D182, D183 (cycle 16) | a person with a Mac on Apple silicon, a person with a Windows PC and a graphics card | later, on the decider's word: #1648 and #1649 |

## Out of scope

Diarization in the product and naming voices (#1205), until D191 goes and the ADR is accepted; a summary model other
than Qwen3-8B; voiceprints; a person's real meetings in D193; the device trials' steps that need a person; #449.

## Later

- Diarization in the product behind D190's interface, if D191 goes; #1205's naming; per-line attribution by hand
  (#1230 A).
- gemma-4-12B against Qwen3-8B on the minutes' bench (engines framing, item 9).
- Open to outside contributors: `CONTRIBUTING.md`, lots written in the repository.
- The decider's self-hosted runner with a graphics card, a workflow of its own never run on a pull request: it would
  turn #1648's and #1649's card rows into CI. An ADR first.
- The rest of the design audit (D153 to D159 and `design-backlog.md`), before v1.0.0.
- Whisper started again on the processor when it ends on a graphics driver, as D184 does for kitokey-llm.

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: one week, the coordinator's proposal accepted on 2026-12-14. At the circuit breaker, cut in this
   order: D193, then D197's macOS row, then D192 *(framer, to confirm)*.
2. D191's threshold repeats D187's, with the count given as a hint where D187 found it alone *(framer, to confirm)*.
3. D124 returns under its id with one criterion; its other criteria are not reopened.

## Closure

**Closed early, 2026-12-15**, 6 days before its end, at the coordinator's request, under the decider's standing
decision of 2026-10-29: dates are estimates, and a cycle whose deliverables are all delivered is closed and the next
one accepted. The decider accepted cycle 18 on 2026-12-14, in their conversation with the coordinator; their approval
of this pull request is their word for this closure. Outcome **completed**. Closed by the coordinator.

**Delivered and accepted (9 of 9)**: seven from their records (`nstack deliver --write-states`), D191 and D193 by hand
from the transcription's log issue. Each line says only what the records did not prove.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D190 | Diarization decided as an engine | #1662 (PDR-0011), #1671 (ADR-0023, PDR-0011 amended after D191) | — |
| D191 | Spike: embeddings trained on many languages | none: #129, comments 7706417473 and 7706464171 (the first pair, 7703960148; the ranked list, 7701312980) | Goes with the number of voices given: all four embeddings find it exactly in every run of the bench, Simsamu and SUMM-RE, median error rate on Simsamu 15.3 to 16.2 %; the processor's time read as the median, at most 5 % of the length, three single runs above 11 % (two with the number given) under a load of 9 to 29 from other sessions. None goes without it: the best, CAM++ zh_en advanced, reads 39.6 % on Simsamu. CAM++ zh_en advanced is the default candidate (Apache-2.0, 28 MB), which cycle 18 integrates |
| D192 | Models from Kitokey's store, Hugging Face behind it | #1672 | The real worker and bucket are never asked by a test; a release build reading the secrets is seen on main's first build after they exist. The worker allows one of the registry's three files; the other two come from Hugging Face until the decider adds them |
| D193 | Spike: SpeechAnalyzer against Whisper on Metal | none: #129, comment 7705889378 (the first run, 7704909150) | Not measured: GitHub's macOS runner offers SpeechTranscriber no locale (0 supported, assets refused as « not subscribed »), French and English alike. The default stays Whisper. Replayed on the internal Mac mini once ADR-0024's runner is reopened (cycle 18, *Later*) |
| D194 | « Versions » stays open after a delete | #1673 | — |
| D124 | No « — » in the window's sentences | #1673 | — |
| D195 | An engine card's place and model on two lines | #1673 | The widened audit on every shot: the attest's full e2e alone reaches them |
| D196 | A field's focus in forced colours | #1673 | A real Windows contrast theme: no forced colours in the e2e's WebKitGTK (the sheet's human row) |
| D197 | The device trials' runner steps in CI | #1661 | What a runner cannot do stays in #255, #482, #795 and #426: a real call, the tray, a sign-out, Gatekeeper's and SmartScreen's first refusal. #449 left as it is |

**Cycle 16's person's rows** (D182, D183) stay in #1648 and #1649, as cycle 16's closure set them, and do not hold
this closure; nor does D196's Windows contrast theme, a person's later on the decider's word of 2026-12-14.

**Deferred**: none. **Carried into cycle 18**: D191's result, as the voices' contract, step and screen (D198 to D202);
*Later*'s Whisper started again on the processor (D203, D204); D193's replay on the Mac mini, in cycle 18's *Later*.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: none (`nstack plan`, C10). No accepted record's criterion names cycle 17; ADR-0017's
**2026-12-18** belongs to a superseded record (ADR-0022); the next dates are **2026-12-31** (ADR-0014, ADR-0020),
then **2027-01-31** (ADR-0022, ADR-0024, PDR-0007) and **2027-03-31** (PDR-0011, ADR-0023, PDR-0008).

**Documents brought current:** PDR-0011, telling the voices apart is an engine the person chooses (D190, #1662,
amended in #1671); ADR-0023, the voices told apart behind one interface (D190, #1671); ADR-0024, the macOS jobs of
main on the internal Mac mini (#1669), where D193 is replayed; `docs/pdr/README.md` and `docs/adr/README.md`, their
rows (#1662, #1669, #1671); `docs/privacy.md`'s « What leaves your computer », the worker's, the bucket's and Hugging
Face's hosts and the IP address each receives, in both languages (D192, #1672, which closes #1506);
`modules/shell/MANIFEST.yaml`, its `hmac` dependency (D192, #1672); the device trials' bodies, each naming what CI
holds instead (D197, #1661). The front page and the module map did not change: no module was created or moved.
Cycle 18's file, started by this pull request.
