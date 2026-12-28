---
goal: "Kitokey can be bought: the two stores have all they ask for, the site and every page say only what is true and lead to the store, and a person who chose a service of their own is shown that one"
status: closed            # accepted on the day below; started by cycle 21's early closure (C5); closed early on the day of `ended_on`
appetite_weeks: 2
start: 2026-12-27         # cycle 21's early closure
end: 2027-01-10           # start + appetite: the circuit breaker
accepted_on: 2026-12-27   # its content and its lots
outcome: completed        # closed early: every deliverable is delivered
ended_on: 2026-12-28
lots:  # the order planned; one module each (C13, docs/project/tools/lots.py)
  - {id: A, deliverables: [D290, D291, D292]}
  - {id: B, deliverables: [D258, D293, D299]}
  - {id: C, deliverables: [D294, D295]}
  - {id: D, deliverables: [D298], alone: "last: it is made from everything the other lots merge"}
deliverables:
  - id: D290
    title: "No page of ours promises what Kitokey no longer does: what is said of the computer is said of the meetings"
    module: site
    state: accepted
    acceptance:
      - "Given the site and the README, when they are read in both languages, then what they promise is said of the meetings, and none says that nothing leaves the computer, that nothing ever leaves by itself or that Kitokey has no server, but the title of the landing page and its share picture, which keep « Rien ne quitte votre ordinateur. » / « Nothing leaves your computer. » (decided by the decider, 2026-12-28); held by a test of the module that refuses the old sentences of D247's table, red on main today (D266's last criterion, taken here)"
      - "Given PDR-0009, whose promise is one of these sentences, when the pull request is read, then it is as on main: its promise's words and its criterion's date stay (decided by the decider, 2026-12-28); held by the sheet"
  - id: D291
    title: "The site says of each system what Kitokey does there today: its trial, its price, how it is installed, what is ready"
    module: site
    state: accepted
    acceptance:
      - "Given the trial, when the page says it, then Windows' is 14 days and 10 meetings, whichever comes last, and the Mac's 14 days, in French and in English; held by a test of the module, red on main today"
      - "Given what `main` does (the voices told apart, the search, the formats, the PDF, Ubuntu's PPA), when the page names it, then nothing done is « Soon » or missing, and nothing said is not done; an agent that wrote none of it reads every claim against the app, and its table is in the pull request"
  - id: D292
    title: "The site leads each person to their system's store the day Kitokey is there, and says so until then"
    module: site
    state: accepted
    acceptance:
      - "Given one setting for each store, its page's address, when it is empty, then that store's button is there, says « bientôt » / « soon » and leads to the field of the release's form; when it is filled, then it leads to the store and « soon » is gone, and the other store's is unchanged (decided by the decider, 2026-12-28); held by the module's tests in both languages, red on main today"
      - "Given a person on any system, when the page opens, then its layout is main's and both stores and Linux are offered, in the hero and in the price, each reached by the keyboard, and without JavaScript too (decided by the decider, 2026-12-28); held by the module's tests"
  - id: D258
    title: "The stores show Kitokey as it is: the screenshots made once, on the finished screens"
    module: install
    state: accepted          # cycle 21's, not built there: the decider moved it to this lot (2026-12-27)
    acceptance:
      - "Given the stores' four shots, when the screens of D250, D251, D254 to D257, D260, D263, D264 and D269, and of cycle 21's D139, D279 and D281 to D284, are merged, or cut, then they are made once, in French and English, for Windows and the Mac, from an invented meeting, at the sizes each store asks for; until then a pull request makes one again only when a test of the shots fails; held by the sheet, and the decider's approval of `docs/store/`"
      - "Given the listings, when their files are read, then every shot they name exists at its size, in both languages, and no sentence promises what the shots do not show; held by the test of the listings' files and the sheet"
      - "Given the shots and the system's requests for the microphone and the sound (`modules/install/mac/words.json`), when their words are read in both languages, then what they promise is said of the meetings and none says that nothing leaves the computer or the Mac; held by a test that refuses the old sentences of D247's table there, D265's exception for the shots gone, red on main today; merged before a version is given the address"
      - "Given the server the decider chose for the error reports, when `docs/privacy.md`, each store's declaration and the release notes are read in both languages, then they say that technical error reports are sent by default, what leaves, to whom, how long it is kept and how to turn it off (taken from cycle 20's D265); held by the sheet; no server chosen, then no version is given the address, D265's test refuses the build, and the closure says so"
  - id: D293
    title: "Everything a store asks before a first sale is written once, up to date, in both languages"
    module: install
    state: accepted
    acceptance:
      - "Given the fields each store asks for a first paid version, as its own pages list them (source and date), when `docs/store/` is read, then each has its value, or the name of who owes it and where it is typed: for the Mac, the privacy answers, the age rating, the support and marketing addresses, the copyright and the two purchases with their review picture; for both, the price, the countries, the seller's details and the release notes; held by a test that refuses a field with neither, red on main today"
      - "Given those values, when they are read beside the app, `docs/privacy.md` and PDR-0014, then none contradicts them: the voices' model is named, no address is a former one, and no page promises that telemetry « will be off until you turn it on » when a later version sends error reports by default; what the version submitted does is said as it does it; held by the sheet"
  - id: D299
    title: "A tester on Windows or on a Mac has one page: what to install, what to try, where to answer"
    module: install
    state: accepted
    acceptance:
      - "Given the private audience's test and TestFlight's, when each page is read, then its steps are those of the app on `main`, in its own words, in the order of a real call; it names one place for the answer, the acceptance issue (#482, #426); no link in it is dead; held by a test that reads the quoted words in the app's own, red on main today, and by the sheet"
      - "Given Microsoft's private audience, when the page is read, then it says the order: a first submission for the named testers, their call, then a second submission, public, which cannot be made private again; held by the sheet, with Microsoft's page and its date"
  - id: D294
    title: "« Check the key » asks the service the person sees, never another"
    module: shell
    state: accepted
    acceptance:
      - "Given a service at an address of one's own and a key kept for OpenRouter, when the key is checked, for the transcript, the voices and the minutes, then the address written is the one asked and no other service hears of it; held by the window's e2e with a stand-in for each service, red on main today for the transcript and the minutes"
      - "Given an address of one's own saved, when Settings open again, then no form shows OpenRouter as the service in use; held by the same e2e, red on main today"
  - id: D295
    title: "A person's own server is a choice of « Service », beside the services Kitokey names"
    module: shell
    state: accepted
    after: [D294]
    acceptance:
      - "Given the transcript, the voices and the minutes, when « Service » is opened, then the own server is the last choice, after the services offered for that step; chosen, its address is asked beside its key, and it no longer needs « Advanced »; held by the window's e2e in both languages, red on main today"
      - "Given a key typed, when it is checked, then the three forms do the same: one button checks and keeps, « Cancel » leaves what was there; a refused key is not kept and its reason is said; held by the same e2e, by the keyboard too"
      - "Given settings written by an earlier version, when this one reads them, then the same service and the same key are used, with nothing asked; held by the shell's tests"
  - id: D298
    title: "The version to submit exists: its number, its notes in both languages, its packages for the three systems"
    module: install
    state: accepted
    after: [D258, D293, D294]
    acceptance:
      - "Given `main` with cycle 21's work in, when the version is made, then its packages come from CI for Windows, the Mac, Fedora, Debian and Ubuntu, each says the same number, and the release notes say in French and in English what changed since 1.1.1; held by the release's own checks"
      - "Given version 1.1.1 on Linux with a meeting and settings of its own, when the new one replaces it, then the meeting opens and plays, the settings are kept and no model already there is downloaded again; held by a run on CI; on Windows, the sheet cites the upgrade `windows-app.yml` plays and says what it does not hold"
      - "Given the signed list of models, when the version is about to be made, then it has been read against the market (rule 1 of `docs/project/rules/framing.md`), and the pull request says on which day"
---

# Cycle 22 — Kitokey can be bought

> The framework's words: `.nstack/handbook/glossary.md`. *(framer, to confirm)* marks what the framer proposes and the
> decider has not confirmed.

## Goal

Cycle 21 finishes the product for the Mac. What then stands between Kitokey and its first buyer is no
longer a feature: it is what the stores ask and show, what the site says, and the people's gestures. This cycle does the first two
and makes the third short. ADR-0022 wants Kitokey on sale on the Mac App Store before **2027-01-31**, three weeks after
this cycle's end. The seller's accounts, a real call by a tester and the stores' reviews set that date, not our lots: what needs
a person starts at once (*What needs a person*), and the version is submitted as soon as D298 is in, not at the end of the
cycle.

## Lots

```mermaid
flowchart LR
    LA["A · The site, true and ready to sell<br/>D290, D291, D292"]:::free
    LB["B · What the stores show and ask, what is tried<br/>D258, D293, D299"]:::free
    LC["C · The service a person chose<br/>D294, D295"]:::free
    LD["D · The version<br/>D298"]:::last
    LB --> LD
    LC --> LD
    classDef free fill:#065f46,color:#fff
    classDef shell fill:#1e3a8a,color:#fff
    classDef last fill:#7c2d12,color:#fff
```

**Legend**: green: waits for no lot; red-brown: last; an arrow: must be merged before.

| Lot | Name | Why this lot | Main risk |
|---|---|---|---|
| A | The site, true and ready to sell | One page, one reading of its claims, one publication | The decider's word to publish, which no agent replaces |
| B | What the stores show and ask, what is tried | One module and one subject: the pictures, the fields and the testers' page are read against the same app by one verifier, and `docs/store/` is approved once | A field a store adds between the reading and the submission |
| C | The service a person chose | Two: the forms share their code and their end-to-end run, and nothing else in the shell serves the first sale | A setting of an earlier version read wrongly: hence its own criterion |
| D | The version | Made once, from everything | A long run of every system's packages |

A lot has one verifier, who wrote none of it, and is one pull request within one module.

**Size** *(estimates, not measures)*: about 1,300 written lines beside the pictures, tests included: A 400, B 350, C 450, D 80.
One whole end-to-end run (C).

## The models read against the market

The reading of 2026-12-26 (cycle 21) stands: it is days old and was not made again. D298 makes it again before the version.
D249's record proposes Cohere Transcribe 2.0 nano for « faster »: see *Later*.

## Deliverables

### D290, D291, D292

The sentences and their replacements are in `docs/project/drawings/D247-a-meeting-read-again/sentences.md`. « Zero trackers »
was left open there; it becomes « Your meetings never read by us », as that table proposes *(framer, to confirm)*. The relay of
D266 is merged (#1918, #1920); the rest of that deliverable stays deferred until a server is chosen.

`kitokey.com` still shows its version of 2026-11-29, with a privacy policy of 28 November to which both stores will link. Lot A
is published before the public submission; the policy's page goes with it.

### D258

Cycle 21's last deliverable, of which only the words and their test are written. The decider moved it here on 2026-12-27: its
pictures serve the submission alone, and cycle 21 closes without waiting for them.

### D293

Nothing here sends anything to a store. fastlane's `deliver` could fill App Store Connect from the repository; for a first
version of some thirty fields, typed once, it costs more than it saves *(framer, to confirm)*; read again at the third version.
D258 makes the pictures and the declarations about error reports; D293 takes the rest and copies none of it.

### D299

#482 is on hold with dead links, and its page asks for an answer by e-mail: the coordinator rewrites the issue from the page.
On the Mac nothing waits for the version: each merge already sends a build to App Store Connect. D140 stays deferred: its code
is merged, and what is left is the testers' group and their answer in #426, two rows below.

### D294, D295

Promised to the decider with D287's record (« Candidate for cycle 22 »). The two defects were read in the code; the first
criterion of D294 is what shows them on a screen. The key typed for one's own server is not sent elsewhere today, as the
code reads: what is wrong is which service answers. The voices' form already asks the address typed, and already checks and
keeps in one gesture, as board 10 of D218 draws it: the two others follow it. No service is added. The version waits for D294
alone: D295 is the first to be cut.

### D298

The notices of the recording's and the export's programs (#1949) were corrected before this cycle: the version
carries them.

Its number is 1.2.0. Unless a server is chosen before, it is made without the error reports' address:
nothing is sent, and its declarations say so (PDR-0014, D265's test).

## What needs a person

In the order in which they are owed; each « unless it is done ».

**At once: they wait for no lot, and somebody outside must answer.**

| Deliverable | Who | The literal gesture |
|---|---|---|
| D293 | the decider | in App Store Connect, *Business*, *Agreements*, *Compliance*: declare the trader status and give the address, telephone and e-mail Apple verifies; **they are public on Kitokey's page in the European Union** |
| D293 | the decider | in App Store Connect, *Business*: accept the Paid Apps agreement, with the bank and tax details; the purchase can be tried only once it is *Active* |
| D293 | the decider | enrol in Apple's Small Business Program (<https://developer.apple.com/app-store/small-business-program/>): ADR-0022 counts on its 15 % |
| D293 | the decider | in App Store Connect, Kitokey, *In-App Purchases*: create the two products, with the names and prices #1980 gives |
| D293 | the decider | in Partner Center, *Account settings*, *Legal info*, *Developer*: read the Digital Services Act status, and complete the company's verification, the payout and the tax profile if they are owed |
| D299 | the decider | name one tester with a Windows 11 computer and one with a Mac, and give the coordinator nothing but their first names: their addresses are typed in the stores alone |
| D299 | the decider | in App Store Connect, *Users and Access*: add the Mac's tester as a user, role *Marketing*; then, once they have accepted, *TestFlight*, *Internal Testing*: create a group and add them. An internal tester must be a user first; an external one waits for Apple to review the build |

**During the cycle.**

| Deliverable | Who | The literal gesture |
|---|---|---|
| D299 | the Mac's tester | install from TestFlight, record a real call and answer in #426 |
| D299 | the decider | on a Mac, with a sandbox account: the trial, the purchase and the restoration, and answer in #2006 |
| D258, D293 | the decider | say the countries of sale; look at the pictures and approve the pull request: `docs/store/` is yours |
| D290 | the decider | look at the site's preview, approve PDR-0009's amendment, and say « publie » |

**Once the version is made (D298), in this order.**

| Deliverable | Who | The literal gesture |
|---|---|---|
| D298 | the decider | in Partner Center: submit the version with *Private audience*, the tester's personal Microsoft address in it |
| D298 | the Windows tester | install from that private page, record a real call and answer in #482 |
| D298 | the decider | in Partner Center: a new submission, *Public*; it cannot be made private again |
| D298 | the decider | in App Store Connect: submit the version **with its two purchases in the same submission**, once #426 and #2006 are answered |

## Risks and dated dependencies

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| The trader status not verified: developers report weeks of waiting ([one case](https://developer.apple.com/forums/thread/852615)) | Apple | the submission, which asks for it, and the sale in the European Union | declared this year *(framer, to confirm)* |
| Apple refuses the version: the trial's presentation, or the models downloaded | Apple | the sale; ADR-0022 says what is done then | none |
| No tester with a Windows 11 computer or a Mac | the decider | the public sale on that system; no deliverable | named by 2027-01-08 *(framer, to confirm)* |
| No server chosen for the error reports | the decider | the address in a version; no deliverable | none |

Decision records to read: from 2026-12-31 on, ADR-0013, ADR-0014, PDR-0002, PDR-0006, PDR-0009 and ADR-0020.
ADR-0028, due 2027-01-15, is read at cycle 23's closure. Owed before 2027-01-31 (ADR-0025): the testers'
part, on Windows and on the Mac: a transcript, voices and minutes with nothing for the person to install. The build of main receiving a
model from R2 was seen, read on 2026-12-28 in [ADR-0025](../../adr/0025-kitokey-runs-its-own-engines-and-fetches-their-default-models-itself.md).

A sale is not a criterion of this cycle: two companies decide it.

## Out of scope

A new transcription or voices engine; a feature a store does not ask for; anything sent to a store by an agent.

## Later

- **How long the first start takes** (PDR-0013, due 2027-03-31): no buyer sees it.
- **D266's server** for the error reports, and D140's acceptance, once #426 is answered.
- **« Faster » by Cohere Transcribe 2.0 nano** (D249): published figures give 4.86 % of words wrong in French against 13.30 %
  for whisper small. Not now, for three reasons: it needs a second transcription engine, not yet at its version 1, built and
  signed on three systems just before the first sale; no French figure on a meeting is published, and the project runs no
  benchmark of quality (rule 1 of `docs/project/rules/framing.md`); and its speed on a Mac is unknown. Read again when one of
  the engines Kitokey ships runs it, or when such a figure is published; at the latest at the framing after the first sale.
- `chrono` replaced in five modules (#1939), and the exceptions for `zip` and `quick-xml` read again: 2027-03-31.
- zbus (#2004): read each Monday, its exception on 2027-01-04.
- The error reports' sending off by default, in a later version: wanted by the decider (2026-12-24), no date.
- The search's results told to a screen reader on Linux (#1454): in WebKitGTK's hands; the report is ready, and waits for an account on its tracker.
- The verifiers' mutants played on the forge's machines; the progress page (#1912).
- The trials on Fedora and Ubuntu (#449, #255).

## Open questions

**Blocking:** none.

**Not blocking:**

- The countries of sale: proposed, every country each store serves.
- The error reports' server: proposed after the first sale; the version is submitted without it.

**If the end date comes with work left**, cut in this order *(framer, to confirm)*: D295, then D292. The rest is not cut.

## Closure

**Closed early, 2026-12-28**, before its end of 2027-01-10, with the outcome **completed**: the nine deliverables are delivered.
The decider's approval of this pull request is their word for it.

Version 1.2.0 is out for Linux. It is not the one the stores receive: on 2026-12-28 the decider chose that 1.3.0 is, with
everything left in it. Cycle 23 makes it, and takes over the rows of *What needs a person* that are still owed.

**Accepted (9 of 9)**, from their records (`nstack deliver --write-states`). Each line says only what the pull requests said was not
proven.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D290, D291, D292 | The site, true and ready to sell | #2029 | The page on a real telephone; the installation on a fresh Debian 13 |
| D258, D293, D299 | What the stores show and ask, the testers' pages | #2031 | The fields owed by the decider: named, not filled; a purchase and a real call on Windows and on a Mac |
| D294, D295 | The service a person chose | #2030 | Windows and the Mac by hand; a real screen reader |
| D298 | Version 1.2.0 | #2045, #2051 | The Mac's app at the version's own commit: GitHub gave it no Mac. It was green one commit before (99e146e0), the number alone having changed since |

**Held otherwise than written**:

- **D258**, last criterion: Bugsink was chosen on 2026-12-28, after the version was made. 1.2.0 is given no address and sends
  nothing; the policy and the stores' declarations change with 1.3.0 (D301, D303).
- **D298**, first criterion: 1.2.0 goes to Linux alone; nothing of it is submitted to a store. The decider accepted on 2026-12-28 that
  its Mac package was not seen, for want of a Mac. Copr's own run (52318557230) stayed red, a check of ours refusing the links rpm
  makes: the packages it published were tried again on Fedora 43, 44 and 45 with the check corrected (#2053), all green.
- **From here to 1.3.0**, a merge does not wait for a Mac that GitHub does not give; 1.3.0 is not given out before every check of the
  Mac is green, the trash included (the decider, 2026-12-28).

**Deferred**: none.

**Outside the cycle**: the voices asked in number on a short call (#2047), another number of voices said whoever told them (#2049),
and `chrono` replaced in transcription, summary, shell and capture (#2047, #2048, #2049, #2050), its dates played on the Mac (#2054).

**A trial held by a person**: a real call recorded on Fedora, done by the decider on 2026-12-28 (#449, closed), which D41 waited for.

**The open issues**, sorted on 2026-12-28 by a session that did not frame this cycle: none done, duplicate or obsolete; all are
kept. #1939, #2043 and #2046 enter cycle 23, and #2040 is corrected by #2049, outside any cycle. #426, #482, #2006 and #255 wait for
a person's trial, #1454 for its report to WebKit, and #1912 for its trial's end, 2027-01-31. #129 is the project's log.

**Success criteria moved**: none recorded.

**Due at this closure**: none. The six records of 2026-12-31, and ADR-0028 of 2027-01-15, are read in cycle 23 from their day on.

**Documents brought current:** by this pull request, this file and cycle 23's. By the deliverables' own: the site and the README
(#2029), the privacy policy, `docs/store/` and the testers' pages (#2031). The module map did not change.
