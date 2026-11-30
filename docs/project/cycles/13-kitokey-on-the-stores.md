---
goal: "Kitokey is on sale where it pays: on the Microsoft Store, certified, with its trial and its listing of today's screens; on the Mac App Store, sandboxed, its trial and its purchase through StoreKit, on TestFlight — and its e2e and its speed can be trusted to ship"
status: proposed          # accepted during cycle 12: stays proposed until cycle 12's closure starts it (C5)
accepted_on: 2026-11-29   # the decider's approval of this pull request (#1385), relayed by the coordinator; starts at cycle 12's closure
appetite_days: 5          # the decider, 2026-11-29: less than a week
start: 2026-12-03         # cycle 12's closure
end: 2026-12-08           # start + appetite; ADR-0022's success criterion reads 2027-01-31
deliverables:
  - id: D102
    title: "The package for the Microsoft Store carries Kitokey's real identity, updates and licenses through the Store, and passes Microsoft's certification kit"
    module: install
    state: ready          # carried from cycle 12 under its id if not accepted there; its criteria as cycle 11 wrote them
    acceptance:
      - "Given the identity Partner Center shows once the name is reserved, when CI builds the MSIX, then its `Identity` and `PublisherDisplayName` are Partner Center's, read from `identity.json` with no placeholder left — the build fails on one —, and the package installs, upgrades and is removed in CI as D54 already proves with the test certificate; held by CI's Windows job"
      - "Given the MSIX build, when it is made, then cycle 07's self-updater is off in it — the Store updates the package —, and its trial is the app's own — PDR-0005's rule, held by D83's counter, the Store's trial set to « Unlimited » in Partner Center and the Store selling the licence (the decider, 2026-11-20: « essai (a) ») —; held by a test of the build, each switch read from the built package"
      - "Given that package, when it is built, then its size is recorded with the commit in a file of the repository, the baseline every later threshold reads; and when the Windows App Certification Kit runs on it in CI, every required test passes, its report kept with the run — half a day first proves the kit runs on CI's runner; a test it cannot run headless is named in the sheet with why, never skipped silently"
  - id: D139
    title: "On macOS, the trial and the purchase are the Mac App Store's: a « 14-day Trial » at Tier 0 and the unlock through StoreKit, said before the trial starts; the meetings never locked (PDR-0010)"
    module: shell
    state: proposed
    acceptance:
      - "Given Kitokey from the Mac App Store and no purchase, when it starts the first time, then it says, before the trial starts, its duration, what stops when it ends and the price of the unlock (App Review Guidelines 3.1.1); when the user starts the trial, the « 14-day Trial » item at Tier 0 is bought through StoreKit, and recording is allowed for 14 days from that purchase; held by the shell's tests against StoreKit's test configuration, the date stood in"
      - "Given the trial ended and no unlock, when a recording is asked for, then it is refused with the unlock offered, and every meeting already made opens, plays and exports as before (PDR-0001); given the unlock bought or restored, then recording is allowed, with no key and nothing sent by Kitokey; held by the window's e2e with StoreKit stood in, never in a release build"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: proposed
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D137
    title: "The Store's screenshots show today's Kitokey: the four views of each language made again by the e2e after cycle 12's redesign"
    module: shell
    state: proposed
    acceptance:
      - "Given the window of cycle 12, when `store_shots` runs, then its four screenshots per language — D103's views — are made again at the size Microsoft asks, with meetings made for the e2e and no « — » in what they show (#1374), and `docs/store/listing.md` names them in their order; held by the test of D103 that checks their count and size"
  - id: D104
    title: "The shell's e2e can be trusted: a red names a defect, not the machine"
    module: shell
    state: ready          # deferred at cycle 11's closure; re-entered under its id, criteria unchanged
    acceptance:
      - "Given tauri-driver's ports, when two e2e run on the machine, then none takes the other's port (#943); given an exception in `main()`'s inline checks, then it is one FAIL named by its check and the checks after it still run (#957); held by tests of the harness, red on today's main"
      - "Given the e2e of every attest of the cycle, kept one file per attest, when the attests run after this deliverable's last fix are read — at least 30, or all of them up to the cycle's end, their count stated —, then the failure rate of each check on commits where it passed on another run, nothing changed, is under 2 %; the count and the method that counts it are written in the sheet; a flaky check found on the way is named, filed and quarantined with a date (`tests.md`), never skipped"
  - id: D105
    title: "Kitokey's speed is measured on the release package, and held by budgets"
    module: shell
    state: ready          # deferred at cycle 11's closure; re-entered under its id, criteria unchanged
    acceptance:
      - "Given the release package on Linux, when the baseline runs alone — in a window the coordinator plans with the queues empty, so that it neither measures their load nor takes D104's attests' machine —, then it records the cold start to the window drawn, the memory at rest — the shell's and its web view's proportional set size —, and the time to open a meeting's page with a transcript of an hour, each the median of ten runs, written with the commit and the machine in a file of the repository"
      - "Given the baseline, when the budgets are set, then each is the baseline plus a margin said with its reason, set against RAIL's 100 ms response and Apple's 400 ms launch to first frame, each source cited; the measure runs on the release pull request, alone, and fails it when a budget is exceeded; held by that run red on a change slowed on purpose"
---

# Cycle 13 — Kitokey on the stores

> The framework's words: `.nstack/handbook/glossary.md`.

Framed by ines, 2026-11-29, from lina's gap analysis (`kitokey-team/cycle13-store-gap.md`,
2026-11-29), ADR-0022 and PDR-0010 (2026-11-29, the Mac App Store spike's result), PDR-0001, PDR-0004, cycle 11's file. On the decider's word of 2026-11-29, relayed by the
coordinator: macOS and Windows are what pays; both are framed and advanced from now on. Stays `proposed`; accepted
during cycle 12, it gains `accepted_on` and starts at cycle 12's closure (framing §3).

## Goal

Cycle 12 made Kitokey simple and beautiful; nothing of it is sold yet. Windows waits on its account and its submission,
macOS on everything ADR-0022 decided. This cycle puts both on sale, and makes the release trustworthy enough to ship
often: the e2e's rate of false reds, the speed held by budgets.

```mermaid
flowchart LR
    A["Apple account<br/>(Apple's validation awaited)"]:::person --> N["D134 built for the Mac App Store<br/>(cycle 12)"]:::c12
    N --> T["D140 on TestFlight, submitted"]:::build
    Q["D139 trial and purchase<br/>through StoreKit"]:::build --> T
    G["Paid Apps agreement<br/>(the decider)"]:::person --> T
    W["Partner Center validated<br/>(ticket open)"]:::person --> I["D102 identity, size"]:::build --> S["Submission<br/>(the decider)"]:::person
    C["D137 screenshots of today"]:::build --> S
    classDef person fill:#7c2d12,color:#fff
    classDef c12 fill:#374151,color:#fff
    classDef build fill:#065f46,color:#fff
    classDef blocked fill:#1e3a8a,color:#fff
```

**Legend** — brown: a person's gesture, the dependency it dates · grey: cycle 12's (its amendment) · green: built in
this cycle. D104 and D105 stand apart: no
dependency.

## Deliverables

**Five days** (the decider, 2026-11-29): the scope is cut to fit, never the appetite (framing playbook). **D102, D137,
D139 and D140 are P1**: the cycle's criteria. **D104 and D105 are P2**: in the cycle, built only if the time remains once
the P1 items are merged. *(framer, to confirm.)*

**The Apple account** was created by the decider on 2026-11-29 and is waiting for Apple's validation: a dated
dependency, as Partner Center's is for D102. Once validated, it is enough for the Mac App Store's upload; no gesture on the
certificates is possible before then.

### D102

Cycle 11's, carried. Its first two criteria wait on the Partner Center account, whose validation is in progress since a
few days, a support ticket open (the coordinator, 2026-11-29): `identity.json` stays a placeholder until then. The
submission itself is the decider's gesture after D102 and D137 (*What needs a person*); Microsoft's certification is a
dependency, not a deliverable: the team cannot finish it alone.

### D139, D140

The Mac App Store, decided by the decider on 2026-11-29 on the spike's result: [ADR-0022](../../adr/0022-macos-sold-through-the-mac-app-store.md)
and its trial, [PDR-0010](../../pdr/0010-on-macos-a-14-day-trial-through-the-mac-app-store.md). Split by module: the trial and the purchase in `shell`, the submission in `install`. Apple sells,
licenses and updates: no key, no updater, no merchant (2.4.5 vi and vii). The trial is time-based (3.1.1). The models'
download after installation is the review's risk (2.4.5 iv): D140's notes say why, and App Review answers it. D140's
upload needs the Apple account validated and the Paid Apps agreement signed: until then, the run says the step not run.

### D137

D103 (accepted, cycle 11) made the screenshots; cycle 12 changed the screens they show *(assumption, lina's: every
screen)*. The listing's text is merged (456e6fdf); the privacy policy is published on kitokey.com.

### D104, D105

Deferred at cycle 11's closure, re-entered under their ids. D105's baseline runs in a window the coordinator plans, the
machine alone.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D102 | The decider | Once Partner Center validates the account (« Manual reviews typically take 2–5 business days », [Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), read 2026-11-29): *Apps and games* → *New product* → *MSIX or PWA app* → the name → *Check availability* → *Reserve product name* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/reserve-your-apps-name), read 2026-11-29); the app → *Product management* → *Product identity*: send the coordinator the three `Package/…` values ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/view-app-identity-details)); *Pricing and availability*: 69 € (PDR-0009), *Free trial* → *Unlimited* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/price-and-availability)) |
| D102, D137 | The decider | The submission: the product's *Product release* → *Start submission*; the listing in French and English, the privacy policy's address; then *Submit for certification* on the *Application overview* page ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/create-app-submission), read 2026-11-29). Paste `install/windows/certification.md`'s notes in *Notes for certification* |
| D134 (cycle 12), D139, D140 | The decider | The Apple account is created (2026-11-29), Apple's validation awaited; once validated, in App Store Connect: the Paid Apps agreement (*Agreements, Tax, and Banking*), the app's record with its bundle identifier, D139's two in-app purchases (« 14-day Trial » at Tier 0, the unlock at PDR-0009's price), and the API key for CI — the literal paths read on Apple's pages before they are sent |

## Out of scope

- A direct sale on macOS beside the Mac App Store: a second build and a second licence, only if App Review refuses the
  models' download.
- A server of Kitokey's: none, as ADR-0017 held and ADR-0022 keeps.

## Later

- Linux, Ubuntu 24.04 and Debian 13: an apt source with updates (a Launchpad PPA, or an apt repository signed by us). Free:
  it does not pay. See the open question.

## Open questions

**Blocking:** none for the cycle's criteria. Apple's validation of the account and Partner Center's are dated
dependencies (*Deliverables*).

**Not blocking:**
1. Whether App Review accepts the models downloaded after installation (2.4.5 iv): known at D140's first review.
2. The order of the P1 items within five days, should Apple's or Partner Center's validation come late *(framer, to
   confirm)*.
3. Ubuntu/Debian: in this cycle (a PPA is a person's account on Launchpad and a packaging job), or later? Not verified
   today: Launchpad's menu paths.
4. `kitokey-capture`'s `cpal` loopback in the sandbox: the spike proved Apple's process tap, not `cpal`'s use of it — D134's author checks it first.

## Closure

<at the end>
