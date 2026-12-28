# ADR-0025 — Kitokey runs its own engines and fetches their default models itself; Ollama is a server like any other

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — on the decider's word of 2026-12-18 in their conversation with the coordinator (Kitokey
  self-sufficient: no download nor install left to the person; Ollama no longer detected nor preferred). Written by
  the framer of cycle 19. The decider's approval of the pull request that carries it records it.
- **Date**: 2026-12-18
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `shell` (which engine writes, how models arrive, the signed list); `docs/privacy.md` and the
  project's security rule 1. No contract changes.
- **Amends**: [ADR-0020](./0020-the-minutes-on-the-computer-by-llama-cpp-s-server-built-with-the-package.md) where
  Ollama « stays offered » and is « still detected »; [ADR-0010](./0010-the-models-offered-are-a-list-kept-in-the-repository.md)
  decisions 3 (read again only on a gesture, never in the background), 6 (fetched only on a click, its host shown)
  and its last paragraph (the minutes' models kept in the code). Each carries a line saying so.
- **Reversibility**: easy — the engines are already built in each package (ADR-0003, ADR-0020, ADR-0023); a fetch at
  first start can go back to a click by one setting

---

```mermaid
flowchart LR
    F["First start"]:::start -->|"no gesture, in the background,<br/>cancellable"| G["Kitokey's store:<br/>signing worker, then R2;<br/>Hugging Face behind"]:::out
    G -->|"kept only whole,<br/>its SHA-256 from the signed list"| M["Default models:<br/>Whisper, Qwen3, the voices'"]:::file
    M --> E["Embedded engines:<br/>whisper.cpp, kitokey-llm,<br/>sherpa-onnx"]:::engine
    S["Settings opens"]:::start -->|"the signed list read again,<br/>an older one refused"| L["raw.githubusercontent.com"]:::out
    P["A server the person names<br/>(Ollama among others)"]:::opt -.->|"by its address, as any service"| SU["summary"]:::engine
    classDef start fill:#374151,color:#fff
    classDef out fill:#7c2d12,color:#fff
    classDef file fill:#92400e,color:#fff
    classDef engine fill:#065f46,color:#fff
    classDef opt fill:#1e3a8a,color:#fff,stroke-dasharray: 5 5
```

**Legend** — grey: what starts it · red: a host outside the computer · amber: files on the computer · green: the
engines Kitokey ships · dashed blue: a server only when the person names it.

## Context

Facts read on main a6c247c9 by the coordinator, 2026-12-18:

- « Auto » writes the minutes with Ollama when it answers and holds a model (`modules/shell/src/engines.rs:35`,
  `src/llm.rs:540`); `kitokey-llm` is used only when Ollama is absent **and** Qwen3-8B (5.0 GB) is already on disk;
  otherwise the window offers to install Ollama or to download. ADR-0020 kept Ollama « offered » and « detected ».
- A model is fetched only on a click (ADR-0010 decision 6). Since D192 (#1672) `store.rs` fetches it from the
  signing worker and R2 first, Hugging Face behind, but the screen shows the host `models.json` names,
  `huggingface.co` (the decider's review, `model_downloads`).
- `words.rs:2485` still says « qwen3:8b … with an external engine », Ollama's name for the model; `ui/engines.js:55,70`
  say « Key missing » whenever no service is set up.
- About 340 lines of the shell's sources, tests and docs name Ollama (`grep -ci ollama`, 2026-12-18).

On 2026-12-18 the decider asked that Kitokey be self-sufficient: every AI step on this computer with nothing for the
person to download or install, and Ollama treated as any server.

## Problem

Which engine does each step use on this computer, how do its models arrive without a gesture, and what becomes of
the code that finds and prefers Ollama?

## Constraints

- Security rule 1 of the project (`docs/project/rules/security.md`): no model download from a host not shown first,
  no network call to a host the user did not configure. A fetch with no gesture needs that rule amended, by the
  decider, and `docs/privacy.md` to say it.
- The Mac App Store reads models downloaded after installation against App Review 2.4.5 (iv) (cycle 15's risk, known
  at the first review); the Microsoft Store forbids offering to install secondary software (10.2.3, ADR-0020 [11]).
- `summary` is another module: its handling of an Ollama server's context window (`summary/src/provider.rs`) is
  protocol compatibility for a server the person names, not detection by the shell.

## Prior art

**Dominant convention of the field:** desktop apps that run AI locally ship the engine and fetch the model
themselves, without a third-party tool: Jan and AnythingLLM Desktop embed llama.cpp (ADR-0020 [J], [A]); Superwhisper
and MacWhisper download their local model at first use (*product knowledge, not reopened 2026-12-18*). Apple's
onboarding guidance wants people to « start using your app or game immediately after first launching it » and
suggests shipping enough content « to prevent people from having to wait for downloads to complete »
([Apple HIG, Onboarding](https://developer.apple.com/design/human-interface-guidelines/onboarding), read 2026-12-18);
a 6 GB package is not an option for Copr and the PPA (ADR-0020), so the download starts at once, in the background,
and recording does not wait on it. A long download shows determinate progress and can be cancelled
([Apple HIG, Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators),
read 2026-12-18). A signed metadata file older than the one held is refused (TUF's timestamp role, apt's
`Valid-Until`, #826).

**In this repository:** whisper.cpp (ADR-0003), `kitokey-llm` (ADR-0020) and sherpa-onnx (ADR-0023) are built into
each package; D192 fetches from Kitokey's store with Hugging Face behind; ADR-0010's signed list holds what is fetched.

## Options considered

### Option 1 — Keep today: Ollama first when found, a click to fetch

- **For**: no change. **Against**: two writers for one step, the one chosen depending on a program the person may not
  know they have; the first minutes wait on a click; Ollama's names in the window.

### Option 2 — Embedded engines only, the default models fetched at first start, Ollama a server by its address

- **For**: one path per step, the one tested; ready without a gesture; the Ollama-specific code deleted.
- **Against**: about 6 GB fetched without a click, which security rule 1 and the privacy policy must say; a person
  who used Ollama's models names it once as a server.

### Option 3 — The models in the package

- **For**: nothing fetched. **Against**: a 6 GB package, refused by Copr and the PPA's size practice and the stores'
  update cost (ADR-0020's sizes).

## Decision

**Option 2.**

1. **On this computer, a step runs only on Kitokey's own engine**: whisper.cpp for the transcript, `kitokey-llm` for
   the minutes, sherpa-onnx for the voices. The shell never looks for, prefers, installs nor pulls through Ollama,
   and no sentence of the window names it. A server the person names (Ollama, LM Studio, vLLM, a remote one) is an
   « online service or your server » by its address (PDR-0012), its models listed through OpenAI's protocol.
   `summary` keeps reading an Ollama server's answer correctly; it is no preference.
2. **The default models arrive by themselves**: at the first start, in the background, with no gesture, through
   D192's path — the signing worker, then R2, Hugging Face when they refuse —, kept only whole and with the SHA-256
   of the signed list. Each download says its progress in size, can be cancelled, and leaves no partial file taken
   for a model; a model on disk can be deleted, the one in use after a confirmation, then « Recommended » is fetched
   again on the person's click.
3. **« Recommended » is chosen for the machine**: the signed list gives each minutes model the memory it needs; on a
   computer with less, the smaller entry is recommended. Until the list holds one, Qwen3-8B stays recommended
   everywhere. *(Amended 2026-12-22, decided by the decider: the smaller entry no longer has to pass the minutes'
   bench on one laptop, which does not stand for the computers Kitokey is sold for; a known defect of quality, seen in
   a run or reported, that does not depend on the computer still keeps a model out.)*
4. **The curated models are the signed list's**: the minutes' model cards (PDR-0012 decision 3), local and online,
   are entries of `models.json` with their size, speed and quality as keys whose sentences are in `words.rs`
   (ADR-0010 decision 1's way); `providers::RECOMMENDED` leaves the code. *This amends ADR-0010's last paragraph.*
5. **The signed list is read again when Settings opens**, not on a button; a refusal alone is said; a list older
   than the one held is refused (#826). *This amends ADR-0010 decision 3.* *(Amended 2026-12-22, the coordinator's
   proposal, to confirm: the list taken is kept on disk and rules every step's models at the next start; ADR-0010's
   amendment of that day, cycle 19's D241. A model it newly recommends is fetched only on the person's gesture, the
   one on disk serving meanwhile.)*
6. **No host is shown on a screen**: the window says the size and that a model is checked before use; the hosts are
   named in `docs/privacy.md`. *This amends ADR-0010 decision 6's « its host shown ».*
7. **`kitokey-llm` takes a key drawn at each launch** (`llama-server --api-key`, #1441), held by the shell and
   given to `summary`: being the only local writer, it no longer answers any local process.
8. **What leaves, said**: at the first start, a request for each default model's file, carrying the computer's IP
   address, to the signing worker and R2 (Cloudflare), or Hugging Face; when Settings opens, a request for the list
   to `raw.githubusercontent.com`. Nothing of a meeting. Security rule 1 is amended to say so in this decision's pull
   request; `docs/privacy.md` in the deliverable's that ships the behaviour.

## Success criterion

> We will consider this was the right call if **by 2027-01-31, on a computer with no Ollama, Kitokey installed from
> its package gets its transcript, voices and minutes with no download nor install of the person's, the release
> build fetching from R2 (D192's proof), and no source file of `modules/shell` names Ollama**.

How it is observed: the shell's e2e with a fake store; a tester's answer on Windows and macOS (the cycle that carries the testers' trials);
`grep -ri ollama modules/shell/src modules/shell/ui` empty.

Read at 20-kitokey-complete-for-the-stores's closure, 2026-12-27: missed so far. On macOS a trial was asked for (D140, #426)
and not answered; on Windows none was. No file under `modules/shell/src` or `modules/shell/ui` names Ollama; four e2e scripts still do.
The release build fetching from R2 (D192's proof) was not read again: it needs no tester, and is read at cycle 21's closure. The
testers' part moves to the cycle that carries their trials. Due, unchanged: **2027-01-31**.

Read at 21-kitokey-on-sale-on-the-mac's closure, 2026-12-27: missed so far for the release build fetching from R2, the one point read
here. No run shows it: D192 (#1672) was held against a local stand-in and never asked the real worker nor bucket. The source asks the
signing worker first, then R2, with Hugging Face behind (`modules/shell/src/store.rs`), and main's three builds of 4f0ba61f4 were given
the worker's address and its secret (runs 52167508140, 52167508171 and 52167508311). The one test that reaches the internet downloads
from Hugging Face (run 52161264600). Still needed: a build of main seen receiving a model from R2. Due, unchanged: **2027-01-31**.

Read on 2026-12-28, for the release build fetching from R2 alone: **seen, for one model on Ubuntu's package**. The package is the one
main built at cac88b557 (version 1.1.1, amd64, run 52182377081), not a published release. The decider ran it on Fedora, unpacked and not
installed, in a profile of its own, its requests through a relay that kept the hosts' names. Two runs, side by side:

| Run | The relay refuses | What was seen |
|---|---|---|
| Proof | Hugging Face | The signing worker asked, then `*.r2.cloudflarestorage.com`, and the file kept whole: 5,992,913 bytes, the SHA-256 of the signed list. Hugging Face never asked; no failure of the store in the app's log |
| Counter-proof | Hugging Face and R2 | R2 asked and refused, its failure in the app's log; the app then turned to Hugging Face, refused too; no file came |

The model is the smaller of the voices' two. No one clicked: its name was written beforehand in `asked`, the file where the app keeps the
downloads to take up at its next start (`modules/shell/src/model.rs`).

What this does not show: the package installed, the default models asked for by a first start itself, the other models of the list in the bucket, the Mac's and
Windows' packages, nor a transcript, voices and minutes made with nothing for the person to install. No source under `modules/shell/src`
or `modules/shell/ui` names Ollama; four e2e scripts still do. The criterion as a whole is not met yet: the testers' part is still owed.
Due, unchanged: **2027-01-31**.

If it is not met: a click comes back for the minutes' model (decision 2 for Whisper alone), by a new ADR.

## Consequences

**Positive:** one tested path per step; the minutes ready without a gesture; the Ollama-specific code, words and
tests deleted; a person's Ollama still usable, named once.

**Negative and accepted debt:** about 6 GB fetched at first start without a click, said on the first screen and
cancellable; a person who wrote with Ollama's `qwen3:8b` gets `kitokey-llm` with Qwen3-8B until they name their
server; an automatic read of the list at Settings' opening, a request to GitHub without a gesture; App Review's
reading of downloaded models (2.4.5 iv) still known at the first submission only.

**Impacts on other modules or contracts:** `summary`, none; `install`, none (the engines are already built in);
no contract changes. Documents: `docs/privacy.md`, `docs/support.md`, `docs/store/listing.md`,
`docs/store/private-audience-test.md` brought current by the deliverables that change what they describe.

**Rule to automate:** a test of the shell that fails when a source file under `src/` or `ui/` names Ollama; the
fake-host test that fails when a step opens a connection to a host absent from the configuration and the store's
(security rule 1's owed check).

## Rejected alternatives

Option 1 and Option 3, for the reasons above. Kitokey managing its own Ollama: refused by ADR-0020 (Option 2).

## Sources (read 2026-12-18 unless said)

Apple HIG, [Onboarding](https://developer.apple.com/design/human-interface-guidelines/onboarding) and
[Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators); ADR-0020's
sources [J], [A], [11] (read 2026-11-26); llama.cpp server's `--api-key`
([README](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md), cited by #1441, not reopened).
