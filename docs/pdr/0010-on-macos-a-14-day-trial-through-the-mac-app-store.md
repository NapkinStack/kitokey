# PDR-0010 — On macOS, a 14-day trial through the Mac App Store, the meetings never locked

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — by the decider, 2026-11-29, with [ADR-0022](../adr/0022-macos-sold-through-the-mac-app-store.md)
  (macOS through the Mac App Store, a 14-day trial whose length, what stops and the price are said before it starts,
  the meetings never locked). Proposed by an agent (ines, session 6d0d035f-1be2-4d35-a8ff-cee4cba315df).
- **Date**: 2026-11-29
- **Decision makers**: the decider, `@napkinstack-admin`
- **Modules affected**: `shell` (it starts a recording, shows the trial and the purchase); `install` (the in-app
  purchases set in App Store Connect).
- **Amends**: [PDR-0001](./0001-wholeheard-open-on-linux-paid-on-macos-and-windows.md), decision 4, on macOS only:
  « 14 days or 10 meetings » becomes **14 days**, and the licence key becomes the Mac App Store's purchase.
  [PDR-0004](./0004-windows-through-the-microsoft-store.md)'s « macOS a notarised download, its store later »:
  macOS goes through its store now. Neither is rewritten.

> The PDR describes **what the product must do and why**, never its implementation.

---

```mermaid
flowchart LR
    I["Installed from the<br/>Mac App Store, free"]:::store --> S["Said first: 14 days,<br/>what stops, the price"]:::rule
    S -->|"starts the trial"| T{"Trial bought at 0 €<br/>14 days passed?"}:::rule
    S -->|"buys"| F["Records"]:::ok
    T -->|"no"| F
    T -->|"yes"| E["No new recording · « Acheter »<br/>every meeting still read and exported"]:::ended
    E -->|"bought, while open"| F
    classDef store fill:#1e3a8a,color:#fff
    classDef rule fill:#5b21b6,color:#fff
    classDef ok fill:#065f46,color:#fff
    classDef ended fill:#92400e,color:#fff
```

**Legend** — blue: what the Mac App Store does · violet: the rule Kitokey applies · green: it records · amber: the
trial over, nothing locked.

## User problem

A professional who records client calls (PDR-0009) wants to try Kitokey on their own meetings before paying, and
must never lose access to the meetings they made while trying. On the Mac App Store, Apple sells the app and its
purchases: the licence key PDR-0001 planned for macOS is forbidden there (2.4.5 vi, below), and a trial must be an
in-app purchase of its own kind.

## Goal

On macOS, a user tries Kitokey for 14 days, knowing before they start how long, what stops and the price; after it,
they keep reading and exporting every meeting, and buy in one gesture.

## Out of scope

- PDR-0001's « or 10 meetings » on macOS: Apple's trial is time-based (below).
- A subscription: Kitokey is sold once (PDR-0001, PDR-0009).
- Making the trial impossible to work around: the code is GPL-3.0 (PDR-0005's reasoning, unchanged).
- Windows and Linux: unchanged (PDR-0005; free).

---

## Prior art

| Product / reference | Solution chosen | What we keep from it |
|---|---|---|
| App Review Guidelines 3.1.1 ([Apple](https://developer.apple.com/app-store/review/guidelines/), read 2026-11-29) | « Non-subscription apps may offer a free time-based trial period before presenting a full unlock option by setting up a Non-Consumable IAP item at Price Tier 0 that follows the naming convention: "XX-day Trial." » « Prior to the start of the trial, your app must clearly identify its duration, the content or services that will no longer be accessible when the trial ends, and any downstream charges the user would need to pay for full functionality. » | The form: a free download, a « 14-day Trial » at Tier 0, a full unlock; the three things said first |
| PDR-0005, Windows (2026-11-03) | The Store hands out the trial and the purchase; Kitokey judges the trial when a recording starts; after it, no new recording, every meeting still read, played and exported; a purchase takes effect without restarting | The same journey and the same refusals, so both paid systems behave alike |
| Talat (PDR-0009's table, talat.app, read 2026-11-26) | Local, macOS and Windows, one price, the trial's content said under the button | The trial said plainly where the user chooses |

**The convention the user already knows:** on the Mac App Store, a free download that offers in-app purchases, a trial that names its
length, then a button to unlock.

---

## Options considered

| Option | What the user experiences | Cost | Chosen? |
|---|---|---|---|
| Do nothing: PDR-0001's « 14 days or 10 meetings » | Refused by App Review: not a time-based trial | 0 | |
| Paid upfront, no trial | Pays before trying on their own calls | 0 | |
| **A « 14-day Trial » at Tier 0, then a full unlock at PDR-0009's price** | Tries freely for 14 days; after, no new recording, every meeting kept, « Acheter » | Two in-app purchases, the trial's sentence, the rule | ✓ |
| A 30-day trial | The same, longer: PDR-0001 and PDR-0005 say 14 | 0 | |

## Decision

On macOS, Kitokey is a free download from the Mac App Store with two non-consumable in-app purchases: **« 14-day
Trial »** at Tier 0 and the **full unlock** at the price
[PDR-0009](./0009-kitokey-sells-to-professionals-whose-client-calls-are-confidential.md), decision 3, sets. Before
the trial starts, the window says its length, that new recordings stop when it ends while every meeting stays
readable and exportable, and the unlock's price. The trial runs 14 days from its purchase; the purchase is Apple's
record, so reinstalling or another Mac with the same Apple Account does not start a new trial. After it, the user
cannot start a new recording; the window says so in one sentence with « Acheter ». Everything already made can
still be read, played, corrected and exported. A purchase or a restore takes effect without restarting. Nothing is
sent by Kitokey: the purchases are read from StoreKit on the Mac.

---

## Expected behaviour

**Nominal journey:** installed, Kitokey opens on the trial's sentence with two choices, start the trial or buy.
During the trial it records as a bought copy does; Settings say how many days are left.

**Edge cases and degraded states:**
- A recording in progress when the 14 days pass is never cut. The trial is judged when a recording starts.
- StoreKit cannot be read: Kitokey records, says the error once in the log, and never refuses a recording on a doubt
  (PDR-0005's rule).
- Neither purchase made: nothing is recorded until the user starts the trial or buys; the window says why.
- Not installed from the Mac App Store (a build made from the source): nothing is limited.

**Acceptance criteria:**

- [ ] Given Kitokey from the Mac App Store and no purchase, when it opens, then before the trial starts it says the
      trial's 14 days, that new recordings stop when it ends while every meeting stays readable and exportable, and
      the unlock's price
- [ ] Given the « 14-day Trial » bought less than 14 days ago, when the user starts a recording from the window, the
      menu bar or a call's offer, then it records as a bought copy does
- [ ] Given the trial over and no unlock, when the user starts a recording, then nothing is recorded, the window
      says why in one sentence and offers « Acheter », and every meeting can still be read, played and exported
      (PDR-0001)
- [ ] Given a purchase or a restore made while Kitokey is open, when it completes, then the next recording starts,
      without restarting

---

## Success criterion

> We will consider this was the right call if, **by 2027-06-30**, App Store Connect shows at least one unlock bought
> after a trial, App Review accepted the trial as submitted, and no review or support message says the meetings were
> locked.

How it is observed: App Store Connect's sales and the review's answer, the App Store's reviews, the project's issues.

If the criterion is not met: the trial's length and the price are adjusted first (PDR-0001); if App Review refuses
the trial's form, a new record.

---

## Removal condition

> Withdrawn if Kitokey stops selling through the Mac App Store (ADR-0022), or if Apple allows a trial counted by use.

---

## Impacts

- **Existing users**: none; nothing is sold on macOS yet.
- **Modules and contracts**: `shell` reads the two purchases on macOS and judges the trial before a recording
  starts. No contract changes: `recording/v1` is not started when the trial is over.
- **Support and documentation**: the App Store listing says how the trial works; the review notes say the trial's
  form.
- **Data**: nothing new is collected or sent by Kitokey; Apple holds the purchases.
- **The decider**: in App Store Connect, the Paid Apps agreement (*Business* → *Agreements* → the *Paid Apps* row →
  *View and Agree to Terms*, Account Holder, read 2026-11-29 through a summary of Apple's page), then the two
  in-app purchases.
