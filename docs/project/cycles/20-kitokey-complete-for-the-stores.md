---
goal: "Everything the stores' listing shows is finished, and Kitokey is there: a meeting's page helps to read it again (its voices, their names, its title, its dates), an online service can be chosen for one meeting alone, the screenshots are made once, a technical error can be told to us through an address of our own, and testers on the Mac install from TestFlight"
status: closed            # accepted by the decider on 2026-12-24; started by cycle 19's early closure, 2026-12-24 (C5); closed early on 2026-12-27
appetite_weeks: 4         # two weeks at first, then three; four at most, with every deliverable, decided by the decider, 2026-12-24
start: 2026-12-24         # cycle 19's early closure
end: 2027-01-21           # start + appetite: the circuit breaker
accepted_on: 2026-12-24   # the decider accepted the proposal, its appetite, its lots and the framer's three recommendations, in their conversation with the coordinator
outcome: shipped          # closed early, 25 days before its end: what is delivered ships; D258 back in cycle 21, D140 and D266 deferred
ended_on: 2026-12-27
lots:  # the order planned; no person, state or size (docs/project/tools/lots.py checks it)
  - {id: '0', deliverables: [D247], after: []}
  - {id: A, deliverables: [D248], after: []}
  - {id: C, deliverables: [D252, D253], after: []}
  - {id: B, deliverables: [D242, D250, D251], after: [A]}
  - {id: T, deliverables: [D267], after: [A]}
  - {id: G, deliverables: [D261, D268, D265, D269], after: ['0', B, T]}
  - {id: D, deliverables: [D254, D255, D256, D257], after: ['0', C, B]}
  - {id: F, deliverables: [D263, D264, D260], after: ['0', B]}
  - {id: E1, deliverables: [D259, D262], after: [T]}
  - {id: H, deliverables: [D266], after: []}
  - {id: E2, deliverables: [D258, D140], after: [G, D, F, E1]}
deliverables:
  - id: D242
    title: "The minutes on this computer are written by Qwen3-4B, Gemma 4 12B or Gemma 4 26B-A4B, by the computer's memory"
    module: shell
    state: accepted       # back from cycle 19 (deferred at its closure) under its id, criteria unchanged: « this cycle » in them is cycle 19, whose notes hold the tables; first in the order of the merges
    acceptance:
      - "Given the signed list, when it is read, then its minutes models on this computer are Qwen3-4B, Gemma 4 12B QAT and Gemma 4 26B-A4B QAT, each recommended, and Qwen3-14B, the person's own choice, never recommended, without Qwen3-8B; each with the bytes and the SHA-256 of its table row in this cycle, an address that names its revision and never `main`, and its row's `memory`; the pull request changes no file of `src/` nor `ui/`; held by the registry's tests, which refuse a minutes model whose address names no revision, red on main today, and the sheet reading the diff"
      - "Given a computer that reports 8, 16, 24 or 32 GB, when « Recommended » is read, then it is Qwen3-4B at 8 GB, Gemma 4 12B at 16 and 24 GB, and Gemma 4 26B-A4B at 32 GB, never Qwen3-14B; given a model file the store signs but does not hold (HTTP 404), then it comes from Hugging Face and no screen says so; held by the shell's tests, the memory and the hosts stood in"
      - "Given the pull request, when it is read, then a table gives, for each model of the list and each it replaces, what published benchmarks say of its summaries, in French and in English, each figure with its source and date, and names each model a benchmark does not hold; and it shows each new model compatible with the llama.cpp `kitokey-llm` ships, read at the source at that build: the file is published for llama.cpp by the model's publisher, the engine knows its architecture, its loader expects every tensor of the exact file and finds every one it requires, and the engine reads its conversation template and the options the list gives; given the invented meeting `modules/platform/bench/meeting.txt` as a transcript, when `kitokey-llm` is started with Gemma 4 12B and `kitokey-summary` asks it once, then complete minutes in the form of `minutes/v4` are written, neither their quality nor the time taken judged; an engine that refuses the file, or minutes left incomplete, keeps a model out; a computer short of memory never does; Gemma 4 26B-A4B is said « not run here », with what the 12B does not prove; held by the sheet, read before the list is signed"
      - "Given the merge, when the documents that name the minutes' model are read, then ADR-0020 carries the amendment said in this cycle's notes, the stores' listings, `docs/support.md` and `modules/install/README.md` say the new models and sizes, and the licences « À propos » opens name the new models' licence, Apache-2.0; held by the sheet's scenario that reads them"
  - id: D247
    title: "Spike: how does a meeting's page look when it helps to read the meeting again, before it is built?"
    module: null
    state: accepted
    acceptance:
      - "Given D218's boards and the page as it is, when the drawing is made, then `docs/project/drawings/D247-a-meeting-read-again/` holds, dated and frozen, in French and English and in light and dark: « Redo the voices » with each reason it is not offered, a name proposed for a voice beside the line it was read in, accepted or set aside, the button that proposes a title and what it says with no minutes, the player's speed, and, in the calendar's panel, a line that comes from another section than the actions, and D261's crash report, opened from Settings and read in full; with no new token nor colour"
      - "Given the drawing, when the decider reads it in its pull request, then their answer is recorded there: accepted, or what to change; nothing of D254 to D257 that draws a screen is built before"
      - "Given the decider's reading of 2026-12-24, when the second boards are made, then they show, in the same folder and under the same limits: the whole row of steps in its four states and when it is shown (D263), « Calendar » and « Meeting details » drawn again, richer (D264); nothing of these two that draws a screen is built before the decider's answer"
      - "Given the way to the technical error reports the decider settled on 2026-12-24, when their boards are retouched, then they show, in the same folder and under the same limits: Settings' « Privacy » with the switch, on by default, the host, the list, an example and the last report with « Send » and « Copy »; the banner an error brings once the person turned the sending off, with « Send the reports » and « Not this time », which says before the press that this report, those that wait and the next ones leave; and « Privacy » in a version with no address, where the last report is only copied (D261, D265); beside them, the table of the sentences that say nothing leaves, each with its place, its new words in both languages and whether it is false or only too wide once the sending exists; nothing of these two that draws a screen is built before the decider's answer"
      - "Given the way to signal a wrong result the decider asked for on 2026-12-24, when its boards are made, then they show, in the same folder and under the same limits: « Report a problem » on a meeting's page, the closed list of reasons, one or several ticked, exactly what leaves and to which host before the press, what is said once it left or while it waits for the network, and the page in a version with no address, where the button is not (D269); nothing of it that draws a screen is built before the decider's answer"
  - id: D248
    title: "A meeting can be transcribed by Mistral's own service: the program asks for the times it needs"
    module: transcription
    state: accepted
    acceptance:
      - "Given a service that gives segments only when `timestamp_granularities` asks for them, as Mistral's does, when `kitokey-transcription` sends it a span, then the request asks for the segments' times and the answer's segments are read with them; held by the module's tests on a fake service that refuses or leaves out the times without that field, red on main today"
      - "Given OpenRouter or a server of the person's own, when it is asked, then its transcript is made as before, a server that ignores the field included; held by the module's tests"
      - "Given the voices' bench (`.github/workflows/voices-bench.yml`, `modules/transcription/voices/scripts/bench.py`), when a run takes more than 11 % of the call's length, then the time and its share are reported and the run does not fail for it, `--most` gone; its other failures stay (turns that differ from one run to the next, a segment or a voice missed, under 80 % of the segments on the right voice); held by the bench's own run and the sheet reading the diff"
      - "Given a service that still gives no times, when it is tested or asked, then the failure is `provider.no_times`, as today; held by the module's tests"
  - id: D267
    title: "When the engines of the transcript or of the voices stop on a native fault, their program says where"
    module: transcription
    state: accepted       # observability complete, asked by the decider, 2026-12-24
    acceptance:
      - "Given `kitokey-transcription` or `kitokey-voices` stopped by a memory fault, or by the abort of a C++ engine or of a graphics library, when it ends, then its error stream holds one line with the kind, the module and the offset, and nothing else of the fault; it ends as it would have, and no memory dump is written; held by the module's tests, which provoke each fault, run by CI on the three systems, red on main today"
      - "Given a program that computes on the graphics card, when it stops this way, then it has said the card's name and the driver's name and version, and nothing else of the computer; held by the module's tests"
      - "Given a run that ends well, when its time is compared, then what is added takes no more than the bench's own spread; held by the voices' bench"
      - "Given the library that catches native faults, when it is added, then an ADR is proposed with what was compared, and its licence is one the GPL accepts; held by the sheet"
  - id: D250
    title: "An online service can be chosen for one meeting alone, and the next ones stay as Settings say"
    module: shell
    state: accepted
    issues: ["#1794"]
    acceptance:
      - "Given Settings that keep every step on this computer, when a service is set up from a meeting's « Redo… » and that meeting is made with it, then that meeting alone is made there, Settings' choice is the same before and after, and the next meeting is made on this computer; held by the e2e and the shell's tests, red on main today"
      - "Given that service, when it is chosen for the meeting, then the warning that names the address and what is sent is read and accepted before anything leaves; declined, nothing is sent and nothing is kept; held by the e2e on a fake service that counts what it receives"
      - "Given a meeting marked confidential, when its « Redo… » opens, then no service can be chosen for it, as today; held by the e2e"
      - "Given a service set up for one meeting, when its key is kept, then it is in the system's keyring under the service's host, as Settings' are, and in no file; the service can be used again for another meeting and forgotten in Settings; held by the shell's tests"
  - id: D251
    title: "A service offers only the transcription models that give times, and Mistral is one of the services offered"
    module: shell
    state: accepted
    issues: ["#1857"]
    acceptance:
      - "Given OpenRouter's list of transcription models, when Settings offer them, then only those that declare the times of segments are offered, and `openai/whisper-1`, which stops on 2027-02-26, is not; held by the shell's tests on a fake list of 40 models, red on main today"
      - "Given a person who had chosen a model no longer offered, when Settings or a meeting's « Redo… » opens, then it says that this model is no longer offered and proposes one that is; nothing is replaced nor sent without their gesture; held by the shell's tests and the e2e"
      - "Given the services offered for the transcription, when the list is drawn, then Mistral is among them with its models, and a key is tested before it is kept; held by the e2e on a fake service, once D248 is merged"
  - id: D261
    title: "A technical error of Kitokey is seen and written as one report, the same on Linux, Windows and the Mac"
    module: shell
    state: accepted       # by #1922 (criteria 2 to 9, and 1 but for four kinds of error) and #1931 (the rest of 1); observability, asked by the decider before the publication; the three systems and every kind of error, 2026-12-24
    acceptance:
      - "Given the matrix of this page (*What is detected*), when each of its rows 1 to 9 is provoked, but for those it says « not covered », then one report is written, with the same kind and the same code on the three systems; held by the shell's tests, run by CI on the three, by the e2e on Linux and, for what neither can provoke, by the sheet on that system; red on main today"
      - "Given a Rust panic in any program of Kitokey's, a secondary thread's included, when it is reported, then the report gives its file and line and never its sentence; held by the shell's tests on programs that stop on a sentence holding a marked word, red on main today"
      - "Given Kitokey stopped by a native fault, or by the system, or before its window was there, when it starts again, then the report is written; closed by the person, by the end of the session or by the computer switched off, there is none; held by the shell's tests and the e2e"
      - "Given a native fault, when it is caught, then the report holds the module and the offset, no memory dump is written by us nor read from the system or the page's engine, and the program ends as it would have; held by the shell's tests, which look for a dump in the folders"
      - "Given the same error ten times, when the reports are read, then there is one with its count, and at most a written number are kept; a cancellation, and a network that is absent, make none; held by the shell's tests"
      - "Given a report that cannot be made or written, when that happens, then Kitokey goes on or ends as it would have, one line of the local log says so if it can, and no report is made of it; held by the shell's tests"
      - "Given any report, when its fields are read, then they are PDR-0014's list and no other; a model that is not in Kitokey's signed list, named by the person or by a service, is not named; the graphics card and its driver are there only when a program that computes on it stopped; held by the shell's tests, with a model of each kind"
      - "Given a meeting whose words, title, names, folder and service are marked, when any report is made, then none of the marks is in it, nor a key; held by the shell's tests"
      - "Given Settings, « Privacy », when the last report is opened, then it is shown in full and copied by one press; with none yet, Settings say so; axe-core finds no violation and the keyboard alone reaches it; held by the e2e, red on main today"
  - id: D268
    title: "The errors that leave Kitokey running are reported too: the page, a step that failed, a program or a window that hangs"
    module: shell
    state: accepted       # observability complete, asked by the decider, 2026-12-24
    acceptance:
      - "Given an error of the page's script, or a promise refused, when it is reported, then the report gives the file and the line, never the sentence; held by the shell's tests and the e2e"
      - "Given the page's process lost (WebKitGTK, WebView2, WKWebView), when it happens, then the report says which engine and the reason the system gives, and the page is drawn again; held by the e2e on Linux, and by the sheet on Windows and the Mac"
      - "Given a step that failed (sound, transcript, voices, minutes, export, share, download, a disk that is full, a right that is missing), when it is reported, then the report gives the stable code its contract already names, or one the shell names where there is none, the same on the three systems, and never the sentence; held by a test that refuses a code absent from the written list, red on main today"
      - "Given a failure only the person or their service can end (a key refused, no credit, a destination that is busy, a meeting with no speech), when it happens, then it is not an error of Kitokey's and makes no report; held by the same list, which marks them"
      - "Given a program that says nothing for a written time, or a window that no longer answers, when that time is passed, then it is reported once as frozen and nothing is stopped for it; a computer that slept is not counted; held by the shell's tests on a program that hangs"
  - id: D265
    title: "A technical error report reaches us by itself, until the person turns the sending off"
    module: shell
    state: accepted       # observability complete in this cycle; on by default, decided by the decider, 2026-12-24 (PDR-0014)
    acceptance:
      - "Given a Kitokey built with no address, when an error happens and Settings are read, then there is no banner, no switch and no « Send », and no connection is opened; held by the shell's tests and the e2e"
      - "Given a Kitokey built with an address and a switch never touched, on a fresh install as after an update, when an error happens, or when it starts after a crash, then the report leaves by itself and nothing is shown; what the server receives is what Settings show as the last report, field for field, D261's list and nothing else; held by the e2e on a fake server, red on main today"
      - "Given the switch turned off, when Kitokey starts, fails or is updated, then nothing leaves without a press, a report already waiting included; an update keeps the person's choice, on or off; held by the shell's tests and the e2e"
      - "Given the switch turned off, when an error happens, then a banner, which blocks nothing, says before any press that this report, those that wait and the next ones leave, and to which host; « Send the reports » sends them and turns the sending on again; « Not this time », or no press, sends nothing; it is shown once for that error, and at most once a start; held by the e2e on a fake server, red on main today"
      - "Given Settings, « Privacy », when they are read, then the switch, the host, the list of what is sent, an example and the last report are there; « Send » sends that report alone and leaves the switch as it is; held by the e2e"
      - "Given a meeting, a folder, a service, a key and a computer's name that are all marked, when a report is sent, then none of the marks is in the bytes the server receives, headers included, nor an error's sentence; held by the shell's tests"
      - "Given a report to send and no network, or a server that never answers, refuses, or is not there, when Kitokey starts, then its window is ready as fast as without a report and nothing is said of the failure; each try gives up after a written time, at most a written number of reports wait on the disk and leave in a day, and a report that waits leaves without another gesture once the server answers; held by the shell's tests"
      - "Given the banner and the switch, when axe-core reads them and the keyboard alone is used, then no violation is found and every action is reached; held by the e2e"
      - "Given Kitokey's screens and the stores' written listings, when they are read in both languages, then what they promise is said of the meetings, and none of the old sentences D247's table marks is left, « Rien ne quitte cet ordinateur » and « Nothing leaves this computer » first; held by a test that refuses them in `modules/shell/ui`, in the shell's words (`modules/shell/src`) and in `docs/store/`, but for the shots' own text until D258, red on main today"
      - "Given an address whose host `docs/privacy.md` does not name in both languages, when a version is built with it, then the build refuses it; held by a test of that refusal; what the policy, the stores' declarations and the release notes say before a version is given the address is D258's, in cycle 21 (moved with it, 2026-12-26)"
  - id: D269
    title: "A result that is wrong without an error is known: Kitokey reports the ones it can see, and the person signals the others from the meeting's page"
    module: shell
    state: accepted       # every kind of defect, not the crashes alone, asked by the decider, 2026-12-24
    acceptance:
      - "Given a recording the shell saw start and stop, when its transcript is complete and the sound it was made from is shorter than that recording by more than a written margin, both measured on the clock the capture uses, then one report is written with a stable kind and code, the same on the three systems, nothing is shown and nothing is made again for it; held by the shell's tests on both sides of the margin, red on main today"
      - "Given a computer that slept during the recording, a clock set to another time, a track opened late, a source that stopped for a moment, or a recording ended by a crash, when the sound is compared, then there is no report; held by the shell's tests, one for each"
      - "Given a version with an address and a meeting's page, when « Report a problem » is pressed in its « ··· » menu, then one or several of the seven reasons of `reasons.md` (the accepted board) are ticked, with no field to write in; what leaves is shown in full with the host, and nothing leaves before « Send »; what the server receives is what was shown, field for field; with no reason ticked, nothing can be sent; held by the e2e on a fake server, red on main today"
      - "Given the sending of the reports turned on or off, when a problem is signalled, then that signal alone leaves, the reports that wait stay where they are, and the switch is as it was; held by the shell's tests and the e2e"
      - "Given a signal, when its fields are read, then they are PDR-0014's list and no other: the kind `told`, the codes of the reasons ticked, and one model per step made for that meeting, the transcript, the voices and the summary, each only if it is in Kitokey's signed list; a meeting whose words, title, names, folder, date, length and service are marked leaves none of the marks in the bytes received; held by the shell's tests, with a model of each kind"
      - "Given a network that is absent, or a server that does not answer, when a problem is signalled, then the page says that it waits, and it leaves within D265's limits without another gesture; held by the shell's tests and the e2e"
      - "Given a version with no address, when a meeting's « ··· » menu is opened, then « Report a problem » is not there and no connection is opened; held by the e2e"
      - "Given the menu, « Report a problem » and its dialog, when axe-core reads them and the keyboard alone is used, then no violation is found and every action is reached, as on the accepted board; held by the e2e and the sheet"
  - id: D252
    title: "The contract of the minutes' program says how a name is proposed for a voice, with the line that shows it"
    module: contracts
    state: accepted
    acceptance:
      - "Given `contracts/summarising/v1/`, when it is read, then it says how the program is asked to propose names, and what it answers for each voice: one name with the line of the transcript it was read in, or nothing; with examples of both; held by the contracts' tests, which refuse a name with no line"
      - "Given a consumer written for the contract as it is today, when it reads the new one, then nothing it relies on has changed; held by the contracts' comparator, which reports an addition alone"
  - id: D253
    title: "Kitokey reads in a meeting who is called what, and proposes a name for a voice only with the line that shows it"
    module: summary
    state: accepted
    acceptance:
      - "Given a meeting whose voices are told apart, when names are asked for, then each voice gets at most one name with the line it was read in, as D252 says, and a voice nothing names gets none; held by the module's tests on a fake model, red on main today"
      - "Given a model that answers a name that is not in the line it cites, a line that is not in the transcript, or a voice that does not exist, when its answer is read, then that proposal is dropped and the others are kept; held by the module's tests"
      - "Given a provider that is not on this computer, when names are asked for, then the program refuses and sends nothing; held by the module's tests on a fake service that counts what it receives"
      - "Given an invented meeting in which people are called by their names, when the program asks the engine Kitokey ships, then proposals in the contract's form come back; the sheet records which were right, on the right voice, and no figure of quality is claimed from it"
  - id: D254
    title: "The voices of a meeting can be told again from its page, and when they cannot, the page says why"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting whose voices were told, when « Redo the voices » is pressed and a number given, then the voices alone are made again, the transcript's file is the same byte for byte, and the names the person gave are kept as PDR-0011 says; held by the e2e with a fake voices step"
      - "Given a meeting whose voices cannot be told — the step is off, the transcript carries no date of its own making, or the call's side holds no speech —, when « Redo the voices » is pressed, then the page says which of the three it is, in one sentence that says what to do when something can be done; held by the e2e for each of the three and by `tests/words.rs`, red on main today"
      - "Given each of these states, when axe-core reads the page and the keyboard alone is used, then no violation is found and every action is reached; held by the e2e"
  - id: D255
    title: "Kitokey proposes a name for a voice, shows the line it read it in, and the person confirms it"
    module: shell
    state: accepted
    acceptance:
      - "Given D253's proposals, when the meeting's page shows a voice without a name, then the name is shown as proposed, with the line it was read in, and one gesture accepts it for all the lines of that voice or sets it aside; held by the e2e with a fake program, red on main today"
      - "Given a proposal nobody accepted, when `speakers.json`, the transcript, the minutes, an export and a send are read, then the name is in none of them; held by the shell's tests"
      - "Given a voice the person already named, when names are proposed, then that name is neither replaced nor questioned; a proposal set aside does not come back for that voice until its voices are told again; held by the shell's tests"
      - "Given a meeting whose minutes are written by an online service, when its page is drawn, then no name is asked of that service; held by the e2e on a fake service that counts what it receives"
  - id: D256
    title: "« Kitokey proposes a title »: the title the minutes gave is offered again, and the person's own comes back in one click"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting the person named, whose minutes hold a title, when the button is pressed, then the minutes' title takes its place at once, no model is asked, and one click gives the person's title back; held by the e2e, red on main today"
      - "Given a meeting with no minutes, when the button is pressed, then the page says that a title comes with the minutes and offers to write them; held by the e2e and `tests/words.rs`"
  - id: D257
    title: "A meeting is played faster or slower, and Kitokey remembers it"
    module: shell
    state: accepted
    issues: ["#936"]
    acceptance:
      - "Given a meeting's player, when the speed is chosen with the mouse or the keyboard, then the sound plays at that speed, the highlighted line follows it, its name says the speed to a screen reader, and the choice is kept for the next meeting; held by the e2e, red on main today"
  - id: D260
    title: "A clear date in any section of the minutes is offered to the calendar, not the actions' alone"
    module: shell
    state: accepted       # added on the coordinator's word, 2026-12-24
    issues: ["#1878"]
    acceptance:
      - "Given a format with a section of the person's own, whose line names one clear date, when the meeting's page is drawn, then « Calendar » counts it, and its panel shows the line, the date in full and its passage, nothing ticked; held by the e2e, red on main today"
      - "Given the same event named by an action and by another section, when the panel opens, then it is offered once; held by the shell's tests and the e2e"
      - "Given a line with no clear date, or with two, when the minutes are read, then it offers nothing; held by the shell's tests"
      - "Given a calendar file saved again after the minutes changed, when a calendar reads it, then no event replaces the event of another line (`contracts/exporting/v1`, `id`); held by the shell's tests"
  - id: D263
    title: "The whole row of a meeting's steps says where each one is: to do, running, done, or no longer matching"
    module: shell
    state: accepted       # asked by the decider, 2026-12-24
    acceptance:
      - "Given a meeting of which one step runs, when its page is drawn, then every step is in the row, each in one of four states: to do (grey), running (blue), done (green), no longer matching (orange); held by the e2e, red on main today"
      - "Given minutes made on another version of the transcript or before its last correction, or voices told on another transcript, when nothing runs, then the row is shown with that step no longer matching, a sentence says why, and the gesture that makes it again is beside it; nothing is made again without it; held by the shell's tests and the e2e, red on main today"
      - "Given a meeting whose steps are all done and match, when its page is drawn, then the row is not shown, as today; held by the e2e"
      - "Given each state, when it is read without its colour, by a screen reader or with the system's animations reduced, then a word or a shape says it, and nothing moves; held by the e2e with axe-core and by the tests of the styles"
  - id: D264
    title: "« Calendar » and « Meeting details » are warmer and show more at a glance, in Kitokey's own look"
    module: shell
    state: accepted       # the first board found too plain by the decider, 2026-12-24
    acceptance:
      - "Given the board the decider accepted, when the calendar's panel and the meeting's details are drawn, then they are as on it, in French and English, in light and dark, at 420, 1100 and 1440 pixels wide, with no new token nor colour; held by the sheet, beside the board"
      - "Given what both do today, when they are used, then nothing is lost: a date is offered with its passage and never ticked in advance, and each detail is read and changed as before; held by the e2e's scenarios that reach them"
      - "Given both, when axe-core reads them and the keyboard alone is used, then no violation is found and every action is reached; held by the e2e"
  - id: D258
    title: "The stores show Kitokey as it is: the screenshots made once, on the finished screens"
    module: install
    state: deferred       # the decider, 2026-12-26: cycle 21 changes screens again (D139, D279, D281, D282, D283, D284), so the shots are made after its last one; back in cycle 21 under its id, last, its criteria widened to those screens
    acceptance:
      - "Given the stores' four shots, when the screens of D250, D251, D254 to D257, D260, D263, D264 and D269 are merged, or cut, then they are made once, in French and English, for Windows and the Mac, from an invented meeting, at the sizes each store asks for; until then a pull request makes one again only when a test of the shots fails; held by the sheet, and the decider's approval of `docs/store/`"
      - "Given the listings, when their files are read, then every shot they name exists at its size, in both languages, and no sentence promises what the shots do not show; held by the test of the listings' files and the sheet"
      - "Given the shots and the system's requests for the microphone and the sound (`modules/install/mac/words.json`), when their words are read in both languages, then what they promise is said of the meetings and none says that nothing leaves the computer or the Mac; held by a test that refuses the old sentences of D247's table there, D265's exception for the shots gone, red on main today; merged before a version is given the address"
  - id: D140
    title: "The macOS app is submitted to the Mac App Store from CI: its package, its listing and its review notes, on TestFlight first"
    module: install
    state: deferred       # back from cycle 19 (deferred at its closure) under its id, criteria unchanged; TestFlight alone in this cycle (the decider, 2026-12-24)
    acceptance:
      - "Given a build D134 uploaded to App Store Connect, when App Store Connect has processed it, then CI's release job offers it on TestFlight to the internal testers, its build number with the commit in the run's summary; without App Store Connect's API key, the step is named as not run and why; held by CI's macOS job"
      - "Given the listing, when it is made, then its screenshots are D137's views at the sizes App Store Connect asks for the Mac, in French and English, and its review notes say why the transcription models are downloaded after installation and that Kitokey works without Ollama (2.4.5 iv, 4.2.3 i); held by a test of the listing's files"
  - id: D259
    title: "The secrets that publish Kitokey are given only to `main` and to a release's tag"
    module: install
    state: accepted
    issues: ["#1784"]
    acceptance:
      - "Given each workflow that reads a secret to sign, upload or publish (Apple, Launchpad, Copr, Windows), when it is read, then the job that uses the secret names a GitHub environment and no other job reads it; held by a test that reads the workflows, red on main today"
      - "Given those environments, limited to `main` and to `v*` tags, when a run starts from another branch, then it receives none of these secrets, and a run on `main` still publishes; held by the sheet, which links a run of each"
  - id: D262
    title: "A native fault can be read: each published version's symbols are kept, given to the stores, and give a report's offset its name"
    module: install
    state: accepted       # observability, asked by the decider before the publication, 2026-12-24
    acceptance:
      - "Given a version that is published, when its packages are made for Linux, Windows and the Mac, then the symbols of each program of ours are kept with the release, under its version and its system, and the packages still hold none; held by a test that reads the same identifier in a program and in its symbols, red on main today, and by the sheet, which links a run of each system"
      - "Given the Microsoft Store, when its upload file is made, then it is an `.msixupload` that holds the package and its symbols (`.appxsym`); held by a test that opens the file"
      - "Given the Mac's package, made without Xcode, when it is sent to App Store Connect, then its symbols go with it if App Store Connect takes them that way; if it does not, or if no upload could be made in this cycle, they are kept beside it and the page of the third criterion says so; held by the sheet"
      - "Given a crash seen in a store, when the written procedure is followed, then it says where each store shows it, what the person must have agreed to, and how the kept symbols give the names back; it is tried on a crash made on purpose with a published version's program, and what was not seen on a store's own report is written « not verified »; held by the sheet"
      - "Given a report that holds a module and an offset, when the written command is run with the symbols of that version and system, then it gives the function, the file and the line; held by a test on a fault made on purpose, on each system"
  - id: D266
    title: "Technical error reports reach us through an address of our own, and the server that reads them is changed by one setting"
    module: site
    state: deferred       # observability complete in this cycle, the server chosen later, decided by the decider, 2026-12-24
    acceptance:
      - "Given a report in Sentry's format sent to the address on kitokey.com, when the relay receives it, then the server that its one setting names receives it, under that server's own project and key; the setting changed, the next report reaches the other server and nothing else changes, Kitokey included; held by the module's tests on two fake servers, red on main today"
      - "Given GlitchTip and Bugsink, each in a container, when the same report is sent through the relay and the setting is changed between the two, then each shows it with its version, its program and its place in the code; held by the sheet"
      - "Given a report with a field that is not on PDR-0014's list, or a model that is not in Kitokey's signed list, another kind of envelope, a body too large or not in the format, when the relay reads it, then the field is dropped or the whole refused, and nothing of it is in the relay's log; held by the module's tests"
      - "Given the sender's IP address, which reaches the relay with the request, when a report is relayed, then the relay neither keeps it, its log included, nor passes it on; held by the module's tests, which read what the server receives, headers included"
      - "Given no setting, when a report is sent, then the relay refuses it and calls nobody; a server that does not answer is given up after a written time and is not asked twice; held by the module's tests"
      - "Given the relay, when it is merged, then an ADR is proposed for the format and the relay, and the text the privacy policy and each store's declaration need before the address is given to a version is written in it; held by the sheet"
      - "Given the site and the README, when they are read in both languages, then what they promise is said of the meetings, and none says that nothing leaves the computer, that nothing ever leaves by itself or that Kitokey has no server; held by a test of the module that refuses the old sentences of D247's table, red on main today; merged and live before a version is given the address"
---

# Cycle 20 — Kitokey complete for the stores

> The framework's words: `.nstack/handbook/glossary.md`.

## Goal

Cycle 19 made Kitokey ready by itself. The stores will show a meeting's page: what is on it must be finished before it
is photographed. Three things are missing there. The voices cannot be told again, and nothing says why. A name is typed
by hand although someone said it aloud. A meeting can go to an online service only by sending every meeting there. This
cycle finishes them, then makes the screenshots once and puts Kitokey in the hands of testers on the Mac. Once it is
sold, nobody can be asked what went wrong: a technical error must be able to reach us, with nothing of a
meeting, until the person turns that sending off.

```mermaid
flowchart LR
    L0["0 · Drawings<br/>D247"]:::free
    LA["A · Transcription<br/>D248"]:::free
    LC["C · Names<br/>D252, D253"]:::free
    LB["B · Minutes and services<br/>D242, D250, D251"]:::shell
    LT["T · Native faults<br/>D267"]
    LG["G · Errors and reports<br/>D261, D268, D265, D269"]:::shell
    LD["D · The meeting's page<br/>D254, D255, D256, D257"]:::shell
    LF["F · Steps, calendar, details<br/>D263, D264, D260"]:::shell
    LE1["E1 · Secrets and symbols<br/>D259, D262"]
    LH["H · The relay<br/>D266"]:::free
    LE2["E2 · Screenshots and TestFlight<br/>D258, D140"]:::last
    LA --> LB
    LA --> LT
    L0 --> LG
    LB --> LG
    LT --> LG
    L0 --> LD
    LC --> LD
    LB --> LD
    L0 --> LF
    LB --> LF
    LT --> LE1
    LG --> LE2
    LD --> LE2
    LF --> LE2
    LE1 --> LE2
    classDef free fill:#065f46,color:#fff
    classDef shell fill:#1e3a8a,color:#fff
    classDef last fill:#7c2d12,color:#fff
```

**Legend** — green: waits for no lot · blue: the shell · red-brown: last · no colour: another module · an arrow: must be
merged before. Drawn from `lots` by `docs/project/tools/lots.py --diagram`.

## Lots

A lot is one module's deliverables, verified by one agent that wrote none of it; it is one pull request unless the table
says more. The list of each lot and the order between lots are written once, as data (`lots` in this file's front matter);
the diagram above is drawn from it. **The lots were regrouped on 2026-12-24**: three deliverables at least and six at most
(`lot_size`), decided by the decider that day; a smaller lot says why.

| Lot | Name | Module | Pull requests | Why this lot | Main risk |
|---|---|---|---|---|---|
| 0 | Drawings | none | 1 | Drawings alone: accepted before what they draw is built | None left |
| A | Transcription | transcription | 1 | Small and first: D251 offers Mistral once D248 is merged | No real call without the decider's key; the bench's workflow is a path the decider approves |
| C | Names | contracts, then summary | 2 | Two: the contract is merged before what uses it | A right name on the wrong voice: hence the line shown |
| B | Minutes and services | shell | 1 | D242, carried from cycle 19, joins the services | What may leave the computer: nothing without a gesture. The list of models is signed after the decider's gestures |
| T | Native faults | transcription | 1 | Merges before D261; the whole deliverable in one pull request, so that the long checks are paid once | A handler that runs in a program already broken: it writes one line, and nothing more |
| G | Errors and reports | shell | 3: D261, D268, D265 with D269 | One subject, in three pull requests for their size | A word of a meeting in a report: hence a closed list, and marked meetings in the tests. A report that leaves against the person's choice: hence the bytes read on a fake server |
| D | The meeting's page | shell | 2: D254 with the core of D255, then the page of D255 with D256 and D257 | D255 is split between the two | It shares files with G and F: the first ready is merged first, the next takes `main` in |
| F | Steps, calendar, details | shell | 1 | D260 joins: it changes what « Calendar » offers, D264 how it looks | Late, it holds the screenshots back |
| E1 | Secrets and symbols | install | 1 | The two install deliverables that wait for no finished screen | Gestures of the decider's |
| H | The relay | site | 1 | `install` holds no server's code, so the relay is a lot of its own | None on the path: Kitokey ships without the address |
| E2 | Screenshots and TestFlight | install | 1 | Last: D258 photographs the finished screens once, and D140, carried from cycle 19, ends the cycle with it | Apple |

A pull request over the limit of what is read again, 1,500 lines and 60 files, carries the `over-budget` label and says
why in its description. Measured on 2026-12-24, in written lines: D242 338, D250 with D251 2,021 (accepted by the decider
as one pull request at that size, before D242 joined it), D267 1,830, D261 1,912.

**Whole end-to-end runs: seven**, one for each of the shell's pull requests: one for B, three for G, two for D, one for F.
The other lots need none.

**The appetite, counted on 2026-12-24 with the sizes measured, before the lots were regrouped** (the letters and the eleven
runs below are of that first cut):

| | First plan | After D263 to D269 came in | Now |
|---|---|---|---|
| Written lines | 4,450 | about 9,700 | about 18,150 |
| Of which the shell, one pull request after the other | 3,000 | about 7,400 | about 12,950 |
| Whole end-to-end runs | 2 | 5 | 11 |

What binds is the chain of the shell, lots B, G, D and F, then the shots. Of its 12,950 lines, about 4,250 are
written; 8,700 are not. At the rate this plan assumes, two to three days for 1,400 lines, those take 12 to 19 days
*(an assumption: no lot of the cycle is merged yet)*. Two days merge lot B and the first part of lot G, two more make
the shots: the end comes between the seventeenth and the twenty-third day of twenty-eight. The count starts at cycle
19's closure, 2026-12-24.

**Decided by the decider on 2026-12-24, on the sizes measured: every deliverable is kept, D257, D260 and D264 included, with no
date to put any of them back.** 2027-01-21 is a limit, not a target: the cycle closes as soon as everything is delivered. Set
aside: 2027-01-14 with these three written last and cut if the sending of the reports was late, and cutting them at once.

## Deliverables

### D242

Back from cycle 19, where its notes stay: [the four models, their files, their memory and the published
benchmarks](19-kitokey-ready-by-itself.md#d241-d242-d243). It is written, and goes first because the version that carries
D241 is out: nothing else holds it but the decider's gestures (*What needs a person*).

### D247

The screens are drawn from D218's components. On 2026-12-24 the decider accepted the first boards, the line
that removes a kept service (D250) among them, but for the calendar and the meeting's details, too plain: they are drawn again
(D264), with the steps (D263). The same day the decider accepted these second boards as they are, the
light theme's orange included: a brown text on a pale amber ground, the warning colour Kitokey already has, since a real
orange would need a new colour.

The boards of the error reports, retouched after the decider changed the way the same day (*D261, D262, D265 to D269*), and those
of « Report a problem » (D269) were **accepted by the decider on 2026-12-24**. No board waits for an answer any more: the
screens of D261, D265 and D269 can be built. The drawing's pull request records every answer.

D260 changes what the calendar offers, not its look. The fourth reason a meeting has no voices, that nobody gave their
number, is the question the page already asks.

### D248

D248 is small and comes first: `src/online.rs` asks for `verbose_json` alone, and the shell does not offer Mistral for that
reason (`src/providers.rs`, `hearing`). A call to the real service is the decider's (*What needs a person*). Its pull request
also takes the 11 % out of the voices' bench, a limit ADR-0023 no longer sets: decided on 2026-12-24, the time is reported and
never fails a run.

### D250, D251

They share `redo.js` with lot D, so they are merged before it, in one pull request with D242. D250 changes neither
what is the default nor PDR-0012: a service is still set up in one form, its warning read before its first sending.
D251's list is the one OpenRouter publishes with what each model declares [3]: 40 models on 2026-12-24. The four
Voxtral Transcribe 3.0 and 3.1 declare the times of segments; `gpt-transcribe`, `gpt-4o-transcribe` and
`gpt-4o-mini-transcribe` declare `json` alone.

### D261, D262, D265 to D269

Asked by the decider on 2026-12-24, before the publication: free, and reliable. Read on main at 224de239: the log says each
step and never a meeting's words (ADR-0007), but no line is written when Kitokey itself crashes, and the only diagnostic is a
meeting's, in developer mode. No symbols are kept, on any system.

- **The error's sentence is never kept.** Rust's own may quote the text it failed on: a meeting's words. Its place in the code
  is enough, as for the page's errors today (`src/log.rs`, `page_failed`).
- **On by default** (decided by the decider, 2026-12-24; [PDR-0014](../../pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md),
  proposed in this pull request): in a version with an address, a report leaves by itself. Turned off, nothing leaves without a
  press, and an error brings one banner with one action, which turns the sending on again.
- **One closed list of fields**, PDR-0014's decision 4, for the report shown, the bytes sent and the relay's filter; settled on
  2026-12-24. The language and the last steps with their durations are not in it.
  The graphics card and its driver are, only when a program that computes on it stopped. Sentry's format adds an identifier, drawn at
  random for each report and kept nowhere else.
- **A version is given the address last**: after the words of the screens, the stores, the site, the README and the Mac's
  requests are merged, and once the privacy policy, the stores' declarations and the release notes say the sending. *Not
  verified*: what each store's declaration asks for such a report; read before that version.
- **D261 and D268 send nothing**: a report is written, shown and copied. D265 adds the sending, and Kitokey ships without it as
  long as no address is given to its build. Nothing opens the person's mail program *(the decider, 2026-12-24)*.

**What is detected** *(the framer's matrix, read on main at 84bbd1c7 on 2026-12-24; D261 and D268 hold it, D269 its row 10)*. The shell starts every
other program as a child and reads its error stream and its end: most rows are read there, alike on the three systems.

| Kind of error | Linux | Windows | macOS | What the report says | What provokes it |
|---|---|---|---|---|---|
| 1. Rust panic, any program, any thread | A hook in the shell. For the others, the line Rust writes on the error stream, « panicked at file:line »; the sentence is on the next lines, never read | The same | The same | `panic`, the program, file and line | A test program that panics, on its main thread, then on another |
| 2. Native fault: memory, C++ abort, graphics library or driver | crash-handler in the shell, `kitokey-transcription` and `kitokey-voices`; the signal for any child | crash-handler; the exit code, which is the exception's | crash-handler, by exception ports; the signal | `fault`, the signal or exception, module and offset, card and driver | A test program that reads a wrong address, then one that aborts |
| 2b. The same in `kitokey-llm` | The signal | The exit code | The signal | `fault`, how it ended; **module and offset not covered**: the program is llama.cpp's own server | The test's child, killed by that signal |
| 3. Memory exhausted, or killed by the system | A SIGKILL we did not send; « memory » only if the group's `oom_kill` count rose | **Killed from outside: reported as `step.failed`, never as « killed »** (D268; D261 alone made no report, a limit accepted on 2026-12-25): the exit code is its killer's choice, 1 for most, as for a step that failed. An allocation refused ends in 1 or 2; **« memory » not covered** as such: nothing read says it | A SIGKILL we did not send; **« memory » not covered**, for the same reason | `killed`, the program, the computer's memory | A child killed from outside |
| 4. A program absent, blocked or that does not start | The start's error | The same, a refusal by the system's protection included | The same, a refusal by Gatekeeper included | `not_started`, the program, the system's error number | A program removed, then one with no right to run |
| 5. A program frozen, or a time limit passed | No word for a written time; the limits that exist (export 60 s, share 45 s, microphones 5 s) | The same | The same | `frozen` or `too_slow`, the program | A test program that hangs |
| 5b. The window frozen | The main loop no longer answers a call | The same | The same | `frozen`, the shell | A test that holds the loop |
| 6. The page: script error, promise refused | `page_failed`, which exists | The same | The same | `page`, file and line | A script that throws, in the e2e |
| 6b. The page's process lost | WebKitGTK's `web-process-terminated` | WebView2's `ProcessFailed` | Tauri's `on_web_content_process_terminate` | `page_lost`, the engine, the system's reason | Linux: the process killed, in the e2e. Windows, macOS: the sheet |
| 7. A failure before the window | A marker written first, removed at a clean end; the hook and the handler set first | The same | The same | 1 or 2, or `gone` when nothing else is known and the session is the same | A test that fails at each step of the start |
| 7b. Kitokey not loaded at all (a system library missing) | **Not covered**: no code of ours runs | **Not covered**: the store's reports (D262) | **Not covered**: the same | — | — |
| 8. A step that failed and was handled; minutes empty or cut short among them, refused before anything is written | The contract's code; for the minutes, `answer.not_minutes` and `answer.cut_short` | The same | The same | `step`, the step, the code | Each code, by the test's stand-in programs |
| 9. The report itself fails | A second fault in the handler ends the program; a write that fails is one line of the local log | The same | The same | Nothing, so that it never turns in a loop | A folder that cannot be written; a fault in the handler |
| 10. A sound clearly shorter than the recording, with no error | The transcript's `duration` against the time the shell measured from start to stop, on the capture's own clock | The same | The same | `incoherent`, `sound.short` | A meeting whose tracks were cut |
| 10b. A transcript with no segment although the tracks hold sound | **Not covered** by a check: nothing tells speech from music or a noise; the person signals it | The same | The same | `told`, `told.words_missing` | The e2e |
| 10c. A result that is plausible and wrong | **Not covered** by a check: the person signals it, « Report a problem » | The same | The same | `told`, the codes of the reasons ticked | The e2e |

Four limits are written, not hidden. **A computer that is switched off, or loses its power, makes no report**: the next start
compares the session, which is this start of the system and this login, and another session is no error of Kitokey's. For the
same reason a driver that stops the whole computer makes none either. A hang is said, never its cause. An empty transcript is reported
by nobody but the person (`told.words_missing`): before the transcription Kitokey knows that there was sound, never that somebody spoke.

**Row 10, and what must not set it off.** Kitokey has no pause. While the computer sleeps, the capture's clock stands still or its
track is filled with zeros, according to the system, while the date goes on. So the shell compares on that same clock, never `stopped`
less `started`: a sleep and a clock set again then change both sides alike *(by reading; D269's tests play it)*. A track opened late, or
a gap, is filled with zeros but for 1.5 s at most a gap (`session-audio/v3`): the margin, written in the code with this source, is
above it.

**« Report a problem »** *(asked by the decider, 2026-12-24; its boards accepted the same day)*: in the meeting's « ··· » menu,
before « Move to trash ». Seven reasons, whose list is the drawing's `reasons.md`: `told.voices_mixed`, `told.words_wrong`,
`told.words_missing`, `told.summary_wrong`, `told.summary_incomplete`, `told.sound_missing`, `told.screen_other`. The report's kind is
`told`; it names one signed model per step made, the voices included, and a step that was not made has no line. The person's own words are never
asked: they would hold the meeting's.

**What exists was read first**:

| Tool | What it does | Taken? |
|---|---|---|
| [crash-handler](https://github.com/EmbarkStudios/crash-handling) 0.8.1, MIT or Apache-2.0 | Calls our own code on a fault, on the three systems (Linux signals, Windows exceptions, macOS exception ports); the dump is another crate's | **Yes**, alone: it is the only one read that needs no dump |
| [Crashpad](https://github.com/chromium/crashpad/blob/main/doc/overview_design.md) | A second process photographs the one that failed and writes a minidump | No: a dump may hold a meeting |
| [Sentry's native reporting for Rust](https://docs.sentry.io/platforms/rust/native-crash-reporting/) | « captures these native crashes as minidumps and sends them » | No: the same |
| [Windows Error Reporting's local dumps](https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps) | Dumps, off by default, asked by a registry key | No: the same |

*Not verified*: that crash-handler lives with WebKitGTK, WebView2 and WKWebView in the shell, and with the Vulkan and Metal
libraries (D261's and D267's first criteria play it); that the line Rust writes keeps its form, which a test pins at each
toolchain; WebView2's own dumps, in the user's folder, are never read by Kitokey, and whether they can be turned off is read in
D268. Neither GlitchTip nor Bugsink documents a name found from a module and an offset without a dump: D262's command does it.

**One format, one address, the server chosen later** (decided by the decider, 2026-12-24). Read at the source the same day:

| Question | Answer | Where it was read |
|---|---|---|
| Does GlitchTip take Sentry's format? | Yes: a Sentry SDK set with a DSN, and the route `api/<project>/envelope/` | [its guide](https://glitchtip.com/sdkdocs/all-sdks), [`glitchtip/urls.py`](https://gitlab.com/glitchtip/glitchtip-backend/-/blob/master/glitchtip/urls.py) |
| Does Bugsink? | Yes: the same, `<project>/envelope/` | [its page](https://www.bugsink.com/sentry-sdk-compatible/), [`ingest/urls.py`](https://github.com/bugsink/bugsink/blob/main/ingest/urls.py) |
| Can a report leave without the error's sentence? | Yes: an exception needs a `type` or a `value`, not both | [Sentry's errors](https://develop.sentry.dev/sdk/telemetry/errors/) |
| Can Sentry's Rust SDK collect nothing by itself? | By reading, yes: with `default_integrations` off, what prepares an event adds an identifier, the SDK's name, the platform and the options given. Left on, it adds the computer's name, the system and the panic's sentence | [`client/mod.rs`](https://github.com/getsentry/sentry-rust/blob/master/sentry-core/src/client/mod.rs), [`integration.rs`](https://github.com/getsentry/sentry-rust/blob/master/sentry-contexts/src/integration.rs) |
| Do they keep the sender's address? | Both have a field for it; GlitchTip shortens it by default, no setting of Bugsink's was found | [`projects/models.py`](https://gitlab.com/glitchtip/glitchtip-backend/-/blob/master/apps/projects/models.py), [`events/models.py`](https://github.com/bugsink/bugsink/blob/main/events/models.py) |

*Not verified*: that either server shows a report with no sentence as it should (D266's second criterion plays it), and what
Cloudflare adds to a request a function sends (its fourth reads it).

- **No SDK** *(the framer's choice)*: a report is one JSON document sent by one request, and the shell already has its HTTP
  client. An SDK would bring a second one, and defaults to keep off at each update.
- **The relay is in `site`, not in `install`**: kitokey.com already runs one function of this kind, tested in the repository
  (`functions/notify.js`, ADR-0021), and `install` holds no server's code. So D266 is a lot of its own. It goes live as the site
  does, on the decider's word.
- **The relay is why a version already installed never needs to change**: it knows kitokey.com alone. As the server then sees
  the relay and not the person, the sender's IP address stops there: it reaches the relay, which neither keeps it nor passes it
  on, and the privacy policy says it so.
- **PDR-0014 supersedes PDR-0003 for technical error reports alone**; every other telemetry stays off. Rule 1 of `rules/security.md`,
  the charter and ADR-0007 name the exception.

What the stores give, read on 2026-12-24:

| Store | What is written by its publisher | Not verified |
|---|---|---|
| Microsoft | An upload file may hold an `.appxsym`; without it, « no crash analytic or debugging information will be available » [9]. The *Health report* shows crashes, and stack traces « where applicable » [10] | That it does so for a desktop program in an MSIX: [10] is titled for GDK games. What the person must have agreed to |
| Apple | Symbols may go with the upload; without them the reports come without names [11]. The person agrees through « Share with app developers » [12]. A tester's crash is in App Store Connect, *TestFlight* → *Feedback* → *Crashes*, for 120 days [13] | That symbols can go with a `.pkg` made without Xcode |

[9] [Packaging an MSIX](https://learn.microsoft.com/en-us/windows/msix/package/packaging-uwp-apps) ·
[10] [Health report](https://learn.microsoft.com/en-us/windows/apps/publish/health-report) ·
[11] [Debugging information](https://developer.apple.com/documentation/xcode/building-your-app-to-include-debugging-information) ·
[12] [Share analytics, Mac](https://support.apple.com/guide/mac-help/share-analytics-information-mac-apple-mh27990/mac) ·
[13] [Tester feedback](https://developer.apple.com/help/app-store-connect/test-a-beta-version/view-tester-feedback).

### D252, D253, D255

Decided by the decider on 2026-12-24: Kitokey proposes a name with the line it was read in, and the person confirms. PDR-0011
decision 5 is amended in this pull request. Three limits bind the three deliverables:

- **On this computer alone.** No online service is asked who is called what.
- **No proof, no proposal.** The line is checked by the program, not believed from the model.
- **Nothing is written before the gesture.** `speakers.json` takes a confirmed name as it takes a typed one.

A name can be right and belong to another voice: « Thank you, Claire » is said to Claire, not by her. The line is shown for
that reason *(the framer's judgement; no published measure was found or is cited)*.

### D254

The reasons are read in `src/telling.rs`, `asked`: the step off, a transcript with no `made`, no segment on the call's track.

### D256

No model and no contract: the minutes' title stays in `minutes.md`, the person's is in `title.txt` and is read first
(`src/sessions.rs`, `title_of`).

### D257, D260

D257 takes up what is left of #936. D260 entered on 2026-12-24; its causes are in #1878. The example meeting's missing day
(#1877) is a separate defect, corrected outside this cycle.

### D263, D264

Asked by the decider on 2026-12-24. D263 invents no state: the shell already knows minutes made on another version of the
transcript (`minutes_other_version`, `src/app/meetings.rs`) or before a correction (`ui/window/minutes.js`), and `voices/v1` says
which transcript the voices were aligned on. Today the row is hidden as soon as nothing runs (`ui/window/makings.js`). In the dark
theme, amber is also the others' voice (PDR-0008): the accepted board settles how the two are told apart, and a word or a
shape always says the state. « Orange » is, in the light theme, the board's brown text on pale amber (*D247*). D264 changes
the look, not what is offered: D260, in the same pull request, does that.

### D258, D140, D259

D258 is what was left of D246. It comes last, so that no screen is photographed twice. D140 goes as far as TestFlight:
selling on the Mac waits for the trial (D139), first in the next cycle. D259 and D140's code start the first day.

## The models read against the market

Rule 1 of [the framing's rules](../rules/framing.md), read on 2026-12-24 against D242's tables in
[cycle 19](19-kitokey-ready-by-itself.md#d241-d242-d243). **The signed list changes by D242 alone.**

| Step | What was read | What follows |
|---|---|---|
| Transcription, online | Voxtral Transcribe 3.1, Mini [4] and Small [5], is out, in public preview; the name `latest` is given on the pages of 3.0 [6] [7] | Offered through D251. OpenAI's `whisper-1` leaves OpenRouter's offer before 2027-02-26 |
| Transcription, on this computer | transcribe.cpp v0.6.0 runs Parakeet v3 [1] | Studied later (*Later*) |
| Voices, on this computer | transcribe.cpp lists two models that tell voices [1]. **No published comparison was read** | Studied with it |
| Minutes, on this computer | Qwen4: a reported defect, wrong grammar and foreign words in French and in Polish, is open, with no answer from a maintainer [8]. Vectara's figures are those of 2026-11-30, unchanged. **EuroEval's date was not read again** | Nothing: Qwen4 stays out on cycle 19's two conditions |

Sources, read 2026-12-24: [1] [transcribe.cpp's README at v0.6.0](https://github.com/handy-computer/transcribe.cpp/blob/v0.6.0/README.md) ·
[2] [its releases](https://github.com/handy-computer/transcribe.cpp/releases) ·
[3] [OpenRouter's transcription models](https://openrouter.ai/api/v1/audio/transcriptions/models) ·
[4] [Mini 3.1](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-1) ·
[5] [Small 3.1](https://docs.mistral.ai/models/voxtral-small-transcribe-3-1) ·
[6] [Mini 3](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-0) ·
[7] [Small 3](https://docs.mistral.ai/models/voxtral-small-transcribe-3-0) ·
[8] [llama.cpp's issue 34491](https://github.com/ggml-org/llama.cpp/issues/34491).

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| this cycle | the decider | approve, on the forge, the pull request that closes cycle 19 and starts this one; it also accepts PDR-0014, which supersedes PDR-0003 for technical error reports, and amends PDR-0011, ADR-0007, ADR-0023, the charter and rule 1 of `rules/security.md` |
| D242 | the decider | once a release carries D241 and the pull request shows the benchmarks' table, each new model's compatibility and the 12B's run, in this order: (1) in the signing worker, take the `Qwen3-` files off its list of files, Qwen3-4B's and Qwen3-14B's too: Hugging Face serves them; (2) in Cloudflare, *R2* → `kitokey-models`, delete those files, before anything is added; (3) upload `gemma-4-12b-it-qat-q4_0.gguf` alone, with the upload script the coordinator hands you; (4) add that name to the worker's list; (5) in your own terminal, at the pull request's head: `minisign -Sm modules/shell/registry/models.json -s ~/.minisign/kitokey-models.key`, and give the coordinator the `.minisig` file. Between (1) and (4), Hugging Face serves what is asked |
| D242 | a tester with a computer of 32 GB | after the list is signed: in *Settings* → *Engines* → *Minutes*, take Gemma 4 26B-A4B, write the minutes of a meeting, and say to the coordinator whether they came whole |
| D247 | the decider | approve, on the forge, the drawing's pull request: it records the answers of 2026-12-24, every board accepted |
| D266 | the decider | say « publie » for the site once the relay is merged; before a version is given the address: choose the server, then in Cloudflare, *Workers & Pages* → the site's project → *Settings*, give the relay the setting its pull request names, and approve the privacy policy that names that server |
| D248, D251 | the decider | once both are in a test build: *Settings* → *Engines* → *Transcription* → « Online service or your server », choose Mistral, paste your key, read the warning and accept it; transcribe a meeting whose people agreed, and say to the coordinator whether the lines carry their times |
| D259 | the decider | in the repository's *Settings* → *Environments*, create the environments the pull request names, limit each to `main` and to `v*` tags, and move into them the secrets it lists |
| D140 | the decider | say to the coordinator whether Apple validated the developer account; once it is: in App Store Connect, *Users and Access* → *Integrations* → *App Store Connect API* → generate a key (role App Manager), and give the key, the distribution certificate and the provisioning profile as the repository secrets D134 names; then *TestFlight* → a group of internal testers |
| D140 | the testers | install from TestFlight, record a real call, check that both sides are heard and that the minutes come with nothing installed, and answer in #426 |
| D262 | the decider | in Partner Center, at the next submission, give the `.msixupload` in place of the `.msix`; once people use that version, follow the written procedure and say to the coordinator whether its crashes show their stack |
| D258 | the decider | look at the screenshots in the pull request and approve it: `docs/store/` is yours |

Cycle 19's trials not answered at its closure are listed in its *Closure*; they hold nothing here.

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Risk or dependency | Who | What it blocks | Date |
|---|---|---|---|
| The shell's lots go at the slowest pace assumed | the team | the end: the twenty-third day of twenty-eight, five left (*Lots*) | 2027-01-21 |
| Apple's validation of the developer account | Apple | D140's upload; D259 and D262 go on | none given; D140 deferred again if not by the cycle's tenth day |
| D242's gestures come late | the decider | lot B's pull request, D250 and D251 with it, and the lots behind it *(framer, to confirm)* | none |
| Lot B is late | the team | G, D and F, which follow it | the cycle's fourth day |
| No server is chosen | the decider | nothing: Kitokey ships with no address, and the last report is copied from Settings | none |
| Few names are said aloud in a meeting | — | nothing: a voice without a name stays « Voice 1 » | none |
| OpenAI stops `whisper-1` | OpenAI | nothing once D251 is released | 2027-02-26 |

## Out of scope

The Mac App Store's sale and its trial (D139); a name proposed by an online service, from a calendar or from a call's
platform; a voice remembered from one meeting to the next (#1230); a new transcription or voices engine built; a change of
the signed list of models other than D242's.

## Later

- **D139, the Mac App Store's trial: first in cycle 21**, before the paid release on macOS.
- #1578, one way to write durations, and #1326, « Show » after an export: left lot D for D260.
- #1884, a slow export ended at 60 s and a slow Notion send at 45 s: found on 2026-12-24, for a lot of the shell's to name.
- #1866 (*ring* deprecated, four modules) and #1155 (dependencies audited, six modules): one lot of dependencies.
- #1437, what is left of the long meetings' tasks since #1864 and #1873.
- #1215, a meeting left as WAV; #1454, the search heard by a screen reader on Linux; #1798, an 8 GB computer.
- #1841 and #1442, two tests of the shell.
- A transcription service's refusal other than HTTP 400 (a 422): `transcript/v1` names it `provider.failed`, so Settings' test
  says « Try again later » while the log has the true cause. A change of the contract, found in D248 on 2026-12-24.
- #1756, one shared helper for Settings' switch rows: left D251 on 2026-12-24 for lot B's size, and nothing waits for it.
- **Parakeet v3 through transcribe.cpp**, and the voices with it: a study, D249, taken out of this cycle on 2026-12-24. It changes no product code. The library lists both [1] and moves fast: 14 releases from 2026-08-17 to 2026-12-07,
  v0.6.0 the last [2]. Then the engine it would choose.
- Qwen4, on cycle 19's two conditions.
- **The server that reads the error reports**, chosen before a version is given the address: GlitchTip, Bugsink or Sentry.
- **The error reports' sending off by default**, in a later version: wanted by the decider for more transparency (2026-12-24).
- The design backlog, but for what D247 draws again.

## Open questions

**Blocking:** none.

**Not blocking:** « Zero trackers » on the site, once an error report leaves by default: kept, or replaced by a sentence on the
meetings (« Your meetings never read by us », the design's proposal and the framer's recommendation). The decider answers in the
pull request of D266. The end date, the boards of D263 and D264 and lot B's size were settled by the decider on 2026-12-24 (*Lots*,
*D247*).

**Only if 2027-01-21 comes with work left**, cut in this order: D257, then D260, as settled on 2026-12-24; then D264, D263 *(their place is the
framer's, to confirm)*; then D255 with D252 and D253; then D269 *(the framer's, to confirm)*. D261, D262 and
D265 to D268 are not cut. If F alone is left when the time
is short, F goes first: the shots wait for it.

## Closure

**Closed early, 2026-12-27**, before its end of 2027-01-21, with the outcome **shipped**, under the decider's standing decision of
2026-10-29 that dates are estimates. What is left waits for gestures and for a store, while cycle 21's lots are ready and wait for
this closure. The decider's approval of this pull request is their word for it.

**Accepted (21 of 24)**, from their records (`nstack deliver --write-states`). Each line says only what the pull requests said was
not proven.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D242 | The minutes' model by the computer's memory | #1915 | Gemma 4 26B was never run; the 12B once, on an invented meeting; a long meeting asked in parts |
| D247 | The drawing of a meeting read again | #1908 | — |
| D248 | Mistral's service for the transcription | #1909 | A call to the real service |
| D250, D251 | A service for one meeting; only the models that give times | #1915 | A call to a real service; a real Mac or Windows |
| D252, D253 | The names read in a transcript, and their contract | #1910, #1913 | A right name on the wrong voice is not seen |
| D254 | The voices told again | #1923 | After a restart, that nothing leaves unasked: read in the code, not played |
| D255 | The names proposed on the page | #1927, #1928 | A real model's proposals on a real call |
| D256, D257 | A title proposed; the playback's speed | #1929 | The speeds on a real Mac or Windows |
| D259 | The publishing secrets, for main and tags alone | #1919 | The environment `linux-packages`, until a `v*` tag |
| D260, D263, D264 | The dates; the steps; the calendar and the details | #1917 | — |
| D261 | A start that fails is told, and a report written | #1922, #1931 | A start that really fails, on a Mac or Windows; Ubuntu's own crash reporter |
| D262 | The symbols that name a crash | #1919 | The Store's reading of them; Copr's and Launchpad's packages |
| D265, D269 | The reports sent until the person turns it off; a wrong result can be told | #1940 | A panic's place on a real Windows program; the time given to find the server's name; no released build has an address yet (D266) |
| D267 | A native fault says where | #1914, #1926 | A real graphics card through the whole program; a C++ exception on Windows |
| D268 | The errors that leave Kitokey running | #1931 | The page's process lost on Windows and on a Mac |

**Deferred (3)**: D258, back in cycle 21, its last lot; D140, which waits for the testers' install and call; D266, whose contract
(#1918) and relay (#1920) are merged, and which waits for a server, its setting and the decider's word to publish the site.

**The trials still owed by a person**; none holds cycle 21: the 26B on a computer of 32 GB (D242); a real service for the
transcription (D248, D251); the page's process ended on Windows (#482) and on a Mac (#426); the `.msixupload` in Partner Center (D262).

**The open issues**, sorted on 2026-12-26 by a session that did not frame this cycle: none to close, #1884 and #1442 apart, closed by
#1945. In no plan, and so in cycle 21's *Later*: #1946, #1939, #1912, and the trials on real computers #482, #449, #426 and #255.
Found since, on the released 1.0.0: #1955, a stop from the compact bar that the full window does not see; it is corrected first, out of
any cycle, for no store build goes out with it.

**Success criteria moved**: none recorded.

**Due at this closure**: none by its date. ADR-0025, PDR-0012 and PDR-0013 name this cycle's testers and are read on their own dates
(2027-01-31, 2027-03-31). ADR-0013, ADR-0014, PDR-0002, PDR-0006 and PDR-0009 fall due on **2026-12-31**, and are
read at cycle 21's closure.

**Documents brought current:** by this pull request, the module map (`modules/README.md`), the support page and cycle 21's file. By the
deliverables' own: `README.md`, the privacy policy and both store listings (#1915); ADR-0026, ADR-0027 and ADR-0028, new, and the
readings of ADR-0013, ADR-0020 and ADR-0025; the contracts `summarising` (#1910) and `models-list` (#1918); and the pages of each module
that changed.
