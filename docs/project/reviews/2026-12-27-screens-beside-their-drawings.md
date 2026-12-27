# Kitokey's screens beside their accepted drawings (D287, 2026-12-27)

```mermaid
flowchart LR
    B["44 notes<br/>since 2026-11-30"]:::in --> R{"Each screen beside<br/>its accepted board"}:::ask
    P["Boards D201, D218, D247"]:::in --> R
    R --> C["Corrected already"]:::done
    R --> T["5 to correct"]:::in
    R --> A["Accepted as it is,<br/>closed for good"]:::keep
    T --> D["Corrected by D289,<br/>on main"]:::done
    R --> N["Found on a second<br/>reading: 12"]:::in
    N --> M["2 to correct,<br/>in cycle 21 too"]:::todo
    N --> K["8 to keep"]:::keep
    N --> O["1 to keep, 1 for<br/>cycle 22's candidate"]:::keep
    R --> L["Found by LINA:<br/>1 to correct, 1 to keep"]:::todo
    R --> Z["Last reading:<br/>nothing to correct"]:::done
```

**Legend** — grey: what was read · dark blue: a question · green: nothing left to do · orange: a correction to make ·
violet: a difference kept.

## Conclusion

The finished screens follow their boards. Five differences are worth correcting; the first contradicts an accepted
decision, the others are seen by whoever looks. All five are in `modules/shell`, in styles and one word. The decider took
all five into cycle 21, as D289, and closed the others for good ([the answer](#the-deciders-answer)). D289 is on `main` since the same
day ([#2007](https://github.com/NapkinStack/kitokey/pull/2007)): the five are corrected.

A second reading, after LINA's review, found [twelve more](#found-on-the-second-reading-for-the-decider): two to correct, which
the decider took into cycle 21 as well, and ten to keep. The decider settled the ten.
LINA then found [two more](#found-by-lina-for-the-decider), in the formats' editor: one to correct, one to keep.
[A last independent reading](#a-last-independent-reading-in-one-language-and-one-theme) found nothing else to correct.

## To correct, by what a person notices

As read before D289, which corrected all five ([#2007](https://github.com/NapkinStack/kitokey/pull/2007), at 3ccfcf77). The pictures show the screens before it.

| # | What is seen | Board or rule | Where, on `main` at 370dcad1 | Size |
|---|---|---|---|---|
| 1 | [The recording bar's lock turns **green** once confidential](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/1-bar-lock-board-above-app.png); the same state is violet on the meeting's page and in the list | D218, screen 12: violet. [PDR-0008](../../pdr/0008-kitokey-speaks-the-colours-and-words-users-already-know.md): « Confidentielle » is violet on any surface, green says success only | `ui/window.css:436`, since 2026-11-28 (b7cf3fca) | One line, one check |
| 2 | [In « Actions », Hugo and Camille are written in blue](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/2-owners-in-your-blue.png), the colour of « You »; the transcript beside writes them in the others' colour | PDR-0008: blue is « You ». D247's boards draw them blue too, so this corrects the boards as well | `ui/window.css:194` | One line, one check |
| 3 | [In French at 1440 px, the transcript's last icon falls alone on a second line](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/3-transcript-icon-alone-1440-fr.png); English holds on one | No board shows the two cards side by side at this width | `ui/window.css:89`, the search field's width | A few lines, one check in both languages |
| 4 | [In Formats, « Built-in » touches the tile above it](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/4-formats-heading-under-tile.png) and reads as its caption | D201, the formats: a clear space before each group | `ui/window.css:944` | One line |
| 5 | In French, [the button that names a voice](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/app-d202-name-voice-fr-light.png) says « Enregistrer », which is also the word that starts a recording. The capture stops above the button: the word was read in the code | D201, board 4: « Nommer » | `src/words/window/transcript.rs:208` | One word, and the checks that quote it |

## Corrected already

| Noted | Seen or read |
|---|---|
| Settings' frame: tabs on top, long « Record », an icon for Settings; the voices with no online card | [As the board](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-settings-engines.png) (D246, and the voices' service) |
| « Redo the summary »: « Format » stuck to its list, in another style | [One style, one gap](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-redo.png) (D173) |
| The steps after a recording, five lines: joined pills, 58 %, « next » with no icon, « Minutes », two at once | [Drawn again by D247's boards 12 to 15; 13 and 14 were seen, built as drawn](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-steps-to-redo.png) (D263); 12 and 15 have no capture |
| Header at 420 px: the lock alone on a line; the folded privacy button's radius | [One line](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/app-d172-header-420-light.png); `window.css:646` |
| Two tooltips at once | [One](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/app-d144-tips-fr-1100-light.png), the focus on the lock and the pointer on « ··· » |
| Fields' focus ring of another width; choice cards' edges | [The buttons' ring](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/app-d169-select-light.png) (D169) |
| « Versions »: the summary's titles larger than the dialog's | [Smaller](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/app-d121-version-seen-light.png); the capture is taken while the dialog fades in |
| Thirteen tokens apart from the accepted v5 | `scripts/design-align.py`: 0 differences, one kept with its reason |
| Two primary « Record » in the empty window | [One](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-first-run-3.png) (D206) |
| The player drawn in two ways | [One waveform](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-names.png) (D188) |
| A chosen engine card's blurred outline | A border now, `components.css:157`; not measured |
| « Other models »: a grey chosen row | [Blue, as the board](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-other-models.png) (D246); the unchosen radio's contrast was not measured again |
| Recording bar in the design system; downloads' labels and progress; dark cards; disabled controls; the example's button | Delivered by D167, D222, D170 and D171; read in their issues, not measured again |

## Accepted as it is

| Difference | Why keep it |
|---|---|
| [The recording bar keeps its context, meters, options, window and hide buttons](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-recording-bar.png), and the system's own tooltips | No control is removed without a product decision; a drawn tooltip would not fit in a 48 px window (2026-12-19) |
| [« Send the reports » is not the main button](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-reports-banner.png) | Written in #1940: no choice is pushed for a sending |
| [« Skip » for « Later »](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-first-run-2.png); [no search and no sentence in an empty sidebar](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-first-run-3.png) | Decided on 2026-12-21; nothing to search yet |
| [« Tell the others' voices apart » in Engines](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-settings-engines.png), not in « After a recording » | Beside the engine it switches (2026-12-19) |
| [The question of the number of people under the steps](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-after-a-recording.png), not inside their card | It stays when the steps' card is gone |
| [A service's form with no grey ground, the service and its key side by side](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-service-form.png) | Several services are offered since the board, which knew an address only |
| [Formats' thumbnails as titles over grey bars; no limit of six formats](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-formats.png) | Readable; a limit nobody asked for is a product rule to decide first |
| [The voices' model by its file name in a report](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-report-a-problem.png), and in the example the graphics card by its number | It says exactly what leaves |
| « Download » set back from the edge in the voices' card, [seen here](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-steps-to-redo.png) | The place of « Cancel », kept so that nothing moves (`components.css:582`) |
| The mark of a title Kitokey proposed | D247's board 8 draws it |
| 15 spacings off the 4 px scale; two families of icon buttons; the gallery's « Cancel » in words | Not seen by a person; for whoever next changes those lines |

## Found on the second reading, for the decider

Seen in the captures, and not in the list the decider answered by approving #1989. The decider answered for ten of them the same day;
the two marked **then open** were settled by the approval of this record's pull request, #1983.

**To correct, in cycle 21**: outside any deliverable, by issue [#2011](https://github.com/NapkinStack/kitokey/issues/2011) (SAM), points 3 and 4.

| What is seen | Board | Why correct it | Size |
|---|---|---|---|
| [« View what is sent », on the reports' banner, reads as plain text](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-reports-banner.png): black, no underline, no edge | D247, board 20: a blue, underlined link | A person must find what leaves before agreeing to send it | One line, one check |
| [In a format's editor, what a section holds is cut after some fifty characters](https://github.com/NapkinStack/kitokey/blob/8a5c81680a27896e0e3cf717cbd05e13cb74316a/evidence/d287/pair-format-editor.png), though it may hold 200 | D201, the formats' editor: a field that shows the text on several lines | A person cannot read what they wrote, nor the built-in text they start from | A few lines, one check |

**To keep as it is**

| Difference | Why keep it |
|---|---|
| [« Change model » under the model's name](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-settings-engines.png), not to its right; [when a summary is made again too](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-redo.png) | A long name keeps its line |
| **Then open.** [« Other models » has no list on this computer](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-other-models.png): board 3 draws one, with sizes, speeds and « To download ». **It was not built** (`model-choice.js:44`); the capture is a service's list, which has none of the three | This computer's models are the signed list's, four, all on the cards (ADR-0025, decision 4): nothing is left to list. A model of one's own is used through « your server » |
| [The rows of that list each in a dark outline](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-other-models.png), where board 3 draws light lines | The outline of every list row in the app, at 3.56:1 on the page (measured on 2026-12-22); a lighter one is a change to the design system |
| [No « Advanced » under that list](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-other-models.png) | It held the model's id, which Settings' own « Advanced » takes (PDR-0012, decision 5) |
| [A model's card with no sentence but for Qwen3 14B's graphics card, and a bin to delete the model](https://github.com/NapkinStack/kitokey/blob/8a5c81680a27896e0e3cf717cbd05e13cb74316a/evidence/d287/pair-model-cards.png) | Size, speed and quality say what the sentence said; the bin gives back several gigabytes |
| [In French, « Refaire le compte rendu » and « Moteur de rédaction »](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-redo.png), where board 4 says « Réécrire » and « Qui l'écrit » | The words of the rest of the app |
| [« Nothing leaves this computer » and « Everything stays » said otherwise](https://github.com/NapkinStack/kitokey/blob/8a5c81680a27896e0e3cf717cbd05e13cb74316a/evidence/d287/pair-first-run-1.png), [on the dates too](https://github.com/NapkinStack/kitokey/blob/8a5c81680a27896e0e3cf717cbd05e13cb74316a/evidence/d287/pair-dates.png) | Cycle 20's criterion: a promise is made of the meetings alone, since error reports may leave |
| **Then open.** [« Check the key », with no « Cancel »](https://github.com/NapkinStack/kitokey/blob/5882481809b23f59e3871ce0f14e73bdaa3e4af9/evidence/d287/pair-service-form.png), where board 10 says « Check and keep » | To be settled with [the person's own server](#candidate-for-cycle-22). The reason first written, « nothing to close », does not hold: the voices' form, on the same page, has a « Cancel » (`voices-service.js:86`) |
| [In the format's editor, a cross for the bin; a refused field with no amber edge nor icon](https://github.com/NapkinStack/kitokey/blob/8a5c81680a27896e0e3cf717cbd05e13cb74316a/evidence/d287/pair-format-editor.png) | The sentence in amber says what to do, and the field takes the focus |
| The bar's context field has no visible label beside it (`bar.js:73`), noted on 2026-12-08; no picture linked | Its hint is its label (D168), and a screen reader hears the same words; the bar has no room for two |

## Found by LINA, for the decider

Both seen in [the formats' editor](https://github.com/NapkinStack/kitokey/blob/8a5c81680a27896e0e3cf717cbd05e13cb74316a/evidence/d287/pair-format-editor.png), against D201's board, and new to the decider, who answered by approving
this record's pull request, #1983.

| What is seen | Proposed | Why |
|---|---|---|
| The first section's « up » and the last one's « down » are as dark as the others; the board greys them. The code disables them (`formats.js:261`), but an icon button has no style for it (`window.css:751`), where a button with words has one (`components.css:56`) | **To correct**: proposed for [#2011](https://github.com/NapkinStack/kitokey/issues/2011), which already changes this editor; the approval confirms it. One line, one check | A person presses an arrow that looks live, and nothing happens |
| « Add a section » has no « + » before it | To keep as it is | The words say what the button does |

## Candidate for cycle 22

**The person's own server as the last choice of « Service »**, after OpenRouter, OpenAI and Mistral: the three names kept, none added.
Today its address is typed under « Advanced ». Two defects of the summary's form go with it, read in the code of `main` at
3ccfcf77, **not seen on a screen**:

- An address of one's own, once saved, leaves « Service » on OpenRouter: a service not found falls back to the first of the
  list (`fields.js:479`, `providers.rs:19`).
- « Check the key » asks the service named in the list, never the address typed under « Advanced » (`fields.js:536`).

## An independent review, the same day

Reported by the coordinator, on the twelve differences of the second reading: two to correct, ten to keep, nothing superfluous. It found the
reason given for « Check the key » weak, and proposed the candidate above; both were checked in the code before being written here.

## Left to others

- **Durations** written two ways (« 00:00 – 01:00 », « 0:00 / 1:00 »): D281, on `main` since ([#1981](https://github.com/NapkinStack/kitokey/pull/1981)).
- **The stores' pictures**, seven lines: D258 makes them again, after this answer.

## Not verified

- « Default » overflowing by 14 px on the voices' card when it is **not** chosen, at 1100 px in French: no capture shows that state.
- Two title bars under GNOME, and black images as the bar opens: a real desktop is needed.
- A dark capture draws OpenRouter's mark black on black. The code picks the light one in a real dark theme
  (`window.css:850`); the test puts the colours alone. Read in the code, not seen.
- Boards with no capture of the same state: D218's 8; D247's 11, 12, 15, 18, 21 to 24, 26 to 29 and 31.
- Of D201's drawings after a recording: the field of « 5+ », and an engine that ignores the number.
- The boards older than D201, replaced since by D218 and D247 for the screens they share.
- **With no picture linked**, though the criterion asks for one each: the tokens, a chosen card's outline, what D167, D222,
  D170 and D171 delivered, the mark of a proposed title, the fifteen spacings and icon buttons, the bar's context field.

## How it was read

The 44 notes are the team's design notes since 2026-11-30, a file kept outside this repository, read to its entry of
2026-12-23: a reader cannot check the count here.

The captures are those of #1945's full run, whose `modules/shell/ui` is that of `main` at 370dcad1, the same tree (1f913aa3); `main` has moved since. Each was put beside
its board by the same script. The criterion asks for light and dark, French and English; the captures held allow this much:

| Variants read | Boards |
|---|---|
| Light and dark, French and English | D201, the formats; D218's 5, 6 and 7; D247's 17, 20 and 25 |
| Light French and dark English | D201, after a recording; D218's 1 and 11; D247's 1, 5 to 8, 10, 13, 14 and 16 |
| One language or one theme only | D218's 2, 3, 4, 9, 10 and 12; D247's 2, 3, 4, 9, 19 and 30 |

The boards were drawn by others than the session that read them (669c0b9c).

## A last independent reading, in one language and one theme

The decider narrowed the first criterion on 2026-12-27 to one language and one theme, and asked for one more reading of today's
screens. A session that had neither drawn, built nor reviewed them compared 36 of the 45 boards, all of them D201's, D218's and
D247's: 35 in light French, one in dark English. The captures are those of #2007's full run, whose `modules/shell/ui` is `main`'s
at a21a07be. It read them before this record.

**No difference to correct was found.** Two more were, both left as they are:

| What is seen | Board | Why leave it |
|---|---|---|
| The recording bar shows a confidential meeting by its closed violet lock alone | D218's 12: the lock and the word « Confidential » | The closed violet lock differs from the open grey one, and the bar has little room |
| « Edit » on a format of one's own is in its « ··· » menu | D201, the formats: a button | One press more, and the action stays where the others are |

- **Compared this time**, though listed above as with no capture: D247's 11 (a close state), 15, 21, 22, 23 and 26, and D201's field of « 5+ ».
- **Still not compared**, no capture of the same state: D218's 8; D247's 12, 18, 24, 25, 27, 28, 29 and 31. D218's 9 and D247's
  16 were seen in part.
- **Not read**: dark and English, out of its scope, and the app at work: captures alone were read.

## The decider's answer

Given on 2026-12-27, by approving [#1989](https://github.com/NapkinStack/kitokey/pull/1989), which puts both questions, for the differences listed that day:

| Differences | Answer |
|---|---|
| The five of « To correct, by what a person notices » | They enter cycle 21, as D289, before the stores' pictures (D258); on `main` since the same day, by [#2007](https://github.com/NapkinStack/kitokey/pull/2007) |
| Those of « Accepted as it is » | Closed for good |

Given the same day, the captures seen, for the twelve of the second reading:

| Differences | Answer |
|---|---|
| The two to correct | They enter cycle 21, outside any deliverable, by issue [#2011](https://github.com/NapkinStack/kitokey/issues/2011) |
| Eight of the ten to keep | They suit the decider, as the coordinator reported it: this record is the only trace, and the approval confirms it |
| « Other models » | Nothing to do. The decider questioned it; it was explained, then approved. It was on the first list too, with an incomplete reason |
| « Check the key » | The decider questioned it, then approved: settled with the candidate for cycle 22 |

The last two, and [the two LINA found](#found-by-lina-for-the-decider), were answered by the approval of this record's pull request, #1983. What « Not verified » lists is neither: no difference was established
there.
