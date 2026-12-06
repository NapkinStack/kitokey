---
goal: "Kitokey is simple and beautiful: one design system in its code, and the screens a newcomer meets — the first run to their first summary, a meeting's page, the engine, Settings, the bar — recomposed on it, in words read without learning Kitokey's own"
status: closed            # the decider's approval of this pull request accepts it (#1255)
appetite_weeks: 1         # the decider, 2026-11-26, relayed by the coordinator: one week at most, done well and fast
start: 2026-11-26         # cycle 11's early closure (#1257), on the decider's word of 2026-11-26
end: 2026-12-03           # start + appetite: the first day the cycle is over — the circuit breaker
outcome: shipped          # at the circuit breaker, the decider, 2026-12-04: what is delivered ships; D121, D127, D128, D131 carried to cycle 13
ended_on: 2026-12-04
deliverables:
  - id: D108
    title: "A meeting's summary and transcript become a file to edit, a PDF or subtitles, from one model of the summary"
    module: export
    state: accepted          # entered cycle 12 on the decider's word of 2026-11-26, carried over from cycle 11 (deferred at its closure)
    acceptance:
      - "Spike first: given typst as a library (`typst`, `typst-pdf`), when a release build of the program that writes the PDF is measured, then its added size is recorded against D102's package size and a threshold of 15 MB on Linux, and the scripts it renders with the font bundled — Latin with U+00A0 and U+202F, Cyrillic, CJK if the font covers it, emoji — and whether its PDF/UA-1 output exists in that version; under the threshold, typst writes the PDF; over it, the PDF goes to *Later* with the number, recorded in the module's log issue"
      - "Given a meeting's folder with its `minutes` and its transcript, when `export` writes it, then its model reads the summary's sections as an ordered list — `minutes/v4`'s three mapped to it, `minutes/v5`'s named ones as they come (D111) — and writes Markdown — CommonMark with a GFM table and a YAML front matter: title, date, duration, models —, HTML with `lang` set and real headings, DOCX with Word's heading styles, SRT and VTT from the transcript, and a tagged PDF when the spike allows it; what is included — summary, transcript, speakers, times — is the caller's choice; held by the module's tests, each format opened back by a reader (pulldown-cmark, docx-rs, a PDF text extractor, a subtitle parser), the PDF's on a transcript holding each script the spike recorded, and on a v5 summary once v5 is merged"
      - "Given the module, when it becomes `active`, then its manifest, its `AGENTS.md` and its contract with the shell are written, the contract consumed by the shell alone"
  - id: D120
    title: "Kitokey's design system lives in its code — one source of tokens, its components, a gallery — and a test refuses any value outside it; an export carries it to Claude Design, the code staying the source"
    module: shell
    state: deferred       # at the closure, 2026-12-04: tokens, components and gallery merged (#1285, #1298, #1300, #1312, #1329); the test refusing any value outside them (#1386) parked on the decider's word of 2026-11-30, features first
    acceptance:
      - "Given `ui/tokens.css`, when the shell is built, then it is the only file that holds a colour, a font size, a radius, a shadow, a duration or a spacing — primitives, roles, and one dark block shared by `prefers-color-scheme` and `[data-theme=dark]` —; held by a test of `tests/look.rs` that fails on any hex, `rgb()`, `hsl()` or `color-mix()` outside it, and on any of those properties not read from a `var(--…)`, the literals `0`, `1px`, `2px`, `100%` and `50%` aside; its count of violations kept in a file it can only lower — a ratchet —, and zero at the cycle's closure"
      - "Given the roles of PDR-0008, when the tokens are read, then « Vous » is blue and « Les autres » teal in the light theme and golden amber in the dark one, red is the live dot's and the destructive action's, violet with the lock « Confidentielle », green success only; each pair of text and ground reaches 4.5:1 and each control's edge 3:1 in both themes; held by `tests/look.rs`, its test `red_says_a_recording_and_nothing_else` rewritten to the two roles of red, never dropped"
      - "Given `ui/components.css`, which reads roles only, when the window's e2e opens the gallery (`#/gallery`), then every component of D120's section — among them the toast, the banner, the dialog, the option card, the progress and the engine card — shows in each of its states, in French and English, light and dark, captured at 420 and 1100 px; axe-core reports no violation of its WCAG 2.2 AA rules there; the shots are linked from the pull request"
      - "Given the five inline « copié » and « Enregistré » notes of today (`window.js`: the copies of the summary, the transcript and a line, the floating « Enregistré » of Settings), when their action succeeds, then a toast says it (`role=status`, gone after 5 s) and no inline note remains; held by the e2e"
      - "Given `scripts/design-export`, when it runs, then it writes `design-system/` — `README.md` with the principles and the commit it came from, `tokens.json` in the W3C Design Tokens format generated from `tokens.css`, `tokens.css`, a preview per component cut from the gallery —; and a check warns when the published copy's commit is not `HEAD`'s. Designs explored in Claude Design come back as a pull request on `tokens.css` or `components.css`, never as an edit of the export"
  - id: D121
    title: "A meeting's page is recomposed: its actions in words in one bar, « Partager » always there with the export to PDF and Markdown, « Refaire » a menu with its versions, the summary and the transcript as tabs, the rest folded in « Détails »"
    module: shell
    state: deferred       # at the closure, 2026-12-04: its page parts merged up to #1394; 4b-2 (player, banner, « voir une version ») in #1424, #1425 and to come — carried to cycle 13 under its id on the decider's word of 2026-12-04
    acceptance:
      - "Given a meeting's page, when it is drawn, then one bar of actions holds « Partager ▾ », « Agenda (n) » once a date is found, « Refaire ▾ » and « ⋯ », each with its words and its icon — no action of the bar is an icon alone, its accessible name beginning with its visible words (WCAG 2.5.3) —; the focus order is the sidebar, the page's header and its actions, the tabs, the content; held by the e2e and axe-core, in both languages and themes"
      - "Given a meeting with a summary, when « Partager » opens, then it offers its channels — with none, « Ajouter un canal », opening the channel's form in a sheet of the page, not Settings —, « Copier », « Exporter en PDF » and « Exporter en Markdown », which write the file through `exporting/v1` (D108, D109) where the user chooses; a confidential meeting's sends are asked again as PDR-0007 says; a send is said once (#1252); held by the e2e, the file's first bytes read"
      - "Given the redo controls of today — « Refaire avec X », « Revenir à la version précédente (X) » and its explanation, on each card —, when « Refaire ▾ » opens, then it offers « Refaire… », opening a dialog with the engine card (D122), and « Versions », listing the kept ones; going back to a version says it in a toast with « Annuler »; « Refaire avec » never names the engine that already made the version shown; held by the e2e"
      - "Given a summary or a transcript with a kept version (D113), when « Versions » opens, then each version shows with its line of provenance — when it was made, its engine and its model, how long it took, its cost when known (D93, D97) —, and can be seen, made current, or deleted after a confirmation, « Annuler » focused, its button destructive (PDR-0008); the current one cannot be deleted; held by the e2e, the files on disk read after each gesture"
      - "Given a window narrower than 1400 px, when the page is drawn, then the summary and the transcript are two tabs — « Compte rendu », « Transcription », WAI-ARIA's tabs pattern —; at 1400 px and more, side by side; each card keeps its line of provenance — when, engine and model, how long, cost when known (D93, D97) —; the context, the spoken language and the folder live in « Détails de la réunion », folded; « Confidentielle » is a pill of the header, violet with the lock (PDR-0008); the player shows only when its audio plays; a failure is said in one banner above the tabs; at 420 px the player and the tabs are in the first screen; held by the e2e at 420, 1100 and 1920 px"
      - "Given « Mettre à la corbeille » in « ⋯ », when it is chosen, then a dialog asks « Mettre cette réunion à la corbeille ? », says what goes and that it can be restored, « Annuler » focused, its confirm button destructive (PDR-0008); held by the e2e, Escape keeping the meeting"
  - id: D122
    title: "One engine card, the same in the first run, in Settings and in « Refaire », « Auto » by default"
    module: shell
    state: accepted
    acceptance:
      - "Given the first run, Settings and the « Refaire » dialog, when each offers an engine for transcribing or writing, then each draws D120's engine card — its name in words, where it runs (« Sur cet ordinateur » or « En ligne »), its state (« Prêt », « À télécharger · 874 Mo », « Clé manquante ») —, the engine's id, address and size behind « Détails »; held by the e2e reading one structure in the three places"
      - "Given a new install, when no engine was chosen, then each job is on « Auto », the card saying which engine « Auto » is; a choice in « Refaire » applies to that meeting only, « Par défaut » marked; for each meeting the engine and its model are chosen apart, for the transcription and for the summary separately (D96), the card's « Détails » offering the model; the compact bar chooses no engine; held by the e2e and the shell's tests"
  - id: D123
    title: "Settings grouped in a few tabs, everything technical folded away, and an « À propos »"
    module: shell
    state: deferred       # at the closure, 2026-12-04: Settings' tabs merged (#1334, #1354); D123 (b), Settings at rest saying nothing technical, open in #1397
    acceptance:
      - "Given Settings, when they open, then their sections are tabs — « Enregistrement », « Écoute et rédaction », « Partage », « Stockage et confidentialité », « Général » —, WAI-ARIA's tabs pattern; each setting of today found in one tab, listed in D123's section with its tab; the channels moved to « Partage »; « Général » ends on « À propos » — the version, the licence, the credits, the updates —; held by the e2e"
      - "Given each tab at rest, when its text is read, then it holds no address, port, path, engine id or byte count: those live under « Avancé », folded in each tab, and the developer mode's under it; at 420 px a banner stays inside the pane, no label is said twice (« Modèle » over « Modèle de transcription »), no button holds an emoji; D95's measure holds at 1920, 840, 600 and 420 px; held by the e2e"
  - id: D124
    title: "The window's words rewritten to one voice: no raw data, no contradiction, one word per concept"
    module: shell
    state: deferred       # at the closure, 2026-12-04: the voice's rewrites merged (#1277, #1286, #1366); « — » removed from every sentence (#1373) parked on the decider's word of 2026-11-30
    acceptance:
      - "Given `modules/shell/docs/voice.md`, when it is read, then it carries the voice of `audit-2026-11-26/messages.md` §2 — rules V1 to V10 —, its message patterns (§3) and its terminology (§5): « moteur », « format », « canal », « confidentielle »; no « — » in its rules or its templates, « modèle » nowhere for an engine or a format"
      - "Given every sentence of `src/words.rs`, in both languages, when `tests/words.rs` reads them, then none holds a host, a port, a path, a raw engine id or a count of bytes under 1 Mo, none holds « — », and « modèle » / « model » names neither an engine nor a format (PDR-0008); its exceptions named one by one, each under « Avancé », « Détails » or the developer mode"
      - "Given the contradictions the audit found, when the words are read with the product, then each is settled: a confidential meeting's send says what D119 does — asked once more, then sent —, never « jamais envoyée »; « trop long » offers « Exporter en PDF », which D121 builds, not an export that does not exist; making room says one thing — what goes to the trash and can come back —, never both « rien n'est conservé » and « rien n'est supprimé »; held by a test of `tests/words.rs` per contradiction"
      - "Given the 40 rewrites of `messages.md` §4 and the 10 of `ux-ia.md` §4, when the window is read, then each is in place, or its replacement and its reason are in D124's section; every error says what happened, what is safe, then one action — no path, no shortcut hint in an error; monospace only on a timecode, a key or an id under « Avancé »; held by the e2e reading the surfaces of D121 to D127"
  - id: D125
    title: "The compact bar simplified"
    module: shell
    state: accepted
    acceptance:
      - "Given the bar at rest, when it is drawn, then it holds the context's field (« Sujet de l'appel, participants »), record and expand; while it records, the time, the two voices' meters (PDR-0008's), a stop button calm and neutral — red is the live dot's alone —, one lock that shows and turns « Confidentielle » on and off — open or closed, no « Rendre confidentiel » button —, and one disclosure for the context and the microphone — no engine, no language; a failure is said in two lines then « Ouvrir », never cut in a word; no focus ring shows until the keyboard is used; held by the e2e, axe-core and its shots, in both languages and themes"
  - id: D126
    title: "A newcomer reaches their first summary in three screens: a choice, a check while it downloads, « Prêt », and an example meeting to try"
    module: shell
    state: accepted
    acceptance:
      - "Given a first run, when it starts, then it is three screens: (1) three cards by kind of engine, no list of models — « Auto », marked « Par défaut » and saying what it resolves to, « Sur cet ordinateur » and « Service en ligne », each with its facts —, « Je choisirai plus tard » keeping « Auto », the download of what « Auto » needs starting at once in the background (amended 2026-11-26: the decider accepted mock-up v5, which shows these three cards); (2) the sound checked inline, the two meters moving, a progress under it saying what is prepared, its size and the time left, in the words D124 rewrote for the download; (3) « Prêt. Enregistrez votre premier appel », the record button and the shortcut, and « Essayer sur un exemple »; held by the e2e, each screen shot in both languages and themes"
      - "Given a new install, when its settings are first written, then « Après un enregistrement » is « Transcrire, puis rédiger le compte rendu », so that the first meeting has its summary without a click; a settings file that already says another choice keeps it; held by `settings.rs`'s tests"
      - "Given « Essayer sur un exemple », when it is chosen, then a two-voice clip of about 45 s bundled with Kitokey, invented for it, runs through the real transcription and summary and opens as a meeting marked « Exemple », deletable as any; held by the e2e with its engines' stand-ins, its size recorded against D102's package size"
  - id: D127
    title: "Finding a meeting by what was said: a search in the summaries and the transcripts, its passages shown, a result opening the meeting at its line"
    module: shell
    state: deferred       # at the closure, 2026-12-04: the search by what was said merged (#1400, #1401); its speed on 500 meetings (#1421, #1422) and the title from the summary (#1418) open — carried to cycle 13 under its id on the decider's word of 2026-12-04
    acceptance:
      - "Given meetings whose summaries and transcripts hold a word, when it is typed in the search (the sidebar's, or Ctrl+K once D128 is merged), then the results are grouped — « Titres », « Comptes rendus », « Transcriptions » —, each with its passage, the word marked, and the transcript's with its time; Enter opens the meeting scrolled to that line, the player cued there; held by the e2e"
      - "Given 500 meetings of an hour, made for the test, when a word is searched, then the first results show within the budget D105 sets for an interaction, measured on the release package; the method — a scan of the files or an index — chosen by that measure and written in D127's section"
      - "Given a meeting without a title of its own, when its summary exists, then its row and its page take a title from the summary's first highlight, marked as Kitokey's, the date as its subtitle; the user's own title wins; held by the e2e"
  - id: D128
    title: "Kitokey by the keyboard: a set of shortcuts, a sheet that lists them, and a command palette"
    module: shell
    state: deferred       # at the closure, 2026-12-04: the palette merged (#1317, #1390); the meetings it finds by what was said open in #1414 — carried to cycle 13 under its id on the decider's word of 2026-12-04
    acceptance:
      - "Given the window, when its shortcuts are pressed, then Ctrl+R records or stops, Ctrl+K opens the palette, Ctrl+F searches in the page, Ctrl+, opens Settings, Ctrl+Shift+C copies the summary, Esc goes back, J and K go to the next and previous meeting, « ? » opens the sheet that lists them; each shown in its menu entry and its tooltip; none taken while a field has the focus; held by the e2e, each shortcut pressed"
      - "Given the palette (Ctrl+K), when a word is typed, then it lists the actions that match — Enregistrer, Partager vers…, Refaire, Exporter, a section of Settings — and the meetings D127 finds, moved through by the arrows, Enter acting; it follows WAI-ARIA's combobox pattern; held by the e2e and axe-core"
  - id: D129
    title: "The summary can be written in a format the user made: `summarising/v1` expanded to take a format's sections, the built-in six unchanged"
    module: summary
    state: accepted
    acceptance:
      - "Given a format the user made — its name, its sections, each an id and what it holds, the one that holds the actions named —, when `kitokey-summary` is given it, then it writes `minutes/v5` in that format; held by the module's tests on two formats made for them"
      - "Given `summarising/v1` expanded by its expand step (03-contracts.md), when the six built-in structures or no structure are asked, then they work as before, and a format it cannot read is a wrong argument with nothing written; held by the contract's tests and the comparator (ADR-0005) on its schema"
  - id: D130
    title: "Formats are managed: made, duplicated, renamed, changed, deleted — the built-in ones hidden only —, one the default, one chosen in « Refaire »"
    module: shell
    state: deferred       # at the closure, 2026-12-04: « Refaire… » offering the formats merged (#1324, #1340); criterion 1, the screen that manages them, not built
    acceptance:
      - "Given « Écoute et rédaction › Formats » in Settings (D123), when the user manages them, then a format can be created, duplicated, renamed, changed — its sections, each a title and what it holds, one holding the actions — and deleted after a confirmation (PDR-0008); a built-in format can be hidden and shown again, never changed or deleted; one is the default; the formats are kept in the user's settings folder, never sent anywhere; held by the e2e and the shell's tests"
      - "Given « Refaire… » on a summary (D121), when its dialog opens, then it offers the formats — the default marked —, a choice applying to that meeting; the summary is written in the format chosen through D129's `summarising/v1`; the summary's line of provenance names its format; held by the e2e with the summary's stand-in"
  - id: D131
    title: "Each line of a transcript says who spoke, named by the user: a name given to one line, or to a voice everywhere"
    module: shell
    state: deferred       # at the closure, 2026-12-04: a line naming who spoke open in #1411 and #1406, not merged — carried to cycle 13 under its id on the decider's word of 2026-12-04
    acceptance:
      - "Given a meeting's transcript, when the user names the speaker of one line, then that line takes the name, written as `transcript/v1` lets the shell write it (#1251); when they name a voice, every line of that voice takes it (`speakers.json`); a redo keeps both, as the contract's key says; held by the e2e and the shell's tests"
  - id: D132
    title: "`send` sends the parts of a summary the user chose: `posting/v1` expanded with an optional list of parts"
    module: send
    state: accepted
    acceptance:
      - "Given `posting/v1` expanded by its expand step (03-contracts.md), when its input names the parts to send — among the title, the summary, the actions, the key points, the dates —, then `kitokey-send` sends those alone, for each kind; without the field it sends as before; never the audio, never the transcript; held by the contract's tests, the comparator (ADR-0005) on its schema, and the module's tests per kind"
  - id: D102
    title: "The package for the Microsoft Store carries Kitokey's real identity, updates and licenses through the Store, and passes Microsoft's certification kit"
    module: install
    state: deferred       # at the closure, 2026-12-04: Partner Center's identity, its first two criteria, still awaited; cycle 13 carries it under its id, as its file says
    acceptance:
      - "Given the identity Partner Center shows once the name is reserved, when CI builds the MSIX, then its `Identity` and `PublisherDisplayName` are Partner Center's, read from `identity.json` with no placeholder left — the build fails on one —, and the package installs, upgrades and is removed in CI as D54 already proves with the test certificate; held by CI's Windows job"
      - "Given the MSIX build, when it is made, then cycle 07's self-updater is off in it — the Store updates the package —, and its trial is the app's own — PDR-0005's rule, held by D83's counter, the Store's trial set to « Unlimited » in Partner Center and the Store selling the licence (the decider, 2026-11-20: « essai (a) ») —; held by a test of the build, each switch read from the built package"
      - "Given that package, when it is built, then its size is recorded with the commit in a file of the repository, the baseline every later threshold reads; and when the Windows App Certification Kit runs on it in CI, every required test passes, its report kept with the run — half a day first proves the kit runs on CI's runner; a test it cannot run headless is named in the sheet with why, never skipped silently"
  - id: D133
    title: "On macOS, a licence key bought once opens Kitokey offline: signed with Kitokey's Ed25519 key, checked with the public key built in, nothing sent; the trial as on every system until then"
    module: shell
    state: dropped        # dropped 2026-11-29 on the decider's word, relayed by the coordinator: macOS is sold through the Mac App Store (ADR-0022), which forbids a licence key (App Review 2.4.5 vi); never built
    acceptance:
      - "Given a key made by the batch tool — Ed25519 over `{id, edition, max_version}` and nothing personal, ADR-0017's format —, when it is pasted into Kitokey on macOS, with spaces, line breaks or another case, then the licence reads « Bought » with no network call, is kept on the machine and read again at the next start; a key changed by one character, signed by another key, or whose `max_version` is below the running major version is refused, the refusal saying which and what to do; held by `licence.rs`'s tests, each case a key the test signs with a key made for it"
      - "Given no key, when a recording starts on macOS, then the trial's gate is the one of every system — 14 days or 10 meetings, whichever comes last (PDR-0005, D83) —, and a key accepted ends it; held by `tests/trial.rs` run with the macOS licence, and by the window's e2e pasting a key made for it (the licence's stand-in, `KITOKEY_LICENCE`, never in a release build)"
      - "Given the repository, when the shell is built, then the public key built in is the batch's — its fingerprint written beside it —, no private key is in the tree, and the alphabet of a key holds no look-alike (ADR-0017, condition 3); held by a test of the shell and by the repository's secret scan"
  - id: D134
    title: "The macOS app is built for the Mac App Store: sandboxed, its entitlements each with its reason, signed for distribution and uploaded by CI — the chain proven today without the account, the upload waiting on it"
    module: install
    state: deferred       # at the closure, 2026-12-04: Apple's validation of the account awaited, no build uploaded; cycle 13 carries it under its id: D140's first criterion builds on it
    acceptance:
      - "Given CI's macOS job, when `macos-app.yml` builds the app, then it is sandboxed with the entitlements of a file of the repository — `com.apple.security.app-sandbox`, `com.apple.security.device.audio-input`, `com.apple.security.network.client`, and no other unless its reason is written —, each with its reason beside it, `codesign -d --entitlements :-` shows exactly those, and its `Info.plist` carries the microphone's and the system sound's usage sentences in Kitokey's words; held by CI's macOS job"
      - "Given the sandboxed app, when it starts on CI's runner, then its process lives 10 s without a crash and its helper programs start inside the sandbox; the microphone and the system's sound actually recorded by Kitokey in the sandbox are a person's, on the TestFlight build (*What needs a person*); held by CI's macOS job"
      - "Given an Apple distribution identity, its provisioning profile and App Store Connect API key secrets, when they are set, then the job signs the app with them, packages it with Xcode's tools as App Review 2.4.5 (ii) asks, and uploads it to App Store Connect, the build number with the commit in the run's summary; proven without the account by an identity the run makes, the signature checked with `codesign --verify --deep --strict`; when the secrets are not set, the upload is named in the run's summary as not run, and why; held by CI's macOS job"
---

# Cycle 12 — Kitokey, simple and beautiful

> The framework's words: `.nstack/handbook/glossary.md`.

> Copied to `docs/project/cycles/NN-<slug>.md` at framing (`.nstack/playbooks/framing.md`). One accepted cycle at a
> time; no automatic extension.

## Goal

The decider said **go** on 2026-11-26 for a cycle « Kitokey simple et beau », design first: what exists is
recomposed before anything new is added. Two independent passes of that day, in
`kitokey-team/audit-2026-11-26/`, are its source: the first — `ux-ia.md`, `design-system.md`, `benchmark.md` —
found 15 looks of button, 17 font sizes, green meaning four things, an engine chosen in four places with four
vocabularies; the second — `screens-and-delight.md`, `messages.md` — found that the search finds titles only,
that the first meeting gets no summary without a click, that the private path needs a program installed by
hand, and that some sentences contradict the product. The decider's choices of colour and words are
[PDR-0008](../../pdr/0008-kitokey-speaks-the-colours-and-words-users-already-know.md).

```mermaid
flowchart LR
    D120["D120 · the design system<br/>tokens · components · gallery<br/>the test that refuses the rest"]:::first --> D126["D126 · the first run"]
    D120 --> D121["D121 · a meeting's page"]
    D120 --> D122["D122 · one engine card"]
    D122 --> D123["D123 · Settings in tabs"]
    D122 --> D126
    D120 --> D125["D125 · the compact bar"]
    D121 --> D127["D127 · the search"]
    D127 --> D128["D128 · keyboard and palette"]
    D124["D124 · the words"]:::across -.- D121 & D123 & D125 & D126 & D127
    classDef first fill:#1e3a8a,color:#fff
    classDef across fill:#374151,color:#fff
```

**Legend** — blue: first, the others read its tokens and components; arrows: what a deliverable waits on;
grey, dotted: the words, rewritten with each screen and checked across them.

**One week, done well and fast** (the decider, 2026-11-26): only the backlog's P1 items are criteria; its P2
and P3 items are in *Later*. **D127, D128, D130, D131 and D132 are P2**: in the cycle, built only if the time remains once
D120 to D126 and D129 are merged, deferred at the closure otherwise — never stretching the end.

**Added by the decider, 2026-11-26** (relayed by the coordinator): the kept versions managed (D121, P1), and the
formats managed (D129, D130, P1). A format the user makes changes a contract — `summarising/v1` takes only its six
built-in structures (D111) — so it is two deliverables in two modules, the contract's expand step first, never in
one pull request (kernel §4). The decider keeps D125 (the compact bar) in the cycle, P1. To fit the week,
**D130 slips to P2** — D129, the contract's expand step, stays P1 so that the formats can be built as soon as
time allows, this cycle or the next —; D127 and D128 stay P2. *(framer, to confirm.)*

**How the work moves** — D120 first and blocking; then five in parallel; one pull request per screen, within
**800 lines**, with its screenshots before and after, attested right after its sheet is signed:

| Day | Stream | Who *(framer, proposed)* | Files mostly its own |
|---|---|---|---|
| 1–2 | **D120** — `tokens.css` with the old names as aliases (no visible change), then the button, banner, toast, dialog, option card, progress, engine card; the gallery; the test in report mode | lina | `ui/tokens.css`, `ui/components.css`, `ui/gallery.html`, `tests/look.rs` |
| 2–6 | **D121** — a meeting's page | lina | the page's part of `window.js`, `window.css`'s layout |
| 2–6 | **D126** — the first run, the example meeting, the default « rédiger » | ines | the first run's part of `window.js`, `settings.rs`, the clip under `ui/` |
| 2–5 | **D122** then **D123** — the engine card wired in Settings, the first run and « Refaire »; Settings in tabs | sam | Settings' part of `window.js`, `src/main.rs`'s offer of engines |
| 5–6 | **D125** — the compact bar, its engine choice gone with D122 | sam | the bar's part of `window.js` |
| 2–4 | **D124** — `docs/voice.md`, `src/words.rs`, `tests/words.rs` | marc | `words.rs`, `voice.md`, `tests/words.rs` |
| 4–6 | **D129** — `summarising/v1` expanded, the summary module writing a format it is given | marc | `contracts/summarising/`, `modules/summary/` |
| 6–7 | **D130**, **D131** (after D121), **D132** (before « Partager »'s choice), **D127**, **D128** — only if the time remains, in that order | the first stream done | `window.js`'s search, a palette file, Settings' formats in a file of its own |

New code of a screen goes in a file of its own under `ui/` where it can — the first run's, the palette's —, to
keep the streams off each other's lines in `window.js`. The verifiers rotate: no one verifies their own stream,
and a verifier signs the screen of a stream they do not touch that day.

**The critical path**: D120's tokens and components (two days) → D121, the largest screen (three to four days)
→ its attest and merge, serial on the shell → the closure on day 7. A second path: D122 → D123 → D125 for sam,
who holds three screens. **The risk of the week**: the shell's attests, serial on one machine, five screens
asking in the last two days; each is attested as soon as its sheet is signed. D130 waits on D129's merge. D120 slipping a day takes it from every
stream; its first pull request — the tokens alone, no visible change — merges first so that the others start.
The shell's attests run one at a time on the machine: each pull request is attested as soon as it is signed,
never batched at the end.

**The backlog of the second pass** (`screens-and-delight.md` §7, 24 items): its P1 items are the criteria
below; P2 and P3 are in *Later*, D127 and D128 aside.

## Deliverables

### D108

Carried over from cycle 11, where its closure deferred it (2026-11-26). It entered this cycle on the decider's
word of 2026-11-26, because D121 offers « Exporter en PDF » and needs the program that writes it; it fits what is
left of the appetite, the end date unchanged. Its criteria are cycle 11's, as they were. Finished in #1212 (the
library), #1279 (the program), #1283 (the module active) and #1284 (the site no longer consumes `exporting/v1`).

### D120

The source is `design-system.md` §3 to §6, amended by PDR-0008 — red is also the destructive action's, with a
confirmation —, and the component list of `screens-and-delight.md` §3: the 15 looks of button become one
button's variants; inline notes become the toast; the error lines become the banner, one slot per card and one
per page; the radio cards become the option card; the inline trash card becomes the dialog; plus the engine
card (D122's), the progress (two segments with an estimate and « Annuler »), and the empty state. The values —
type scale, 4 px grid, radii, elevations — are *(framer, to confirm)* in D120's first pull request with the
gallery's shots. The pairs of the two voices — blue with teal in the light theme, blue with golden amber in the dark one — are not checked colour-blind-safe at a primary source: D120's
first pull request checks it with a simulator of the three deficiencies and keeps the shots.

Order: (1) `tokens.css`, the old names kept as aliases — no visible change, the shots identical; (2) the
button, the banner, the toast, the dialog, the option card, the progress; (3) the gallery and the export.


**Claude Design**: `scripts/design-export` writes the folder; publishing it as the « Design System » artifact
is a gesture (*What needs a person*). The code stays the source; the artifact is never edited.

### D121

`ux-ia.md` §3, `screens-and-delight.md` §2 B (record, then summary, then share: three clicks) and §5 (density):
the default view is what one acts on, the rest one click away. The export is `exporting/v1`'s, which the shell
consumes already (D109): no contract changes. « Ajouter un canal » opens the same form as Settings, in a sheet.
The send's notice says what leaves; « l'audio reste ici » is no longer said (the decider, on the mock-up,
2026-11-26).

*P2, after D132*: in « Partager », the user chooses what is shared — the title, the summary, the actions, the key
points, the dates —, sees a preview, and the last choice is remembered per channel. Never a link to the
transcript: a local path tells a recipient nothing, and PDR-0007 sends never the transcript (the coordinator,
2026-11-26).


### D122

`ux-ia.md` §2, *one model, two jobs*: transcribing turns the sound into text, writing turns the text into a
summary, each done by a **moteur** (PDR-0008), on this computer or online. « Auto » follows Granola, whose help
tells its users to leave it on
([Granola](https://docs.granola.ai/help-center/getting-more-from-your-notes/understanding-model-selection-in-granola-chat)).


### D123

`ux-ia.md` §2, its five tabs; `screens-and-delight.md` §5.4, three depths — the tab, « Avancé », the developer
mode (D29). D123's first pull request lists every setting of today with its tab.


### D124

`messages.md` throughout, and `ux-ia.md` §4. Each screen's pull request rewrites its own words; D124 holds
the voice guide, the tests across them, and the three contradictions, and closes once every surface's text
passes. Where a message should become UI (`messages.md` §6) — a badge, a progress, a lock pill —, the screen's
deliverable builds it.


### D125

`design-system.md` §4, *Compact bar*; `screens-and-delight.md` §5.7: a recording offers no engine and no
language.

The context's placeholder was changed on 2026-11-29, on the decider's word relayed by the coordinator. The
decider turned down the two questions and asked for a placeholder in nouns that says what to type: the call's
topic, and who takes part. Of the five phrases measured at the bar's 440 px, the coordinator chose
« Sujet de l'appel, participants », which leaves 35 px in its field, and « Call topic, attendees » in English,
which leaves 83 px.

### D126

`screens-and-delight.md` §2 A and fact 2: today's first run ends on an empty list, and the first meeting is
transcribed but not summarised. The example meeting follows Granola's demo note and Fathom's test call
(`benchmark.md` §1). Its clip is invented for Kitokey — two voices, French and English — with nothing of a real
meeting.

**À décider (the decider, by an ADR)**: how the summary is written on this computer without installing Ollama
by hand — (a) Kitokey bundles or installs the engine's runtime, llama.cpp embedded or Ollama managed by Kitokey
(MacWhisper's and LM Studio's convention); (b) the first run says plainly that the private summary needs Ollama
and about 5 Go, and offers the online path for the first try. Until the decider chooses, D126's first screen
says (b)'s sentence for the private path; nothing of (a) is built in this cycle without the ADR accepted.

### D127

`screens-and-delight.md` §2 C and fact 1: the search finds titles only, and untitled meetings are named by
their date, so it finds dates. The title from the summary is #1240's, moved here: it is what makes the list
readable.

**Criterion 2, measured on 2026-12-05** at #1422's head 821180d7. Budget: D105's 100 ms for a response (cycle 11,
as amended on 2026-11-20). Machine: AMD Ryzen AI 7 PRO 350, 16 threads, 24 GB, Linux 7.3, WebKitGTK 2.54.2. Set:
500 meetings of an hour each, made for the measure by `modules/shell/scripts/meetings_made.py` (seed 127; valid
against `session-audio/v2`, #1421), no real meeting, every line one the shell reads: « devis » in three
transcripts, « budget » in every summary, « zzqx » nowhere. Figures in ms, medians.

| Method | Measured where | First search | A search after it |
|---|---|---|---|
| Kept: each summary and transcript read once, folded, read again only once its file changes (`search::Corpus`) | `tests/search_speed.rs`, release build, the machine's slot | 455 (every file read) | 33 (« devis » 34.8, « budget » 32.5, « zzqx » 32.1) |
| **Kept, answered in parts, the list hidden whole** | the release build in a session of its own, by D105's method (#1034): in the page, from the words typed to the status, the first passage and the search complete, each plus one frame; 5 runs | status 33, first passage **100** (runs 89–117), complete 105 | « budget » passage 96 (complete 102), « zzqx » complete 89, « devis » passage 73 (82) |

- **Chosen: the kept passages, answered in parts.** A search reads for 50 ms at most, newest meetings first, every
  title in its first answer; the window draws each answer as it comes, says « Recherche… » until the search is
  complete, and asks again. The texts are read ahead from the first list drawn.
- **Held at the limit, cold:** the first passage cold is 100 ms in the median, the budget itself, two runs of five
  above it (114, 117). Warm, 73 to 96 ms. The page's thread stalls 50 ms in the median of the cold runs, 65 at most.
- **The cost: memory.** Holding the passages takes 122 MB more for 500 hours (5 MB resident before the first
  search, 127 MB after): each line kept as written and folded.
- **The cold case was first not the search.** The window's search hid the list's 500 rows one by one: 1.9 s in
  WebKitGTK, and 2.1 s to show them again (measured in the page). The list is now hidden in one write; its rows are
  filtered one by one only when the shell does not answer. The same cost elsewhere in the window: #1419.
- Figures first measured on 2026-12-01 (77 ms cold) used a set that left two lines in three unread by the shell;
  they were too low and are not kept. The generator's test now demands each line read.
- The probe that measured the app (`speed_search.py`, on #1034's harness) is in D127's pull request, as its method;
  it is not merged.

### D128

`screens-and-delight.md` §4, *Shortcuts* and *Command palette*. The global shortcut, which the desktop grants, stays as it is.

### D131

Entered on 2026-11-26, after the cycle's acceptance, on the decider's word relayed by the coordinator: each
speaker of the transcript, named by line and everywhere — #1230's S2, its contract step merged (#1251). P2, after
D121. Telling the voices apart (S3, S4) waits on the spike: *Later*.

### D132

Entered on 2026-11-26 with D131, on the coordinator's arbitration of the decider's mock-up feedback: what
« Partager » sends, chosen by the user, needs `posting/v1` to take it — its expand step, in `send`, before
D121's choice in the shell. P2.

### D133

**Dropped on 2026-11-29**, never built: on the decider's word, relayed by the coordinator, macOS is sold through the
Mac App Store ([ADR-0022](../../adr/0022-macos-sold-through-the-mac-app-store.md)), where « They may not present a
license screen at launch, require license keys, or implement their own copy protection » (App Review Guidelines 2.4.5
(vi), read 2026-11-29). Its trial is Apple's in-app purchase ([PDR-0010](../../pdr/0010-on-macos-a-14-day-trial-through-the-mac-app-store.md)),
built in cycle 13. What follows is the section as it entered.

Entered on 2026-11-29, on the decider's word relayed by the coordinator: macOS and Windows are what pays; both are framed
and advanced from now on. [ADR-0017](../../adr/0017-macos-sold-through-a-merchant-of-record-a-signed-key-checked-offline-tauri-s-updater.md)
(accepted 2026-11-20) decides the key's format and its offline check. Its merchant, FastSpring, is reopened for study since
2026-11-21, which does not touch the key: « The key is ours, whatever the merchant ». The batch tool that signs keys
offline lives in `shell/scripts/`, beside the check that reads them, since the tests need it; ADR-0017 names `install`
for it, and one module per deliverable keeps it in `shell`. `minisign-verify` is already the shell's (ADR-0010): the
author reuses it if it reads a raw Ed25519 signature, else a new dependency goes through `security.md`, which applies
here in any case — a key, and a check that must refuse. Out: the merchant, its purchase page, « Acheter » on macOS
(cycle 13, once the merchant is settled).

### D134

**Criteria rewritten on 2026-11-29**, on the decider's word relayed by the coordinator: the Mac App Store, not a
Developer ID download ([ADR-0022](../../adr/0022-macos-sold-through-the-mac-app-store.md)). The Mac App Store spike
(2026-11-29, ADR-0022's prior art) recorded the system's sound and the microphone inside the sandbox; its entitlements
are the first criterion's. Notarisation and `spctl` leave the criteria: the Mac App Store signs and checks what it
sells. Whether the helper programs need `com.apple.security.inherit` is the author's first question (its Apple page did
not load on 2026-11-29). Its author unchanged: sam. What follows is the section as it entered.

Entered on 2026-11-29, on the same word. The app is assembled by `install/mac/build.sh`, which signs ad hoc today
(`codesign --force --sign -`), not by Tauri's bundler: Tauri's `APPLE_CERTIFICATE` and `APPLE_SIGNING_IDENTITY` are its
bundler's ([Tauri, macOS signing](https://v2.tauri.app/distribute/sign/macos/), updated 2026-05-17); here the same secrets
feed `codesign` and `xcrun notarytool` directly, the author to confirm. « Notarization is required when using a
Developer ID Application certificate » (same page). A self-signed certificate proves the chain — the keychain, the
identity, the hardened runtime, the verification —, but Gatekeeper refuses it: `spctl` is criterion 3's alone. A
runner without a screen cannot show macOS's request for the microphone: criterion 2 reads the entitlements and the
process alive, and the request itself is a person's gesture. Not verified on 2026-11-29: Apple's notarisation pages
served their titles only; the entitlements' names under the hardened runtime are the author's to read on Apple's page.
Its author: sam, after D122b-1 (the coordinator, 2026-11-29).

### D102

Re-entered on 2026-11-29, on the same word, under its id and with its three criteria (deferred at cycle 11's early
closure, 2026-11-26). Read on 2026-11-29: the kit already runs at every run of `windows-app.yml`, and `certify.ps1`
fails the run on a required test not passed and on a kit that did not run; `install/windows/certification.md` records
« PASS overall, 24 tests, 1 failed », the one optional. What criterion 3 still lacks: the package's size, recorded with
its commit in a file of the repository. Criteria 1 and 2 wait on the Partner Center account, its validation in progress
with a support ticket open (the coordinator, 2026-11-29): if it is not given by 2026-12-03, D102 is deferred again at
the closure, its criterion 3 merged, and cycle 13 carries it under the same id.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| The cycle | The decider | Read this file and PDR-0008 from their pull request; approve it, or say what changes |
| D126 | The decider | Read the ADR « a private summary without installing Ollama by hand » from its pull request; say (a) or (b), or what changes |
| D120 | The decider | Done on 2026-11-27: the gallery approved (#1298) |
| D120 | An agent | Once D120 is merged: publish `design-system/` as the « Design System » artifact, updated in place at each release, its commit in its README |
| D120, D121, D123, D126 | An agent | Neither the pull request's author nor its verifier: compare its tokens value by value in both themes, its components and its before and after shots with the accepted v5 mock-up; validate when each difference is an accessibility fix held by a test or a part the pull request names as later, else bring it to the coordinator. The decider delegated this on 2026-11-27 |
| D126 | The decider | On the package an agent built, run the first run from a new account: say how long it took to the first summary, on the example |
| D134 | The decider | Done on 2026-11-29: the Apple Developer Program account created, Apple's validation awaited. Once validated, in App Store Connect: the Paid Apps agreement (*Business* → *Agreements* → the *Paid Apps* row → *View and Agree to Terms*, Account Holder; read 2026-11-29 through a summary of [Apple's page](https://developer.apple.com/help/app-store-connect/manage-agreements/sign-and-update-agreements)), the app's record with its bundle identifier, the distribution certificates and an API key for CI, each path read on Apple's page before it is sent; secrets in the repository's CI secrets, never in the tree |
| D134 | The decider | On the TestFlight build, on a Mac: open Kitokey, start a recording, and say whether macOS asked for the microphone and the system's sound with Kitokey's words, and whether the recording holds both — once with headphones on, once on the speakers, as the spike was run |
| D102 | The decider | Once Partner Center validates the account (« Manual reviews typically take 2–5 business days », [Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), read 2026-11-29): *Apps and games* → *New product* → *MSIX or PWA app* → the name → *Check availability* → *Reserve product name* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/reserve-your-apps-name)); then the app → *Product management* → *Product identity*: send the coordinator `Package/Identity/Name`, `Package/Identity/Publisher` and `Package/Properties/PublisherDisplayName` ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/view-app-identity-details)); then *Pricing and availability*: 69 € (PDR-0009), *Free trial* → *Unlimited* ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/price-and-availability)) |

## Out of scope

- New features beyond these: importing a file, Outlook, speaker names by passage — *Later*.
- The site: it follows the app's tokens once D120 is merged, in a cycle of its own.
- Any brand beyond `ui/brands/BRANDS.md` (#1238).

## Later

- **Importing an audio or video file**, « Nouveau ▾ » and a file dropped on the window — `benchmark.md` §5, backlog item 23.
- **Outlook** in « Agenda » — cycle 11's D115 made its link; its trial waits on a colleague.
- **Voices told apart** — #1230's S3 and S4, waiting on the spike; S2, naming by line, is D131 (P2).
- **Quiet sounds**, opt-in, for starting, stopping and ready — backlog item 22 (P3).
- **The P2 items of the backlog** (`screens-and-delight.md` §7): the empty states' illustrations and the micro-interactions (3, 4); empty sections of a summary hidden and the speaker said only when it changes (8) — #1234's « Rien de noté » stays until then —; the first summary's celebration (9); an estimate from the first meeting (11); the trial in the sidebar and « Acheter » when over (13); no button label over 28 characters (16).
- « Dates mentionnées »'s count following the panel's day (marc, #1249).
- No aurora and no abstract shape (the decider, on the mock-up, 2026-11-26): an empty state is illustrated by a sober composition drawn from Kitokey's own UI, or not at all.

## Open questions

**Blocking:** none — the appetite is one week (the decider, 2026-11-26).

**À décider (by an ADR, before D126 builds the private path):**

- A private summary without installing Ollama by hand: (a) bundled or managed by Kitokey, or (b) said plainly (D126).

**Not blocking:**

- What « Auto » picks when no engine is ready on the computer (D122): the first run's answer, or nothing until one is ready?
- The five tabs of Settings (D123): kept as the audit names them, or fewer?
- The site's display face (Bricolage Grotesque, OFL) for titles in the app (D120): yes or no?
- A settings file of today that says « Transcrire » (D126): kept as the user's choice — the assumption here —, or moved to « rédiger »?

## Closure

**Closed at the circuit breaker, 2026-12-04**, the day after its end, on the decider's word that day, given to the
coordinator: ship what is delivered, carry D121, D127, D128 and D131 to cycle 13 to be finished first, defer the rest.
Outcome **shipped**. Closed by the coordinator; the accepted states come from the records (`nstack deliver --write-states`);
six empty start branches removed by `nstack plan --prune`.

**Delivered and accepted (6 of 16)** — from their records:

| | Deliverable | Its pull requests |
|---|---|---|
| D108 | A meeting's summary and transcript become a file to edit, a PDF or subtitles | #1212, #1279, #1283, #1284 |
| D122 | One engine card, the same in the first run, in Settings and in « Refaire », « Auto » by default | #1278, #1288, #1395 |
| D125 | The compact bar simplified | #1299, #1308, #1315, #1383 |
| D126 | A newcomer reaches their first summary in three screens, and an example meeting to try | #1276, #1287, #1297, #1307, #1325, #1372 |
| D129 | The summary written in a format the user made: `summarising/v1` expanded | #1309, #1321 |
| D132 | `send` sends the parts of a summary the user chose: `posting/v1` expanded | #1303, #1322 |

**Carried to cycle 13 under their ids (4)**, on the decider's word of 2026-12-04, finished first there — and D102 and
D134, which cycle 13's own criteria name:

| | Where it stands | What is left |
|---|---|---|
| D121 | Page parts merged (#1301 to #1394) | 4b-2: the player and 420 px (#1424), one banner (#1425), « voir une version » |
| D127 | Search by what was said merged (#1400, #1401) | Speed on 500 meetings (#1421, #1422), the title from the summary (#1418) |
| D128 | The palette merged (#1317, #1390) | The meetings found by what was said (#1414) |
| D131 | Not merged | Who spoke on each line (#1411, #1406, then D131 b) |
| D102 | Package work merged in cycle 11 | Partner Center's identity, the decider's |
| D134 | Not built | Apple's validation of the account, the decider's |

**Deferred (4)**, each with its reason in the front matter: D120 (the value test, parked), D123 (b, in #1397),
D124 (« — », parked), D130 (the formats' screen). D133 was dropped on 2026-11-29.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: ADR-0019 (kitokey.com opened), read: met — the line under its success criterion, in this pull request.

**Documents brought current:** the design system's gallery and tokens (D120, #1298, #1329); the cycle 13 file, started
by this pull request.
