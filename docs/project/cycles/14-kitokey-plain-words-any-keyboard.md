---
goal: "Before v1.0.0 is tagged, Kitokey speaks to the person in plain words — no host, port, model id or engine name on its face —, works at any text size and by the keyboard alone, and draws its screens — progress, tabs, buttons, motion — from the design system its code exports, the sync held by a check; no function lost"
status: proposed          # accepted on 2026-12-06 during cycle 13; started by cycle 13's closure (C5)
accepted_on: 2026-12-06   # the decider's acceptance, relayed by the coordinator; their approval of this pull request is the gesture
appetite_days: 10         # the decider, 2026-12-06: 5 days for the UX audit's 9 items, then 5 more for the design audit's (amended the same evening)
start: 2026-12-09         # cycle 13's closure at its end date; moves with the closure
end: 2026-12-19           # start + appetite: the circuit breaker, where the cycle is re-planned
deliverables:
  - id: D144
    title: "The action bar and the sidebar's groups read in sentence case, as the accepted v5 draws them: « Partager », « Agenda », « Refaire », « Plus »"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting's page, when it is drawn at 420, 1100 and 1920 px, in both languages and themes, then each action of the bar has `text-transform: none` and the font size of `--fs-body`, and the sidebar's group titles are in sentence case; held by the e2e (computed styles read) and the `d121-details-1100` shot showing « Partager »"
  - id: D145
    title: "No technical word on Kitokey's face: no host, port, model id or engine name in a button, a state or a card; the source said in a caption, the id behind « Détails »"
    module: shell
    state: ready
    acceptance:
      - "Given every French and English string of `words.rs`, when the shell's tests run, then none matches an address (`\\d+\\.\\d+\\.\\d+\\.\\d+`), a port (`:\\d{2,5}\\b`), a domain (`\\.(co|com|ai)\\b`) or an engine (`ollama`, `qwen`, `whisper`, `mistral`, `ggml`, `gguf`, case ignored), except the keys of an allow-list written in the test — captions (« Depuis huggingface.co, vérifié ») and « Détails » —; held by `tests/words.rs`, red on main today"
      - "Given a meeting with no transcription engine, a meeting with no summary engine (D143's states included), Settings and the first run, when they are drawn, then their buttons, states and engine cards read none of those patterns — an engine card's face says what it does (« Auto, sur cet ordinateur », and the others by role, *framer, to confirm*), its model in « Détails » —; a meeting's header says no file size; held by the e2e reading the text of `d1116`, `d60-6`, Settings › Écoute et rédaction and the first run's choice"
  - id: D146
    title: "The text grows: Ctrl + and Ctrl − zoom the window, Ctrl 0 brings it back, and the layout follows (WCAG 2.2 SC 1.4.4)"
    module: shell
    state: ready
    acceptance:
      - "Given the window at 1100 × 800, when Ctrl + is pressed twice, then the page is zoomed by at least 40 % (`innerWidth` ≤ 790) and the list, a meeting and Settings show no sideways scroll (`scrollWidth` ≤ `innerWidth`) and nothing cut; when Ctrl 0 is pressed, `innerWidth` is 1100 ± 2; held by the e2e. Tauri 2.12.3's `zoom_hotkeys_enabled` documents Ctrl/Cmd + − = in 20 % steps with the `core:webview:allow-set-webview-zoom` permission, and does not document Ctrl 0: the e2e holds Ctrl 0 whatever provides it"
  - id: D147
    title: "The keyboard never loses its place: Escape goes back to the row it came from, « ? » puts the focus in its sheet, Ctrl shortcuts work from a field, the list is one Tab stop"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting opened by Enter on its row, when the focus goes into the page and Escape is pressed, then the focus is on that row, never the `body` element; from Settings, on the ⚙ link; held by the e2e (`document.activeElement` read)"
      - "Given the window, when « ? » is pressed, then the focus is inside `dialog[open]`; when Escape closes it, the focus is back on the element that had it; held by the e2e. Orca announcing the dialog is a person's (*What needs a person*)"
      - "Given the focus in a text field (`#find`, the meeting's search), when Ctrl+, or Ctrl+K is pressed, then Settings or the palette opens; « ? », J and K typed there stay text; held by the e2e"
      - "Given 7 meetings and then 30, when Tab is pressed from `#find` to the meeting's title, then the count of Tabs is the same — one stop for the list, arrows inside (WAI-ARIA APG, roving tabindex) —; held by the e2e"
  - id: D148
    title: "The design system shown in Claude Design is the code's: the export kept in the repository made again and compared by CI, republished after each merge, the screens' raw values counted and ratcheted"
    module: shell
    state: ready
    acceptance:
      - "Given a pull request, when CI runs, then it runs `scripts/design-export.py` and fails if any file under `modules/shell/design-system/` differs from the one committed, naming each file, the export's stamp alone excepted (`lastChange`, the README's commit and date); CI holds no secret and never reaches Claude Design; held by the check, red at the pull request's head with a mutant changing one rule of `ui/components.css` without making the export again, green without it"
      - "Given `ui/window.css`, when the shell's tests run, then #1386's raw-value test lists every raw font size, radius and hex outside `tokens.css` (report mode) and fails on one in a screen already migrated, the migrated screens named in the test; the export's README carries that inventory; held by the shell's tests"
  - id: D149
    title: "Settings › Écoute et rédaction as v5 draws it: one row of engine cards for writing, one choice for listening, « Moteurs »; nothing technical at rest"
    module: shell
    state: ready
    acceptance:
      - "Given Settings › Écoute et rédaction, when it opens at rest, then it shows no `select` element, no model id and no host; the section is « Moteurs »; « Avancé » holds only the own server and its address; choosing, downloading and using an engine works as before (no function lost: each of today's choices reachable); held by the e2e, the tab's text read, and the existing engine scenarios passing"
  - id: D150
    title: "The empty, ready and recording states each have one primary action and no path: « Enregistrer » first, the example a link, « Le compte rendu s'écrira à l'arrêt »"
    module: shell
    state: ready
    acceptance:
      - "Given no meeting, and the first run's ready state, when they are drawn, then `#empty` holds exactly one `.button.primary` (« Enregistrer »), the example is a link, and no folder path is in the main text; given a recording, then its cards say what will come at the stop, not « Pas encore de … »; held by the e2e"
  - id: D151
    title: "The small words agree: the bar's prompt as the page's, a microphone by its name or « Micro par défaut », « Rien » never printed as a section, « Standard », « Réglages »"
    module: shell
    state: ready
    acceptance:
      - "Given the bar, the redo dialog, a summary section whose only text is « Rien », « Aucun », « None » or « Nothing », and Settings, when they are drawn, then the bar's placeholder is the page's sentence, the microphone is its description or « Micro par défaut », that section shows `section_empty`, the format is « Standard » with its label apart from its select, Settings has the title « Réglages » and the tab « Stockage et confidentialité »; held by the e2e and `tests/words.rs`"
  - id: D152
    title: "A meeting's header and text as v5: the title in the display face, the meta about the meeting, dates and times in the text face, a timecode a link that plays from there"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting's page, when it is drawn, then its title is `--font-display` at 24 px, « ✦ Titre proposé » does not wrap at 840 px and more, no rule of `window.css` sets `monospace` except `.keys`, no timecode is written between `[` `]`, and a summary's timecode is a link that cues the player at its time; held by the e2e (computed styles and text read) and the shell's tests"
  - id: D153
    title: "A step that runs on a meeting's page shows as the design system's progress card: padded, no border, a slim track, the step to come said"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting whose transcription runs, when its page is drawn at 1100 px in both themes, then `#making` has the `progress` class, a computed padding of 16 px and no border; each bar is 6 px high on `--color-sunken`, filled with `--color-accent`; « Annuler » is a `.button.ghost`; the task line holds no model id and a caption says the step to come; the header shows no « Transcription… » chip while `#making` shows; held by the e2e (computed styles and text read) and a shot beside the audit's mock §1"
      - "Given `ui/window.css`, when the shell's tests run, then no `.card.making` rule remains; held by `tests/look.rs`"
  - id: D154
    title: "One tab component, the underline, for the meeting's page and for Settings; the segmented control kept for a value among a few"
    module: shell
    state: ready
    acceptance:
      - "Given the meeting page under 1400 px and Settings, when they are drawn in both themes, then each tab list has a 1 px `--color-divider` bottom border and no background, the chosen tab's bottom border is 2 px `--color-accent`, and no tab has a side border; held by the e2e (computed styles read) and `tests/look.rs`, whose pinned tab component (D123) is rewritten to this one"
      - "Given `tokens.css`, when the shell's tests run, then `--color-accent` is at least 3:1 against `--color-canvas`, `--color-surface` and `--color-divider`, light and dark; held by `tests/look.rs` (computed)"
      - "Given either tab list, when the existing APG key scenarios run (arrows, Home, End), then they pass unchanged; held by the e2e"
  - id: D155
    title: "One button family: every button a `.button` with one of primary, secondary, ghost, icon or destructive, one focus ring"
    module: shell
    state: ready
    acceptance:
      - "Given `ui/window.css` and `ui/window.js`, when the shell's tests run, then no rule sets `background`, `font-size`, `border-radius` or `outline` on a button selector outside an allow-list of layout classes written in the test, and `window.js` makes no button with the class `open`, `primary` or `link`; held by `tests/look.rs`"
      - "Given every screen the e2e draws, when a button takes the keyboard focus, then its ring computes to 2 px `--color-accent` with a 2 px offset; the e2e's `.open` selectors are moved to ids or roles first, in the same pull request; held by the e2e"
  - id: D156
    title: "Motion, radii and disclosure from the tokens: one duration and easing scale, the radius scale, one disclosure glyph"
    module: shell
    state: ready
    acceptance:
      - "Given `ui/window.css`, when the shell's tests run, then it holds no duration (`ms`, `s`) or easing literal outside `@keyframes`, every `border-radius` is a `--r-*` token, and every hoverable control has a background transition of `--d-instant`; reduced motion still stops them; held by `tests/look.rs`"
      - "Given Settings and a meeting's details, when they are drawn, then every `details > summary` shows the same disclosure glyph class, Settings' sections are 16 px apart, and the Versions dialog's summary heading is `--fs-title-sm`; held by the e2e (computed styles read)"
---

# Cycle 14 — Kitokey in plain words, at any size, by any keyboard

> The framework's words: `.nstack/handbook/glossary.md`. The decider accepted this cycle on 2026-12-06, during cycle
> 13, through the coordinator; it starts at cycle 13's closure.

## Goal

The decider decided on 2026-12-06 that the v1.0.0 tag (Copr, then the stores) waits until an independent UX/UI audit
is framed and integrated: a fluid, natural UX, everything technical abstracted from the person, no function lost, the
code kept in sync with the design system shown in Claude Design, the code the only truth and the sync an automated
check. The audit (`kitokey-team/audit-2026-12-ux/report.md`, draft 2, main b9600225) found 3 blockers, 7 majors and
4 keyboard findings, and proposed 9 deliverables. This cycle keeps all 9, one deliverable each, in the audit's order.

The same evening the decider amended the cycle: every item of the independent visual design audit
(`kitokey-team/audit-2026-12-design/report.md`, main 9f5f1af, mocks `mocks/mocks-1440.png`) also goes before the
tag, D153 to D156 and the player's criteria added to D121, and the appetite grows by 5 days.

| Audit item (§7) | Deliverable | Findings | Size |
|---|---|---|---|
| 2 | D144 | B2, m1 (groups) | S |
| 1 | D145 | B1, §4, M6 | M |
| 7 | D146 | M7 | S |
| 9 | D147 | K1–K4 | S |
| 3 | D148 | B3, §5 | M |
| 4 | D149 | M1 | M |
| 6 | D150 | M5, m5 | S |
| 8 | D151 | m2–m4, m7 | S |
| 5 | D152 | M2, M3 | M |
| design §6 | D153 | F1 | S |
| design §6 | D154 | F2 | S |
| design §6 | D155 | F3 | M |
| design §6 | D121 (carried) | F4 | +0.5 d |
| design §6 | D156 | F5, F6, F7 (h3) | S |

Order: D144, D145 and D153 first, then D155 (it touches every screen, so before D137's Store shots are made again),
then D146, D147 and D154, then D148, then D149–D152 and D156.

The decider decided on 2026-12-06 that the v1.0.0 tag waits for the whole cycle, D144 to D156. At the circuit breaker
(2026-12-19) the cycle is re-planned: what is not done is carried, and the tag still waits for it.

## Deliverables

### D144
The span of each action's words loses the generic `.label` eyebrow (`window.js:680`, `window.css:128`): a class of its
own, or `.label` scoped to eyebrows. D137's Store shots are made again after D144 and D145 merge.

### D145
Finishes D124's second criterion, deferred at cycle 12's closure. The audit's §4 table is the copy to write; the host
moves to a caption, as `d126-sound` already does. M6 (engine cards named by their model id) is decided here, *framer,
to confirm*: a card says what it does and where (« Auto, sur cet ordinateur »); the model and its size are in
« Détails ». Leaders: Granola, Otter and Fireflies show no engine; MacWhisper shows model names but no host or port
(audit B1, sourced in `audit-2026-11-26/benchmark.md`). Left out: renaming the engines themselves.

### D146
One builder line (`zoom_hotkeys_enabled(true)`) and one capability, as the audit proposes; real page zoom changes
`innerWidth`, so the breakpoints apply. Left out: a « Taille du texte » setting, following GNOME's « Large text »
(`text-scaling-factor`), keeping the zoom across restarts, moving `window.css` to rem.

### D147
Four small fixes in `window.js` (audit K1–K4, lines cited there). Left out: a focus manager, a grid role.

### D148
The code stays the truth; Claude Design is a generated display (the decider, 2026-12-06). The decider decided the same
day that CI holds no credential for Claude Design: CI compares the code with the export kept in the repository, and
the coordinator republishes that export to Claude Design after each merge. Today `tests/design.rs`
(`the_export_is_the_codes_own`) compares only the two CSS copies; the tokens' JSON, the index and the previews can go
stale unseen. D148 makes CI run the export and compare every file, the convention of generated files kept in a
repository (a regenerate-then-`git diff --exit-code` step; GitHub Primer and Shopify Polaris publish their docs from
code in CI, per the audit). It touches `.github/` (CODEOWNERS: the decider approves). Left out: editing in Claude
Design and syncing back; a check of the published artifact; migrating `window.css` screen by screen (the ratchet only
counts it).

### D149
D123 (b), #1397 open: it continues there, to v5's `p-settings-1440`.

### D150, D151, D152
As the audit's M5/m5, m2–m4/m7 and M2/M3 say.

### D153
The design system's `.progress` already exists and is used only in its gallery; the page takes it (audit F1). The
track's light `--color-sunken` (1.12:1 on the surface, 1.06:1 dark) does not have to reach 3:1 under WCAG 2.2 SC 1.4.11:
the fill is 5.85:1 against the track and 6.55:1 against the surface (8.53 and 8.07 dark), so how far the step has gone
is seen, and the step and the time left are also said in text, so the track's own extent carries nothing that is not
in text (accessibility review, ines, 2026-12-06, ratios computed from main's `tokens.css`). Leaders: Apple HIG and
Material 3 draw slim tracks with a text caption. Left out: M3's stop dot at the track's end.

### D154
The coordinator settled on 2026-12-06: the underline everywhere, as v5 draws the meeting's tabs, for one component
instead of two and for WCAG 2.2 SC 1.4.11. It departs from the accepted v5 on Settings only, a documented
accessibility fix under the alignment rule. Under SC 1.4.11 the chosen state rests on the 2 px `--color-accent` line,
6.12:1 against the canvas, 6.55:1 against the surface and 5.24:1 against the divider it sits on (8.76, 8.07 and 6.22
dark); the tabs' words identify them, so no boundary box is owed (accessibility review, ines, 2026-12-06). Today's
chosen tab rests on a band at 1.05:1. Leaders: Fluent TabList, Primer UnderlineNav and Otter's Summary/Transcript tabs
underline. `.seg` stays for a value among a few (D149's listening choice), its chosen segment marked by a check.

### D155
Two button families live side by side today (`.open` and `.primary`, 32 uses, against `.button`, 15). Primer and the
GNOME HIG keep one family and one suggested action per view. Merged before D137's Store shots are made again.

### D156
Ten hardcoded durations and five radii off the scale (audit F6). The disclosure glyph and the sections' gap are done
here unless D149 already does them. Left out: expressive motion.

### D157 (reserved)
The auditor is writing an automated layout check, nothing drawn over anything else (bounding boxes compared); it enters
this cycle by a further amendment, with its criteria, under this id.

## Carried from cycle 13 (the closure decides)

Recommended to carry under their ids, if not accepted at cycle 13's closure, with the appetite counted for them:

| Item | What is left (as known on 2026-12-06) |
|---|---|
| D121 | its criteria still open; #1462 (4b-2c, « Versions › Voir ») is in verification. Carried, it gains the design audit's F4 criterion: given a playable meeting, when « Écouter » is pressed, then `#play`'s bounding width is unchanged, its `aria-label` reads « Pause », it holds an svg and no text node, and `#played` reads `m:ss / m:ss` in the text face's tabular figures, no monospace. If D121 is accepted at cycle 13's closure without it, that criterion goes to D155 |
| D142 | criterion 2: the 30-minute bench of `kitokey-llm` against Ollama, written in `modules/install` |
| D143 | its run on the release package |
| D137 | made again after D144, D145 and D155 (capitals, technical words and two button families are in today's shots) |
| #1459 | not a deliverable: the Store listing's descriptions, out of cycle, merges as is |

The Store deliverables (D102, D134, D139, D140) wait on accounts; carrying them is the closure's call, not this
proposal's.

## What needs a person

| Deliverable | Who | The literal gesture |
|---|---|---|
| D147 | a person with Orca | press « ? » on the window: Orca says the dialog's title and « Fermer » |
| D148 | the decider | approve the pull request touching `.github/` (CODEOWNERS) |
| D148 | the coordinator | after each merge touching `ui/` or `design-system/`, republish `modules/shell/design-system/project/` to Claude Design |
| D146 | a person on a 200 % monitor | open a meeting, press Ctrl + twice: nothing cut (the e2e runs at scale 1 only) |

## Out of scope

`window.css` migrated to tokens screen by screen beyond the ratchet; « Nouveau ▾ » import and drop; the celebration
screen; Outlook in dates; GNOME high contrast and `forced-colors`; signing off axe's « to a person » contrasts (F9);
the journey 8 jump to Settings after Ctrl+R (an issue if reproduced); D104 and D105 (deferred in cycle 13); from the
design audit, a new palette, new illustrations and a dark theme rework.

## Later

Follow GNOME's text size at start; a zoom kept across restarts; high contrast; F9's contrasts computed and recorded in
`look.rs`; a second keyboard probe for Refaire ▾, Partager ▾ and Settings' tab arrows (audit §8).

## Open questions

**Blocking:** none. Answered by the decider on 2026-12-06: the appetite (5 days), D148's access (no secret in CI; the
coordinator republishes), the tag (it waits for D144–D152).

**Not blocking:**
- M6's card names (D145): « Auto, sur cet ordinateur » and names by role, *framer, to confirm*.

## Closure

<Written at the end.>

**Documents brought current:** <at the closure>
