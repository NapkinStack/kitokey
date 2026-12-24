# summarising — version 1

What the program that writes the minutes says while it works, how it is given a key, and how
it is asked whether a model answers: one line of text per event, for whoever started it.

```mermaid
flowchart LR
    S["shell — or a script,<br/>a terminal"]:::consumer -->|"starts: kitokey-summary <session-folder> --provider <address> --model <name> [--structure <name> | --format <file>]"| M["summary"]:::producer
    S -->|"or: kitokey-summary --test --provider <address> --model <name>"| M
    S -->|"or: kitokey-summary --names <session-folder> --provider <address> --model <name>"| M
    S -.->|"its environment: KITOKEY_PROVIDER_KEY, when the provider wants a key; KITOKEY_TRACE, its log's id"| M
    M -->|"its output: one JSON object per line"| S
    M -.->|"its error stream: one sentence, when it fails"| S
    M -->|"sends: the request, to the provider's host"| P["The provider<br/>(OpenAI's protocol)"]:::outside
    M --> F["The session's folder<br/>(minutes)"]:::file

    classDef producer fill:#065f46,color:#fff
    classDef consumer fill:#1e3a8a,color:#fff
    classDef outside fill:#7c2d12,color:#fff
    classDef file fill:#374151,color:#fff
```

**Legend** — green: the producer · blue: whoever started it, the consumer · brown: what it
contacts, off the machine unless the address is on it · grey: what it leaves, described by
`minutes`.

**For a machine**: [`event.schema.json`](./event.schema.json) says what a line of the output
is — and is what the project's comparator judges a change to this version by (ADR-0005). The
order of the events, and what each means, are said here and nowhere else.

## How it is started

- **Minutes**: `kitokey-summary <session-folder> --provider <address> --model <name>`, the
  options in any order. It reads the folder's `transcript.jsonl` (`transcript/v1`), its
  `context.txt` and its `speakers.json` (`session-audio/v3`), when there are, and writes the folder's
  `minutes.md` (`minutes/v4`).
- **Speakers named** (#1205): a segment is said by its speaker's name as `speakers.json` gives it — its voice's,
  else its speaker's —, so the minutes say who does what by name; a speaker without one by the program's own word
  for it. A meeting without `speakers.json` is read as before. `minutes/v4` and `v5` are unchanged: who does an
  action is already their free text.
- **Minutes in a structure** (D111): the same, with `--structure <name>`, one of the six structures
  `minutes/v5` names — `general`, `one_to_one`, `stand_up`, `client_call`, `interview`,
  `project_review`. It then writes `minutes/v5` in that structure. A name it does not know is a
  wrong argument: nothing is written, and the error stream says so. Without `--structure`, it writes
  `minutes/v4` as before, so that a consumer that does not read v5 never receives it.
- **Minutes in a format a person made** (D129): the same, with `--format <file>`, a JSON file as
  `format.schema.json` says — the format's `structure`, its `sections`, each an `id` and its `about`, and
  `actions`, the section that holds the actions, when it has one. It then writes `minutes/v5` in that
  format: its `structure`, its sections in their order, each `about` as the person wrote them, in their
  language, and its `actions`. A format given with `--structure`, a file it cannot read, a file that is not
  the schema's, an `id` twice, or `actions` that names no section is a wrong argument: nothing is written,
  and the error stream says so. The six structures keep their names: a format never takes one.
- **A test**: `kitokey-summary --test --provider <address> --model <name>`, the options in either
  order. It sends one sentence of its own — nothing of a meeting — and writes nothing.
- **Names proposed** (D252): `kitokey-summary --names <session-folder> --provider <address> --model <name>`, the
  options in either order. It reads the folder's `transcript.jsonl`, its `voices.json` (`voices/v1`) and its
  `speakers.json`, when there are, asks who is called what, and answers `proposed`. A line's voice is the one a person
  gave it in `transcript.jsonl`, `null` being a voice they say is not known; else the one `voices.json` tells, when its
  `aligned_on` is the transcript's `made` (`voices/v1`); else the one the transcript's producer wrote, if any
  (`transcript/v1`).
  It writes nothing in the folder: a name is the person's to give (PDR-0011, decision 5). The
  address must be one of this computer: any other is refused as `settings.invalid`, and nothing is sent. A voice whose
  lines already take a name from `speakers.json` — its own, else its side's, `me` or `others` — is not asked about: a
  name the person gave is neither replaced nor questioned. With no voice left to ask about, voices never told
  apart among the reasons, `proposed` is the only line, its `voices` empty, and nothing is sent. A
  transcript that holds no speech is no such case: it is `transcript.no_speech`, as for minutes. A model that fails is
  never told as a meeting that names nobody: an answer cut at its length limit is `answer.cut_short`, one that is not
  in the form asked is `provider.failed`; `proposed` with no name says that the answer was read.
- **The key**, when the provider wants one, is in its environment as `KITOKEY_PROVIDER_KEY`,
  never in its arguments. It is sent to the provider's host and written nowhere: not on the
  output, not on the error stream, not in the minutes.
- **The address** speaks OpenAI's protocol (`…/v1`); it is followed nowhere else — no
  redirection, no proxy named by the environment.

## What it carries

**The output**: UTF-8, one JSON object per line, nothing else. Each has `event`:

| `event` | Other fields | Says |
|---|---|---|
| `sending` | `host`: who receives the request, as the minutes name it — `local` for an address of this machine, else the host's name or address in lower case, without its port; `model`; `characters`: how many the request holds, a whole number | Said **before** anything leaves the machine, once, and first |
| `written` | `file`: the minutes' path | The minutes are whole in the folder. **Last**, minutes only |
| `answered` | `host`; `model` | The model answered the test's sentence. **Last**, a test only |
| `proposed` | `voices`: an object, each voice with a name to propose, keyed as `speakers.json` keys it (`<track>/<voice>`); its value, the `name` and the `line` it was read in, by the `speaker` and the `start` that `transcript/v1` knows a segment by | At most one name a voice, and a voice that nothing names is absent. The program checked that the voice and the line are the transcript's, and that the line holds the name; whose name it is, it did not: « Thank you, Claire » is said to Claire. **Last**, names only — and the only line when there was no voice to ask about |
| `failed` | `code`: the cause, one of the codes below, on one line | The program is ending in failure. **Last**, minutes, a test or names — and the only line when it fails before `sending` |

**Failing**: the program ends in failure with one sentence on its error stream, starting
`kitokey-summary: `, and no `written`, `answered` or `proposed`. When the cause is one a person acts on
differently, the output's last line names it as well: `failed`, with its `code` — the only line
when nothing was sent, as in `{"event": "failed", "code": "settings.invalid"}`. Otherwise no
line names it, and the sentence alone does: wrong arguments, a `context.txt` that cannot be
read, an output that closed, and a provider that sends the key back in its answer.

| `code` | The cause | What a person does |
|---|---|---|
| `provider.unreachable` | The provider could not be reached | Check that it runs, or the network, then try again |
| `provider.too_slow` | The provider did not answer in time | Try again later, or choose a faster model |
| `provider.refused_key` | The provider refused the key (HTTP 401 or 403) | Give the provider's key again |
| `provider.no_credit` | The provider refused for lack of credit (HTTP 402) | Add credit with the provider |
| `provider.too_many` | The provider refused for too many requests, or a quota used up (HTTP 429) | Wait, or check the plan with the provider |
| `provider.down` | The provider answered that it is failing (HTTP 500 to 599), a model too large for this machine's memory among the reasons | Try again later, or choose a smaller model |
| `provider.unknown_model` | The provider does not know this model or this address (HTTP 404) | Choose the model or the address again |
| `provider.redirected` | The provider sent the request elsewhere (HTTP 300, 301, 302, 303, 307 or 308: RFC 9110 §15.4), which is not followed | Check the address, or give the one it sends to |
| `provider.failed` | Any other refusal by the provider (another HTTP status), or an answer it left unreadable, stopped, or empty; for names, an answer that is not in the form asked | Try again later |
| `answer.cut_short` | The model stopped at its length limit: the minutes, or the names, would be incomplete | Choose a model that writes longer answers |
| `answer.not_minutes` | The provider answered, and what it wrote is not minutes (`minutes/v1`) | Try again, or choose another model |
| `transcript.unusable` | The session has no transcript this version reads | Make the transcript again |
| `transcript.no_speech` | The transcript holds no speech: there is nothing to write minutes of | Nothing: check the recording |
| `settings.invalid` | The address, the model's name or the key cannot be used as given; for names, the address is not one of this computer | Correct them where they were chosen |
| `minutes.unwritable` | The minutes could not be written in the session's folder | Free space, or check the folder |

A consumer reads a code this page does not list as no code: a later code is added here, never
a new version for it. Whatever fails, the transcript is untouched
and the minutes that were there are still there — nothing half-written is left behind. Before
`sending`, nothing left the machine.

**Its log**: the program logs what it does ([ADR-0007](../../../docs/adr/0007-each-program-logs-what-it-does-never-what-was-said.md)),
at `info`, under an id of its own, in the user's folder for logs — on Linux
`$XDG_STATE_HOME/kitokey/logs`, or `~/.local/state/kitokey/logs`; on macOS
`~/Library/Logs/Kitokey`; on Windows `%LOCALAPPDATA%\Kitokey\logs`. There it also removes
the day files written more than fourteen days ago, then the oldest until the folder weighs
under 50 MB — every program's day files, nothing else.
Whoever starts it may set, in its environment:

- `KITOKEY_TRACE` — the making's id: ASCII letters, digits and dashes, 64 at most. Any other value
  is replaced by an id of the run's own, without a word;
- `KITOKEY_LOG` — `off`, `error`, `warn`, `info`, `debug` or `trace`, in lower case; a value
  holding `=` is read as a `tracing` filter, for whoever knows them; any other value is `info`. Turned `off`, the log leaves nothing: no file, no day file removed;
- `KITOKEY_LOG_DIR` — an absolute folder; a relative one is ignored. A folder that cannot be
  made or written leaves no log, and changes nothing else.

None is required. None, and no state of the log, changes a line of the output, the error stream
or what the program leaves — with one exception: a run that crosses midnight UTC while the
next day's file cannot be created has the logging library say so once on the error stream.
The log is not what the program leaves. What the log holds is not this
contract: it is read by people, never by a consumer.

## What it never does

- It never prints the key, nor the provider's answer, on its output or its error stream — but the names it proposes,
  each checked against its line; they are on the output alone, never in its log.
- It never prints anything but these lines on its output: a consumer may refuse a line that is
  not one — and must ignore a field or an `event` it does not know, so that a second version
  can add one.
- It never sends without saying `sending` first: what cannot be said first is not sent.

**Open before `stable`**: whether a consumer is told when the provider starts answering — a
long making, minutes on a laptop's processor, says nothing between `sending` and `written`.

## Examples

Valid — minutes made by an online provider:

```text
{"event":"sending","host":"openrouter.ai","model":"anthropic/claude-sonnet-5.5","characters":48210}
{"event":"written","file":"<session-folder>/minutes.md"}
```

Valid — a test of a model on this machine:

```text
{"event":"sending","host":"local","model":"mistral","characters":31}
{"event":"answered","host":"local","model":"mistral"}
```

Valid — a name proposed for a voice of the call, read in a line the person who records said:

```text
{"event":"sending","host":"local","model":"mistral","characters":9120}
{"event":"proposed","voices":{"remote/1":{"name":"Claire","line":{"speaker":"me","start":42.18}}}}
```

Valid — no voice named by anything said:

```text
{"event":"sending","host":"local","model":"mistral","characters":9120}
{"event":"proposed","voices":{}}
```

To refuse: a line that is not a JSON object with an `event`; a name proposed with no line, as in
`{"event": "proposed", "voices": {"remote/1": {"name": "Claire"}}}`.
