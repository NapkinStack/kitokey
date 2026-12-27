# summary

Writes the minutes of a transcript.

- **Owner**: NapkinStack/maintainers
- **Criticality**: standard
- **Manifest**: [MANIFEST.yaml](./MANIFEST.yaml)

```mermaid
flowchart LR
    T["transcript.jsonl<br/>context.txt<br/>speakers.json<br/>voices.json"]:::file --> P["kitokey-summary<br/>a program, no window"]:::mod
    P -->|"one request, several for a long meeting on an engine"| V["The provider the user configured:<br/>a model on the machine, or online"]:::ext
    V --> P
    P -->|"minutes/v4, whole or not at all"| M["minutes.md"]:::file
    P -.->|"sending · written"| W["Whoever started it"]:::user

    classDef file fill:#1e3a8a,color:#fff
    classDef mod fill:#065f46,color:#fff
    classDef ext fill:#374151,color:#fff
    classDef user fill:#92400e,color:#fff
```

**Legend** — blue: files of the session's folder · green: this module · grey: the only host
it contacts · orange: who reads its events, one JSON object per line.

```bash
# The example: an online provider and a large model — the one that kept every action of the
# meeting it was tried on (cycle 01, D5). The key is read from the environment, written nowhere.
kitokey-summary <session-folder> --provider https://openrouter.ai/api/v1 --model anthropic/claude-sonnet-5.5

# A model on the machine: nothing leaves it — and, on a laptop, fewer of the actions.
kitokey-summary <session-folder> --provider http://localhost:11434/v1 --model mistral

# In a structure (D111): the sections of a kind of meeting, minutes/v5 — general, one_to_one,
# stand_up, client_call, interview, project_review. Without --structure, minutes/v4 as above.
kitokey-summary <session-folder> --provider http://localhost:11434/v1 --model mistral --structure stand_up

# In a format a person made (D129): a JSON file as summarising/v1's format.schema.json says — its
# structure, one to six sections each an id and what goes in it, the one holding the actions; minutes/v5.
kitokey-summary <session-folder> --provider http://localhost:11434/v1 --model mistral --format format.json

# Whether a model answers, before any meeting: one sentence of the program's own is sent,
# `sending` then `answered` said, or why not in one sentence. What the settings' Tester runs.
kitokey-summary --test --provider http://localhost:11434/v1 --model mistral

# A name for each voice nobody named, with the line it was read in (D253): asked of this computer alone,
# `sending` then `proposed` said, nothing written.
kitokey-summary --names <session-folder> --provider http://localhost:11434/v1 --model mistral

# Its version, the package's (D78): nothing else is done.
kitokey-summary --version
```

| Tried on one meeting, with its context | Of seven actions agreed: missing | Time |
|---|---|---|
| The large model of the example | 0 | 15 s |
| A fast online model | 2 to 3 | 3 s |
| A 7B model on a laptop's processor | 4 | minutes |

**The transcript is read through its errors.** The model is told the transcript comes from a
speech recogniser and names its errors: a word heard as another, a name or a figure misheard,
a sentence written twice, the remote side written again as an echo, a reply missing. Where the
rest of the meeting makes what was meant certain, it writes that. Where a name, a figure, a
date or an owner stays uncertain, it writes it as heard and says so. A task said as "I" gets
its owner only when the meeting names them, otherwise "probably" someone, or nobody: the
minutes are less often wrong about who, and less often sure. The price, too:
a stray word can make a fact said clearly read as uncertain — "c'est nantes" misheard beside
"je garde celui de Paris" made the kept server "Paris or Nantes". The transcript itself is
never changed.

**Attach a context** — `context.txt` in the session's folder, a few lines: who was there, on
which side — in the room or remote — and who is only talked about. Without it, a person the
meeting talks about was written as the owner of an action.

**Speakers named** — `speakers.json`, written by the shell when the user names a meeting's two sides
or its voices (#1205): each line of the request says its voice's name, else its side's, beside the
transcript's word, `others (Hugo)`, and one rule says it is the name to write: that side's, or, where a line
takes a voice's, that of whoever says the line. A meeting without a
name on any line sends the request sent before.

**Names proposed** — `--names` (D253): a line's voice is the one a person gave it, else the one `voices.json` tells when
it was made on this transcript, else the transcript's own; minutes do not read `voices.json`. The model is given each line with its number and its voice, and answers
names, each with a voice and a line. The program keeps one only when the voice was asked about, the line is there
and holds the name as whole words, capitals as they are. It cannot tell whose name it is: the line is shown to the
person, who decides. How often a model is right is not measured.

On the bench's meeting, four of the engine's transcripts, three answers each from the model of
the example: told of the errors and given a context, the minutes give the support rota — said
over six turns — right 12 times in 12, against 5 in 12 without either, and no task to the wrong
person without doubt, against four. Which of the two does the most is not measured apart. What
no request recovers is the owner of a task said as "I": each track holds two people (cycle 02,
D16).

Ollama's OpenAI route keeps 4096 tokens and drops the rest in silence, the request's rules first:
a meeting of 45 minutes did not fit (measured on `qwen3:8b`, 2026-10-31). So an address of that
form, without a key, whose host answers `GET /api/version` as Ollama does, is asked on Ollama's
own `/api/chat`, with a window sized to the request and an answer of at most 16 384 tokens. A thinking
model's thinking counts in its answer: at 4096 tokens it filled the answer on long meetings, and
16 384 held every run (#1083, measured on `qwen3:8b`, 2026-11-21). Ollama also cuts a request
longer than its window without a word; it says how many tokens it read. Fewer than one for six
bytes of the request, or exactly what its cut keeps (Ollama 0.40.16 keeps
`num_ctx - (num_ctx - 4) / 2`), is refused as a meeting left partly out.

Ollama also computes some models online, for a request sent to this computer's own address
([docs.ollama.com/cloud](https://docs.ollama.com/cloud)). At such an address, key or not, it is asked `POST /api/show` before
anything is sent, and a model it does not say is here is refused: one that names `remote_model` or `remote_host`, or whose
file has no format. Ollama 0.40.25 gives neither field for an online model it was never asked to install, and
`gguf` for one on this computer (read 2026-12-24). A server that does not say it is Ollama is asked as before.

An engine is waited for as long as it works, whatever the computer: the minutes are asked in
pieces, and it is given up only when 600 s bring nothing and it no longer answers `GET /models`
either. Kitokey's own sends a comment every 30 s while it reads (llama.cpp b12774,
`--sse-ping-interval`); Ollama says nothing until it has read. An online service has 600 s to
answer, and `--test` 60 s.

A key, when the provider wants one, is read from `KITOKEY_PROVIDER_KEY` and written nowhere.
Whatever fails — no network, a refused key, no credit left with the provider, an unknown
model, an answer cut short or that is not minutes — the reason is one sentence on the error
stream, the transcript is untouched and the minutes that were there are still there. An answer
that is not minutes is asked for once more first, the same request: with `qwen3:8b` on this
laptop, one answer in eleven had another form (#366).

An engine — Ollama, llama.cpp's server, Kitokey's own: one at an address of this computer, key or
not (Kitokey starts its own with one, D220, #1801), or one asked with no key on the person's
network — is asked the minutes in their
sections' shape, a JSON schema of the meeting's title and of each section of its structure
(`general`'s without one), their title and content: Ollama's `format` on its own route,
`response_format` on OpenAI's form (D141, #1221: `qwen3:8b` answered a long meeting without its
`##` sections: 5 answers refused of 6, 2026-11-25). Its JSON is written as the same Markdown, and judged as any answer;
an engine that ignores the schema and answers in sections is still read; a thought left before
the answer (`<think>…</think>`) is set aside. The schema's keys go in the minutes' order, the title
first: the engine writes them in that order (llama.cpp's `common/json-schema-to-grammar.cpp`,
`_build_object_rule`, read 2026-12-04). Such an engine may answer 4096 tokens, its thinking counted,
and a cut answer is asked for again, in smaller parts where the meeting can be divided, else once more, then said: on the iGPU, `qwen3:8b` looped in one section
to 16 384 tokens, 45 min each, where llama.cpp's server wrote the minutes in 1 328 and 1 467
(2026-11-26, 2026-12-04). A model named `qwen3`, and not a later one (`qwen3.5`, D243), is asked as Qwen asks of it in thinking mode —
temperature 0.6, top_p 0.95, top_k 20, min_p 0 — with a `presence_penalty` of 1.5 against endless
repetitions ([Qwen3-8B](https://huggingface.co/Qwen/Qwen3-8B), *Best Practices*, read 2026-12-04:
« between 0 and 2 »; the value is D141's assumption, and the page warns of a language mixed in).
Any other model keeps its engine's settings. Such an engine is also asked in words for that JSON:
the request's rules and meeting stay, its Markdown form is replaced by the schema given as text,
each content in Markdown, one action a line, the transcript never copied — as Ollama advises
([structured outputs](https://docs.ollama.com/capabilities/structured-outputs), read 2026-12-05:
« pass the JSON schema as a string in the prompt »; [ollama#18567](https://github.com/ollama/ollama/issues/18567),
2026-09-21). Without it, 2 answers of 12 copied the transcript into the actions until cut (S5 at
36f8f4a2, 2026-12-05); the decider agreed to this change of the request (2026-12-05). An online
service, reached with a key, is asked as before.
**A long meeting is asked in parts** (#1437), by an engine alone, whose answer is bounded: from 30 minutes, in
v4's sections or `general`'s, it is cut in the fewest parts under 30 minutes, of equal time, each line in the
part it starts in, so that one may end a line later; a silence counts for a minute at most, and adds no part.
Such a part is divided again so that it holds 6 144 bytes of the meeting at most (D276): half of the 4 096 tokens an
answer may have, at three bytes a token, so that even every line copied out fits, the other half left to the
thinking. The number is the answer's, no model's. An answer cut all the same is not asked again as it was: its lines
are asked in parts of that size, then of half, then of a quarter — a meeting under 30 minutes too. A part of a
quarter, one line alone or another structure is asked once more, then the cut is said.
Each part is asked its minutes as any meeting is, then the summaries are asked as one, two neighbours at a time.
The parts list their tasks, what each is about, what to do, who, by when and its time each under its own key, and the
program writes the line: a model that puts a person where the subject goes loses nobody (Qwen3-4B, 2026-12-26: 74 tasks
without who does them), and a key left empty stays so. The minutes keep that title and that summary, the actions of one
subject together where it was first said (the same words, whatever their capitals), and in each other section what
each part holds, in order. Nothing is left out but a line said the same twice: a part that says it has no task says
so beside the others'. Asked at once, `qwen3:8b` left out some
nine tasks in ten of a 37-min meeting, or was cut (2026-12-05); in two halves, Qwen3-4B kept a task from three tenths
of it in ten, or copied it into the actions until cut (two runs, 2026-12-26). In parts, the same model kept a task from
nine tenths in ten, none from the eighth, 11 subjects in 12 groups (one run, 2026-12-26; an example, no threshold): a model may still leave a
task of a long meeting out, or give it a wrong time. Each of these requests is asked once more as one
is, and a failure of any writes nothing. `sending` is said once, and counts the parts' requests. Its wording was
tried on two halves, on Qwen3-8B alone. A shorter meeting is asked at once, unless its answer is
cut; another structure, a person's format and an online service are never asked in parts.
`scripts/repro_minutes.py` replays #1221's meeting against an Ollama, outside a sandbox. It fails on an
answer refused (`answer.not_minutes`) or a run without minutes, and counts an answer cut and asked
again, the same or in smaller parts, apart (`answer.cut_retried`); `--recount <log>` gives that verdict again from a
replay's log. It names each tenth of the meeting that assigns a task and has none in the actions, and says whether a
subject's are apart, neither a failure; `--tenths <folder>` says that alone.

What it does is logged — each step and each failure with its detail, never a word of the
meeting, its context or a key (ADR-0007): one JSON line per step in
`$XDG_STATE_HOME/kitokey/logs/summary.<date>.jsonl` (UTC), fourteen days kept and the folder
under 50 MB. `KITOKEY_LOG_DIR`, an absolute path, puts them elsewhere, `KITOKEY_LOG=debug` asks for more, and `KITOKEY_TRACE` is the id of
the making the shell passes, so that its lines and the shell's read together.

## Getting started

The standard verbs — `bootstrap`, `check`, `test`, `run` — are declared in the `commands`
section of the [manifest](./MANIFEST.yaml), for this module's stack. What each one must do:
`.nstack/handbook/09-platform.md` §2.

`release` puts `THIRD-PARTY-NOTICES.html` beside the program, for the package to ship (D102): each
crate the program links, under its licence's text. It is made with cargo-about from `about.toml`,
whose `accepted` list refuses any other licence, GPL among them, and committed; `tests/notices.rs`
is red once it no longer names `Cargo.lock`'s crates, and `about.toml`'s header gives the two
commands that make it again.

## Contracts

- Provided: [`minutes/v4`](../../contracts/minutes/v4/README.md) — written, how long the making took said (D97) —, and [`minutes/v3`](../../contracts/minutes/v3/README.md), [`minutes/v2`](../../contracts/minutes/v2/README.md) and [`minutes/v1`](../../contracts/minutes/v1/README.md) — written before, still read —, `experimental`; [`summarising/v1`](../../contracts/summarising/v1/README.md) — how it is started and what it says, `experimental`
- Consumed: [`transcript/v1`](../../contracts/transcript/v1/README.md); [`voices/v1`](../../contracts/voices/v1/README.md), for the names proposed

## Decisions

See `docs/adr/`.
