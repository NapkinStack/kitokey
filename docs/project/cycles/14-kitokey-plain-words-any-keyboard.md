---
goal: "Before v1.0.0 is tagged, Kitokey speaks to the person in plain words — no host, port, model id or engine name on its face —, works at any text size and by the keyboard alone, and draws its screens — progress, tabs, buttons, motion — from the design system its code exports, the sync held by a check; nothing overlaps or jumps, colour marks only a state, a meeting is redone from its own card; no function lost"
status: accepted          # accepted on 2026-12-06 during cycle 13; started by cycle 13's early closure, 2026-12-07 (C5)
accepted_on: 2026-12-06   # the decider's acceptance, relayed by the coordinator; their approval of this pull request is the gesture
appetite_days: 15         # the decider, 2026-12-06: 5 days for the UX audit's 9 items, 5 more for the design audit's D153–D156, 4 more for its D157–D160 (two amendments the same evening); 2026-12-07: 1 more for D144's hybrid bar and tooltip
start: 2026-12-07         # cycle 13's early closure
end: 2026-12-22           # start + appetite: the circuit breaker, where the cycle is re-planned
deliverables:
  - id: D144
    title: "A hybrid action bar in sentence case, as the accepted v5 draws it: « Partager ▾ » and « Agenda (n) » an icon and words, « ⋯ » an icon alone named « Plus d'actions », each icon-only control a tooltip on hover and keyboard focus; the sidebar's groups in sentence case"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting's page, when it is drawn at 420, 1100 and 1920 px, in both languages and themes, then each action of the bar has `text-transform: none` and the font size of `--fs-body`, and the sidebar's group titles are in sentence case; held by the e2e (computed styles read) and the `d121-details-1100` shot showing « Partager »"
      - "Given a meeting's page, when it is drawn, then one bar of actions holds « Partager ▾ » and, once a date is found, « Agenda (n) », each its icon and its words in sentence case, its accessible name holding those words (WCAG 2.5.3; first, as G208 advises), then « ⋯ », an icon button named « Plus d'actions » (« More actions »); redoing lives on each card (D160), not in the bar; the confidential switch, when on, is a chip with its padlock and its word, and when off its padlock alone, named either way; at 420 px the bar and the confidential switch hold on one line (their boxes' tops within 1 px); the focus order is the sidebar, the page's header and its actions, the tabs, the content; held by the e2e and axe-core, in both languages and themes"
      - "Given every icon-only control of a meeting's page, when the pointer rests on it or it takes the keyboard focus (`:focus-visible`), then it has an accessible name and the design system's tooltip shows that name; Escape hides the tooltip without moving the focus, the pointer can move onto it without it closing, and it stays shown, with no time-out, while the pointer or the focus is on the control or the tooltip (still shown 5 s later) (WCAG 2.2 SC 1.4.13); none of these controls keeps a native `title`; held by the e2e (the tooltip read after hover and after Tab) and the design system's gallery"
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
      - "Given the bar, the redo dialog, a summary section whose only text is « Rien », « Aucun », « None » or « Nothing », and Settings, when they are drawn, then the bar's field has the page's sentence as its accessible name and a placeholder that fits its width, the microphone is its description or « Micro par défaut », that section shows `section_empty`, the format is « Standard » with its label apart from its select, Settings has the title « Réglages », the tab « Confidentialité » and that tab's section heading « Stockage et confidentialité », its five tabs on one row at 1100 px; held by the e2e and `tests/words.rs`"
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
      - "Given a playable meeting, when « Écouter » is pressed, then `#play`'s bounding width is unchanged, its `aria-label` reads « Pause », it holds an svg and no text node, and `#played` reads `m:ss / m:ss` in the text face's tabular figures, no monospace; held by the e2e (the design audit's F4, from D121, accepted at cycle 13's closure without it)"
  - id: D156
    title: "Motion, radii and disclosure from the tokens: one duration and easing scale, the radius scale, one disclosure glyph"
    module: shell
    state: ready
    acceptance:
      - "Given `ui/window.css`, when the shell's tests run, then it holds no duration (`ms`, `s`) or easing literal outside `@keyframes`, every `border-radius` is a `--r-*` token, and every hoverable control has a background transition of `--d-instant`; reduced motion still stops them; held by `tests/look.rs`"
      - "Given Settings and a meeting's details, when they are drawn, then every `details > summary` shows the same disclosure glyph class, Settings' sections are 16 px apart, and the Versions dialog's summary heading is `--fs-title-sm`; held by the e2e (computed styles read)"
  - id: D157
    title: "Nothing drawn over anything else: every e2e screenshot measures its boxes and fails on an overlap, a ring reaching a neighbour, a glued label, a cramped dialog row or misaligned cards"
    module: shell
    state: ready
    acceptance:
      - "Given any screenshot the shell's e2e takes, when `shot()` runs the layout audit (`getBoundingClientRect`, the box intersection of Galen Framework's layout specs; axe has no such rule), then no two visible boxes (control, label, chip, heading, paragraph) intersect by more than 0.5 px unless one contains the other, a label holds its own control, or they sit on different layers (menu, toast, tooltip, dialog); in an open dialog each focusable's ring box (outline width plus offset, measured with the focus on it) meets no other box and is not cut by a clipping ancestor; no label is under 8 px from its control on one line or under 4 px above it; a dialog's consecutive rows are at least 12 px apart; sibling cards in one row put the same part at the same height (± 1 px); the content of a closed `details` outside its summary, and what `checkVisibility()` reports unrendered, are not measured; held by the e2e, `check()` on each list the audit returns"
      - "Given main 9f5f1af6, when the audit runs in the full e2e on WebKitGTK, then it is red: `6-redo` 9 items, `dc-redo-minutes-fr-light` 9, `cz-redo-formats` 10 (rings, glued label, rows 6.5 px apart), the engine cards' parts misaligned (84 items, up to 56 px: first run, gallery, redo dialog) and the small bar's microphone ring (4); once fixed, every shot of the full e2e flags 0, the allow-list in the e2e holding only `#palette-list` against `.palette-field` (one surface) and `#small-context-clear` inside `#small-next-context`, any other entry with its reason and the coordinator's or the decider's word"
  - id: D158
    title: "Content arrives in place: once drawn, no block of a meeting's page moves while the rest of it arrives"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting with a transcript, audio and minutes in a named format, when it opens at 1100 px light, then from its first drawn frame until the page settles (800 ms without a DOM change), no anchor — the legend, `#play`, the tab list, `#minutes-ai`, the summary's first block, the redo control, `#share-open` — moves its top or left by more than 1 px, read at every frame; held by the e2e (`waveform_drawn`, `formats_redone`). Predicted red on main by the auditor's probe in Firefox: the legend and `#play` about 4.89 px, the summary about 25.41 px; confirmed red by the e2e in this deliverable's pull request"
      - "Given the waveform's data not yet read, when the page is drawn, then its place holds a placeholder of the same height (6 px bars on `--color-sunken`) that fades into the waveform over `--d-base`, with no fade under `prefers-reduced-motion`, and no spinner; the check « the drawing keeps the turns' height » compares the height before and after; held by the e2e"
  - id: D159
    title: "Colour only for a state: a meeting's marks coloured from the existing roles — private, being made, failed, recording —, each with its own shape and words for a screen reader"
    module: shell
    state: ready
    acceptance:
      - "Given `ui/window.css`, when the shell's tests run, then the marks resolve to these roles — locked `--color-private`, being made `--color-accent`, failed or cut `--color-warning` with the triangle glyph, recording `--color-record` as a dot —, what is simply there stays `--color-text-soft`, and no other colour is set on a glyph outside that list; each role is at least 3:1 against the sidebar, the selected row and the canvas, light and dark (computed); held by `tests/look.rs`"
      - "Given a meeting's row and its page's header, when they are drawn, then every coloured mark keeps `role=\"img\"`, an `aria-label` and a title and has a shape of its own (WCAG 2.2 SC 1.4.1); the header's « Compte rendu », « Transcription » and audio size are icon chips whose words are their `aria-label` and title; the breathing and the pulse change opacity only, at a period of 1 s or more, and stop under `prefers-reduced-motion`; held by the e2e and axe (0 violations)"
  - id: D160
    title: "One way to redo: each card carries its own « Refaire… », the header none; the model a plain chip; « Versions » a history icon when a version is kept"
    module: shell
    state: ready
    acceptance:
      - "Given a meeting with minutes and a transcript, when its page is drawn, then each card's header holds exactly one control named « Refaire… » (an icon button of 32 px with its `aria-label` and tooltip), the header bar holds none (`#redo-open` absent, `.page-redo` gone), and no element of a card's meta line is focusable or has the role menu, listbox or combobox; the meta line is a chip — a laptop icon for this computer, a cloud icon and the host for a service — with the model's name, then the date in `--color-text-faint`, the full sentence its `aria-label` and title; « Versions » is a history icon button in the card's header, only when a version is kept (D121 4a); held by the e2e, its selectors on `#redo-open`, `#redo-menu` and `#page-minutes-do` moved in the same pull request"
      - "Given a card's « Refaire… » pressed, when the redo dialog opens, then it is set to that card's step with its model and format choices inside, a confidential meeting is offered local models alone (as D91 and D93 required), choosing starts nothing until the button that names the making, and Escape puts the focus back on that card's « Refaire… »; held by the e2e"
---

# Cycle 14 — Kitokey in plain words, at any size, by any keyboard

> The framework's words: `.nstack/handbook/glossary.md`. The decider accepted this cycle on 2026-12-06, during cycle
> 13, through the coordinator; it started at cycle 13's early closure, 2026-12-07.

## Goal

The decider decided on 2026-12-06 that the v1.0.0 tag (Copr, then the stores) waits until an independent UX/UI audit
is framed and integrated: a fluid, natural UX, everything technical abstracted from the person, no function lost, the
code kept in sync with the design system shown in Claude Design, the code the only truth and the sync an automated
check. The audit (`kitokey-team/audit-2026-12-ux/report.md`, draft 2, main b9600225) found 3 blockers, 7 majors and
4 keyboard findings, and proposed 9 deliverables. This cycle keeps all 9, one deliverable each, in the audit's order.

The same evening the decider amended the cycle: every item of the independent visual design audit
(`kitokey-team/audit-2026-12-design/report.md`, main 9f5f1af, mocks `mocks/mocks-1440.png`) also goes before the
tag, D153 to D156 and the player's criteria added to D121, and the appetite grows by 5 days. A second amendment that
evening adds the audit's D157 to D160, judged against the decider's bar for every item (audit §1): modern and
high-end, visual before text — an icon, a colour, a shape, a motion rather than a sentence wherever the meaning stays
clear —, the words kept for screen readers (`aria-label`, tooltip). The appetite grows by 4 days for them: the audit
sizes them 5 to 7 author days, at the ratio the first amendment kept (7–8 author days for 5 days of cycle).

On 2026-12-07 the decider accepted, through the coordinator, the independent audit « icons or words »
(`kitokey-team/audit-2026-12-ux/icons-vs-words.md`, main aa895ed, §1 and §6): the market converges on a hybrid
bar, one or two main actions in words and the rest as named icons, and an icon-only control needs a tooltip that the
keyboard reaches too. D144 grows to that bar and that tooltip, from S to M; the appetite grows by 1 day.

| Audit item (§7) | Deliverable | Findings | Size |
|---|---|---|---|
| 2 | D144 | B2, m1 (groups); icons-vs-words §1, §6 | M |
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
| design §6 | D157 | S1–S4 | M |
| design §6 | D158 | F8 | S |
| design §6 | D159 | F9, the header's chips | S |
| design §6 | D160 | F10, S6 | M |

Order: D144's sentence case, D145 and D153 first, then D155 (it touches every screen, so before D137's Store shots are made again),
then D160 (it moves the header and the redo dialog), then D144's hybrid bar and tooltip (it needs the bar D160 leaves), then D157 (its check then guards the rest), D146, D147, D154 and
D158, then D148, then D149–D152, D156 and D159.

The decider decided on 2026-12-06 that the v1.0.0 tag waits for the whole cycle, D144 to D160. At the circuit breaker
(2026-12-22) the cycle is re-planned: what is not done is carried, and the tag still waits for it.

## Deliverables

### D144
The span of each action's words loses the generic `.label` eyebrow (`window.js:680`, `window.css:128`): a class of its
own, or `.label` scoped to eyebrows. D137's Store shots are made again after D144 and D145 merge.

The bar is hybrid (audit « icons or words » §1): « Partager » keeps its words, as Google Docs, Notion, Granola, Otter
and Fireflies all do, since its glyph differs between platforms; « Agenda (n) » keeps them, a rare offer whose number
alone would be ambiguous; « ⋯ » is the overflow every leader draws alone, as the accepted v5 does (audit §1). The
leaders' weakness is the icon-only bar: Apple leans on SF Symbols learnt over years, which Lucide under Linux is not
(NN/g, *Icon Usability*). WCAG asks a name for an icon alone, not visible words (SC 1.1.1, 4.1.2; SC 2.5.3 applies
only to visible words). Today's tooltips are the native `title` (`window.js:914`), shown on hover
only, so a sighted keyboard user would no longer read an icon's name: the design system's tooltip comes first, on
hover and `:focus-visible`, as the GNOME HIG asks for every control of a header bar and Fluent for every icon button.
The 420 px line is the audit's estimate (about 130 + 110 + 32 + 32 px, under 388 px), measured by the e2e. Sized by the
audit: about 0.5 day for the bar and 0.5 day for the tooltip (`components.css` and a test). Left out: words that fold
with the width (macOS), an « icons and text » setting, a user test of the icons before v1.0.0.

D121's first criterion (cycle 13, delivered) wanted no icon alone in the bar and « Refaire ▾ » in it. The decider
decided on 2026-12-07 that D144 as amended here and D160 supersede that criterion: the overflow « ⋯ » is an icon alone
with its name and tooltip, and redoing lives on each card. What that criterion also required stays in D144: visible
words starting the accessible name, the focus order, and axe in both languages and themes.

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

D151 amended on 2026-12-08, by the decider's approval of this change, on the coordinator's and the verifier's reading
of #1537: the page's sentence « De quoi parle la réunion ? Qui y participe ? » is the bar's field's accessible name,
not its placeholder, since a placeholder is not a label (WCAG 2.2 SC 3.3.2) and that sentence needs about 75 px more
than the 206 px the field has at 440 px, so it would be cut; widening the field breaks D125. The fourth tab is
« Confidentialité », its section heading « Stockage et confidentialité »: the long name wrapped the five tabs onto two
rows at 1100 px in French. Leaders: the GNOME HIG and Fluent keep tab names to one or two words.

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

Amended on 2026-12-08, by the decider's approval of this change: D155 supersedes D150's « the example is a link ». The
example becomes `.button.ghost`, the family's tertiary variant, like every other `.link` today (« Passer », the local
agreement, the announcement's copy, the bar's last meeting); D155's pull request moves D150's check to it. « Enregistrer »
still leads as the view's one primary action, which is what D150's clause was for (audit M5). Leaders: Primer's
invisible Button and the GNOME HIG's flat button for a tertiary action beside a suggested one. Keeping `.link` for the
example alone would leave a second family for one element.

### D156
Ten hardcoded durations and five radii off the scale (audit F6). The disclosure glyph and the sections' gap are done
here unless D149 already does them. Left out: expressive motion.

### D157
The decider's screenshot of the redo dialog showed parts drawn over each other; the audit found three CSS causes that
repeat elsewhere (no common vertical spacing in dialogs, « Format » unstyled, the « Par défaut » chip pushing one card's
first row down). Convention: Galen Framework's layout specs, box intersections in the WebDriver e2e already run; a
probe is ready (`audit-2026-12-design/audit-layout.patch`, `layout_probe.py`). Its run in the full e2e at main 9f5f1af6
on WebKitGTK flagged 123 shots (431 items); 43 of them are known in detail (168 items: 99 defects, 61 noise from closed
`details` that WebKitGTK gives boxes to, now excluded, 8 allow-listed), because `e2e_sharded.sh` merged the shards'
shots with `cp` and one shard's record overwrote the others. One full run with the probe's second version triages the
other 80 shots first; the criterion holds whatever they turn out to be. Covers the audit's S1–S4 and S7; size M,
2–3 days. Left out: visual diffing of whole screenshots.

### D158
Two blocks arrive late and push the rest (audit F8). The existing check « nothing moves » read only the final height.
Convention: Core Web Vitals' layout shift, and a placeholder of the final size for reads under a second (NN/g: no
spinner under 1 s). Predicted figures as for D157.

### D159
Today every mark of a meeting's row is the same grey, the padlock included. No new colour: the roles exist. WCAG 2.2
SC 1.4.11 holds: against the sidebar, the selected row (13 % accent over the surface) and the canvas, the lowest ratio
is 4.42:1 (private on the selected row, light), the others 4.48 to 10.43 (accessibility review, ines, 2026-12-06,
computed from main's `tokens.css` and `window.css`). SC 1.4.1 holds because each state has its own shape (padlock,
triangle, dot), and SC 1.1.1 by the marks' existing `aria-label`. The recording pulse lasts as long as the recording:
SC 2.2.2 asks a way to pause moving content of more than 5 s; the operating system's reduced-motion setting is taken as
that way, a reading kept here with its condition (opacity only, no flash, 1 s or slower, so SC 2.3.1 is far off).
Accent stays for what can be pressed, the voices' blue and teal for who spoke.

### D160
The decider's screenshot of 19:49: « Refaire ▾ » in the header and a model menu in each card's line, a third control
revealed. The decider decided on 2026-12-06 that D160 supersedes criterion 5 of D93 (cycle 10), their own of 2026-11-13,
which put the model as a choice on the page itself: the model is chosen in the redo dialog, opened from the card. What
D93 required beside it stays — a confidential meeting offered local models alone, nothing started by a choice. Leaders:
Notion AI's meeting notes retry the summary from the notes block itself, in one place; Fireflies offers it in two, a menu by the meeting's title and a control above the summary, which is Kitokey's confusion today (audit §2, both sourced). Granola's and Otter's pages could not be read and are not cited.

## Carried from cycle 13

Cycle 13 closed early on 2026-12-07 and carried nothing: D121, D137, D142 and D143 were accepted there. D121 was
accepted without the design audit's F4 criterion, so it goes to D155, as this section said it would. D137's shots are
made again after D144, D145 and D155, before the next submission (*Later*). The Store deliverables (D102, D134, D139,
D140) were deferred: they wait on Partner Center's and Apple's validations, outside the team, and come back under their
ids by a re-framing once given.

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

D137's Store shots made again after D144, D145 and D155, before the next submission. D102, D134, D139 and D140, once
Partner Center and Apple validate the accounts. Follow GNOME's text size at start; a zoom kept across restarts; high contrast; F9's contrasts computed and recorded in
`look.rs`; a second keyboard probe for Refaire ▾, Partager ▾ and Settings' tab arrows (audit §8).

## Open questions

**Blocking:** none. Answered by the decider on 2026-12-06: the appetite (5 days), D148's access (no secret in CI; the
coordinator republishes), the tag (it waits for D144–D152).

**Not blocking:**
- M6's card names (D145): « Auto, sur cet ordinateur » and names by role, *framer, to confirm*.

## Closure

<Written at the end.>

**Documents brought current:** <at the closure>
