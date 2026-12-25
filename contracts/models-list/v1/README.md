# models-list — version 1

The list of the models Kitokey offers (ADR-0010), as another module reads it: which names a model may
have. The shell provides it, one public file; the site's relay of the technical error reports reads it
(D266), to let through no other name.

```mermaid
flowchart LR
    S["shell<br/>the list, signed by the decider"]:::producer --> F["models.json<br/>on main, public"]:::file
    A["address.json<br/>where it is"]:::file --> C["a consumer<br/>the models' names"]:::consumer
    F --> C

    classDef producer fill:#065f46,color:#fff
    classDef consumer fill:#1e3a8a,color:#fff
    classDef file fill:#374151,color:#fff
```

**Legend** — green: the producer · grey: files · blue: who reads them.

**For a machine**: [`models.schema.json`](./models.schema.json) says what the file is — and is what the
project's comparator judges a change to this version by (ADR-0005) —, and [`address.json`](./address.json)
says where it is, in its one field, `address`: written there, and copied by no consumer.

## What it carries

UTF-8, one JSON object.

| Field | What |
|---|---|
| `version` | `1` |
| `whisper` | The transcription models: each one's `address` |
| `llm` | The minutes models run on this computer: each one's `address` |
| `voices` | What tells the voices apart: the `address` of its `segmentation` and of its `embedding` |
| `services` | By a service's name, its minutes models: each one's `id`, as the service names it |

- **A model of this computer is named by its file**: the last segment of its `address`. A service's is
  named by its `id`.
- **Every `address` and every `id` of the list is at one of these places.**
- **It is public**: read with no key, at any time, by anyone.
- **Its signature is beside it**: the same address followed by `.minisig`, made with minisign by the
  decider's key (ADR-0010, decision 7). A consumer that fetches what the list names, or runs it, verifies
  it first; one that only compares names may do without, and says so.
- **It changes on `main`, between two releases too**: a model enters it or leaves it. A consumer reads it
  again, and keeps what it last read when the list does not answer.
- **Additions only**: a field may be added anywhere; none of these is removed, renamed or given another
  meaning in this version. A consumer never fails on a field it does not know: it skips it. The list's
  other fields — sizes, fingerprints, what a model is good for — are the shell's own, and promised to nobody.

## Example

Valid — [`examples/models.json`](./examples/models.json):

```json
{"version": 1, "whisper": [{"address": "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q8_0.bin"}], "llm": [{"address": "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/resolve/main/gemma-4-12b-it-qat-q4_0.gguf"}], "voices": [{"segmentation": {"address": "https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/resolve/main/model.onnx"}, "embedding": {"address": "https://huggingface.co/csukuangfj/speaker-embedding-models/resolve/main/embedding.onnx"}}], "services": {"OpenRouter": [{"id": "openai/gpt-6.2-sol"}], "Mistral": [{"id": "mistral-large-4-0"}]}}
```

To refuse: a file that is no object, or of another `version`; one of the five fields missing; an `address`
that is not `https`, or names no file; an `id` that is empty or holds a line break.
