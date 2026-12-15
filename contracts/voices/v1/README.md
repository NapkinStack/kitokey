# voices — version 1

The voices a step told apart on a meeting's call track, after its transcript is complete: for each
segment of `remote` whose voice was told, its voice (ADR-0023). It sits beside `transcript.jsonl`,
never inside it: the transcript is written live and never waits for the voices.

```mermaid
flowchart LR
    S["shell<br/>the number a person gave"]:::producer -->|"before the transcript is complete:<br/>the hint alone"| V["voices.json"]:::file
    R["others.wav, whole<br/>transcript.jsonl, complete"]:::file --> P["transcription<br/>the voices step"]:::producer
    P -->|"replaced whole"| V
    V --> W["shell<br/>a segment's voice on the page"]:::consumer

    classDef producer fill:#065f46,color:#fff
    classDef consumer fill:#1e3a8a,color:#fff
    classDef file fill:#374151,color:#fff
```

**Legend** — green: the producers — the shell for a number given early, the voices step once the
transcript is complete · grey: files in the meeting's folder · blue: the consumer.

**For a machine**: [`voices.schema.json`](./voices.schema.json) says what the file is — and is what
the project's comparator judges a change to this version by (ADR-0005). That a segment is known by
its `start` on the transcript whose `made` the file names, and that a label is one voice throughout
the file, numbered in the order the voices first speak, are said here and nowhere else.

## What it carries

`voices.json` in the meeting's folder: UTF-8, one JSON object, written beside then renamed; made
again, it replaces the one before whole.

| Field | When | What |
|---|---|---|
| `contract` | Always | `voices/v1` |
| `hint` | Always | The number of voices the person gave, exact, an integer of at least 1 — or `null` when none was given, for an engine that needs none. No range: an engine that cannot take the number ignores it |
| `aligned_on` | Once made | The transcript the voices were aligned on: its `complete` line's `made` (`transcript/v1`) |
| `engine` and `model` | Once an engine was asked | What told the voices apart, and its models as it names them; both or neither |
| `made` | Once made | When the voices were made, RFC 3339 with its offset |
| `made_in` | Optional | The time the step took, in seconds, as `transcript/v1` says it |
| `cost` and `currency` | Optional | The price a service reported and its ISO 4217 code, both or neither, as `transcript/v1` says them — never an estimate |
| `ran_on` | Optional | Where the engine ran, its own word: `processor`, or the name of the graphics device it took, as `transcript/v1` says it |
| `told` | Once made | Each segment of `remote` whose voice was told: `track`, always `remote`; `start`, the segment's own, in seconds; `voice`, its label |

- **Three states, one file.** A number given before the transcript is complete is kept with its
  `hint` alone, no `told`, no `made`: the step reads it once the transcript is complete, and again
  if Kitokey was quit before. A number of 1 is made at once with an empty `told`, `made` and
  `aligned_on`, and no engine asked. Otherwise the step writes every field it knows. A `told` comes
  with `made` and `aligned_on`, never without.
- **A segment is known by its `start` on `remote`** of the transcript whose `made` is `aligned_on`
  (a segment is known by `speaker` and `start`, `transcript/v1`, and `others` is `remote`). A
  segment absent from `told` has no voice told.
- **A file made on another transcript is not read.** A reader reads a segment's voice in this
  order: a `given` voice in `transcript.jsonl` first, a person's word; then this file, when
  `aligned_on` is the transcript's own `made`; then none. A transcript made again has another
  `made`, and the step runs again on it with the `hint` last given.
- **A label is the producer's: the voice's number, `1`, `2`…, counted in the order the voices first
  speak, the same for one voice throughout the file**, and holds within that file only — an
  engine's or a service's own labels are numbered again so (ADR-0023, the alignment). It never
  starts with `#`: a person's labels do (`transcript/v1`), and the two never meet. Naming a voice
  the producer told writes a person's label on each of its segments in `transcript.jsonl`, never
  here.

## What it never does

- It never names a segment of `local`: `me` is never told apart.
- It never names a person, and holds no `given` voice.
- It never writes or keeps a voice's embedding, nor any measure taken from a voice's sound
  (`transcript/v1`, *What it never does*; GDPR art. 9; EDPB Guidelines 3/2019, §80–82): a voice
  is a label told within one transcript.
- It never changes `transcript.jsonl`.
- A reader never fails on a field it does not know: it skips it.

## Examples

Valid, voices told — [`examples/told.json`](./examples/told.json):

```json
{"contract": "voices/v1", "hint": 2, "aligned_on": "2026-12-15T10:42:07+01:00", "engine": "sherpa-onnx", "model": "pyannote-segmentation-3-0 + 3dspeaker-campplus-zh-en-common-advanced", "made": "2026-12-15T10:43:51+01:00", "made_in": 41.2, "ran_on": "processor", "told": [{"track": "remote", "start": 0.0, "voice": "1"}, {"track": "remote", "start": 3.4, "voice": "2"}, {"track": "remote", "start": 9.1, "voice": "1"}]}
```

Valid, a number of one, no voice told — [`examples/one-voice.json`](./examples/one-voice.json):

```json
{"contract": "voices/v1", "hint": 1, "aligned_on": "2026-12-15T10:42:07+01:00", "made": "2026-12-15T10:42:08+01:00", "told": []}
```

Valid, a number kept before the transcript is complete — [`examples/number-kept.json`](./examples/number-kept.json):

```json
{"contract": "voices/v1", "hint": 3}
```

To refuse: a file that is no object, or not of `voices/v1`; a `hint` that is not an integer of at
least 1 or `null`; a `told` naming a segment of `local`, or a label that is not a number counted
from `1`; a field of one line holding a line break; a `told` beside no `made` or no `aligned_on`.
