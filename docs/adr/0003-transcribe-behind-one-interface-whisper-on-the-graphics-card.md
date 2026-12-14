# ADR-0003 — Transcribe behind one interface, with a native Whisper on the graphics card for Fedora

- **Status**: Accepted
- **Read on 2026-10-26, a day before its date, a review of the documents; cycle 01's closure (stopped 2026-10-13) did not read it**: Half met. This engine is the step's on Fedora — D4 deferred at cycle 01's closure, its transcript accepted with D10 in cycle 02. No second engine was added: `Whisper` is the product's one implementation of `Engine`, beside the tests' doubles (`modules/transcription/src/step.rs`). The interface is untried by a second; the fallback waits for one.
- **Amended**: 2026-12-14, D182 and D183 — Whisper on the graphics card on every system: Metal on a
  Mac, Vulkan on Windows, where the program still starts and hears on the processor with no graphics
  driver (*Amendment of 2026-12-14*)
- **Date**: 2026-10-13
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `transcription`
- **Reversibility**: easy for the engine — it sits behind the interface; costly for the interface, which every engine is written against

---

```mermaid
flowchart LR
    A["me.wav · others.wav<br/>context.txt"]:::file --> S["The step, written once:<br/>spans, context, run again,<br/>the transcript's file"]:::core
    S -->|"this span of sound,<br/>this language, this context"| I{"One interface"}
    I --> W["Whisper, native:<br/>the graphics card where there is one,<br/>the processor otherwise"]:::chosen
    I -.-> O["An engine of the system,<br/>where it has a better one"]:::later
    W --> T["transcript.jsonl"]:::file
    O -.-> T

    classDef file fill:#374151,color:#fff
    classDef core fill:#065f46,color:#fff
    classDef chosen fill:#1e3a8a,color:#fff
    classDef later fill:#92400e,color:#fff
```

**Legend** — grey: the session's files · green: what no engine rewrites · blue: the engine this
record chooses · orange: what a later record may add. Dotted: not built in cycle 01.

## Context

ADR-0002 left the transcription engine to its own decision. D2 had used a Python engine;
cycle 01 then tried a native one, linked into a Rust program, on the processor and on the
laptop's graphics card. The decider's fourth orientation fixed the frame: the engine is a
setting behind one interface, Whisper runs on every system, a system's own engine may be
added.

## Problem

Which engine does `transcription` ship for Fedora in cycle 01, and how is it held so that
another can take its place?

## Constraints

- D4's criteria: words that differ, time under half the meeting's length, the context
  received, a step that can be killed and run again (cycle 01).
- One program per module, with no window (ADR-0002); nothing fetched from a host the user was
  not shown (security rule 1).
- The decider's laptop: a processor with eight cores, an integrated graphics card, no
  discrete one.

---

## Prior art

**Dominant convention of the field:** Whisper, run on the machine through one of two families
of engine — a Python runtime with an optimised inference library, or whisper.cpp linked into
the application. The nearest product read during D1, a Tauri application with a Rust
backend, takes the second.

**References examined** — measured on the public five-minute sample, cycle 01, *D4*:

| Reference | What it does | What we keep from it |
|---|---|---|
| The Python engine of D2 (`faster-whisper`) | 26.8 % of the words differ; 36 % of the meeting's length on the processor; a voice detector that skips silence | The figure to stay level with; the detector, as a lead |
| whisper.cpp through its Rust binding, on the processor | 28.0 %; 82 % of the length on eight threads, 220 % on sixteen | One thread per physical core, never per logical one |
| The same, on the graphics card through Vulkan | 27.3 to 28.4 % over three ways to store the model; 9 to 11 % of the length | The engine for Fedora |

**Why the convention is not enough:** it names an engine, not how to hold one. A product on
three systems, each with a speech engine of its own, needs the second more than the first.

---

## Options considered

### Option 1 — The Python engine

Meets both thresholds as measured, and has the voice detector. It ships a Python runtime
beside a Rust program, on three systems, and its detector's library tries to send telemetry
(cycle 01, D2).

### Option 2 — Native Whisper on the processor only

One program, nothing beside it. Too slow on this laptop: 82 % of the meeting's length.

### Option 3 — Native Whisper, on the graphics card where there is one

One program. A tenth of the meeting's length on the decider's laptop, as exact as the Python
engine within what one run can tell. Needs Vulkan on the machine, and falls back to the
processor without it.

### Option 4 — Do nothing

Not available: D4 has no engine.

---

## Decision

**Option 3**, behind the interface of the diagram.

| Fixed here | Left open |
|---|---|
| The step — spans, context, running again, the transcript's file — is written once and knows no engine | The engines of Windows and macOS: a reading and a trial each, on the colleagues' machines |
| An engine answers one question: a span of sound, a language, a context — segments | A voice detector that skips silence: a lead, not tried |
| For Fedora: whisper.cpp through its Rust binding, built with Vulkan; the model `large-v3-turbo` stored on 8 bits, 874 MB | Where the model's file comes from and how the user is shown it before it is fetched |
| Threads: the physical cores | A smaller model for a machine without a graphics card |
| The transcript's header names the engine and the model, as the contract asks | — |

**D4's second criterion is restated** by the decider (2026-10-13): *at most 29 % of the words
differ* — D2's figure with two points of margin. Set at 27 %, D2's own result, it measured the
noise of a run: three ways to store the same model gave 27.3, 28.0 and 28.4 %.

---

## Success criterion

Read at 01-first-meeting-on-three-systems's closure, 2026-10-27: met

> We will consider this was the right call if, **by the end of cycle 01 (2026-10-27)**, D4 is
> accepted on Fedora with this engine, and if a second engine — any one — is added **without
> a change to the step**: only a new implementation of the interface, and a setting.

If the criterion is not met: the interface is redrawn around what the second engine needed,
before a third is written against it.

---

## Consequences

**Positive:** one program to ship; a transcript in a tenth of the meeting's length on a
laptop without a discrete graphics card; the engine replaceable per system.

**Negative and accepted debt:** a C++ library built with the module, and Vulkan's headers to
build it; a model of 874 MB to fetch and to keep; no voice detector — silence is transcribed
like the rest; exactness measured on one public sample of five minutes.

**Impacts on other modules or contracts:** none. `transcript/v1` already names the engine and
the model in its header.

**Rule to automate:** the same sheet for every engine — D4's criteria, on the same sample.

---

## Rejected alternatives

- **The Python engine**: as exact and fast enough, at the price of a second runtime on three
  systems and of a library that phones home.
- **The processor only**: fails D4's time criterion on the machine it must first work on.

---

## Amendment of 2026-12-14 — the graphics card on every system (D182, D183)

**Context.** Whisper ran on the card on Linux alone; on a Mac and on Windows it was built for the
processor (`scripts/release.sh`, before D182), at 82 % of the meeting's length against 9 to 11 % on
the card, the same words (*Decision*). The decider set the card as the default on every system,
the processor as the fallback where no card answers (cycle 16, 2026-12-13).

**Mac.** whisper-rs's `metal` feature: whisper.cpp built with Metal, its shaders inside the program
(`GGML_METAL_EMBED_LIBRARY`), linking Apple's frameworks alone. MacWhisper runs whisper.cpp on Metal.

**Windows — the problem.** whisper-rs-sys links Vulkan's loader by name (`vulkan-1.dll`), which a
graphics driver installs: a program that imports it does not start on a Windows without one — a
virtual machine, a server, a computer with Microsoft's basic display driver.

**Prior art.** llama.cpp's Windows build loads each backend as a library at run time and skips the
one that does not load (`ggml_backend_load_all`; kitokey-llm, `modules/install/windows/llm.py`).
Buzz and Handy ship Vulkan builds and fall back to the processor. Khronos's loader guide has an
application load `vulkan-1.dll` itself, from the system's folder.

**Options.**
1. *ggml's backends as libraries loaded at run time* (`GGML_BACKEND_DL`): what llama.cpp does.
   Measured on whisper-rs-sys 0.15.0 (#1634, 2026-12-14): its build forces `BUILD_SHARED_LIBS=OFF`
   (`build.rs:185`) and does not pass it from the environment, and a real build with
   `GGML_BACKEND_DL=ON` stops on « GGML_BACKEND_DL requires BUILD_SHARED_LIBS »
   (`ggml/src/CMakeLists.txt:189`). It also links `ggml-cpu` and `ggml-vulkan` as static libraries
   (`build.rs:309–326`), and whisper.cpp never calls `ggml_backend_load_all`: a fork of the crate,
   and libraries added to the package — the install module's.
2. *The linker's delayed load* (`/DELAYLOAD:vulkan-1.dll`, with `delayimp.lib`) and MSVC's
   delay-load hooks — chosen. `ggml_backend_vk_reg` runs as ggml builds its registry, even when no
   card is asked for, so without a loader the first call raises a structured exception that ggml's
   `catch` does not take (`/EHsc`): the hooks stand in. `__pfnDliNotifyHook2` loads `vulkan-1.dll`
   from the system's folder only (`LOAD_LIBRARY_SEARCH_SYSTEM32`, Khronos's loader guide), and
   where there is none gives the program's own module, which exports no Vulkan function;
   `__pfnDliFailureHook2` then answers `vulkan-1.dll`'s `vkGetInstanceProcAddr` alone, with one
   that says Vulkan cannot start (`VK_ERROR_INITIALIZATION_FAILED`): ggml registers no Vulkan
   device, whisper.cpp says « no GPU found » and hears on the processor. Any other library or
   function gets the helper's own failure. With a loader, every function resolves through it,
   whichever ggml calls by name (`modules/transcription/build.rs`, `src/loader.rs`).
3. *A processor build beside the Vulkan one*, chosen at start: twice the engine in the package and
   in the build's time, a second program for the install module and the certification kit to read.
4. *The program defines `vkGetInstanceProcAddr`*, the first choice, left: ggml calls two more
   Vulkan functions by name, `vkGetPhysicalDeviceFeatures2` and `vkCmdCopyBuffer`, seen in the
   zip's imports only on Windows CI (#1634), and any whisper.cpp to come may call another. A
   hand-written loader breaks at each; the delayed load does not.

**Success criterion.** By L1's merge, `windows-app.yml` shows the zip's program hearing on the
processor where Vulkan's loader is absent — on the runner, or in a Windows Server Core container —
and where it is present, and the certification kit passing what it passed before (D183).

**Reversibility.** Easy: one build script and one file of the module, on Windows with the `vulkan`
feature only.
