---
goal: "Kitokey is on sale where it pays: on the Microsoft Store, certified, with its trial and its listing of today's screens; on macOS, signed, notarised, licensed offline and updating itself — and its e2e and its speed can be trusted to ship"
status: proposed          # the decider accepts; accepted during cycle 12, it gains accepted_on and starts at cycle 12's closure (C5)
appetite_days: 5          # the decider, 2026-11-29: less than a week
start: 2026-12-03         # cycle 12's closure
end: 2026-12-08           # start + appetite; ADR-0017's success criterion reads 2026-12-18
deliverables:
  - id: D102
    title: "The package for the Microsoft Store carries Kitokey's real identity, updates and licenses through the Store, and passes Microsoft's certification kit"
    module: install
    state: ready          # carried from cycle 12 under its id if not accepted there; its criteria as cycle 11 wrote them
    acceptance:
      - "Given the identity Partner Center shows once the name is reserved, when CI builds the MSIX, then its `Identity` and `PublisherDisplayName` are Partner Center's, read from `identity.json` with no placeholder left — the build fails on one —, and the package installs, upgrades and is removed in CI as D54 already proves with the test certificate; held by CI's Windows job"
      - "Given the MSIX build, when it is made, then cycle 07's self-updater is off in it — the Store updates the package —, and its trial is the app's own — PDR-0005's rule, held by D83's counter, the Store's trial set to « Unlimited » in Partner Center and the Store selling the licence (the decider, 2026-11-20: « essai (a) ») —; held by a test of the build, each switch read from the built package"
      - "Given that package, when it is built, then its size is recorded with the commit in a file of the repository, the baseline every later threshold reads; and when the Windows App Certification Kit runs on it in CI, every required test passes, its report kept with the run — half a day first proves the kit runs on CI's runner; a test it cannot run headless is named in the sheet with why, never skipped silently"
  - id: D135
    title: "Kitokey on macOS updates itself: Tauri's updater reads a static feed, checks each update's Ed25519 signature with the public key built in, and installs it on the user's word; never in a Store package"
    module: shell
    state: proposed
    acceptance:
      - "Given a feed beside the release and a newer version in it, when Kitokey on macOS starts or the user asks, then it says the version and what it brings, and installs it on the user's gesture only; an update signed by another key, or altered by one byte, is refused and said, nothing installed; held by the shell's tests against a local feed, each update signed with a key made for the test"
      - "Given a build for the Store or for Linux, when it starts, then the updater never runs (ADR-0017, D102 2026-11-20: Windows' is the Store's; Linux's the system's); held by a test of the build, read from the built program"
  - id: D136
    title: "Each macOS release publishes its update: the notarised `.app.tar.gz`, its `.sig` and the feed, signed in CI with a key kept out of the repository"
    module: install
    state: proposed
    acceptance:
      - "Given the updater's private key in CI's secrets (`TAURI_SIGNING_PRIVATE_KEY`), when a release is built, then `Kitokey.app.tar.gz`, `Kitokey.app.tar.gz.sig` and the feed are published beside it, the feed naming the version, the signature and the address; no private key in the tree, the secret scan says so; held by CI's macOS job and a check of the published files"
      - "Given the previous release installed, when the new one is published, then the previous one finds it, checks it and installs it; held by an e2e on CI's macOS runner from the previous build's artefact"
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
2026-11-29), ADR-0017, PDR-0001, PDR-0004, cycle 11's file. On the decider's word of 2026-11-29, relayed by the
coordinator: macOS and Windows are what pays; both are framed and advanced from now on. Stays `proposed`; accepted
during cycle 12, it gains `accepted_on` and starts at cycle 12's closure (framing §3).

## Goal

Cycle 12 made Kitokey simple and beautiful; nothing of it is sold yet. Windows waits on its account and its submission,
macOS on everything ADR-0017 decided. This cycle puts both on sale, and makes the release trustworthy enough to ship
often: the e2e's rate of false reds, the speed held by budgets.

```mermaid
flowchart LR
    A["Apple account<br/>(Apple's validation awaited)"]:::person --> N["D134 notarised<br/>(cycle 12)"]:::c12
    K["Updater key, offline<br/>(the decider)"]:::person --> P["D136 update published"]:::build
    N --> P --> U["D135 the app updates itself"]:::build
    L["D133 licence offline<br/>(cycle 12)"]:::c12 --> B["D138 « Acheter » on macOS<br/>(Later)"]:::blocked
    M["The merchant decided<br/>(ADR-0017 reopened)"]:::person --> B
    W["Partner Center validated<br/>(ticket open)"]:::person --> I["D102 identity, size"]:::build --> S["Submission<br/>(the decider)"]:::person
    C["D137 screenshots of today"]:::build --> S
    classDef person fill:#7c2d12,color:#fff
    classDef c12 fill:#374151,color:#fff
    classDef build fill:#065f46,color:#fff
    classDef blocked fill:#1e3a8a,color:#fff
```

**Legend** — brown: a person's gesture, the dependency it dates · grey: cycle 12's (its amendment) · green: built in
this cycle · blue: built once a person's decision is given, in *Later* until then. D104 and D105 stand apart: no
dependency.

## Deliverables

**Five days** (the decider, 2026-11-29): the scope is cut to fit, never the appetite (framing playbook). **D102, D137,
D135 and D136 are P1**: the cycle's criteria. **D104 and D105 are P2**: in the cycle, built only if the time remains once
the P1 items are merged. D138 waits on the merchant and is in *Later* until the decider settles it. *(framer, to
confirm.)*

**The Apple account** was created by the decider on 2026-11-29 and is waiting for Apple's validation: a dated
dependency, as Partner Center's is for D102. Once validated, it is enough for notarisation; no gesture on the
certificates is possible before then.

### D102

Cycle 11's, carried. Its first two criteria wait on the Partner Center account, whose validation is in progress since a
few days, a support ticket open (the coordinator, 2026-11-29): `identity.json` stays a placeholder until then. The
submission itself is the decider's gesture after D102 and D137 (*What needs a person*); Microsoft's certification is a
dependency, not a deliverable: the team cannot finish it alone.

### D135, D136

ADR-0017's updater. Split by module: the check in `shell`, the publication in `install`. The private key is generated
offline by the decider and never enters the repository; « If you lose this key you will NOT be able to publish new
updates » ([Tauri, updater](https://v2.tauri.app/plugin/updater/), updated 2026-11-25): its backup is the decider's.
Tauri's updater artefacts on macOS are `myapp.app.tar.gz` and `myapp.app.tar.gz.sig`, made with
`bundle.createUpdaterArtifacts: true` (same page). The app is assembled by `install/mac/build.sh`, not Tauri's bundler:
whether the artefacts come from the bundler or from `tauri signer sign` is D136's first question *(framer, to confirm by
the author)*. D136's second criterion needs D134's notarisation real: until Apple validates the account, it is held
with a self-signed build, the notarised run named as not run.

### D137

D103 (accepted, cycle 11) made the screenshots; cycle 12 changed the screens they show *(assumption, lina's: every
screen)*. The listing's text is merged (456e6fdf); the privacy policy is published on kitokey.com.

### D104, D105

Deferred at cycle 11's closure, re-entered under their ids. D105's baseline runs in a window the coordinator plans, the
machine alone.

### D138, in *Later*

Not a criterion of this cycle while the merchant is not settled; it re-enters under its id once it is
*(framer, to confirm)*. Its criterion, as framed: given the trial on macOS, when the user presses « Acheter », then the
merchant's page opens in the browser, and the key it delivers, pasted, opens Kitokey (D133); what a key covers — how
many Macs, which major version (ADR-0017, condition 4) — is said on the window's purchase line; held by the e2e with
the merchant's address stood in. It waits on the merchant: ADR-0017 decides FastSpring, its study reopened on 2026-11-21 (`docs/project/reviews/2026-11-21-payments-portfolio.md`)
« the decision stands until the decider decides ». FastSpring's pre-defined list: the product's page → *Fulfillments* →
*Edit* → *+ Add Fulfillment* → *Generate a License* → *Choose a Generator…* → *Pre-Defined List*; what it does once the
list runs out is still not documented ([FastSpring](https://developer.fastspring.com/docs/license-key-fulfillments.md),
updated 2026-01-21, read 2026-11-29). The macOS listing — the site's purchase page — is the `site` module's: a
deliverable of its own once the merchant is known *(framer, to confirm)*.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D102 | The decider | Once Partner Center validates the account (« Manual reviews typically take 2–5 business days », [Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), read 2026-11-29): *Apps and games* → *New product* → *MSIX or PWA app* → the name → *Check availability* → *Reserve product name* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/reserve-your-apps-name), read 2026-11-29); the app → *Product management* → *Product identity*: send the coordinator the three `Package/…` values ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/view-app-identity-details)); *Pricing and availability*: 69 € (PDR-0009), *Free trial* → *Unlimited* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/price-and-availability)) |
| D102, D137 | The decider | The submission: the product's *Product release* → *Start submission*; the listing in French and English, the privacy policy's address; then *Submit for certification* on the *Application overview* page ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/create-app-submission), read 2026-11-29). Paste `install/windows/certification.md`'s notes in *Notes for certification* |
| D135, D136 | The decider | On their own machine, offline: `npm run tauri signer generate -- -w ~/.tauri/kitokey.key` ([Tauri](https://v2.tauri.app/plugin/updater/)); keep the private key and its password backed up off the repository; put the private key in CI's secret `TAURI_SIGNING_PRIVATE_KEY` (and its password in `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`); hand the public key to the author |
| D138 | The decider | Settle the merchant (ADR-0017's study, reopened 2026-11-21): keep FastSpring — then its account, its contract and its written quote, ADR-0017's condition —, or say which; then sign the first batch of keys offline with D133's tool and paste it in the merchant's pre-defined list |
| D134 (cycle 12), D136 | The decider | The Apple account is created (2026-11-29), Apple's validation awaited; once validated, the Developer ID certificate and the API key: cycle 12's amendment, *What needs a person* |

## Out of scope

- The Mac App Store: a second build, sandboxed, without key or updater (ADR-0017); a spike on the system's sound in the
  sandbox first.
- A server of Kitokey's: none, as ADR-0017 holds.

## Later

- D138, « Acheter » on macOS: once the decider settles the merchant (above).
- Linux, Ubuntu 24.04 and Debian 13: an apt source with updates (a Launchpad PPA, or an apt repository signed by us). Free:
  it does not pay. See the open question.
- A key's revocation list shipped in an update (ADR-0017, accepted debt).

## Open questions

**Blocking:** none for the cycle's criteria. Apple's validation of the account and Partner Center's are dated
dependencies (*Deliverables*).

**Not blocking:**
1. The merchant for macOS: until it is settled, D138 stays in *Later* and the cycle ships macOS updating and licensed,
   not yet sold.
2. The order of the P1 items within five days, should Apple's or Partner Center's validation come late *(framer, to
   confirm)*.
3. Ubuntu/Debian: in this cycle (a PPA is a person's account on Launchpad and a packaging job), or later? Not verified
   today: Launchpad's menu paths.
4. D136's artefacts from Tauri's bundler or from `tauri signer sign` beside `build.sh`: the author reads it.
5. What a key covers — how many Macs —: the decider's, said on the purchase line (ADR-0017, condition 4).

## Closure

<at the end>
