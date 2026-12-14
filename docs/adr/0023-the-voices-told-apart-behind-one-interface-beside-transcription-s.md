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
    R["others.wav, whole<br/>+ hint: exact · range · none"]:::file --> D{"One interface:<br/>a track and a hint in,<br/>anonymous turns out"}
    D --> L["On this computer:<br/>segmentation + embedding<br/>+ clustering, files of the registry"]:::chosen
    D -.-> O["A diarization service<br/>reached as ADR-0013 says"]:::later
    L --> A["The alignment, written once:<br/>each segment of the track takes<br/>the turn that covers it most"]:::core
    O -.-> A
    S["A transcription service<br/>that tells voices itself"]:::later -.->|"declares it, fills voice"| T
    A --> T["transcript.jsonl<br/>voice = 1, 2… on track remote"]:::file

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
This record fixes how any engine is held and which model is the first entry; it does not move PDR-0011's rule that
« Auto » separates only where a local engine met that threshold.

## Problem

Where does diarization run, what does an engine answer, and how do its voices reach a transcript's lines, so that a
second engine, local or online, is a configuration and not a rewrite?

## Constraints

- `transcript/v1` unchanged: a producer's voice is a one-line label of its track, never starting with `#`; lines
  are only added until `complete`; only the shell rewrites after it, on a person's word (`given`).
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
| pyannote community-1 / 3.1 | Segmentation 3.0, WeSpeaker ResNet34 embedding, clustering; an « exclusive » output, one speaker at a time, made for aligning with a transcript ([pyannoteAI features](https://docs.pyannote.ai/features.md)) | Turns out, one speaker at a time; hints as exact or range |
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

The step asks a `Diarizer` for turns once the call's track is whole, then writes the track's segments with their
voice. A service that tells voices itself declares it and fills `voice`; the step then asks no `Diarizer`.

### Option 4 — Do nothing

PDR-0011 has no engine.

---

## Decision

**Option 3**: it is the field's convention (turns from a track and a hint) put where `voice` is owned, with the
alignment written once, as ADR-0003 did for the words.

| Fixed here | Left open |
|---|---|
| **The interface**: `Diarizer::voices(track, hint) -> turns` — the call's track whole (`others.wav`, as the step reads it), a hint `exact(n) · range(min, max) · none`; out, turns `{start, end, label}` that never overlap, labels anonymous, plus where it ran (`ran_on`, D185) and a cost when a service reports one | — |
| **A hint an engine cannot take** is ignored and said: the engine answers which of the three it honoured, and the shell says the rest (PDR-0011, decision 4). sherpa-onnx takes `exact` (`num_clusters`), neither `range` nor names | The page's words for it: the integrating deliverable, with the shell's words tests |
| **The alignment, written once** in `transcription`: a segment of track `remote` takes the label of the turn that covers it most; none covering it, `null`. Labels renumbered `1`, `2`… in order of first speech, never starting with `#` | Splitting a segment across two turns by word times: not done; a segment is one voice |
| **When**: once the call's track is whole (the session stopped), before the step writes that track's segments. A making that already wrote segments of `remote` (resumed across a stop) leaves theirs `null`; a « Refaire » (D189, a new version) tells them all | Live diarization during a call: out (PDR-0011) |
| **`me` is never diarized**: its segments keep `voice: null` | A shared room microphone: later |
| **A transcription service that tells voices** declares it beside its name; its segments come with their label and the step asks no `Diarizer` | Which services: their deliverable, each with its host agreed (ADR-0013) |
| **The local engine's model is configuration**: a list `voices` in `modules/shell/registry/models.json`, each entry the segmentation file, the embedding file (address, bytes, sha256, as ADR-0010's), its clustering threshold, and the hint under which it met a spike's threshold (#129). Another model is an entry, not code | The native binding to sherpa-onnx (its C API, or a Rust crate over it), and the segmentation file's licence: checked at integration, as ADR-0003 did for whisper.cpp |
| **The first entry**: sherpa-onnx's pyannote segmentation 3.0 export (D187, D191) and 3D-Speaker CAM++ zh_en common advanced, threshold 0.5, met with `exact` only (D191). « Auto » therefore separates a meeting's voices when the person gave their number, and otherwise says it does not (PDR-0011, decisions 2 and 4) | A model that meets the threshold without a hint: a later spike, then an entry |
| **No embedding leaves memory**: the interface has no method that returns one, and nothing under the meeting's folder or Kitokey's data holds one (#1230) | — |
| **Time and cost** go where `transcript/v1` already puts a making's: `made_in` includes the diarization; `cost` adds a service's reported cost when its currency is the transcription's, else is left absent, never converted (the contract: « never an estimate ») | A field of its own for the diarization's cost: a contract change, if a person ever needs it |
| **`transcript/v1` and `session-audio/v3` unchanged**: `voice` and `given` read as they are | — |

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
only with the number of voices given; without it, « Auto » leaves « Les autres » as today.

**Impacts on other modules or contracts:** `shell` passes the chosen engine and the hint to `transcription` as it
passes the transcription engine, and reads the new list of the registry. No contract changes: `voice` stays `null`
wherever no engine separates, and today's transcripts read as before.

**Context files this changes:** none — `modules/transcription/AGENTS.md` gains the `Diarizer` sentence in the
integrating deliverable, with the code.

**Rule to automate:** the transcription module's tests hold that no file the step writes contains an embedding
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
