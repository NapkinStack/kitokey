---
goal: "Kitokey 1.3.0, the version the testers try and the stores receive, exists on the three systems, and tells us by itself what goes wrong"
status: closed            # accepted on the day below; started by cycle 22's early closure (C5); closed early on the day of `ended_on`
appetite_weeks: 1
start: 2026-12-28         # cycle 22's early closure
end: 2027-01-04           # start + appetite: the circuit breaker
accepted_on: 2026-12-28   # its content and its lots
outcome: completed        # closed early: every deliverable is delivered
ended_on: 2026-12-29
lots:  # the order planned; one module each (C13, docs/project/tools/lots.py)
  - {id: A, deliverables: [D300, D301, D302]}
  - {id: B, deliverables: [D303, D304, D305], after: [A]}
  - {id: C, deliverables: [D306], alone: "last: it is made from everything the other lots merge"}
deliverables:
  - id: D300
    title: "No trial of a package sends us an error report, and every package built from its sources holds the privacy policy its build reads"
    module: install
    state: accepted
    acceptance:
      - "Given each trial of ours that starts the installed Kitokey, on Linux, Windows and the Mac, when it runs, then the reports' sending is off in it; held by a test of the module that names the trials, red on main today"
      - "Given the source packages of Copr and of the PPA, when they are made, then `docs/privacy.md` is in them where the build looks for it; held by the module's test, red on main today"
  - id: D301
    title: "The stores and the Mac's app declare the technical error reports a version sends by default"
    module: install
    state: accepted
    acceptance:
      - "Given `docs/store/` and the Mac's `PrivacyInfo.xcprivacy`, when they are read beside PDR-0014, then both stores' answers and the file declare the reports, linked to nobody and used to follow nobody, and no page says that this version sends none; held by the module's test, red on main today, and by the sheet"
  - id: D302
    title: "The dependencies are checked without an exception for a library we no longer ship or whose defect is corrected"
    module: install
    state: accepted
    issues: ["#1939"]
    acceptance:
      - "Given `chrono` gone from every program (ADR-0029) and zbus corrected, when the check of the dependencies runs on main, then it passes with neither exception; held by that check"
  - id: D303
    title: "Kitokey tells us what goes wrong, from the version on, and the privacy policy says who handles it and how to turn it off"
    module: shell
    state: accepted
    acceptance:
      - "Given a release built for any of the three systems, when nothing else is asked, then its reports go to our relay (ADR-0027); an address given empty sends none; held by the test of the release's container, red on main today"
      - "Given the privacy policy, when it is read in English and in French, then it names who handles the reports, how long they are kept and how to turn them off, and a build is refused when it names nobody in either; held by the shell's tests"
  - id: D304
    title: "A meeting goes to the trash by each system's own call, and one the trash refuses stays where it is, which is said"
    module: shell
    state: accepted
    issues: ["#2043"]
    acceptance:
      - "Given Linux, Windows and the Mac, when a meeting is sent to the trash, then it is in the system's own trash; when the trash refuses it, then it is still in its place and Kitokey says so; held by tests played on the three systems"
      - "Given the shell's dependencies, when they are read, then `trash` is not among them (ADR-0030)"
  - id: D305
    title: "The test of a report refused for good no longer fails when the machine is busy"
    module: shell
    state: accepted
    issues: ["#2046"]
    acceptance:
      - "Given a slow machine, when the test runs, then it waits for the state it judges and not for a duration, and still turns red when the report is sent again; held by the test and by one mutant"
  - id: D306
    title: "Version 1.3.0 exists: its number, its notes in both languages, its packages for the three systems"
    module: install
    state: accepted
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

What was done by 2026-12-29 has left this table. What is left does not hold the closure: each trial is followed in its issue.

| Deliverable | Who | The literal gesture |
|---|---|---|
| D306 | the decider | name one tester with a Windows 11 computer and one with a Mac; for the Mac's, *Users and Access*: add them, role *Marketing*, then *TestFlight*, *Internal Testing*: create a group with them |
| D306 | the Mac's tester | install from TestFlight, record a real call and answer in #426 |
| D306 | the decider | on a Mac, with a sandbox account: the trial, the purchase, the restoration and « Show », and answer in #2006 |
| D306 | the Windows tester | install from the private audience's page, record a real call and answer in #482 |
| D306 | the decider | in Partner Center, once #482 is answered: a new submission, *Public*; it cannot be made private again |
| D306 | the decider | in App Store Connect, once Apple has approved and #426 and #2006 are answered: release the version |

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

**Closed early, 2026-12-29**, before its end of 2027-01-04, with the outcome **completed**: the seven deliverables are delivered.
The decider's approval of this pull request is their word for it.

[Version 1.3.0](https://github.com/NapkinStack/kitokey/releases/tag/v1.3.0) was published on 2026-12-29 with its nine files. Copr
and the PPA give it to Linux. Nobody can buy it yet: no store sells it.

**Accepted (7 of 7)**, from their records (`nstack deliver --write-states`). Each line says what its pull requests did not prove.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D300 | No trial of ours sends a report; the policy in the source packages | #2053 | The test reads the scripts it names: it sees no report held back, and a start added later to `windows-app.yml` without the variable stays green. That a package started by Windows receives the variable is assumed |
| D301 | What the stores and the Mac's app declare | #2053 | That Apple and Microsoft read the declarations as we do: « Report a problem » under *Other Diagnostic Data* is our reading. The test knows some wordings, not the meaning |
| D302 | Two exceptions gone from the check of the dependencies | #2053 | Nothing known. The exceptions for `zip` and `quick-xml` stay, dated 2027-03-31 |
| D303 | The error reports sent, the policy that says so | #2052 | A report from an installed 1.3.0 seen at Bugsink: the one seen there on 2026-12-28 was a trial's, sent through our relay. Europe and the 60 days are the policy's words, not checked against Bugsink's setting |
| D304 | The trash, by each system's own call | #2052 | A person's own Windows or Mac: the forge's machines alone. On the Mac the test refuses by a closed folder: it would not see a refused file deleted instead; Linux's does |
| D305 | The test that failed on a busy machine | #2052 | Nothing known |
| D306 | Version 1.3.0 | #2063, #2065, #2074 | A real call on Windows or on a Mac. 1.3.0 laid over 1.2.0 was played on Ubuntu and on Fedora; on Ubuntu the models are stand-ins: none is asked for again, none was run |

**Held otherwise than written**:

- **D304**, the Mac: GitHub had given none when #2052's sheet was signed, so that row stayed open. The test was green on `main` after the merge
  ([run](https://github.com/NapkinStack/kitokey/actions/runs/52418809221)), at the version's own commit, before the tag.
- **D306**, first criterion: « Debian » is Ubuntu's .deb. CI installs this version on no Debian.
- **The order of the gestures**: 1.3.0 was sent to Apple on 2026-12-29 before #426 and #2006 were answered. It is released by
  hand, so nothing goes on sale before the answers.

**The stores**, as the coordinator read them on 2026-12-29; the forge does not show it:

| Store | State | The last gesture, the decider's |
|---|---|---|
| Microsoft Store | 1.3.0 certified for the private audience, its publication under way at 08:00 | the public submission, once #482 is answered; it cannot be made private again |
| Mac App Store | 1.3.0 and its two purchases submitted at 07:40, waiting for review; TestFlight's build 884 waits for its beta review | the release, by hand, once Apple has approved and #426 and #2006 are answered |

**Deferred**: none.

**Outside the cycle**: when the packages are built (#2066), where ADR-0024's measure is read (#2069), the stores' pages (#2073,
#2075), and the price, 49,99 € and $49.99 with no rise planned (#2070, #2076). Two drafts stay outside any cycle: the site's price
(#2072), which waits for the date of sale, and the Windows icon's sizes (#2077), for the version after 1.3.0.

**The open issues**, sorted on 2026-12-29 by a session that did not frame this cycle: none done, duplicate or obsolete; all eight
are kept. #426, #482, #2006 and #255 wait for a person's trial, #2071 for the date of sale, #1454 for its report to WebKit, and
#1912 for its trial's end, 2027-01-31. #129 is the project's log.

**Success criteria moved**: none recorded.

**Due at this closure**: none. The six records of 2026-12-31 are read from that day on, and ADR-0028 on 2027-01-15.

**The next cycle**: none is proposed: nothing left to build calls for one now. Until one is accepted, a change goes out of cycle, with its reason.

**Documents brought current:** by this pull request, this file. By the deliverables' own and the pull requests beside them: the
privacy policy (#2052), `docs/store/` (#2053, #2073, #2075, #2076), ADR-0030 (#2052) and PDR-0009 (#2076). The front page and the
module map did not change.
