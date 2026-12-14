---
goal: "Kitokey's two engines run on the graphics card by default on every system it ships to (Metal on macOS, Vulkan on Linux and Windows), fall back to the processor without losing a meeting, say where they ran, and the team knows from a measure whether voices can be told apart on this computer"
status: closed            # the decider's word of 2026-12-13 gave the goal and the appetite; started by cycle 15's early closure, 2026-12-14 (C5); closed early on 2026-12-14
appetite_days: 5          # the decider, 2026-12-13, relayed by the coordinator
start: 2026-12-14         # cycle 15's early closure
end: 2026-12-19           # start + appetite: the circuit breaker, where the cycle is re-planned
accepted_on: 2026-12-13   # the decider approved this pull request on 2026-12-13 (D187's proposed threshold with it); started by cycle 15's closure (C5)
outcome: completed        # closed early, 2026-12-14, 5 days before its end: 8 deliverables accepted from their records, D187 from its log line
ended_on: 2026-12-14
deliverables:
  - id: D181
    title: "A long meeting gets its minutes on the processor: kitokey-llm's wait grows with the request instead of stopping at 600 s"
    module: summary
    state: accepted
    acceptance:
      - "Given kitokey-summary asking the engine on this computer (kitokey-llm, no key, not Ollama), when it sends a request, then the time it waits is `patience(600 s, request)`, the rule Ollama's route already has (`provider.rs:56-60`, applied at `provider.rs:262-266`), never the fixed 600 s it gets today (`main.rs:191`, `provider.rs:265`); a provider reached with a key keeps its wait as today; held by a unit test of the summary module: a request the length of a 68-minute meeting (#1083 reckons 55 to 60 kB of request an hour) waits more than 600 s, red on main today"
      - "Given a local engine that answers after the fixed wait would have run out (a fake server in the test, the times scaled down), when the minutes are asked, then they are written and `summary.answered` is logged; held by the summary module's tests"
      - "Given the 68-minute meeting #1122 measured and kitokey-llm started with `--device none` (llama.cpp b12774's switch for no offload, `kitokey-llm --help`) on the workstation's processor, when its minutes are made, then they are written, and the time `summary.answered` logs is recorded in the pull request beside the 990 s #1122 measured on the processor through Ollama; held by that recorded run"
  - id: D182
    title: "On a Mac, Whisper transcribes on the graphics card through Metal"
    module: transcription
    state: accepted
    acceptance:
      - "Given the module's `scripts/release.sh` on a Mac, when it builds, then `kitokey-transcription` is built with whisper-rs 0.16.0's `metal` feature (whisper-rs-sys 0.15.0 then builds whisper.cpp with `GGML_METAL` and its shaders embedded, `build.rs:258-261`), no longer with none (`release.sh:17-19`), and `macos-app.yml`'s check that the programs link macOS's libraries alone still passes; held by `macos-app.yml`"
      - "Given GitHub's hosted Mac runner, when the built program transcribes a WAV of the module's `tests/sound/`, then the transcript says where it ran (D185) and the run keeps whisper.cpp's own line (`using <device> backend` or `no GPU found`, `whisper.cpp:1316-1320`); a runner whose virtual machine offers no Metal device passes on the processor and says so as a warning, never as the proof of Metal; held by the macOS workflow's job"
      - "Given the same WAV and one draw of the bench's `headset` condition (`modules/platform/bench`), when each is transcribed by the Metal build and by the processor build on one Mac where Metal answers, then words wrong (`bench/counts.py`) on Metal are at most one point above the processor's, and each word keeps its time (DTW, which whisper.cpp turns off only with flash attention, `whisper.cpp:3708-3709`, off by default in whisper-rs, `whisper_ctx.rs:477`); held by the job's record, or by a person's run on a Mac (*What needs a person*) when the runner offers no Metal device"
  - id: D183
    title: "On Windows, Whisper transcribes on the graphics card through Vulkan, and still starts and transcribes on a machine with no graphics driver"
    module: transcription
    state: accepted
    acceptance:
      - "Given `windows-app.yml` installing LunarG's Vulkan SDK at a pinned version, its sum checked, and `VULKAN_SDK` set (whisper-rs-sys 0.15.0 refuses to build Vulkan on Windows without it, `build.rs:219-231`), when `nstack release` builds, then `kitokey-transcription.exe` is built with the `vulkan` feature, no longer without it (`release.sh:17-19`), and the zip's own check still passes; held by `windows-app.yml`"
      - "Given GitHub's `windows-latest` (no graphics card in GitHub's table of standard runners), when the zip's `kitokey-transcription.exe` transcribes a WAV of the module's `tests/sound/`, then it completes and the transcript says it ran on the processor (D185); held by `windows-app.yml`"
      - "Given a Windows without Vulkan's loader (`vulkan-1.dll`, which whisper-rs-sys links by name, `build.rs:223`, and which a graphics driver installs), when the program starts, then it transcribes on the processor instead of failing to load; the job first says whether the loader is there, and the proof is made where it is absent: on the runner if it has none, else in a Windows Server Core container; how the program starts without it (delay-loaded, or a processor build beside it) is the author's, written in the module's ADR-0003 amendment; held by `windows-app.yml`"
      - "Given the MSIX built with it, when the certification kit reads it (`certify.ps1`, D77), then every test that passed before still passes; held by `windows-app.yml`'s report"
  - id: D184
    title: "If kitokey-llm ends before it is ready on the graphics card, Kitokey starts it once more on the processor and the minutes are still written"
    module: shell
    state: accepted
    acceptance:
      - "Given a kitokey-llm that ends before it answers `/health` (`llm.rs:293-296`), when a summary needs it, then the shell starts it once more with `--device none`, waits for it as for the first (`READY_WITHIN`, `llm.rs:44`), and logs that it fell back to the processor; held by `tests/llm.rs` with a fake engine that ends unless `--device none` is given, red on main today"
      - "Given the second start ending before ready as well, when it ends, then the failure is said once as today and no third start is made; and an engine that ends after it was ready is not restarted on the processor; held by `tests/llm.rs`"
  - id: D185
    title: "A transcript says where Whisper ran: on the processor, or on which graphics device"
    module: transcription
    state: accepted
    acceptance:
      - "Given Whisper transcribing on this computer, when the transcript is written, then a line of it carries a new optional field naming where Whisper ran: the processor, or the device whisper.cpp names when it takes one (`using %s backend`, `whisper.cpp:1320`; `no GPU found`, `:1316`); read from whisper.cpp itself (its log through whisper-rs's `tracing_backend` feature, or ggml's list of devices), never guessed from how the program was built; `contracts/transcript/v1`'s page and schema gain it as optional, as `made_in` and `cost` were added (`README.md:41`); held by the module's contract tests and the contract's comparator"
      - "Given a transcript made by a service or by SpeechAnalyzer, or made before this field, when it is read, then the field is absent and every reader reads it as before; held by the contract tests"
  - id: D186
    title: "A meeting's page says where each engine ran: the transcript and the minutes made on the graphics card or on the processor"
    module: shell
    state: accepted
    acceptance:
      - "Given a transcript whose line says where Whisper ran (D185), when the meeting's page draws the transcript's maker line (`transcribed_on`, `words.rs:707-710`), then it ends with « sur la carte graphique » or « sur le processeur » (« on the graphics card », « on the processor »), its sentences in `src/words.rs` in both languages; without the field, nothing is added; held by the shell's tests and the e2e"
      - "Given minutes made by kitokey-llm, when their maker line is drawn (`minutes_of`, `words.rs:711-714`), then it says where kitokey-llm ran, as the engine itself said at its start on its error stream, which the shell already reads (`llm.rs:338-356`), the processor after D184's fallback included; minutes made before say nothing; kept in the shell's own files, never by a change to another module's contract (one that would need it stops the deliverable, kernel §4); held by `tests/llm.rs` with a fake engine and the e2e"
      - "Given either line, when it is read by the accessibility tree, then the place is read with it and axe-core finds no violation; held by the e2e"
  - id: D187
    title: "Spike: can sherpa-onnx tell the call's voices apart on this computer well enough to name them?"
    module: null
    state: accepted          # at the closure, 2026-12-14, by hand: refuted, held by #129's lines (its section and the closure); a refuted result is a delivered one
    acceptance:
      - "Given sherpa-onnx at a pinned release with the decider's models (pyannote segmentation 3.0 as ONNX, 3D-Speaker's eres2net), and the call track as the transcription step really reads it, the spike's input diffed with the module's first, when it runs on the bench's four listening conditions (whose truth gives each turn its voice and its instants, `render.py:151-172`) on two annotated public French sets against their own references, Simsamu (`medkit/simsamu`, MIT: two-party calls, its RTTM) and an excerpt of SUMM-RE (`linagora/SUMM-RE`, CC BY-SA 4.0: meetings of three or four, its reference built from each speaker's own track), each fetched into `temp/` at a pinned revision and never committed, and on the decider's call of 2026-10-17 kept in `temp/real-calls` with no reference, then the transcription's log issue (#129) records, for each: the diarization error rate scored with no collar and overlapped speech counted (pyannote.metrics), the voices found against the voices there (on the decider's call, the voices found and the time alone), the time against the recording's length on the processor and, where sherpa-onnx offers it, on the graphics card, the models' sizes and their licences; nothing of the call leaves the machine: figures only, never its sound, its words or its people's names"
      - "Given that record, when it is read against the threshold (the decider's, by their approval of #1623 on 2026-12-13): an error rate of 20 % or less on the bench's median and on each annotated set's median (pyannote 3.1, the reference pipeline, reads 18.8 % on AMI's headset mix and 22.4 % on its far microphone in the same least-forgiving setup), the bench's number of voices found exactly, the processor's time at most 11 % of the length (Whisper's own on the graphics card, ADR-0003), and every licence compatible with Kitokey's GPL (PDR-0001), then the framer proposes an ADR for its integration at the next framing; below it, what was missing is recorded. A refuted result is a delivered one"
      - "Given the spike's program, when it runs, then no voice embedding is written to disk (the decider, 2026-11-25, #1230) and what it writes stays in `temp/` (ignored by git, `.gitignore:7`); held by the spike's program read in the log issue's line"
  - id: D188
    title: "A meeting's waveform drawn once, already there on its first opening: no drawing of the turns replaced by another"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting whose recording has just ended, when the transcription starts (`transcribe`, `main.rs:5685`), then its peaks are read in the background and kept in its `derived/` (`peaks::of`, `peaks.rs`), so that its page opened afterwards draws the waveform at once, never the turns first (`relief`, `window.js:4774-4790`); held by the shell's tests (the peaks kept before any `peaks_of`) and by the e2e (the first opening after a recording: no `.relief` drawn before `.wave`)"
      - "Given a meeting whose peaks are not kept yet (recorded before this change, or still being read), when its page opens, then the drawing's place holds one neutral placeholder at the waveform's own height (`.wave-waiting`, 88 px, `window.css:329-330`) until the waveform arrives with its fade (`wave-arrives`), its motion off under `prefers-reduced-motion`; nothing on the page moves when it arrives (the elements below it keep their place, measured by the e2e); held by the e2e"
      - "Given a meeting none of whose tracks reads (its sound deleted, or a format Kitokey cannot play), when its page opens, then who spoke is still drawn from its transcript (`relief`), as today; held by the e2e"
  - id: D189
    title: "Every version of a meeting's transcript and summary is kept: « Refaire » never sends one to the trash, « Versions » lists them all"
    module: shell
    state: accepted             # entered on the decider's word of 2026-12-14 (its section), the end date unchanged
    acceptance:
      - "Given a meeting whose transcript or summary is made again (« Refaire »), when the new one is written, then the one it replaces is kept in the meeting's `versions/` folder and never sent to the trash, whatever the number kept before it (no cap: a 46-minute meeting's transcript is 160 kB and its summary 5 kB, beside 1.6 GB for its two tracks); `contracts/session-audio/v3`'s page gains the `versions/` row (written by the shell, optional, read by the shell alone, what each file holds left undescribed as for the files it replaces) in a pull request of its own before the shell's, an expand: the `*-previous` row stays, read for older meetings; held by the shell's tests (three redos leave three kept versions on disk) and the contract's page"
      - "Given a meeting with several kept versions, when « Versions » opens (D121), then it lists every one, newest first, each with its line of provenance (when it was made, its engine and its model, how long it took, its cost when known), and each can be seen, made current or deleted as today; a transcript and the summary made from it are one version (#1070): making a transcript current brings its summary back with it; held by the e2e with three kept versions, the files on disk read after each gesture"
      - "Given a version made current, when the gesture ends, then the one shown before is among the kept versions, and at no moment is the meeting's `transcript.jsonl` or `minutes.md` missing: a crash between any two steps leaves the shown file and every kept one readable, which closes #1641 (`swap`, `main.rs:5014`) by the same change; held by the shell's tests, a failure injected between each step"
      - "Given a meeting recorded before this change, holding `transcript-previous.jsonl` or `minutes-previous.md`, when its page opens or it is made again, then that file is listed as its oldest kept version and nothing is lost; held by the shell's tests on such a folder"
---

# Cycle 16 — Kitokey on the graphics card

> The framework's words: `.nstack/handbook/glossary.md`.

> Proposed while cycle 15 ran (one accepted cycle at a time, C5), on the decider's word of 2026-12-13 relayed by
> the coordinator: the goal and the appetite. Accepted by the decider's approval of #1623 on 2026-12-13, D187's
> threshold with it, and started by cycle 15's early closure, 2026-12-14. D188 and D189 entered on the decider's word
> of 2026-12-14 (their sections), the end date unchanged. `*(framer, to confirm)*` marks what the framer proposes and the
> decider has not confirmed.

## Goal

Kitokey is a consumer app (the decider, 2026-12-13): its two embedded engines, Whisper for the transcript and
kitokey-llm for the minutes, run on the graphics card by default on every system, and on the processor only where
no usable card answers. Linux has it for both already (`modules/transcription/scripts/release.sh:18`,
`modules/install/llm/build.sh:24-25`), and kitokey-llm has it on macOS (Metal, `build.sh:25`) and Windows (llama.cpp's
own Vulkan build, `modules/install/windows/llm.py:1-7`). Whisper does not: on a Mac and on Windows it is built for
the processor alone (`release.sh:14-19`; ADR-0020 notes « Metal on macOS where transcription has none today »). The
quality is the same on both (ADR-0003: 28.0 % words wrong on the processor, 27.3 to 28.4 % on Vulkan); the time is
not (82 % of the meeting's length against 9 to 11 %).

The processor stays the fallback, and today it can lose a meeting: kitokey-llm is given a fixed 600 s, so a long
meeting on the processor (990 s for 68 minutes, measured for #1122) ends with no minutes; and a kitokey-llm that dies on a graphics
driver is not tried again on the processor. The user is never told which of the two ran (#1122).

Beside it, the diarization discovery (#1230) decided a spike on local diarization on 2026-11-25; it has not run.
This cycle runs it, as a measure read against a threshold. The decider's workstation, with its weak integrated card,
is not the target: it shapes how the team tests, never a default.

## Lots proposed

A lot is up to 4 deliverables of one module, one pull request inside the 800-line budget, one verifier (the team's
practice since cycle 15). Sizes are the framer's estimates.

| Lot | Deliverables | Module | What they share | Expected size |
|---|---|---|---|---|
| L1 | D185, D182, D183 | transcription | where Whisper runs: said, then Metal, then Vulkan on Windows | 750 lines |
| L2 | D184, D186, D188 | shell | kitokey-llm's fallback, the page saying where each engine ran, the waveform there at its first opening | 650 lines |
| alone (one pull request) | D181 | summary | the wait of one request | 150 lines |
| alone (two pull requests) | D189 | shell, its contract row first | every version kept, listed and made current without a gap | 400 lines, the contract's row 10 |
| spike (no pull request) | D187 | none | a measure; no merge carries it | the spike's program, outside the repository |

Order: D181, D184 and D187 start on the first day, independent of the rest. In L1, D185 comes first: D182's and
D183's criteria read the field it adds. L2's D186 reads D185's field, so L2 takes the default branch in after L1
merges. L1 changes `.github/workflows/` (the Vulkan SDK on Windows, the Metal check on the Mac), a path
`.github/CODEOWNERS` names: that lot waits for the decider's approval (`always.md` rule 2).

## Deliverables

One section per deliverable; the criteria are in the front matter.

### D181

Item 1 of the engines framing (2026-12-12). `patience()` (`modules/summary/src/provider.rs:56-60`) already gives
Ollama a second per 20 bytes of request on top of the 600 s; kitokey-llm, which is llama.cpp's server and not
Ollama, takes the other branch (`provider.rs:262-266`) and keeps the fixed wait set at `main.rs:191`. The smallest
change applies the same rule to the engine on this computer. The shell sets no wait of its own on the summary
(`modules/shell/src/summarising.rs`, read 2026-12-13). Cut last of the three at the breaker.

### D182

Item 2. whisper-rs 0.16.0 has a `metal` feature (its `Cargo.toml`), and the module's `Cargo.toml` declares only
`vulkan` today (`modules/transcription/Cargo.toml:24-25`): the feature is added beside it. The Mac default stays
Whisper (the engines framing, 2026-12-12); SpeechAnalyzer is not touched. Lot L1, after D185.

### D183

Item 3. Two things change on Windows: the build gets Vulkan (the SDK on the runner, which `release.sh:17` says was
missing), and the program must still start where no graphics driver installed `vulkan-1.dll`, since whisper-rs-sys
links it by name (`build.rs:223`). kitokey-llm already copes: llama.cpp's Windows build loads its backends at run
time (`llm.py:22-23`). The way the transcription copes is an amendment of ADR-0003 in the same pull request; the
installer touches nothing. `security.md` applies: a new build dependency (the Vulkan SDK), pinned and its sum
checked. Lot L1.

### D184

Item 4. Today an engine that ends before it is ready is reported and given up (`modules/shell/src/llm.rs:293-296`).
llama.cpp b12774 offloads to the card by default (`-ngl`, default `auto`) and takes `--device none` for none
(`kitokey-llm --help`, read 2026-12-13): the fallback starts the same program once more with it. `Launch.before`
(`llm.rs:53-54`) already lets the test start a fake engine. Not in scope: an engine that hangs without ending, and
Whisper crashing on a driver (*Later*). Lot L2.

### D185

Needed by D182, D183 and D186: the only way a test, a verifier or the page knows where Whisper ran is that the
transcript says it. Optional fields were added to `transcript/v1` in place before (`made`, `made_in`, `cost`,
`contracts/transcript/v1/README.md:41`), so this is an expand, not a new version; the comparator judges it
(ADR-0005). `WhisperContextParameters::default()` asks for the card when the build has one (`use_gpu:
cfg!(feature = "_gpu")`, whisper-rs `whisper_ctx.rs:476`; the module takes the default, `whisper.rs:208`), and
whisper.cpp says which it took. Lot L1, first.

### D186

#1122's point 1, narrowed by the decider's principle to the two embedded engines: Ollama, which Kitokey does not
start, is not in it. The place is said on the maker lines the page already draws (D93, D97), in the voice guide's
words: « carte graphique », « processeur », no technical word (`tests/words.rs`). Lot L2, after D184 and after D185
merges.

### D187

Item 7, the decided part of #1230 (B, « go for the spike only », the decider, 2026-11-25): sherpa-onnx, its
official API (the decider set it, `sherpa-rs` being archived), French measured, no embedding written. The real
call is reported by the number of voices found and the time alone: two people, each on their own track, French
with Arabic words, a weak far-end microphone, so it says little about telling voices apart. The threshold is read on
the bench and on two annotated public French sets, Simsamu and an excerpt of SUMM-RE, which replace the decider's
marking of that call on the decider's word of 2026-12-14; they are measured on this machine, never redistributed. A measure whose product is a
record: `module: null`, held by a line of the transcription's log issue (#129), as cycle 09's spikes were; its
program stays outside the repository. Per-line attribution by hand (#1230 option A) and naming (#1205) do not wait
for it. `security.md` applies: the call is personal data; it stays where it is kept today, and the spike adds only figures beside it.

### D188

The decider, 2026-12-14, on cycle 15's Store shots: the page of a meeting first draws who spoke from its transcript
(two rows of flat bars), then replaces it with the waveform once its tracks are read (`window.js:4768-4790`), a
change of drawing a person sees on the first opening of every new meeting, since the peaks are read only then
(`peaks_of`, `main.rs:2648-2660`). Descript, Riverside and Voice Memos open a recording with its waveform already
drawn; a placeholder, when one is needed, holds the drawing's place and nothing else. This reverses D158's choice
of the turns as the waiting state: the turns stay only where no track reads. Lot L2, independent of D184 and D186.

### D189

The decider, 2026-12-14, after asking whether « Refaire » limits the versions kept: today a meeting keeps two per
step, the one shown and the last one replaced (`*-previous`, D113), and each new « Refaire » sends the older one to
the system's trash (`keep_previous`, `main.rs:4954`), where Kitokey no longer shows it. The decider judged keeping
them all cheap enough to enter this cycle: a version is a few hundred kilobytes beside the meeting's tracks, so no
cap and no setting. Google Docs, Notion and Descript keep every version of a document, list it with when and how it
was made, and restore any without losing the current one; « Versions » (D121) already lists, shows, restores and
deletes, for one kept version. The versions live in the meeting's folder and go with it to the trash or at the end
of its retention. #1641 (the shown file missing for a moment while « Revenir » swaps) is closed by this change rather
than fixed in `swap` first. Alone, in two pull requests: the contract's row (`contracts/` is `high`: the decider
approves it), then the shell's change.

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| GitHub's hosted runners have no graphics card. `windows-latest` is 4 processors and 16 GB, `macos-latest` 3 M1 cores and 7 GB, and neither row of the standard runners lists a GPU; only the paid M2 « xlarge » Mac lists « 8 GPU hardware acceleration », and a Mac runner is a virtual machine on Apple's Virtualization framework ([GitHub, standard runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), [larger runners](https://docs.github.com/en/actions/reference/runners/larger-runners), read 2026-12-13). Whether whisper.cpp finds a Metal device there is unknown: PyTorch reports MPS « available » and unusable on such a runner ([pytorch#125197](https://github.com/pytorch/pytorch/issues/125197)). CI therefore proves the build and the processor path; the card's path is a person's run | GitHub | D182's third criterion, D183's card path | known at L1's first run |
| The Store's certification (D77, D102): a program that imports `vulkan-1.dll`, or a second program beside it, is read by the kit again | Microsoft's kit, in CI | D183 | each run of `windows-app.yml` |
| `windows-latest` may ship `vulkan-1.dll`; if it does, the no-driver proof needs a Windows Server Core container *(assumption: Server Core has no Vulkan loader, to check on L1's first run)* | the author | D183's third criterion | L1's first run |
| sherpa-onnx's embedding model was trained on Mandarin (3D-Speaker, #1230's challenge): French may read worse | the measure | D187's result, not its delivery | at the spike |
| Cycle 15 not closed on 2026-12-14 | the team | the start date, which moves with the closure | D176's merge |

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D182 | a person with a Mac on Apple silicon (the macOS colleague, or the decider) | from the macOS app run of L1's merge (Actions → macOS app → the run → its artefact), open Kitokey, record one minute of a call, let it transcribe: the transcript's maker line ends « sur la carte graphique » (after D186) |
| D183 | a person with a Windows PC with a graphics card and its driver | from the Windows app run of L1's merge (Actions → Windows app → the run → `kitokey-windows-x64`), unpack the zip, start `Kitokey.exe`, record one minute, let it transcribe: the maker line ends « sur la carte graphique » |
| L1 | the decider | approve L1's pull request on the forge: it changes `.github/workflows/`, which `CODEOWNERS` names |
| D189 | the decider | approve D189's contract pull request on the forge: it changes `contracts/session-audio/v3/`, a module of criticality `high` |
| D187 | the decider | at acceptance, keep or change the spike's threshold (D187's second criterion) |

## Out of scope

Downloads through the R2 worker; the Mac's engine bench (Whisper on Metal against SpeechAnalyzer); a summary model
other than Qwen3-8B; diarization in the product, and naming voices (#1205); Ollama's own use of the card (Kitokey
does not set Ollama's environment); a model, a quantisation or a setting chosen for the decider's workstation; for D189, two versions compared side by side, a limit on how many are kept, a name given to a version.

## Later

- Downloads through the R2 bucket behind the decider's signed worker, Hugging Face as the fallback (engines framing,
  item 6; #1506's privacy rows).
- The Mac's engine bench, after D182 (item 8): Apple's engine the default only on its numbers.
- gemma-4-12B against Qwen3-8B on the minutes' bench (item 9).
- Local diarization in the product and #1205's naming, if D187 says go; per-line attribution by hand (#1230 A).
- The decider's self-hosted runner with a card, a workflow of its own never run on a pull request (engines framing,
  candidate): it would turn D182's and D183's person's runs into CI. An ADR first.
- Whisper started again on the processor when it ends on a graphics driver, as D184 does for kitokey-llm.
- Open to outside contributors: `CONTRIBUTING.md`, the shell's e2e in CI (#1595), lots written in the repository.

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: 5 days, the decider's (2026-12-13). At the circuit breaker, cut in this order: D184, then D189,
   then D186's minutes criterion, then D181 (the decider's principle puts the graphics card first, the processor's robustness
   after) *(framer, to confirm)*.
2. Diarization is a spike this cycle, a measure read against a threshold; its integration and #1205's naming go to
   *Later*; R2 downloads, the Mac's engine bench and gemma against Qwen go to *Later* (settled by the coordinator,
   2026-12-13).
3. D187's threshold: confirmed by the decider's approval of #1623 on 2026-12-13, as the discovery's challenge asked.
4. D185 adds an optional field to `transcript/v1` in place, as earlier fields were; its name is the author's, written
   in the contract's page.
5. D183's way to start without a driver (delay-loaded loader, or a processor build beside the Vulkan one) is the
   author's, recorded as an amendment of ADR-0003.

## Closure

**Closed early, 2026-12-14**, 5 days before its end, at the coordinator's request, under the decider's standing
decision of 2026-10-29: dates are estimates, and a cycle whose deliverables are all delivered is closed and the next
one accepted. The decider agreed on 2026-12-14, in their conversation with the coordinator, to close it now and to
run the trials that need a person later; their approval of this pull request is their word for this closure.
Outcome **completed**. Closed by the coordinator.

**Delivered and accepted (9 of 9)**: eight from their records (`nstack deliver --write-states`), D187 by hand from
the transcription's log issue. Each line says only what the records did not prove.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D181 | A long meeting's minutes on the processor | #1625 | — |
| D182 | Whisper on Metal on a Mac | #1634 (#1647 runs its comparison where Whisper or its job changed) | Metal answered on GitHub's Mac runner: 6.26 % words wrong against 5.90 % on the processor, run 49209002306. The app recording on a person's Mac and transcribing there: #1648, open |
| D183 | Whisper on Vulkan on Windows, started without a driver | #1634 | No graphics card on GitHub's runners: the card's path on a person's PC is #1649, open |
| D184 | kitokey-llm started again on the processor | #1638 | — |
| D185 | The transcript says where Whisper ran | #1635, #1634 | — |
| D186 | The page says where each engine ran | #1638 | — |
| D187 | Spike: local diarization with sherpa-onnx | none: #129, comments 7683968578 and 7700493171 | Refuted on every set. Bench: voices found exactly in 7 of 24 runs, error rate 20.09 %. Simsamu: 0 of 61, median 65.5 %. SUMM-RE: 0 of 6, median 88.9 %. Processor time 4.5 to 8.8 % of the length, under its 11 %. The confusion between voices dominates; the segmentation holds. Probable cause, not tested: an embedding trained on Mandarin. The threshold is kept: the decider accepted the coordinator's recommendations on 2026-12-14 |
| D188 | A meeting's waveform drawn once | #1638 | — |
| D189 | Every version kept | #1644, #1645 | Closing « Versions » after each delete: #1646, cycle 17 |

**D182's and D183's person's rows** stay in *What needs a person* and in #1648 and #1649 (their artefacts kept until
2026-12-21). They do not hold this closure, as cycle 14's and cycle 15's person's rows did not, on the decider's word
of 2026-12-14: the trials that need a person are run later.

**Deferred**: none. **Carried into cycle 17**: D187's result, as two deliverables (a decision on diarization as an
engine, a second measure with multilingual embeddings), and *Later*'s R2 downloads and Mac engine bench.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: none (`nstack plan`, C10). ADR-0017's **2026-12-18** belongs to a superseded record
(ADR-0022); ADR-0020's criterion reads **2026-12-31**, ADR-0022's 2027-01-31.

**Documents brought current:** `contracts/transcript/v1/README.md`, its optional `ran_on` (D185, #1635);
`contracts/session-audio/v3/README.md`, its `versions/` row (D189, #1644); ADR-0003's amendment on the graphics card
by default and the start without a driver, and `modules/transcription/AGENTS.md` (D182, D183, #1634). The front page
and the module map did not change: no module was created or moved. Cycle 17's file, started by this pull request.
