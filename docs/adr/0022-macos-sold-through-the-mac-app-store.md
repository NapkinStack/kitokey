# ADR-0022 — macOS sold through the Mac App Store

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — by the decider, 2026-11-29, on the Mac App Store spike's result brought by the coordinator
  (option A of the replanning: macOS through the Mac App Store, with a 14-day trial). Supersedes
  [ADR-0017](./0017-macos-sold-through-a-merchant-of-record-a-signed-key-checked-offline-tauri-s-updater.md)'s
  merchant, licence key and updater.
- **Date**: 2026-11-29
- **Decision makers**: the decider, `@napkinstack-admin`; proposed by an agent (ines, session 6d0d035f-1be2-4d35-a8ff-cee4cba315df)
- **Scope**: project — the macOS build, sold; modules `shell` (the trial and the purchase) and `install` (the
  sandboxed package, its signing, its upload). Its trial: [PDR-0010](../pdr/0010-on-macos-a-14-day-trial-through-the-mac-app-store.md).
- **Reversibility**: costly — Apple holds the customers and their purchases; a later direct sale would be a second
  build and a second licence.

---

```mermaid
flowchart LR
    L["Linux"]:::sys --> R["its repositories<br/>free"]:::free
    W["Windows"]:::sys --> MS["Microsoft Store<br/>sells, licenses, updates<br/>(PDR-0004)"]:::store
    M["macOS"]:::sys --> AS["Mac App Store<br/>sells, licenses, updates<br/>(this record)"]:::store
    AS --> SB["sandboxed build<br/>system sound + microphone<br/>(the spike, 2026-11-29)"]:::proof
    classDef sys fill:#374151,color:#fff
    classDef free fill:#065f46,color:#fff
    classDef store fill:#1e3a8a,color:#fff
    classDef proof fill:#5b21b6,color:#fff
```

**Legend** — grey: a system · green: free · blue: a store that sells, licenses and updates · violet: what was
measured before deciding.

## Context

ADR-0017 (accepted 2026-11-20) sells Kitokey on macOS outside the App Store: a merchant of record, an Ed25519 key
checked offline, Tauri's updater. Its merchant was never settled: FastSpring's quote did not come, and the study
was reopened on 2026-11-21 ([payments portfolio](../project/reviews/2026-11-21-payments-portfolio.md)). Its section
*What the Mac App Store would change* left one question open: whether Kitokey can record another application's sound
inside the App Sandbox, which the Mac App Store requires. Windows already goes through the Microsoft Store
([PDR-0004](../pdr/0004-windows-through-the-microsoft-store.md)), which sells, licenses and updates it.

## Problem

Now that the sandbox is measured, does Kitokey sell on macOS through the Mac App Store rather than through a
merchant of its own?

## Constraints

- PDR-0001: no account, nothing sent by Kitokey to check a licence; a one-time price; the meetings never locked when
  a trial ends.
- No server of ours (ADR-0017's constraint, unchanged).
- App Review Guidelines ([Apple](https://developer.apple.com/app-store/review/guidelines/), read 2026-11-29),
  2.4.5: (i) « They must be appropriately sandboxed »; (ii) « They must be packaged and submitted using technologies
  provided in Xcode; no third-party installers allowed »; (iv) « They may not download or install standalone apps,
  kexts, additional code, or resources to add functionality or significantly change the app from what we see during
  the review process »; (vi) « They may not present a license screen at launch, require license keys, or implement
  their own copy protection »; (vii) « They must use the Mac App Store to distribute updates; other update
  mechanisms are not allowed ». 4.2.3 (i): « Your app should work on its own without requiring installation of
  another app to function. »
- The Apple Developer Program account was created on 2026-11-29 and awaits Apple's validation.

---

## Prior art

**Dominant convention of the field:** an indie Mac app that needs nothing the sandbox forbids is sold in the Mac App
Store; one that does (a system extension, a self-updater, its own licence) is sold direct.

**References examined** (each page read 2026-11-29):

| Reference | What it does | Applicable here? |
|---|---|---|
| The spike `spikes/mas-sandbox/` (branch `spike/mas-sandbox`, 7ea0c16f, never merged; CI run 46303268375) | A Swift app signed ad hoc with `com.apple.security.app-sandbox` and `com.apple.security.device.audio-input` records by three paths while an app outside the sandbox plays 440 Hz. Threshold committed before any run (0806ad3c, 19:26 UTC; the run 19:51 UTC): a path is viable above −50 dBFS with its dominant frequency within ±10 Hz of 440 Hz; the Mac App Store is possible when path 1 or 2 is viable | Yes: the measure this record rests on (below) |
| Good Snooze's « Whisper Transcription » ([Mac App Store](https://apps.apple.com/app/macwhisper/id1668083311)), by MacWhisper's developer | On the Mac App Store, local transcription with « un modèle embarqué téléchargeable pour une utilisation hors ligne » (a downloadable model, used offline); « Requires macOS 15.0 or later » | Yes: a transcription app whose model is downloaded after installation passed App Review — the prior art for 2.4.5 (iv) |
| [Granola](https://www.granola.ai/) | « Available for macOS, Windows, iOS, Android », « Download for free » from its own site; no Mac App Store listing found | No: an account and a service, sold by subscription |
| [Otter](https://otter.ai/integrations/desktop) | « Desktop app for Windows and Mac », a `.dmg` from its own servers | No: a service with an account |
| [cpal's changelog](https://github.com/RustAudio/cpal/blob/master/CHANGELOG.md) | 0.17.0 (2025-12-20): « **CoreAudio**: Support for loopback recording (recording system audio output) on macOS > 14.6 »; 0.18.0 fixes its aggregate device and its tap | Yes: `kitokey-capture` records through `cpal` 0.18.2 |
| [`AudioHardwareCreateProcessTap`](https://developer.apple.com/documentation/coreaudio/audiohardwarecreateprocesstap(_:_:)) | Available from macOS 14.2 (the page's platform data) | Yes: the spike's path 1 |

**The spike's two runs** (Apple M4 Max, macOS 27.2.1 (26B131), `sandboxed: true` read by the app itself): with AirPods
on, the tone playing in the headphones; then on the Mac's speakers.

| Path | AirPods: status, dominant, RMS, buffers | Speakers: status, dominant, RMS, buffers | Viable |
|---|---|---|---|
| 1. Core Audio process tap | ok, 440 Hz, −15.1 dBFS, 475 | ok, 440 Hz, −15.1 dBFS, 480 | yes, both runs |
| 2. ScreenCaptureKit audio | ok, 440 Hz, −15.1 dBFS, 259 | ok, 440 Hz, −15.1 dBFS, 262 | yes, both runs |
| 3. Microphone (control) | heard, not the tone: 107 Hz, −29.3 dBFS, 30 | ok, 440 Hz, −31.9 dBFS, 52 | speakers: yes; AirPods: no, as expected |

Result files, kept by the team beside the spike: `kitokey-sandbox-result.json` (AirPods, sha256
`aa7d2c19be2cb48307df9fdd154c4147359395c9feb24316eccc1db84226d2bc`) and `kitokey-sandbox-result-speakers.json`
(speakers, sha256 `09c6a954d033a95df93ce774de93eecd63ff34bd749ef9d46cda3900d4d5e08b`).

- **The system's sound is recorded inside the sandbox by both of Apple's paths**, about 35 dB above the threshold.
- **The capture does not depend on the output device**: with AirPods on, the tone went to the headphones and paths 1
  and 2 still recorded it at the same level — a call heard in a headset, the case a meeting recorder meets most.
- **The microphone records in the sandbox**: on the speakers it heard the tone. With AirPods it delivered sound but
  not the tone, which played in the headphones, not in the room: expected.

**Limits of the spike.** One Mac and one version of macOS (Apple silicon, 27.2.1); not run on an Intel Mac nor on
macOS 14 or 15. A Swift program, not Kitokey: `cpal`'s loopback was not run in the sandbox (its changelog speaks of a
tap and an aggregate device; that it uses the same process tap is an assumption). Signed ad hoc, not with an Apple
Distribution certificate and a provisioning profile, and not reviewed by Apple.

---

## Options considered

### Option A — the Mac App Store
- **Description**: Kitokey on macOS is a sandboxed build, signed for the Mac App Store, uploaded by CI, tested on
  TestFlight, sold by Apple; its trial and its purchase are in-app purchases (PDR-0010); updates are Apple's.
- **Advantages**: no merchant, no licence key, no updater, no signing key of ours to keep — with Windows in the
  Microsoft Store, every paid system is sold, licensed and updated by its store; Apple's payment sheet and refunds.
- **Drawbacks**: Apple takes « 15% on paid apps » under the [Small Business Program](https://developer.apple.com/app-store/small-business-program/)
  (proceeds under 1 million USD) — about €10.35 at €69, against about €3.95 for Paddle's « 5% + 50¢ » (ADR-0017);
  App Review may question the models downloaded after installation (2.4.5 iv); the trial is time-based only.
- **Cost of getting out**: a direct build beside it (ADR-0017's design, never built), the App Store's buyers kept.

### Option B — both, direct and in the App Store
- Two builds, two licences, two update paths. Set aside: it pays only if App Review refuses the models.

### Option C — do nothing: ADR-0017 as decided
- A merchant still to settle, a key batch and its offline signing key, Tauri's updater and its signing key: four
  deliverables (D133, D135, D136, D138) and two keys the decider must never lose.

---

## Decision

**Option A.** Kitokey on macOS is sold through the Mac App Store, decided by the decider on 2026-11-29.

- **The build**: sandboxed, with the spike's entitlements — `com.apple.security.app-sandbox`, « whether the app may
  use access control technology to contain damage to the system and user data if an app is compromised », and
  `com.apple.security.device.audio-input`, « whether the app may record audio using the built-in microphone and
  access audio input using Core Audio » — plus `com.apple.security.network.client`, « whether your app may open
  outgoing network connections », for the models' download and a summary service the user names (each quoted from
  Apple's entitlement pages, 2026-11-29). Whether Kitokey's helper programs need `com.apple.security.inherit` is
  **not verified**: its page did not load. Signed with an Apple Distribution certificate and a provisioning profile,
  packaged as 2.4.5 (ii) asks, uploaded to App Store Connect by CI, on TestFlight before review.
- **The trial and the purchase**: in-app purchases through StoreKit, as [PDR-0010](../pdr/0010-on-macos-a-14-day-trial-through-the-mac-app-store.md) decides.
- **Updates**: the Mac App Store's. Tauri's updater is never built (2.4.5 vii).
- **The models' download** (2.4.5 iv): kept, as Good Snooze's Mac App Store app does; the review notes say what is
  downloaded and why. **Kitokey works without Ollama** (4.2.3 i): the transcript is made without minutes, as today.
- **The minimum macOS** is what `cpal`'s loopback needs, « macOS > 14.6 », unless the build shows otherwise.

ADR-0017 stays for what is not sold: its *Rejected alternatives* and its merchants' table remain the record of the
study. Its key format and its updater are superseded, never built.

### Deviation from the convention

None: the convention for an app that needs nothing the sandbox forbids.

---

## Success criterion

> We will consider this was the right call if **Kitokey's macOS build passes App Review and is on sale in the Mac
> App Store, its trial and its purchase through StoreKit, with no merchant, key or updater of Kitokey's** before
> **2027-01-31**.

What we do if it is not: if App Review refuses the models' download, ship them in the package if its size allows,
else option B with ADR-0017's design, as a new record.

---

## Consequences

**Positive:**
- No merchant to settle, no key batch, no updater, no signing key of ours: D133, D135, D136 and D138 are withdrawn.
- One rule for every paid system: its store sells, licenses and updates.

**Negative and accepted debt:**
- About €6.40 more per sale at €69 than Paddle's rate.
- The trial is time-based only (PDR-0010); PDR-0001's « or 10 meetings » is not kept on macOS.
- The review's answer on the models is known only at the first submission.
- The spike's limits (above): the build's own run on CI and on a person's Mac proves `cpal` in the sandbox.

**Impacts on other modules or contracts:**
- `shell`: StoreKit's trial and purchase on macOS; no licence key, no updater.
- `install`: the sandboxed package, its entitlements, its signing for the Mac App Store, its upload.
- `capture`: none expected; its loopback runs inside the sandbox as the shell's helper.

**Rule to automate:** a test of the macOS build reads its entitlements from a file of the repository, each with its
reason, and fails on one that is not there (D134).

---

## Rejected alternatives

- **ADR-0017's direct sale** (option C): a merchant not settled after nine days, and two keys to keep forever, for
  a saving of about €6.40 per sale.
- **Both channels** (option B): two builds and two licences without a need for the second.
