---
goal: "Kitokey 1.3.0, the version the testers try and the stores receive, exists on the three systems, and tells us by itself what goes wrong"
status: accepted          # accepted on the day below; started by cycle 22's early closure (C5)
appetite_weeks: 1
start: 2026-12-28         # cycle 22's early closure
end: 2027-01-04           # start + appetite: the circuit breaker
accepted_on: 2026-12-28   # its content and its lots
lots:  # the order planned; one module each (C13, docs/project/tools/lots.py)
  - {id: A, deliverables: [D300, D301, D302]}
  - {id: B, deliverables: [D303, D304, D305], after: [A]}
  - {id: C, deliverables: [D306], alone: "last: it is made from everything the other lots merge"}
deliverables:
  - id: D300
    title: "No trial of a package sends us an error report, and every package built from its sources holds the privacy policy its build reads"
    module: install
    state: ready
    acceptance:
      - "Given each trial of ours that starts the installed Kitokey, on Linux, Windows and the Mac, when it runs, then the reports' sending is off in it; held by a test of the module that names the trials, red on main today"
      - "Given the source packages of Copr and of the PPA, when they are made, then `docs/privacy.md` is in them where the build looks for it; held by the module's test, red on main today"
  - id: D301
    title: "The stores and the Mac's app declare the technical error reports a version sends by default"
    module: install
    state: ready
    acceptance:
      - "Given `docs/store/` and the Mac's `PrivacyInfo.xcprivacy`, when they are read beside PDR-0014, then both stores' answers and the file declare the reports, linked to nobody and used to follow nobody, and no page says that this version sends none; held by the module's test, red on main today, and by the sheet"
  - id: D302
    title: "The dependencies are checked without an exception for a library we no longer ship or whose defect is corrected"
    module: install
    state: ready
    issues: ["#1939"]
    acceptance:
      - "Given `chrono` gone from every program (ADR-0029) and zbus corrected, when the check of the dependencies runs on main, then it passes with neither exception; held by that check"
  - id: D303
    title: "Kitokey tells us what goes wrong, from the version on, and the privacy policy says who handles it and how to turn it off"
    module: shell
    state: ready
    acceptance:
      - "Given a release built for any of the three systems, when nothing else is asked, then its reports go to our relay (ADR-0027); an address given empty sends none; held by the test of the release's container, red on main today"
      - "Given the privacy policy, when it is read in English and in French, then it names who handles the reports, how long they are kept and how to turn them off, and a build is refused when it names nobody in either; held by the shell's tests"
  - id: D304
    title: "A meeting goes to the trash by each system's own call, and one the trash refuses stays where it is, which is said"
    module: shell
    state: ready
    issues: ["#2043"]
    acceptance:
      - "Given Linux, Windows and the Mac, when a meeting is sent to the trash, then it is in the system's own trash; when the trash refuses it, then it is still in its place and Kitokey says so; held by tests played on the three systems"
      - "Given the shell's dependencies, when they are read, then `trash` is not among them (ADR-0030)"
  - id: D305
    title: "The test of a report refused for good no longer fails when the machine is busy"
    module: shell
    state: ready
    issues: ["#2046"]
    acceptance:
      - "Given a slow machine, when the test runs, then it waits for the state it judges and not for a duration, and still turns red when the report is sent again; held by the test and by one mutant"
  - id: D306
    title: "Version 1.3.0 exists: its number, its notes in both languages, its packages for the three systems"
    module: install
    state: ready
    after: [D300, D301, D303, D304]
    acceptance:
      - "Given `main` with the other lots in, when the version is made, then its packages come from CI for Windows, the Mac, Fedora, Debian and Ubuntu, each says 1.3.0, the Mac's checks are green at its commit, and the notes say in French and in English what changed since 1.2.0, the error reports first; held by the release's own checks and the sheet"
      - "Given version 1.2.0 on Linux with a meeting and settings of its own, when 1.3.0 replaces it, then the meeting opens and plays, the settings are kept and no model already there is downloaded again; held by a run on CI"
      - "Given the signed list of models, when the version is about to be made, then it has been read against the market (rule 1 of `docs/project/rules/framing.md`), and the pull request says on which day"
---

# Cycle 23 — Kitokey 1.3.0

> The framework's words: `.nstack/handbook/glossary.md`.

## Goal

Version 1.2.0 is made and goes to Linux alone. The decider's word of 2026-12-28: no version between it and 1.3.0, which takes all
that is left, the sending of error reports included, and serves the trials on the three systems, then the stores.

## Lots

```mermaid
flowchart LR
    LA["A · What the packages declare and check<br/>D300, D301, D302"]:::free
    LB["B · The reports sent, and the trash<br/>D303, D304, D305"]:::shell
    LC["C · The version<br/>D306"]:::last
    LA --> LB
    LA --> LC
    LB --> LC
    classDef free fill:#065f46,color:#fff
    classDef shell fill:#1e3a8a,color:#fff
    classDef last fill:#7c2d12,color:#fff
```

**Legend**: green: waits for no lot; blue: the shell; red-brown: last; an arrow: must be merged before.

| Lot | Name | Why this lot | Main risk |
|---|---|---|---|
| A | What the packages declare and check | One module, small changes read once; `docs/store/` is approved once | A trial that starts Kitokey and is not named |
| B | The reports sent, and the trash | One module and one end-to-end run for the three. After A: with the address in, a trial would send us its own errors | The trash on a real Windows and a real Mac, tried by the forge's machines alone |
| C | The version | Made once, from everything | A long run of every system's packages |

**Size** *(estimates, not measures)*: some 800 written lines, tests included: A 150, B 550, C 100.

## Deliverables

### D300, D303

The server that reads the reports is Bugsink's, hosted in Europe, on its free plan (the decider, 2026-12-28); our relay on
kitokey.com is set to it, and a trial report sent through it was seen there that day. What is sent, and that it is sent by
default, is PDR-0014's. The policy names the service and not our relay's address: the build asks for that name.

### D302

`chrono` leaves the last three programs by #2048, #2049 and #2050, outside this cycle. The exceptions for `zip` and `quick-xml`
stay, dated 2027-03-31.

### D304

[ADR-0030](../../adr/0030-the-trash-by-each-system-s-own-call.md) comes with it. On Linux, a disk with no trash of its own: the
meeting is refused, never copied elsewhere (the decider left the choice to the coordinator, 2026-12-28).

### D306

The number is in `shell`, the rest in `install`: two pull requests, as for 1.2.0. The tag waits for the decider's word.

## What needs a person

In this order, once the version is made. The trader status, the Paid Apps agreement and Microsoft's verification are done.

| Deliverable | Who | The literal gesture |
|---|---|---|
| D301 | the decider | say « publie »: the policy must be on kitokey.com before a version that sends reports is submitted |
| D306 | the decider | in App Store Connect: enrol in the Small Business Program (<https://developer.apple.com/app-store/small-business-program/>) and create the two *In-App Purchases*, with the names and prices #1980 gives, unless it is done |
| D306 | the decider | name one tester with a Windows 11 computer and one with a Mac; for the Mac's, *Users and Access*: add them, role *Marketing*, then *TestFlight*, *Internal Testing*: create a group with them |
| D306 | the decider | fill what `docs/store/listing.md` and `docs/store/mac-listing.md` name as yours: the countries, the declarations on personal data, the age rating, the contact |
| D306 | the Mac's tester | install from TestFlight, record a real call and answer in #426 |
| D306 | the decider | on a Mac, with a sandbox account: the trial, the purchase, the restoration and « Show », and answer in #2006 |
| D306 | the decider | in Partner Center: submit the version with *Private audience*, the tester's personal Microsoft address in it |
| D306 | the Windows tester | install from that private page, record a real call and answer in #482 |
| D306 | the decider | in Partner Center: a new submission, *Public*; it cannot be made private again |
| D306 | the decider | in App Store Connect: submit the version **with its two purchases in the same submission**, once #426 and #2006 are answered |

## Risks and dated dependencies

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| GitHub gives no Mac for hours, as on 2026-12-28 | GitHub | the version, whose Mac checks must be green | none |
| Bugsink's free plan changes or is full | Bugsink | nothing: one setting names another server (ADR-0027) | none |

Decision records to read, from 2026-12-31 on: ADR-0013, ADR-0014, PDR-0002, PDR-0006, PDR-0009 and ADR-0020. ADR-0028 is due
2027-01-15. Owed before 2027-01-31 (ADR-0025): the testers' part.

The signed list of models was read on 2026-12-26 (cycle 21); D306 reads it again.

A sale is not a criterion of this cycle: two companies decide it.

## Out of scope

Any new feature; anything sent to a store by an agent.

## Later

- The error reports' server on a computer of ours, and D266's second criterion played again with that change.
- What cycle 22 left for later, unless this file says otherwise: its *Later* stands.

## Open questions

**Blocking:** none.

**Not blocking:** the countries of sale: proposed, every country each store serves.

**If the end date comes with work left**, cut in this order: D305, then D304. The rest is not cut.

## Closure

<Written at the end.>

**Documents brought current:** <at closure>
