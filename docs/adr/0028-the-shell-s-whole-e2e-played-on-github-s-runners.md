# ADR-0028 — The shell's whole e2e played on GitHub's runners, the workstation its second place

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted by the decider's approval of the pull request that brings it (#1921); proposed until then
- **Date**: 2026-12-23, brought up to date on 2026-12-25
- **Decision makers**: the decider, `@napkinstack-admin`; proposed by an agent (sam, session 2816e982-f49e-49db-afd7-da524c3a2757), at the coordinator's request
- **Scope**: project — `.github/workflows/e2e.yml` and `modules/shell/scripts/`
- **Reversibility**: easy — both places run the same scripts; going back is no longer putting a label

---

```mermaid
flowchart LR
    PR["a pull request's head"]:::head --> L{"KITOKEY_E2E<br/>=local?"}:::ask
    L -- "no, the default" --> G["GitHub: seven runners,<br/>a shard each"]:::hosted
    L -- "yes, said by hand" --> W["the workstation:<br/>seven shards side by side"]:::local
    G --> J["e2e_sharded.sh judge:<br/>one text, one verdict"]:::same
    W --> J
    classDef head fill:#374151,color:#fff
    classDef ask fill:#581c87,color:#fff
    classDef hosted fill:#1e3a8a,color:#fff
    classDef local fill:#92400e,color:#fff
    classDef same fill:#065f46,color:#fff
```

Legend: grey, what is played; purple, the choice; blue, GitHub's machines; amber, the workstation; green, what is
the same in both places.

## Context

The shell's whole e2e is owed before each of its merges. It is played on the decider's workstation, which they work on.

| Measured on 2026-12-23 | Workstation | GitHub |
|---|---|---|
| Runs read | the last 60 kept, since 2026-12-18 | 6, all of #1854 |
| Length of a whole run | median 1012 s, from 743 to 1260 s | 18 to 25 min |
| Red runs | 16 of 60, causes not sorted | 4 of 6, while #1854 was being mended: no rate |
| Runs at once | one, under a lock | two: 7 jobs each, 20 at once for the account [R1] |
| Checks at 333489ad | 5,638 | 5,638, the same ones (run 51271980846) |

#1854 gave the means: the same shards, the same scripts, one container that lists the system's packages. #1856 gave
the trigger, a label. Both are on main since 2026-12-23.

## Problem

Where is the whole e2e that a merge of the shell owes played?

## Constraints

- What a merge requires is a record made by `nstack attest`, which runs the checks on the machine it is called on.
- The agents' Apps may not start a workflow by hand; they may put a label.
- A pull request's code runs before it is reviewed: a read-only token, no secret, never `pull_request_target`.
- The decider said yes on 2026-12-23 to a few pull requests played on both sides, then to this record. On 2026-12-25 they
  asked for the change at once: the ten runs are watched while it is used, no longer waited for.

---

## Prior art

**Dominant convention of the field:** end-to-end tests run in the forge's CI, cut in shards of a job each, their
reports merged by a last job.

**References examined:**

| Reference | What it does | Applicable here? |
|---|---|---|
| Playwright, *Sharding* [R2] | One shard a CI job; `merge-reports` puts their reports together in a job of its own | Yes: this is the workflow's shape. Its tool, no: the scenarios drive WebKitGTK by WebDriver |
| Tauri, *WebDriver, Continuous Integration* [R3] | The application driven on GitHub Actions, on Linux with a fake display | Yes: the same kind of application on the same runners |
| GitHub, hosted runners [R1][R4][R5] | Standard Linux machines, 4 processors and 16 GB, free for a public repository | Yes: this repository is public |

**Why the convention is not enough:** it is followed. The workstation stays as a second place, because the same
scripts give it at no cost of writing.

---

## Options considered

### Option 1 — GitHub for the whole run, the workstation for the rest (taken)

- Advantages: the workstation is free during a merge; two pull requests are played at once; a machine is new each time.
- Drawbacks: about 5 minutes longer; two systems to keep alike; GitHub away, the run waits or goes back to the workstation.
- Cost of getting out: one line of `modules/shell/MANIFEST.yaml`.

### Option 2 — Both places, every time

- Advantages: a red of one place alone is seen at once.
- Drawbacks: the workstation is held as today, which is the problem.

### Option 3 — The internal Mac mini, or a machine of our own

- Drawbacks: ADR-0024 keeps pull requests off that machine, and it is no Linux desktop; another machine is one to buy and keep.

### Option 4 — Do nothing

- Advantages: no change to what a merge requires.
- Drawbacks: a median of 17 minutes of the decider's machine for each whole run, one at a time.

---

## Decision

**Option 1.** The whole e2e a merge owes is played on GitHub, at the head that will merge.

| | What | From when |
|---|---|---|
| In place | The shards on GitHub's runners (#1854), started by the label « e2e-github » (#1856) | On main since 2026-12-23 |
| The change | The shell's `e2e` command judges GitHub's run of the commit | The merge of the shell's pull request that writes it, after this record; until then the workstation plays the run |
| The way back, for one run | `KITOKEY_E2E=local`: the same command plays the shards on the workstation | The same merge |

**Never a silent fallback**: with no run on GitHub, or GitHub away, the command fails and gives the line that plays the run
here. A person or an agent chooses it, and the record's text says which place played.

What stays on the workstation:

- the other checks `nstack attest` runs;
- the partial runs, a few scenarios while a change is written;
- a red played again;
- what needs real sound, or a model that writes: the bench of `capture`, and the runs with Ollama.

### How the merge's record takes GitHub's result

Read in nstack 0.49.0, whose code for this is 0.48.0's, the version used here [R6]:

- `nstack attest` has no option that takes a result from elsewhere: it runs its fixed list of checks where it is called.
- One of them, `Module checks`, runs the module's own `e2e` command from its `MANIFEST.yaml`. nstack judges that
  command's exit code and the logs it leaves in `$NSTACK_EVIDENCE`, not where the scenarios were played.

So the project can do it with no change to nstack. Its maintainers answered on 2026-12-25, relayed by the coordinator,
from their code and their ADR-0006, without trying it: such a record may be called *attested*, in this sense: **the
module's command ran here, and judged the forge's run for this commit**. It never says that the e2e ran on the
workstation. They set four conditions, all required:

1. The command fails with no run, and on a run of another commit, of another workflow, not finished or not successful.
2. It prints the run's address, its commit and its attempt, and the test sheet's *Evidence* column names that run.
3. It puts the run's logs and its `flaky.txt` in `$NSTACK_EVIDENCE`: without them, neither the audit of the logs nor the
   rule on flaky tests sees anything.
4. The commit is therefore pushed, and its run finished, before `nstack attest` is called.

**Two ways to give the merge its result:**

| | The `e2e` command judges the run (taken) | The e2e leaves `MANIFEST.yaml`, a job the forge requires |
|---|---|---|
| What is written | A command that finds the run, checks it and fetches its logs | A setting of the forge, the decider's; no command |
| What the record says of the e2e | That the run was judged, and which one | Nothing |
| The workstation, when GitHub is away | The same command plays the shards here, once asked | The required job blocks the merge until GitHub is back |

The first is taken: the record stays the one place where a merge reads all it owes, the logs are still audited, and
the workstation stays a second place. The second is simpler; it is the way back if the command proves hard to keep right.

## Success criterion

> We will consider this was the right call if, over the first ten whole runs that a merge of the shell takes from GitHub,
> before **2027-01-15**: `e2e_same_checks.py` finds the same checks as on the workstation each time the two are compared;
> at most one run is red on GitHub by a check that is green on the workstation at the same commit; and their median is
> under 30 minutes.

What we do if it is not: the e2e goes back to the workstation, by the manifest's line, and this record is abandoned with
the figures.

**What the workstation still plays, so that this stays measured:**

- **Three whole runs of the ten**, the first, the fifth and the tenth, at the same commit: the same checks are compared there.
  About 50 minutes of the workstation in all, where ten would take 2 h 50 (1012 s each, the median above).
- **Every check red on GitHub**, its scenario alone, at the same commit: so the second threshold is read over the ten.

What the sample cannot see: a check that GitHub alone stopped making, in one of the seven runs not compared.

The count starts with #1917, the first merge of the shell played whole in both places, before the command is written.
A run is counted once, by its first result: a label put on again to replay a red is written down, never counted.

| # | Pull request, commit | Run | GitHub | Workstation: whole (1, 5, 10), or the red replayed | Same checks (1, 5, 10) | Length |
|---|---|---|---|---|---|---|
| 1 | #1917, ca49dc7a | [51827211446](https://github.com/NapkinStack/kitokey/actions/runs/51827211446) | green | whole: green, 1076 s | yes: 6,421 in both | 25 min |

---

## Consequences

**Positive:** the workstation is given back during a merge; an outside contributor's change can be played as ours are.

**Negative and accepted debt:** `fedora:45` and rustup's installer are not pinned, so a change of theirs can turn a run
red with nothing changed here; the workflow names its seven shards by hand; a run's text is kept 14 days by GitHub.

**Impacts on other modules or contracts:** none.

**Context files this changes:** the shell's `README.md`, `AGENTS.md` and `MANIFEST.yaml`, in the pull request that writes the command.

**Rule to automate:** a test of each refusal of condition 1, and of what conditions 2 and 3 ask the command to leave, in
the same pull request. `judge` already refuses shards of two commits, or one that does not say its own.

---

## Rejected alternatives

- A run at each push: seven machines each time, for heads that will not merge.
- `workflow_dispatch`: a person's gesture for each run.
- `pull_request_target`: it would give unreviewed code the base's rights.

---

## References

Read 2026-12-23, [R6] 2026-12-25.

- [R1] GitHub Docs, *Actions limits*: https://docs.github.com/en/actions/reference/limits
- [R2] Playwright, *Sharding*: https://playwright.dev/docs/test-sharding
- [R3] Tauri, *WebDriver, Continuous Integration*: https://v2.tauri.app/develop/tests/webdriver/ci/
- [R4] GitHub Docs, *GitHub-hosted runners reference*: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
- [R5] GitHub Docs, *GitHub Actions billing*: https://docs.github.com/en/billing/concepts/product-billing/github-actions
- [R6] nstack v0.49.0: `src/napkinstack/attest.py` (`CHECKS`, `capped`), `modules.py` (`run_verb`), `evidence.py`
  (`finish`), and the handbook's `07-governance.md` §7 and `glossary.md`: https://github.com/NapkinStack/engineering-os/tree/v0.49.0
