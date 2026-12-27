---
goal: "Kitokey can be sold on the Mac App Store: its trial and its purchase work there; and what still costs a person something for nothing is gone: recordings left ten times too large, a refusal that says « try again later » when trying again changes nothing, a long meeting's tasks cut short, a small computer that is told nothing"
status: closed            # accepted on the day below; started by cycle 20's early closure, 2026-12-27 (C5); closed early on the day of `ended_on`
appetite_weeks: 2
start: 2026-12-27         # cycle 20's early closure
end: 2027-01-10           # start + appetite: the circuit breaker
accepted_on: 2026-12-26   # the decider accepted the content, the lots, two weeks and the order of the cuts, in their conversation with the coordinator; D258 added last the same day, on their word
outcome: shipped          # closed early: what is delivered ships; D258 moved to cycle 22
ended_on: 2026-12-27      # <TO CONFIRM: the closing date; the day of drafting stands here>
lots:  # the order planned; no person, state or size (docs/project/tools/lots.py checks it)
  - {id: A, deliverables: [D139, D279, D281, D282, D284], after: []}
  - {id: B, deliverables: [D271, D275, D273, D274, D276, D277], after: []}
  - {id: C, deliverables: [D270, D272, D278, D280, D283, D289], after: [A, B]}
  - {id: D, deliverables: [D285, D286, D249, D287, D288], after: []}
  - {id: E, deliverables: [D258], after: [C, D]}
deliverables:
  - id: D139
    title: "On macOS, the trial and the purchase are the Mac App Store's: a « 14-day Trial » at Tier 0 and the unlock through StoreKit, said before the trial starts; the meetings never locked (PDR-0010)"
    module: shell
    state: accepted       # deferred by cycle 13; back under its id and title, its criteria written again from what the probe of 2026-12-26 showed
    acceptance:
      - "Given StoreKit's test configuration, when the Swift file that talks to the store is run by `xcodebuild test` in a host application on CI's Mac, then the trial is listed at 0, bought, read back with its date, and the unlock is bought, restored and refunded; every call ends within a written time, and « nothing owned » is an answer only once the app's own transaction could be read"
      - "Given a purchase date stood in, when the rule is asked, then the thirteenth day records and the fifteenth is refused with the unlock offered; bought or restored, it records with no restart; the store unreadable, it records and the log says so once; a build from the sources has no limit; a recording under way is never cut; held by the shell's tests, red on main today"
      - "Given Kitokey from the Mac App Store and no purchase, when it starts the first time, then it says before the trial starts how long it lasts, what stops when it ends and the price of the unlock, as Apple gives it and never written in the code; « Start the trial », « Buy » and « Restore » are reached by the keyboard, and Settings say the days left; held by the window's e2e with the store stood in, in French and in English, red on main today"
      - "Given the trial ended and no unlock, when a meeting already made is opened, then it opens, plays and exports as before (PDR-0001); held by the same e2e; the stand-in of the store is in no release build, held by a test"
  - id: D249
    title: "Study: which engine should hear the meeting and tell its voices apart next, and does one do both?"
    module: null
    state: accepted       # taken out of cycle 20 on 2026-12-24 as Parakeet v3 through transcribe.cpp; widened by the reading of the models, 2026-12-26
    acceptance:
      - "Given the engines shipped (whisper.cpp, sherpa-onnx) and transcribe.cpp, each at a named version, when they are compared for the transcript and for the voices, then a record says, each with its source and date: the models each runs, whether they give times, their published errors in French and in English, the systems and graphics cards covered, the licences, the open defects, and what a change would cost in Kitokey"
      - "Given that record, when it concludes, then it says keep or change for each of the two steps, read against this threshold: a change is proposed only if the published errors are lower in French and in English, no system is lost and the times are kept; where no French figure exists, it says so; and it says whether « faster », whisper small, still keeps its promise in French"
  - id: D287
    title: "Study: which differences between Kitokey and its accepted drawings are still worth correcting before testers see it?"
    module: null
    state: accepted       # <TO CONFIRM: #2016 merged, then D287's delivery recorded>
    acceptance:
      - "Given the design differences noted since 2026-11-30 and the finished screens of cycle 20, when an agent that drew none of them reads each screen captured in its accepted board's state beside that board, in one language and one theme, then a record sorts every difference found as corrected already, to correct, or accepted as it is, each with its screenshot or named as having none; those to correct are ranked by what a person notices, with their size; the boards not read are named, in the record and under D287 below"
      - "Given that list, when the decider reads it, then their answer is recorded: which enter a cycle, and which are closed for good"
  - id: D288
    title: "Study: why does a screen reader on Linux say nothing of the search's results?"
    module: null
    state: accepted
    acceptance:
      - "Given the search as shipped, when the accessibility events the page's engine sends are read on a session with no person in it, then a record says whether the event a screen reader waits for is sent, with its attributes, and names where it is lost: our page, WebKitGTK or the screen reader; if ours, the smallest correction is tried and its event shown; if not, the defect is ready to be reported to who holds it (#1454)"
  - id: D270
    title: "The recording's contract says how a track left as WAV becomes its FLAC later, the same samples"
    module: contracts
    state: accepted
    acceptance:
      - "Given `recording/v1`, when it is read, then it names the command that compresses what was left, what it takes, its lines and its end, and what a reader sees while it runs: the WAV, the FLAC or both, never neither; what `record` promises at its end is said for that run; nothing a consumer reads today is removed; held by the contract's checks"
  - id: D271
    title: "The transcript's contract names a request the service refused, apart from a service that failed"
    module: contracts
    state: accepted
    acceptance:
      - "Given `transcript/v1`, when a service refuses a request with another status than those it names already (a 422, for one), then the page gives that refusal its own code and what the person can do; a reader that does not know the code still ends on a failure; held by the contract's checks"
  - id: D275
    title: "Sending uses the TLS provider its libraries maintain, and the choice is proven on the three systems"
    module: send
    state: accepted
    acceptance:
      - "Given `kitokey-send` built for Linux and Windows, when what it links is read, then it is aws-lc-rs and *ring* is absent; the Mac is unchanged; held by the module's test, red on main today"
      - "Given the pull request, when it is read, then it gives the size of the program and the time of its build before and after, and how Windows is built (prebuilt objects, or NASM installed), with the reason; every package that carries it is built by CI (deb, rpm, PPA, Windows)"
      - "Given a system's build that refuses it, when that is known, then every module stays as it is, a test says why, and D274, D277 and D280 are dropped: a refusal proven closes this deliverable"
  - id: D285
    title: "A dependency with a known vulnerability or a licence we do not accept is refused before it is merged"
    module: install
    state: accepted
    issues: ["#1155"]
    acceptance:
      - "Given the seven lock files of the six modules in Rust (`modules/transcription/voices` has its own), when a pull request changes one, and once a week, then `cargo-deny` reads its advisories and its licences; one with a known vulnerability, withdrawn, or under a licence not accepted fails the check; held by a case of each kind, seen red"
      - "Given what the first run finds, when it ends, then each finding is corrected, or is an exception with its reason and the date it is read again; the accepted licences are written in one list of reference, the check and the notices accept the same ones, and a difference between them is refused"
  - id: D286
    title: "What stays on a Windows computer after Kitokey is removed is said truly, with how to delete it"
    module: install
    state: accepted
    issues: ["#1933"]
    acceptance:
      - "Given a person who used the zip and then the Store's package, when the package is removed, then the folders that stay are those `docs/privacy.md` and `docs/support.md` name, each with how to delete it; held by the package's trial on Windows, which compares the folders with the pages, red on main today"
  - id: D272
    title: "A recording whose compression was interrupted is compressed later, and never at the cost of a sample"
    module: capture
    state: accepted
    after: [D270]
    acceptance:
      - "Given a WAV left alone, one beside a FLAC half written, and one beside its whole FLAC, when the command runs, then each ends as one FLAC read back equal, sample by sample; the WAV goes only after that; held by the module's tests, red on main today"
      - "Given the command stopped at each of its steps, when the folder is read, then the track is there whole; given two programs on one meeting, a recording included, then one works and the other leaves it for later; held by the module's tests"
      - "Given a meeting older than FLAC, or one a crash ended, when the command runs, then it is not touched; given a player that holds the WAV on Windows, then nothing is lost and the WAV is said kept; held by the module's tests, run by CI on the three systems"
  - id: D273
    title: "A transcription service's refusal reaches the person as a refusal"
    module: transcription
    state: accepted
    after: [D271]
    acceptance:
      - "Given a service that answers 422, or another refusal the contract does not name one by one, when it is asked, then the failure carries the contract's code for a refused request, and neither the key nor the context is in the sentence; held by the module's tests on a fake service, red on main today"
      - "Given the refusals named already (400 to 404, 429, 500 and over), when they come, then their codes are today's; held by the same tests"
  - id: D274
    title: "Transcription uses the same TLS provider as sending"
    module: transcription
    state: accepted
    after: [D275]
    acceptance:
      - "Given the module's two programs built for Linux and Windows, when what they link is read, then it is aws-lc-rs and *ring* is absent, what a build script alone uses set apart; the Mac is unchanged; held by the module's test, red on main today"
  - id: D276
    title: "On a long meeting full of tasks, the minutes come whole and the tasks of its end are there"
    module: summary
    state: accepted
    issues: ["#1437"]
    acceptance:
      - "Given a transcript of any length, when its minutes are asked, then it is asked for in parts whose answer fits under the engine's limit, an answer cut is asked again in smaller parts, and putting the parts together loses no task and groups them by subject; held by the module's tests with the engine stood in, on the invented meeting of 370 lines where some 240 assign a task (`modules/summary/scripts/repro_minutes.py`), red on main today; one run by the recommended model of least memory gives whole minutes, and the record names each tenth that assigns a task and has none in them, its counts and times an example, never a threshold (rule 4 of `docs/project/rules/always.md`)"
      - "Given the ordinary meeting of the bench, when its minutes are asked before and after, then the request sent is the same byte for byte, so that nothing in it can lose a task, a decision or a time; both requests kept and compared by the verifier"
      - "Given a long meeting asked in parts, when its request is compared with an ordinary meeting's, then the ordinary one is unchanged, byte for byte, and the long one's is kept as D276 writes it: each task under keys of its own, its line written by the program (decided on 2026-12-26). The record gives what was measured on the invented meeting with the recommended model of least memory: before, a task from three tenths in ten in one run and no minutes in another; after, whole minutes and a task from nine tenths in ten in one run, an example and never a threshold (rule 4 of `docs/project/rules/always.md`). The limit left, a model may still leave a task out or give it a wrong time, is written in `modules/summary/README.md`, with nothing added to `docs/support.md`"
  - id: D277
    title: "The minutes use the same TLS provider as sending"
    module: summary
    state: accepted
    after: [D275]
    acceptance:
      - "Given `kitokey-summary` built for Linux and Windows, when what it links is read, then it is aws-lc-rs and *ring* is absent; the Mac is unchanged; held by the module's test, red on main today"
  - id: D281
    title: "A duration is written one way on every screen, and an English hour too"
    module: shell
    state: accepted
    issues: ["#1578"]
    acceptance:
      - "Given a meeting's page, its player, its transcript, the search and what is copied, when a duration is shown or read aloud, then the same value is written the same way everywhere; given English, then an hour has no leading zero, in the window as in a notification; held by the shell's tests and the e2e, red on main today"
  - id: D282
    title: "After an export, one press shows the file where it was put"
    module: shell
    state: accepted
    issues: ["#1326"]
    acceptance:
      - "Given an export written, when the page says so, then « Show » is beside the sentence and opens the file's folder in the system's own file manager; a dialog closed or a file refused shows no button; a folder that cannot be opened is said; held by the e2e in French and in English, red on main today"
  - id: D283
    title: "When a transcription service refuses a request, Kitokey says what to change instead of « try again later »"
    module: shell
    state: accepted
    after: [D273]
    acceptance:
      - "Given a service that answers 422 in Settings' test and in a meeting, when the failure is shown, then the sentence says the request was refused and what can be changed (the model, or this computer's engine), and never to try again later; a failing service still says to; held by the shell's tests and the e2e on a fake service, red on main today"
  - id: D284
    title: "Settings' switches are drawn by one piece of code, and nothing seen changes"
    module: shell
    state: accepted
    issues: ["#1756"]
    acceptance:
      - "Given every switch of Settings, in each of its states, French and English, when it is drawn before and after, then what is drawn is identical, attribute for attribute; held by a comparison in the pull request and the e2e of Settings"
  - id: D278
    title: "A recording left too large is made small by itself, when Kitokey has nothing else to do"
    module: shell
    state: accepted
    issues: ["#1215"]
    after: [D272]
    acceptance:
      - "Given a meeting whose track stayed WAV, when no recording, transcript or minutes is under way or waiting, then it becomes FLAC with nothing asked and nothing shown, and it plays, is transcribed again and exports as before; held by the e2e, red on main today"
      - "Given that work under way, when a recording starts, then it starts without waiting for that work to end, and the work stops and is taken up later; given the audio deleted meanwhile, then no file of it comes back; held by the shell's tests and the e2e"
  - id: D279
    title: "On a computer with little memory, the minutes take less of it, and the person is told before a long wait"
    module: shell
    state: accepted
    issues: ["#1798"]
    acceptance:
      - "Given a model on this computer, when its engine starts, then its context takes no more than 55 % of what it takes today, on the three systems, by an option the shipped engine documents; what the option does to a text is said from published results, with their source and date; if they show a loss, it is used only where the memory would not be enough; held by the shell's tests, red on main today"
      - "Given a meeting whose minutes need more memory than the computer has, calculated from the file and its context, when they are asked for, then the page says so before it starts and offers what fits; given minutes the processor will write, then the page says beforehand that it takes longer, with a duration only when this computer has measured one; held by the shell's tests and the e2e, the memory stood in"
  - id: D280
    title: "The window's own downloads use the same TLS provider as sending"
    module: shell
    state: accepted
    after: [D275]
    acceptance:
      - "Given Kitokey built for Linux and Windows, when what it links is read, then it is aws-lc-rs and *ring* is absent; the Mac is unchanged; a model is downloaded on both by CI; held by the shell's test, which names the provider, red on main today"
  - id: D289
    title: "The five differences D287 ranks on Kitokey's screens are gone"
    module: shell
    state: accepted       # added on 2026-12-27: the decider's answer to D287, the five differences its record ranks
    after: [D139, D281, D287]
    acceptance:
      - "Given a meeting kept confidential, when it is recorded, then the bar's lock is violet as on the meeting's page and in the list; and given tasks assigned to other people, when « Actions » are read, then their names are not in the blue of « You »; each held by a check that reads the colours in light and dark, red on main today"
      - "Given a window 1440 px wide, in French and in English, when a meeting is open, then the transcript's search and its icons hold on one line; and given Formats, when its groups are read, then a clear space stands before « Built-in », as before every group; held by the window's e2e, which measures both, red on main today"
      - "Given a voice to name, in French, when its button is read, then it says « Nommer », and « Enregistrer » starts a recording and nothing else on a meeting's page; held by the checks that read the word, red on main today"
  - id: D258
    title: "The stores show Kitokey as it is: the screenshots made once, on the finished screens"
    module: install
    state: deferred       # moved to cycle 22 (the decider, 2026-12-27); deferred by cycle 20 before (2026-12-26), its first criterion widened to this cycle's screens
    after: [D139, D279, D281, D282, D283, D284, D287, D289]
    acceptance:
      - "Given the stores' four shots, when the screens of D250, D251, D254 to D257, D260, D263, D264 and D269, and of this cycle's D139, D279 and D281 to D284, are merged, or cut, then they are made once, in French and English, for Windows and the Mac, from an invented meeting, at the sizes each store asks for; until then a pull request makes one again only when a test of the shots fails; held by the sheet, and the decider's approval of `docs/store/`"
      - "Given the listings, when their files are read, then every shot they name exists at its size, in both languages, and no sentence promises what the shots do not show; held by the test of the listings' files and the sheet"
      - "Given the shots and the system's requests for the microphone and the sound (`modules/install/mac/words.json`), when their words are read in both languages, then what they promise is said of the meetings and none says that nothing leaves the computer or the Mac; held by a test that refuses the old sentences of D247's table there, D265's exception for the shots gone, red on main today; merged before a version is given the address"
      - "Given the server the decider chose for the error reports, when `docs/privacy.md`, each store's declaration and the release notes are read in both languages, then they say that technical error reports are sent by default, what leaves, to whom, how long it is kept and how to turn it off (taken from cycle 20's D265); held by the sheet; no server chosen, then no version is given the address, D265's test refuses the build, and the closure says so"
---

# Cycle 21 — Kitokey on sale on the Mac

> The framework's words: `.nstack/handbook/glossary.md`. *(framer, to confirm)* marks what the framer proposes and the
> decider has not confirmed.

## Goal

Cycle 20 finishes what the stores show. On Windows and Linux nothing more is needed to sell or to give Kitokey; on the
Mac, its trial and its purchase do not exist yet: D139 is what stands between a finished Kitokey and its sale there. It
goes first. Beside it, other modules correct what still costs a person something for nothing, so that the shell's queue
no longer holds everyone.

## Lots

```mermaid
flowchart LR
    LA["A · The Mac's trial and the window<br/>D139, D279, D281, D282, D284"]:::free
    LB["B · Services and long meetings<br/>D271, D275, D273, D274, D276, D277"]:::free
    LC["C · The recording kept<br/>D270, D272, D278, D280, D283, D289"]
    LD["D · Dependencies and studies<br/>D285, D286, D249, D287, D288"]:::free
    LE["E · The stores' screenshots<br/>D258"]:::last
    LA --> LC
    LB --> LC
    LC --> LE
    LD --> LE
    classDef free fill:#065f46,color:#fff
    classDef shell fill:#1e3a8a,color:#fff
    classDef last fill:#7c2d12,color:#fff
```

**Legend** — green: waits for no lot · blue: the shell · red-brown: last · no colour: another module · an arrow: must be
merged before. Drawn from `lots` by `docs/project/tools/lots.py --diagram`.

| Lot | Name | Module | Pull requests | Why this lot | Main risk |
|---|---|---|---|---|---|
| A | The Mac's trial and the window | shell | 2: the trial's rule with D279; then what is seen of the trial with D281, D282 and D284 | What the sale waits for goes first, and the window's small corrections share its end-to-end runs; one that fails leaves the lot, D139 never waits for it | Apple's review of how the trial is presented |
| B | Services and long meetings | contracts, send, transcription, summary | 4, one for each module: D271; D275; D273 with D274; D276 with D277 | What the engines' programs say and how they reach a service; none touches the window, so it goes beside A. `send` proves the TLS provider before the others take it | Windows' build; complete and short minutes may not both be possible |
| C | The recording kept | contracts, capture, shell | 4: D270; D272; D283, gone first; D278 with D280 and D289 | One subject from the contract to the window; its last pull request takes what the shell owes to B, and the five differences of D289, which share its end-to-end run. D270 and D272 wait for nothing outside the lot and start at once: only the last pull request comes after A and B | A sample lost: hence the WAV goes last |
| D | Dependencies and studies | install, then none | 2: D285 with D286; the three records | What touches no program of Kitokey's, done beside the rest | The first audit finds more than expected |
| E | The stores' screenshots | install | 1 | Alone and last: every screen it photographs is finished, so that no shot is made twice | A screen corrected after the shots |

A lot has one verifier, who wrote none of it; a pull request stays within one module.

**Size** *(estimates, not measures)*: about 3,000 written lines, tests included, 1,900 of them in the shell; thirteen pull
requests, up to four more of lock files alone (D285), and three whole end-to-end runs. D139 is 800 of the lines, the recordings 600, the TLS provider 190.

## The models read against the market

Read on 2026-12-26, against the reading of 2026-12-24 in cycle 20 (rule 1 of `docs/project/rules/framing.md`). Published
figures only; nothing was run here.

| Step | Offered | Newer or better, as published | What this framing does |
|---|---|---|---|
| Transcription | whisper large-v3-turbo, 5.51 % of words wrong in French and 4.38 % in English; whisper small, « faster », **13.3 %** and 6.51 % [1] | Cohere Transcribe 2.0 nano (2026-12-07, Apache-2.0, 528 MB): 4.86 % and 4.05 %; Parakeet v3 (CC-BY-4.0, 740 MB): 5.30 % and 4.83 % [1] | Another engine, or a newer one: D249 |
| Voices | pyannote segmentation 3.0 with CAM++ : no published figure found for the pair | Nemotron 3 Diarization (OpenMDW 1.1, 109 MB, eight voices at most): 9.25 % of the time on the wrong voice on AMI, headsets [2]; no figure found in French. Merged in sherpa-onnx, the library Kitokey ships, on 2026-12-21, in no published version yet [3] | D249 |
| Minutes | Qwen3-4B, Qwen3-14B, Gemma 4 12B and 26B-A4B, all still published | Gemma 4 E4B ranks before Qwen3-4B in both languages [4], but its file is twice as large and a defect of its cache is open [5] | Nothing changes |
| Online | the services' models | Voxtral Transcribe 3.1 (2026-12-21) is a service, with no open weights; `whisper-1` still stops on 2027-02-26 [6] | Nothing changes |

The figures of [1] are measured on transcribe.cpp, not on the engine shipped, and on sentences read aloud, not on meetings.

**Qwen4 stays out**: the llama.cpp shipped (b12774) does not run it, b12969 is the first that does; no size of it is
published as fitting 8 GB; and defects of its text are open [7].

[1] <https://github.com/handy-computer/transcribe.cpp/releases/download/v0.6.0/catalog.db>, 2026-12-07 ·
[2] <https://huggingface.co/nvidia/Nemotron-3-Diarization> ·
[3] <https://github.com/k2-fsa/sherpa-onnx/pull/4561> ·
[4] <https://euroeval.com/leaderboards/Monolingual/french/>, read on 2026-12-26 ·
[5] <https://github.com/ggml-org/llama.cpp/issues/35662> ·
[6] <https://developers.openai.com/api/docs/deprecations> ·
[7] <https://github.com/ggml-org/llama.cpp/issues/34491>, <https://github.com/ggml-org/llama.cpp/issues/35582>

## Deliverables

### D139

The product is decided: PDR-0010 and ADR-0022 (free download, a 14-day trial, one unlock; on a doubt, it records). The
probe of 2026-12-26 on CI's Mac showed that one Swift file links with the application and uses StoreKit 2; that a test
session works only under `xcodebuild test`, in a host application, hence the first criterion; and that, outside the
store, StoreKit answers « nothing owned » with no error while a restore never answers, hence its time limit. The 14 days
are counted from Apple's date; « 14 days or 10 meetings » stays Windows' rule.

The purchase in Apple's sandbox is not a criterion: it waits on the decider and on Apple (*What needs a person*). It is
required before the version is submitted for sale, not before this deliverable is done.

### D270, D272, D278

One subject in three modules, in this order (#1215): the contract, the command, then when it runs. Recordings of people
are changed: the `data-migration` playbook applies to D272 and D278. No recording older than FLAC is touched.

### D271, D273, D283

One subject in three modules, in this order. Seen in cycle 20: a 422 is shown as « Try again later » while the log has the
true cause.

### D275, D274, D277, D280

*ring* is deprecated by the library that uses it, which now takes aws-lc-rs by default (#1866). No vulnerability is known:
this is debt, and it never goes before D139. #1866 is closed by D280.

### D276

The decider allowed a trial on 2026-12-22. The rules of the prompt that protect fidelity stay as they are.

### D279

Calculated, not measured: Qwen3-4B on a 37-minute meeting takes 10.3 GB with the system, and about 8.1 GB with its context
kept at 8 bits. An 8 GB computer therefore stays at its limit: the second criterion is what makes that honest.

### D249, D287, D288

Studies: a negative answer is a delivered one. D288 may end with a defect to report outside; what is reported, and under
which name, is the decider's.

**D287's first criterion was rewritten after the reading, on 2026-12-27**, and asks for less than the one accepted with the
cycle: that one wanted every screen read, and a screenshot for every difference. The reading did neither, and a criterion is not
called held when it is not. It is the second change that day: [#2013](https://github.com/NapkinStack/kitokey/pull/2013) had
brought it down to one language and one theme. It counts once the decider approves the pull request that carries it. What was
not read, or has no picture:

- **Nine boards of 45, in the last reading**: no capture shows their state. D218's 8 (the download control); D247's 12 (the
  steps, the first one under way), 18 (the last report, not sent), 24, 25, 27, 28 and 29 (« Report a problem »: in the menu, open,
  sent, offline, with no address) and 31 (remove a service). The first reading had read the 25, and none of the other eight.
  The record names the boards seen in part.
- **Differences with no picture**, the whole record read again for them:
  - those its section [« Not verified »](../reviews/2026-12-27-screens-beside-their-drawings.md#not-verified) lists as « With no picture linked »;
  - five it does not list there: the gallery's « Cancel » in words; the durations written two ways (D281); the stores' pictures,
    seven lines (D258); the lock alone on the recording bar, and « Edit » in a menu, both of the last reading;
  - what the record notes without having confirmed it on a screen: « Default » overflowing, the two title bars, the black
    images and OpenRouter's mark in a real dark theme, in « Not verified »; the two defects read in the code, in
    [« Candidate for cycle 22 »](../reviews/2026-12-27-screens-beside-their-drawings.md#candidate-for-cycle-22).
- **One picture that does not show its difference**: « Enregistrer » for « Nommer », the fifth to correct, stops above the button.
  A row of the record that holds several differences and one picture is counted here as having one.

A difference on one of those eight boards would be found later, and corrected as any defect.

### D289

D287's record ranks five differences, in the shell's styles and one word (2026-12-27): under 150 lines, checks included, an
estimate. It lets the shots of D258 be taken
once, on screens that are finished.

### D258

The last work of the cycle: no version is submitted for sale, and none is given the error reports' address, before it. The
decider's answer to D287 comes first: a difference they want corrected before the sale is corrected before the shots. The
picture Apple's review asks for with a purchase is D139's, not one of these.

### D281, D282, D284, D285, D286

Nothing to add to the front matter, but for D285: one check for the seven lock files, not seven copies
*(framer, to confirm)*. What its first run finds is corrected module by module, in lock files and notices alone, before the
check refuses anything: up to four pull requests more (`capture`, `export`, `send`, `transcription`).

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D139 | the decider | in App Store Connect, *Business*: accept the Paid Apps agreement, and give the bank and tax details |
| D139 | the decider | in App Store Connect → Kitokey → *In-App Purchases*: create the two products with the names and prices the pull request gives |
| D139 | the decider | once a build is on TestFlight: start the trial, buy, then restore with a sandbox account, and say to the coordinator what was seen |
| D286 | the decider | approve its pull request (#1982) on the forge: it changes `docs/`, which is theirs |
| D249 | the decider | approve the pull request of its record (#1978) on the forge, and say whether what it proposes enters a cycle |
| D288 | the decider | approve the pull request of its record (#1979) on the forge |
| D258 | the decider | look at the screenshots in the pull request and approve it: `docs/store/` is yours |
| D287 | the decider | approve the pull request of its record (#1983) on the forge; approving this cycle's change answers its two questions: the five it ranks enter the cycle, as D289, and those it proposes to accept as they are are closed for good |

## Risks and dated dependencies

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| The Paid Apps agreement is not accepted | the decider, Apple | the purchase in the sandbox and the sale; no deliverable | 2027-01-08 *(framer, to confirm)* |
| Apple refuses the way the trial is presented | Apple | the sale; the texts are in one file, corrected in a version | none |
| D275 finds a system that refuses the provider | the team | D274, D277, D280, dropped then | the cycle's fourth day |
| OpenAI stops `whisper-1` | OpenAI | nothing: no longer offered since D251 | 2027-02-26 |

## Out of scope

A voice remembered from one meeting to the next (#1230); a new transcription or voices engine built; the error reports'
sending off by default.

## Later

- D140, deferred by cycle 20: its build is on TestFlight, and what is left is a tester's install and call (#1429, #426).
- D266, deferred by cycle 20: the relay and its contract are merged; it waits for a server, its one setting and the decider's word
  to publish the site (#1907).
- In no plan: #1946, #1939, #1912; and the trials on real computers, #482, #449, #426 and #255.
- What D249 proposes.
- The first run's median time to « Ready », measured by the e2e: PDR-0013's criterion asks for it, due 2027-03-31.
- The error reports' sending off by default, in a later version: wanted by the decider (2026-12-24), no date.
- The verifiers' mutants played on the forge's machines rather than on the workstation.

## Open questions

**Blocking:** none.

**Not blocking:** none.

**If 2027-01-10 comes with work left**, cut in this order, accepted by the decider on 2026-12-26 (D289, added since, goes first): D289, D284, D288, D280 with D277 and D274, D276,
then D279. D139 and D258 are not cut.

## Closure

**Closed early, <TO CONFIRM: the closing date>**, before its end of 2027-01-10, with the outcome **shipped**, under the decider's
standing decision of 2026-10-29 that dates are estimates. Everything is delivered but D258, which moved to cycle 22. The decider's
approval of this pull request is their word for it.

The Mac App Store's trial and purchase are built, and tried with Apple's test configuration alone. The sale still waits for the
agreement and the two products (*What needs a person*), for a person's trial (#2006) and for the version, which cycle 22 makes.

**Accepted (22 of 23)**: 21 from their records (`nstack deliver --write-states`), and D287 <TO CONFIRM: its record, missing on
2026-12-27; it is written once #2016 is merged>. Each line says only what the pull requests said was not proven.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D139 | The Mac App Store's trial and unlock | #1980 | The app opened on a Mac, and the trial, the purchase and the restoration with a sandbox account (#2006); a trial restored with two dates; the keyboard, and a meeting played or exported once the trial is over, in English |
| D279 | Less memory for the minutes, a long wait said first | #1980 | The memory of a running engine: the 53 % is calculated |
| D281 | One way to write a time | #1981 | A notification looked at on a screen |
| D282 | « Show » after an export | #1981 | Kitokey's signed package on a Mac (#2006) |
| D284 | One function draws Settings' switches | #1981 | The 24 images compared were made by hand; no test makes them again |
| D271 | A refused request named in `transcript/v1` | #1987 | none left: the program came with D273 |
| D275 | Sending's TLS | #1985 | A refused certificate on the Mac |
| D273, D274 | A refusal said as one; the transcription's TLS | #1990 | A real service's refusal |
| D276, D277 | A long meeting's tasks; the minutes' TLS | #1977 | A model may still leave a task out or give it a wrong time; a refused certificate was seen on Linux alone |
| D270 | Compressing later, in `recording/v1` | #1988 | none left: the program came with D272 |
| D272 | An interrupted compression taken up | #1999 | A real power cut; the Mac at the last head, played at an earlier one with the same files |
| D283 | A refusal says what to change | #1994 | A real service's refusal; the window in English |
| D278 | A track left as WAV made small when Kitokey is idle | #2007 | The window with the real recording program, tried without the window; a meeting played while its track is replaced |
| D280 | The window's downloads' TLS | #2007 | none said |
| D289 | The five differences with the drawings | #2007 | The fonts of Windows and the Mac, where the search's French sentence may be cut |
| D285 | Vulnerable dependencies and licences refused | #1984 | The weekly run, played by another trigger. A red blocks no merge until the decider adds the check to the ruleset's required ones: not there on 2026-12-27 |
| D286 | What stays on Windows after removal | #1982 | The support page's steps, followed by a person |
| D249 | Study: the engines for the transcript and the voices | #1978 | No model was run; no French figure on a meeting is published |
| D288 | Study: the search and a screen reader on Linux | #1979 | No person heard it; other versions of WebKitGTK |
| D287 | Study: the screens beside their drawings | #1983, #2013, #2016 | Nine boards of 45 not in the last reading, eight of them never compared; dark and English in that reading; the app at work |

**Held otherwise than written**:

- **D139**, first criterion: every call to the store ends within a written time, but for Apple's purchase dialog, which has none: a
  person answers it, and the window goes on meanwhile.
- **D282**: in the Mac App Store's app, which may not open the export's folder, « Show » selects the file in the Finder.
- **D284**: the pictures are identical, not every attribute: the error reports' row has two differences, its words and its switch in one
  label, and a click between them that now turns the switch; accepted by the decider on 2026-12-26.
- **D287**, first criterion: rewritten after the reading, and asks for less than the one accepted with the cycle. Its section names
  the boards not read and the differences with no picture <TO CONFIRM: #2016 merged>.

**Deferred (1)**: D258, moved to cycle 22 under its id by the decider on 2026-12-27: its pictures serve the submission alone.

**Still owed by a person**; none holds cycle 22's start: the trial, the purchase, the restoration and « Show » on a Mac (#2006), before
the version is submitted; and D288's defect, ready to be reported to WebKit, the report and its name being the decider's (#1454).

**The open issues**, sorted on 2026-12-27 by a session that did not frame this cycle: no duplicate, none obsolete, none to close on
that day. The sandboxed Mac's trash and folder, two corrections from D287 (#2011) and the notifications' buttons (#2014) are corrected
(#2012). The notices that name no author (#1949): <TO CONFIRM: #2017 and #2018 merged>. zbus (#2004) keeps its dated exception, read
again on 2027-01-04. The others stay open, each waiting for a person's trial, another project's correction or a later cycle. Out of any
cycle, #1955 is corrected (#1986).

**Success criteria moved**: none recorded.

**Due at this closure**: ADR-0025 and PDR-0012, one point each. The same two cards are on the end-to-end screens of the three steps:
met. No run shows the release build receiving a model from R2: missed so far, and owed before 2027-01-31. The closure does not wait for
2026-12-31: ADR-0013, ADR-0014, PDR-0002, PDR-0006, PDR-0009 and ADR-0020 carry that date, and are read in cycle 22 from that day on.

**Documents brought current:** by this pull request, cycle 22's file, ADR-0025 and PDR-0012. By the deliverables' own: the privacy policy and the support page
(#1982), the Mac's store listing (#1980), the contracts `transcript` (#1987), `recording` and `session-audio` (#1988), the three
studies' records (#1978, #1979, #1983) and the pages of each module that changed. Beside them: the same two pages for the Mac (#2010),
and the readings of ADR-0025, PDR-0012 and PDR-0013 (#1989). The front page and the module map did not change: no module was created,
merged or retired.
