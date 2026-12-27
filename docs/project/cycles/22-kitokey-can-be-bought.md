---
goal: "Kitokey can be bought: the two stores have all they ask for, the site and every page say only what is true and lead to the store, and a person who chose a service of their own is shown that one"
status: proposed          # the decider accepts
appetite_weeks: 2         # (framer, to confirm)
start: 2027-01-10         # cycle 21's end; its closure, if earlier, moves both dates
end: 2027-01-24           # start + appetite: the circuit breaker
lots:  # the order planned; one module each (C13, docs/project/tools/lots.py)
  - {id: A, deliverables: [D266, D290, D291]}
  - {id: B, deliverables: [D140, D292, D293]}
  - {id: C, deliverables: [D294, D295, D296]}
  - {id: D, deliverables: [D297], alone: "one notice of capture's, which nothing else ready in capture goes with"}
  - {id: E, deliverables: [D298], alone: "one notice of export's, which nothing else ready in export goes with"}
  - {id: F, deliverables: [D299], alone: "one notice of the voices' program, which nothing else ready in transcription goes with"}
deliverables:
  - id: D266
    title: "Technical error reports reach us through an address of our own, and the server that reads them is changed by one setting"
    module: site
    state: ready          # deferred by cycle 20; back under its id and title, its criteria unchanged
    acceptance:
      - "Given a report in Sentry's format sent to the address on kitokey.com, when the relay receives it, then the server that its one setting names receives it, under that server's own project and key; the setting changed, the next report reaches the other server and nothing else changes, Kitokey included; held by the module's tests on two fake servers, red on main today"
      - "Given GlitchTip and Bugsink, each in a container, when the same report is sent through the relay and the setting is changed between the two, then each shows it with its version, its program and its place in the code; held by the sheet"
      - "Given a report with a field that is not on PDR-0014's list, or a model that is not in Kitokey's signed list, another kind of envelope, a body too large or not in the format, when the relay reads it, then the field is dropped or the whole refused, and nothing of it is in the relay's log; held by the module's tests"
      - "Given the sender's IP address, which reaches the relay with the request, when a report is relayed, then the relay neither keeps it, its log included, nor passes it on; held by the module's tests, which read what the server receives, headers included"
      - "Given no setting, when a report is sent, then the relay refuses it and calls nobody; a server that does not answer is given up after a written time and is not asked twice; held by the module's tests"
      - "Given the relay, when it is merged, then an ADR is proposed for the format and the relay, and the text the privacy policy and each store's declaration need before the address is given to a version is written in it; held by the sheet"
      - "Given the site and the README, when they are read in both languages, then what they promise is said of the meetings, and none says that nothing leaves the computer, that nothing ever leaves by itself or that Kitokey has no server; held by a test of the module that refuses the old sentences of D247's table, red on main today; merged and live before a version is given the address"
  - id: D290
    title: "The site says of each system what Kitokey does there today: its trial, its price, how it is installed, what is ready"
    module: site
    state: ready
    acceptance:
      - "Given the trial, when the page says it, then Windows' is 14 days and 10 meetings, whichever comes last, and the Mac's 14 days, in French and in English; held by a test of the module, red on main today"
      - "Given what `main` does (the voices told apart, the search, the formats, the PDF, Ubuntu's PPA), when the page names it, then nothing done is « Soon » or missing, and nothing said is not done; an agent that wrote none of it reads every claim against the app, and its table is in the pull request"
  - id: D291
    title: "The site leads each person to their system's store the day Kitokey is there, and says so until then"
    module: site
    state: ready
    acceptance:
      - "Given one setting for each store, its page's address, when it is empty, then the page offers to be told, as today; when it is filled, then the store's button takes that place for that system, and the other system's is unchanged; held by the module's tests in both languages, red on main today"
      - "Given a person on Windows, on a Mac, on Linux or on a telephone, when the page opens, then the first button is their system's, and the others stay reachable by the keyboard; without JavaScript every system is offered; held by the module's tests"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: ready          # deferred by cycle 20; back under its id and title, its criteria unchanged
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D292
    title: "Everything a store asks before a first sale is written once, up to date, in both languages"
    module: install
    state: ready
    after: [D266]
    acceptance:
      - "Given the fields each store asks for a first paid version, as its own pages list them (source and date), when `docs/store/` is read, then each has its value, or the name of who owes it and where it is typed: for the Mac, the privacy answers, the age rating, the support and marketing addresses, the copyright and the two purchases with their review picture; for both, the price, the countries, the seller's details and the release notes; held by a test that refuses a field with neither, red on main today"
      - "Given those values, when they are read beside the app, `docs/privacy.md` and PDR-0014, then none contradicts them: the voices' model is named, the error reports are said as the version submitted does them, and no address is a former one; held by the sheet"
  - id: D293
    title: "The version to submit exists: its number, its notes in both languages, its packages for the three systems"
    module: install
    state: ready
    after: [D294, D295, D297, D298, D299]
    acceptance:
      - "Given `main` with cycle 21's work in, when the version is made, then its packages come from CI for Windows, the Mac, Fedora, Debian and Ubuntu, each says the same number, and the release notes say in French and in English what changed since 1.1.1; held by the release's own checks"
      - "Given version 1.1.1 with a meeting, settings and models of its own, when the new one replaces it on Linux and on Windows, then the meeting opens and plays, the settings are kept and nothing is downloaded again; held by a run on CI for each"
      - "Given the signed list of models, when the version is about to be made, then it has been read against the market (rule 1 of `docs/project/rules/framing.md`) and the notes say on which day"
  - id: D294
    title: "« Check the key » asks the service the person sees, never another"
    module: shell
    state: ready
    acceptance:
      - "Given a service at an address of one's own and a key kept for OpenRouter, when the key is checked, for the transcript, the voices and the minutes, then the address written is the one asked and no other service hears of it; held by the window's e2e with a stand-in for each service, red on main today for the transcript and the minutes"
      - "Given an address of one's own saved, when Settings open again, then no form shows OpenRouter as the service in use; held by the same e2e, red on main today"
  - id: D295
    title: "A person's own server is a choice of « Service », as OpenRouter, OpenAI and Mistral are"
    module: shell
    state: ready
    after: [D294]
    acceptance:
      - "Given the transcript, the voices and the minutes, when « Service » is opened, then the own server is the last choice, after the three names; chosen, its address is asked beside its key, and it no longer needs « Advanced »; held by the window's e2e in both languages, red on main today"
      - "Given a key typed, when it is checked, then the three forms do the same: one button checks and keeps, « Cancel » leaves what was there; a refused key is not kept and its reason is said; held by the same e2e, by the keyboard too"
      - "Given settings written by an earlier version, when this one reads them, then the same service and the same key are used, with nothing asked; held by the shell's tests"
  - id: D296
    title: "How long Kitokey takes to be « Ready » the first time is measured at each end-to-end run"
    module: shell
    state: ready
    acceptance:
      - "Given a first start, when the end-to-end run plays it, then it writes the time from « Download » to « Ready » with the downloads served beside it, over at least ten starts, with the median and the machine; what a person's network adds is said beside it, calculated from the files' size and never measured here; held by the e2e, red on main today"
      - "Given that median, when it is read for PDR-0013's criterion, then the record says that it holds Kitokey's own part alone, and that it is no figure shown to anybody (rule 4 of `docs/project/rules/always.md`)"
  - id: D297
    title: "The notices of the recording's program name every author whose licence asks for it"
    module: capture
    state: ready
    acceptance:
      - "Given the module's third-party notices, when they are read, then no text is left with a blank `<year>` or `<copyright holders>`, and the five packages it covered name their authors as their sources do; held by the test the shell has for its own (`the_notices_name_the_authors_and_no_blank_form`), red on main today"
  - id: D298
    title: "The notices of the export's program name every author whose licence asks for it"
    module: export
    state: ready
    acceptance:
      - "Given the module's third-party notices, when they are read, then no text is left with a blank `<year>` or `<copyright holders>`, and `docx-rs` and `libm` name their authors as their sources do; held by the test the shell has for its own (`the_notices_name_the_authors_and_no_blank_form`), red on main today"
  - id: D299
    title: "The notices of the voices' program name every author whose licence asks for it"
    module: transcription
    state: ready
    acceptance:
      - "Given the module's third-party notices, when they are read, then KISS FFT's licence stands there with its author's name in it, and no blank form is left; held by the test the shell has for its own (`the_notices_name_the_authors_and_no_blank_form`), red on main today"
---

# Cycle 22 — Kitokey can be bought

> The framework's words: `.nstack/handbook/glossary.md`. *(framer, to confirm)* marks what the framer proposes and the
> decider has not confirmed.

## Goal

Cycle 21 finishes the product for the Mac and photographs it. What then stands between Kitokey and its first buyer is no
longer a feature: it is what the stores ask, what the site says, and the people's gestures. This cycle does the first two
and makes the third short. ADR-0022 wants Kitokey on sale on the Mac App Store before **2027-01-31**, one week after this
cycle's end: Apple's review and its verification of the seller are outside our hands, so what needs the decider starts the
day this cycle is accepted, and does not wait for its lots.

## Lots

```mermaid
flowchart LR
    LA["A · The site, true and ready to sell<br/>D266, D290, D291"]:::free
    LB["B · The stores' submission<br/>D140, D292, D293"]:::last
    LC["C · The service a person chose<br/>D294, D295, D296"]:::free
    LD["D · The recording's notices<br/>D297"]:::free
    LE["E · The export's notices<br/>D298"]:::free
    LF["F · The voices' notices<br/>D299"]:::free
    LA --> LB
    LC --> LB
    LD --> LB
    LE --> LB
    LF --> LB
    classDef free fill:#065f46,color:#fff
    classDef shell fill:#1e3a8a,color:#fff
    classDef last fill:#7c2d12,color:#fff
```

**Legend**: green: waits for no lot; blue: the shell; no colour: another module; an arrow: must be merged before.

| Lot | Name | Why this lot | Main risk |
|---|---|---|---|
| A | The site, true and ready to sell | One page, one reading of its claims, one publication | The decider's word to publish, which no agent replaces |
| B | The stores' submission | What is typed in the two stores and the version it describes: one subject, verified against the same stores' pages | A field a store adds between the reading and the submission |
| C | The service a person chose | Three forms that share their code and their end-to-end run; the measure rides that run | A setting of an earlier version read wrongly: hence its own criterion |
| D | The recording's notices | A licence's condition, met before anything is sold | `capture` is critical: the decider approves |
| E | The export's notices | The same, in its own module | none known |
| F | The voices' notices | The same, in its own module; KISS FFT's text is the library's own file | The tool that writes the notices may need a rule of its own |

A lot has one verifier, who wrote none of it, and is one pull request within one module.

**Size** *(estimates, not measures)*: about 1,400 written lines, tests included: A 400, B 350, C 600, D to F under 60 each
beside the generated notices. One whole end-to-end run (C).

## The models read against the market

The reading of 2026-12-26 (cycle 21) stands: it is days old and was not made again. D293 makes it again before the version.
D249's record proposes Cohere Transcribe 2.0 nano for « faster »: see *Later*.

## Deliverables

### D266

The relay and its contract are merged (#1918, #1920): what is left is its last criterion, the sentences that are no longer
true (« Nothing leaves your computer », « No Kitokey server », « nothing ever leaves on its own »), whose replacements are
written in `docs/project/drawings/D247-a-meeting-read-again/sentences.md`. « Zero trackers » was left open there; it becomes
« Your meetings never read by us », as that table proposes *(framer, to confirm)*. The verifier plays the other criteria
again, or cites the sheet that held them. Choosing the server is not in it.

PDR-0009 is amended in the same pull request: its promise is one of these sentences, and its criterion of 2026-12-31, the
store's button on the page, could not be met before a store sells Kitokey. The decider's to approve.

### D290, D291

`kitokey.com` still shows its version of 2026-11-29, the privacy policy the two stores will link to included. Lot A is
published before a version is submitted.

### D140

Its build reaches TestFlight at each merge. Left: the internal group (a person's gesture) and a tester's install and real
call (#426). A result that shows a defect is corrected outside this deliverable.

### D292

Nothing here sends anything to a store. fastlane's `deliver` could fill App Store Connect from the repository; for a first
version of some thirty fields, typed once, it costs more than it saves *(framer, to confirm)*; read again at the third version.
D258 (cycle 21) makes the pictures and the declarations about error reports; D292 takes the rest and copies none of it.

### D293

Its number is 1.2.0 *(framer, to confirm)*. Unless a server is chosen before, it is made without the error reports' address:
nothing is sent, and its declarations say so (PDR-0014, D265's test).

### D294, D295

Promised to the decider with D287's record (« Candidate for cycle 22 »). The two defects were read in the code; the first
criterion of D294 is what shows them on a screen. The key typed for one's own server is not sent elsewhere today, as the
code reads: what is wrong is which service answers. « Check the key » becomes one gesture that checks and keeps, as the
voices' form does already and as board 10 of D247 draws it. No service is added.

### D296

PDR-0013 asks for a median under one minute by 2027-03-31 and nothing measures it. The end-to-end run downloads nothing real:
the measure holds what Kitokey itself takes.

### D297, D298, D299

#1949, whose part in the shell and in transcription is done (#2007, #1990): closed by the last of the three.

## What needs a person

In the order of their delay: the first two depend on somebody outside.

| Deliverable | Who | The literal gesture |
|---|---|---|
| D292 | the decider | in App Store Connect, *Business*, *Agreements*, *Compliance*: declare the trader status and give the address, telephone and e-mail Apple verifies; **they are public on Kitokey's page in the European Union** |
| D292 | the decider | in App Store Connect, *Business*: accept the Paid Apps agreement, with the bank and tax details, unless it was done in cycle 21 |
| D292 | the decider | in Partner Center, *Account settings*, *Legal info*, *Developer*: read the Digital Services Act status, and complete the company's verification, the payout and the tax profile if they are owed |
| D292 | the decider | say the countries of sale; approve the pull request: `docs/store/` is yours |
| D266 | the decider | look at the site's preview, approve PDR-0009's amendment, and say « publie » |
| D140 | the decider | in App Store Connect, *TestFlight*, *Internal Testing*: create a group and add the testers |
| D140 | a tester | install from TestFlight, record a real call and answer in #426 |
| D293 | a tester | on a Windows 11 computer, the private audience's test (`docs/store/private-audience-test.md`), and answer in #482 |
| D293 | the decider | on a Mac, with a sandbox account: the trial, the purchase and the restoration, and answer in #2006 |
| D293 | the decider | submit the version in each store, with the fields D292 gives |
| D297 | the decider | approve its pull request: `modules/capture/` is yours |

## Risks and dated dependencies

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| The trader status not verified: developers report weeks of waiting ([one case](https://developer.apple.com/forums/thread/852615)) | Apple | the sale in the European Union; no deliverable | declared by 2027-01-08 *(framer, to confirm)* |
| Apple refuses the version: the trial's presentation, or the models downloaded | Apple | the sale; ADR-0022 says what is done then | none |
| No tester with a Windows 11 computer or a Mac | the decider | the public sale on that system; no deliverable | 2027-01-20 *(framer, to confirm)* |
| No server chosen for the error reports | the decider | the address in a version; no deliverable | none |

A sale is not a criterion of this cycle: two companies decide it.

## Out of scope

A new transcription or voices engine; a feature a store does not ask for; anything sent to a store by an agent.

## Later

- **« Faster » by Cohere Transcribe 2.0 nano** (D249): published figures give 4.86 % of words wrong in French against 13.30 %
  for whisper small. Not now, for three reasons: it needs a second transcription engine, not yet at its version 1, built and
  signed on three systems just before the first sale; no French figure on a meeting is published, and the project runs no
  benchmark of quality (rule 1 of `docs/project/rules/framing.md`); and its speed on a Mac is unknown. Read again when one of
  the engines Kitokey ships runs it, or when such a figure is published; at the latest at the framing after the first sale.
- `chrono` replaced in five modules (#1939), and the exceptions for `zip` and `quick-xml` read again: 2027-03-31.
- zbus (#2004): read each Monday, its exception on 2027-01-04.
- The error reports' sending off by default, in a later version: wanted by the decider (2026-12-24), no date.
- The search's results told to a screen reader on Linux (#1454): in WebKitGTK's hands.
- The verifiers' mutants played on the forge's machines; the progress page (#1912).
- The trials on Fedora and Ubuntu (#449, #255).

## Open questions

**Blocking:** none.

**Not blocking:**

- The countries of sale: proposed, every country each store serves.
- The error reports' server: proposed after the first sale; the version is submitted without it.

**If 2027-01-24 comes with work left**, cut in this order *(framer, to confirm)*: D296, D295, D291. D266, D290, D292, D293 and the
three notices are not cut.

## Closure

<Written at the end.>

**Documents brought current:** <at closure>
