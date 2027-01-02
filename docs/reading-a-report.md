# Reading an error report, and the log beside it

```mermaid
flowchart TB
    R["A report on the server"]:::in --> C{"Its code"}:::ask
    C -->|"told · sound.shorter"| W["A result that is wrong:<br/>read the reasons, the step<br/>and each step's model"]:::read
    C -->|"fault.* · killed.memory<br/>program.frozen · window.frozen"| F["The program fell or froze:<br/>read the end, the place<br/>and the card"]:::read
    C -->|"any other"| S["A step said its failure:<br/>read the program, the place<br/>and the model"]:::read
    W --> Q{"Is the cause<br/>in the code?"}:::ask
    F --> Q
    S --> Q
    Q -->|yes| T["A test that fails<br/>the same way, then<br/>the correction"]:::act
    Q -->|no| L["Ask the person for the log<br/>of that day, if they<br/>can be reached"]:::act
    classDef in fill:#1e3a8a,color:#fff
    classDef ask fill:#374151,color:#fff
    classDef read fill:#065f46,color:#fff
    classDef act fill:#7c2d12,color:#fff
```

**Legend** — blue: what arrives · grey: what you ask yourself · green: what to read first · brown: what to do next.

A report never says who sent it, nor anything of a meeting. Most of the time nobody can be asked: it has to be read alone.

## The report

| Field | What it tells | What it does not |
|---|---|---|
| The code (`exception.type`) | What failed. The list, and whose failure each is: [`codes.rs`](../modules/shell/src/errors/codes.rs) | `step.failed`: the program named no code, so the program and the end are all there is |
| The end (`exception.value`) | The program's exit status, its signal, or the system's error number | Why: an `exit 1` is the program's own, whatever the reason |
| `program` | Which of Kitokey's programs; `kitokey` is the window's | The step, when one program does several |
| The place (`filename`) | The file and line, in the release's source: read that tag, never `main` | For a command that failed, where it was told, not where it began |
| `model` | The model that ran, if it is in the signed list | Without it: no model, or one that is not in the list |
| `card`, `driver` | The graphics card, only beside a program that computes on it | Their absence does not say that the processor was used |
| `count` | How many times this computer had seen it when it was sent | How many people: that is the number of events in the group |
| `timestamp` | When it was last seen, in universal time | When it was sent, which may be days later |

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

1. Find the day and the minute. The report's time is universal, as the log's is.
2. In the shell's file, find `shell.error_reported` with the report's code.
3. When that line has a making's id, `span.trace`, search for it in every file of that day: a recording, a transcript or
   minutes has one id through all its programs. Without one, read the lines just before, and the program's own file at that minute.
4. Read upwards from the failure: the first `WARN` or `ERROR` is nearer the cause than the last.

## Before correcting

- One report is a fact, its cause an assumption: write which is which in the issue.
- A log was sent to one person: never copy it in the repository, nor in an issue. Quote the one line that proves the cause.
