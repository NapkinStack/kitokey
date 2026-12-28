# PDR-0014 — Technical error reports are sent by default, until the person turns them off

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Proposed — decided by the decider on 2026-12-24, in their conversation with the coordinator, and written by the
  framer of cycle 20. The decider's approval, on the forge, of the pull request that carries it accepts it.
- **Date**: 2026-12-24
- **Decision makers**: the decider, `@napkinstack-admin`
- **Supersedes, for technical error reports alone**: [PDR-0003](./0003-telemetry-only-if-the-user-turns-it-on.md), where it says that
  telemetry is never on by default, that an update never turns it on, and that nothing is sent that the user did not turn on
  (its decisions 1 to 4, its criteria, its success criterion and its removal condition). Every other telemetry stays under
  PDR-0003: off, unless the person turns it on.
- **Modules affected**: `shell` (the report, the sending, the switch, its words), `site` (the relay, its words), `install`
  (the words of the system's requests, the screenshots).

> The PDR describes **what the product must do and why**, never its implementation.

```mermaid
flowchart LR
    C["A technical error<br/>in Kitokey"]:::start --> S{"Sending<br/>on? (default)"}:::ask
    S -- "on" --> A["The report leaves by itself,<br/>nothing is shown"]:::sent
    S -- "turned off" --> B["A banner proposes<br/>« Send the reports »"]:::ask
    B -- "a press: sent, and<br/>the sending is on again" --> A
    B -- "« Not this time »,<br/>or no press" --> N["Nothing leaves"]:::kept
    classDef start fill:#374151,color:#fff
    classDef ask fill:#1e3a8a,color:#fff
    classDef sent fill:#92400e,color:#fff
    classDef kept fill:#065f46,color:#fff
```

**Legend** — grey: the error, read at once or at the next start · blue: the person's choice · amber: a report leaves · green: nothing
leaves.

---

## User problem

Once Kitokey is sold, nobody can be asked what went wrong. A crash, or a step that fails, on a computer we do not know stays
unseen, and is met again by the next person. PDR-0003 allows a sending only once the person turned it on: an error of the first
days would be reported by the few who did.

## Goal

A technical error of Kitokey, a crash, a step that failed or a result that cannot be right, reaches the people who can correct it, with
technical facts alone and never anything of a meeting. The person can read what is sent, and stop it for good.

## Out of scope

- Any other telemetry, audience measure or usage figure: PDR-0003 stands, and none is built.
- Anything of a meeting: its audio, its words, its minutes, its title, its participants.
- A version built with no address: it sends nothing, and shows neither the switch nor the proposal; the last
  report can be copied from Settings.
- Writing to the assistance by mail from Kitokey: a report is sent or copied, nothing opens the person's mail program.
- What is not an error of Kitokey's: a cancellation, or a network that is absent.

---

## Prior art

| Product / reference | Solution chosen | What we keep from it |
|---|---|---|
| Audacity 3, [privacy notice](https://www.audacityteam.org/desktop-privacy-notice/) (archived page, read 2026-12-24) | « We always ask your permission before sending an error report » | A question at an error, for a person who turned the sending off |
| Visual Studio Code, [telemetry](https://code.visualstudio.com/docs/configure/telemetry) (read 2026-12-24) | Crash reports are one level of its telemetry, sent to Microsoft; one setting silences all. *The page read does not state the default* | One switch, which stops everything |
| Homebrew, [analytics](https://docs.brew.sh/Analytics) (read 2026-12-24) | A notice before the first event; « Build-error events do not include build logs or exception details » | The error's own sentence is never sent |
| Obsidian, [privacy](https://obsidian.md/privacy) (read 2026-12-24) | « We do not collect any telemetry data » | Nothing: a crash would stay unseen |

**The convention the user already knows** is not one: some tools ask at each crash, some send until told not to. **Why depart from
those that ask first**: the user value named is a defect corrected before the next person meets it. The deviation is bounded: a
closed list of technical fields, tests on the bytes received, and one switch.

---

## Options considered

| Option | What the user experiences | Cost | Chosen? |
|---|---|---|---|
| Do nothing | An error is known only if the person writes to the assistance | 0 | No |
| Off by default, proposed after an error | One question after an error | M | Not now: wanted for a later version, for more transparency (cycle 20, *Later*) |
| **On by default, one switch to turn it off** | Nothing to do; the switch, the host, an example and the last report are in Settings | M | **Yes** |

## Decision

1. **In a version built with an address, the sending of technical error reports is on by default**, on a fresh install as after
   an update from a version that did not have it. After an error, the report leaves by itself as soon as the network answers,
   and nothing is shown.
2. **The person turns it off in Settings, « Privacy »**, where the host, the list of what is sent, an example and the last
   report are. The last report has « Send », which sends it alone, and « Copy ». Off, nothing leaves without a press. Their
   choice, on or off, is kept by every update.
3. **Off, an error brings one banner**, which blocks nothing, with one action, « Send the reports », and one refusal, « Not
   this time ». It says before the press that this report, those that wait and the next ones leave, and to which host: the
   press sends them as soon as the network answers, and turns the sending on again. Refused or left alone, nothing leaves.
4. **What a report carries is a closed list**, the same wherever it is shown, sent or relayed:
   - when and where: the time, Kitokey's version, the system and its version, the computer's memory;
   - what failed: the kind of error, its stable code, which of Kitokey's programs, how it ended, the place in the code (a file
     and its line, or a module and its offset), and how many times it happened;
   - the model in use, only if it is in Kitokey's signed list: a model named by the person or by a service is left out;
   - the graphics card's name and its driver's name and version, only when a program that computes on it stopped: such stops
     often come from the driver, and cannot be made again without knowing it;
   - for a result that is wrong without an error: the step it concerns and that step's model, under the same rule;
   - when the person signals it (decision 8): the kind `told`, the codes of the reasons they ticked, and one model for each step
     made for that meeting, the transcript, the voices and the summary, under the same rule. A step that was not made has no line.

   Never a memory dump, which may hold a meeting; never the error's sentence, the language, the last steps and their durations,
   a word, a title, a name, a folder, a service, a key or the computer's name. What the sending's format itself requires is
   constant, or a number drawn at random for that report alone, which tells neither the person nor the computer.
5. **It goes to Kitokey's own address**. The sender's IP address reaches that relay, as it does for any request; the relay
   neither keeps it nor passes it on, and it drops any field that is not on the list. The service that reads the reports behind
   it is named in the privacy policy before it receives anything.
6. **People are told before a version is given the address**: the privacy policy, each store's declaration and the version's
   release notes say that technical error reports are sent by default, what leaves, to whom, for how long it is kept, and how to turn it
   off.
   One exception, decided by the decider on 2026-12-28: the privacy policy says what leaves in general words, technical data about
   the error and never the meetings, rather than by a list. The whole list is decision 4's.
7. **Kitokey no longer says that nothing leaves the computer.** On its screens, in the stores, on its site, in its README and in
   the system's requests for the microphone and the sound, what it promises is said of the meetings.
   One exception, decided by the decider on 2026-12-28: the title of the site's landing page, and the share picture that shows it, keep
   « Rien ne quitte votre ordinateur. » / « Nothing leaves your computer. ».
8. **A result that is plausible and wrong is signalled by the person**, « Report a problem » in the meeting's « ··· » menu
   (decided by the decider, 2026-12-24, its boards accepted the same day). They tick one or several of seven reasons, see exactly
   what leaves and to which host, then send:

   | Code | What the person reads |
   |---|---|
   | `told.voices_mixed` | The voices are mixed up |
   | `told.words_wrong` | Some words are transcribed wrongly |
   | `told.words_missing` | The transcript is empty or incomplete |
   | `told.summary_wrong` | The summary contains a mistake |
   | `told.summary_incomplete` | The summary is incomplete |
   | `told.sound_missing` | Some sound is missing |
   | `told.screen_other` | Another problem on the screen |

   There is no field to write in, and nothing of the meeting: neither its content, its title, its date nor a name. The press sends
   that signal alone and leaves the switch as it is, on or off; with no network, it waits and leaves by itself. A version with
   no address has no such entry in the menu.
9. **A computer switched off makes no report**, nor one that loses its power or that a driver stops whole: Kitokey reports its own
   end only when it starts again in the same session of the system, and what ended with the session is not taken for an error.

---

## Expected behaviour

**Business rules:** the same error has the same name and code on Linux, Windows and macOS; repeated, it is one report with its
count, and the number of reports is bounded; a failed sending is silent, tried again within written limits, and never delays the window.

**Acceptance criteria** *(cycle 20 holds them: D258, D261, D265 to D269)*:

- [ ] Given a version with an address and a switch never touched, when Kitokey meets an error, or starts after a crash, then the report leaves by
  itself, nothing is shown, and what the server receives is what Settings show as the last report
- [ ] Given the sending turned off, when Kitokey crashes, starts again or is updated, then nothing leaves without a press
- [ ] Given a meeting whose words, title, names, folder and service are marked, when a report is sent, then none of the marks is
  in the bytes received
- [ ] Given a report, when its fields are read, then they are those of decision 4 and no other, and a model that is not in
  Kitokey's signed list is not named
- [ ] Given a problem signalled from a meeting's menu, when it is sent, then what leaves is what was shown before the press, the
  reasons are those ticked, and the switch is as it was
- [ ] Given the version that first receives the address, when it is published, then the privacy policy, each store's
  declaration and the release notes say decision 6, and no text of Kitokey's says that nothing leaves the computer,
  but the title of the site's landing page and its share picture (decided by the decider, 2026-12-28)

---

## Success criterion

> We will consider this was the right call if, **by 2027-06-30**, at least one error known from a report alone has been corrected
> in a published version, and nothing of a meeting has been found in any report.

How it is observed: the reports received, the issues they opened, and the release notes.

If the criterion is not met: the sending goes back to off by default, by a new PDR.

---

## Removal condition

> The default goes back to off **the first time a report is found to hold anything of a meeting, or to have left while the
> sending was turned off**, whatever the cause.

---

## Impacts

- **Existing users**: an update to the first version with an address turns the sending on for them; its release notes say so.
- **PDR-0003**: its status points here for technical error reports. **The charter**'s *Out of scope*, **rule 1** of
  `docs/project/rules/security.md` and **ADR-0007**'s constraint on telemetry name the exception, in this record's pull request.
- **PDR-0001, ADR-0017 and ADR-0022 stand**: Kitokey works, and checks what was bought, with no server of ours. The address
  receives technical error reports alone, and Kitokey never needs it to work.
- **Data**: the time a report is kept depends on the server, not chosen yet; it is written in the privacy policy before a
  version is given the address.
- **Not verified**: what Microsoft's and Apple's declarations ask for such a report. Microsoft's Store Policies, read on
  2026-12-24, ask in 10.5.1 that the privacy policy inform of the personal information transmitted, its use, its disclosure and
  the person's controls; Apple's page on privacy details was not read. Both are read before the address is given to a version.
