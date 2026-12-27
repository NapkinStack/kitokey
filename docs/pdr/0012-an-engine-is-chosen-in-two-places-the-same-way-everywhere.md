# PDR-0012 — An engine is chosen in two places, the same way everywhere: on this computer, or an online service or your server

> The framework's words: `.nstack/handbook/glossary.md`. *Engine*: where a step's work is done (this computer, or a
> service). *Model*: the AI chosen inside it (Whisper large-v3 turbo, Qwen3 8B).

- **Status**: Accepted — on the decider's word of 2026-12-18 in their conversation with the coordinator, on the
  decider's own review of the app (2026-12-18) and an independent UX audit of it the same day. Written by the
  framer of cycle 19. The decider's approval of the pull request that carries it records it.
- **Date**: 2026-12-18
- **Decision makers**: the decider, `@napkinstack-admin`
- **Amends**: [PDR-0011](./0011-diarization-is-an-engine-the-person-chooses-like-the-others.md) decision 1 and its
  first criterion (« Auto » first and by default); [PDR-0008](./0008-kitokey-speaks-the-colours-and-words-users-already-know.md)
  decision 5 and its prior art's « Auto » (below, *Decision* 5). Each carries a line saying so.
- **Modules affected**: `shell` (Settings › Engines, a meeting's « Refaire… », the first run). No contract changes.

> The PDR describes **what the product must do and why**, never its implementation.

```mermaid
flowchart LR
    S["A step: transcription,<br/>voices or minutes"]:::step --> W{"Where?"}:::ask
    W -->|"default"| L["On this computer"]:::local
    W --> O["Online service<br/>or your server"]:::online
    L --> R["Model menu:<br/>« Recommended » first"]:::local
    O --> A["Its address, its key<br/>(optional for a server)"]:::online
    A --> M["Its models"]:::online
    R -.->|"minutes only"| C["Model cards: 3 to 5,<br/>« Other models » below"]:::cards
    M -.->|"minutes only"| C
    classDef step fill:#374151,color:#fff
    classDef ask fill:#374151,color:#fff
    classDef local fill:#065f46,color:#fff
    classDef online fill:#1e3a8a,color:#fff
    classDef cards fill:#92400e,color:#fff
```

**Legend** — grey: the step and the person's question · green: this computer, the default · blue: a service or the
person's own server · amber: the minutes' second step, a choice among model cards. Dotted: the minutes only.

---

## User problem

A professional who records client calls opens Settings › Engines to check that nothing leaves. Each step offers
three cards, « Auto », « On this computer » and « Online service », where « Auto » and « On this computer » both mean
this computer; transcription draws them as a segmented control and the minutes as cards; « Today, Auto uses an
engine on this computer » is said twice; an orange « Key missing » shows on the first screen for a service never set
up, though a server of one's own needs no key; and `localhost:11434` appears under « Details ». In a meeting's
« Refaire… », every model of every service becomes a card: more than ten, « External engine » five times, code
models that cannot summarise among them (the decider's review, `redo_minutes`, 2026-12-18). The person reads a
technical catalogue where they wanted one answer: here, or elsewhere.

## Goal

A person chooses where each step runs in one gesture, the same way in Settings, in « Refaire… » and for the three
steps, and picks the minutes' model from a short set of cards that say what each one costs and gives.

## Out of scope

- Which local models: the signed list (ADR-0010) decides them. *(Amended 2026-12-22, decided by the decider: no longer
  the minutes' bench on one laptop; a known defect of quality that does not depend on the computer still keeps a model
  out, ADR-0025 decision 3.)*
- How the engines run and how their models arrive: [ADR-0025](../adr/0025-kitokey-runs-its-own-engines-and-fetches-their-default-models-itself.md).
- The first run's screens: [PDR-0013](./0013-the-first-run-is-three-screens-and-kitokey-gets-ready-by-itself.md).
- A confidential meeting written online (#1335): unchanged, it is made on this computer alone (D60).

---

## Prior art

| Product / reference | Solution chosen | What we keep from it |
|---|---|---|
| MacWhisper, Superwhisper — *product knowledge, not reopened 2026-12-18* | Local and cloud as two groups; models listed inside each, with size | Two places, models inside |
| LM Studio, « My Models » — *product knowledge* | One row per model: name, size, an action (download, use, delete) | The « Other models » list |
| Granola, [model selection](https://docs.granola.ai/help-center/getting-more-from-your-notes/understanding-model-selection-in-granola-chat) (PDR-0008's source) | One recommended choice by default | « Recommended » first, in place of « Auto » |
| NN/g, [The Power of Defaults](https://www.nngroup.com/articles/the-power-of-defaults/) (read 2026-12-18) | People « rarely utilize fancy customization features », « making it important to optimize the default user experience » | The default is this computer, its model recommended for the machine |
| Hick's law ([Laws of UX](https://lawsofux.com/hicks-law/)) and GNOME HIG, [drop-downs](https://developer.gnome.org/hig/patterns/controls/drop-downs.html) — *cited by the audit, not reopened* | Fewer options, faster choice; a long list in a menu, not as tiles | 3 to 5 cards; the rest a list |
| Apple HIG, [Modality](https://developer.apple.com/design/human-interface-guidelines/modality) (read 2026-12-18) | « Aim to keep modal tasks simple, short, and streamlined » | « Refaire… » acts and never configures: no address nor key typed there |

**The convention the user already knows**: here or in the cloud, then a model inside, the recommended one first.

---

## Options considered

| Option | What the user experiences | Cost | Chosen? |
|---|---|---|---|
| Do nothing | Three cards for two places; two shapes; a wall of cards in « Refaire… » | 0 | No |
| « Local » / « External / Custom » (the decider's first wording) | Two places, in jargon | Same as below | No: « External » and « Custom » are jargon (the audit) |
| **Two cards, « On this computer » and « Online service or your server »** | One choice, the same everywhere; the model inside | Settings and « Refaire… » redrawn | **Yes** |

## Decision

1. **Two cards for each step**, transcription, voices and minutes, in Settings and in a meeting's « Refaire… »:
   **« On this computer »**, by default, and **« Online service or your server »**. « Auto » is gone: what it meant
   is the model menu's first line, **« Recommended »**, chosen for the machine (a smaller minutes model on a computer
   with less memory, ADR-0025). The card in use is marked « Default » in « Refaire… ».
2. **A service or your server** takes an address and a key; the key is optional, since a server of one's own may
   need none. A service not set up says « To set up », never « Key missing ». Ollama is such a server, by its
   address, like any other (ADR-0025). *(Amended 2026-12-22, decided by the decider: this holds for the three steps, the
   voices included. Each proposes a few services and takes any other address; none is tied to one provider, and no
   benchmark of providers chooses them. A step proposes only services that do its work: OpenAI is not proposed for the
   voices, cycle 19's D239.)*
3. **The minutes' model is chosen in two steps**: where (the two cards), then a step of its own showing **3 to 5
   model cards**, each with its name, its size, its speed, its quality, and « Recommended » on one; every other model
   under « Other models », as a list. Models made for code are not offered. In « Refaire… », the current model is
   selected and « Change model » opens the cards' step.
4. **« Refaire… » never takes an address or a key**: a link opens Settings at the engine and comes back.
5. **Words**: « moteur » / « engine » names where the work is done, « modèle » / « model » the AI chosen inside it,
   as the products above say; the shape of a summary stays a « format ». No host name, address or file name is shown
   outside Settings' « Advanced » fold *(amended 2026-12-22: but where a person must know where their meeting goes: the
   field where they type an address, the warning read before a first sending, and the sentence that says what had left a
   meeting before it was said confidential, D60)*. *This amends PDR-0008 decision 5, which kept « modèle » for neither; the
   framer's reading of the decider's « model cards », to confirm with this record.*
6. **One shape per block in Settings**: the installed model said once; no minutes model offered in the
   transcription's block; the voices' block drawn like the two others.

---

## Expected behaviour

**When a newer model is recommended** *(added 2026-12-22, the coordinator's proposal, to confirm; cycle 19's D241)*: the one
on this computer keeps working until the newer one is whole. Settings say that a newer one is available, with its size;
it is downloaded on the person's gesture, never by itself, and the old file can then be deleted.

**Business rules:** the default is always this computer; nothing leaves until a service is chosen and its warning
read (PDR-0011 decision 6, as amended 2026-12-22); a confidential meeting is made on this computer alone.

**Acceptance criteria** *(cycle 19 holds them: D223, D224, D225)*:

- [ ] Given Settings › Engines, when it opens, then transcription, voices and minutes each show the same two cards,
  « On this computer » checked by default, its model menu opening on « Recommended »
- [ ] Given no service set up, when the second card is drawn, then it says « To set up » and no warning colour
- [ ] Given the minutes, when « Change model » is pressed, then 3 to 5 model cards show with name, size, speed,
  quality, one « Recommended », and « Other models » lists the rest, no model made for code among them
- [ ] Given « Refaire… », when it opens, then the meeting's current engine and model are selected, the same two
  cards are drawn, and no field asks an address or a key
- [ ] Given any screen but Settings' « Advanced » fold, when it is read, then it shows no host, address or file name,
  but for decision 5's exceptions (amended 2026-12-22)

---

## Success criterion

> We will consider this was the right call if **by 2027-03-31 the e2e's screens of Settings and « Refaire… » show
> the same two cards for the three steps, and no tester's or buyer's report says they could not tell where a step
> runs or could not choose the minutes' model**.

How it is observed: the shell's e2e screenshots; testers' answers on the Windows and macOS builds (the cycle that carries the testers' trials); issues.

Read at 20-kitokey-complete-for-the-stores's closure, 2026-12-27: missed so far. On macOS a trial was asked for (D140, #426)
and not answered, on Windows none was: no answer says whether a step's place is understood. The two cards on the e2e's screens were
not read for this: they need no tester, and are read at cycle 21's closure. The testers' part moves to the cycle that carries their
trials. Due, unchanged: **2027-03-31**.

Read at 21-kitokey-on-sale-on-the-mac's closure, 2026-12-27: met for the two cards on the e2e's screens, the one point read here. In run
52169839999 (#2012, whose `modules/shell` is main's at ba6d69d91), the screenshots show « On this computer » and « Online service or
your server » for the transcript, the voices and the minutes, in Settings and in « Refaire… ». The transcript's « Refaire… » was seen
only where its service had withdrawn the model, with a notice above the same two cards. The testers' part stays with the cycle that
carries their trials. Due, unchanged: **2027-03-31**.

If the criterion is not met: the cards' step is read again with the testers' words, by a new PDR.

---

## Removal condition

> This decision will be removed if **Kitokey offers one engine per step only** (no service at all), in which case
> the cards go and the model menu stays.

---

## Impacts

- **Existing users**: a person whose engine was « Auto » finds « On this computer » with « Recommended »; a named
  service stays chosen. A meeting's own choice is kept.
- **Modules and contracts**: `shell` only; no contract.
- **Support and documentation**: `docs/support.md` and `docs/store/listing.md` follow the words; the store shots are
  made again after cycle 19.
- **Data**: the settings file keeps a step's choice as today; « Auto » read from an older file means « On this
  computer », « Recommended ».
