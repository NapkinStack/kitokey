# ADR-0023 — The voices told apart behind one interface, beside transcription's

> The framework's words: `.nstack/handbook/glossary.md`. *Diarization*: telling apart the voices of one track,
> « who speaks when », without knowing who they are. *DER*: the diarization error rate, the share of the time
> attributed to the wrong voice, missed or invented.

- **Status**: Accepted — by the decider's approval of #1671, 2026-12-14. Written for D190 (cycle 17) on [PDR-0011](../pdr/0011-diarization-is-an-engine-the-person-chooses-like-the-others.md).
  The decider's approval of the pull request that carries it accepts it, the forge recording its day.
- **Date**: 2026-12-14
- **Amended, 2026-12-22**: the row *A transcription service that tells voices*, decided by the decider in their
  conversation with the coordinator: the online engine is any service that answers transcription's route with voices, not
  one diarization provider (cycle 19's D240, which replaces D238's pyannoteAI). The interface, the alignment and
  `voices/v1` do not change. The row *When it runs* follows it for a service (framer, to confirm).
- **Amended, 2026-12-24**: the voices' threshold loses its limit on the processor's time (11 % of the length), in *Constraints*
  and in the *Success criterion*, decided by the decider: the time a team machine takes admits and excludes no model
  ([`rules/always.md`](../project/rules/always.md), 4). What a model must meet is quality and licence: at least 80 % of the
  meetings with the exact number of voices on every set, a median DER of at most 20 % on Simsamu, and a licence the GPL
  accepts. The times D191 measured stay below as what was read that day. The first entry met the threshold with
  and without that limit: no model changes.
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `transcription` (the voices step, its interface, its engines, the alignment); a new contract
  `voices/v1` (`contracts/`); the shell starts the step and reads its file, as it does for transcription (ADR-0013);
  `modules/shell/registry/models.json` gains a list (ADR-0010)
- **Reversibility**: easy for an engine or a model — a configuration behind the interface; costly for the
  interface, the alignment and `voices/v1`, which every engine and reader is written against

---

```mermaid
flowchart LR
    T["transcript.jsonl<br/>written live, complete<br/>— unchanged"]:::file --> V
    R["others.wav, whole"]:::file --> V{"The voices step,<br/>after transcription:<br/>one interface, a hint"}
    H["The number of voices<br/>asked after the stop, never before"]:::person -.-> V
    V --> L["On this computer:<br/>segmentation + embedding<br/>+ clustering, files of the registry"]:::chosen
    V -.-> O["A diarization service<br/>reached as ADR-0013 says"]:::later
    L --> A["The alignment, written once:<br/>each segment takes the turn<br/>that covers it most"]:::core
    O -.-> A
    A --> F["voices.json<br/>(voices/v1), replaced whole<br/>when made again"]:::file
    F --> S["The meeting's page<br/>(export: planned)"]:::reader
    G["given in transcript.jsonl<br/>a person's voice"]:::person --> S

    classDef file fill:#374151,color:#fff
    classDef core fill:#065f46,color:#fff
    classDef chosen fill:#1e3a8a,color:#fff
    classDef later fill:#92400e,color:#fff
    classDef person fill:#7c2d12,color:#fff
    classDef reader fill:#5b21b6,color:#fff
```

**Legend** — grey: the session's files · green: what no engine rewrites · blue: the first engine behind the
interface · orange: what a service adds behind the same interface · red-brown: what a person gives · violet: the
readers. Dotted: not built by this record, or never required.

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
So the voices need the number, and the number is best asked when the person knows it: after the call. That makes
telling voices a step of its own, after transcription, which the number starts again without transcribing again.
PDR-0011 is amended to say so (its *Amended* line, 2026-12-14).

## Problem

Where does diarization run, what does an engine answer, and how do its voices reach a transcript's lines, so that a
second engine, local or online, is a configuration and not a rewrite — and so that the number of voices, given
after the call, costs the diarization alone and not a second transcription?

## Constraints

- `transcript/v1` unchanged: lines are only added while it is made, `complete` is the last line, once
  (`contracts/transcript/v1/README.md:33,41`); after it only the shell rewrites, on a person's word (`given`,
  `:58-63`). Readers rely on `complete` being last (`modules/platform/bench/counts.py:218`,
  `modules/transcription/scripts/where_it_ran.py:75`), and the shell's two rewrites write beside and rename
  (`modules/shell/src/correction.rs`, `voices.rs`): a line appended after `complete` would break the first and be
  lost to the second.
- The call's text is written live and waits for nothing; the minutes wait for no voice.
- D93 (`modules/transcription/AGENTS.md`, *Business invariants*): a step killed anywhere and run again gives what a
  run never stopped gives. A clustering on the processor over several threads does not promise the same turns
  twice: a boundary can move on a float.
- No voice embedding written to disk (#1230). No name sent to an engine (PDR-0011, decision 5).
- A confidential meeting is made on this computer alone (D60). A service is reached only after the person agreed
  to its host, its key from the keyring (ADR-0013).
- ~~The processor's time of the diarization stays within D191's threshold: ≤ 11 % of the meeting's length, read as
  the median of the runs.~~ *(Removed 2026-12-24.)*

---

## Prior art

**Dominant convention of the field:** a pipeline of local segmentation, a speaker embedding per segment and a
clustering, whose output is anonymous turns `{start, end, speaker}` — pyannote's ([community-1's
card](https://huggingface.co/pyannote/speaker-diarization-community-1)), reimplemented in ONNX by sherpa-onnx
([its diarization models](https://k2-fsa.github.io/sherpa/onnx/speaker-diarization/models.html)). The number of
speakers is an optional input, exact or bounded (`num_speakers`, `min_speakers`, `max_speakers`); a hosted service
takes the same hints ([pyannoteAI's features](https://docs.pyannote.ai/features.md)), and some transcription
services return a speaker on each word themselves ([Deepgram](https://developers.deepgram.com/docs/diarization),
[AssemblyAI](https://www.assemblyai.com/docs/speech-to-text/speaker-diarization)). pyannote and the services run it
as a pass of its own over the whole recording, after or beside transcription, never inside it.

| Reference | What it does | What we keep from it |
|---|---|---|
| pyannote community-1 / 3.1 | Segmentation 3.0, WeSpeaker ResNet34 embedding, clustering; an « exclusive » output, one speaker at a time, made for aligning with a transcript ([pyannoteAI features](https://docs.pyannote.ai/features.md)) | A pass of its own; turns out, one speaker at a time; the exact number as a hint — not the range, which sherpa-onnx does not take |
| sherpa-onnx's offline diarization | The same three parts as ONNX files and a number: segmentation, embedding, clustering threshold or `num_clusters`; embeddings in memory only | The local engine: three entries of configuration, no Python |
| 3D-Speaker's diarization recipe | CAM++ zh_en common advanced is its default embedding (`run_audio.sh`), D191's best on French calls | The first entry of the list |
| ADR-0003 (Kitokey) | One interface for transcription; the step written once, knowing no engine | The same shape for the voices, as a step after it |
| ADR-0010 (Kitokey) | The models offered are a list in the repository, each file with its address, size and sha256 | A local diarization model is an entry of that list |
| Deepgram, AssemblyAI | A speaker per word from the transcription service itself | Such a service's voices go to the same file, through the same alignment |

**Why the convention is enough:** it names both the engine's answer (anonymous turns) and its inputs (a track and a
count hint). What it leaves to the product is the alignment with the lines and where the result is kept, written
once here.

---

## Options considered

### Option 1 — Diarization inside each transcription engine

Each engine tells voices its own way. Whisper does not (its `tinydiarize` is English-only and a prototype, D113's
research), so the local engine would have none, and the number given after the call would transcribe again.

### Option 2 — Inside the transcription step, its voices in `transcript.jsonl`

The step asks for turns once the track is whole and writes the voices in the transcript, before `complete` or after
it. Before it, the number given after the call means transcribing again; after it, `transcript/v1`'s « last line »
breaks two readers and races the shell's rewrites (*Constraints*).

### Option 3 — A step of its own after transcription, in `transcription`, writing `voices.json`

One interface, `Diarizer`, beside `Engine`; one alignment; one file per step, as `transcript.jsonl` and
`minutes.md` are. The number given after the call runs this step alone on the audio already recorded.

### Option 4 — Do nothing

PDR-0011 has no engine.

---

## Decision

**Option 3**: the field's convention (turns from a track and a hint, a pass of its own), Kitokey's (one step, one
file), and the only option in which the number asked after the call costs the diarization alone and changes no
contract that exists.

| Fixed here | Left open |
|---|---|
| **A step of its own**, after transcription, in module `transcription` (a second program beside the transcription's, same module): it reads the call's track whole (`others.wav`) and the complete `transcript.jsonl`, and writes `voices.json`. It never writes `transcript.jsonl`, and transcription never waits for it: the text is written live as today, and the minutes do not wait for the voices | The program's name and arguments: the integrating deliverable |
| **The interface**: `Diarizer::voices(track, hint) -> turns` — a hint `exact(n) · none`; out, turns `{start, end, label}` that never overlap, labels anonymous, plus where it ran (`ran_on`, D185) and a cost when a service reports one | — |
| **The hint is an exact number or nothing**, no range: sherpa-onnx takes `num_clusters` and no bounds, and D191 met the threshold only with the exact number. An engine that cannot take the number ignores it and says so: the engine answers whether it honoured it, and the shell says the rest | The page's words for it: the integrating deliverable, with the shell's words tests |
| **When it runs**: with « Auto » and the first entry, once the person gave a number of 2 or more (PDR-0011, decision 4: asked after the stop, never before); a number of 1 writes a `voices.json` that tells no voice, the engine asked nothing. An engine that needs no number (a later entry, a service the person chose) runs right after transcription *(amended 2026-12-22: not a service, which runs once the person gave the number, whether it takes it or not: nothing leaves without that gesture, PDR-0011)*. The number is asked only when the call's track holds at least one segment and the chosen engine takes the number; otherwise nothing is asked. Given again, the number runs the step again on the same audio — never a transcription | Live diarization during a call: out (PDR-0011) |
| **The alignment, written once**: a segment of track `remote` takes the label of the turn that covers it most; none covering it, no voice. Labels renumbered `1`, `2`… in order of first speech, never starting with `#` | Splitting a segment across two turns by word times: not done; a segment is one voice |
| **`voices.json` — the contract `voices/v1`**, new: the transcript it was aligned on (its `complete` line's `made`), the engine, the model, the hint, `ran_on`, `made`, `made_in`, a reported `cost` and `currency` as `transcript/v1` says them, and `told`: each entry a segment of `remote` known by its `start` (a segment is known by `speaker` and `start`, `transcript/v1`) and its voice. Written beside and renamed; made again, it replaces the one before whole. A segment not named has no voice told. **A number given before `complete`** is kept in a `voices.json` with its `hint` and no `told` (allowed by `voices/v1` until the transcript is complete): the step reads it once the transcript is complete, and reads it again if Kitokey was quit before; the shell writes it beside and renamed, and a number given while the step runs stops it and starts it again with that number | The comparator's verdict on the contract's pull request (`contracts/scripts/compat.py`, not read for this record) |
| **Order of reading a segment's voice**: a `given` voice in `transcript.jsonl` (the shell, a person's word, #1244) first; then `voices.json`, when it names the transcript's own `made`; then `null`. A `voices.json` made on another transcript (one made again, D189) is not read, and the step runs again on the new one with the hint last given, its `hint`. **A transcript with no `made`** (made before it was written, `transcript/v1` README:41) has nothing to tie a `voices.json` to: no question is asked for it, and the meeting's « Refaire » offers the number, the transcript made again carrying a `made` (such meetings are old and rare) | — |
| **D113's carry-over keeps working** (#1244): it moves `given` voices from a transcript to the one made again by track and stretch; `voices.json` holds only producer labels, never a `given` one, so making it again never touches a person's voice. Naming a voice the producer told writes a label of the person's own and `given` on each of its segments in `transcript.jsonl`, as the contract says today, the label read from `voices.json` | — |
| **Its readers in this deliverable's line**: the shell (the meeting's page; search reads the voices as the page does); export, planned. The minutes do not read it in the integrating deliverable | Export's and the minutes' use of voices: their own deliverables |
| **The turns are kept in `derived/`** (`derived/turns.json`, as the shell keeps `derived/peaks.json`): anonymous turns of the track, with the engine, the model, the hint and the track's length they were made from, written beside then renamed. The step run again after a kill, or with the same engine, model and hint, reads them back; another computes them and replaces the file. That keeps D93 whatever the clustering does; turns are times and labels, not embeddings (#1230 holds) | A module test that the same track gives the same turns N times: a criterion of the integrating deliverable |
| **`me` is never diarized**: `voices.json` names no segment of `local` | A shared room microphone: later |
| **A transcription service that tells voices**: its labels go through the same alignment into `voices.json`, the `Diarizer` not asked. *(Amended 2026-12-22: it is asked by the voices step, as one type behind `Diarizer`, at ADR-0013's route `/audio/transcriptions`, apart from whatever wrote the transcript; its times and voices are read as turns, its text is ignored and never written)* | Which services: their deliverable, each with its host agreed (ADR-0013) |
| **The local engine's model is configuration**: a list `voices` in `modules/shell/registry/models.json`, each entry the segmentation file, the embedding file (address, bytes, sha256, as ADR-0010's), its clustering threshold, and the hint under which it met a spike's threshold (#129). Another model is an entry, not code | The native binding to sherpa-onnx (its C API, or a Rust crate over it), and the segmentation file's licence: checked at integration, as ADR-0003 did for whisper.cpp |
| **The first entry**: sherpa-onnx's pyannote segmentation 3.0 export (D187, D191) and 3D-Speaker CAM++ zh_en common advanced, threshold 0.5, met with `exact` only (D191). Without a number given, « Auto » runs nothing, writes no `voices.json`, and the meeting's lines keep « Les autres » (without the number: Simsamu 39.6 % and 5 voices exact of 61, against 15.3 % and 61 of 61) | A model that meets the threshold without a hint: a later spike, then an entry |
| **No embedding leaves memory**: the interface has no method that returns one, and nothing under the meeting's folder or Kitokey's data holds one (#1230) | — |
| **`transcript/v1` and `session-audio/v3` unchanged**: `voice` and `given` read as they are; the voices of a producer live in `voices/v1`, delivered in its own pull request under `contracts/` before the integration | — |

Where it shows: the question after the stop, Settings' step and the chain's drawing are PDR-0011's; how the chain
of steps is drawn (steps as joined pills) is the integrating deliverable's, on a board at the next framing.

No deviation from the convention: the turns, the hints, the pass of its own and the local pipeline are the field's;
the alignment and its file are the product's own, and the convention leaves them to the product.

---

## Success criterion

> We will consider this was the right call if **a second diarization engine (a service, or a second local model)
> is added with no change to the step, the alignment, `transcript/v1` or `voices/v1` — a registry entry or one type
> behind `Diarizer` — and a number of voices given after a call of the bench writes its `voices.json`, the transcript
> untouched** before **2027-03-31**. *(Amended 2026-12-24: it also asked for at most 11 % of the call's length on the
> processor.)*

How it is observed: the diff of the pull request that adds the second engine; the contracts' tests; the shell's
e2e on the bench's call (the transcript's bytes before and after).

What we do if it is not: supersede — the interface or the file is wrong where that diff had to change it; a new ADR
replaces this one.

---

## Consequences

**Positive:** one place aligns voices; every engine, local or online, answers one question; the number given after
the call costs the diarization alone, never a transcription; `transcript.jsonl` and its readers are
untouched; a model is a list entry signed with the rest (ADR-0010).

**Negative and accepted debt:** the voices appear after the call, and with the first entry only once the person
answers the number; the processor's time is the step's own, 4.7 % of the length for the first entry as D191
measured it on 8 threads (about 85 s for a call of 30 min), to be measured again at integration on a buyer's
processor. Each number given computes the embeddings again: they are never kept (#1230), so only the turns of a
number already given are read back. A reader of a segment's voice
now reads two files; a `voices.json` and `derived/turns.json` are two more files in a meeting's folder, deleted
with it.

**Impacts on other modules or contracts:** a new contract `voices/v1`, its pull request first; `shell` starts the
voices step as it starts transcription, passes the engine and the number, reads `voices.json` on the meeting's
page, and reads the new list of the registry; export reads it in its own deliverable. No existing contract changes.

**Context files this changes:** none — `modules/transcription/AGENTS.md` gains the voices step's sentences in the
integrating deliverable, with the code.

**Rule to automate:** the transcription module's tests hold that the voices step killed anywhere and run again
writes the same `voices.json` but for `made` (D93), that it never writes `transcript.jsonl` (its bytes equal before
and after), that no file it writes contains an embedding (#1230), and that `voices.json` names no segment of
`local`; `voices/v1`'s comparator holds the file's schema; the shell's tests hold the order of reading (`given`,
then `voices.json` of the same `made`, then `null`); the registry's tests refuse a `voices` entry without sha256 or
hint, as they do for `whisper` (ADR-0010).

---

## Rejected alternatives

- **Inside each transcription engine** (Option 1): Whisper has no French diarization, the alignment would be written
  once per engine, and a number given after the call would transcribe again.
- **The voices in `transcript.jsonl`** (Option 2): before `complete`, the number given after the call transcribes
  again; after it, `complete` stops being the last line (`counts.py:218` refuses the file, `where_it_ran.py:75`
  loses `ran_on`) and the line races the shell's rewrites. Weighed and set aside on lina's reviews of this record
  (#1671).
- **A module of its own**: `transcription` already holds the audio reader, the step's conventions and D93; a module
  boundary would add a contract between two programs that share all of that.
- **pyannote in Python**: the reference, but a Python runtime in the package, which ADR-0003 already refused for
  transcription; sherpa-onnx runs the same three parts as ONNX files.
- **An online diarization service as the default**: refused by PDR-0011 (nothing leaves unless chosen); measuring
  one was dropped on the decider's word of 2026-12-14 (#1663).
