---
goal: "Kitokey is on sale where it pays: on the Microsoft Store, certified, with its trial and its listing of today's screens; on the Mac App Store, sandboxed, its trial and its purchase through StoreKit, on TestFlight — and its e2e and its speed can be trusted to ship"
status: closed            # accepted on 2026-11-29 during cycle 12; started by cycle 12's closure, 2026-12-04 (C5); closed early on 2026-12-07
accepted_on: 2026-11-29   # the decider's approval of this pull request (#1385), relayed by the coordinator; starts at cycle 12's closure
appetite_days: 5          # the decider, 2026-11-29: less than a week
start: 2026-12-04         # cycle 12's closure, at its circuit breaker
end: 2026-12-09           # start + appetite; ADR-0022's success criterion reads 2027-01-31
outcome: shipped          # closed early, 2026-12-07: what is delivered ships; the Store deliverables, waiting on validations outside the team, deferred
ended_on: 2026-12-07
deliverables:
  - id: D102
    title: "The package for the Microsoft Store carries Kitokey's real identity, updates and licenses through the Store, and passes Microsoft's certification kit"
    module: install
    state: deferred       # at the early closure, 2026-12-07: Partner Center's validation of the account, outside the team, not given: its identity and the submission wait on it; comes back under its id once it is given
    acceptance:
      - "Given the identity Partner Center shows once the name is reserved, when CI builds the MSIX, then its `Identity` and `PublisherDisplayName` are Partner Center's, read from `identity.json` with no placeholder left — the build fails on one —, and the package installs, upgrades and is removed in CI as D54 already proves with the test certificate; held by CI's Windows job"
      - "Given the MSIX build, when it is made, then cycle 07's self-updater is off in it — the Store updates the package —, and its trial is the app's own — PDR-0005's rule, held by D83's counter, the Store's trial set to « Unlimited » in Partner Center and the Store selling the licence (the decider, 2026-11-20: « essai (a) ») —; held by a test of the build, each switch read from the built package"
      - "Given that package, when it is built, then its size is recorded with the commit in a file of the repository, the baseline every later threshold reads; and when the Windows App Certification Kit runs on it in CI, every required test passes, its report kept with the run — half a day first proves the kit runs on CI's runner; a test it cannot run headless is named in the sheet with why, never skipped silently"
  - id: D121
    title: "A meeting's page is recomposed: its actions in words in one bar, « Partager » always there with the export to PDF and Markdown, « Refaire » a menu with its versions, the summary and the transcript as tabs, the rest folded in « Détails »"
    module: shell
    state: accepted          # carried from cycle 12 under its id on the decider's word of 2026-12-04, its criteria unchanged
    acceptance:
      - "Given a meeting's page, when it is drawn, then one bar of actions holds « Partager ▾ », « Agenda (n) » once a date is found, « Refaire ▾ » and « ⋯ », each with its words and its icon — no action of the bar is an icon alone, its accessible name beginning with its visible words (WCAG 2.5.3) —; the focus order is the sidebar, the page's header and its actions, the tabs, the content; held by the e2e and axe-core, in both languages and themes"
      - "Given a meeting with a summary, when « Partager » opens, then it offers its channels — with none, « Ajouter un canal », opening the channel's form in a sheet of the page, not Settings —, « Copier », « Exporter en PDF » and « Exporter en Markdown », which write the file through `exporting/v1` (D108, D109) where the user chooses; a confidential meeting's sends are asked again as PDR-0007 says; a send is said once (#1252); held by the e2e, the file's first bytes read"
      - "Given the redo controls of today — « Refaire avec X », « Revenir à la version précédente (X) » and its explanation, on each card —, when « Refaire ▾ » opens, then it offers « Refaire… », opening a dialog with the engine card (D122), and « Versions », listing the kept ones; going back to a version says it in a toast with « Annuler »; « Refaire avec » never names the engine that already made the version shown; held by the e2e"
      - "Given a summary or a transcript with a kept version (D113), when « Versions » opens, then each version shows with its line of provenance — when it was made, its engine and its model, how long it took, its cost when known (D93, D97) —, and can be seen, made current, or deleted after a confirmation, « Annuler » focused, its button destructive (PDR-0008); the current one cannot be deleted; held by the e2e, the files on disk read after each gesture"
      - "Given a window narrower than 1400 px, when the page is drawn, then the summary and the transcript are two tabs — « Compte rendu », « Transcription », WAI-ARIA's tabs pattern —; at 1400 px and more, side by side; each card keeps its line of provenance — when, engine and model, how long, cost when known (D93, D97) —; the context, the spoken language and the folder live in « Détails de la réunion », folded; « Confidentielle » is a pill of the header, violet with the lock (PDR-0008); the player shows only when its audio plays; a failure is said in one banner above the tabs; at 420 px the player and the tabs are in the first screen; held by the e2e at 420, 1100 and 1920 px"
      - "Given « Mettre à la corbeille » in « ⋯ », when it is chosen, then a dialog asks « Mettre cette réunion à la corbeille ? », says what goes and that it can be restored, « Annuler » focused, its confirm button destructive (PDR-0008); held by the e2e, Escape keeping the meeting"
  - id: D127
    title: "Finding a meeting by what was said: a search in the summaries and the transcripts, its passages shown, a result opening the meeting at its line"
    module: shell
    state: accepted          # carried from cycle 12 under its id on the decider's word of 2026-12-04, its criteria unchanged
    acceptance:
      - "Given meetings whose summaries and transcripts hold a word, when it is typed in the search (the sidebar's, or Ctrl+K once D128 is merged), then the results are grouped — « Titres », « Comptes rendus », « Transcriptions » —, each with its passage, the word marked, and the transcript's with its time; Enter opens the meeting scrolled to that line, the player cued there; held by the e2e"
      - "Given 500 meetings of an hour, made for the test, when a word is searched, then the first results show within the budget D105 sets for an interaction, measured on the release package; the method — a scan of the files or an index — chosen by that measure and written in D127's section"
      - "Given a meeting without a title of its own, when its summary exists, then its row and its page take a title from the summary's first highlight, marked as Kitokey's, the date as its subtitle; the user's own title wins; held by the e2e"
  - id: D128
    title: "Kitokey by the keyboard: a set of shortcuts, a sheet that lists them, and a command palette"
    module: shell
    state: accepted          # carried from cycle 12 under its id on the decider's word of 2026-12-04, its criteria unchanged
    acceptance:
      - "Given the window, when its shortcuts are pressed, then Ctrl+R records or stops, Ctrl+K opens the palette, Ctrl+F searches in the page, Ctrl+, opens Settings, Ctrl+Shift+C copies the summary, Esc goes back, J and K go to the next and previous meeting, « ? » opens the sheet that lists them; each shown in its menu entry and its tooltip; none taken while a field has the focus; held by the e2e, each shortcut pressed"
      - "Given the palette (Ctrl+K), when a word is typed, then it lists the actions that match — Enregistrer, Partager vers…, Refaire, Exporter, a section of Settings — and the meetings D127 finds, moved through by the arrows, Enter acting; it follows WAI-ARIA's combobox pattern; held by the e2e and axe-core"
  - id: D131
    title: "Each line of a transcript says who spoke, named by the user: a name given to one line, or to a voice everywhere"
    module: shell
    state: accepted          # carried from cycle 12 under its id on the decider's word of 2026-12-04, its criteria unchanged
    acceptance:
      - "Given a meeting's transcript, when the user names the speaker of one line, then that line takes the name, written as `transcript/v1` lets the shell write it (#1251); when they name a voice, every line of that voice takes it (`speakers.json`); a redo keeps both, as the contract's key says; held by the e2e and the shell's tests"
  - id: D134
    title: "The macOS app is built for the Mac App Store: sandboxed, its entitlements each with its reason, signed for distribution and uploaded by CI — the chain proven today without the account, the upload waiting on it"
    module: install
    state: deferred       # at the early closure, 2026-12-07: Apple's validation of the account, outside the team, not given: nothing can be signed or uploaded before it; comes back under its id once it is given
    acceptance:
      - "Given CI's macOS job, when `macos-app.yml` builds the app, then it is sandboxed with the entitlements of a file of the repository — `com.apple.security.app-sandbox`, `com.apple.security.device.audio-input`, `com.apple.security.network.client`, and no other unless its reason is written —, each with its reason beside it, `codesign -d --entitlements :-` shows exactly those, and its `Info.plist` carries the microphone's and the system sound's usage sentences in Kitokey's words; held by CI's macOS job"
      - "Given the sandboxed app, when it starts on CI's runner, then its process lives 10 s without a crash and its helper programs start inside the sandbox; the microphone and the system's sound actually recorded by Kitokey in the sandbox are a person's, on the TestFlight build (*What needs a person*); held by CI's macOS job"
      - "Given an Apple distribution identity, its provisioning profile and App Store Connect API key secrets, when they are set, then the job signs the app with them, packages it with Xcode's tools as App Review 2.4.5 (ii) asks, and uploads it to App Store Connect, the build number with the commit in the run's summary; proven without the account by an identity the run makes, the signature checked with `codesign --verify --deep --strict`; when the secrets are not set, the upload is named in the run's summary as not run, and why; held by CI's macOS job"
  - id: D139
    title: "On macOS, the trial and the purchase are the Mac App Store's: a « 14-day Trial » at Tier 0 and the unlock through StoreKit, said before the trial starts; the meetings never locked (PDR-0010)"
    module: shell
    state: deferred       # at the early closure, 2026-12-07: Apple's validation of the account and the Paid Apps agreement, outside the team, not given; comes back under its id once it is given
    acceptance:
      - "Given Kitokey from the Mac App Store and no purchase, when it starts the first time, then it says, before the trial starts, its duration, what stops when it ends and the price of the unlock (App Review Guidelines 3.1.1); when the user starts the trial, the « 14-day Trial » item at Tier 0 is bought through StoreKit, and recording is allowed for 14 days from that purchase; held by the shell's tests against StoreKit's test configuration, the date stood in"
      - "Given the trial ended and no unlock, when a recording is asked for, then it is refused with the unlock offered, and every meeting already made opens, plays and exports as before (PDR-0001); given the unlock bought or restored, then recording is allowed, with no key and nothing sent by Kitokey; held by the window's e2e with StoreKit stood in, never in a release build"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: deferred       # at the early closure, 2026-12-07: Apple's validation of the account and the Paid Apps agreement, outside the team, not given; it builds on D134; comes back under its id once it is given
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D137
    title: "The Store's screenshots show today's Kitokey: the four views of each language made again by the e2e after cycle 12's redesign"
    module: shell
    state: accepted          # its criteria testable, accepted with the cycle on 2026-11-29
    acceptance:
      - "Given the window of cycle 12, when `store_shots` runs, then its four screenshots per language — D103's views — are made again at the size Microsoft asks, with meetings made for the e2e and no « — » in what they show (#1374), and `docs/store/listing.md` names them in their order; held by the test of D103 that checks their count and size"
  - id: D141
    title: "The minutes are asked in their sections' shape, so that an answer without them is never written — whichever engine (#1221)"
    module: summary
    state: accepted          # entered on the decider's word of 2026-12-04, given to the coordinator: ADR-0020's local engine now, in place of D104 and D105; ADR-0020's plan, step 1
    acceptance:
      - "Given a long meeting and a local engine — Ollama or llama.cpp's server —, when `kitokey-summary` asks for the minutes, then it sends the format they must take as a JSON schema (`response_format`, which both serve), their sections named by the meeting's format; an answer that is not the minutes is refused, said, and nothing written; held by the module's tests against a local double of each engine's endpoint, and by #1221's case replayed: no `answer.not_minutes` on the 3 meetings that showed it"
  - id: D142
    title: "llama.cpp's server is built with each package as `kitokey-llm`, its model listed: nothing to install beside Kitokey"
    module: install
    state: accepted          # entered on the decider's word of 2026-12-04, given to the coordinator: ADR-0020's local engine now, in place of D104 and D105; ADR-0020's plan, steps 2, 3 and 5
    acceptance:
      - "Given a release, when CI builds the rpm, the deb, the MSIX and the macOS app, then each carries `kitokey-llm`, llama.cpp's `llama-server` at a pinned version, with its licence in the notices; the rpm grows by 25 MB or less, its size written with the commit; held by CI's jobs of each package"
      - "Given ADR-0010's list, when it is read, then it names `Qwen3-8B-Q4_K_M.gguf` with its address, size and sha256, checked after download; and given that model on the laptop of ADR-0020 with no Ollama installed, when a meeting of 30 minutes is summarised by `kitokey-llm`, then its time and the engine's graphics memory are written in `modules/install` beside Ollama's, read against ADR-0020's 9 minutes and 11 GB; held by the bench's file and its run"
  - id: D143
    title: "« Télécharger le modèle » gives a private summary with no Ollama: the shell starts, checks and stops `kitokey-llm`"
    module: shell
    state: accepted          # entered on the decider's word of 2026-12-04, given to the coordinator: ADR-0020's local engine now, in place of D104 and D105; ADR-0020's plan, step 4
    acceptance:
      - "Given a computer with no Ollama, when the person presses « Télécharger le modèle », then the model of ADR-0010's list is fetched, its size and the time left said, its sum checked; the summary is written on this computer through `kitokey-llm`, started by the shell on 127.0.0.1 when needed, checked ready, stopped when Kitokey ends — no process left; given Ollama installed, then it is still detected and offered; held by the shell's tests and the e2e with the engine stood in, and once on the release package by an agent, its log kept"
  - id: D104
    title: "The shell's e2e can be trusted: a red names a defect, not the machine"
    module: shell
    state: deferred       # swapped out on the decider's word of 2026-12-04, given to the coordinator: ADR-0020's local engine now, in place of D104 and D105
    acceptance:
      - "Given tauri-driver's ports, when two e2e run on the machine, then none takes the other's port (#943); given an exception in `main()`'s inline checks, then it is one FAIL named by its check and the checks after it still run (#957); held by tests of the harness, red on today's main"
      - "Given the e2e of every attest of the cycle, kept one file per attest, when the attests run after this deliverable's last fix are read — at least 30, or all of them up to the cycle's end, their count stated —, then the failure rate of each check on commits where it passed on another run, nothing changed, is under 2 %; the count and the method that counts it are written in the sheet; a flaky check found on the way is named, filed and quarantined with a date (`tests.md`), never skipped"
  - id: D105
    title: "Kitokey's speed is measured on the release package, and held by budgets"
    module: shell
    state: deferred       # swapped out on the decider's word of 2026-12-04, given to the coordinator: ADR-0020's local engine now, in place of D104 and D105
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
D139 and D140 are P1**: the cycle's criteria. **D141, D142 and D143 are P1** (2026-12-04, below). D104 and D105 were P2: swapped out for them, deferred.
*(framer, to confirm.)*

**The Apple account** was created by the decider on 2026-11-29 and is waiting for Apple's validation: a dated
dependency, as Partner Center's is for D102. Once validated, it is enough for the Mac App Store's upload; no gesture on the
certificates is possible before then.

**Carried from cycle 12 (2026-12-04)**: D121, D127, D128 and D131, on the decider's word given at cycle 12's circuit
breaker — finished first, their open pull requests already verified or in verification; their sections are cycle 12's,
read there. D134 is carried with them: D140's first criterion builds on it, and it waits on Apple's validation.
D121's criteria held by its cycle-12 merges are answered by a person, in [D121's acceptance issue](https://github.com/NapkinStack/kitokey/issues/1485) (named 2026-12-06, *What needs a person*); D127 and D128 were delivered by cycle 13's merges, D131's work is not merged yet, and D134 has no merge.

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

### D141, D142, D143 — ADR-0020's local engine

Entered on 2026-12-04, on the decider's word given to the coordinator: build ADR-0020 now, in place of D104 and D105
(P2), so that its success criterion, dated **2026-12-31**, is met. One deliverable per module, in the ADR's order:
`summary` first (#1221: the minutes' shape asked of either engine), then `install` (the binary, the model listed, the
bench), then `shell` (the gesture with no Ollama). The appetite is unchanged: five days, the scope cut first in D104 and
D105.

### D104, D105

Swapped out on 2026-12-04 for D141–D143, deferred. Deferred at cycle 11's closure, re-entered under their ids. D105's baseline runs in a window the coordinator plans, the
machine alone.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D102 | The decider | Once Partner Center validates the account (« Manual reviews typically take 2–5 business days », [Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), read 2026-11-29): *Apps and games* → *New product* → *MSIX or PWA app* → the name → *Check availability* → *Reserve product name* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/reserve-your-apps-name), read 2026-11-29); the app → *Product management* → *Product identity*: send the coordinator the three `Package/…` values ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/view-app-identity-details)); *Pricing and availability*: 69 € (PDR-0009), *Free trial* → *Unlimited* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/price-and-availability)) |
| D102, D137 | The decider | The submission: the product's *Product release* → *Start submission*; the listing in French and English, the privacy policy's address; then *Submit for certification* on the *Application overview* page ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/create-app-submission), read 2026-11-29). Paste `install/windows/certification.md`'s notes in *Notes for certification* |
| D134 (cycle 12), D139, D140 | The decider | The Apple account is created (2026-11-29), Apple's validation awaited; once validated, in App Store Connect: the Paid Apps agreement (*Agreements, Tax, and Banking*), the app's record with its bundle identifier, D139's two in-app purchases (« 14-day Trial » at Tier 0, the unlock at PDR-0009's price), and the API key for CI — the literal paths read on Apple's pages before they are sent |
| D121 (cycle 12) | The decider | Read the table of [#1485](https://github.com/NapkinStack/kitokey/issues/1485) on main: each criterion its cycle-12 merges hold, with the e2e scenario that holds it; answer « yes » in a comment, or name the criterion that does not hold |

## Out of scope

- A direct sale on macOS beside the Mac App Store: a second build and a second licence, only if App Review refuses the
  models' download.
- A server of Kitokey's: none, as ADR-0017 held and ADR-0022 keeps.

## Later

- D104 (an e2e that can be trusted) and D105 (speed held by budgets), swapped out on 2026-12-04.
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

**Closed early, 2026-12-07**, two days before its end, at the coordinator's request, under the decider's standing
decision of 2026-10-29: dates are estimates, work that waits only on people or on outside validations never holds a
cycle back, and a cycle so blocked is closed early and the next one accepted. The decider's approval of this pull
request is their word for this closure. Outcome **shipped**: what is delivered ships, so that cycle 14 starts today. Closed by
marc; the accepted states come from the records (`nstack deliver --write-states`).

**Delivered and accepted (8 of 14)** — from their records. Each line says only what the records did not prove:

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D121 | A meeting's page recomposed | #1424, #1425, #1462; criteria 1–6 answered by the decider in #1485 | Its criteria held by cycle 12's merges rest on the decider's answer in #1485, not on a scenario of a merged sheet; no screen reader heard the banner (#1425). Its first criterion is superseded by cycle 14's D144 and D160 (#1499) |
| D127 | Search by what was said | #1418, #1422, #1448 | No screen reader (Orca) heard the title's mark or `#rename`'s description (#1418) |
| D128 | The palette | #1414, #1431 | No screen reader (Orca) heard the passage in an option's name (#1414) |
| D131 | Who spoke on each line | #1406, #1492 | No test refuses naming a voice while the transcript or its summary is being made (#1406) |
| D137 | The Store's screenshots of today | #1453 | Its screenshots were not looked at one by one, and they show cycle 12's screens, which cycle 14 changes (#1453, S2); the upload is the decider's |
| D141 | The minutes asked in their sections' shape | #1436 | The minutes' quality under the shape was not judged against today's (#1436) |
| D142 | `kitokey-llm` built and benched | #1445, #1446, #1447, #1488 | Not on a machine without Ollama, another laptop or a real voice (#1488); not on a Windows without the Visual C++ runtime (#1446, M4) |
| D143 | No Ollama: the summary by `kitokey-llm` | #1439, #1440, #1457, #1461, #1494, #1495 | Not stopped on macOS or Windows at a logout (#1494); the release package's run was not in French (#1495) |

**Deferred (6)**, each with its reason in the front matter. D102, D134, D139 and D140 wait on Partner Center's and
Apple's validations of the accounts, outside the team: dependencies with a date, not deliverables a cycle can finish
(framing §2). They are not carried into cycle 14, whose appetite was set for D144–D160; they come back under their ids,
by a re-framing, once the validations are given. D104 and D105 were swapped out on 2026-12-04.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: none (`nstack plan`, C10). ADR-0020's criterion reads **2026-12-31**, ADR-0022's 2027-01-31.

**Documents brought current:** the shell's README, `kitokey-llm` on the release package (#1495); the install module's
README, the bench (#1488); the Store listing (#1503) and the privacy policy (#1504), the summary model downloaded on a
click; the cycle 14 file, started by this pull request.
