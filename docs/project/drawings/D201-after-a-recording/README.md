# D201 — after a recording, drawn before it is built

**Drawn** 2026-12-15, first round · **Status**: drawn by D201's author, for the decider to read in its pull request
([cycle 18, D201](../../cycles/18-kitokey-tells-the-voices-apart.md#d201)) · **Frozen**: these drawings are not kept
up to date. What the decider accepts becomes D202's layout; once built, the window and its screenshots are the truth.
A new round is a new folder.

```mermaid
stateDiagram-v2
    direction LR
    [*] --> Asked: recording stops, the call's track holds speech, the step on
    [*] --> NotAsked: step off, or no speech on the call's track
    Asked --> Answered: 2 to 20
    Asked --> One: 1
    Asked --> Ignored: no answer
    Answered --> Told: the transcript complete, the step runs
    Answered --> Failed: the step fails
    Failed --> Told: Try again
    Told --> Answered: Change the number
    One --> Answered: Change the number
    Ignored --> Answered: Give it later, in the meeting's details
    NotAsked --> [*]
```

**Legend** — each box is what the meeting's page shows about the voices; an arrow is the person's gesture or a step
ending. Every state keeps the transcript and the summary: the summary never waits for the voices
([PDR-0011](../../../pdr/0011-diarization-is-an-engine-the-person-chooses-like-the-others.md), amended 2026-12-14).

| # | Board | What the person sees, and can do |
|---|---|---|
| 1 | [Just stopped](1-after-fr-light.png) · [dark](1-after-fr-dark.png) · [English](1-after-en-light.png) · [dark](1-after-en-dark.png) | The progress card draws the chain as joined pills — Transcription, Voix, Compte rendu —, each with its state in words and an icon. Under it the question « Combien de personnes vous parlaient ? », *sans vous compter*, answered in one gesture: 1 · 2 · 3 · 4 · 5+. A region of the page, never a dialog |
| 2 | same image | Answered « 3 »: one line, « 3 personnes vous parlaient. Modifier ». « 5+ »: a number field in the same place, focused |
| 3 | same image | Done: three green pills; the call's lines read « Voix 1 », « Voix 2 », « Voix 3 », each also marked by a shape; a line no turn covers keeps « Les autres » |
| 4 | same image | Naming a voice (D113's field): « Toutes les lignes de cette voix (12) » checked by default when the line has a voice |
| 5 | same image | Ignored (the question stays, the lines keep « Les autres »), failed (a warning banner with « Réessayer »), and an engine that ignores the number (« Ce moteur ne tient pas compte du nombre de voix ») |
| 6 | same image | Settings › Écoute et rédaction › « Après un enregistrement »: the same three pills, the voices step a switch, on then off |

Prior art, as the decision records it: anonymous voices split by an engine, the number of people given if one cares,
a voice renamed once for all its lines — Otter, Fireflies, Descript, pyannote's `num_speakers`
([PDR-0011, *Prior art*](../../../pdr/0011-diarization-is-an-engine-the-person-chooses-like-the-others.md)). The question's
form is PDR-0011's criteria: `role="status"`, no focus taken (WCAG 2.2 3.2.2, 4.1.3), a radio group (WAI-ARIA APG),
44 px targets. What this drawing adds is in its yellow notes, for the decider to accept or amend.

[`board.html`](board.html) is the boards' source. It reads the shell's own `ui/tokens.css` and `ui/components.css`, so
its colours, chips, buttons and banners are the design system's. The images are rendered from it at 1280 px wide
(`chromium-browser --headless --screenshot`; `?dark` for the dark theme, `?en` for English).
