# ADR-0024 — The macOS jobs of main run on the internal Mac mini, hosted macOS otherwise

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — by the decider's approval of #1669, 2026-12-14
- **Date**: 2026-12-14
- **Amended, 2026-12-29**: where the measure is read, since the packages are built by one rule (#2064, #2066): see
  *Success criterion*. The decision, the gate and the criterion do not change.
- **Decision makers**: the decider, `@napkinstack-admin`; proposed by an agent (sam, session 50f30de1-1f40-4d22-8349-d2b80d176f6c), at the coordinator's request
- **Scope**: project — `.github/workflows/macos.yml` and `macos-app.yml`; no module's code
- **Reversibility**: easy — one `runs-on` and one routing job; the Mac is removed from its runner group in one gesture

---

```mermaid
flowchart LR
    PR["pull_request, or any ref<br/>other than main"]:::untrusted --> H["macos-latest<br/>GitHub-hosted"]:::hosted
    PM["push to main<br/>(reviewed, approved)"]:::trusted --> W{"where:<br/>is MacMiniARM64-2<br/>online?"}:::route
    WD["workflow_dispatch<br/>on main"]:::trusted --> W
    W -- yes --> G{"gate on the Mac<br/>(job-started hook):<br/>kitokey, main,<br/>push or dispatch?"}:::gate
    W -- "no, or the API fails" --> H
    G -- yes --> M["MacMiniARM64-2<br/>account kitokey-ci<br/>group kitokey-public"]:::mac
    G -- "no: the job fails<br/>before its first step" --> X["refused"]:::untrusted
    PR -. "a branch's own workflow<br/>naming the Mac" .-> G
    classDef untrusted fill:#991b1b,color:#fff
    classDef trusted fill:#065f46,color:#fff
    classDef route fill:#374151,color:#fff
    classDef gate fill:#581c87,color:#fff
    classDef hosted fill:#1e3a8a,color:#fff
    classDef mac fill:#92400e,color:#fff
```

Legend: red, code not yet reviewed, and a refused job; green, main's code, reviewed and approved; grey, the routing
job (on `ubuntu-latest`, a read-only token), which a branch can rewrite; purple, the gate on the Mac, which no
branch can change: the boundary; blue, GitHub's hosted runner; amber, the internal Mac. The dotted line is the path
the gate exists for.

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
  (reviewed and approved, `always.md` rule 2, `CODEOWNERS` on `.github/workflows/`) meets the decider's rule.
- **A workflow file belongs to the ref that runs it.** A branch of this repository that writes the Mac's group and
  label in its own `runs-on` reaches the Mac through `pull_request` (approval is asked only of outside
  contributors), through `workflow_dispatch` of that branch, or through a `push` to it. The runner group restricts
  repositories only [R5]. Nothing in `.github/workflows/` can therefore be the boundary: it must sit on the Mac.
- GitHub has no fallback of its own: « If GitHub doesn't find an online and idle runner that matches the job's
  `runs-on` labels and groups, then the job will remain queued until a runner comes online. » and « If the job
  remains queued for more than 24 hours, the job will fail. » [R1].
- The default `GITHUB_TOKEN` cannot list self-hosted runners: its `permissions` have no `administration` entry
  [R2]. A GitHub App needs the organization permission `organization_self_hosted_runners` [R1]; a classic token
  needs `admin:org` [R3].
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
| GitHub, *Running scripts before or after a job* [R18] | `ACTIONS_RUNNER_HOOK_JOB_STARTED`, set in the runner's `.env`, names a script run « before the job starts running »; on any exit code but 0 « the job will not run and will be marked as failed »; « Scripts have access to the default variables » | Yes: the gate on the Mac, below |
| `mikehardy/runner-fallback-action`, tag v1.1.0 (no release published) [R7] | A job that lists the runners with given labels and outputs them or a fallback label; successor of `jimmygchen/runner-fallback-action`, archived | Its pattern, yes; the action itself, no: last commit 2025-11-16, its README and `action.yml` disagree on the token it needs, and it would hold an organization read token for a dozen lines of `gh api` |
| GitHub community discussion #20019 [R8] | The request for an automatic switch to a hosted runner. GitHub staff, 2024-08-16: « we do not currently have plans to support this as a first party feature ». A comment of 2026-12-02 points to `relayrunner/relayrunner`, a third-party router job | Confirms there is none native. `relayrunner` is the same class as the action above (a third party between the job and its runner); read only in that comment, not adopted |

**Why the convention is not enough:** it is followed, not departed from: the Mac never runs a pull request, and a
gate on the Mac, not the workflow file, enforces it. One gap stays and is described below: a persistent runner.

---

## Options considered

### Option 1 — Main on the Mac behind a gate, everything else hosted, a routing job (chosen)
- Description: a gate script on the Mac refuses every job but main's (below). A first job `where` on
  `ubuntu-latest` decides `runs-on` for the macOS jobs: on `push` to main and `workflow_dispatch` on main it lists
  the organization's runners with a read-only GitHub App token, and answers the group `kitokey-public` with the
  label `kitokey-macos` when `MacMiniARM64-2` is online; it answers `macos-latest` in every other case.
- Advantages: no unreviewed code on the Mac, whatever a branch writes; no macOS job left queued when it is off; the
  Rust target kept on its disk between runs of main.
- Drawbacks: one more job (seconds on Ubuntu); a GitHub App private key; a busy Mac makes a second job wait (it is
  online, not idle); the Mac keeps a logged-in session (below).
- Cost of setup: one ADR, one workflow pull request, one App permission, the gate and the account on the Mac. Of
  maintenance: the routing step and the gate. **Of getting out:** `runs-on: macos-latest` again.

### Option 2 — Everything on the Mac, pull requests included
- Rejected by the decider's rule: a pull request runs before review [R4].

### Option 3 — `mikehardy/runner-fallback-action`
- As option 1 with the action in place of the step. Rejected: see prior art.

### Option 4 — Do nothing
- macOS stays hosted: 10 min 15 s warm build, missing runners (#1165), SpeechAnalyzer never measured (D193).

---

## Decision

Option 1.

**The gate: the boundary, on the Mac.** A job-started hook [R18] refuses every job that is not main's: the
repository must be `NapkinStack/kitokey`, `GITHUB_REF` must be `refs/heads/main`, and `GITHUB_EVENT_NAME` must be
`push` or `workflow_dispatch` (a dispatch on main runs main's file). A job's `env` cannot change these: « You
can't overwrite the value of the default environment variables named `GITHUB_*` and `RUNNER_*`. » [R19]. Events
that run the default branch's file without a person's review of the triggering change (`schedule`, `workflow_run`,
`repository_dispatch`) are refused too: none of them is needed. The script, exactly:

```bash
#!/bin/bash
# /usr/local/libexec/kitokey-runner-gate.sh — the job-started hook of MacMiniARM64-2 (ADR-0024).
# Exit 0 lets the job run; any other exit fails it before its first step.
repo="${GITHUB_REPOSITORY:-}"; ref="${GITHUB_REF:-}"; event="${GITHUB_EVENT_NAME:-}"
verdict=refused
if [ "$repo" = "NapkinStack/kitokey" ] && [ "$ref" = "refs/heads/main" ]; then
  case "$event" in push|workflow_dispatch) verdict=accepted ;; esac
fi
/usr/bin/logger -t kitokey-runner-gate "$verdict repo=$repo ref=$ref event=$event run=${GITHUB_RUN_ID:-}"
echo "kitokey-runner-gate: $verdict ($repo, $ref, $event)"
[ "$verdict" = accepted ]
```

The runner starts it with `bash -e`, so any failure of the script itself also refuses the job (it fails closed).
The script is listed under *Set up runner* in the job's log [R18]; that its line is printed there too is expected, and checked at step 4. It runs « in the security context of the service
account » [R18], so what protects it is that this account cannot write it. Installed remotely, over SSH, by a
person with admin rights on the Mac, before the runner takes any job (`<runner>` is the runner's folder):

1. `sudo install -o root -g wheel -m 755 kitokey-runner-gate.sh /usr/local/libexec/kitokey-runner-gate.sh` — outside
   the runner's folder, as GitHub advises [R18];
2. `echo 'ACTIONS_RUNNER_HOOK_JOB_STARTED=/usr/local/libexec/kitokey-runner-gate.sh' | sudo tee -a <runner>/.env`,
   then `sudo chown root:wheel <runner>/.env && sudo chmod 644 <runner>/.env && sudo chflags schg <runner>/.env`:
   owned by root and immutable, so the runner's account can neither rewrite, rename nor delete it;
3. restart the runner (« any change to the `.env` file will require restarting the runner » [R18]):
   `./svc.sh stop && ./svc.sh start`, as the runner's account;
4. checked: a branch written for this check, whose `macos.yml` names `kitokey-public` and `kitokey-macos` directly,
   dispatched on that branch: its job fails at *Set up runner* with `kitokey-runner-gate: refused`.

**The gate is a precondition.** `MacMiniARM64-2` is registered in `kitokey-public` today and nothing on the Mac
refuses a branch's job yet. Until the gate is in place, the runner is taken out of `kitokey-public` or stopped:
that is the decider's gesture, and the first one this record asks for.

What the gate does not cover: code already running on the Mac as the runner's account, that is main's own merged
code and its dependencies, could change that account's service. That is the persistent runner's debt (below), not
a path for unreviewed code.

**The routing job, `where`.** On `ubuntu-latest`, `permissions: {}`. It writes `"macos-latest"` for every event and
ref except `push` to main and `workflow_dispatch` on main. For those two, it mints an installation token of a
GitHub App given the organization permission `organization_self_hosted_runners` at read and nothing else [R1],
reads `GET /orgs/NapkinStack/actions/runners` [R3], and writes
`{"group": "kitokey-public", "labels": ["kitokey-macos"]}` if `MacMiniARM64-2`'s `status` is `online`,
`"macos-latest"` for any other value: the REST schema gives `status` as a string with no documented enum [R3]. If
the token cannot be minted, or the call fails or takes more than 30 s, it writes `"macos-latest"`: a failure of
the API sends the job to a hosted runner, never to a wait. The App's private key is kept as a secret of an
environment that only `main` may deploy to. That a branch's workflow then cannot read it is an inference from the docs, not their words: the workflow pull request checks it (a job of another branch naming that environment is refused). Each macOS job reads the answer:
`runs-on: ${{ fromJSON(needs.where.outputs.runner) }}`. A group and labels together require both [R9]. The routing
job is a convenience, not the boundary: a branch can rewrite it, and the gate then refuses its job.

**On the Mac.** `actions/checkout`'s `clean` (default true) runs `git clean -ffdx` before each job [R10]: the
working tree is wiped; the Rust target is kept outside it, `CARGO_TARGET_DIR` under `kitokey-ci`'s home,
and `Swatinem/rust-cache` runs only where `runner.environment == 'github-hosted'`, so the Mac does not fill the
repository's 10 GB of caches.

**The account: `kitokey-ci`, recommended before the first job.** Today `MacMiniARM64-2` runs under the same macOS
user as `MacMiniARM64`. A job on it, main's included, can read that user's files: the private runner's
registration (`.runner`, `.credentials`), its working folders, and any key or token in that home. A merged
dependency's build script would run there. If that account is an administrator, or may `sudo` without a password, the gate is only indicative there: a job could rewrite it. **Recommended option, the decider's choice:** create `kitokey-ci`
before the first job on the Mac, which removes that window; the other option is to run main's jobs under the
shared account until then, knowingly.

`kitokey-ci` is a standard (non-admin) macOS user owning only `MacMiniARM64-2`. **Its runner is a LaunchAgent in an
automatically logged-in session**, as GitHub's own service script installs it: `svc.sh` writes to
`~/Library/LaunchAgents` and refuses `sudo` [R13], and its template sets `SessionCreate` and `ProcessType
Interactive` [R14]. A LaunchDaemon is rejected: daemons « have no access to the window server » [R15], and
`macos-app.yml` opens `Kitokey.app` and waits for its first window (D197, #1661). The cost: the Mac must log
`kitokey-ci` in at boot. **Assumption to check on the Mac:** macOS refuses automatic login while FileVault is on
(the option is greyed in *System Settings → Users & Groups*); Apple's page on it was not found on 2026-12-14. If
FileVault must stay on, `macos-app.yml` stays on `macos-latest`, only `macos.yml` and D193 go to the Mac, and the
success criterion moves to `macos.yml`'s build step. The procedure, over SSH, by a person with admin rights:

1. **The account.** `sudo sysadminctl -addUser kitokey-ci -fullName "Kitokey CI" -password -` (standard, no
   `-admin`). Check the flags first with `sysadminctl -h` on the Mac: Apple publishes no web page for it [R11].
2. **Automatic login.** `sudo sysadminctl -autologin set -userName kitokey-ci -password -` (check the flag with
   `sysadminctl -h` [R11]), or *System Settings → Users & Groups → Automatically log in as*; then restart the Mac
   and check that `kitokey-ci` has a session (`who`).
3. **The runner, as `kitokey-ci`.** `sudo -iu kitokey-ci`; download and check the runner as GitHub's page
   *Settings → Actions → Runners → New self-hosted runner* gives it (its version and SHA-256); then
   `./config.sh --unattended --url https://github.com/NapkinStack --token <registration token> --name
   MacMiniARM64-2 --runnergroup kitokey-public --labels kitokey-macos --replace` [R12]. Remove the old
   `MacMiniARM64-2` from the shared account first (`./config.sh remove --token <removal token>` there).
4. **The gate**, its steps 1 to 3 above, in this runner's folder.
5. **The service.** `./svc.sh install && ./svc.sh start`, as `kitokey-ci`, without `sudo` [R13].
6. **Checked.** The runner shows *Idle* in the group; `ps -o user= -p <Runner.Listener's pid>` says `kitokey-ci`;
   a `workflow_dispatch` of `macos.yml` on main lands on it and passes; a `workflow_dispatch` of `macos-app.yml`
   on main lands on it, opens Kitokey's window and passes; the gate's step 4 check is refused.

**What the Mac brings to D193.** A real Mac's `SpeechTranscriber` — the hosted runner reports it unavailable.
D193's program (`spike/d193`, branch `d193-spike-speechanalyzer-against-whisper`) moves to main as a dispatch-only
job in the workflow pull request, and is run once by a person's dispatch on the Mac, its line added to #129. On the
hosted runner, `AssetInventory`'s installation request failed with « swift-frontend is not subscribed to
transcription.fr » (run 49331091271): whether a logged-in user's session is what it lacks is an assumption, which
the Mac's run settles.

### Deviation from the convention

None: pull requests and branches stay on hosted runners [R4][R5], and a gate on the Mac enforces it.

---

## Success criterion

> We will consider this was the right call if, over the runs of `macos-app.yml` on main between the workflow's
> merge and **2027-01-31**, the median of its build step on the Mac is at most half its build step on
> `macos-latest` with the Rust cache (10 min 15 s, #1665), no macOS job on main fails for want of a runner, a
> run made while the Mac is off lands on `macos-latest` and passes, and no job ran a step on the Mac from a ref
> other than `refs/heads/main` (the jobs API's `runner_name` and `head_branch`, and the gate's line in each job's
> *Set up runner* log).

**Where it is read (2026-12-29).** Since #2066, a merge no longer starts `macos-app.yml`: on main it runs when the version
changes or when a person starts it, so its runs are few. The nights build the Mac's app too, but as runs of
`packages.yml`, event `schedule`, which neither the routing job nor the gate accepts (*Decision*): they stay on
`macos-latest`. So:

- the Mac's side of the median is read in the runs of `macos-app.yml` on main, `push` and `workflow_dispatch`; a run
  started by hand on main adds one;
- the nights are not counted there; their job of the Mac's app says what the same step takes on `macos-latest`.

What we do if it is not: roll back to `runs-on: macos-latest` and remove the Mac from `kitokey-public`.

---

## Consequences

**Positive:** main's macOS jobs shorter and never left without a runner; SpeechAnalyzer measurable (D193); no
pull request or branch code on the internal machine, enforced on the machine.

**Negative and accepted debt:** the runner is persistent, not ephemeral: main's own code could change what the
next job of main finds; one Mac runs one job at a time; a GitHub App private key is kept in an environment
restricted to `main`; the Mac keeps `kitokey-ci` logged in (and FileVault off, if the assumption above holds). If
the decider chooses to run jobs before `kitokey-ci` exists, they share a user with the private runner until then.

**Impacts on other modules or contracts:** none: workflows only.

**Context files this changes:** none.

**Rule to automate:** the gate is the enforcement. A check in the workflow pull request adds a review aid: no job
on main whose `runs-on` can name `kitokey-macos` is reachable from `pull_request` or `pull_request_target`, so that
main's own workflows never send a job to a refusal; `pull_request_target` is used by no workflow [R17]; and no job that can reach `kitokey-macos` checks out anything but `github.sha`, or takes an input that names code (a ref, a branch, a path to run), since a dispatch on main would otherwise carry unreviewed code through the gate. D193's dispatch job is the first one this applies to.

---

## Rejected alternatives

- Pull requests on the Mac, even internal ones: they run before review [R4].
- `pull_request_target` to reach the Mac after a label: it « will always run, regardless of approval settings »
  [R17], with the base's secrets.
- A third-party fallback action: see prior art.
- Ephemeral now: it needs re-registration and a wipe after each job [R6], and drops the persistent cache that pays
  for the Mac; kept as the target after `kitokey-ci`, if the criterion holds without the cache.
- The runner as a LaunchDaemon: no window server [R15], so `macos-app.yml` could not open Kitokey's window there.
- The workflow file as the boundary: it belongs to the ref that runs it (Constraints).

---

## References

All read 2026-12-14.

- [R1] GitHub Docs, *Self-hosted runners reference*: https://docs.github.com/en/actions/reference/runners/self-hosted-runners
- [R2] GitHub Docs, *Workflow syntax*, `permissions`: https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#permissions
- [R3] GitHub Docs, *List self-hosted runners for an organization* (classic token: `admin:org`; `status` a string): https://docs.github.com/en/rest/actions/self-hosted-runners
- [R4] GitHub Docs, *Secure use reference*, hardening for self-hosted runners: https://docs.github.com/en/actions/reference/security/secure-use#hardening-for-self-hosted-runners
- [R5] GitHub Docs, *Managing access to self-hosted runners using groups*: https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/manage-access
- [R6] GitHub Docs, *Ephemeral runners for autoscaling*: https://docs.github.com/en/actions/reference/runners/self-hosted-runners#ephemeral-runners-for-autoscaling
- [R7] https://github.com/mikehardy/runner-fallback-action
- [R8] https://github.com/orgs/community/discussions/20019
- [R9] GitHub Docs, *Choosing runners in a group*: https://docs.github.com/en/actions/writing-workflows/choosing-where-your-workflow-runs/choosing-the-runner-for-a-job#choosing-runners-in-a-group
- [R10] `actions/checkout`, `action.yml`, input `clean`: https://github.com/actions/checkout/blob/main/action.yml
- [R11] `man sysadminctl` / `sysadminctl -h`, on the Mac
- [R12] `actions/runner`, the runner's options (`config.sh` flags only): https://github.com/actions/runner/blob/main/src/Runner.Listener/Runner.cs
- [R13] `actions/runner`, `darwin.svc.sh.template` (`LAUNCH_PATH="${HOME}/Library/LaunchAgents"`, « Must not run with sudo »): https://github.com/actions/runner/blob/main/src/Misc/layoutbin/darwin.svc.sh.template
- [R14] `actions/runner`, `actions.runner.plist.template`: https://github.com/actions/runner/blob/main/src/Misc/layoutbin/actions.runner.plist.template
- [R15] Apple, *Designing Daemons and Services*: https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPSystemStartup/Chapters/DesigningDaemons.html
- [R16] (withdrawn at review with the LaunchDaemon: Apple, *Creating Launch Daemons and Agents*)
- [R17] GitHub Docs, *Managing GitHub Actions settings for a repository*, forks of public repositories: https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository#controlling-changes-from-forks-to-workflows-in-public-repositories
- [R18] GitHub Docs, *Running scripts before or after a job*: https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/run-scripts
- [R19] GitHub Docs, *Variables reference*, default environment variables: https://docs.github.com/en/actions/reference/workflows-and-actions/variables
