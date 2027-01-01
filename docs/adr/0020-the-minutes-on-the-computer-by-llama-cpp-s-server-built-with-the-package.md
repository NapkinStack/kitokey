# ADR-0020 — The minutes on the computer by llama.cpp's server, built with the package, not by an Ollama to install

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted by the decider on 2026-11-26 (option 1, relayed by the coordinator). Proposed by marc (session
  faac4c8b-75c7-4ae9-810f-7cbe35c1f1b9) the same day, at the decider's request relayed by the coordinator (#1259)
- **Date**: 2026-11-26
- **Amended, 2026-12-18**: by [ADR-0025](./0025-kitokey-runs-its-own-engines-and-fetches-their-default-models-itself.md),
  on the decider's word of 2026-12-18: Ollama is no longer « offered » nor « detected »; `kitokey-llm` is the only
  writer on this computer, its model fetched at first start, and Ollama a server the person may name by its address.
  Plan step 4's « Ollama still detected » and the diagram's dashed « still offered » no longer hold.
- **Amended, 2026-12-23**: the four models of the list, under *Success criterion*; `Qwen3-8B` below, in the diagram
  and the decision, is the model of 2026-11-26.
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: modules `install`, `shell`; ADR-0010's list; no contract
- **Reversibility**: easy — Ollama stays offered, and `summary` speaks to either through the same protocol

---

```mermaid
flowchart LR
    U["A person presses<br/>« Télécharger le modèle »"]:::person --> SH["shell"]:::mod
    SH -->|"once: the GGUF from Qwen's repository,<br/>its sum in ADR-0010's signed list"| M["Qwen3-8B-Q4_K_M.gguf<br/>5.0 GB, on the computer"]:::file
    SH -->|"starts it for the minutes, on 127.0.0.1,<br/>stops it after"| LS["kitokey-llm<br/>llama.cpp's llama-server,<br/>built with the package"]:::new
    LS --> M
    SU["summary, unchanged"]:::mod -->|"summarising/v1:<br/>OpenAI's protocol"| LS
    O["Ollama, where the person has it"]:::opt -.->|"still offered"| SU
    classDef person fill:#7c2d12,color:#fff
    classDef mod fill:#374151,color:#fff
    classDef file fill:#92400e,color:#fff
    classDef new fill:#065f46,color:#fff
    classDef opt fill:#1e3a8a,color:#fff,stroke-dasharray: 5 5
```

**Legend** — red: a person's gesture · grey: modules as they are · amber: a file on the computer · green: what this ADR
adds · dashed blue: what stays offered.

## Context

The minutes written on the computer need Ollama today, installed by the person: the shell asks it for its models
(`/api/tags`), fetches `qwen3:8b` through it (`/api/pull`, `providers.rs`), and `summary` sends it the request. On
2026-11-26 the decider asked that the private minutes work without installing Ollama by hand, and that two ways be
studied: the engine in Kitokey, or Kitokey installing and running Ollama.

## Problem

A person who installs Kitokey has its transcript on the computer at once (ADR-0003: whisper.cpp in the package, its
model fetched in one click), but not its minutes: a second program, from elsewhere, installed by hand. Which engine
writes the minutes on the computer, and how does it get there?

## Constraints

- `summary` speaks to any provider of OpenAI's protocol (`summarising/v1`: `--provider <address>`); Ollama is a special
  case only for its window (`provider.rs`).
- The rpm is built in Copr from source, with no network (D78); Fedora's guidelines forbid prebuilt binaries [16].
- Windows goes through the Microsoft Store (PDR-0004); macOS is signed by Developer ID (ADR-0017).
- What leaves the computer: nothing by default (`docs/privacy.md`); the model is fetched once, as whisper's is.

## Prior art

**Dominant convention of the field:** a desktop app that offers local inference without asking the person to install
an engine embeds **llama.cpp** — Jan in a worker process, updated with the app, Vulkan on Linux and Windows, Metal on
macOS [J]; GPT4All as libraries, Vulkan [G]; AnythingLLM Desktop moved from an embedded Ollama to a built-in llama.cpp
engine [A]. Managing Ollama is the less common way (Msty, which ships it renamed and updates it [M]); LM Studio
downloads its runtimes apart [L]; MacWhisper embeds none and talks to Ollama or LM Studio [W].

**In this repository:** `transcription` already embeds the same family — whisper.cpp, on ggml as llama.cpp is — built
from vendored sources with Vulkan, Copr included (`kitokey.spec`: `cmake vulkan-headers vulkan-loader-devel glslc`), its
model fetched on first start from a signed list (ADR-0010).

**Measured, 2026-11-26** (one laptop: Ryzen AI 7 PRO 350, Radeon 860M, Fedora 45; `kitokey-summary` of main b66cadd on
an invented meeting of 148 turns; one run of each, read from the engines' own logs):

| | Ollama 0.40.16, Vulkan | llama-server b12774, Vulkan |
|---|---|---|
| How it runs | **starts llama.cpp's `llama-server` itself**, on the same GGUF | `llama-server` |
| The request read, 12,031 tokens | 194 tokens/s | 178 tokens/s |
| The answer written | 7.7 tokens/s | 9.0 tokens/s |
| Graphics memory | 9,967 MiB: model 4,643, KV cache (36,864 tokens) 5,184, compute 140 | not logged; to measure |
| Minutes written | no: the answer ran to its 16,384 tokens (`answer.cut_short`) | no: `answer.not_minutes` twice (#1221) |

Ollama **is** llama.cpp's server under its own: the same engine, the same pace within 15 %. Neither run wrote minutes:
#1221 — the model's answer, not the engine's — strikes both.

**Sizes** (2026-11-26): Ollama v0.40.18's Linux archive 1.65 GB, its Windows zip 1.72 GB, macOS 189 MB [6]; llama.cpp
b12774's `llama-server` with its libraries, Ubuntu Vulkan x64 37.2 MB, Windows Vulkan x64 39.2 MB, macOS arm64 (Metal)
16.9 MB [3].

**Licences:** llama.cpp MIT [1]; Ollama MIT [6]; Qwen3-8B and its GGUF Apache-2.0, not gated [9]; GGUF, a spec under
MIT [10]. Fedora packages `llama-cpp`, Vulkan off [4].

## Options considered

### Option 1 — llama.cpp's server, built with the package, started by the shell

`llama-server`, pinned to one llama.cpp release, built with the package as `kitokey-llm`: on Linux from source with
`GGML_VULKAN=ON`, as whisper.cpp is (the release's tarball a second source of the SRPM); on macOS with Metal; on Windows
from source where the runner has the Vulkan SDK, else llama.cpp's own Windows Vulkan build, its sum pinned. The shell
starts it on 127.0.0.1 for the time of the minutes and stops it; `summary` speaks to it as to any provider; the model is
fetched once from Qwen's repository through ADR-0010's list.
- **For**: the engine Ollama runs, without its 1.65 GB; no contract changes; built in Copr from source; nothing installed
  beside Kitokey; Metal on macOS where transcription has none today.
- **Against**: a fast upstream (508 builds in 30 days [3]) to pin and bump; `llama-server`'s flags to keep in step
  (`--jinja`, `--reasoning-format`); the shell runs one more program.

### Option 1' — llama.cpp linked into `summary`

The Rust binding `llama-cpp-2` (MIT OR Apache-2.0, sources vendored, features `vulkan` and `metal` [5]).
- **For**: one program, no port.
- **Against**: `summarising/v1` changes (`--provider` an address becomes a model's path), an expand/contract for no gain to
  the person; the binding lags llama.cpp.

### Option 2 — Kitokey installs and runs Ollama

The shell downloads Ollama's official archive, unpacks it, starts `ollama serve`, updates it, pulls the model.
- **For**: the shell's code for Ollama stays.
- **Against**: 1.65 GB (Linux) or 1.72 GB (Windows) to fetch and keep, besides the model; a layout Kitokey does not
  control (`.tgz` became `.tar.zst` [6]); a second Ollama beside the person's own on port 11434; nothing Copr can build;
  the Store's 10.2.3, « do not offer to install secondary software not developed by the publisher » [11].

## Decision

**Option 1.** llama.cpp's `llama-server`, pinned, built with each package as `kitokey-llm`, started by the shell on
127.0.0.1 for the minutes, the model `Qwen3-8B-Q4_K_M.gguf` fetched once through ADR-0010's signed list. Ollama stays
offered to the person who has it. No contract changes.

Plan, each a pull request of one module:
1. **summary — #1221 first**, whichever engine: the minutes asked in a constrained format (`response_format`, which both
   Ollama and `llama-server` serve [2]), so that an answer without the minutes' sections is not written.
2. **install**: `kitokey-llm` built in the four packages, its notices (D102), the rpm's growth measured.
3. **ADR-0010's list**: the GGUF's address, size and sum.
4. **shell**: « Télécharger le modèle » with no Ollama; `kitokey-llm` started, checked, stopped; Ollama still detected.
5. **install's bench**: the minutes measured with `kitokey-llm`, their time and graphics memory in `modules/install`.

## Success criterion

By **2026-12-31**, on the laptop above with **no Ollama installed**: the rpm from Copr installs; « Télécharger le modèle »,
then a meeting of 30 minutes, gives its minutes in **9 minutes or less** (Ollama: about 8, measured 2026-11-25), the
engine's graphics memory **11 GB or less** (Ollama: 9,967 MiB), the rpm grown by **25 MB or less**; the same gesture works
in the .deb on Ubuntu 24.04 and Debian 13. Windows and macOS measured, not bound, by the same date. Missed, this ADR is
read again, Option 2 included.

Read at 19-kitokey-ready-by-itself's closure, 2026-12-25: missed. The cycle was closed on 2026-12-24, and this was read the next day.
Point by point, nothing measured anew:

| Point | Read | State |
|---|---|---|
| The rpm from Copr installs, with no Ollama | 1.1.1, in clean containers of three Fedora releases ([run](https://github.com/NapkinStack/kitokey/actions/runs/51594526663)) | held |
| The minutes in 9 minutes or less | 241 s and 214 s on 2026-12-22, on D226's bench: not the whole gesture from that rpm | held on the bench alone |
| Graphics memory of 11 GB or less | 11.4 GB and 8.4 GB, the same two runs | **not held** in one run of two |
| The rpm grown by 25 MB or less | 14.7 MB for 0.2.6, 40.5 MB for 1.0.0: 25.8 MB more, Kitokey's other changes included; the engine's own part was not measured before and after | **not held** as written |
| The same gesture in the .deb, Ubuntu 24.04 and Debian 13 | on Ubuntu the package installs and its engine answers ([run](https://github.com/NapkinStack/kitokey/actions/runs/51820293616)); the model fetched and the minutes written: on neither | not measured |
| Windows and macOS | no time, no memory | not measured |

These figures are Qwen3-8B's, which left the list on 2026-12-23 (D242); none was taken with the models that replaced it.

**Measured, 2026-12-26: the gesture works in the .deb, on Ubuntu 24.04 and on Debian 13.** The package of `main` at
b4560974 ([run](https://github.com/NapkinStack/kitokey/actions/runs/51860203211)), in a clean container of each, without
Ollama nor a graphics card: installed by apt, « Download » pressed in Settings, Qwen3-4B fetched from Hugging Face, its size
and sum the list's, `kitokey-llm` ready, the minutes written by it. The meeting was six invented sentences: its time says
nothing of the 9 minutes. The trial said « FAILED » on its last check alone, which looked for the model's name without the
quotes the file has; corrected, that check passes on the two files kept. The trial was not played again as a whole.

**Proposed to the decider**, who answers by approving or refusing the pull request that adds these lines: the decision is kept,
llama.cpp's server in the package. Option 2 was read again: Ollama runs the same engine, so it would not lower the memory
by itself, and it adds more than 1.6 GB to fetch. No new threshold is set.

Read at 23-kitokey-1-3-0's closure, 2027-01-01: missed as written, as on 2026-12-25. Since then the gesture was seen to work in the .deb on both
systems (above), and the engine's own share of the rpm is known: about 11 MB, calculated from its program packed as Fedora's
rpm packs it (`modules/install/llm/PIN`), so most of the 25.8 MB were not the engine's. No time and no memory were measured
with today's models, nor on Windows or macOS.

**Amended, the decider, 2026-12-29**: the decision is kept without the thresholds taken on one laptop, the 9 minutes and the
11 GB: one computer does not stand for those Kitokey is sold for ([`rules/always.md`](../project/rules/always.md), 4). What
remains: with no Ollama installed, the default model fetched by Kitokey writes a meeting's minutes on each system, which
Linux's packages have shown and the testers' answers say for macOS (#426) and Windows (#482); and the engine adds 25 MB or less
to the rpm. Due: **2027-01-31**.

**Measured, 2026-12-22** (D226's bench, integrated graphics, Qwen3-8B, a 37-minute invented meeting, two runs): 241 s and 214 s;
the engine's graphics memory at its peak **11.4 GB** and 8.4 GB, so the 11 GB above were passed in one run of two. Its context,
40,960 tokens unless told otherwise, takes about 6.0 GB of it (calculated). To be read again with a context sized to the meeting.

**Amended, 2026-12-22** (the decider): the signed list holds three models for the minutes on this computer, all `Q4_K_M` from
Qwen's official repositories: Qwen3-4B, Qwen3-8B and Qwen3-14B. A time measured on the one laptop above no longer removes a
model, as that laptop does not stand for the computers Kitokey is sold for. Qwen3-8B stays « Recommended »; Qwen3-4B is, where
the computer reports less memory than Qwen3-8B needs (ADR-0025 decision 3); Qwen3-14B is the person's own choice, its card
naming a 16 GB graphics card.

The memory each needs is **calculated, not measured**: its file, its whole context of 40,960 tokens at 16 bits, and 3 GB for the
system and the engine's buffers, rounded up to 0.1 GB. The project has never run Qwen3-14B.

| Model | File | Context (bytes a token) | With 3 GB more |
|---|---|---|---|
| Qwen3-4B | 2.5 GB | 6.0 GB (147,456) | 11.6 GB |
| Qwen3-8B | 5.0 GB | 6.0 GB (147,456) | 14.1 GB |
| Qwen3-14B | 9.0 GB | 6.7 GB (163,840) | 18.8 GB |

**Amended, 2026-12-23** (the decider; D242): the list recommends Qwen3-4B, Gemma 4 12B or Gemma 4 26B-A4B by the computer's
memory, and keeps Qwen3-14B as the person's own choice, never recommended; Qwen3-8B leaves it. Each comes from its own
publisher, at a revision the list names. The Gemma files are `Q4_0`, made by Google with quantisation-aware training; the two
Qwen3 stay `Q4_K_M`. Quality is read in published benchmarks, French and English both counting, and a model enters because
the engine shipped runs it, never because it fits a computer of the team's ([`rules/always.md`](../project/rules/always.md), 4).
The engine serves **one request at a time**: Gemma adds a window for each further one.

The memory is **calculated, not measured**, as on 2026-12-22. Gemma's context has two parts: the layers that see the whole
meeting, then a window of 1,536 places for the others.

| Model | File | Context (bytes a token, then the window) | With 3 GB more | `memory` in the list | « Recommended » |
|---|---|---|---|---|---|
| Qwen3-4B | 2.50 GB | 6.04 GB (147,456) | 11.6 GB | 11.6 GB | 8 GB |
| Gemma 4 12B | 6.98 GB | 0.67 GB (16,384), 0.50 GB | 11.2 GB | 12.0 GB | 12, 16 and 24 GB |
| Gemma 4 26B-A4B | 14.44 GB | 0.84 GB (20,480), 0.31 GB | 18.6 GB | 26.0 GB | 32 GB and more |
| Qwen3-14B | 9.00 GB | 6.71 GB (163,840) | 18.8 GB | 18.8 GB | never |

Two `memory` are above their calculation on purpose: the 12B's, so that a computer with less than any model asks for is
given Qwen3-4B; the 26B's, so that one sold with 24 GB keeps the 12B, and room for its other programs.

The context asked for a meeting (#1798) and the check that a request fits it (#1805) were set on Qwen3's tokens; **they hold for
Gemma, unchanged**. Measured 2026-12-23 with each vocabulary alone (llama.cpp b12774), on 28 whole requests, rules
included, in French and English: Gemma makes at most 1.09 times Qwen3's tokens (one-word lines in English). At the worst, the
context asked counts 1.35 times Gemma's tokens (figures in English), and the check 1.08 times (one-word lines). Both Gemma files hold
the same vocabulary. Other languages are not measured.

**What published benchmarks say, in French and in English**: [EuroEval](https://euroeval.com/leaderboards/Monolingual/french/),
its *Generative* leaderboards updated 2026-12-11, read 2026-12-23. One tester, every model below. The *rank score* sums up every
task of a language: the lower, the better. The summaries' score (`orange_sum`, `cnn_dailymail`) says how much the words
resemble a reference summary's, never whether something is invented: the higher, the better.

| Model | French: rank score | French: summaries | English: rank score | English: summaries | Word in the list |
|---|---|---|---|---|---|
| Gemma 4 26B-A4B | 1.61 ± 0.23 | 38.92 ± 1.58 | 1.46 ± 0.12 | 42.17 ± 1.07 | `best` |
| Gemma 4 12B | 1.68 ± 0.17 | 38.67 ± 1.33 | 1.51 ± 0.11 | 41.83 ± 0.89 | `very_good` |
| Qwen3-14B | 1.94 ± 0.24 | 37.86 ± 0.44 | 1.68 ± 0.06 | 43.31 ± 0.45 | `very_good` |
| Qwen3-8B | 2.12 ± 0.22 | 37.51 ± 0.99 | 1.76 ± 0.06 | 42.71 ± 0.32 | leaves |
| Qwen3-4B | 2.24 ± 0.19 | 37.38 ± 0.73 | 1.89 ± 0.07 | 43.20 ± 0.53 | `good` |

**The word the list gives each model's quality** follows the rank score, whose order is the same in both languages. Qwen3-14B
has the 12B's word: their margins meet in both languages, and it is clear of Qwen3-4B's in English. The 26B's margins meet
the 12B's too: its word says the order, not a gap that was proven. The models tested are not quantised, and Qwen3 ran without
thinking. Gemma was scored on the smaller validation set, Qwen3 on the test one: close figures do not rank the two families.

The share of summaries of English texts that invent something, from
[Vectara's leaderboard](https://github.com/vectara/hallucination-leaderboard) of 2026-11-30, read 2026-12-23:

| Model | Share | In the list |
|---|---|---|
| Qwen3-8B | 4.8 % | leaves |
| Gemma 4 26B-A4B | 5.2 % | enters |
| Qwen3-14B | 5.4 % | stays, the person's choice |
| Qwen3-4B | 5.7 % | stays |
| Gemma 4 12B | **absent** | enters: no gain in fidelity is claimed |

Vectara asked the Qwen3 models through their maker's online service, not the quantised files Kitokey runs. No published
figure was found of what these models invent in French, nor on minutes of meetings: EuroEval's *Hallucination Rate* is given
for other models, and is « ? » for these five in both languages. The project has never run Qwen3-14B; the decider tried it,
and it convinced them in French and in English, nothing being measured.

Both Gemma are compatible with `kitokey-llm`, read in llama.cpp's sources at b12774 and in the files' headers: Google
publishes them for llama.cpp; the engine knows their architecture and tokenizer, `gemma4`; its loader expects each of their
667 (12B) and 658 (26B) tensors and lacks none; it reads their conversation template and `reasoning`. The detail is in
cycle 19's notes on D242. **Gemma 4 12B ran once**, on 2026-12-23: `kitokey-llm` b12774 on a processor alone, and
`kitokey-summary` wrote complete minutes of the bench's meeting (98 lines) in the form of `minutes/v4`. It says that the model
works; neither its speed nor its fidelity is drawn from it. **The 26B is not run here**: a tester with 32 GB tries it.

## Consequences

**Positive:** the minutes on the computer with nothing to install by hand; the engine Ollama runs, a thirtieth of its
size; one way to fetch a model for the transcript and the minutes (ADR-0010); Metal on macOS.

**Negative and accepted debt:** a second C++ engine to build per format; llama.cpp to pin and bump on purpose, the minutes
bench read at each bump; the Store's acceptance of a helper listening on 127.0.0.1, not found written either way (to
read at the first submission); the graphics memory of `kitokey-llm`, not measured yet.

**Impacts on other modules or contracts:** `summary`, none (its Ollama route stays for Ollama); `shell` starts a program
and fetches a model; `install` builds one more; no contract changes.

**Rule to automate:** `install`'s tests hold that each package carries `kitokey-llm` saying its pinned tag; the shell's
e2e runs the minutes with a small GGUF on the processor.

## Rejected alternatives

Option 1' and Option 2, for the reasons above. Fedora's own `llama-cpp` package: Vulkan off [4], and its version follows
Fedora's, not ours.

## Sources (read 2026-11-26)

[J] https://docs.jan.ai/desktop/local-engine/llama-cpp · [A] https://docs.anythingllm.com/setup/llm-configuration/local/built-in ·
[G] https://blog.nomic.ai/posts/gpt4all-gpu-inference-with-vulkan · [L] https://www.lmstudio.ai/docs/cli/runtime/runtime ·
[M] https://docs.msty.app/how-to-guides/get-the-latest-version-of-local-ai-service ·
[W] https://macwhisper.helpscoutdocs.com/article/40-macwhisper-whisper-transcription-difference ·
[1] https://github.com/ggml-org/llama.cpp/blob/master/LICENSE ·
[2] https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md ·
[3] https://github.com/ggml-org/llama.cpp/releases/tag/b12774 · [4] https://packages.fedoraproject.org/pkgs/llama-cpp/llama-cpp/,
https://src.fedoraproject.org/rpms/llama-cpp/raw/rawhide/f/llama-cpp.spec ·
[5] https://crates.io/crates/llama-cpp-sys-2 · [6] https://github.com/ollama/ollama/releases/tag/v0.40.18 ·
[9] https://huggingface.co/Qwen/Qwen3-8B-GGUF · [10] https://github.com/ggml-org/ggml/blob/master/docs/gguf.md ·
[11] https://learn.microsoft.com/en-us/windows/apps/publish/store-policies ·
[16] https://docs.fedoraproject.org/en-US/packaging-guidelines/what-can-be-packaged/
