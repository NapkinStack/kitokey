# « Report a problem »: the reasons, and what leaves

**Accepted** 2026-12-24, with the boards 24 to 29 of [this folder](README.md). This list is the one D269 builds.

| Code | French | English |
|---|---|---|
| `told.voices_mixed` | Les voix sont confondues | The voices are mixed up |
| `told.words_wrong` | Des mots sont mal transcrits | Some words are transcribed wrongly |
| `told.words_missing` | La transcription est vide ou incomplète | The transcript is empty or incomplete |
| `told.summary_wrong` | Le compte rendu contient une erreur | The summary contains a mistake |
| `told.summary_incomplete` | Le compte rendu est incomplet | The summary is incomplete |
| `told.sound_missing` | Il manque du son | Some sound is missing |
| `told.screen_other` | Autre chose ne va pas à l’écran | Another problem on the screen |

A mistake and a gap are two reasons, because their causes are looked for in different places. One or several are ticked.
`told.words_missing` is the only way an empty transcript is told: no automatic report detects it.

**What leaves**: the time it was told; the type `told`; the codes of the reasons ticked; Kitokey's version, the system, the
memory; one model per step made for this meeting (transcription, voices, summary), each only when it is on Kitokey's signed
list. A step that was not made has no line. No program, end, place in the code, number of times or graphics card; nothing
of the meeting, its date included.

**What it does**

- It sits in the meeting's « ··· » menu, before « Move to trash »; in a version with no address, it is not there.
- « Send » waits for a reason. What leaves, and the host, are shown before the press and follow each box.
- Sent: the dialog closes and a message says it. Offline: it is kept and leaves by itself, even with the automatic sending
  off, since the person pressed « Send ». The switch in Settings is neither read nor changed.
- Not drawn: the report then becomes Settings' « Last report », like any report sent.
