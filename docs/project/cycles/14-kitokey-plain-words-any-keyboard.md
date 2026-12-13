---
goal: "Before v1.0.0 is tagged, Kitokey speaks to the person in plain words — no host, port, model id or engine name on its face —, works at any text size and by the keyboard alone, and draws its screens — progress, tabs, buttons, motion — from the design system its code exports, the sync held by a check; nothing overlaps or jumps, colour marks only a state, a meeting is redone from its own card, each kind of message has one place and a long wait is shown where it happens; no function lost"
status: closed            # accepted on 2026-12-06 during cycle 13; started by cycle 13's early closure, 2026-12-07 (C5); closed early on 2026-12-13
accepted_on: 2026-12-06   # the decider's acceptance, relayed by the coordinator; their approval of this pull request is the gesture
appetite_days: 30         # the decider, 2026-12-06: 5 days for the UX audit's 9 items, 5 more for the design audit's D153–D156, 4 more for its D157–D160 (two amendments the same evening); 2026-12-07: 1 more for D144's hybrid bar and tooltip; 2026-12-08: 15 more for D159's additions and D161–D166 (proposed by the framer, the decider's approval of this change is the gesture)
start: 2026-12-07         # cycle 13's early closure
end: 2027-01-06           # start + appetite: the circuit breaker, where the cycle is re-planned
outcome: completed        # closed early, 2026-12-13, 24 days before its end: its 23 deliverables accepted from their records
ended_on: 2026-12-13
deliverables:
  - id: D144
    title: "A hybrid action bar in sentence case, as the accepted v5 draws it: « Partager ▾ » and « Agenda (n) » an icon and words, « ⋯ » an icon alone named « Plus d'actions », each icon-only control a tooltip on hover and keyboard focus; the sidebar's groups in sentence case"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting's page, when it is drawn at 420, 1100 and 1920 px, in both languages and themes, then each action of the bar has `text-transform: none` and the font size of `--fs-body`, and the sidebar's group titles are in sentence case; held by the e2e (computed styles read) and the `d121-details-1100` shot showing « Partager »"
      - "Given a meeting's page, when it is drawn, then one bar of actions holds « Partager ▾ » and, once a date is found, « Agenda (n) », each its icon and its words in sentence case, its accessible name holding those words (WCAG 2.5.3; first, as G208 advises), then « ⋯ », an icon button named « Plus d'actions » (« More actions »); redoing lives on each card (D160), not in the bar; the confidential switch, when on, is a chip with its padlock and its word, and when off its padlock alone, named either way; at 420 px the bar and the confidential switch hold on one line (their boxes' tops within 1 px); the focus order is the sidebar, the page's header and its actions, the tabs, the content; held by the e2e and axe-core, in both languages and themes"
      - "Given every icon-only control of a meeting's page, when the pointer rests on it or it takes the keyboard focus (`:focus-visible`), then it has an accessible name and the design system's tooltip shows that name; Escape hides the tooltip without moving the focus, the pointer can move onto it without it closing, and it stays shown, with no time-out, while the pointer or the focus is on the control or the tooltip (still shown 5 s later) (WCAG 2.2 SC 1.4.13); none of these controls keeps a native `title`; held by the e2e (the tooltip read after hover and after Tab) and the design system's gallery"
  - id: D145
    title: "No technical word on Kitokey's face: no host, port, model id or engine name in a button, a state or a card; the source said in a caption, the id behind « Détails »"
    module: shell
    state: accepted
    acceptance:
      - "Given every French and English string of `words.rs`, when the shell's tests run, then none matches an address (`\\d+\\.\\d+\\.\\d+\\.\\d+`), a port (`:\\d{2,5}\\b`), a domain (`\\.(co|com|ai)\\b`) or an engine (`ollama`, `qwen`, `whisper`, `mistral`, `ggml`, `gguf`, case ignored), except the keys of an allow-list written in the test — captions (« Depuis huggingface.co, vérifié ») and « Détails » —; held by `tests/words.rs`, red on main today"
      - "Given a meeting with no transcription engine, a meeting with no summary engine (D143's states included), Settings and the first run, when they are drawn, then their buttons, states and engine cards read none of those patterns — an engine card's face says what it does (« Auto, sur cet ordinateur », and the others by role, *framer, to confirm*), its model in « Détails » —; a meeting's header says no file size; held by the e2e reading the text of `d1116`, `d60-6`, Settings › Écoute et rédaction and the first run's choice"
  - id: D146
    title: "The text grows: Ctrl + and Ctrl − zoom the window, Ctrl 0 brings it back, and the layout follows (WCAG 2.2 SC 1.4.4)"
    module: shell
    state: accepted
    acceptance:
      - "Given the window at 1100 × 800, when Ctrl + is pressed twice, then the page is zoomed by at least 40 % (`innerWidth` ≤ 790) and the list, a meeting and Settings show no sideways scroll (`scrollWidth` ≤ `innerWidth`) and nothing cut; when Ctrl 0 is pressed, `innerWidth` is 1100 ± 2; held by the e2e. Tauri 2.12.3's `zoom_hotkeys_enabled` documents Ctrl/Cmd + − = in 20 % steps with the `core:webview:allow-set-webview-zoom` permission, and does not document Ctrl 0: the e2e holds Ctrl 0 whatever provides it"
  - id: D147
    title: "The keyboard never loses its place: Escape goes back to the row it came from, « ? » puts the focus in its sheet, Ctrl shortcuts work from a field, the list is one Tab stop"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting opened by Enter on its row, when the focus goes into the page and Escape is pressed, then the focus is on that row, never the `body` element; from Settings, on the ⚙ link; held by the e2e (`document.activeElement` read)"
      - "Given the window, when « ? » is pressed, then the focus is inside `dialog[open]`; when Escape closes it, the focus is back on the element that had it; held by the e2e. Orca announcing the dialog is a person's (*What needs a person*)"
      - "Given the focus in a text field (`#find`, the meeting's search), when Ctrl+, or Ctrl+K is pressed, then Settings or the palette opens; « ? », J and K typed there stay text; held by the e2e"
      - "Given 7 meetings and then 30, when Tab is pressed from `#find` to the meeting's title, then the count of Tabs is the same — one stop for the list, arrows inside (WAI-ARIA APG, roving tabindex) —; held by the e2e"
  - id: D148
    title: "The design system shown in Claude Design is the code's: the export kept in the repository made again and compared by CI, republished after each merge, the screens' raw values counted and ratcheted"
    module: shell
    state: accepted
    acceptance:
      - "Given a pull request, when CI runs, then it runs `scripts/design-export.py` and fails if any file under `modules/shell/design-system/` differs from the one committed, naming each file, the export's stamp alone excepted (`lastChange`, the README's commit and date); CI holds no secret and never reaches Claude Design; held by the check, red at the pull request's head with a mutant changing one rule of `ui/components.css` without making the export again, green without it"
      - "Given `ui/window.css`, when the shell's tests run, then #1386's raw-value test lists every raw font size, radius and hex outside `tokens.css` (report mode) and fails on one in a screen already migrated, the migrated screens named in the test; the export's README carries that inventory; held by the shell's tests"
  - id: D149
    title: "Settings › Écoute et rédaction as v5 draws it: one row of engine cards for writing, one choice for listening, « Moteurs »; nothing technical at rest"
    module: shell
    state: accepted
    acceptance:
      - "Given Settings › Écoute et rédaction, when it opens at rest, then it shows no `select` element, no model id and no host; the section is « Moteurs »; « Avancé » holds only the own server and its address; choosing, downloading and using an engine works as before (no function lost: each of today's choices reachable); held by the e2e, the tab's text read, and the existing engine scenarios passing"
  - id: D150
    title: "The empty, ready and recording states each have one primary action and no path: « Enregistrer » first, the example a link, « Le compte rendu s'écrira à l'arrêt »"
    module: shell
    state: accepted
    acceptance:
      - "Given no meeting, and the first run's ready state, when they are drawn, then `#empty` holds exactly one `.button.primary` (« Enregistrer »), the example is a link, and no folder path is in the main text; given a recording, then its cards say what will come at the stop, not « Pas encore de … »; held by the e2e"
  - id: D151
    title: "The small words agree: the bar's prompt as the page's, a microphone by its name or « Micro par défaut », « Rien » never printed as a section, « Standard », « Réglages »"
    module: shell
    state: accepted
    acceptance:
      - "Given the bar, the redo dialog, a summary section whose only text is « Rien », « Aucun », « None » or « Nothing », and Settings, when they are drawn, then the bar's field has the page's sentence as its accessible name and a placeholder that fits its width, the microphone is its description or « Micro par défaut », that section shows `section_empty`, the format is « Standard » with its label apart from its select, Settings has the title « Réglages », the tab « Confidentialité » and that tab's section heading « Stockage et confidentialité », its five tabs on one row at 1100 px; held by the e2e and `tests/words.rs`"
  - id: D152
    title: "A meeting's header and text as v5: the title in the display face, the meta about the meeting, dates and times in the text face, a timecode a link that plays from there"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting's page, when it is drawn, then its title is `--font-display` at 24 px, « ✦ Titre proposé » does not wrap at 840 px and more, no rule of `window.css` sets `monospace` except `.keys`, no timecode is written between `[` `]`, and a summary's timecode is a link that cues the player at its time; held by the e2e (computed styles and text read) and the shell's tests"
  - id: D153
    title: "A step that runs on a meeting's page shows as the design system's progress card: padded, no border, a slim track, the step to come said"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting whose transcription runs, when its page is drawn at 1100 px in both themes, then `#making` has the `progress` class, a computed padding of 16 px and no border; each bar is 6 px high on `--color-sunken`, filled with `--color-accent`; « Annuler » is a `.button.ghost`; the task line holds no model id and a caption says the step to come; the header shows no « Transcription… » chip while `#making` shows; held by the e2e (computed styles and text read) and a shot beside the audit's mock §1"
      - "Given `ui/window.css`, when the shell's tests run, then no `.card.making` rule remains; held by `tests/look.rs`"
  - id: D154
    title: "One tab component, the underline, for the meeting's page and for Settings; the segmented control kept for a value among a few"
    module: shell
    state: accepted
    acceptance:
      - "Given the meeting page under 1400 px and Settings, when they are drawn in both themes, then each tab list has a 1 px `--color-divider` bottom border and no background, the chosen tab's bottom border is 2 px `--color-accent`, and no tab has a side border; held by the e2e (computed styles read) and `tests/look.rs`, whose pinned tab component (D123) is rewritten to this one"
      - "Given `tokens.css`, when the shell's tests run, then `--color-accent` is at least 3:1 against `--color-canvas`, `--color-surface` and `--color-divider`, light and dark; held by `tests/look.rs` (computed)"
      - "Given either tab list, when the existing APG key scenarios run (arrows, Home, End), then they pass unchanged; held by the e2e"
  - id: D155
    title: "One button family: every button a `.button` with one of primary, secondary, ghost, icon or destructive, one focus ring"
    module: shell
    state: accepted
    acceptance:
      - "Given `ui/window.css` and `ui/window.js`, when the shell's tests run, then no rule sets `background`, `font-size`, `border-radius` or `outline` on a button selector outside an allow-list of layout classes written in the test, and `window.js` makes no button with the class `open`, `primary` or `link`; held by `tests/look.rs`"
      - "Given every screen the e2e draws, when a button takes the keyboard focus, then its ring computes to 2 px `--color-accent` with a 2 px offset; the e2e's `.open` selectors are moved to ids or roles first, in the same pull request; held by the e2e"
      - "Given a playable meeting, when « Écouter » is pressed, then `#play`'s bounding width is unchanged, its `aria-label` reads « Pause », it holds an svg and no text node, and `#played` reads `m:ss / m:ss` in the text face's tabular figures, no monospace; held by the e2e (the design audit's F4, from D121, accepted at cycle 13's closure without it)"
  - id: D156
    title: "Motion, radii and disclosure from the tokens: one duration and easing scale, the radius scale, one disclosure glyph"
    module: shell
    state: accepted
    acceptance:
      - "Given `ui/window.css`, when the shell's tests run, then it holds no duration (`ms`, `s`) or easing literal outside `@keyframes`, every `border-radius` is a `--r-*` token, and every hoverable control has a background transition of `--d-instant`; reduced motion still stops them; held by `tests/look.rs`"
      - "Given Settings and a meeting's details, when they are drawn, then every `details > summary` shows the same disclosure glyph class, Settings' sections are 16 px apart, and the Versions dialog's summary heading is `--fs-title-sm`; held by the e2e (computed styles read)"
  - id: D157
    title: "Nothing drawn over anything else: every e2e screenshot measures its boxes and fails on an overlap, a ring reaching a neighbour, a glued label, a cramped dialog row or misaligned cards"
    module: shell
    state: accepted
    acceptance:
      - "Given any screenshot the shell's e2e takes, when `shot()` runs the layout audit (`getBoundingClientRect`, the box intersection of Galen Framework's layout specs; axe has no such rule), then no two visible boxes (control, label, chip, heading, paragraph) intersect by more than 0.5 px unless one contains the other, a label holds its own control, or they sit on different layers (menu, toast, tooltip, dialog); in an open dialog each focusable's ring box (outline width plus offset, measured with the focus on it) meets no other box and is not cut by a clipping ancestor; no label is under 8 px from its control on one line or under 4 px above it; a dialog's consecutive rows are at least 12 px apart; sibling cards in one row put the same part at the same height (± 1 px); the content of a closed `details` outside its summary, and what `checkVisibility()` reports unrendered, are not measured; held by the e2e, `check()` on each list the audit returns"
      - "Given main 9f5f1af6, when the audit runs in the full e2e on WebKitGTK, then it is red: `6-redo` 9 items, `dc-redo-minutes-fr-light` 9, `cz-redo-formats` 10 (rings, glued label, rows 6.5 px apart), the engine cards' parts misaligned (84 items, up to 56 px: first run, gallery, redo dialog) and the small bar's microphone ring (4); once fixed, every shot of the full e2e flags 0, the allow-list in the e2e holding only `#palette-list` against `.palette-field` (one surface) and `#small-context-clear` inside `#small-next-context`, any other entry with its reason and the coordinator's or the decider's word"
  - id: D158
    title: "Content arrives in place: once drawn, no block of a meeting's page moves while the rest of it arrives"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting with a transcript, audio and minutes in a named format, when it opens at 1100 px light, then from its first drawn frame until the page settles (800 ms without a DOM change), no anchor — the legend, `#play`, the tab list, `#minutes-ai`, the summary's first block, the redo control, `#share-open` — moves its top or left by more than 1 px, read at every frame; held by the e2e (`waveform_drawn`, `formats_redone`). Predicted red on main by the auditor's probe in Firefox: the legend and `#play` about 4.89 px, the summary about 25.41 px; confirmed red by the e2e in this deliverable's pull request"
      - "Given the waveform's data not yet read, when the page is drawn, then a meeting with turns holds the waveform's place with its turns, at its height, and the waveform fades into them over `--d-base`; a meeting whose transcript has no turn holds it with a placeholder of the same height (6 px bars on `--color-sunken`), no spinner, that fades into the waveform over `--d-base`; with no fade under `prefers-reduced-motion`; the check « the drawing keeps the turns' height » compares the height before and after; held by the e2e (amended on 2026-12-08, see D158 below)"
  - id: D159
    title: "Colour only for a state: a meeting's marks coloured from the existing roles — private, being made, failed, recording —, each with its own shape and words for a screen reader"
    module: shell
    state: accepted
    acceptance:
      - "Given `ui/window.css`, when the shell's tests run, then the marks resolve to these roles — locked `--color-private`, being made `--color-accent`, failed or cut `--color-warning` with the triangle glyph, recording `--color-record` as a dot —, what is simply there stays `--color-text-soft`, and no other colour is set on a glyph outside that list; each role is at least 3:1 against the sidebar, the selected row and the canvas, light and dark (computed); held by `tests/look.rs`"
      - "Given a meeting's row and its page's header, when they are drawn, then every coloured mark keeps `role=\"img\"`, an `aria-label` and a title and has a shape of its own (WCAG 2.2 SC 1.4.1); the header's « Compte rendu », « Transcription » and audio size are icon chips whose words are their `aria-label` and title; the breathing and the pulse change opacity only, at a period of 1 s or more, and stop under `prefers-reduced-motion`; held by the e2e and axe (0 violations)"
      - "Given a meeting whose minutes are being made, when its row is drawn, then the row says it by a progress ring, not words — its arc `--color-accent`, its track `--color-edge`, each at least 3:1 against the row's ground, the selected row included, light and dark (computed) —, named « Compte rendu en cours » with its share done when the listing carries one, in its `aria-label` and the design system's tooltip on hover and keyboard focus; the row's height is the same as with no ring (± 0 px); held by the e2e and `tests/look.rs`"
      - "Given a meeting whose sound, transcript or summary left this computer before it was said confidential, when its page's header is drawn, then what left is a 24 px chip with the cloud glyph alone, focusable, today's `confidential_left` sentence its accessible name and the design system's tooltip shown on hover and on keyboard focus, staying while the pointer is on the chip or the tooltip, Escape hiding it without moving the focus, no native `title` (WAI-ARIA APG Tooltip; WCAG 2.2 SC 1.4.13); no sentence of it is left as a line of text under the bar; held by the e2e (the tooltip read after hover and after Tab) and axe (0 violations)"
      - "Given a meeting's bar, when it is drawn, then « Partager » leads with Lucide's `share` glyph (a box and an arrow up, the shape of macOS's `square.and.arrow.up`) in place of `share-2`, its word kept; held by the e2e comparing the button's svg with the `share` entry of `ICONS`"
  - id: D160
    title: "One way to redo: each card carries its own « Refaire… », the header none; the model a plain chip; « Versions » a history icon when a version is kept"
    module: shell
    state: accepted
    acceptance:
      - "Given a meeting with minutes and a transcript, when its page is drawn, then each card's header holds exactly one control named « Refaire… » (an icon button of 32 px with its `aria-label` and tooltip), the header bar holds none (`#redo-open` absent, `.page-redo` gone), and no element of a card's meta line is focusable or has the role menu, listbox or combobox; the meta line is a chip — a laptop icon for this computer, a cloud icon and the host for a service — with the model's name, then the date in `--color-text-faint`, the full sentence its `aria-label` and title; « Versions » is a history icon button in the card's header, only when a version is kept (D121 4a); held by the e2e, its selectors on `#redo-open`, `#redo-menu` and `#page-minutes-do` moved in the same pull request"
      - "Given a card's « Refaire… » pressed, when the redo dialog opens, then it is set to that card's step with its model and format choices inside, a confidential meeting is offered local models alone (as D91 and D93 required), choosing starts nothing until the button that names the making, and Escape puts the focus back on that card's « Refaire… »; held by the e2e"

  - id: D161
    title: "Each kind of message in one place: a success at the foot of the content pane, always there, that waits while it is read and can be closed; a failure never in a toast; a making that ends elsewhere said with « Ouvrir »"
    module: shell
    state: accepted
    acceptance:
      - "Given the list, a meeting at 1100 and 420 px and Settings, the sidebar open and folded, when a success is said, then the toast's box bottom is 12 px ± 1 above the content pane's bottom and its centre is the pane's centre ± 1 px, the same on every screen, and its box never meets `document.activeElement` nor a control at the end of the page (the page keeps a margin under its last control); a control that takes the keyboard focus under the toast scrolls above it (WCAG 2.2 SC 2.4.11, technique C43), and a control in the middle of the scrolled page may pass under the toast, as GNOME's AdwToastOverlay and Material's snackbar lay it on the content; `placeToast()`'s three places are gone; held by the e2e (amended 2026-12-13 by the framer: one fixed place and a page that never moves cannot also keep every mid-page control clear while the document scrolls; the decider's approval of this change is the gesture)"
      - "Given a toast said, when the pointer rests on it or the focus is in it, then it is still shown at 6 s; at rest it shows 5 s without an action and 10 s with one; its close button, named « Fermer », and Escape with the focus in it hide it; its action is reached by Tab and runs; `#toast` has `role=status` from the first paint; held by the e2e"
      - "Given `ui/window.js`, when the shell's tests run, then every argument of `say(` is a key of a list of successes written in the test; given a version made current whose swap fails, then `#page-said` shows the failure and the toast stays hidden; held by the shell's tests (red on main today: `previous_failed` is said by `say`, window.js:2748 at 39606911) and the e2e"
      - "Given Settings shown and the window focused, when a meeting's making ends, then the toast names that meeting with « Ouvrir », which opens `#/meeting/<it>`; with that meeting shown, no toast (its card says it); the desktop notification when no Kitokey window has the focus is unchanged; held by the e2e"
  - id: D162
    title: "The focus ring fitted to each control: outside a control that has a shape, inside on a tint for one that has none, a field by its border"
    module: shell
    state: accepted
    acceptance:
      - "Given every screen the e2e draws, light and dark, when each focusable element is reached by Tab, then its computed ring (outline width or box-shadow spread) is at least 2 px on its whole perimeter in `--color-accent` and at least 3:1 against the ground read under it; it sits outside at 2 px on a control with a shape of its own (a filled or bordered button, play, a chip) and inside, on `--color-tint`, on one without (a tab, a ghost or icon button, a sidebar row); a field shows its focus by its border turned 2 px `--color-accent`; held by the e2e's sweep"
      - "Given the same sweep, when an element takes the focus, then no sticky element covers its box (`elementFromPoint` at its four corners) and no box moves between its unfocused and its focused state (± 0 px); held by the e2e"
  - id: D163
    title: "The empty pane says what Kitokey does in one picture: the two voices' bars become a page of minutes, a title, one sentence, two actions side by side"
    module: shell
    state: accepted
    acceptance:
      - "Given no meeting, when the empty pane is drawn at 1100 and 420 px, light and dark, then it shows the picture of direction 1 (the player's two-voice bars flowing into a minutes card marked with Kitokey's K) with `aria-hidden`, a title that is the region's heading, one sentence, the primary action and the example as a secondary button side by side, both reached by Tab, the primary first, and the shortcut below; at 420 px the actions wrap to two rows, none clipped; held by the e2e and axe (0 violations)"
      - "Given the empty pane drawn, when its picture's motion has run once, then `getAnimations()` on the picture is empty; under `prefers-reduced-motion: reduce` it is empty from the first frame; held by the e2e"
  - id: D164
    title: "The player as v5 and the site draw it: two voices either side of a centre line, the part heard full, a ghost head on hover, every key a player has"
    module: shell
    state: accepted
    acceptance:
      - "Given a playable meeting, when its player is drawn, light and dark, then its waveform is columns 3 px wide and 2 px apart, « Vous » above a centre line in `--color-voice-you` and « Les autres » below it in `--color-voice-others`, the part played at full opacity and the rest at 45 %, a 2 px playhead; the pointer over it shows a ghost head with its time; the play button is round, filled and 36 px, its box the same playing and paused; held by the e2e (computed styles and boxes read)"
      - "Given the waveform focused, a `role=slider` with an `aria-valuetext` saying the time, when Space, ← or →, Shift with ← or →, PageUp or PageDown, Home and End are pressed, then it plays or pauses, seeks 5 s, 30 s, 30 s, to the start and to the end, and `aria-valuetext` says the new time; a click or a drag on it seeks there; held by the e2e"
  - id: D165
    title: "A long wait shown where it happens: the Kitokey mark in the progress card while minutes are written, a model's fetch measured in its own button"
    module: shell
    state: accepted
    acceptance:
      - "Given minutes being written on this computer, when the step lasts more than 1 s, then D153's progress card shows the Kitokey mark (48 × 48, `aria-hidden`) leading its task line from 1.0 to 1.5 s, and none when the minutes arrive under 1 s; the mark's box is the same from its first frame to its removal and nothing above the card moves; after 8 s, and from the start under `prefers-reduced-motion: reduce`, the mark's `getAnimations()` is empty; the card is `role=status`, `aria-busy` true then false at the end, its text names the task and the time left; « Annuler » is an icon button with its accessible name and the tooltip on hover and focus; held by the e2e"
      - "Given a model to fetch, when its button is pressed, then the same box (± 1 px in x, y, width and height) becomes a `role=progressbar` whose `aria-valuenow` rises, with an `aria-label` naming the task and the bytes beside; at rest the button's label is at most 28 characters, the size in its `.says`; at 420 px nothing overflows its card; held by the e2e"
      - "Given a transcript being redone, when the engine reports a position, then D153's track is filled by it; when it does not, the first criterion applies; held by the e2e"
  - id: D166
    title: "A cold start never flashes white: the window paints the canvas colour of its theme from its creation, before WebKit draws"
    module: shell
    state: accepted
    acceptance:
      - "Given the main window's creation (its configuration or its builder) and `index.html`, when the shell's tests run, then the window's background is `--color-canvas` of the theme in force, light and dark, as `tokens.css` defines them, and `<html>` carries that colour inline before any stylesheet; held by a test of the shell comparing both with `tokens.css`. Which option of the module's Tauri version sets a window's background is the author's to confirm first; if none does, the author says so and stops (law 2)"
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

On 2026-12-08 at 14:45 the decider chose, on the auditor's validation page, among the design audit's revisions
(`kitokey-team/audit-2026-12-design/d158b/amend.md`, `decider7/revisions.md`, mocks `mocks/mocks.html`): the fitted
focus ring (option A), the empty state's first direction (the meeting becomes a page), the launch mark, the player of
§4b, the « already sent » chip as an icon alone, and the share glyph before « Partager »; the calling app's mark on a
meeting's row goes to the next framing. At 11:25 the same day the decider asked that the app's messages have one
fixed, drawn place (`d161/report.md`). This fourth amendment adds them: D159 gains three criteria, D161 to D166 are new.
The auditor sizes them (2026-12-08, from the code at main 3960691: D161's items 1, 2 and 4
4–6, D162 2–3, D163 2–3, D164 3–5, D165 3.5–4.5, D166 0.5–1, D159's additions 2.5–3.5), 17.5 to 26 in all. At the ratio the earlier
amendments kept (about two days of cycle for three author days), the framer proposes that the appetite grow by
15 days, the circuit breaker moving from 2026-12-22 to 2027-01-06; the appetite is the decider's, and their approval
of this change is the gesture.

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
| d158b §5; decider7 3, 6 | D159 (amended) | the row's ring, the « already sent » chip, the share glyph | +2.5–3.5 d |
| d161 §4 items 1, 2, 4 | D161 | d161 defects 1, 2, 3, 5 | 4–6 d |
| decider7 7, mocks §2b | D162 | the focus ring's box | 2–3 d |
| decider7 4, d158b §6 | D163 | the empty state | 2–3 d |
| decider7 5, mocks §4b | D164 | the player | 3–5 d |
| d158b §2–§4 | D165 | long waits | 3.5–4.5 d |
| d158b §1, decider7 1; coldstart | D166 | the launch: the canvas from the first frame | 0.5–1 d |

Order: D144's sentence case, D145 and D153 first, then D155 (it touches every screen, so before D137's Store shots are made again),
then D160 (it moves the header and the redo dialog), then D144's hybrid bar and tooltip (it needs the bar D160 leaves), then D157 (its check then guards the rest), D146, D147, D154 and
D158, then D148, then D149–D152, D156 and D159.

Amended on 2026-12-08 for D161–D166: D161's second criterion first (a failure said and erased in 5 s is an
accessibility defect), D162 with D155's third part (same rules, same files, as the auditor advises), then D159's
additions, D165 (it builds on D153's card), D164, D163 (its picture rhymes with D164's bars), D161's other criteria,
and D166, small, whenever a slot frees.

The decider decided on 2026-12-06 that the v1.0.0 tag waits for the whole cycle, D144 to D160, and the same evening
that every item of the design audit goes before the tag; the 2026-12-08 amendment puts D161 to D166 in that cycle, so
the tag waits for them too. At the circuit breaker (2027-01-06) the cycle is re-planned: what is not done is carried, and the tag still waits for it.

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

Amended on 2026-12-08, by the coordinator's choice on #1555 and the decider's approval of this change: criterion 2's
placeholder holds the place only for a meeting whose transcript has no turn. When the meeting has turns, the turns hold
the waveform's place before its data, at its height, and the waveform fades into them over `--d-base`. The fade, the
height check and the reduced-motion rule are unchanged. Why: the turns are real content, already read, of the final
size, and a skeleton stands for content not there yet (NN/g, « Skeleton Screens 101 »,
https://www.nngroup.com/articles/skeleton-screens/); drawing one over them would hide them for the first read of the
peaks, measured at 2.45 s (WAV) to 4.26 s (FLAC) for a 1 h meeting on two tracks (release build, 16 cores, warm disk
cache). Computing the peaks once, when a meeting is recorded, goes to the next framing (#1564). Appetite and order unchanged.

### D159
Today every mark of a meeting's row is the same grey, the padlock included. No new colour: the roles exist. WCAG 2.2
SC 1.4.11 holds: against the sidebar, the selected row (13 % accent over the surface) and the canvas, the lowest ratio
is 4.42:1 (private on the selected row, light), the others 4.48 to 10.43 (accessibility review, ines, 2026-12-06,
computed from main's `tokens.css` and `window.css`). SC 1.4.1 holds because each state has its own shape (padlock,
triangle, dot), and SC 1.1.1 by the marks' existing `aria-label`. The recording pulse lasts as long as the recording:
SC 2.2.2 asks a way to pause moving content of more than 5 s; the operating system's reduced-motion setting is taken as
that way, a reading kept here with its condition (opacity only, no flash, 1 s or slower, so SC 2.3.1 is far off).
Accent stays for what can be pressed, the voices' blue and teal for who spoke.

Amended on 2026-12-08, by the decider's choice of 14:45 and their approval of this change (`d158b/amend.md` §5,
`decider7/revisions.md` items 3 and 6). A making shown in words on the row becomes a ring that fills, as Linear's status
icons do (product knowledge, not re-captured); its share done is said only if the listing carries one (the auditor's
sizing assumes it does, else M). The « already sent » line under the bar becomes a chip with the cloud glyph alone:
its tooltip must open on keyboard focus too, so the chip is focusable and the native `title`, never shown on focus,
is refused (APG Tooltip). « Partager » keeps its word, as every leader does (Google Docs, Notion, Granola, Otter,
Fireflies), and gains the platform's share shape; today's `share-2` (three linked nodes, window.js:4229 at
39606911) is Android's. The cloud glyph of the chip stays distinct from it: what left, not the act. D144's bar is
otherwise unchanged. Left out: a destination's brand mark on the row (`d158b` §5, no destination stored there).

### D160
The decider's screenshot of 19:49: « Refaire ▾ » in the header and a model menu in each card's line, a third control
revealed. The decider decided on 2026-12-06 that D160 supersedes criterion 5 of D93 (cycle 10), their own of 2026-11-13,
which put the model as a choice on the page itself: the model is chosen in the redo dialog, opened from the card. What
D93 required beside it stays — a confidential meeting offered local models alone, nothing started by a choice. Leaders:
Notion AI's meeting notes retry the summary from the notes block itself, in one place; Fireflies offers it in two, a menu by the meeting's title and a control above the summary, which is Kitokey's confusion today (audit §2, both sourced). Granola's and Otter's pages could not be read and are not cited.

### D161
The decider asked on 2026-12-08 that the app's messages have one fixed, drawn place. The auditor found five places
for the toast's one component (`placeToast()`, window.js:1505 at 39606911), a failure said by the toast under a check
mark and erased after 5 s (window.js:2748), an undo that lives 5 s with no pause and no close, three looks for one
kind of persistent state, and a making that ends unsaid when its meeting is not the one shown (`d161/report.md` §2).
Convention: the GNOME HIG puts a toast « towards the bottom of their parent window… horizontally centered », and
AdwToast « always ha[s] a close button »; Apple's HIG: « Use an alert — not a notification — to display an error
message »; WAI-ARIA APG Alert: « avoid designing alerts that disappear automatically » (sources in `d161/sources.md`,
fetched 2026-12-08). Leaders: Gmail's and Nautilus' undo toast sits in one spot (product knowledge). The pane, not the
window, centres it, so the sidebar does not push it off. Kept: items 1, 2 and 4 of the audit's §4. Left out: one banner
component and slot for the three persistent states (item 3, M), to *Later* unless the decider grows the appetite for
it; an activity list (item 5), one person and few tasks at a time. Inline notes beside their cause, modal
confirmations and desktop notifications are right today and unchanged.

### D162
The decider found the 2 px ring set 2 px off a word with no shape of its own (a tab, a ghost button, a row) a floating
frame (`decider7/revisions.md` item 7, mocks §2b). Option A, chosen: the ring follows a shape the control really has,
Apple's family (the ring follows the control) and libadwaita's (the ring inside the widget). The tint is no indicator
(1.12:1 against the surface); the 2 px accent ring is, 5.84 to 6.55:1 light and 7.03 to 8.76:1 dark (computed from
`tokens.css`), so WCAG 2.2 SC 2.4.7, 2.4.11 and 2.4.13 hold. It supersedes D155's « 2 px offset » for the controls
without a shape; the rest of D155 stands, and D162 can be delivered with D155's third part. Option B (a two-tone halo,
Fluent 2, Radix) stays the fallback if a case of A fails in the WebKit e2e. Left out: an animated ring.

### D163
The decider refused the first picture and chose the first of two new directions (`decider7/revisions.md` item 4,
mocks §10): the player's two-voice bars flow into a minutes card marked K, once, then rest (D126's convention). The
pattern is AdwStatusPage's and ContentUnavailableView's: a picture, a title, a description, actions (`d158b/amend.md`
§6). D150's « Enregistrer » stays the one primary action; the example moves from D155's ghost to a secondary button
beside it, as the pattern draws two actions. The app only: kitokey.com's band is another project's.

### D164
The decider preferred the bars of the accepted v5 (`wave()`: 3 px columns, 2 px apart) and of the live site (« Vous »
above a centre line, « Les autres » below), joined in mocks §4b (`decider7/revisions.md` item 5). `role="slider"` and
the waveform exist (window.js:4027 and :2346 at 3960691, per the auditor); the upper size holds if the peaks are not
kept per voice, which the author checks first. The keys are the media player's convention (YouTube, Apple Music, the
APG slider). Left out: speed and skip-silence controls.

### D165
A wait over 10 s that cannot be measured shows the mark and the time left; one that can is measured where it was
asked, in the button pressed (NN/g's thresholds; Apple HIG *Progress indicators*: « When possible, use a determinate
progress indicator »; `d158b/amend.md` §2–§4). Leaders: Granola and Otter show a generic spinner and « Generating
notes… » with no time left (product knowledge), the weakness avoided; the App Store and GNOME Software turn the
button into its own progress. The mark's dot rests after about 7 s, so WCAG 2.2 SC 2.2.2 is not reached; the track and
the time left carry the progress. The fetch's progress assumes the shell already emits it (else 1 day more). It also
keeps a fetch button's label from wrapping at 420 px. The audit proposed these waits as an amendment of D158; D158 was
already held when they were chosen, so they are a deliverable of their own, D158 unchanged. Left out: a looping logo,
a Lottie runtime, streamed minutes.

### D166
The decider chose a Kitokey mark at launch only when the window is not ready after 300 ms (`d158b/amend.md` §1, from a
counter-study of desktop launches: Apple HIG *Launching*, Windows' optional splash, Slack, Discord, Teams, GNOME). The
rule was fixed before the measure (`audit-2026-12-design/coldstart/RUN-coldstart.md`). The measure (partial
`i-aud-coldstart-3960`, main 39606911, 2026-12-08 15:18, 60 launches): from the process's start to the list drawn, the
release build's medians are 333 ms with no meeting, 382 with 50, 493 with 500, 473 with the page cache evicted, 428 on
2 cores and 421 with software rendering; none of the 60 passed 1 s. About 240 ms go before the webview's origin
(WebKit's start, 318 to 329 evicted), then 89 to 251 ms from the origin to the list drawn (255 at most in 30 release
launches). The mark lives in the page, so its 300 ms delay starts only at the webview's origin: in no launch would it
have shown. The auditor corrected their own rule on that reading: code for a state nobody sees; NN/g's *Progress
indicators* shows an indicator only past about 1 s. The decider's choice is therefore held without a mark: the case it
waited for does not happen. What remains is the first frame: D166 paints the canvas colour from the window's creation,
so a dark launch never shows a white frame before WebKit (`d158b` §1, the proposal's first step).
Reserves, none of which turns the reading: the eviction is not proven (`fincore` read -1), software rendering is not
confirmed (the renderer is masked), the machine's load outside the queue is unknown. Seen beside it, not a defect: the
release build starts no faster than debug, since the cost is WebKit and drawing the rows; to watch at 500 meetings.
Left out: the launch mark itself (*Later*), a full-screen splash, a looping animation.

## Carried from cycle 13

Cycle 13 closed early on 2026-12-07 and carried nothing: D121, D137, D142 and D143 were accepted there. D121 was
accepted without the design audit's F4 criterion, so it goes to D155, as this section said it would. D137's shots are
made again after D144, D145 and D155, before the next submission (*Later*). The Store deliverables (D102, D134, D139,
D140) were deferred: they wait on Partner Center's and Apple's validations, outside the team, and come back under their
ids by a re-framing once given.

## What needs a person

| Deliverable | Who | The literal gesture | At the closure, 2026-12-13 |
|---|---|---|---|
| D147 | a person with Orca | press « ? » on the window: Orca says the dialog's title and « Fermer » | Not done: the decider moved it to the end of development, once it is stable |
| D148 | the decider | approve the pull request touching `.github/` (CODEOWNERS) | Done: #1573 approved and merged |
| D148 | the coordinator | after each merge touching `ui/` or `design-system/`, republish `modules/shell/design-system/project/` to Claude Design | Standing, after each such merge |
| D146 | a person on a 200 % monitor | open a meeting, press Ctrl + twice: nothing cut (the e2e runs at scale 1 only) | Not done: the decider moved it to the end of development, once it is stable |
| D166 | a person | record the screen through a launch in the dark theme: no frame of it is white | Done by the decider (*Closure*) |
| D161 | a person with Orca | make a version current, Tab to the toast's « Annuler » and press it: Orca reads the toast, and it is still there | Not done: the decider moved it to the end of development, once it is stable |

## Out of scope

`window.css` migrated to tokens screen by screen beyond the ratchet; « Nouveau ▾ » import and drop; the celebration
screen; Outlook in dates; GNOME high contrast and `forced-colors`; signing off axe's « to a person » contrasts (F9);
the journey 8 jump to Settings after Ctrl+R (an issue if reproduced); D104 and D105 (deferred in cycle 13); from the
design audit, a new palette, new illustrations and a dark theme rework.

## Later

D137's Store shots made again after D144, D145 and D155, before the next submission. D102, D134, D139 and D140, once
Partner Center and Apple validate the accounts. Follow GNOME's text size at start; a zoom kept across restarts; high contrast; F9's contrasts computed and recorded in
`look.rs`; a second keyboard probe for Refaire ▾, Partager ▾ and Settings' tab arrows (audit §8).
From the 2026-12-08 amendment: D161's one banner component and slot (`d161/report.md` §4 item 3, M), unless the
decider grows the appetite for it; the calling app's mark on a meeting's row (Zoom, Meet, Teams), low gain by the
decider's word, and it would need the app stored with the meeting, which is deliberately not logged today
(main.rs:808): reopen it with that privacy question; a destination's brand mark on a sent meeting's row; the launch mark (`d158b` §1), to reconsider if the same probe,
run again, measures a start over 1 s.

## Open questions

**Blocking:** none. Answered by the decider on 2026-12-06: the appetite (5 days), D148's access (no secret in CI; the
coordinator republishes), the tag (it waits for D144–D152).

**Not blocking:**
- M6's card names (D145): « Auto, sur cet ordinateur » and names by role, *framer, to confirm*.
- The appetite of the 2026-12-08 amendment: 15 days proposed, *framer, to confirm*.

## Closure

**Closed early, 2026-12-13**, 24 days before its end, at the coordinator's request, under the decider's standing
decision of 2026-10-29: dates are estimates, and a cycle whose deliverables are all delivered is closed and the next
one accepted. The decider's approval of this pull request is their word for this closure. Outcome **completed**: every
deliverable is accepted from its records (`nstack deliver --write-states`). Closed by marc.

**Delivered and accepted (23 of 23)**: from their records. Each line says only what the records did not prove. The
decider moved the Orca rows (D147, D161, and the screen-reader rows elsewhere) and the 200 % row (D146) to the end of
development, once it is stable: they stay below and in *What needs a person*, and do not hold this closure.

| | Deliverable | Its pull requests | Not proven |
|---|---|---|---|
| D144 | Hybrid action bar, sentence case | #1525, #1587 | No screen reader (Orca) heard « Plus d'actions », « Confidentielle » or « Copier le compte rendu » (#1587, S6); GNOME only (#1525, #1587) |
| D145 | No technical word on Kitokey's face | #1527, #1530, #1534 | Names and descriptions read from the DOM, never by Orca; Apple's transcription and `speech_fetch` held by a words test only, never reached on Linux (#1534) |
| D146 | The text grows | #1551 | Not looked at on a 200 % monitor (#1551, F3) |
| D147 | The keyboard keeps its place | #1552 | Orca not heard on « ? » (#1552, S5) |
| D148 | The design system is the code's | #1573 | The export's check does not run on Windows (cfg unix): Linux's module checks hold it (#1573) |
| D149 | Settings › Écoute et rédaction as v5 | #1592 | WebKitGTK only; at 1440 px the cards are narrower than v5 draws them (#1592) |
| D150 | One primary action per empty state | #1536 | v5's « Ouvrir le dossier » left out: no command opens the meetings' folder (#1536) |
| D151 | The small words agree | #1537 | Its look (F4) seen only on the attest's shots, never driven by hand (#1537) |
| D152 | A meeting's header and text as v5 | #1541 | Under 840 px no check pins the layout (mutant m9 survives) (#1541) |
| D153 | A running step as the progress card | #1528 | — |
| D154 | One tab component | #1535 | The 2 px line 1 px under the divider seen by eye only (mutant t6 survives, by the coordinator's choice) (#1535) |
| D155 | One button family, one focus ring | #1532, #1544, #1556 | Orca not heard on « Écouter » / « Pause » (#1556, P6); the match with v5 rests on the auditor's audit (#1532, #1544) |
| D156 | Motion, radii, disclosure from the tokens | #1539 | Read from computed styles, not shots; reduced motion held by its pinned rule, never watched (#1539) |
| D157 | Nothing drawn over anything else | #1533 | Rings measured only where the run holds the focus; the palette's dialog grid held by no check (mutant m6) (#1533) |
| D158 | Content arrives in place | #1555 | No person watched a 1 h meeting open (A7); the peaks' first 2.45–4.26 s held by no check (#1564) (#1555) |
| D159 | Colour only for a state | #1584 | No screen reader heard the cloud chip; the 420 px tooltip measured in French only (#1584) |
| D160 | One way to redo | #1529, #1531 | Orca not heard on the cards' controls or the chip; axe's `aria-valid-attr-value` on the bar's menus left to a person (#1529, #1531) |
| D161 | Each kind of message in one place | #1582 | Orca not heard on the toast (c2h); WebKitGTK only; the toast's contrast computed from tokens (#1582) |
| D162 | The focus ring fitted to each control | #1579 | Windows forced colours never shown; ghost button, tab and row judged by eye (S3) (#1579) |
| D163 | The empty pane in one picture | #1593 | Its own reduced-motion rule held by no check (mutant mE13 equivalent); its look judged by eye (S4) (#1593) |
| D164 | The player as v5 | #1584 | The fixture's audio is flat: the columns seen at their minimum height only (#1584) |
| D165 | A long wait shown where it happens | #1572, #1576 | Orca not heard on the progress or the mark's card (S9, R9); the `ollama pull` path left out (#1572, #1576) |
| D166 | A cold start never flashes white | #1570 | macOS and Windows not run; a Settings theme other than the system's not checked before `data-theme` is set (#1570). Its first frame in the dark theme: seen by the decider (below) |

**D166's human row (S5)**: the decider watched Kitokey launch in the dark theme themselves, around 2026-12-11, and saw
no white frame; they confirmed it to the coordinator on 2026-12-13. That is the answer for its criterion.

**Deferred**: none. **Carried into cycle 15**: nothing; *Later* above is the next framing's.

**Success criteria moved**: none recorded at this closure.

**Due at this closure**: none (`nstack plan`, C10). ADR-0020's criterion reads **2026-12-31**, ADR-0022's 2027-01-31.

**Documents brought current:** the design system's READMEs (`modules/shell/design-system/README.md` and its
`project/README.md`), with D148 (#1573), D149 (#1592), D153 (#1528), D155 (#1544), D156 (#1539), D157 (#1533), D161
(#1582), D162 (#1579) and D165 (#1572, #1576); the Store listing in plain sentences (#1459). The front page and the
module map did not change: no module was created or moved. Cycle 15's file, started by this pull request.
