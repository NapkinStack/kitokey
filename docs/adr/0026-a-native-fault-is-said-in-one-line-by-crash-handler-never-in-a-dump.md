# ADR-0026 — A native fault is said in one line, by crash-handler, never in a dump; the card's driver is asked of Vulkan, by ash

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Proposed
- **Date**: 2026-12-24
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `transcription`, its two programs, `kitokey-transcription` and `kitokey-voices` (D267)
- **Reversibility**: easy — each library is called from one place, `src/fault.rs` and `src/card.rs`

---

```mermaid
flowchart LR
    E["whisper.cpp, sherpa-onnx,<br/>a graphics driver"]:::engine -->|"wrong address, abort"| H["crash-handler<br/>calls our function"]:::ours
    H --> L["one line, kitokey-fault:<br/>kind, code, module, offset"]:::line
    H --> S["the system ends the program<br/>as without this"]:::sys
    W["whisper.cpp runs<br/>on the card"]:::engine --> A["ash asks Vulkan<br/>for the driver"]:::ours
    A --> G["one line, kitokey-gpu:<br/>card, driver, version"]:::line
    classDef engine fill:#7c2d12,color:#fff
    classDef ours fill:#065f46,color:#fff
    classDef line fill:#1e3a8a,color:#fff
    classDef sys fill:#374151,color:#fff
```

**Legend** — brown: code that is not ours · green: what this decision adds · blue: a line on the program's error
stream · grey: the system.

## Context

- The engines are C++ (whisper.cpp, sherpa-onnx and its ONNX Runtime) and, on the graphics card, call a driver. When one of
  them stops the program, Rust sees nothing: the shell knows a signal or an exit code, never the place.
- [PDR-0014](../pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md), decision 4, closes
  the list of what an error report carries: the module and its offset, the card's name, its driver's name and version, and
  never a memory dump, which may hold a meeting.
- ggml gives the card's name. It writes the driver's name in a debug line only, without its version (read in the source,
  2026-12-24).

## Problem

With which code do the two programs learn where a native fault happened, and which driver they compute on, without a dump?

## Constraints

- Linux, Windows and macOS, with the same kinds on the three (cycle 20, D267).
- A handler runs in a program already broken: no memory taken, no lock.
- The program ends as it would have: same signal, same exit code.
- A licence GPL-3.0 accepts.
- `kitokey-transcription` starts where Vulkan has no driver, and on Windows where its loader is absent (ADR-0003, D183).

---

## Prior art

**Dominant convention of the field:** a crash writes a *minidump*, a copy of part of the memory, often from a second process,
and a server reads it.

**References examined** *(the first three read by the cycle's framer, the others for this decision, 2026-12-24)*:

| Reference | What it does | Applicable here? |
|---|---|---|
| [Crashpad](https://github.com/chromium/crashpad/blob/main/doc/overview_design.md) | A second process photographs the one that failed and writes a minidump | No: a dump may hold a meeting |
| [Sentry's native reporting for Rust](https://docs.sentry.io/platforms/rust/native-crash-reporting/) | « captures these native crashes as minidumps and sends them » | No: the same |
| [Windows Error Reporting's local dumps](https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps) | Dumps, asked by a registry key | No: the same, and Windows alone |
| [crash-handler](https://github.com/EmbarkStudios/crash-handling) 0.8.1 | Calls our own function on a fault, on the three systems; the dump is another crate's | **Yes**, alone |
| [signal-hook-registry](https://docs.rs/signal-hook-registry/1.4.8/signal_hook_registry/constant.FORBIDDEN.html) 1.4.8 | Runs a function on a signal, but refuses `SIGSEGV`, `SIGILL` and `SIGFPE` | No: they are the faults to catch |
| [ash](https://github.com/ash-rs/ash) 0.38.0 | Vulkan's declarations in Rust, generated from its registry | **Yes**, for the driver |

**Why the convention is not enough**: a minidump holds the stacks, where words of the meeting may be. The person was promised
that no report holds one (PDR-0014).

---

## Options considered

### Option 1 — crash-handler and ash, each behind one file of ours

- Advantages: the three systems' ways of catching a fault are written and tested by others; no dump code enters the program.
- Drawbacks: finding the module, the caller of an abort and writing the line stay ours, 588 lines for the three systems.
- Cost of getting out: `src/fault.rs` and `src/card.rs`; the lines' form does not change.

### Option 2 — our own handlers and our own declarations of Vulkan

- Advantages: no dependency.
- Drawbacks: signals with their alternate stacks, Windows exceptions and Mach ports to write and keep; Vulkan's structures copied
  by hand, where one wrong field reads the wrong memory without a word.
- Cost of getting out: the same two files.

### Option 3 — Do nothing

- The report says that the program stopped, not where: a driver's fault is never told from an engine's.

---

## Decision

**Option 1.** What is hard to get right on three systems, catching the fault and Vulkan's declarations, is taken from libraries
that do only that. What is left to us is small and tested.

| Library | Version | Licence | Used for | Downloads in 90 days ([crates.io](https://crates.io), 2026-12-24) |
|---|---|---|---|---|
| crash-handler, with crash-context | 0.8.1 | MIT or Apache-2.0; MIT | Being called on a fault | 3,070,129 |
| ash, no default feature | 0.38.0 | MIT or Apache-2.0 | The driver's name and version | 30,030,264 |
| libc | 0.2 | MIT or Apache-2.0 | The system's calls, Linux and macOS | not read |
| mach2 | 0.6 | BSD-2-Clause, MIT or Apache-2.0 | The same, macOS | not read |

Each can be used in a GPL-3.0 program; their texts are in both `THIRD-PARTY-NOTICES.html`, but for ash's, in the
transcription's alone: the voices do not ship it.

- **ash links nothing by itself**: its features `linked` and `loaded` are off. It is given the `vkGetInstanceProcAddr`
  whisper.cpp's build already links, delayed on Windows (`src/loader.rs`). It is asked only once whisper.cpp says it runs
  on the card, and `vkCreateInstance` is looked for before ash is, since ash stops the program on a function that is missing.
- **On a Mac** the driver is Metal, a part of the system: its version is the system's.
- **What cannot be told is `?`**, two cards of one name with two drivers included: never a guess.

**The system is given no memory either** (the coordinator, 2026-12-24: the criterion is read in its strong sense). What each
system keeps by itself of a program that stopped:

| System | By default | What is done |
|---|---|---|
| Linux | The kernel hands the memory to systemd-coredump or Apport, which keep it | `PR_SET_DUMPABLE` at 0 when each program starts, before a model is loaded: the kernel stops before it calls them ([`coredump_skip`](https://github.com/torvalds/linux/blob/v6.17/fs/coredump.c)). Measured with systemd-coredump: nothing kept, the same signal. Apport: read in its source, not run |
| Windows | No local dump: [`LocalDumps`](https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps) « is not enabled by default ». Windows Error Reporting may send one: none at the *Required* level of diagnostic data, the default; at *Optional*, chosen by the person, the memory, « which may unintentionally contain user content » ([Microsoft](https://learn.microsoft.com/en-us/windows/privacy/configure-windows-diagnostic-data-in-your-organization)) | Nothing: said here |
| macOS | Not verified: Apple's page on what a crash report holds could not be read | Nothing: said here |

*(all read 2026-12-24)* A limit of 0 on the size of a dump (`RLIMIT_CORE`) was tried and left out: the kernel does not enforce
it for a dump handed to a program (`core(5)`). systemd-coredump follows it; [Apport](https://github.com/canonical/apport/blob/main/data/apport)
puts the memory in its report whatever it is. The price of `PR_SET_DUMPABLE`: a debugger attaches to either
program, once it runs, only with the administrator's rights.

### Deviation from the convention

- **Expected user value**: a fault is located without a word of the meeting leaving the program's memory.
- **How we will observe it**: the tests provoke each fault in an empty folder and fail if anything but the one line is left.

---

## Success criterion

> We will consider this was the right call if **CI provokes a memory fault and an abort in the transcription's programs on
> Linux, Windows and macOS, and each leaves its one line with the right module, and no dump** is observed before **2027-01-31**.

What we do if it is not: correct the system concerned in `src/fault/`; if crash-handler itself is the cause, option 2 for that
system alone.

---

## Consequences

**Positive:** the place of a fault and the driver are known; what is added costs less than the voices' bench can measure: median
19.02 s before and 18.92 s after, on runs that differ from one another by 1.0 to 1.3 s (three runs of each, side by side,
2026-12-24).

**Negative and accepted debt:**

- A module and an offset are not a function's name: a command finds it from the version's symbols (D262).
- Two sentences that are not ours may stand beside the line, as before it: glibc's on a damaged heap (« free(): invalid
  size »), before; Rust's on a full stack, after. Neither holds a word of the meeting. The shell looks for the line by its
  name, never for the last one (D261).
- An abort's caller is found by the unwinder, which the list of calls a signal's handler may make does not hold: used for an
  abort alone, which the program asked for itself, never for a wrong address.
- Not seen yet: a real card through the whole program; on Windows and macOS, only the types are checked until CI runs the tests.

**Impacts on other modules or contracts:** none now. The shell reads the two lines in D261; until then it may show the last
one as the reason of a failure.

**Context files this changes:** `modules/transcription/AGENTS.md`.

**Rule to automate:** `tests/fault.rs` and `voices/tests/fault.rs` hold the line and the absence of a dump; the tests of
`src/card.rs`, the driver's line and a Vulkan that is absent; `tests/notices.rs`, the licences.

---

## Rejected alternatives

- **A minidump kept on the computer and never sent**: the file would still hold the meeting, outside its folder, where
  deleting the meeting leaves it.
- **The driver's name read in ggml's debug log**: it has no version, and its form is ggml's to change.
- **`vulkaninfo`**: a program most computers do not have.
