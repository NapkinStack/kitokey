# D201 — the formats, drawn before they are built

**Drawn** 2026-12-15, first round · **Status**: drawn by D201's author, for the decider to read in its pull request
([cycle 18, D201](../../cycles/18-kitokey-tells-the-voices-apart.md#d201) and [D130](../../cycles/18-kitokey-tells-the-voices-apart.md#d130))
· **Frozen**: these drawings are not kept up to date. What the decider accepts becomes D130's layout; once built, the
window and its screenshots are the truth. A new round is a new folder.

```mermaid
flowchart LR
    L["The list<br/>yours, then the six built in"]:::screen
    L -->|"New format · Edit"| E["The editor<br/>name, 1–6 sections, actions"]:::screen
    E -->|"Save, refused"| R["The refused field<br/>said under it, focus there"]:::warn
    R --> E
    E -->|"Save"| L
    L -->|"⋯ › Delete…"| D["Confirmation<br/>Cancel focused"]:::warn
    D -->|"Delete"| L
    L -->|"⋯ › Hide · Show"| L
    L -->|"⋯ › Use by default"| L
```

**Legend** — blue: a screen · amber: a screen that stops the person before something is lost or refused. The arrows
are the person's gestures; « Refaire… » already offers what the list keeps (#1340).

| # | Board | What the person sees, and can do |
|---|---|---|
| 1 | [The list](1-formats-fr-light.png) · [dark](1-formats-fr-dark.png) · [English](1-formats-en-light.png) · [dark](1-formats-en-dark.png) | Settings › Écoute et rédaction › Formats: « Les vôtres », then « Intégrés » in minutes/v5's order; the default marked by a chip; « Modifier » on one's own, the rest under ⋯ (« Utiliser par défaut », « Dupliquer », « Supprimer… » or « Masquer »); a hidden one folded under « 1 masqué » with « Afficher »; « Nouveau format » |
| 2 | same image | The editor, a dialog as « Refaire le compte rendu » is: a name; one to six sections, each a title and what it holds, moved by ↑ ↓; « Cette section porte les actions », one radio group; the information banner on judging a person; « Enregistrer le format » |
| 3 | same image | The confirmation before a delete (PDR-0008: « Annuler » focused, « Supprimer » destructive); no format of one's own yet; a refused name and an empty section, each said under its field |

Prior art: built-in templates by meeting type, a person's own made of named sections with one instruction each, one the
default, a change of template writing the summary again — Granola, Fireflies, tl;dv, Jamie, as
[cycle 18, D130](../../cycles/18-kitokey-tells-the-voices-apart.md#d130) cites them. The limits (a name of 40
characters, one to six sections, a section's text of 200) are `src/formats.rs`'s (#1324). The note on judging a person
warns and never refuses (the coordinator's choice of 2026-11-27, #1309). What this drawing adds is in its yellow notes,
for the decider to accept or amend.

[`board.html`](board.html) is the boards' source. It reads the shell's own `ui/tokens.css` and `ui/components.css`, so
its colours, chips, buttons, banners and dialog are the design system's. The images are rendered from it at 1280 px wide
(`chromium-browser --headless --screenshot`; `?dark` for the dark theme, `?en` for English).
