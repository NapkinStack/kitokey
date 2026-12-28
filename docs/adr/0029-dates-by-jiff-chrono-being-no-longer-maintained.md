# ADR-0029 — Dates and hours by jiff, chrono being no longer maintained

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — on the decider's word of 2026-12-28, brought by the coordinator (#2044)
- **Date**: 2026-12-28
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: project — `capture`, `transcription` and its `voices`, `shell`, `summary`
- **Reversibility**: easy — each program calls the library from a few lines, and no file it writes changes

---

```mermaid
flowchart LR
    subgraph shipped["In the programs"]
        A["capture"]:::now --> J["jiff 1.x"]:::new
        T["transcription,<br/>voices"]:::now --> J
        S["shell"]:::now --> J
        M["summary"]:::now --> J
        B["trash 5.4.2"]:::watch --> J
        S --> B
    end
    subgraph tests["In export's tests only"]
        I["icalendar"]:::watch --> C["chrono"]:::old
    end
```

**Legend** — blue: our programs · green: what this decision brings · orange: a library of others, to watch · brown: what goes
away from the programs.

## Context

- chrono is told unmaintained since 2026-11-17, no version excepted
  ([RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)), by its own maintainer, whose README says
  « deprecated and no longer maintained ». It is no known vulnerability. A version 0.4.46 came out on 2026-12-10 all the same.
- Our check of the dependencies excepts it until 2027-03-31 (`modules/install/dependencies/deny.toml`, #1939).
- What depends on it, read in the lock files of `main` at e06602fd:

| Program | Directly | Through another library |
|---|---|---|
| `capture`, `summary`, `transcription`, `voices` | yes | no |
| `shell` | yes | `trash` 5.2.9, on Linux: the date of deletion |
| `export` | **no** | `icalendar` and `lopdf`, for its tests alone |

- What they ask of it: the local time with its offset, written in RFC 3339 to the second (all five) or the millisecond (`shell`);
  the same read back, compared, and its day taken (`shell`); a day and a folder's name read by a pattern, days and months
  added, the hour in French and in English (`shell`).

## Problem

Which library gives our programs dates and hours, now that chrono takes no more fixes?

## Constraints

- Linux, Windows and macOS, in programs that run several threads.
- The files already written are read as before, and those written keep their form: the contracts do not change.
- A licence `deny.toml` already accepts.

---

## Prior art

**Dominant convention of the field:** leave for jiff. chrono's maintainer and the advisory name it first, `time` second.

**References examined** *(all read on 2026-12-28; downloads: [crates.io](https://crates.io), last 90 days)*:

| Reference | What it is | Applicable here? |
|---|---|---|
| [jiff](https://github.com/BurntSushi/jiff) 1.1.1, 2026-12-09 | 1.0 on 2026-11-15, « an indefinite commitment to 1.x.y ». 200,983,678 downloads, 4,162 crates depend on it. MIT or Unlicense. No RustSec advisory | **Yes** |
| [time](https://github.com/time-rs/time) 0.3.55, 2026-08-01 | 321,849,738 downloads, 8,147 crates depend on it. Two advisories, both corrected since. Already in our programs, through others | No: see option 2 |
| [sad-chrono](https://crates.io/crates/sad-chrono) 0.5.2 | A fork of chrono, born on 2026-11-18. 44,357 downloads, 3 crates depend on it | No: five weeks old |
| [ironchrono](https://crates.io/crates/ironchrono) 0.4.46 | Another, born on 2026-11-24, one version. 321 downloads | No: the same |
| [chrono's own thread](https://github.com/chronotope/chrono/issues/1768) | Its maintainer would hand it over only to somebody of standing; nobody named by 2026-12-28 | No continuation to follow |

**Where the field is going** *([crates.io](https://crates.io), downloads a day, millions, all versions, read on 2026-12-28)*:

| | 1 to 21 October 2026 | 30 November to 20 December 2026 | Change |
|---|---|---|---|
| jiff | 1.42 | 3.24 | +128 % |
| time | 2.89 | 4.35 | +51 % |
| chrono | 2.83 | 4.21 | +49 % |

jiff grows the fastest, and time is still the more used of the two. What rules time out is what it does not do, months added to a
day and the zone read again on Linux, not its audience.

---

## Options considered

### Option 1 — jiff

- Advantages: all we ask is there, months added to a day included. The system's zone is read again every five minutes, so a
  window left open for days follows a change of zone. On chrono's own ground, our trial gives the same text (below).
- Drawbacks: a program grows by about 0.3 MB, and by 0.6 MB on Windows, which has no table of time zones and must carry one
  (measured on Linux, a program of one line: chrono +69 kB, jiff +407 kB, with the table +661 kB). That table ages with our version.
- Cost of getting out: the same lines as today.

### Option 2 — time

- Advantages: already compiled in our programs.
- Drawbacks: it adds no months to a day, which « in six months » needs. On Linux, in a program with several threads, it does not
  read the zone again (`sys/refresh_tz/unix.rs`, 0.3.55): the hour stays the one of the zone at the start.

### Option 3 — a fork of chrono

- Advantages: nearly nothing to change.
- Drawbacks: we would trust, for years, somebody the field does not know yet. An advisory on it would bring us back here.

### Option 4 — Do nothing

- No known defect today, but none would be corrected, and the exception must be argued again on 2027-03-31.

---

## Decision

**Option 1**, jiff 1.x, everywhere the programs use chrono. It is the only one that does all we ask and is maintained.

- **Features**: `default-features = false`, with `std`, `tz-system`, `tzdb-zoneinfo` and `tzdb-bundle-platform`. The last one is
  required: without it Windows has no zone and would write UTC. It adds nothing on Linux nor macOS.
- **Written** by `ZonedDateTime::now().strftime("%Y-%m-%dT%H:%M:%S%:z")`, with `%.3f` after `%S` for the milliseconds.
- **Read** in one function of `shell`, in place of its nine calls. Three traps, each seen in our trial:

| Given | chrono today | jiff | So |
|---|---|---|---|
| `…T07:00:00Z` | read | refused by the pattern `%:z` | never read an instant with the pattern alone |
| `…T07:00:00+01:00` | keeps +01:00 | `Timestamp` gives the instant and drops the offset | the day of a meeting is read with `Pieces`, which keeps it |
| no seconds, `+0100`, `[Europe/Paris]` | refused | read by `Timestamp` and `Pieces` | the function refuses what is refused today, held by a test |

**In what order.** After 1.2.0, each module in its next lot; `summary`, which has none, alone. No code before this decision is accepted.

| Order | Module | With |
|---|---|---|
| 1 | `capture` | #1939, a pull request of its own: #2038 was closed by #2036 without it |
| 2 | `transcription` and `voices`, together: one depends on the other | #2039 |
| 3 | `shell` | #2040 |
| 4 | `summary`, whose library gives a chrono type to its callers (`at`) | #1939, a pull request of its own |
| 5 | `install`: the exception | once the four are merged |

`export` changes nothing in what it ships. Its tests keep chrono as long as `icalendar`, which reads our calendar files there,
depends on it (0.17.19, 2026-12-27, still does): the exception is then kept for it alone, and says so.

**What this decision does not settle: `trash`.** Its version 5.4.2 leaves chrono for jiff, and is also its last: « the crate is
unmaintained », says [its README](https://github.com/Byron/trash-rs) (2026-12-13). It is taken before 1.2.0, in #2033, for what it corrects, one point of which touches our
promise: on Windows, before 5.4.1, a file on a network share is « deleted permanently without asking » and the call
answers success ([its changelog](https://github.com/Byron/trash-rs/blob/master/CHANGELOG.md)); we ship 5.2.9. Not tried here. It brings jiff into the shell on
Linux, beside chrono until step 3. What comes after `trash` is a decision of its own.

---

## Success criterion

> We will consider this was the right call if **no program we ship depends on chrono, and the tests of dates pass on Linux,
> Windows and macOS with no file of a meeting changed in form** is observed before **2027-03-31**.

What we do if it is not: read the exception again on that date, with the module that is late named in it.

---

## Consequences

**Positive:** a library that takes fixes; the exception leaves our programs.

**Negative and accepted debt:**

- About 0.3 MB for each of the five programs, 0.6 MB on Windows, before compression.
- A country that changes its hour is followed on Windows by our next version, not by the system's update.
- Where jiff does not find the zone, it writes UTC and gives no error: the instant stays right; the local hour, its offset and
  « today » do not. The cases known are below.
- A sixtieth second (`:60`) is read as `:59`.
- Tried on Linux alone: Windows and macOS are read in jiff's documentation until CI plays them.

**Where the local hour is lost or wrong** *(read or played on 2026-12-28 with jiff 1.1.1 and chrono 0.4.46)*:

| System | Case | jiff | chrono | Known how |
|---|---|---|---|---|
| Windows | the zone is « Kamchatka Standard Time » or « Mid-Atlantic Standard Time » | UTC: its fixed table of names (`tz/system/windows/windows_zones.rs`) holds neither | the hour Windows gives | read, not played |
| Windows | the person turned off the automatic change of hour (`DynamicDaylightTimeDisabled`) | summer time in summer, probably: only the zone's name is used (`tz/system/windows/mod.rs`) | asks Windows for its rules | read, not played |
| Linux | `TZ=localtime`, `TZ=:localtime` | UTC | the system's hour | played |
| Linux | `TZ=CET-1CEST`, a summer time without its rule | UTC; with its rule, right | the system's hour | played |
| Linux | `TZ=posix/Asia/Kolkata` | UTC; `Asia/Kolkata` is right | +05:30 | played |
| Linux | a wrong name, `TZ=Nowhere/Bad` | UTC | the system's hour | played |

No report of the two Windows cases was found in jiff's issues on 2026-12-28. For `TZ`, one is open on what it accepts
([#419](https://github.com/BurntSushi/jiff/issues/419)), and refusing a summer time without its rule is intended
([#689](https://github.com/BurntSushi/jiff/issues/689)). `TZ=/etc/localtime` is read rightly. *(Assumption:
few people set `TZ` for a desktop program.)*

**Impacts on other modules or contracts:** none. `made`, `started` and `stopped` keep their form.

**Context files this changes:** none.

**Rule to automate:** cargo-deny's `bans` refuses chrono in every program, except under `icalendar` and `lopdf`, which `export`'s
tests use; set with the exception's change, in `install`. Tried on 2026-12-28 with the version pinned there (0.22.3): with
`icalendar` alone it refuses `export`; with both it passes. chrono 0.4.45 will stay written in the shell's lock file after step 3,
under `serde_with`, which does not compile it: on a copy of the shell without its own chrono, the rule passes.

In each module, a test under `TZ=Asia/Kolkata` holds the offset, as `transcription` has today; it is
Unix only, so Windows needs one that compares the offset with the system's; neither sees the cases of the table above.

---

## Rejected alternatives

- **Our own few lines over the system's calls**: three systems, and the rules of the zones are where such code goes wrong.
- **UTC everywhere, the page making it local**: it would change the contracts, and lose the hour the meeting had where it was held.
- **chrono kept until an advisory on a real defect**: the change would then be made in haste, in five programs at once.
