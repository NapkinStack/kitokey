# Reading a crash

```mermaid
flowchart LR
    P["A version published<br/>its programs hold no symbols"]:::ours --> K["Its symbols, on its GitHub release<br/>Kitokey-‹version›-‹system›-symbols.zip"]:::kept
    P --> C["A program stops<br/>on a person's computer"]:::theirs
    C --> R["Kitokey's own line<br/>module and offset (D267)"]:::said
    C --> S["The store's report"]:::said
    R --> N["symbols.py name<br/>function, file, line"]:::ours
    S --> N
    K --> N
    classDef ours fill:#065f46,color:#fff
    classDef kept fill:#1e3a8a,color:#fff
    classDef theirs fill:#374151,color:#fff
    classDef said fill:#92400e,color:#fff
```

**Legend** — green: what this module makes or runs · blue: what is kept · grey: the person's computer · amber: what is
said of the crash.

## From a module and an offset to a line

A report says `module=kitokey-transcription offset=0x1f3a2`. With `gh` and LLVM installed (`llvm`, on Fedora and Ubuntu):

```
python3 modules/install/scripts/symbols.py name <version> <system> <module> <offset>
```

`<system>`: `fedora-<n>`, `ubuntu-24.04`, `windows-x64`, `macos-arm64`. The answer is the function, its file and its line,
the calls the compiler merged into it first. A module that is the system's, a driver's or `kitokey-llm` (llama.cpp's own
server) has no symbols here, and the command says so. A build that is no release: give the run's `.zip` in place of the
version and the system.

## Where each store shows a crash

| | Where | What the person agreed to | Its names |
|---|---|---|---|
| Microsoft Store | Partner Center, the app's *Health report* [1] | *Not verified* | From the `.appxsym` in the `.msixupload` given to Partner Center [2]. *Not verified* on a desktop program |
| Mac App Store | Xcode, *Organizer* → *Crashes* [3] | « Share with app developers », on the Mac [4] | None: see below |
| TestFlight | App Store Connect, *TestFlight* → *Feedback* → *Crashes*, 120 days [5] | — | None: see below |
| Fedora, Ubuntu | No store report | — | — |

**On the Mac the symbols do not go with the package.** It is made by `productbuild` and sent by `altool`: neither manual
names an option for them (read on 2026-12-24). They are kept beside it: on the release for a version, and for 90 days on
the run of `macos-app.yml` whose number is the build's.

A store's report gives a module and an address in it: take the module's start away from the address, and give the command
what is left. An Apple report writes it already, after the `+`, when the name is missing: `kitokey 0x104e3c000 + 127906`,
in decimal: write it `0x1f3a2`. *Not verified*: no report of a store was seen for Kitokey yet.

## When a version's Mac symbols are missing

`macos-symbols.yml` fails when no run of `macos-app.yml` on `main` kept them for the version's commit: the next merge cancels
a run under way. Once no run of it is under way on `main` (one started again cancels it), build that commit again, then attach:

```
gh run list --workflow macos-app.yml --branch main --commit "$(git rev-list -n 1 v<version>)"
gh run rerun <its number>
gh workflow run macos-symbols.yml -f tag=v<version>
```

GitHub starts a run again within 30 days of it [6]. These symbols name the crashes of the build that run makes, and of no
other: a build Apple already holds has its own, kept on its own run.

## What was tried

`scripts/fault-named.py` stops the packaged `kitokey-transcription` on purpose, reads the line it leaves, and asks the
command for its name with the symbols kept beside that package. `windows-app.yml`, `macos-app.yml` and, on a pull request,
`ppa.yml` play it at each run.

[1] [Health report](https://learn.microsoft.com/en-us/windows/apps/publish/health-report) ·
[2] [Packaging an MSIX](https://learn.microsoft.com/en-us/windows/msix/package/packaging-uwp-apps) ·
[3] [Debugging information](https://developer.apple.com/documentation/xcode/building-your-app-to-include-debugging-information) ·
[4] [Share analytics, Mac](https://support.apple.com/guide/mac-help/share-analytics-information-mac-apple-mh27990/mac) ·
[5] [Tester feedback](https://developer.apple.com/help/app-store-connect/test-a-beta-version/view-tester-feedback) ·
[6] [Re-running workflows](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs). [1], [4] and
[5] as cycle 20 read them, the others read again on 2026-12-24.
