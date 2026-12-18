# D218 — Kitokey ready by itself, drawn before it is built

**Drawn** 2026-12-18, first round · **Status**: drawn by D218's author from the mock-up accepted on 2026-12-18
(`1797583808-dbea`), for the decider to read in its pull request
([cycle 19, D218](../../cycles/19-kitokey-ready-by-itself.md#d218)) · **Frozen**: these drawings are not kept up to
date. What the decider accepts becomes the layout of D219 to D232, each citing the screen it builds; once built, the
window and its screenshots are the truth. A new round is a new folder.

```mermaid
flowchart LR
    F1["5 · first run 1<br/>downloads start"] --> F2["6 · first run 2<br/>sound checked"] --> F3["7 · first run 3<br/>ready, empty window"]
    F3 --> S9["9 · sidebar while<br/>models arrive"]
    S9 --> P11["11 · steps after<br/>a recording"]
    E1["1 · Settings › Engines"] --> M2["2 · minutes model,<br/>3–5 cards"] --> M3["3 · other models"]
    E1 --> T10["10 · a service<br/>to set up"]
    R4["4 · a meeting's<br/>Redo…"] --> M2
    R4 --> T10
    D8["8 · the download control"] -.- E1
    D8 -.- M2
    B12["12 · the recording bar"]
```

**Legend** — each box is a screen of `board.html`, numbered as its pictures; a plain arrow is the person's way from
one to the next; a dotted line, a control the screen holds.

| # | Screen | Pictures | What it settles |
|---|---|---|---|
| 1 | Settings › Engines | [fr](1-engines-fr-light.png) · [dark](1-engines-fr-dark.png) · [en](1-engines-en-light.png) · [dark](1-engines-en-dark.png) | Three blocks — transcription, voices, minutes —, two cards each; « On this computer » checked by default, its model said once; the voices drawn like the others; no « Refresh list » |
| 2 | Minutes model, step 1 | [fr](2-minutes-model-cards-fr-light.png) · [dark](2-minutes-model-cards-fr-dark.png) · [en](2-minutes-model-cards-en-light.png) · [dark](2-minutes-model-cards-en-dark.png) | 3 to 5 cards: name, size, speed, quality, one « Recommended » |
| 3 | Minutes model, step 2 | [fr](3-minutes-model-other-fr-light.png) · [dark](3-minutes-model-other-fr-dark.png) · [en](3-minutes-model-other-en-light.png) · [dark](3-minutes-model-other-en-dark.png) | « Other models »: the rest the engine offers; none for code; an id only under « Advanced »; one radio group, each whole row its label, a row drawn chosen and focused |
| 4 | « Redo… » | [fr](4-redo-fr-light.png) · [dark](4-redo-fr-dark.png) · [en](4-redo-en-light.png) · [dark](4-redo-en-dark.png) | PDR-0012's two cards, the meeting's engine checked; no address or key field: « Add a service… » goes to Settings |
| 5 | First run, 1 of 3 | [fr](5-first-run-1-fr-light.png) · [dark](5-first-run-1-fr-dark.png) · [en](5-first-run-1-en-light.png) · [dark](5-first-run-1-en-dark.png) | « Direction 1 » in the voices' and the accent's roles only; the downloads start here; recording already works |
| 6 | First run, 2 of 3 | [fr](6-first-run-2-fr-light.png) · [dark](6-first-run-2-fr-dark.png) · [en](6-first-run-2-en-light.png) · [dark](6-first-run-2-en-dark.png) | The sound checked, each line green once heard; no engine, confidentiality, sharing or after-a-recording question |
| 7 | First run, 3 of 3 | [fr](7-first-run-3-fr-light.png) · [dark](7-first-run-3-fr-dark.png) · [en](7-first-run-3-en-light.png) · [dark](7-first-run-3-en-dark.png) | The empty window: one primary, « Record » in the pane; the sidebar says the downloads |
| 8 | The download control | [fr](8-download-control-fr-light.png) · [dark](8-download-control-fr-dark.png) · [en](8-download-control-en-light.png) · [dark](8-download-control-en-dark.png) | To fetch, fetching, cancelled, failed, on disk, deleted after a confirmation: one box, never resized |
| 9 | Sidebar while models arrive | [fr](9-sidebar-models-arriving-fr-light.png) · [dark](9-sidebar-models-arriving-fr-dark.png) · [en](9-sidebar-models-arriving-en-light.png) · [dark](9-sidebar-models-arriving-en-dark.png) | Its line, share and stop; stopped, « Resume »; a meeting recorded meanwhile waits in words |
| 10 | A service « To set up » | [fr](10-service-to-set-up-fr-light.png) · [dark](10-service-to-set-up-fr-dark.png) · [en](10-service-to-set-up-en-light.png) · [dark](10-service-to-set-up-en-dark.png) | The card's form in place: address, key if asked, the service's model; checked before saved; its error a warning banner |
| 11 | Steps after a recording | [fr](11-steps-after-a-recording-fr-light.png) · [dark](11-steps-after-a-recording-fr-dark.png) · [en](11-steps-after-a-recording-en-light.png) · [dark](11-steps-after-a-recording-en-dark.png) | Each step named, in words and an icon, the time left |
| 12 | The recording bar | [fr](12-recording-bar-fr-light.png) · [dark](12-recording-bar-fr-dark.png) · [en](12-recording-bar-en-light.png) · [dark](12-recording-bar-en-dark.png) | A pill, 32 px icon buttons with tooltips and names, one primary « Stop », opaque with a soft shadow |

**Aligned on cycle 18's rules** (coordinator, 2026-12-18, against the accepted mock-up): a focused field takes the
design system's own focus rule (D205, `components.css`), not the mock-up's accent border with an inner stroke; the empty
window shows one primary action (D206), so the sidebar's « Record » is secondary there while the pane's is filled.

**Not in this round** (in the mock-up, not in D218's criterion): Settings › Formats, General, Recording, Sharing,
Privacy; the meeting's Share and Calendar.

Prior art: a download measured in its own button, cancel beside it — LM Studio, the Ollama app, the Mac App Store; an
engine chosen as a card per place it runs — Raycast AI, Granola; three first-run screens that end on the empty window —
Granola, Otter, Apple HIG *Onboarding*. Kept: the design system's components as they are. Left out: anything the
components do not already draw (no new token, no new colour).

[`board.html`](board.html) is the boards' source. It reads the shell's own `ui/tokens.css` and `ui/components.css`;
no colour value of its own. The pictures are rendered from it at 1280 px wide by `chromium-browser --headless`:
`?s=<screen>` for one screen, `?dark` for the dark theme, `?en` for English, `?still` with no transition (a picture never caught mid-way between the themes); then compressed losslessly.
