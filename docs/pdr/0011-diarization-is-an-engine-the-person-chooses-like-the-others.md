# PDR-0011 — Telling the voices apart is an engine the person chooses, like transcription and the minutes

> The framework's words: `.nstack/handbook/glossary.md`. *Diarization*: telling apart the voices of one
> recording, « who speaks when », without knowing who they are.

- **Status**: Accepted — by the decider's approval of #1662, 2026-12-14. Proposed on the decider's direction of 2026-12-14 (diarization matters, not necessarily automatic
  nor local, handled like the other engines), relayed by the coordinator the same day, written here by marc
  (cycle 17, D190). The decider's approval of the pull request that carries it accepts it, the forge recording its
  day.
- **Date**: 2026-12-14
- **Amended, 2026-12-14**: decisions 2 and 4, and the criteria they carry, after D191 (#129,
  [the four embeddings](https://github.com/NapkinStack/kitokey/issues/129#issuecomment-7706417473),
  [the processor read as the median](https://github.com/NapkinStack/kitokey/issues/129#issuecomment-7706464171)):
  every local embedding met the threshold with the exact number of voices and none without it, and sherpa-onnx
  takes no range. Telling the voices becomes a step of its own after transcription; the number, an exact one or
  nothing, is asked after the stop, never before, and given runs that step alone on the recorded audio, never a
  transcription again; « Auto » separates once it is given. The decider left the experience to the coordinator
  that day (« the most natural choice, without friction »); written by marc on the coordinator's call and lina's
  two reviews of ADR-0023 (#1671). `transcript/v1` does not change: the voices are a new contract, `voices/v1`
  (ADR-0023). The decider's approval of that pull request accepts it. Everything else is unchanged.
- **Amended, 2026-12-18**: decision 1 and the first criterion, on the decider's word of 2026-12-18 in their
  conversation with the coordinator: « Auto » is gone; the voices' engine is chosen as the two others, « On this
  computer » by default, its model menu opening on « Recommended », or « Online service or your server »
  ([PDR-0012](./0012-an-engine-is-chosen-in-two-places-the-same-way-everywhere.md)), and the first run asks no engine
  question ([PDR-0013](./0013-the-first-run-is-three-screens-and-kitokey-gets-ready-by-itself.md)). Where this record
  says « Auto », read « On this computer », « Recommended ». Everything else is unchanged.
- **Amended, 2026-12-22**: decision 6 and the criterion on the warning, decided by the decider in their conversation
  with the coordinator: the online service for the voices is any one the person sets up, as for transcription (PDR-0012
  decision 2, cycle 19's D239 and D240). The warning names the address the sound goes to; it no longer says where the
  service is hosted, which Kitokey cannot know of an address typed by the person. What follows from it is the framer's,
  to confirm: decision 4 and the criteria on the question and on a quit, so that no meeting's sound leaves without a
  gesture on that meeting. Everything else is unchanged.
- **Amended, 2026-12-24**: decision 5, the third line of *Out of scope* and two criteria, decided by the decider in their
  conversation with the coordinator (cycle 20's D252, D253 and D255): Kitokey may propose a name for a voice, with the line
  of the transcript it was read in; the person confirms it. Everything else is unchanged.
- **Decision makers**: the decider, `@napkinstack-admin`
- **Modules affected**: `shell` (Settings, the first run, a meeting's page), `transcription` (a step that tells
  the voices of the call's lines). No contract changes: `transcript/v1` keeps `voice` and `given` as they are; the
  voices a step tells are a new contract, `voices/v1` (ADR-0023, amended 2026-12-14).

> The PDR describes **what the product must do and why**, never its implementation. The interface behind it is
> the ADR that D190 writes next.

```mermaid
flowchart LR
    T["The call's track<br/>« Les autres »"]:::in --> E{"Engine for<br/>the voices"}:::ask
    H["Number of voices<br/>(optional)"]:::in -.-> E
    E -->|"Auto: on this computer"| L["Voix 1, Voix 2…<br/>on each line"]:::out
    E -->|"A service, chosen<br/>and warned"| L
    E -->|"Not separated"| O["« Les autres »<br/>as today"]:::out
    L --> N["A person names a voice<br/>(one line, or all its lines)"]:::person
    M["Microphone track<br/>« Vous »"]:::in --> V["« Vous », never split"]:::out
    classDef in fill:#1e3a8a,color:#fff
    classDef ask fill:#374151,color:#fff
    classDef out fill:#065f46,color:#fff
    classDef person fill:#7c2d12,color:#fff
```

**Legend** — blue: what goes in · grey: the person's choice of engine · green: what the transcript shows ·
red-brown: a person's gesture, the only source of a name. Dotted: a hint, never required.

---

## User problem

A person who records a call with four colleagues reads its transcript afterwards to find who promised what.
Kitokey tells two sides apart, « Vous » (the microphone) and « Les autres » (the call's sound): four people read as
one. Since D113 the person can give any line a name (« Qui parle sur cette ligne ? », one line or all the lines of
a voice), but every voice is « Les autres » until then, so naming a meeting means naming it line by line.

D187 (#129, 2026-12-14) measured a first local engine: it split each voice into many (0 exact counts of voices on 61
French calls). A person who saw that would trust no label. The choice of engine, and whether to separate at all,
has to be the person's, as it already is for transcription and the minutes.

## Goal

The call's voices are told apart — « Voix 1 », « Voix 2 » — by an engine the person chooses as they choose the
others, named only by the person, and nothing of a voice leaves the computer or stays on its disk without the
person's explicit choice.

## Out of scope

- **Which local model.** D191 measures two embeddings (#129); the ADR names how a model is configured. This PDR
  decides no model.
- **Remembering voices from one meeting to the next** (Otter, MacWhisper 16): a voiceprint is biometric data (GDPR
  art. 9); #1230 keeps none on disk. Any such feature is its own decision, by the decider.
- **Names guessed from the call's platform** (Granola), or given to a voice without the person (AssemblyAI's speaker
  identification): naming stays a person's gesture. *(Amended 2026-12-24: a name read in the words is proposed, decision 5.)*
- **Splitting the microphone's track** (a shared room microphone): later, if a user asks.
- **Live diarization during the call**: the voices are told apart after the call, as the minutes are written.

---

## Prior art

| Product / reference | Solution chosen | What we keep from it |
|---|---|---|
| Otter — *third-party source only, Otter's help centre not reached* ([summarizemeeting.com](https://summarizemeeting.com/en/faq/does-otter-ai-identify-speakers)) | Automatic split; a « Speaker 1 » renamed once is renamed everywhere; voices remembered across meetings | Rename once, everywhere. **Not** the remembered voices (#1230) |
| Fireflies, [How to change the names of speakers](https://guide.fireflies.ai/hc/en-us/articles/360020248198-How-to-Change-the-Names-of-Speakers) | In the call by its bot, names from the platform; an imported file gets « Speaker 1, 2… », renamed one or all, then the notes rewritten | Anonymous labels when no platform names them; rename one line or all its lines (D113 already does) |
| Microsoft Teams, [Rooms voice recognition](https://learn.microsoft.com/microsoftteams/rooms/voice-recognition) | Online: names from the accounts; in a room, voices enrolled in profiles, an organisation's licence | Names come from a person or an account, never from the sound alone. Enrolment is out of scope |
| pyannote, its own practice: [community-1's card](https://huggingface.co/pyannote/speaker-diarization-community-1) (`num_speakers`, `min_speakers`, `max_speakers`) and pyannoteAI's [features](https://docs.pyannote.ai/features.md) (`numSpeakers`, `minSpeakers`, `maxSpeakers`, a warning when not met) | The open reference: anonymous turns out; the number of voices an optional hint, exact or a range; told when the engine cannot honour it | Anonymous voices; the number an optional hint, exact (no range since 2026-12-14); said when ignored |
| Granola, [speaker attribution](https://docs.granola.ai/help-center/taking-notes/speaker-attribution) | « Me » / « Them » from the microphone and the system's sound, no split of « Them » | Kitokey's two tracks, which this decision splits further on the call's side only |
| MacWhisper, [automatic speaker recognition](https://macwhisper.helpscoutdocs.com/article/32-automatic-speaker-recognition-in-macwhisper) | On this computer or online (ElevenLabs, Deepgram), the person's choice; rename and merge | Local or online, chosen like any engine |

**The convention the user already knows**: voices split anonymously, the number of people given if one cares,
names given by a person (renamed everywhere at once). Where the market goes: local diarization in paid desktop apps
(MacWhisper), and voice memory as a paid option (Otter, MacWhisper 16) — which this decision leaves out.

---

## Options considered

| Option | What the user experiences | Cost | Chosen? |
|---|---|---|---|
| Do nothing | Four people read as « Les autres »; naming is line by line | 0 | No |
| Always on this computer, one model, no choice | Labels a person may not trust (D187: one voice split into many); no way out | An engine | No — the decider: « not necessarily automatic nor local » |
| Online only | Better published figures; every meeting's call sound leaves | A service and its key | No — Kitokey's promise, nothing leaves unless chosen |
| **An engine like the others** (below) | « Auto » here by default, a service on a warned choice, or not separated; a number of voices if one knows it | An engine group and a hint | **Yes** |

## Decision

1. **A third engine.** Beside « Moteur de transcription » and « Moteur de rédaction », Settings and the first run
   offer an engine for the voices, drawn as the others are (D122's cards): **« Auto »** first and by default, the
   engines on this computer, the services the person named, and **« Ne pas séparer les voix »**. In Settings'
   « Après un enregistrement », separating the voices is a step of the chain, as transcribing and writing the
   minutes are: « Auto » by default, « Ne pas séparer les voix » to turn it off. The minutes never wait for the
   voices (amended 2026-12-14). A meeting's « Refaire » offers the same choice for that meeting.
2. **« Auto » stays on this computer and sends nothing**, as for the other engines. It separates the voices with a
   local engine that met the threshold a spike measured on French calls (D191's, or a later one's), recorded in
   #129, and only under the hint it met it with: for D191's engines, the number of voices the person gave
   (decision 4). Until it is given, the lines keep « Les autres » (amended 2026-12-14). Until a local engine has met a threshold, « Auto » does not separate the voices and says so on its
   card; the person may choose a service.
3. **The call's track only.** The voices of « Les autres » become « Voix 1 », « Voix 2 »…; « Vous » is never split.
4. **The number of voices is asked after the call, never before, and never blocks** (amended 2026-12-14). Once
   the recording stops, the meeting's page asks « Combien de personnes vous parlaient ? », answered in one gesture:
   **1 · 2 · 3 · 4 · 5+** (« 5+ » then takes the exact number: the engine needs one; no range). It is asked only
   when the call's track holds speech and the chosen engine takes the number *(amended 2026-12-22: with an online
   service, whether it takes the number or not, since the answer is the gesture that sends the sound; framer, to
   confirm)*; a meeting transcribed before
   Kitokey dated its transcripts is not asked, its « Refaire » offers the number. **1** has nothing to separate:
   the lines keep « Les autres » and the question is done. **2 or more**
   tells the voices on the audio already recorded, in about a twentieth of the call's length on the processor
   (D191: 4.7 %), never transcribing again; the person may give or change the number later, with the same effect.
   Leaving the question unanswered hinders nothing. An engine that cannot take the number says so beside the
   question (« Ce moteur ne tient pas compte du nombre de voix »), and the voices are still separated. *(Amended
   2026-12-22: with an online service, the page says that it may tell another number, since Kitokey cannot know what every
   service does with it; framer, to confirm.)*
5. **Names come from a person only.** No name is ever sent to an engine as a hint. A voice is named by the person's
   gesture, one line or all its lines (D113, `given`), and kept across a redo where the line is found again (#1244).
   *(Amended 2026-12-24)* **Kitokey may propose a name; only the person gives it.** A proposal is a name said in the
   meeting, shown with the line it was read in; with no such line, nothing is proposed. It is read on this computer alone,
   by the engine that writes the minutes here, never by an online service. Until the person confirms it, it is shown as
   proposed and is in no file a name goes to, no minutes, no export and nothing sent. A name the person gave is never
   replaced nor questioned.
6. **Online is a warned, explicit choice.** Choosing a service says, before it is chosen, that the call's sound —
   the other participants' voices, personal data — is sent to that service, named by its address. *(Amended 2026-12-22:
   it was « named with where it is hosted ». The warning says what Kitokey knows, and that how long the sound is kept, in
   which country, and whether it trains the service's models are the service's own terms, which Kitokey cannot promise. A
   service that fails, tells no voice or refuses a long meeting is said plainly; the voices can then be told on this
   computer, on the person's gesture. No meeting's sound leaves without a gesture on that meeting since the service was
   chosen.)* No sound leaves for a meeting marked « Confidentielle »: it is made on this computer alone, as its
   transcript and minutes already are (D60).
7. **No voiceprint on disk** (#1230): a voice's embedding lives in memory while the engine runs and is never
   written, here or by Kitokey on a service's behalf.

---

## Expected behaviour

**Business rules:** a voice label is anonymous until a person names it; a name never leaves the computer through
diarization; the person sees where each engine ran (D186's « sur la carte graphique / le processeur » sentence
applies to this engine too).

**Acceptance criteria** *(the cycle that integrates the engine holds them; none is held by this record)*:

- [ ] Given Settings, when the engines are shown, then an engine for the voices is offered with « Auto » first and
  checked by default, the local engines, the services named, and « Ne pas séparer les voix »
- [ ] Given « Auto » with no local engine that met a spike's threshold, when a meeting is transcribed, then its lines
  keep « Les autres » and Auto's card says that the voices are not separated yet
- [ ] Given a recording that stops, whose call's track holds at least one segment and whose chosen engine takes the
  number, or is an online service (amended 2026-12-22), when its page opens, then it asks « Combien de personnes vous
  parlaient ? » with 1 · 2 · 3 · 4 · 5+ in one gesture, and the transcript and the minutes are made whether it is answered or not; otherwise nothing is asked
- [ ] Given the question, when it appears, then it is a region of the meeting's page, not a dialog, that takes no
  focus (WCAG 3.2.2) and is announced politely (`role="status"`, 4.1.3); its answers are a radio group with its
  legend (WAI-ARIA APG: one Tab stop, arrows inside), each target at least 44 px; « 5+ » opens a number field in
  the same place, focus moved there by the gesture; a hint under the legend reads « sans vous compter »
- [ ] Given a number given before the transcript is complete, when Kitokey is quit and opened again, then the
  number is kept and the voices are told once the transcript is complete; with an online service, on a gesture asked
  again after the restart (amended 2026-12-22)
- [ ] Given « Auto » with a local engine that met it only with the number of voices, when no number is given or
  « 1 » is, then the lines keep « Les autres »; when 2 or more is, then the voices are told without transcribing
  again (the transcript's file the same, byte for byte)
- [ ] Given an engine that separates, when a meeting of the call's track is transcribed, then each line of the call's
  track that a turn of the engine covers bears « Voix n », a line no turn covers is shown with no label, and no line
  of the microphone's track bears a voice
- [ ] Given a number of voices given, when the engine cannot take it, then the page says so and the voices are
  still told
- [ ] Given Settings' « Après un enregistrement », when it is shown, then separating the voices is a step of the
  chain with « Auto » by default and can be turned off; turned off, no question is asked
- [ ] Given a service chosen for the voices, when it is chosen, then the warning names the address, what is
  sent, and that the service's own terms apply, before the choice is kept (amended 2026-12-22); and a meeting marked
  « Confidentielle » sends nothing
- [ ] Given a name said in the meeting, when it is proposed for a voice, then the line it was read in is shown beside it,
  and one gesture confirms it or sets it aside (added 2026-12-24)
- [ ] Given a proposal nobody confirmed, when the meeting's names, its minutes, an export or a send are read, then the
  name is in none of them, and no online service was asked for it (added 2026-12-24)
- [ ] Given any run, when it ends, then no file under the meeting's folder or Kitokey's data holds an embedding
  (#1230), and no request to a service carries a name

---

## Success criterion

> We will consider this was the right call if **by 2027-03-31 Kitokey ships an engine for the voices on its three
> systems, « Auto » separates the call's voices on this computer with a model that met a spike's threshold (#129), a
> meeting of the bench is named by naming each voice once, and no name nor sound left the computer without the
> person's choice (the e2e's fake hosts, `docs/privacy.md`)**.

How it is observed: #129's spike lines, the shell's e2e, the release notes of the version that ships it.

If the criterion is not met: if no local model meets the threshold by then, « Auto » stays « not separated » and the
next framing decides between a better local pipeline (community-1 with VBx, Nemotron) and an online default — a new
PDR, since an online default would change Kitokey's promise.

---

## Removal condition

> This decision will be removed if **the call platforms give Kitokey each participant's sound or name directly**
> (a track per participant), in which case the voices need no engine.

---

## Impacts

- **Existing users**: from the update on, a new question appears after each recording whose call's track holds
  speech while the chosen engine takes the number (« Auto » by default); Settings' « Après un enregistrement »
  turns the step, and the question, off.
- **Modules and contracts**: `transcription` tells the voices in a step of its own; `shell` draws the engine, the
  question and the voices. `transcript/v1` is unchanged, its `voice` and `given` read as they are; the told voices
  are a new contract, `voices/v1`, in its own pull request under `contracts/` before the integration (ADR-0023).
- **Support and documentation**: `docs/privacy.md` « What leaves your computer » names each diarization service when
  one is offered.
- **Data**: `voices.json` holds the anonymous labels a step told, never a name nor an embedding; `speakers.json`'s
  `voices` keeps the names a person gave (`session-audio/v3`).
