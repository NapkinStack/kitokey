# transcription

Turns the audio of a session into a timestamped transcript.

- **Owner**: NapkinStack/maintainers
- **Criticality**: standard
- **Manifest**: [MANIFEST.yaml](./MANIFEST.yaml)

```mermaid
flowchart LR
    A["The session's sound, in either form<br/>session.json · context.txt"]:::file --> P["kitokey-transcription<br/>a program, no window"]:::mod
    P -->|"one span of sound at a time"| E["The engine:<br/>Whisper, on this machine"]:::ext
    E -->|"segments"| P
    P -->|"transcript/v1, a file that only grows"| T["transcript.jsonl"]:::file
    P -.->|"hearing · written"| W["Whoever started it"]:::user

    classDef file fill:#1e3a8a,color:#fff
    classDef mod fill:#065f46,color:#fff
    classDef ext fill:#374151,color:#fff
    classDef user fill:#92400e,color:#fff
```

**Legend** — blue: files of the session's folder · green: this module · grey: what hears,
behind one interface (ADR-0003) · orange: who reads its events, one JSON object per line.
Nothing leaves the machine unless a service is named: with `--provider`, each span is sent to that address (D43, below), the shell having asked the user to agree to the host first. On a Mac, `kitokey-speech install` has macOS fetch Apple's model of a language — run on the user's word only.

```bash
# The model is a Whisper model in whisper.cpp's format, already on the machine: nothing is fetched.
kitokey-transcription <session-folder> --model ggml-large-v3-turbo-q8_0.bin --language fr
```

**On a Mac with macOS 26**, Apple's SpeechAnalyzer can hear instead of Whisper, when asked, on the Mac (D42,
[ADR-0012](../../docs/adr/0012-on-macos-speechanalyzer-hears-through-a-program-of-its-own.md)):
the step is the same; each span goes to `kitokey-speech`, a Swift program of this module's
(`speech/`), built beside the program by the release on a Mac. It hears the language asked, French
or English, with Apple's model of it, which macOS fetches from Apple on the user's word:

```bash
kitokey-speech status fr-FR                       # available, supported, installed
kitokey-speech install fr-FR                      # Apple's model, fetched by macOS
kitokey-transcription <session-folder> --engine speechanalyzer --language fr
```

**A service the user names** (D43, [ADR-0013](../../docs/adr/0013-a-transcription-service-the-user-names-heard-as-the-minutes-are-written.md)):
each span goes to OpenAI's `/audio/transcriptions` at the address given, its times asked
(`verbose_json`, its `timestamp_granularities[]` the segments and the words), the context the user attached as `prompt`; a service that gives no times is
refused, never timed by guess. Mistral's own service is asked by the fields its pages name:
`timestamp_granularities=segment`, and the context as one entry of `context_bias`. A request
refused (HTTP 400, or another 4xx with no cause of its own) is said in the service's words, unless they repeat the key or
the context. The key, when it wants one, is read from `KITOKEY_PROVIDER_KEY`. When a service fails a test or a
meeting's transcript, the output's last line gives the cause's `code`, where
[`transcript/v1`](../../contracts/transcript/v1/README.md) names one.

```bash
kitokey-transcription <session-folder> --provider https://api.groq.com/openai/v1 --model whisper-large-v3 --language fr
kitokey-transcription --test --provider http://localhost:8000/v1 --model whisper-1   # a sound of its own
```

`kitokey-transcription --version` prints its version, the package's (D78), and does nothing else.

| Tried on a public meeting of five minutes, four speakers, in French | Words that differ from a person's transcript | Time |
|---|---|---|
| Built with `--features vulkan`, on a laptop's graphics card | 26.8 % | 34 to 38 s |
| Built without, on its processor | 26.0 % | 230 s |

**Stopped at any moment, it is run again** and goes on from where it was: what the transcript
covers is not heard twice. A recording still going on is heard up to here; its transcript
gets its last line once the session's record says `stopped`.

**On loudspeakers, the echo is taken out** of what the engine hears of the microphone — never
out of the recording. WebRTC's canceller, fed what the loudspeakers played, takes the remote
voices out of the local track; it is used only where it measures an echo — 3 dB taken out at
least — so that a headset's microphone goes to the engine as recorded. On the bench, the
remote words written a second time under the local side fall from about 210 to none
(cycle 02, D10).

**What the engine heard is kept**, in `derived/` in the session's folder: `local.wav` and
`remote.wav`, one channel, 16,000 samples a second, the samples it was given, to the bit; and
`made.json`, what made them — the files they come from, whether an echo was taken out, how
much was measured. They weigh about 230 MB an hour of meeting each, and may be deleted: the
next run makes them again, the same to the byte, and the transcript with them. A transcript
begun while the meeting was recorded keeps the decision taken then — echo or not — for the
rest: its beginning was heard so. Delete `made.json` with it, or not at all.

**A turn starts where it was said.** Each word is timed by the model's alignment heads, and a
segment is cut where the words stop for more than 0.8 s: on the bench, at most two
exchanges in forty-four are out of order, against one in four with the engine's own segments
(cycle 02, D10). A model whose heads whisper.cpp does not hold — or the first two versions
of `large`, which one header cannot tell apart — keeps the engine's segments, and `hearing`
says so: `"times": "segments"` instead of `"words"`.

**A turn the engine jumped over is heard again.** Whisper sometimes goes from one sentence
to a later one over a whole turn whose sound is intact. Where a span holds a voice at the
level of the words the engine wrote there, for a second and a half with no word written,
that stretch is heard again alone; where it wrote nothing, nothing is. A stray word it
wrote alone in such a turn is heard again with the turn, in place of where it stood. On
the bench, the local words wrong fall from 57.5 to 41 on loudspeakers and from 41.5 to 27
with a headset, a median of four draws, and no local turn is lost with a headset. Heard alone,
Whisper may jump once more from where the stretch starts: what it leaves there is heard
again, twice deep. With a television in the room and at a quiet level, nothing is heard
again and the transcript is the same; on the trial meeting a stray word of a remote turn
becomes the turn (cycle 02, D10).

**A loop is heard again.** Whisper hears each thirty seconds of a span after the text of the
thirty before; where a track falls silent, it may write that text again and again and lose what
follows. Where a run of four words is written three times or more in what a span gave, with the
pieces of its words cut beside it, the stretch from the segment before to the segment after is
heard again alone, after no text of the window before — the context, if any, still before it —
and what it gives as marks alone (`...`) is not written. A loop is heard again first; what the
engine left unwritten is then heard again as before, where it still is. On the bench, the two
draws in eight whose remote track looped fall from 113 and 139 remote words wrong to 22 and 21;
every other draw, the television and the trial meeting are unchanged (cycle 02, D10).

**What the engine writes on a silence it was given stays.** Within a span that holds a voice,
Whisper may write on a side's silence a sentence nobody said — the *Sous-titrage …* class.
It is the engine's, kept as it is: a list of known phrases would tune to one model, and the
levers tried against it were refuted (cycle 02, D10). Accepted by the decider on 2026-10-24
([#355](https://github.com/NapkinStack/wholeheard/issues/355)); what holds no word at all is
left out (#357).

**A first word may be written twice on a microphone that rests far from zero** — a laptop's
built-in one at a quarter of full scale: its rest reads as loud as a voice, is heard again
alone, and the engine writes there the start of the word cut at its end, a line of no
duration. Kept as it is, accepted by the decider on 2026-10-24
([#362](https://github.com/NapkinStack/wholeheard/issues/362)): measuring the level without the
offset took the word out and moved the engine's inventions elsewhere on the trial's sessions.

**Attach a context** — `context.txt` in the session's folder: names and words of the trade
the engine would otherwise write as it hears them.

Whatever is wrong — a folder that is not a session, an audio file that is not what
`session-audio/v1`, `v2` or `v3` describes, a language the engine does not know, a model that cannot be
loaded — is one sentence on the error stream, before anything is said to be heard, and no
transcript is created or changed. What only shows once the model is there — a transcript
another language or model made, a folder that cannot be written to — is said after `hearing`. Leave `--language` out to have the language detected.

**Two lines of the error stream are for a program to read** (D267, ADR-0026); `1` is their form's number, `?` what could
not be told:

```
kitokey-gpu: 1 {"card":"AMD Radeon 890M","driver":"radv","version":"Mesa 25.1.4"}
kitokey-fault: 1 kind=memory code=0xb module=libvulkan_radeon.so offset=0x1f3a2
```

The first is said when whisper.cpp runs on the graphics card, before a segment is heard. The second is said by
`kitokey-transcription` or `kitokey-voices` when an engine or a driver stops it on a wrong address or an abort: the
module is a file's name, never its folder. A sentence of the system's library may come before it, one of Rust's after, on
a full stack. The program then ends as it would have; no memory dump is written, and on Linux the system is given none.

What it does is logged — the tracks' lengths, the echo found, each span heard with how long it
took and how many segments it gave, each failure with its detail; never a word heard, the
context, nor the session's path (ADR-0007): one JSON line per step in
`$XDG_STATE_HOME/kitokey/logs/transcription.<date>.jsonl` (UTC), fourteen days kept and the
folder under 50 MB. `KITOKEY_LOG_DIR`, an absolute path, puts them elsewhere, `KITOKEY_LOG=debug` asks for more, and
`KITOKEY_TRACE` is the id of the making the shell passes.

## Getting started

The standard verbs — `bootstrap`, `check`, `test`, `run` — are declared in the `commands`
section of the [manifest](./MANIFEST.yaml), for this module's stack. What each one must do:
`.nstack/handbook/09-platform.md` §2.

`release` puts `THIRD-PARTY-NOTICES.html` beside the program, for the package to ship (D102): each
crate the program links, with every feature, under its licence's text — and whisper.cpp's and
ggml's MIT notice under whisper-rs-sys, which builds them in. It is made with cargo-about from
`about.toml`, whose `accepted` list refuses any other licence, GPL among them, and committed;
`tests/notices.rs` is red once it no longer names the crates the program links, and `about.toml`'s
header gives the two commands that make it again. The voices program's own page,
`THIRD-PARTY-NOTICES-kitokey-voices.html` in `dist/`, adds the C and C++ libraries inside sherpa-onnx's
archive, ONNX Runtime's third parties among them (D244): `voices/scripts/notices.py` makes it, from
the texts copied in `voices/notices/`, and `voices/tests/notices.rs` is red once the archive changes.

`release` leaves both programs, and ends by running the `kitokey-voices` it leaves on models that do
not exist: sherpa-onnx's own refusal says that the library is inside. It needs no network once
`scripts/fetch.sh` ran, given vendored crates: a source package runs that script before it is packed.

The voices program, `kitokey-voices` (ADR-0023, D199), is a crate of its own in `voices/`, built
on this crate's library without Whisper (`default-features = false`): whisper.cpp and sherpa-onnx
are never linked into one program. It binds sherpa-onnx through k2-fsa's own crates
(`sherpa-onnx` 2.0.4, Apache-2.0), whose build script links a prebuilt archive of sherpa-onnx and
onnxruntime from k2-fsa's releases. That archive is taken from `voices/.archives/`, filled by
`voices/scripts/fetch-sherpa-onnx.sh`, and `voices/build.rs` fails the build unless its SHA-256 is
the one `voices/sherpa-onnx.sha256` records — as ADR-0003 pinned whisper.cpp. A new sherpa-onnx
version changes the crate's version, the three sums, the archives' names and the notices together.

### The voices by a service

Instead of sherpa-onnx, any service that answers `<address>/audio/transcriptions` with its voices (D240,
`voices/src/online.rs`), the shell having asked the person to agree first:

```bash
kitokey-voices <session-folder> --provider https://openrouter.ai/api/v1 --model <name>
kitokey-voices --test --provider https://openrouter.ai/api/v1 --model <name>   # speech of its own, no meeting
```

- **The key**, if the service wants one, is read from `KITOKEY_PROVIDER_KEY`, sent as a bearer token and written
  nowhere. The address needs TLS unless it is this computer's, and holds no query, user nor key.
- **What leaves**, in one request: the call's track, the model, and the fields that ask for voices. Never the
  microphone's track, a name, a title, the context, the language nor the transcript. A number of 1 sends nothing.
- **The sound is FLAC**, sample for sample, and WAV at Mistral's address, whose pages do not name FLAC. The number of
  voices goes to Together's address alone, the only one read whose pages take it.
- **The voices come back** on `words[]`, `speaker_segments[]` or `segments[]`, the first that names one. Pieces of one
  voice up to 0.8 s apart are one turn. The service's own text of the call is kept, said and logged nowhere.
- **Nothing is sent again by itself.** After a failure `voices.json` keeps the number given; run again, it tells.

The output's lines are JSON. On a meeting, in this order:

- `hearing`, with `model` and `engine`, the service's host with its port when the address gives one: the step begins.
  Nothing has left yet, and nothing may.
- `sending`, with the same `engine`: written once the sound is encoded and its size allowed, just before the request.
  From it on, some of the call may be at the service: a service that refuses on the request's head has received none
  of it. Never written when no request is made: for a number of 1, or a sound over the size.
- `written`, whose `voices` says how many were told, which may not be the number given. `voices.json` then names the
  same `engine`; before, it holds the number alone.

Stopped by SIGTERM or killed, even while the sound is leaving, the program ends at once: the connection is closed,
nothing more is said and `voices.json` is as it was.

A call's sound beyond a mebibyte waits up to a second for the service to say it may come (`Expect: 100-continue`), so
that a refusal on the request's head is read and nothing is sent. Refused later, by a connection closed while the sound
leaves, it is `provider.unreachable`: the service's reason is lost with the connection.

`--test` writes no file, and no line when a voice is told. When either fails, it ends with exit code 1, one sentence
on the error stream, and as its last line:

```json
{"event": "failed", "code": "provider.no_voices"}
```

| `code` | When | Whose |
|---|---|---|
| `provider.no_voices` | The answer was read whole and tells no voice | This program's own |
| `provider.too_long` | HTTP 413; HTTP 400 of type `invalid_request_prompt_too_long`; or a sound over the size the service documents (25 MB at OpenRouter, 80 MB at Together, 2 GB at Mistral), which is then not sent | This program's own |
| `provider.refused_request` | Any other HTTP 400, **where `transcript/v1` says `provider.no_times` or no code**, and any other refusal of the request. The model may tell no voices, or the call may be too long. At HTTP 400 or 422 the service's own words are in the log alone | `transcript/v1`'s |
| `provider.too_slow` | No answer in time: a minute beyond twice the track. HTTP 408, 504 and 524 too, **where `transcript/v1` says `provider.failed` or `provider.down`** | `transcript/v1`'s |
| `provider.failed` | An answer that cannot be read. A voice without its times too, **where `transcript/v1` says `provider.no_times`**, which this program never says | `transcript/v1`'s |
| `provider.unreachable`, `provider.refused_key`, `provider.no_credit`, `provider.too_many`, `provider.down`, `provider.unknown_model`, `provider.redirected`, `settings.invalid` | As [its table](../../contracts/transcript/v1/README.md) says | `transcript/v1`'s |

A failure with no `code` has a cause no choice of a service changes: the folder is no session, its transcript is not
complete, no number was given.

## Contracts

- Provided: [`transcript/v1`](../../contracts/transcript/v1/README.md) and
  [`voices/v1`](../../contracts/voices/v1/README.md), both `experimental`
- Consumed: [`session-audio/v1`](../../contracts/session-audio/v1/README.md),
  [`session-audio/v2`](../../contracts/session-audio/v2/README.md) and
  [`session-audio/v3`](../../contracts/session-audio/v3/README.md) — `session.json` names
  which, and `hearing` says which was read (`audio`). A track of v3 is its WAV while it is there,
  its FLAC once it is not, read with Symphonia ([ADR-0016](../../docs/adr/0016-flac-written-by-libflac-read-by-symphonia.md))

## Decisions

[ADR-0003](../../docs/adr/0003-transcribe-behind-one-interface-whisper-on-the-graphics-card.md):
one interface, Whisper on the graphics card.
[ADR-0004](../../docs/adr/0004-the-audio-as-recorded-is-kept-everything-else-is-derived.md):
the tracks are the recording; what an engine hears is made from them, and kept apart.
