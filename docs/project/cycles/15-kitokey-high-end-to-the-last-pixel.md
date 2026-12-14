---
goal: "Kitokey looks and behaves like a market leader's product on every screen it shows: the design audit's carried deviations are closed, the recording bar belongs to the design system, a download is shown where it is pressed, the text size and the keyboard hold across restarts and contrasts, and the Store listing shows the finished product; no function lost"
status: closed            # accepted on 2026-12-12 during cycle 14; started by cycle 14's early closure, 2026-12-13 (C5); closed early on 2026-12-14
appetite_days: 7          # the decider, 2026-12-12, relayed by the coordinator: 7 days, 14 deliverables in four lots toward 800 lines and D180
start: 2026-12-13         # cycle 14's early closure
end: 2026-12-20           # start + appetite: the circuit breaker, where the cycle is re-planned
accepted_on: 2026-12-12   # the decider's word in the coordinator's session (appetite, D177 to v5, D180 kept); their approval of this pull request is the gesture
outcome: completed        # closed early, 2026-12-14, 6 days before its end: its 15 deliverables accepted from their records
ended_on: 2026-12-14
deliverables:
  - id: D167
    title: "The recording bar is in the design system: a « RecordingBar » pattern page in the export, drawn from the bar's real rules and compared by CI"
    module: shell
    state: accepted
    acceptance:
      - "Given `scripts/design-export.py`, when it runs, then `modules/shell/design-system/` holds a `RecordingBar` pattern page (row 44 px, controls 28 px, microphone list, toast and check panel in the bar) whose preview is built from `window.css`'s bar rules, not copied; held by the shell's tests comparing the export file by file, red when one bar rule changes without the export being made again"
      - "Given the pattern page, when it is read, then its README states the bar's states (idle, recording, paused, check panel open, error) each with the token it uses and no raw value; held by `tests/design_export.rs` (a raw-value scan of the page)"
  - id: D168
    title: "The bar's controls are compact and whole: a small button size for the check panel's two buttons, no wrap, and the context field named on screen"
    module: shell
    state: accepted
    acceptance:
      - "Given the recording bar with the check panel open, when it is drawn at 420, 1100 and 1920 px, in both languages and themes, then the check panel's two buttons are on one line (their box tops within 1 px) and each is 28 px high; held by the e2e (boxes measured) and the `d168-check-panel` shot"
      - "Given the recording bar's context field, when it is read by the accessibility tree and drawn, then it has a visible label or a placeholder naming it and an accessible name; held by the e2e and axe-core with no violation"
  - id: D169
    title: "Every field and every choice card draws the same focus ring as a button"
    module: shell
    state: accepted
    acceptance:
      - "Given a select, a check box, a text area, the context field, a radio card and a kind tile, when each takes the keyboard focus, then its ring is `--ring-width` in `--color-accent`, as every button's, and no rule of `window.css` still draws a 3 px ring; held by the RINGS sweep of `tests/look.rs` extended to fields and cards, red on main today"
      - "Given the same controls, when they are drawn focused at 1100 px in both themes, then no ring is cut by its container and none reaches a neighbour; held by the e2e box check of D157"
  - id: D170
    title: "Dark cards sit on their own surface, and a disabled control looks and acts disabled"
    module: shell
    state: accepted
    acceptance:
      - "Given any `.card` in the dark theme, when it is drawn, then its ground is `--color-surface` laid on `--color-canvas`, never darker than its parent, and its border (`--line`) reaches at least 1.2:1 against the page, as libadwaita and Apple draw a raised card in the dark; no new token; held by `tests/look.rs` (computed colours of every `.card` on each screen) and the dark shots (amended 2026-12-13 by the coordinator: no token of the palette gives two grounds 1.2:1 apart, so the edge carries the separation; the decider's approval of this change is the gesture)"
      - "Given a control with `aria-disabled=true` or `disabled`, when the pointer is over it, then the cursor is `not-allowed`, and a disabled check action is drawn with reduced opacity and a solid border, not a dashed one; held by the e2e (computed styles read)"
  - id: D171
    title: "The empty pane's example action says it is an action: a secondary button, not a grey ghost"
    module: shell
    state: accepted
    acceptance:
      - "Given the empty pane (`#empty`, which the first start and an empty list both show; `#welcome` is not touched), when it is drawn in both themes, then « Essayer sur un exemple » (« Try an example ») is a secondary button with a leading glyph, its text in `--color-ink` at a contrast of at least 4.5:1; held by the e2e (computed styles) and axe-core"
      - "Given the empty pane, when Tab is pressed from « Enregistrer », then the example's button is the next stop and Enter starts the example; held by the e2e (amended 2026-12-13 by the coordinator: the welcome and the empty list are one pane, `#empty`; the decider's approval of this change is the gesture)"
  - id: D172
    title: "A meeting's header holds together at a narrow width: the padlock stays with the bar of actions, the privacy pill is an icon button with the system's radius"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting's page at 420 px and at 1100 px, when it is drawn, then the padlock chip and the bar of actions share one line or wrap together, and the padlock is never alone on a line; held by the e2e (box tops compared) and the `d172-header-420` shot"
      - "Given the privacy pill folded below 1400 px, when it is drawn, then it is a `.btn.btn-icon` of 32 px with `--r-sm`, named by its accessible name, and the tooltip of D144 shows it; held by the e2e and the branch `d121-pill-radius`'s red and green shots, now merged"
  - id: D173
    title: "The redo dialog and the versions dialog read as one family: label above its field, section headings in one style, headings smaller than the dialog's title"
    module: shell
    state: accepted
    acceptance:
      - "Given the redo dialog, when it is drawn, then « Format » has its label above its select with the same gap as the other rows, and is styled as the section heading « Moteur de rédaction » is; held by the e2e (boxes measured) and the `cz-redo-formats` shot"
      - "Given « Versions » then « Voir » on a meeting with a kept version, when the dialog opens, then every heading of the shown minutes is smaller than the dialog's title and has space above it; held by the e2e (computed font sizes and margins)"
  - id: D174
    title: "A download is shown where it is pressed: the button becomes its own progress in place, and the size is a caption, not part of the label"
    module: shell
    state: accepted
    acceptance:
      - "Given a transcription or writing model not yet on the machine, when its button is pressed, then the same button turns into a determinate progress (a bar and a percentage) without its box moving by more than 1 px, and returns to its verb when the fetch ends, is interrupted or fails (no « Annuler » is added); held by the e2e with a throttled fetch (the button's box read each second) and axe-core (a `progressbar` role with its value) (amended 2026-12-13 by the coordinator: « cancelled » meant a fetch interrupted or failed, the product has no cancel; the decider's approval of this change is the gesture)"
      - "Given the buttons that fetch a model, when they are drawn, then each label is a short verb (« Préparer la transcription ») and the size is a caption beside it (« 300 Mo, une seule fois »), never in the label; held by `tests/words.rs` (no digit followed by a unit in a button label) and the e2e"
  - id: D175
    title: "The text size is kept: the window opens at the zoom the person left it at, and starts at GNOME's text scale on Linux"
    module: shell
    state: accepted
    acceptance:
      - "Given the window zoomed by Ctrl + twice then closed, when it is opened again, then `innerWidth` is the same as before closing (± 2) and Ctrl 0 returns it to the unzoomed width; held by the e2e (two launches with one profile)"
      - "Given GNOME's `text-scaling-factor` set to 1.25 and no zoom kept, when the window opens, then the page is drawn at 1.25: `innerWidth` is the unscaled width divided by 1.25 (± 1 %), and Ctrl 0 returns it to GNOME's scale; held by the shell's e2e in its private headless GNOME; macOS and Windows keep the system's behaviour, said in the module's `AGENTS.md` (amended 2026-12-13 by the coordinator: the shell's CSS is in px and a webview's zoom leaves the root font size at 16 px, so the scale is read in `innerWidth`; the decider's approval of this change is the gesture)"
  - id: D176
    title: "The Store listing shows the finished product: shots made again with a recording a minute in, the grouped search results, the Settings hint whole, and the Kitokey mark on proposed titles"
    module: shell
    state: accepted
    acceptance:
      - "Given the Store shot generator, when it runs, then shot 2 shows a recording of at least one minute with moving level meters, shot 3 shows the grouped search results, and shot 4 shows the Auto hint with at least 8 px between its last line and the frame's bottom edge; held by the generator's assertions (the shot's seed and the measured gap) and the shots committed with their date"
      - "Given the shots in French and English, when they are compared with the screens after D144, D145, D155 and this cycle's lots, then none shows a retired control or a technical word; held by `tests/words.rs` run on the shots' texts and a side-by-side comparison written in the pull request"
  - id: D177
    title: "More screens drawn from the tokens: the 13 tokens that still differ from the accepted v5 take v5's values, and the meeting page and the bar join the ratchet"
    module: shell
    state: accepted
    acceptance:
      - "Given `scripts/design-align.py`, when it runs, then it reports none of the 13 token differences (`--text-tertiary`, `--mark`, `--sp-10`, `--sp-14` and the others it lists), each brought to v5's value (the decider, 2026-12-12: the code follows v5), except `--text-tertiary`, which keeps `#5F6777` because v5's `#6B7385` reads 4.24:1 to 4.44:1 on the canvas, sunken and tint grounds, under WCAG 1.4.3's 4.5:1 that `tests/look.rs` holds, and the script names that exception with its reason; held by the script's own test, red on main today (amended 2026-12-13 by the coordinator: accessibility comes before the mock-up; the decider's approval of this change is the gesture)"
      - "Given the raw-value test of D148, when it runs, then the meeting page's and the recording bar's rules of `window.css` are in its list of migrated screens and no raw font size, radius or hex remains in them; held by the shell's tests"
  - id: D178
    title: "The keyboard probe covers every menu: « Refaire ▾ », « Partager ▾ », « ⋯ » and Settings' tabs answer arrows, Home, End and Escape"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting's page, when « Partager ▾ » and « ⋯ » are opened by Enter, then the arrows move through their items, Home and End reach the first and the last, Escape closes the menu and the focus returns to the button (WAI-ARIA menu button pattern); « Refaire… » opens a dialog, which Escape closes with the focus back on its button; no menu is added; held by the e2e (`document.activeElement` read at each key) (amended 2026-12-13 by the coordinator: « Refaire » is a dialog in the product, not a menu; the decider's approval of this change is the gesture)"
      - "Given Settings, when the focus is on a tab and the arrows are pressed, then the next tab takes the focus and shows its panel, as the WAI-ARIA tabs pattern says, and Tab leaves the tab list for the panel; held by the e2e and axe-core"
  - id: D179
    title: "Contrasts are computed, not trusted: every text and control colour pair of both themes is measured and the result kept in `look.rs`; forced colours keep the controls visible"
    module: shell
    state: accepted
    acceptance:
      - "Given both themes, when `tests/look.rs` runs, then it computes the contrast of each pair of text and background tokens the screens use, fails below 4.5:1 for text and 3:1 for a control's border or glyph (WCAG 2.2 SC 1.4.3 and 1.4.11), and records each ratio; held by `tests/look.rs`, with the pairs axe-core leaves « to a person » now listed"
      - "Given `window.css`, when `tests/look.rs` reads it, then under `@media (forced-colors: active)` every button, field and tab has a border in a system colour (`ButtonBorder`, `CanvasText`), and every focus ring drawn by `box-shadow` (which forced colours drop) is also drawn by an `outline` in `Highlight`; held by `tests/look.rs`, red on main today; Windows' contrast themes (WebView2) are where it shows, a person checks them (amended 2026-12-13 by the coordinator: WebKitGTK cannot emulate `forced-colors` through WebDriver, so the e2e oracle is not executable; the decider's approval of this change is the gesture)"
  - id: D102
    title: "The package for the Microsoft Store carries Kitokey's real identity, updates and licenses through the Store, and passes Microsoft's certification kit"
    module: install
    state: accepted          # back from cycle 13 (deferred) on 2026-12-13: Partner Center's account validated, Kitokey reserved, its identity given by the decider
    acceptance:
      - "Given the identity Partner Center shows once the name is reserved, when CI builds the MSIX, then its `Identity` and `PublisherDisplayName` are Partner Center's, read from `identity.json` with no placeholder left — the build fails on one —, and the package installs, upgrades and is removed in CI as D54 already proves with the test certificate; held by CI's Windows job"
      - "Given the MSIX build, when it is made, then cycle 07's self-updater is off in it — the Store updates the package —, and its trial is the app's own — PDR-0005's rule, held by D83's counter, the Store's trial set to « Unlimited » in Partner Center and the Store selling the licence (the decider, 2026-11-20: « essai (a) ») —; held by a test of the build, each switch read from the built package"
      - "Given that package, when it is built, then its size is recorded with the commit in a file of the repository, the baseline every later threshold reads; and when the Windows App Certification Kit runs on it in CI, every required test passes, its report kept with the run — half a day first proves the kit runs on CI's runner; a test it cannot run headless is named in the sheet with why, never skipped silently"
  - id: D180
    title: "Ubuntu 24.04 gets Kitokey with updates from the system's updater: a Launchpad PPA whose package installs and upgrades (PDR-0001)"
    module: install
    state: accepted
    acceptance:
      - "Given a clean Ubuntu 24.04 container, when the PPA is added (`add-apt-repository ppa:<owner>/kitokey`) and `apt install kitokey` is run, then the package installs, the app's desktop entry is present and `kitokey --version` prints the released version; held by the install module's container test, one per release"
      - "Given a newer version published to the source, when `apt upgrade` is run, then the installed version becomes the newer one and the user's settings are untouched; held by the same test"
---

# Cycle 15 — Kitokey, high-end to the last pixel

> The framework's words: `.nstack/handbook/glossary.md`.

> Proposed while cycle 14 ran (one accepted cycle at a time, C5); accepted by the decider's word of 2026-12-12 and
> started by cycle 14's early closure, 2026-12-13. `*(framer, to confirm)*` marks what the framer proposes and the
> decider has not confirmed.

## Goal

Cycle 14 made Kitokey plain, keyboard-whole and drawn from its design system. The audits kept noting what was left,
one line at a time, in `design-backlog.md`, because features came first. This cycle spends that list before the stores
look at the product: the recording bar joins the design system (the decider asked on 2026-12-12), the deviations
the independent audit found in cycle 14 (fields' rings, dark cards, disabled controls, the example action, the narrow
header, the dialogs) are closed, a download shows where it is pressed, the text size and the keyboard hold, contrasts are
computed, and the Store shots show the finished product. The decider's bar is a market leader's product design: modern,
visual before text, nothing overlapping or jumping.

It is the first cycle framed for **lots**: each deliverable is small (about 150 to 250 changed lines) and shaped so that
same-module, same-screen deliverables are merged together, one review, one verifier, one sheet with a row per deliverable.
The aim is fewer reviews for the same scope.

## Lots proposed

A lot is up to 4 deliverables of one module merged in one pull request, one review inside the 800-line budget, one
verifier (nstack 0.47.0). The grouping is the coordinator's, toward the 800-line budget on the decider's word (2026-12-12); a lot that grows past it is split.

| Lot | Deliverables | Module | What they share | Expected size |
|---|---|---|---|---|
| L1 | D167, D168, D172, D173 | shell | the recording bar, a meeting's page and its dialogs | 800 lines |
| L2 | D169, D170, D171, D179 | shell | fields, cards, disabled states and the colours they are measured by | 800 lines |
| L3 | D174, D175, D178 | shell | Settings and the first run (models, text size), the keyboard probe | 700 lines |
| L4 | D177, D176 | shell | the tokens settled, then the Store shots of the result | 800 lines |
| none | D180 | install | apt packaging | 400 lines |

Each lot is sized toward the 800-line review budget, so the cycle needs four reviews in the shell, not seven
(the coordinator, on the decider's word of 2026-12-12). A lot that grows past the budget drops its last deliverable
into a pull request of its own; a red deliverable is taken out of its lot.

Order: L1, L2 and L3 in parallel (D167 needs D148's export, merged in cycle 14; L1 and L2 both touch `window.css`:
L2 takes the default branch in after L1 merges), L4 last (D177 touches many rules, and D176's shots show everything
before it).

## Deliverables

One section per deliverable; the criteria are in the front matter.

### D167

Takes the backlog line of 2026-12-12: a pattern page beside the components, as Polaris, Primer and Fluent do
(components plus patterns). Needs D148 (merged in cycle 14). Lot L1.

### D168

From the backlog: the audit's V1 (the check panel's buttons wrapped, +40 px in the bar), the market's compact controls
(Apple's small control size, Fluent 2, Primer small), and the context field with an aria-label only (#774). Lot L1.

### D169

Cycle 14's D155 left the fields' 3 px ring and the choice cards' contours (backlog, 2026-12-07 and 2026-12-08). Lot L2.

### D170

The audit's V3 (dark `.card` ground, 1.08:1 against its parent), V4 (dashed disabled check actions) and V5 (the cursor of
`[aria-disabled]`), which D155's 3/3 left out. Lot L2. D161 and D159 may move a few card rules: take the default branch
in before starting.

### D171

The audit's V2 (the welcome's ghosts, soft grey where v5 has ink) and the market note: an ink ghost has no signifier
(Linear, Notion empty states). Lot L2.

### D172

Two backlog lines: the padlock alone on a line at 420 px (2026-12-04) and the folded privacy pill (2026-11-30, branch
`d121-pill-radius`, red 4a791c32, green a575155b). Lot L1.

### D173

Backlog: the redo dialog's « Format » row (two lines, 2026-11-30) and the versions dialog's headings (2026-12-06). Lot L1.

### D174

The audit's market note (2026-12-08): sizes beside the verb, not in the label; a download button becomes its own
determinate progress in place (App Store, Arc). Builds on D165 (b), which measures a model's fetch in its button. Lot L3.

### D175

From cycle 14's *Later*: follow GNOME's text size at start, and keep a zoom across restarts. Lot L3.

### D176

The Store shots of cycle 13's D137 and the backlog lines on shots 2, 3 and 4. The submission itself waits on Apple and
Partner Center (Risks). Lot L4, after D177.

### D177

Backlog: the 13 token differences against v5, and D148's ratchet extended to the meeting page and the bar. Lot L4, first,
because it touches many rules of `window.css`: after L1 to L3 merge.

### D178

From cycle 14's *Later*: the second keyboard probe (audit §8). Lot L3.

### D179

From cycle 14's *Later* and *Out of scope*: F9's contrasts computed and recorded in `look.rs`, and `forced-colors`
(GNOME high contrast). Lot L2.

### D102

Cycle 11's, deferred at cycle 13's closure until Partner Center validated the account; it came back on 2026-12-13,
the account validated and « Kitokey » reserved: `Package/Identity/Name` `40078c12c.Kitokey`, `Package/Identity/Publisher`
`CN=C4E2D8B9-11A5-4F3E-8EB5-F9B7EEB48430`, `PublisherDisplayName` `c12c` (the publisher's display name may change later in
Partner Center: `identity.json` follows it in one line). Its branch is #1084. The submission stays the decider's gesture.

### D180

From cycle 13's *Later*, kept by the decider on 2026-12-12. PDR-0001 settles the channel: Ubuntu through a PPA, Debian
as soon as a channel exists, so Debian 13 is not in this deliverable. Launchpad builds and signs the package from a
source upload signed by a key registered to the PPA's account: the account and the key are the decider's (below), CI
uploads with the key kept as a secret, as Copr's token is.

## Risks and dated dependencies

None of these is a deliverable; the cycle does not wait for them.

| Dependency | Who | What it blocks | Date |
|---|---|---|---|
| Apple's validation of the developer account (created 2026-11-29) | Apple | D134, D139, D140 (cycle 13, deferred under their own ids) | none given; reframe them under their ids once given |
| Partner Center's validation of the account | Microsoft | D102 (back in this cycle: validated 2026-12-13) | « 2 to 5 business days » ([Microsoft](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account), read 2026-11-29) |
| App Review's reading of rule 2.4.5 iv (models downloaded after installation) | Apple | the first Mac submission | known at D140's first review |
| Cycle 14 not closed when this cycle is accepted | the team | L1 to L3 rebase on D144, D149, D159, D161 to D164 | settled: cycle 14 closed on 2026-12-13, its 23 deliverables merged |

Merge conflicts are the main risk of this cycle: five lots touch `window.css`. The coordinator orders them one at a time
(`coordination.md`) and the first lot of each author takes the default branch in.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D168 | a person with Orca | focus the recording bar's context field: Orca says its name |
| D174 | a person | press the download button of a model on a slow connection: the button shows its progress and nothing around it moves |
| D175 | a person with a second monitor at 200 % | zoom with Ctrl +, quit, relaunch: the zoom is where it was left |
| D178 | a person with Orca | open « Partager ▾ » and Settings' tabs by keyboard: Orca reads each item and tab |
| D179 | a person on Windows with a contrast theme on (Settings, Accessibility, Contrast themes) | open a meeting, Settings and the bar, then Tab through them: every control has a border and every focus is ringed |
| D180 | the decider | done (relayed by the coordinator, 2026-12-13): the PPA `napkinstack/kitokey`, owned by the Launchpad team ~napkinstack, its upload key's private part in the organisation's Actions secret `LAUNCHPAD_GPG_KEY`, shared between its projects |
| D176 | the decider | look at the four shots in each language and say which, if any, is not what the listing should show |

## Out of scope

The Store submissions themselves (Apple, Partner Center); a new palette, new illustrations and a dark theme rework; the
launch mark; « Nouveau ▾ » import and drop; Outlook in dates; the celebration screen; the one banner component and slot
of D161's report §4.

## Later

The calling app's mark on a meeting's row, with its privacy question (the app stored with the meeting); a destination's
brand mark on a sent meeting's row; D104 (an e2e that can be trusted) and D105 (speed held by budgets); the Store
deliverables D102, D134, D139 and D140 as soon as the accounts are validated; the launch mark, if a probe measures a
start over 1 s.

## Open questions

**Blocking:** none for the criteria.

**Not blocking:**
1. The appetite: 7 days, the decider's (2026-12-12). At the circuit breaker, cut in this order: D180, D179's
   forced-colors criterion, D175.
2. D180's route: a Launchpad PPA, as PDR-0001 decided (the coordinator, 2026-12-12).
3. D177: the code is brought to v5's tokens (the decider, 2026-12-12).
4. Each lot sized toward 800 lines (the decider, 2026-12-12): if the first lot measures over, its last deliverable
   leaves it for a pull request of its own.

## Closure

**Closed early, 2026-12-14**, 6 days before its end, at the coordinator's request, under the decider's standing
decision of 2026-10-29: dates are estimates, and a cycle whose deliverables are all delivered is closed and the next
one accepted. The decider's approval of this pull request is their word for this closure. Outcome **completed**: every
deliverable is accepted from its records (`nstack deliver --write-states`). Closed by marc.

**Delivered and accepted (15 of 15)**: from their records. Each line says only what the records did not prove. The
person-only rows (Orca, a 200 % monitor, a throttled network, Windows' contrast themes) stay in *What needs a
person* and do not hold this closure, as the decider set for cycle 14's.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D167 | The recording bar in the design system | #1618 | — |
| D168 | The bar's controls compact | #1618 | Orca not heard on the context field (S5); the check panel at the main window's widths measured in French only, English at the bar's 440 px (#1618) |
| D169 | Fields and choice cards ringed as buttons | #1619 | WebKitGTK only (#1619) |
| D170 | Dark cards, disabled controls | #1619 | WebKitGTK only (#1619) |
| D171 | The example action a secondary button | #1619 | — |
| D172 | The padlock and the folded pill at 420 px | #1618 | `flex-wrap: nowrap` acts in no state the e2e draws (mutant m172-wrap equivalent): more buttons than fit at 420 px, e.g. « Agenda », held by no check (#1618) |
| D173 | The redo and versions dialogs | #1618 | — |
| D174 | A download shown where it is pressed | #1597 | No person pressed it on a slow connection (S7); WebKitGTK only (#1597) |
| D175 | The text size kept | #1597 | Not tried on a 200 % monitor (S8); macOS and Windows read no system size; no packaged Flatpak or Snap run through the portal (#1597) |
| D176 | The Store shots of the finished product | #1622 | The upload to Partner Center waits on the accounts (#1622). Its four shots in each language: seen by the decider (below) |
| D177 | More screens drawn from v5's tokens | #1621 | `--text-tertiary` kept at #5F6777 for WCAG 1.4.3, on the decider's choice (a) (#1620); `--mark-edge` amber in the dark theme, a token v5 does not have (#1621) |
| D178 | The keyboard probe covers every menu | #1597 | Orca not heard on « Partager ▾ » or Settings' tabs (S9); axe's `aria-valid-attr-value` on `#share-open` and `#more-open` left to a person, axe's own rule (#1597) |
| D179 | Contrasts computed, forced colours | #1619 | No Windows contrast theme shown (c2h): the rules read by `look.rs`, never drawn; a selected segment or engine card under forced colours left out (#1619) |
| D102 | The Microsoft Store package | #1084 | The certification kit's optional test 88, *Blocked executables*, fails, as `windows/certification.md` reports; the submission is the decider's gesture (#1084) |
| D180 | Ubuntu 24.04 from a PPA | #1615 | Criteria 1 and 2 against the PPA itself run at the first tag; criterion 2 (upgrade) only from the second (#1615) |

**D176's human row**: the decider looked at the shots in both languages, asked on 2026-12-14 that the speakers be
named (#1205, D131, criterion 3) and that every meeting shot show the waveform, then approved #1622 at 096cb6f7 the
same day. That is the answer for its criterion.

**Deferred**: none. **Carried into cycle 16**: nothing; *Later* above is the next framing's.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: none (`nstack plan`, C10). ADR-0020's criterion reads **2026-12-31**, ADR-0022's 2027-01-31.

**Documents brought current:** the design system's READMEs (`modules/shell/design-system/README.md` and its
`project/README.md`), with the RecordingBar pattern page and the Button page (D167, #1618), D169 to D171 and D179
(#1619) and D177 (#1621); the shell's `AGENTS.md` and `docs/voice.md` (#1597); the Store listing and its shots
(`docs/store/listing.md`, `docs/store/shots/`, #1622); the install module's `README.md`, `AGENTS.md`,
`MANIFEST.yaml` and `windows/certification.md` (D102, #1084; D180, #1615). The front page and the module map did not
change: no module was created or moved. Cycle 16's file, started by this pull request.
