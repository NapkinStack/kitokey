# Reading an error report, and the log beside it

```mermaid
flowchart TB
    R["A report on the server"]:::in --> C{"Its code"}:::ask
    C -->|"told · sound.shorter"| W["A result that is wrong:<br/>read the step, the reasons<br/>and the models"]:::read
    C -->|"fault.* · panic · killed.* · gone<br/>page.lost · *.frozen"| F["A program, or the page,<br/>fell or froze: read the end,<br/>the place and the card"]:::read
    C -->|"not_started.*"| N["A program never started:<br/>read what the<br/>system said, its end"]:::read
    C -->|"any other"| S["A step, or the page's script, said<br/>its failure: read the program,<br/>the place and the model"]:::read
    W --> Q{"Is the cause<br/>in the code?"}:::ask
    F --> Q
    N --> Q
    S --> Q
    Q -->|yes| T["A test that fails<br/>the same way, then<br/>the correction"]:::act
    Q -->|no| L["Ask the person for the log<br/>of that day, if they<br/>can be reached"]:::act
    classDef in fill:#1e3a8a,color:#fff
    classDef ask fill:#374151,color:#fff
    classDef read fill:#065f46,color:#fff
    classDef act fill:#7c2d12,color:#fff
```

**Legend** — blue: what arrives · grey: what you ask yourself · green: what to read first · brown: what to do next. `x.*`: every code of that family, `x` alone included.

A report never says who sent it, nor anything of a meeting. Most of the time nobody can be asked: it has to be read alone.

## The report

| Field | What it tells | What it does not |
|---|---|---|
| The code (`exception.type`) | What failed. A failure that leaves Kitokey running: [`codes.rs`](../modules/shell/src/errors/codes.rs), with whose failure it is. A program that fell, was killed or never started: [`errors/mod.rs`](../modules/shell/src/errors/mod.rs). `gone`, Kitokey itself ended without a word: [`running.rs`](../modules/shell/src/errors/running.rs). `told`, a person signalled a result: [`told.rs`](../modules/shell/src/errors/told.rs) | `step.failed`: the program named no code, so the program and the end are all there is |
| The end (`exception.value`) | What the system said: an exit status, a signal, Windows' exception, or the error number of a program not started. For the page: its error's kind (`TypeError`), or its engine and the reason it was lost | Why: an `exit 1` is the program's own, whatever the reason. Often absent: `gone`, `*.frozen`, `told`, `sound.shorter`, a panic of Kitokey itself |
| `program` | Which of Kitokey's programs; `kitokey` is the application itself, its window included | The step, when one program does several. Absent from `told` |
| The place (`filename`) | A file and its line, to read in the tag of the report's release, never in `main`. For a panic, it may be a library's or Rust's own file. For a fault, a module and its offset (`libggml-vulkan.so+0x1f20`) | For a command that failed, where it was told, not where it began |
| `step`, `reasons` | Of a result that is wrong: the step, for `sound.shorter`; what the person ticked, for `told` | Any word of the person: there is none to write |
| `model` | The model that ran, if it is in the signed list | Without it: no model, or one that is not in the list |
| `model_transcript`, `model_voices`, `model_summary` | For `told`: each step's model, under the same rule | |
| `card`, `driver`, `driver_version` | The graphics card, for `kitokey-transcription` and `kitokey-llm`, when the program was stopped: a fault, a panic, a kill | A program that says its failure and leaves names no card: their absence does not say that the processor was used |
| `release`, `os`, `memory_gb` | Kitokey's version, the system and its version, the computer's memory | The graphics card's own memory |
| `count` | How many times this computer had seen it when it was sent | How many people: that is the number of events in the group |
| `timestamp` | When it was last seen, in universal time. **For a fault of `kitokey` itself, or `gone`: when Kitokey was next started.** It fell before, perhaps on another day | When it was sent, which may be days later |

The fields are a closed list ([PDR-0014](pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md),
decision 4). The relay drops a value it does not recognise, so a missing field may have been written by Kitokey: the forms
it takes are in [`reports.js`](../modules/site/functions/reports.js) ([ADR-0027](adr/0027-technical-error-reports-in-sentry-s-format-passed-on-by-a-relay-on-kitokey-com.md)).

**A report is not always a failure the person saw.** Kitokey's engine, `kitokey-llm`, starts again without the graphics card
when its first start fails. `engine.not_ready` alone: the first start failed, and the engine was ready on the processor.
With `engine.not_ready_on_processor`: both starts failed, and the person was told. Versions up to 1.3.1 say `step.failed` for
either, and do not tell them apart.

## The log

It stays on the computer; the person sends it if they choose to. One file a day for each program, one JSON object a line,
fourteen days kept ([ADR-0007](adr/0007-each-program-logs-what-it-does-never-what-was-said.md)). Where it is on each system:
`folder` in [`log.rs`](../modules/shell/src/log.rs).

1. Find the day and the minute. The report's time is universal, as the log's is. For a fault of `kitokey` itself, or `gone`,
   that minute is the next start: what matters is the end of the run before it, perhaps in an earlier day's file.
2. In the shell's file, find `shell.error_reported` with the report's code. A `told` report writes none: look for the making
   of the meeting the person speaks of.
3. Read that line's `span.name`. When it is `making`, search for its `span.trace` in every file of that day: the shell gives
   that id to the programs of a recording, a transcript or minutes. When it is `run`, the id is that start of the
   application's alone; many lines have no `span` at all. Then, or when the search finds the shell's file alone, read the lines
   just before, and the program's own file, if it has one, at that minute.
4. Read upwards from the failure: the first `WARN` or `ERROR` is nearer the cause than the last.

## Before correcting

- One report is a fact, its cause an assumption: write which is which in the issue.
- A log was sent to one person: never copy it in the repository, nor in an issue. Quote the one line that proves the cause.
