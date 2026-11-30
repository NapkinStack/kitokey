# ADR-0023 — The search reads the meetings' files, their words folded by ICU4X

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Proposed
- **Date**: 2026-11-30
- **Decision makers**: the coordinator, on D127's slicing (2026-11-30); proposed by an agent (ines, session
  fd16d77d-f028-4480-9570-417605448c47)
- **Scope**: module `shell` — D127 (a), the search in the summaries and the transcripts
- **Reversibility**: easy — one module, `src/search.rs`, behind one command, `searched`

---

```mermaid
flowchart LR
    W["the window<br/>the sidebar's search"]:::ui -->|"searched(typed)"| C["searched<br/>off the window's thread"]:::rust
    C --> S["search::found<br/>stops when a newer one is asked"]:::rust
    S --> F["each meeting's files<br/>title · minutes.md · transcript.jsonl"]:::file
    S --> N["folded<br/>ICU4X: NFD, marks taken away"]:::dep
    classDef ui fill:#1e3a8a,color:#fff
    classDef rust fill:#374151,color:#fff
    classDef file fill:#065f46,color:#fff
    classDef dep fill:#7c2d12,color:#fff
```

**Legend** — blue: the window · grey: the shell's Rust · green: the files on disk, read as they are · brown: the
dependency this record takes.

## Context

D127 finds a word in the meetings' summaries and transcripts, not their titles alone. The window's own search
already reads words « accents and case aside »: `folded` in `ui/window.js` is `normalize("NFD")`, the marks taken
away (`\p{M}`), lower case. The text now lives in each meeting's files, read in Rust: the Rust side must fold the
same way, or a word the window finds in a title would be missed in a transcript.

## Decision

1. **The files are read as they are, no index**, for D127 (a). Whether a scan holds at 500 meetings is D127 (b)'s
   measure, on the release package, against D105's budget; an index (SQLite's FTS5) comes only if the measure says
   the scan misses, with its own record.
2. **Words folded by ICU4X**: `icu_normalizer` (NFD) and `icu_properties` (the general category Mark), 2.4.0, their
   compiled data alone (`default-features = false, features = ["compiled_data"]`): the same Unicode algorithm the
   window's `String.prototype.normalize` runs.

## Prior art

| Option | What | Kept? |
|---|---|---|
| ICU4X (`icu_normalizer`, `icu_properties`) | The Unicode Consortium's own Rust libraries (`repository = "https://github.com/unicode-org/icu4x"`, licence `Unicode-3.0`, read in the crates' manifests 2026-11-30). Already in `Cargo.lock` and compiled into the shell through `url` → `idna` (`cargo tree -i icu_normalizer`, 2026-11-30): the lock gains no package | **Yes** |
| `unicode-normalization` | The other Rust NFD crate; not in the lock | No: a package more, for the same result |
| A table of accented letters by hand | Covers French; misses the rest Whisper transcribes | No: a wheel rebuilt, and a different answer from the window's |
| Folding in the window | The shell sends every text to the window to be folded there | No: every transcript crosses to the web view at each key |

## Success criterion

> We will consider this was the right call if, **by 2026-12-03** (cycle 12's end), D127 (b)'s measure on 500
> meetings of an hour shows the first results within D105's interaction budget on the release package, with this
> scan and this folding.

What we do if it is not: an index (FTS5, `remove_diacritics`) behind the same `search::found`, recorded then.

## Consequences

- **Positive:** the window and the shell fold alike; no package added; the search never holds the window's thread,
  and the last words typed win (`Shell::searches`).
- **Negative and accepted:** each search reads every meeting's files: its cost grows with the folder, which (b)
  measures.
- **Impacts on other modules or contracts:** none — `shell` alone; `minutes/v*` and `transcript/v1` are read as
  they are.
- **Exit strategy:** `search::folded` is one function; any NFD that removes marks replaces it.
