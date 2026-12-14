# ADR-0024 — The macOS jobs of main run on the internal Mac mini, hosted macOS otherwise

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Proposed
- **Date**: 2026-12-14
- **Decision makers**: the decider, `@napkinstack-admin`; proposed by an agent (sam, session 50f30de1-1f40-4d22-8349-d2b80d176f6c), at the coordinator's request
- **Scope**: project — `.github/workflows/macos.yml` and `macos-app.yml`; no module's code
- **Reversibility**: easy — one `runs-on` and one routing job; the Mac is removed from its runner group in one gesture

---

```mermaid
flowchart LR
    PR["pull_request<br/>(any author)"]:::untrusted --> H["macos-latest<br/>GitHub-hosted"]:::hosted
    PM["push to main<br/>(reviewed, approved)"]:::trusted --> W{"where:<br/>is MacMiniARM64-2<br/>online?"}:::route
    WD["workflow_dispatch<br/>(a person's gesture)"]:::trusted --> W
    W -- yes --> M["MacMiniARM64-2<br/>group kitokey-public<br/>label kitokey-macos"]:::mac
    W -- "no, or the API fails" --> H
    classDef untrusted fill:#991b1b,color:#fff
    classDef trusted fill:#065f46,color:#fff
    classDef route fill:#374151,color:#fff
    classDef hosted fill:#1e3a8a,color:#fff
    classDef mac fill:#92400e,color:#fff
```

Legend: red, code not yet reviewed; green, code a person reviewed or started; grey, the routing job (on
`ubuntu-latest`, a read-only token); blue, GitHub's hosted runner; amber, the internal Mac.

## Context

Kitokey's macOS jobs run on GitHub's hosted `macos-latest`: `macos.yml` (cargo check, SpeechAnalyzer) and
`macos-app.yml` (the app, built, judged, opened, Whisper on Metal). On 2026-12-14:

- **Their length.** `macos-app.yml`'s build step takes 21 min 22 s cold and 10 min 15 s with the Rust cache
  (#1665, runs 49309894896 and 49319379372); the job, 35 min 57 s and 23 min 10 s.
- **Runners missing.** GitHub's hosted macOS arm64 runners are short: 26 of 200 runs on main failed for a job
  never given one (#1165, 2026-11-19 to 2026-12-08); D193's probe waited 15 min for one and was cancelled (run
  49327463206).
- **SpeechAnalyzer unheard.** On the hosted runner (macOS 26.7.3), `SpeechTranscriber.isAvailable` is false and no
  locale is supported (D193, run 49325290849; #1569): Apple's engine cannot be measured there (D42, D193).
- **The Mac.** An internal Mac mini (Apple silicon) carries two runners, both registered at the organization:
  `MacMiniARM64`, group `napkinstack-private-runners`, for private repositories; and `MacMiniARM64-2`, group
  `kitokey-public`, which only the `kitokey` repository may use, with public repositories allowed, label
  `kitokey-macos`. **Both run under the same macOS user account.** The repository requires approval of workflows
  for all external contributors.
- **The decider's rule, 2026-12-14:** nothing runs on that machine without independent audit, review and a
  person's approval.

## Problem

Which macOS jobs may run on the internal Mac, how do they reach it and leave it when it is offline, and under which
account does its runner run?

## Constraints

- The repository is public: anyone may open a pull request.
- A pull request runs its workflows before it is reviewed, an internal one included: only code merged on main
  (reviewed and approved, `always.md` rule 2, `CODEOWNERS` on `.github/workflows/`) or a person's
  `workflow_dispatch` meets the decider's rule.
- GitHub has no fallback of its own: a job whose labels match no online runner « will remain queued until a
  runner comes online » and fails after 24 hours [R1].
- The default `GITHUB_TOKEN` cannot list self-hosted runners: its `permissions` have no `administration` entry
  [R2]; listing them asks for the organization permission « Self-hosted runners » (read) of a GitHub App or a
  fine-grained token, or `admin:org` of a classic one [R3].
- One Mac: a job on it may wait behind another; no macOS job may stay queued because the Mac is off.

---

## Prior art

**Dominant convention of the field:** GitHub's own guidance — self-hosted runners « should almost never be used
for public repositories », because « any user can open pull requests against the repository and compromise the
environment »; runners kept in groups restricted to repositories; ephemeral (one job, then wiped) where they can
be [R4][R5].

**References examined:**

| Reference | What it does | Applicable here? |
|---|---|---|
| GitHub, *Secure use reference*, hardening for self-hosted runners [R4] | Warns that runners « can be persistently compromised by untrusted code in a workflow »; asks what sensitive data « resides on the machine », since « any user capable of invoking workflows has access to this environment »; recommends runner groups as boundaries, and just-in-time runners that « perform at most one job » | Yes: the triggers are limited to reviewed code and a person's gesture; the group already restricts the repository; the shared account is the data on the machine it warns of |
| GitHub, *Managing access to self-hosted runners using groups* [R5] | « We recommend that you only use self-hosted runners with private repositories »; groups restrict which repositories may use a runner | Yes: `kitokey-public` exists and allows `kitokey` alone |
| GitHub, *Ephemeral runners* [R6] | `--ephemeral`: the runner is de-registered after one job, « you can then create your own automation that wipes the runner » | Target only: it needs automation to re-register and wipe; the persistent cache is what makes the Mac faster |
| `mikehardy/runner-fallback-action` v1.1.0 [R7] | A job that lists the runners with given labels and outputs them or a fallback label; successor of `jimmygchen/runner-fallback-action`, archived | Its pattern, yes; the action itself, no: last commit 2025-11-16, its README and `action.yml` disagree on the token it needs, and it would hold an organization read token for a dozen lines of `gh api` |
| GitHub community discussion #20019 [R8] | The open request for an automatic switch to a hosted runner | Confirms there is none native |

**Why the convention is not enough:** it is followed, not departed from: the Mac never runs a pull request. Two
gaps stay in the intermediate configuration and are described below: the shared account, and a persistent runner.

---

## Options considered

### Option 1 — Main and dispatch on the Mac, pull requests hosted, a routing job (chosen)
- Description: a first job `where` on `ubuntu-latest` decides `runs-on` for the macOS jobs. On `pull_request` it
  answers `macos-latest` without asking anything. On `push` to main and `workflow_dispatch` it lists the
  organization's runners with a read-only GitHub App token, and answers the group `kitokey-public` with the label
  `kitokey-macos` when `MacMiniARM64-2` is online, `macos-latest` otherwise, or when the API fails.
- Advantages: no unreviewed code on the Mac; no macOS job left queued when it is off; the Rust target kept on its
  disk between runs of main.
- Drawbacks: one more job (seconds on Ubuntu); a GitHub App private key in the repository's secrets, read only on
  main and on dispatch; a busy Mac makes a second job wait (it is online, not idle).
- Cost of setup: one ADR, one workflow pull request, one App permission. Of maintenance: the routing step. **Of
  getting out:** `runs-on: macos-latest` again.

### Option 2 — Everything on the Mac, pull requests included
- Rejected by the decider's rule: a pull request runs before review [R4].

### Option 3 — `mikehardy/runner-fallback-action`
- As option 1 with the action in place of the step. Rejected: see prior art.

### Option 4 — Do nothing
- macOS stays hosted: 10 min 15 s warm build, missing runners (#1165), SpeechAnalyzer never measured (D193).

---

## Decision

Option 1.

**The routing job, `where`.** On `ubuntu-latest`, `permissions: {}`. On `pull_request` it writes
`"macos-latest"`. On `push` to main or `workflow_dispatch` it mints an installation token of a GitHub App given the
organization permission « Self-hosted runners: read » and nothing else, reads
`GET /orgs/NapkinStack/actions/runners`, and writes `{"group": "kitokey-public", "labels": ["kitokey-macos"]}` if
`MacMiniARM64-2` has `status: online`, `"macos-latest"` otherwise. If the token cannot be minted, or the call fails
or takes more than 30 s, it writes `"macos-latest"`: a failure of the API sends the job to a hosted runner, never
to a wait. The App holds the organization permission « Self-hosted runners » at read, and no other permission
[R3]. Each macOS job reads it:
`runs-on: ${{ fromJSON(needs.where.outputs.runner) }}`. A group and labels together require both [R9].

**On the Mac.** `actions/checkout`'s `clean` (default true) runs `git clean -ffdx` before each job [R10]: the
working tree is wiped; the Rust target is kept outside it, `CARGO_TARGET_DIR` under the runner account's home,
and `Swatinem/rust-cache` runs only where `runner.environment == 'github-hosted'`, so the Mac does not fill the
repository's 10 GB of caches.

**The intermediate configuration (today).** `MacMiniARM64-2` runs under the same macOS user as
`MacMiniARM64`. A job on it can read that user's files: the private runner's registration (`.runner`,
`.credentials`), its working folders, and any key or token in that home. What limits it is the trigger: only code
merged on main after review and approval, or a person's dispatch, reaches the Mac.

**The target: a `kitokey-ci` account.** A standard (non-admin) macOS user owning only `MacMiniARM64-2`, run as a
LaunchDaemon so it runs with no session open. The procedure, over SSH, by a person with admin rights on the Mac:

1. **The account.** `sudo sysadminctl -addUser kitokey-ci -fullName "Kitokey CI" -password -` (standard, no
   `-admin`). Check the flags first with `sysadminctl -h` on the Mac: Apple publishes no web page for it [R11].
2. **The runner, as `kitokey-ci`.** `sudo -iu kitokey-ci`; download and check the runner as GitHub's page
   *Settings → Actions → Runners → New self-hosted runner* gives it (its version and SHA-256); then
   `./config.sh --unattended --url https://github.com/NapkinStack --token <registration token> --name
   MacMiniARM64-2 --runnergroup kitokey-public --labels kitokey-macos --replace` [R12]. Remove the old
   `MacMiniARM64-2` from the shared account first (`./config.sh remove --token <removal token>` there).
3. **The LaunchDaemon.** `svc.sh` installs only a LaunchAgent, in `~/Library/LaunchAgents`, and refuses `sudo`
   [R13]: it runs only while that user is logged in. Write instead `/Library/LaunchDaemons/
   actions.runner.NapkinStack.MacMiniARM64-2.plist`, owned by `root:wheel`, from the runner's own template
   [R14] with `UserName` = `kitokey-ci` — « only applicable when launchd is running as root » [R15] — its
   `ProgramArguments` the runner's `runsvc.sh`, `WorkingDirectory` the runner's folder; then
   `sudo launchctl bootstrap system /Library/LaunchDaemons/actions.runner.NapkinStack.MacMiniARM64-2.plist`.
   Daemons installed globally « must be owned by the root user » [R16].
4. **Checked.** The runner shows *Idle* in the group; a `workflow_dispatch` of `macos.yml` lands on it;
   `ps -o user= -p <Runner.Listener's pid>` says `kitokey-ci`.

**What the Mac brings to D193.** A real Mac's `SpeechTranscriber` — the hosted runner reports it unavailable.
D193's program (`spike/d193`, branch `d193-spike-speechanalyzer-against-whisper`) moves to main as a dispatch-only
job in the workflow pull request, and is run once by a person's dispatch on the Mac, its line added to #129.

### Deviation from the convention

None: pull requests stay on hosted runners [R4][R5].

---

## Success criterion

> We will consider this was the right call if, over the runs of `macos-app.yml` on main between the workflow's
> merge and **2027-01-31**, the median of its build step on the Mac is at most half its build step on
> `macos-latest` with the Rust cache (10 min 15 s, #1665), no macOS job on main fails for want of a runner, and a
> run made while the Mac is off lands on `macos-latest` and passes.

What we do if it is not: roll back to `runs-on: macos-latest` and remove the Mac from `kitokey-public`.

---

## Consequences

**Positive:** main's macOS jobs shorter and never left without a runner; SpeechAnalyzer measurable (D193); no
pull request code on the internal machine.

**Negative and accepted debt:** until `kitokey-ci` exists, a job on the Mac shares a user with the private runner;
the runner is persistent, not ephemeral; one Mac runs one job at a time; a GitHub App private key is kept in the
repository's secrets.

**Impacts on other modules or contracts:** none: workflows only.

**Context files this changes:** none.

**Rule to automate:** a check in the workflow pull request: no job whose `runs-on` can name `kitokey-macos` is
reachable from `pull_request` or `pull_request_target`; `pull_request_target` is used by no workflow [R17].

---

## Rejected alternatives

- Pull requests on the Mac, even internal ones: they run before review [R4].
- `pull_request_target` to reach the Mac after a label: it « will always run, regardless of approval settings »
  [R17], with the base's secrets.
- A third-party fallback action: see prior art.
- Ephemeral now: it needs re-registration and a wipe after each job [R6], and drops the persistent cache that pays
  for the Mac; kept as the target after `kitokey-ci`, if the criterion holds without the cache.

---

## References

All read 2026-12-14.

- [R1] GitHub Docs, *Self-hosted runners reference*: https://docs.github.com/en/actions/reference/runners/self-hosted-runners
- [R2] GitHub Docs, *Workflow syntax*, `permissions`: https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions
- [R3] GitHub Docs, *List self-hosted runners for an organization*: https://docs.github.com/en/rest/actions/self-hosted-runners ; *Permissions required for GitHub Apps*: https://docs.github.com/en/rest/authentication/permissions-required-for-github-apps
- [R4] GitHub Docs, *Secure use reference*, hardening for self-hosted runners: https://docs.github.com/en/actions/reference/security/secure-use#hardening-for-self-hosted-runners
- [R5] GitHub Docs, *Managing access to self-hosted runners using groups*: https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/manage-access
- [R6] GitHub Docs, *Ephemeral runners for autoscaling*: https://docs.github.com/en/actions/reference/runners/self-hosted-runners#ephemeral-runners-for-autoscaling
- [R7] https://github.com/mikehardy/runner-fallback-action
- [R8] https://github.com/orgs/community/discussions/20019
- [R9] GitHub Docs, *Choosing runners in a group*: https://docs.github.com/en/actions/writing-workflows/choosing-where-your-workflow-runs/choosing-the-runner-for-a-job#choosing-runners-in-a-group
- [R10] `actions/checkout`, `action.yml`, input `clean`: https://github.com/actions/checkout/blob/main/action.yml
- [R11] `man sysadminctl` / `sysadminctl -h`, on the Mac
- [R12] `actions/runner`, the runner's options: https://github.com/actions/runner/blob/main/src/Runner.Listener/Runner.cs ; GitHub Docs, *Configuring the self-hosted runner application as a service*: https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/configure-the-application
- [R13] `actions/runner`, `darwin.svc.sh.template`: https://github.com/actions/runner/blob/main/src/Misc/layoutbin/darwin.svc.sh.template
- [R14] `actions/runner`, `actions.runner.plist.template`: https://github.com/actions/runner/blob/main/src/Misc/layoutbin/actions.runner.plist.template
- [R15] `launchd.plist(5)`, `UserName`: `man launchd.plist` on the Mac; source https://github.com/apple-oss-distributions/launchd/blob/main/man/launchd.plist.5
- [R16] Apple, *Creating Launch Daemons and Agents*: https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/CreatingLaunchdJobs.html
- [R17] GitHub Docs, *Managing GitHub Actions settings for a repository*, forks of public repositories: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository#controlling-changes-from-forks-to-workflows-in-public-repositories
