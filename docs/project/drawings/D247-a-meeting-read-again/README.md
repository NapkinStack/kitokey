# D247 — A meeting read again, drawn before it is built

**Drawn** 2026-12-24 · **Status**: **accepted** by the decider, 2026-12-24 · **Frozen**: these drawings are not kept up to
date. What was accepted is the layout of the deliverables below, each citing the screen it builds; once built, the window and its
screenshots are the truth. A new round is a new folder.

```mermaid
flowchart LR
    P["7 · the meeting's page<br/>title, details, speed (D257)"] --> T["8, 9 · title<br/>D256"]
    P --> N["5, 6 · names<br/>D255"]
    P --> V["1–4 · redo the voices<br/>D254"]
    P --> C["10, 11 · calendar<br/>D260, D264"]
    P --> S["12–15 · steps<br/>D263"]
    P --> D["16 · details<br/>D264"]
    P --> R["24–29 · report a problem<br/>D269"]
    G["Settings"] --> E["17–19 · error reports<br/>D265"]
    G --> A["22, 23 · with no address<br/>D261"]
    G --> K["30, 31 · remove a service<br/>D250"]
    B["20, 21 · the banner<br/>after a problem, D265"] --> E
```

**Legend** — each box is a group of pictures, by their numbers, with the deliverables of
[cycle 20](../../cycles/20-kitokey-complete-for-the-stores.md) that build it; an arrow is the person's way from one to the next.

| # | Screen | Pictures | What it settles |
|---|---|---|---|
| 1 | Redo the voices, the dialog | [fr](1-redo-voices-fr-light.webp) · [dark](1-redo-voices-fr-dark.webp) · [en](1-redo-voices-en-light.webp) · [dark](1-redo-voices-en-dark.webp) | The third « redo » of the transcript's card, beside the other two; the number of people kept and changeable, the engine shown as everywhere else |
| 2 | Not offered: off in Settings | [fr](2-redo-voices-off-fr-light.webp) · [dark](2-redo-voices-off-fr-dark.webp) · [en](2-redo-voices-off-en-light.webp) · [dark](2-redo-voices-off-en-dark.webp) | One sentence for the cause, one button that settles it |
| 3 | Not offered: old transcript | [fr](3-redo-voices-old-transcript-fr-light.webp) · [dark](3-redo-voices-old-transcript-fr-dark.webp) · [en](3-redo-voices-old-transcript-en-light.webp) · [dark](3-redo-voices-old-transcript-en-dark.webp) | The same: the transcript is made again first, the voices follow |
| 4 | Not offered: nobody else | [fr](4-redo-voices-alone-fr-light.webp) · [dark](4-redo-voices-alone-fr-dark.webp) · [en](4-redo-voices-alone-en-light.webp) · [dark](4-redo-voices-alone-en-dark.webp) | The same, with nothing to press but « Close » |
| 5 | Names proposed for the voices | [fr](5-names-fr-light.webp) · [dark](5-names-fr-dark.webp) · [en](5-names-en-light.webp) · [dark](5-names-en-dark.webp) | The name beside the line it was read in and the voice's answer; corrected in the field, confirmed by the button, set aside by the cross; nothing written before |
| 6 | One name confirmed | [fr](6-names-one-confirmed-fr-light.webp) · [dark](6-names-one-confirmed-fr-dark.webp) · [en](6-names-one-confirmed-en-light.webp) · [dark](6-names-one-confirmed-en-dark.webp) | The row keeps its height, « Undo » in it |
| 7 | The page: title, details, speed | [fr](7-page-title-to-suggest-fr-light.webp) · [dark](7-page-title-to-suggest-fr-dark.webp) · [en](7-page-title-to-suggest-en-light.webp) · [dark](7-page-title-to-suggest-en-dark.webp) | « Suggest a title » on the date's line; the details always open; the player's speed, 1×, 1.5×, 2×; one form of duration |
| 8 | Title suggested | [fr](8-title-suggested-fr-light.webp) · [dark](8-title-suggested-fr-dark.webp) · [en](8-title-suggested-en-light.webp) · [dark](8-title-suggested-en-dark.webp) | It changes at once; « Undo » in the message, then an arrow back; the person's own title is never lost |
| 9 | Title, with no summary | [fr](9-title-no-summary-fr-light.webp) · [dark](9-title-no-summary-fr-dark.webp) · [en](9-title-no-summary-en-light.webp) · [dark](9-title-no-summary-en-dark.webp) | Says why there is none, and offers to write the summary |
| 10 | Calendar, two dates chosen | [fr](10-dates-chosen-fr-light.webp) · [dark](10-dates-chosen-fr-dark.webp) · [en](10-dates-chosen-en-light.webp) · [dark](10-dates-chosen-en-dark.webp) | Two weeks at a glance, a card per date, the whole card pressed; the button says how many |
| 11 | Calendar, a date from another section | [fr](11-dates-from-another-section-fr-light.webp) · [dark](11-dates-from-another-section-fr-dark.webp) · [en](11-dates-from-another-section-en-light.webp) · [dark](11-dates-from-another-section-en-dark.webp) | The last card comes from the summary's « Date » section, not from its actions; nothing ticked in advance |
| 12 | Steps, first transcript | [fr](12-steps-first-fr-light.webp) · [dark](12-steps-first-fr-dark.webp) · [en](12-steps-first-en-light.webp) · [dark](12-steps-first-en-dark.webp) | Three steps always, joined by a line; the one under way, then what follows |
| 13 | Steps, a summary to redo | [fr](13-steps-to-redo-fr-light.webp) · [dark](13-steps-to-redo-fr-dark.webp) · [en](13-steps-to-redo-en-light.webp) · [dark](13-steps-to-redo-en-dark.webp) | Orange means « to redo »: the word, the reason above, the button beside; the line is broken towards it |
| 14 | Steps, a failure | [fr](14-steps-failed-fr-light.webp) · [dark](14-steps-failed-fr-dark.webp) · [en](14-steps-failed-en-light.webp) · [dark](14-steps-failed-en-dark.webp) | Never red, which says a recording or a deletion: a dark disc, « failed », « Try again » |
| 15 | Steps, all green | [fr](15-steps-all-done-fr-light.webp) · [dark](15-steps-all-done-fr-dark.webp) · [en](15-steps-all-done-en-light.webp) · [dark](15-steps-all-done-en-dark.webp) | Four seconds, then the row folds; never while it is hovered or focused |
| 16 | Details, the context open | [fr](16-details-context-fr-light.webp) · [dark](16-details-context-fr-dark.webp) · [en](16-details-context-en-light.webp) · [dark](16-details-context-en-dark.webp) | The day, start to end, who spoke from the voices heard; today's three controls under it |
| 17 | Error reports in Settings, « Privacy » | [fr](17-reports-settings-fr-light.webp) · [dark](17-reports-settings-fr-dark.webp) · [en](17-reports-settings-en-light.webp) · [dark](17-reports-settings-en-dark.webp) | The switch, on by default, the host, what leaves, what never leaves, an example, the last report |
| 18 | The last report, not sent | [fr](18-reports-last-unsent-fr-light.webp) · [dark](18-reports-last-unsent-fr-dark.webp) · [en](18-reports-last-unsent-en-light.webp) · [dark](18-reports-last-unsent-en-dark.webp) | « Copy » and « Send »; sending it turns nothing on |
| 19 | The example | [fr](19-reports-example-fr-light.webp) · [dark](19-reports-example-fr-dark.webp) · [en](19-reports-example-en-light.webp) · [dark](19-reports-example-en-dark.webp) | Every line there can be; the graphics card only when a program that computes on it stopped |
| 20 | The banner, sending turned off | [fr](20-reports-banner-fr-light.webp) · [dark](20-reports-banner-fr-dark.webp) · [en](20-reports-banner-en-light.webp) · [dark](20-reports-banner-en-dark.webp) | Once per problem: « Send the reports » sends this one and the next, said before the press; « Not this time » |
| 21 | What is sent | [fr](21-reports-banner-what-is-sent-fr-light.webp) · [dark](21-reports-banner-what-is-sent-fr-dark.webp) · [en](21-reports-banner-what-is-sent-en-light.webp) · [dark](21-reports-banner-what-is-sent-en-dark.webp) | The whole text, from the banner; it only closes, the answer is given in the banner |
| 22 | « Privacy », a version with no address | [fr](22-reports-no-address-fr-light.webp) · [dark](22-reports-no-address-fr-dark.webp) · [en](22-reports-no-address-en-light.webp) · [dark](22-reports-no-address-en-dark.webp) | No switch: the last report alone |
| 23 | The last report, a version with no address | [fr](23-reports-no-address-last-fr-light.webp) · [dark](23-reports-no-address-last-fr-dark.webp) · [en](23-reports-no-address-last-en-light.webp) · [dark](23-reports-no-address-last-en-dark.webp) | Read in full and copied; what is shown is what is copied |
| 24 | « Report a problem », in the menu | [fr](24-tell-menu-fr-light.webp) · [dark](24-tell-menu-fr-dark.webp) · [en](24-tell-menu-en-light.webp) · [dark](24-tell-menu-en-dark.webp) | In « ··· », before the trash: a rare action adds nothing to the page |
| 25 | Report a problem, open | [fr](25-tell-fr-light.webp) · [dark](25-tell-fr-dark.webp) · [en](25-tell-en-light.webp) · [dark](25-tell-en-dark.webp) | Seven reasons ([the list](reasons.md)), no field to fill in; « Send » waits for one |
| 26 | Report a problem, ready | [fr](26-tell-ready-fr-light.webp) · [dark](26-tell-ready-fr-dark.webp) · [en](26-tell-ready-en-light.webp) · [dark](26-tell-ready-en-dark.webp) | Exactly what leaves, and to which host, follows each box |
| 27 | Report a problem, sent | [fr](27-tell-sent-fr-light.webp) · [dark](27-tell-sent-fr-dark.webp) · [en](27-tell-sent-en-light.webp) · [dark](27-tell-sent-en-dark.webp) | The dialog closes, a message says it |
| 28 | Report a problem, offline | [fr](28-tell-offline-fr-light.webp) · [dark](28-tell-offline-fr-dark.webp) · [en](28-tell-offline-en-light.webp) · [dark](28-tell-offline-en-dark.webp) | It waits and leaves by itself |
| 29 | The menu, a version with no address | [fr](29-tell-no-address-fr-light.webp) · [dark](29-tell-no-address-fr-dark.webp) · [en](29-tell-no-address-en-light.webp) · [dark](29-tell-no-address-en-dark.webp) | The action is not there |
| 30 | A service kept for some meetings | [fr](30-service-kept-fr-light.webp) · [dark](30-service-kept-fr-dark.webp) · [en](30-service-kept-en-light.webp) · [dark](30-service-kept-en-dark.webp) | Under the step's cards; nothing when there is none |
| 31 | Remove a service | [fr](31-service-remove-fr-light.webp) · [dark](31-service-remove-fr-dark.webp) · [en](31-service-remove-en-light.webp) · [dark](31-service-remove-en-dark.webp) | Asked first: an erased key does not come back |

Two lists are part of the drawing: [the sentences that say nothing leaves](sentences.md), with their new words, and
[the reasons of « Report a problem »](reasons.md), with what leaves.

**What was accepted, all on 2026-12-24**

| Boards | Answer |
|---|---|
| Voices, names, title, speed, D261's report, D250's removal | Accepted; the calendar and the details were asked again, richer, and the steps were asked |
| Steps (D263), calendar and details (D264) | Accepted as they are, the light theme's orange included: a brown on pale amber, the warning colour the tokens already hold |
| Error reports (D265), drawn again after the sending became automatic ([PDR-0014](../../../pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md)) | Accepted |
| « Report a problem » (D269) | Accepted |

**Read before building**

- The calendar's pictures (10, 11) still carry today's sentence, « Nothing leaves this computer until you choose where »:
  [the table](sentences.md) replaces it.
- `rapports.kitokey.com` is an example: no server is chosen.
- To settle in code: the person's title kept in the meeting's file, to come back once the page is left; the meeting's real end,
  which start plus length gives wrongly if the two differ; the steps' sentence replacing the summary card's two
  (`minutes-other-version`, `corrected-since`); before a service's key is erased, whether another step uses it.
- No new token nor colour; one Lucide icon added, `undo-2`.

**Measured** 2026-12-24 in Firefox, on the interface of `84bbd1c7`: the lowest contrast is 4.81:1 in light and 5.79:1 in dark,
icons included (133 measures in each theme); axe finds nothing in either theme at 1100 and 420 px wide; no page scrolls sideways
at 420, 1100 and 1440 px. *Not verified*: WebKitGTK, WebView2 and WKWebView; a screen reader by ear; forced colours.

**To open them**: [`board.html`](board.html) shows the pictures by group. `source/build.sh <an empty folder>` builds every state
live, the ones with no picture here included (progress, failures, empty states, 420 px): the shell's interface taken at `84bbd1c7`,
[`interface.patch`](source/interface.patch) on it, and the drawing's own files over a mocked shell. It needs the repository's history,
git and Python 3. The meeting is invented. The pictures are taken from it at 1100 px wide, cropped to their subject, WebP
without loss.
