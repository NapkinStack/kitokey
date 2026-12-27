# summary — local instructions

> Only what is **specific to this module**.
> Never duplicate a kernel rule (`/AGENTS.md`): that is wasted context and a source of
> divergence.
>
> Indicative budget: 100 lines.

## Responsibility

Writes the minutes of a transcript.

## What this module does not do

- It makes no transcript and reads no audio: `transcription`.
- It shows nothing and asks nothing of the user — the consent before a first sending online
  is the `shell`'s, which reads the `sending` event.
- It keeps no key: `KITOKEY_PROVIDER_KEY` is read from the environment and written nowhere.

## Internal conventions nobody could guess

- `src/lib.rs` knows no network; `src/provider.rs` holds the one connection; `src/main.rs` the
  program. `tests/program.rs` plays a provider on this machine: no test calls a real one.
- The request is written in English. It names the meeting's language when the transcript's header gives one, a code of ISO 639-1 (`in_language`, #1473): a small local model left to guess wrote French meetings in English. It closes, after the transcript, on one line in that language itself (« Réponds en français, titres compris. »): a 1B model follows the last words it reads. A header naming none (`null`): the request asks for the meeting's language, as before.
- The answer may open on one title of first level: the meeting's name, written as `title` when `minutes/v3` lets it, never judged as a section.
- An answer is minutes when it holds exactly three sections of second level (`minutes/v4`), or as many as its structure has (`minutes/v5`, `--structure` or `--format`), none empty, once the times it may not keep are gone. A structure's ids are the contract's (`tests/structure.rs` reads its page).
- An engine — at an address of this computer, key or not, or asked with no key (`Provider::is_engine`, #1801) — is sent the sections' JSON schema (`shape()`, D141); its JSON becomes the Markdown above before it is judged (`in_sections()`), a long meeting's tasks each from its keys, all it holds written whichever key holds it (`line_of()`, D276). The request's rules are not changed by it.
- `src/naming.rs` (D253) knows no network: it asks who is called what and checks each name against its line. Its
  answer of another form is `answer.not_minutes` inside, so that `answered()` asks once more, and `provider.failed` outside.
- A cost is read from `openrouter.ai` alone, the one host whose documentation names a currency. Its test puts that name on a stand-in in a namespace of its own (`tests/program.rs`), never the real host.

## Business invariants

- `minutes.md` appears under its name only once it is whole; a failure leaves what was there.
- One host is contacted, the one configured: a redirection is refused, never followed, and no
  proxy the environment names is used. The host named is the host the request goes to.
- **On the Mac, the system's TLS**: ureq's native-tls with the system's roots, `tls()` in
  `src/provider.rs`; neither rustls nor its cryptography is linked there (`tests/tls.rs`, D140: the Mac App
  Store's export compliance).
- **On Linux and Windows, rustls with aws-lc-rs alone**, the provider ureq takes from 3.6 (D277, as `send`, D275). It
  needs a C compiler and nothing else: on Windows, rustls asks for its prebuilt NASM objects; a NASM found is used instead.
- `local` is true: at an address of this computer, a model Ollama does not say is here is refused before `sending`
  (`held_here()`): its silence on `remote_host` proves nothing, the format of the model's file does.
- Names are asked of this computer alone, and are on the output alone: never in a file, never in the log.
- The minutes name the host that answered, or `local` — never a key, a path or a full address.
- A key the provider sends back in its answer is never written; nothing leaves before `sending`.
- What the meeting did not settle is asked to be said, never guessed.
- A log line holds steps, counts, durations, hosts and failures — never a text of the meeting,
  its context, a key, nor a session's path beyond its folder's name (`tests/program.rs`).

## Known traps

- A model that opens with a sentence before the sections is refused, by design. One title of
  first level above them, the habit of local models, is left out of the file instead (#353).
- An answer that is not minutes is asked for once more, never a third time and never for
  another failure: a local model's form varies from one answer to the next (#366). What is judged
  stays the same. Each request of a long meeting to an engine, its parts' and the joinings' (`parts()`, #1437), has that once.
- The transcript's speakers, `me` and `others`, are asked never to reach the minutes (#354).
- Reading a format by hand: an answer was once read line by line, an address split by hand —
  each cost several rounds of verification. An answer goes through a CommonMark reader, an
  address through the HTTP client's own.
- The key is looked for in an answer as it is written: sent back in another case or encoded,
  it is not caught. A key that is a common word turns honest minutes away.

- An engine (`Provider::is_engine`, D141): the schema's key order is the order the engine writes:
  `shape()` writes it as text, never through serde_json's map, which sorts; its answer is bounded at 4096 tokens (`SHAPED_ANSWER`) and a cut one asked again in smaller parts
  (`smaller()`, D276), or, where nothing is left to divide, once, in the same once as a form refused; `PART`, what a part holds, follows from that bound: change both or neither; a `qwen3` model, never a `qwen3.5` one, gets Qwen's settings. A loop to the bound is the
  model's, not the schema's: Ollama ran to 16 384 without one (2026-11-26).

- Ollama's `/v1` ignores `options.num_ctx` and cuts a long request from its head, silently:
  the native route is why the rules still reach the model.

## Areas not to change without approval

- The format of `minutes.md`: it is `contracts/minutes/v3`.
- The rules of the request in `request()`: they are D5's third criterion. `request_shaped()`, for an
  engine, changes only their form to JSON (the decider, 2026-12-05).

## Non-standard commands

None.
