# ADR-0023 — The voices told apart behind one interface, beside transcription's

> The framework's words: `.nstack/handbook/glossary.md`. *Diarization*: telling apart the voices of one track,
> « who speaks when », without knowing who they are. *DER*: the diarization error rate, the share of the time
> attributed to the wrong voice, missed or invented.

- **Status**: Proposed — written by marc (cycle 17, D190) on [PDR-0011](../pdr/0011-diarization-is-an-engine-the-person-chooses-like-the-others.md).
  The decider's approval of the pull request that carries it accepts it, the forge recording its day.
- **Date**: 2026-12-14
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `transcription` (the interface, its engines, the alignment); the shell passes the choice and
  the hint, as it does for transcription (ADR-0013); `modules/shell/registry/models.json` gains a list (ADR-0010)
- **Reversibility**: easy for an engine or a model — a configuration behind the interface; costly for the
  interface and the alignment, which every engine is written against

---

```mermaid
flowchart LR
    R["others.wav, whole<br/>+ hint: exact number · none"]:::file --> D{"One interface:<br/>a track and a hint in,<br/>anonymous turns out"}
    D --> L["On this computer:<br/>segmentation + embedding<br/>+ clustering, files of the registry"]:::chosen
    D -.-> O["A diarization service<br/>reached as ADR-0013 says"]:::later
    L --> A["The alignment, written once:<br/>each segment of the track takes<br/>the turn that covers it most"]:::core
    O -.-> A
    S["A transcription service<br/>that tells voices itself"]:::later -.->|"declares it, fills voice"| T
    A --> T["transcript.jsonl<br/>segments written live, then<br/>one line voices before complete"]:::file

    classDef file fill:#374151,color:#fff
    classDef core fill:#065f46,color:#fff
    classDef chosen fill:#1e3a8a,color:#fff
    classDef later fill:#92400e,color:#fff
```

**Legend** — grey: the session's files · green: what no engine rewrites · blue: the first engine behind the
interface · orange: what a service adds behind the same interface. Dotted: not built by this record.

## Context

PDR-0011 (2026-12-14) makes telling the voices apart an engine the person chooses, as ADR-0003 and ADR-0013 did for
transcription. `transcript/v1` has carried `voice` since D113 (« which voice within the track, `null` until voices
are told apart ») and `given` since #1244; every producer writes `null` today (`modules/transcription/src/lib.rs`,
the segment line).

D187 measured a first local pipeline on French calls and refuted it (#129). D191 (#129, comments of 2026-12-14:
[the four embeddings](https://github.com/NapkinStack/kitokey/issues/129#issuecomment-7706417473),
[the processor read as the median](https://github.com/NapkinStack/kitokey/issues/129#issuecomment-7706464171))
kept D187's program and changed only the embedding:

| Embedding (ONNX, sherpa-onnx's release) | Number of voices | Median DER, Simsamu (61 calls) | Voices exact, Simsamu | Processor, median of the length | Licence |
|---|---|---|---|---|---|
| 3D-Speaker CAM++ zh_en common advanced, 28.3 MB | given | **15.3 %** | 61/61 | 4.7 % | Apache-2.0 |
| the same | none (threshold 0.5) | 39.6 % | 5/61 | 4.7 % | |
| WeSpeaker ResNet34-LM · WeSpeaker CAM++ · NeMo TitaNet-small | given | 15.3 % · 16.2 % · 16.2 % | 61/61 each | 6.9 % · 4.6 % · 4.7 % | CC BY 4.0 · CC BY 4.0 · CC BY 4.0 or Apache-2.0 (its NGC card and NeMo disagree, #129) |
| the same three | none | 58.1 % · 51.5 % · 59.1 % | 0 · 1 · 0 /61 | ≤ 7.1 % | |

With the number of voices given, all four meet D191's threshold (≥ 80 % voices exact on every set, median DER on
Simsamu ≤ 20 %, processor ≤ 11 % of the length read as the median, a licence the GPL accepts); without it, none does.
This record fixes how any engine is held and which model is the first entry. Since no embedding meets the threshold
without the number, and sherpa-onnx takes no range, it states PDR-0011's decisions 2 and 4 precisely (that record's
*Amended* line, 2026-12-14): « Auto » separates under the hint its engine met the threshold with — for the first
entry, the number the person gave — and otherwise writes no voice and offers the number; the hint is an exact number
or nothing.

## Problem

Where does diarization run, what does an engine answer, and how do its voices reach a transcript's lines, so that a
second engine, local or online, is a configuration and not a rewrite?

## Constraints

- `transcript/v1`: a producer's voice is a one-line label of its track, never starting with `#`; lines are only
  added until `complete` (`contracts/transcript/v1/README.md:33`); only the shell rewrites after it, on a person's
  word (`given`, `:58-63`). The call's text is written live and must not wait for the voices.
- D93 (`modules/transcription/AGENTS.md`, *Business invariants*): a step killed anywhere and run again gives the
  transcript byte for byte. A clustering on the processor over several threads does not promise the same turns
  twice: a boundary can move on a float.
- No voice embedding written to disk (#1230). No name sent to an engine (PDR-0011, decision 5).
- A confidential meeting is made on this computer alone (D60). A service is reached only after the person agreed
  to its host, its key from the keyring (ADR-0013).
- The processor's time of the diarization stays within D191's threshold: ≤ 11 % of the meeting's length, read as
  the median of the runs.

---

## Prior art

**Dominant convention of the field:** a pipeline of local segmentation, a speaker embedding per segment and a
clustering, whose output is anonymous turns `{start, end, speaker}` — pyannote's ([community-1's
card](https://huggingface.co/pyannote/speaker-diarization-community-1)), reimplemented in ONNX by sherpa-onnx
([its diarization models](https://k2-fsa.github.io/sherpa/onnx/speaker-diarization/models.html)). The number of
speakers is an optional input, exact or bounded (`num_speakers`, `min_speakers`, `max_speakers`); a hosted service
takes the same hints ([pyannoteAI's features](https://docs.pyannote.ai/features.md)), and some transcription
services return a speaker on each word themselves ([Deepgram](https://developers.deepgram.com/docs/diarization),
[AssemblyAI](https://www.assemblyai.com/docs/speech-to-text/speaker-diarization)).

| Reference | What it does | What we keep from it |
|---|---|---|
| pyannote community-1 / 3.1 | Segmentation 3.0, WeSpeaker ResNet34 embedding, clustering; an « exclusive » output, one speaker at a time, made for aligning with a transcript ([pyannoteAI features](https://docs.pyannote.ai/features.md)) | Turns out, one speaker at a time; the exact number as a hint — not the range, which sherpa-onnx does not take |
| sherpa-onnx's offline diarization | The same three parts as ONNX files and a number: segmentation, embedding, clustering threshold or `num_clusters`; embeddings in memory only | The local engine: three entries of configuration, no Python |
| 3D-Speaker's diarization recipe | CAM++ zh_en common advanced is its default embedding (`run_audio.sh`), D191's best on French calls | The first entry of the list |
| ADR-0003 (Kitokey) | One interface for transcription; the step written once, knowing no engine | The same shape for the voices, beside it |
| ADR-0010 (Kitokey) | The models offered are a list in the repository, each file with its address, size and sha256 | A local diarization model is an entry of that list |
| Deepgram, AssemblyAI | A speaker per word from the transcription service itself | Such a service fills `voice` directly; no second pass |

**Why the convention is enough:** it names both the engine's answer (anonymous turns) and its inputs (a track and a
count hint). What it leaves to the product is the alignment with the lines, written once here.

---

## Options considered

### Option 1 — Diarization inside each transcription engine

Each engine tells voices its own way. Whisper does not (its `tinydiarize` is English-only and a prototype, D113's
research), so the local engine would have none, and two engines' voices would be aligned twice.

### Option 2 — A module of its own, beside `transcription`

A clean program, but its only output is consumed by `transcription`, which owns `voice`. A new contract between
them (turns) for one consumer: a boundary that is all cost.

### Option 3 — One interface in `transcription`, beside `Engine`, and one alignment

The step asks a `Diarizer` for turns once the call's track is whole, then adds the voices of the segments it
already wrote, in one line. A service that tells voices itself declares it and fills `voice`; the step then asks no `Diarizer`.

### Option 4 — Do nothing

PDR-0011 has no engine.

---

## Decision

**Option 3**: it is the field's convention (turns from a track and a hint) put where `voice` is owned, with the
alignment written once, as ADR-0003 did for the words.

| Fixed here | Left open |
|---|---|
| **The interface**: `Diarizer::voices(track, hint) -> turns` — the call's track whole (`others.wav`, as the step reads it), a hint `exact(n) · none`; out, turns `{start, end, label}` that never overlap, labels anonymous, plus where it ran (`ran_on`, D185) and a cost when a service reports one | — |
| **The hint is an exact number or nothing**, no range: sherpa-onnx takes `num_clusters` and no bounds, and D191 met the threshold only with the exact number (PDR-0011, decision 4 as amended). An engine that cannot take the number ignores it and says so: the engine answers whether it honoured it, and the shell says the rest | The page's words for it: the integrating deliverable, with the shell's words tests |
| **The turns are kept in `derived/`** (`derived/turns.json`, as the shell keeps `derived/peaks.json`): anonymous turns of the track, with the engine, the model, the hint and the track's length they were made from. A step run again after a kill, or a « Refaire » with the same engine, model and hint, reads them back instead of computing them; another engine, model or hint computes them and replaces the file, written beside and then renamed, so a kill
never leaves half a file to read back. That keeps D93 whatever the clustering does; turns are times and labels, not embeddings (#1230 holds) | A module test that the same track gives the same turns N times: a criterion of the integrating deliverable, not of this record |
| **The alignment, written once** in `transcription`: a segment of track `remote` takes the label of the turn that covers it most; none covering it, `null`. Labels renumbered `1`, `2`… in order of first speech, never starting with `#` | Splitting a segment across two turns by word times: not done; a segment is one voice |
| **When**: the call's text is written live, as today, its segments with `voice: null`; nothing of the text waits for the voices. Once the call's track is whole (the session stopped), the step asks for the turns, then adds **one line** `{"type": "voices", "track": "remote", "told": [{"start": …, "voice": "1"}, …]}` after the track's last `covered` and before `complete`: each entry names a segment of that track by its `start` (a segment is known by `speaker` and `start`, the contract) and the voice told. A segment not named keeps `voice: null`. A « Refaire » (D189, a new version) writes its segments and its own `voices` line the same way | Live diarization during a call: out (PDR-0011) |
| **The step knows its own line**: on a resume it reads a `voices` line as it reads `covered` and `complete` (today it skips every other type, `modules/transcription/src/lib.rs:203-205`), so a step killed between `voices` and `complete` writes `complete` alone on its rerun, never a second `voices` (D93) | — |
| **Reading it**: a reader applies a `voices` line over the segments it names, unless a segment carries `given` — a person's voice always wins, and the shell sets `given` only after `complete`, so the two never race. The file only grows: a live reader stays right, and the producer never meets a rewrite of the shell's | Each reader's code that draws voices (export, the minutes): the integrating deliverable. The shell reads `voices` in the same deliverable as the first producer that writes it, or before: until then it counts the line as unreadable and the page says so (below) |
| **`me` is never diarized**: its segments keep `voice: null` | A shared room microphone: later |
| **A transcription service that tells voices** declares it beside its name; its segments come with their label and the step asks no `Diarizer` | Which services: their deliverable, each with its host agreed (ADR-0013) |
| **The local engine's model is configuration**: a list `voices` in `modules/shell/registry/models.json`, each entry the segmentation file, the embedding file (address, bytes, sha256, as ADR-0010's), its clustering threshold, and the hint under which it met a spike's threshold (#129). Another model is an entry, not code | The native binding to sherpa-onnx (its C API, or a Rust crate over it), and the segmentation file's licence: checked at integration, as ADR-0003 did for whisper.cpp |
| **The first entry**: sherpa-onnx's pyannote segmentation 3.0 export (D187, D191) and 3D-Speaker CAM++ zh_en common advanced, threshold 0.5, met with `exact` only (D191). « Auto » runs it only with the number the person gave; without it, the step writes no `voices` line, every segment keeps `voice: null`, and the meeting's page offers to give the number (PDR-0011, decision 2 as amended; without the number, Simsamu 39.6 % and 5 voices exact of 61, against 15.3 % and 61 of 61) | A model that meets the threshold without a hint: a later spike, then an entry |
| **A segment with no voice**: a `remote` segment that no turn covers keeps `voice: null` and is shown with no label, as « Les autres » today. The integrating deliverable's criterion reads « each line of the call's track that a turn covers bears Voix n » (PDR-0011's criterion, as amended) | — |
| **No embedding leaves memory**: the interface has no method that returns one, and nothing under the meeting's folder or Kitokey's data holds one (#1230) | — |
| **Time and cost** go where `transcript/v1` already puts a making's: `made_in` includes the diarization; `cost` adds a service's reported cost when its currency is the transcription's, else is left absent, never converted (the contract: « never an estimate ») | A field of its own for the diarization's cost: a contract change, if a person ever needs it |
| **Contract: an additive extension of `transcript/v1`, its pull request under `contracts/` first**, before the integration: the `voices` line, its rule above, and the reading rule. Additive because every reader of today skips or keeps a line of an unknown type (below), and the schema already says so (`contracts/transcript/v1/line.schema.json:200`, « A line of a type this version does not name: a reader skips it »). `voice` and `given` read as they are; `session-audio/v3` unchanged | The comparator's verdict on that pull request (`contracts/scripts/compat.py`, not read for this record) |

**Every reader of `transcript.jsonl` today, against a line of an unknown type** (read in the code at main bef7df48,
production code only, no reader run against such a file):

| Reader | What it does | Where |
|---|---|---|
| The step itself, resuming (D93) | skips it, so it would write its own `voices` line again after a kill: it must know it (above) | `modules/transcription/src/lib.rs:203-205` |
| The meeting's page, search, the shell's other reads (`meeting::transcript`) | skips it, but counts it as unread, and the page shows « 1 ligne(s) illisible(s) ignorée(s). »: the shell must read `voices` before or with the first producer (above) | `modules/shell/src/meeting.rs:136`, `modules/shell/ui/window.js:4169`, `modules/shell/src/words.rs:3093` |
| A voice given, a correction (the shell's two rewrites) | keeps it byte for byte | `modules/shell/src/voices.rs:79`, `correction.rs:41-70` |
| The minutes | skips every line but `segment` | `modules/summary/src/lib.rs:60-62` |
| Export | skips it | `modules/export/src/lib.rs:178` |
| The bench (`counts.py`, `real.py`), `where_it_ran.py` | reads `segment` and the first and last lines only | `modules/platform/bench/counts.py:217,232`, `real.py:186-187`, `modules/transcription/scripts/where_it_ran.py:75` |

None refuses the file, and the two that would misbehave are the producer and the shell, which this record makes
read the line first. So a line is added rather than the file replaced once before `complete`: that would have been
a contract change too, and one against the « only grows » rule that live readers and D93 rely on.

No deviation from the convention: the turns, the hints and the local pipeline are the field's; the alignment is the
product's own, and the convention leaves it to the product.

---

## Success criterion

> We will consider this was the right call if **a second diarization engine (a service, or a second local model)
> is added with no change to the step, the alignment or `transcript/v1` — a registry entry or one type behind
> `Diarizer` — and the contract's comparator stays green on every transcript a diarizing making writes** before
> **2027-03-31**.

How it is observed: the diff of the pull request that adds the second engine; the contract's tests.

What we do if it is not: supersede — the interface is wrong where that diff had to change it; a new ADR replaces
this one.

---

## Consequences

**Positive:** one place aligns voices; every engine, local or online, answers one question; a model is a list
entry signed with the rest (ADR-0010).

**Negative and accepted debt:** diarization waits for the whole call's track, so a meeting's voices appear after
the call, not during it; the processor's time adds to the transcription's, 4.7 % of the length for the first entry
as D191 measured it on 8 threads, to be measured again at integration on a buyer's processor. The first local model separates well
only with the number of voices given; without it, « Auto » writes no voice, and a person who wants voices gives
the number and makes it again. `derived/turns.json`
is one more file in a meeting's folder, deleted with it.

**Impacts on other modules or contracts:** `shell` passes the chosen engine and the hint to `transcription` as it
passes the transcription engine, and reads the new list of the registry. `transcript/v1` gains the `voices` line,
an additive extension delivered in its own pull request under `contracts/` before the integration: `voice` stays `null`
wherever no engine separates, and today's transcripts read as before.

**Context files this changes:** none — `modules/transcription/AGENTS.md` gains the `Diarizer` sentence in the
integrating deliverable, with the code.

**Rule to automate:** the transcription module's tests hold that a step killed after the turns were kept, or
between its `voices` line and `complete`, and run again writes the same transcript byte for byte (D93), that no file the step writes contains an embedding
(#1230), and that a segment of track `local` never carries a voice; the registry's tests refuse a `voices` entry
without sha256 or hint, as they do for `whisper` (ADR-0010).

---

## Rejected alternatives

- **Inside each transcription engine** (Option 1): Whisper has no French diarization, and the alignment would be
  written once per engine.
- **A module of its own** (Option 2): a contract for one consumer, `transcription`, which owns `voice` anyway.
- **pyannote in Python**: the reference, but a Python runtime in the package, which ADR-0003 already refused for
  transcription; sherpa-onnx runs the same three parts as ONNX files.
- **An online diarization service as the default**: refused by PDR-0011 (nothing leaves unless chosen); measuring
  one was dropped on the decider's word of 2026-12-14 (#1663).
