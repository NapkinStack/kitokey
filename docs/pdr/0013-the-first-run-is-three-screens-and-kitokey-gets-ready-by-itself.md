# PDR-0013 — The first run is three screens, and Kitokey gets ready by itself while the person records

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — on the decider's word of 2026-12-18 in their conversation with the coordinator, on the
  decider's own review of the first run (2026-12-18) and an independent UX audit of it the same day. Written by the
  framer of cycle 19. The decider's approval of the pull request that carries it records it.
- **Date**: 2026-12-18
- **Decision makers**: the decider, `@napkinstack-admin`
- **Amends**: [PDR-0011](./0011-diarization-is-an-engine-the-person-chooses-like-the-others.md) decision 1 where it
  has the first run offer an engine for the voices: the first run asks no engine question (decision 2 below).
- **Amended, 2026-12-19**: decision 1 and the first criterion, by the decider on the coordinator's recommendation
  (cycle 19, D221): the first screen says the default models' total size, and nothing is downloaded before its
  « Download (x GB) » is pressed; « Skip » downloads nothing. App Review asks an app that downloads resources at its initial
  launch to say their size and to ask first ([4.2.3 (ii)](https://developer.apple.com/app-store/review/guidelines/)).
  The same on the three systems.
- **Modules affected**: `shell` (the first run, Settings' entry to run it again, the sidebar while models arrive).

> The PDR describes **what the product must do and why**, never its implementation.

```mermaid
flowchart LR
    I["Installed,<br/>first start"]:::start --> P["1 · The promise<br/>models downloaded on a click"]:::screen
    P --> T["2 · The sound<br/>checked by itself"]:::screen
    T --> R["3 · Ready"]:::screen
    R --> A["Record"]:::act
    R --> X["Try on a sample"]:::act
    P -. "skip" .-> R
    T -. "skip" .-> R
    P -. "in the background" .-> D["Default models<br/>downloading, cancellable"]:::bg
    D -. "until done" .-> S["Sidebar: what is left,<br/>« you can already record »"]:::bg
    classDef start fill:#374151,color:#fff
    classDef screen fill:#1e3a8a,color:#fff
    classDef act fill:#065f46,color:#fff
    classDef bg fill:#92400e,color:#fff
```

**Legend** — grey: the start · blue: the three screens · green: what the person does next · amber: what runs in the
background and outlives the first run. Dotted: optional or in the background.

---

## User problem

A professional installs Kitokey during a trial to record their next client call. The first run today asks who
writes the summaries before anything has been recorded, shows `qwen3:8b` and `http://localhost:11434/v1` under
« Details », warns « Key missing » in orange, and asks the person to declare « It works » after the sound test. The
summaries need Ollama, a program of its own, unless a 5 GB model was downloaded by a click (the decider's review,
`wizard1`, `wizard2`, 2026-12-18). The decider's own proposal was five steps; the audit showed that every step
added delays the first summary, which decides the trial.

## Goal

From the first start, the person can record at once, and Kitokey is ready to transcribe, tell the voices apart and
write the minutes on this computer without the person downloading or installing anything.

## Out of scope

- A question about confidentiality: for the buyer PDR-0009 names, the answer is always yes; this computer is the
  silent default and a service is chosen in Settings.
- Choosing an engine, a channel to share to, or what happens after a recording: offered where they make sense,
  in Settings, at the first « Partager », after the first recording.
- How models arrive and from where: [ADR-0025](../adr/0025-kitokey-runs-its-own-engines-and-fetches-their-default-models-itself.md).

---

## Prior art

| Product / reference | Solution chosen | What we keep from it |
|---|---|---|
| Apple HIG, [Onboarding](https://developer.apple.com/design/human-interface-guidelines/onboarding) (read 2026-12-18) | « design a flow that's fast, fun, and optional »; « Postpone nonessential setup flows or customization steps »; « Provide reasonable default settings so most people can immediately start »; a skipped flow « easy for people to find if they want to view it later » | Three screens, each skippable, run again from Settings, defaults that work |
| Apple HIG, [Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators) (read 2026-12-18) | « When possible, use a determinate progress indicator »; « If people can interrupt a process without causing negative side effects, include a Cancel button » | The downloads' progress said in size, cancellable |
| NN/g, [mobile app onboarding](https://www.nngroup.com/articles/mobile-app-onboarding/) — *cited by the audit, not reopened* | The shortest way to the task; settings deferred | No engine question before the first recording |
| Superwhisper, MacWhisper — *product knowledge, not reopened* | The local model downloaded at first run, no third-party tool | The default models arrive by themselves |
| Zoom « Test speaker and microphone », Krisp — *product knowledge* | The sound test reads the level itself | Validated when both meters moved, no « It works » to declare |
| WCAG 2.2, [2.2.2 Pause, Stop, Hide](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide.html) — *cited by the audit* | Motion over 5 s can be stopped | The illustration's animation stops, and respects reduced motion |

**The convention the user already knows**: a short, skippable welcome; the app usable at once; long downloads in
the background with their progress.

---

## Options considered

| Option | What the user experiences | Cost | Chosen? |
|---|---|---|---|
| Do nothing | An engine question, technical details, a download to click, a test to declare | 0 | No |
| Five steps (the decider's first proposal: use, configuration, sound, after a recording, sharing) | Two questions whose answer is known or not yet understood, before any value | M, and a longer path | No: the audit, accepted by the decider |
| **Three screens** | The promise, the sound, ready; everything else at the moment it is needed | M | **Yes** |

## Decision

1. **Three screens**: (1) **the promise** — everything stays on this computer — and the default models'
   total size, downloaded in the background once « Download (x GB) » is pressed (amended 2026-12-19), said in
   positive words: « You can already record: the transcript starts as soon
   as the engine is ready »; (2) **the sound**, checked by itself: once both meters moved, the check turns green and
   the button reads « Continue »; (3) **Ready**: record, or try Kitokey on a sample.
2. **No question about confidentiality, engines, sharing or what happens after a recording.** « Change what happens
   after a recording » is offered under the first summary; « Add a channel » at the first « Partager ».
3. **Every screen can be skipped**, and the first run can be run again from Settings.
4. **The downloads outlive the first run**: until they end, the sidebar says what is left and that recording
   already works; each can be cancelled. Nothing waits on them but the step that needs its model.
5. **The first screen's illustration** is the mock-up's « Direction 1 » (sound bars of two voices and a document
   marked K), drawn in the app's own voice colours (PDR-0008 decision 1: « Vous » blue, « Les autres » teal in the
   light theme and golden amber in the dark one); its animation stops by itself and follows reduced motion.

---

## Expected behaviour

**Business rules:** recording never waits on a download; a skipped screen leaves its default working; the first
run says nothing of a host, an address or a model file.

**Acceptance criteria** *(cycle 19 holds them: D226, D227)*:

- [ ] Given a first start with no model on disk, when the first run opens, then it is three screens, the first
  says the default models' total size and downloads them only once « Download (x GB) » is pressed (amended
  2026-12-19), and none of them asks an engine, a confidentiality or a
  sharing question
- [ ] Given the sound screen, when both meters have moved, then the check is shown done without any button pressed
- [ ] Given any screen, when « Skip » is pressed, then the next is shown or the window opens ready, and Settings can
  run the first run again
- [ ] Given downloads still running after the first run, when the window is shown, then the sidebar says what is left
  and that recording works, until they end
- [ ] Given reduced motion, when the first screen is shown, then its illustration does not move; otherwise it stops
  within 5 s

---

## Success criterion

> We will consider this was the right call if **by 2027-03-31 a tester or buyer who installed Kitokey on a computer
> without Ollama gets their first minutes without a download or install of their own, and the first run's median
> time to « Ready » on the e2e is under one minute**.

How it is observed: the shell's e2e; testers' answers on the Windows and macOS builds (the cycle that carries the testers' trials); issues.

Read at 20-kitokey-complete-for-the-stores's closure, 2026-12-27: missed so far. On macOS a trial was asked for (D140, #426)
and not answered; on Windows none was. The first run's median time to « Ready » is not measured by the e2e yet: it waits for that
measure, not for a tester, and is a candidate for the next framing. The testers' part moves to the cycle that carries their trials.
Due, unchanged: **2027-03-31**.

If the criterion is not met: the step that held people is read with their words, by a new PDR.

---

## Removal condition

> This decision will be removed if **Kitokey's package carries its default models**, in which case the first
> screen no longer downloads and the first run may shrink to two screens.

---

## Impacts

- **Existing users**: none; the first run shows once, and again only from Settings.
- **Modules and contracts**: `shell` only; no contract.
- **Support and documentation**: `docs/support.md` stops saying that Ollama is needed; `docs/privacy.md` says the
  first start's downloads (ADR-0025).
- **Data**: about 6 GB of models in the user's data folder after the first start (Whisper large-v3 turbo 874 MB,
  Qwen3-8B 5.0 GB, the voices' files), each deletable in Settings.
