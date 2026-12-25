# ADR-0027 — Technical error reports in Sentry's format, passed on by a relay on kitokey.com

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Proposed
- **Date**: 2026-12-25
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `site`, one function more (D266); the format is the one `shell` sends (D265)
- **Reversibility**: easy for the server that reads the reports, one setting; hard for the address, which every version
  installed keeps

---

```mermaid
flowchart LR
    K["Kitokey<br/>on a computer"]:::ours -->|"one report,<br/>Sentry's format"| R["The relay<br/>kitokey.com/reports"]:::relay
    G["The signed list<br/>of models, on GitHub"]:::out -.->|"read once an hour"| R
    R -->|"the closed list's fields,<br/>no sender's address"| S["The server the setting names:<br/>GlitchTip, Bugsink, Sentry"]:::out
    R --- D["Dropped: any other field,<br/>every header received"]:::kept
    classDef ours fill:#065f46,color:#fff
    classDef relay fill:#1e3a8a,color:#fff
    classDef out fill:#7c2d12,color:#fff
    classDef kept fill:#374151,color:#fff
```

**Legend** — green: the person's computer · blue: what this decision adds · brown: other people's servers or software ·
grey: what goes no further · dotted: a read that carries nothing of a report.

## Context

- [PDR-0014](../pdr/0014-technical-error-reports-are-sent-by-default-until-the-person-turns-them-off.md) sends technical error
  reports to Kitokey's own address, where a relay drops what is not on its closed list and stops the sender's IP address.
- The server that reads the reports is not chosen. A version already installed never learns a new address.
- `site` already runs one function on Cloudflare Pages ([ADR-0021](./0021-the-site-asks-a-visitor-s-e-mail-for-the-release-through-a-pages-function-and-brevo-s-double-opt-in.md)).

## Problem

In which format does a report leave, and through what, so that the server is changed without a new Kitokey, and learns
neither who sent the report nor a field that is not on the list?

## Constraints

- PDR-0014, decisions 4 and 5: the closed list; the sender's address neither kept nor passed on.
- No secret in the repository (`security.md` SEC1); every call has a timeout (`operations.md` OPS2).
- Kitokey waits 10 s for an answer, keeps a report that did not leave, and tries again later (D265).

---

## Prior art

**Dominant convention of the field:** an SDK sends events in Sentry's envelope format to a server named by a DSN, an address
that holds the project and its public key. Where the sender must not reach that server directly, a relay stands before it.

**References examined** *(2026-12-25)*:

| Reference | What it does | Applicable here? |
|---|---|---|
| [Sentry's envelope](https://develop.sentry.dev/sdk/data-model/envelopes/) | One header line, then items, sent to `/api/<project>/envelope/` | **Yes**: one item, an `event` *(address not opened on that day; the format is read in the two servers below)* |
| [GlitchTip](https://gitlab.com/glitchtip/glitchtip-backend) 7.0.3 | Takes that format; the key in `X-Sentry-Auth` (read in `apps/event_ingest/authentication.py`) | **Yes**, as a server |
| [Bugsink](https://github.com/bugsink/bugsink) 2.7.3 | The same (read in `ingest/views.py`) | **Yes**, as a server |
| [Relay](https://docs.sentry.io/product/relay/), Sentry's own | A program that filters events before Sentry | No: a server to run, for a filter of one page |
| [Cloudflare's headers](https://developers.cloudflare.com/fundamentals/reference/http-headers/) | A function's request to a server of the same zone carries the visitor's address in `CF-Connecting-IP`; to another zone, a fixed address of Cloudflare's *(read through a search's extract, the page itself out of reach)* | **Yes**: it forbids a server under kitokey.com |

---

## Options considered

### Option 1 — Sentry's format, and a relay of ours in `site`

- Advantages: three servers at least read it; the server is one setting; the closed list is held a second time, away from the
  computer.
- Drawbacks: a function to keep, on the path of every report.
- Cost of getting out: the setting for the server; the relay stays as long as a version that knows its address is used.

### Option 2 — Kitokey sends to the server directly

- Drawbacks: the server sees each sender's address, and changing it needs a new version on every computer.

### Option 3 — A format of our own, stored by us

- Drawbacks: grouping, search and alerts to build, which the servers above already do.

### Option 4 — Do nothing

- PDR-0014 is not built.

---

## Decision

**Option 1.** `modules/site/functions/reports.js` answers `POST /reports`.

- **One setting**, `REPORTS_DSN`, a secret of the Pages project: the DSN as the server shows it,
  `https://<key>@<host>/<project>`. Absent or not usable, the relay answers 503 and calls nobody. A server whose name is
  kitokey.com or ends with it is not taken (*Prior art*, Cloudflare's headers).
- **The report is written anew**, never copied: each field of the list is looked for where the format has it, and kept only in a
  form Kitokey writes — a code, a version, `signal 11`, `file.rs:41`. A sentence put in a field of the list does not pass either.
  With no identifier or no code it is no report, and is refused whole, as is any other kind of envelope, a second item, or a body
  over 8 KB (a whole report is under 2 KB).
- **A place in the code never holds a folder of the person's disk.** What passes: `src/….rs:41`, Kitokey's or, after its
  `name-1.2.3/`, a crate's; the same after `library/core/`, `library/alloc/` or `library/std/`, Rust's own library, these three
  alone; the page's script by its name alone, `record.js:7`; a module by its name alone, `kitokey.exe+0x1a`.
  Any other path is dropped, and the report goes on without its place.
- **A limit accepted**: the files that the crate `read-fonts` generates, Rust's `library/panic_abort/` and any path that holds
  `..` have none of these forms. A fault in one of them is reported without its place.
- **The graphics card and its driver pass only beside a program that computes on it, `kitokey-transcription` or `kitokey-llm`,
  and that says how it ended** (PDR-0014, decision 4).
- **What a form cannot tell**: `dupont.js:3` has the form of a script's name, and « Dupont fusion » that of a card's or a system's. That each value
  is the code's, the card's or the system's own is held by the program that writes it, `shell` (D261, and D268 for the page).
- **A model is named only if it is in Kitokey's signed list**, read as `models-list/v1` says, on GitHub, at most once an hour
  for each of Cloudflare's running copies and within 2 s. The list only lets a name through, so its signature is not checked
  here. Unread, or of a form that contract refuses, the relay uses the one it
  holds and asks again at the next report; with none, the report leaves without its model and the log says so. A model that left the list is not named.
- **The sender** is in the request's headers alone: none is passed on, none is logged. The log is one line, the outcome and
  the server's status. Cloudflare does not store the log of a Pages function
  ([its page](https://developers.cloudflare.com/pages/functions/debugging-and-logging/), by a search's extract).
- **The server is asked once**, within 5 s, and a redirect is not followed. The answers:

| Answer | When | What it means for the sender |
|---|---|---|
| 200 | The server took it | Sent |
| 400, 413, 415 | It is no report, too large, of another type | The same bytes will always be refused |
| 502 | The server refused, failed or did not answer | Later |
| 503 | No setting | Later |

- **What it changes to ADR-0019**: the relay imports the list's address from the contract's `address.json`, taken in as the
  function is built. It is the second file that reaches out of `modules/site`, for that one path; `git subtree split` alone still
  builds the pages, and the relay then needs that file.

**Alternatives for the list**: a copy of the names in `site` would be a second list to keep, wrong from the next signature to the
next publication of the site; reading `shell`'s file as the site is built crosses a module's boundary, with the same delay.

---

## Success criterion

> We will consider this was the right call if, **by 2027-03-31**, the server that reads the reports was **named or changed by the
> setting alone**, with **no version of Kitokey made for it**, and **no sender's address is found in it**.

If it is not met: the relay's reason is gone, and Option 2 is weighed again by a new record.

---

## Consequences

**Positive:** the server is chosen, and changed, after the versions are out.

**Negative and accepted debt:**

- A field added to a report is dropped until the relay that knows it is live: the relay goes first.
- Anyone can post a well-formed report, as with any public DSN. What bounds it: 8 KB, the closed forms, the server's own quota,
  and a rate limiting rule in Cloudflare (*What the decider does*).
- The relay reads the signed list by the contract `models-list/v1`, `shell`'s. A list that no longer followed it would leave
  models unnamed, and nothing else would fail.

**Impacts on other modules or contracts:** `shell` sends to this address (D265) and must not try again a report refused by a 4xx,
or it would hold back those behind it. It writes a place in the forms above, on Windows too, or the relay drops it.

**Rule to automate:** `modules/site/tests/reports.test.mjs`, on two fake servers.

---

## What the decider does (no agent's: an account, a secret, a publication)

1. Choose the server, create the project in it, and set its DSN as the secret `REPORTS_DSN` in Cloudflare: *Workers & Pages* → the
   site's project → *Settings*.
2. A rate limiting rule on `/reports` in Cloudflare. ADR-0021 read one rule on the free plan, already used by `/notify`: one rule
   that matches both paths does it.
3. **Owed before a version is given the address, not written here**: the text of the privacy policy and of each store's declaration
   (D266's sixth criterion), and the sentences of the site and the README (its seventh). The decider writes them.

---

## Rejected alternatives

| Alternative | Why not |
|---|---|
| A Sentry SDK in Kitokey | Decided in cycle 20: a second HTTP client, and defaults to keep off at each update |
| Passing the report as it came, less the fields known to be bad | A field nobody thought of would pass: the list says what may leave, not what may not |
| Trying the server again from the relay | Kitokey already keeps the report and tries later; two retries multiply |
