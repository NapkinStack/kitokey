# install

What this module is for, who owns it and how critical it is: its
[MANIFEST.yaml](./MANIFEST.yaml), the one place they are written.

```mermaid
flowchart LR
    M["shell · capture · transcription · summary · export · send<br/>each module's release"]:::mod --> D["dist/&lt;module&gt;/<br/>their programs, the desktop entry, the icon"]:::art
    D --> B["install's release<br/>rpmbuild or dpkg, in a container<br/>of the system KITOKEY_TARGET names;<br/>the Mac's app on a Mac"]:::this
    B --> R["dist/install/<br/>kitokey-‹version›.x86_64.rpm · kitokey_‹version›_amd64.deb ·<br/>Kitokey-‹version›-macos-arm64.zip, made on a Mac ·<br/>Kitokey-‹version›-windows-x64.zip and -x64.msix, made on Windows"]:::out
    classDef mod fill:#374151,color:#fff
    classDef art fill:#92400e,color:#fff
    classDef this fill:#065f46,color:#fff
    classDef out fill:#1e3a8a,color:#fff
```

**Legend** — grey: the modules whose programs it packs · amber: their release artefacts ·
green: this module · blue: what a user installs. It provides and consumes no contract; why it
exists: ADR-0006.

## Getting started

Needs `podman`. From the repository's root:

```bash
nstack release                                    # for this Fedora: every module, then the rpm
sudo dnf install ./dist/install/kitokey-*.x86_64.rpm

KITOKEY_TARGET=ubuntu-24.04 nstack release         # each program built in an Ubuntu container, then the .deb
sudo apt install ./dist/install/kitokey_*_amd64.deb
```

`KITOKEY_TARGET` names the system the package is for — `fedora-44`, `ubuntu-24.04` — for every
module at once: each program is built in a container of that system, so that it links what that
system has (D27).

Removing it keeps what is yours (D80). `bash modules/install/scripts/e2e.sh <the package>`, with
`KITOKEY_TARGET` naming its system, installs it in a throwaway container, starts Kitokey as a user,
writes a meeting, removes the package, then installs it again:

```mermaid
flowchart LR
    I["installed"]:::step --> F["first start, as a user<br/>a meeting written"]:::step --> R["removed"]:::step
    R --> C{"its files gone ·<br/>the home as it was ·<br/>new there: privacy.md's paths"}:::check
    C --> A["installed again,<br/>started: the meeting listed,<br/>no welcome again"]:::check
    classDef step fill:#374151,color:#fff
    classDef check fill:#065f46,color:#fff
```

**Legend** — grey: what the e2e does · green: what it holds. The paths Kitokey may leave are read
from [`docs/privacy.md`](../../docs/privacy.md)'s Linux line. Last, eight summaries are asked, a stand-in taking
`kitokey-llm`'s place: the context Kitokey starts it for must hold the request it is sent, and its answer (#1805).

## What a computer needs

Two ways to use it, and what each asks. No figure here comes from the speed or the memory of a team's computer
(`docs/project/rules/always.md`): memory is calculated from the models' files and what the engine keeps for a meeting,
disk from the files' sizes and the format recorded.

- **The transcript on the computer, the minutes by a service you choose**:
  - 8 GB of memory: the speech model's file is 0.9 GB, and its engine adds its working memory. whisper.cpp states no
    total for this model; for the largest one, whose file is 2.9 GiB, it states about 3.9 GB [1];
  - 1 GB free for the speech and the voices' models, then about 2 GB for each hour that records.
- **Everything on the computer**: Kitokey recommends the minutes' model by the memory the computer reports, and the
  person may choose another.

  | Memory | Recommended | Its file | It asks for, at most | The models' files together |
  |---|---|---|---|---|
  | 8 GB | Qwen3 4B | 2.5 GB | 11.6 GB | 3.4 GB |
  | 12, 16 or 24 GB | Gemma 4 12B | 7.0 GB | 11.2 GB | 7.9 GB |
  | 32 GB or more | Gemma 4 26B-A4B | 14.4 GB | 18.6 GB | 15.3 GB |
  | — (the person's choice, at any memory) | Qwen3 14B | 9.0 GB | 18.8 GB | 9.9 GB |

  « At most » is the file, the room for the longest meeting (40,960 tokens at 16 bits, one request at a time) and 3 GB
  for the system and the engine's buffers: ADR-0020 gives each term. A shorter meeting asks for less: with Qwen3 4B, one
  of 37 minutes, 10.3 GB. So a computer with 8 GB writes to its disk meanwhile, and is slow.
  The 26B was never run by the project: it is compatible by its publisher and by the engine's source (ADR-0020).
  - Free disk: the models' files, then about 2 GB for each hour that records.
- **A graphics card**: none is needed. With Vulkan on Linux and Windows, or Metal on a Mac, the engines use it, a
  built-in one too, and are faster; else they run on the processor.
- **A meeting on disk**: 2.07 GB an hour while it records, two tracks at 48 kHz, 24 bits, two channels (calculated).
  Once stopped, FLAC without loss: 175 MB an hour on 1.4 h of meetings (measured; it depends on what is said, not on
  the computer).

[1] [whisper.cpp's README, *Memory usage*](https://github.com/ggml-org/whisper.cpp#memory-usage), read 2026-12-23.

### What one laptop took

An example, and neither a requirement nor a bound: measured on 2026-11-25 on an AMD Ryzen AI 7 PRO 350 (8 cores,
16 threads), 24 GB of memory (23 GiB), its built-in Radeon 860M graphics, Fedora 45. Qwen3-8B, the model recommended that
day, left the list with D242.

| | Measured | Read |
|---|---|---|
| Transcribing a 30-minute meeting with the default model (`ggml-large-v3-turbo-q8_0`, 874 MB) | **8 min 46 s** with `--features vulkan` on the built-in graphics; **54 min 36 s** on the processor, its memory at most 1.67 GB | the graphics card makes it six times faster; with Vulkan, the model's memory is shared with the graphics and not counted in the process's |
| Writing its minutes on the computer with the model recommended that day (`qwen3:8b`, 5,225 MB) through Ollama 0.40.16 | **about 8 min** with the built-in graphics, one retry included (482.5 s); Ollama's memory at most **10.7 GB** (on the processor) | the model sometimes answers without its sections and is asked again: #1221 |
| Writing its minutes with Kitokey's own engine, no Ollama needed (`kitokey-llm`: llama.cpp b12774 with Vulkan; `Qwen3-8B-Q4_K_M.gguf`, 5,028 MB), on 2026-12-07 | **201 s and 326 s** with the built-in graphics, the minutes written at the first answer each time; the engine's graphics memory at most **10,899 MiB (10.64 GiB)**. Ollama, in the same session: 638 s and 269 s, 8,912 MiB (8.70 GiB) | within ADR-0020's 9 minutes; within its 11 GB read as 11 GiB, as the ADR gives its own figures in MiB (« 9,967 MiB »): 365 MiB to spare. Read as SI gigabytes, 10,899 MiB is 11.4 GB, above it. About 60 s to read the transcript, then 0.104 s for each word-piece written, and the answer is bounded at 4,096 of them: 8.1 min at most for one answer, whatever the run |
| A meeting on disk | **about 2 GB free** while an hour records: two tracks of 1,037 MB an hour each (48 kHz, 24 bits, two channels). **About 0.2 GB kept** an hour once stopped, as FLAC without loss: 175 MB an hour, on 1.4 h of meetings | older meetings, recorded before FLAC, stay as WAV: #1215 |
| The package | the rpm of `main` at 30128b0: 17.1 MB to download, 85.6 MB installed | — |

**How it was measured.**
- The meeting was invented: 30 minutes of two French voices made by `espeak-ng`, taking turns on the two tracks, in
  a `session-audio/v1` folder, so that no one's meeting was used. A synthetic voice has no noise and no overlap:
  the transcription's times are those of clean speech.
- Each program was the release build of `main` at b66cadd, timed with `/usr/bin/time -v`, alone on the machine.
  Ollama ran apart, its processes' memory read every half second.
- The minutes' time is that of the same meeting: its 148 turns, the same sentences drawn from the same seed, given
  to `kitokey-summary` as a transcript (a request of 38,171 characters, against 39,011 from the transcribed
  audio). Ollama ran on the built-in graphics through Vulkan, every one of the model's 37 layers on it.
- Kitokey's own engine, on 2026-12-07: `kitokey-summary` built from `main` at 76c3b04, on the same 148 turns (a request of
  39,088 characters); `kitokey-llm` started as the window starts it (`-m <model> --host 127.0.0.1 --port 0`), its model's
  SHA-256 checked against ADR-0010's list; two runs of it and two of Ollama 0.40.16 with `qwen3:8b`, taking turns, never
  both at once, all on the built-in graphics. The graphics memory is the graphics card's memory in use (`mem_info_gtt_used` and
  `mem_info_vram_used`, every half second), less what was in use before the engine started.
- Ollama was installed during these runs, its server started with no model loaded: what was in use before each
  `kitokey-llm` run (2,151 and 2,156 MiB) is the same as before each Ollama run (2,175 and 2,177 MiB).
  `kitokey-llm` does not call it.
- Why `kitokey-llm` takes 1,987 MiB more than Ollama: the room it keeps for the text. Its log, read on the processor:
  the model 4,795 MiB, room for the model's whole window of 40,960 word-pieces 5,760 MiB, its working memory 152 MiB.
  Ollama's log for these runs: the model 4,643 MiB, room for 24,576 word-pieces 3,456 MiB (the window `kitokey-summary`
  asks of Ollama for this meeting), 256 MiB. The 2,304 MiB of room account for the
  difference: 2,352 MiB between the two logs' totals, 1,987 MiB between the measures. The whole window is kept for the
  longest meetings: this one of 30 minutes was read as 12,247 word-pieces, so about 90 minutes fit beside the answer's
  4,096; serving one request at a time (`--parallel 1`) changes nothing, its four slots
  sharing that room.
- The disk figures come from the headers and sizes of the meetings on that laptop, with no content read.
- The transcription's own README gives the same order on a real meeting of 5 minutes: 34 to 38 s with Vulkan,
  230 s on the processor.

## On Debian

Measured on 2026-11-25. The `.deb` made for Ubuntu 24.04 (`KITOKEY_TARGET=ubuntu-24.04`, 15.8 MB) was installed in
a container of each Debian, neither of which had seen Kitokey:

| | Debian 12 (bookworm) | Debian 13 (trixie) |
|---|---|---|
| Its C library | glibc 2.36 | glibc 2.41 |
| `apt install ./kitokey_*_amd64.deb` | **refused**: the package asks for `libc6 (>= 2.39)` and Ubuntu 24.04's « t64 » library names | installed |
| Each of the six programs' `--version`, before `kitokey-voices` was packed | — | each says its name |
| Kitokey started with no screen (Xvfb, a session bus) | — | still running after 15 s |

Debian 13 is verified that far: the tray, a recording and the player were not tried there. Debian 12 needs a
`KITOKEY_TARGET=debian-12`, built in a Debian 12 container with its own e2e. It is not made yet (#1214).

## What every package owes its third parties (D102)

Each format lays the same ten files beside the programs: Kitokey's `LICENSE`, as `LICENSE.txt`;
`notices/MPL-SOURCES.txt`, which says where the Mozilla Public License crates' sources are
(MPL-2.0 §3.2), and Eigen's; and each program's `THIRD-PARTY-NOTICES.html`, the page its module's release left
in `dist/<module>/`, named by the program — `THIRD-PARTY-NOTICES-kitokey.html`,
`…-kitokey-capture.html`, `…-kitokey-transcription.html`, `…-kitokey-summary.html`,
`…-kitokey-export.html`, `…-kitokey-send.html`, and the two that no module's release names so:
`…-kitokey-voices.html`, the page transcription leaves for its second program (D245), and
`…-kitokey-llm.txt`, `kitokey-llm`'s.

No package is made without a program the shell starts (D245): `scripts/programs.py`, called by each format's own
recipe, reads their names in the shell's built program and refuses one the package does not hold, by its name. A
name that is no program, or the program of another system alone, is listed there with its reason.

| Format | Where |
|---|---|
| rpm | `/usr/share/licenses/kitokey/` |
| .deb | `/usr/share/doc/kitokey/`, with its `copyright` file (Debian Policy 12.5, DEP-5 form, `deb/copyright`) naming the others: a minimised Ubuntu keeps that file alone |
| the Mac's app | `Kitokey.app/Contents/Resources/` |
| Windows' zip and package | beside `kitokey.exe` |

`windows/notices.py` names them for Windows; `mac/build.sh`, `deb/build.sh` and `kitokey.spec` lay
the same names, and `scripts/test.sh` reads all six. A module's page missing, no package is made.

## When a package is built (#2064)

One rule for the four systems, decided by the decider on 2026-12-29:

| When | What is built | Given to |
|---|---|---|
| A pull request | No package, unless it changes `modules/install`, the package's own workflow, or the version (`modules/shell/tauri.conf.json`) | Nobody |
| The version's pull request | Every package, Fedora's as Copr builds it, without network | Nobody |
| The version reaching `main` | The Mac's app | TestFlight; its symbols, to the release |
| Every night, `main` changed since the last green night | Every package; a red night opens an issue, or completes the one open | Nobody |
| A tag `v‹version›`, then the release published | Fedora's and Ubuntu's; then Windows' | Copr, the PPA; the release |

On demand: the label `packages` on a pull request builds them all at its head — to build another head, take it off and put
it on again —, and *Run workflow* builds one, from `main` or a branch. From `main`, the Mac's goes to TestFlight and
Ubuntu's and Windows' ask the signing worker, as every build of `main` did. Nothing else reads a secret but the version's
and the release's builds. `.github/workflows/packages.yml` holds the night and the label, `scripts/packages-started.py` the
rule.

**The tag names the version's own commit on `main`**: the Mac's app is built on that one, and a later commit has no symbols.

## On Fedora, from Copr (D78)

```bash
sudo dnf copr enable @napkinstack/kitokey
sudo dnf install kitokey          # each new version then comes with the system's updates
```

```mermaid
flowchart LR
    T["a tag v‹version›<br/>on main"]:::step --> S["copr/srpm.sh<br/>the sources at the tag,<br/>their crates vendored"]:::step
    S --> B["copr/build.sh<br/>Copr builds it, no network,<br/>each Fedora it supports"]:::copr
    B --> U{"the version Copr held,<br/>upgraded with dnf ·<br/>the meetings stay"}:::check
    B --> E{"installed from Copr,<br/>each release: D80's e2e,<br/>each program's --version"}:::check
    classDef step fill:#374151,color:#fff
    classDef copr fill:#1e3a8a,color:#fff
    classDef check fill:#065f46,color:#fff
```

**Legend** — grey: made by the forge's workflow · blue: Copr · green: what it holds.

`.github/workflows/copr.yml` runs on a tag `v‹version›` on `main`, the shell's version. With no
artefacts given, `kitokey.spec` builds from the source package (`from_source`): each module this
one assembles released by its own `release` command, as `nstack release` does (`assemble.sh`,
written by `srpm.sh`), each program saying the tag's version (`--version`, `KITOKEY_VERSION`); it
ships `LICENSE`. The project
`@napkinstack/kitokey` belongs to a Fedora group (`napkinstack-labs` in Fedora's accounts, `@napkinstack` in Copr), so that installing names no person; the token is
the forge's secret `COPR_CONFIG`. Copr builds on x86_64 only: transcription's whisper.cpp is built
for x86-64-v3 (`modules/transcription/.cargo/config.toml`). By hand, from the repository's root:

```bash
bash modules/install/copr/srpm.sh v0.2.0 0.2.0 dist/copr             # the source package, in a Fedora container
bash modules/install/copr/offline.sh dist/copr/kitokey-*.src.rpm dist/copr-built   # built as Copr does, no token
KITOKEY_TARGET=fedora-44 KITOKEY_VERSION=0.2.0 bash modules/install/scripts/e2e.sh copr:@napkinstack/kitokey
```

On a Mac, `nstack release` makes `dist/install/Kitokey-<version>-macos-arm64.zip`: the app,
its seven programs in `Contents/MacOS` and transcription's `kitokey-speech` (D42), signed ad hoc, not by Apple. GitHub's macOS runner makes
it (`.github/workflows/macos-app.yml`, the job *the app*; [when](#when-a-package-is-built-2064)) and keeps it 7
days on the run. Opened the first time through System Settings → Privacy & Security → Open
Anyway (D38).

Its least macOS is `mac/minimum`'s, 14.6: what `cpal` asks to record the sound the Mac plays (its README, 0.18.2; ADR-0022).
Info.plist says it and every program is compiled for it: the job gives it to each module's release
(`MACOSX_DEPLOYMENT_TARGET`), `llm/build.sh` to `kitokey-llm`. `kitokey-speech` alone is macOS 26's. Its icon is
`mac/Kitokey.png`, the shell's mark at 1024 px, twice what the shell's release leaves. The mark changed, draw it again,
with ImageMagick 7 and librsvg:

```bash
magick -background none -density 1536 modules/shell/icons/kitokey.svg -resize 1024x1024 -define png:exclude-chunks=date,time PNG32:modules/install/mac/Kitokey.png
```

`mac/build.sh` ends with `mac/accepted.py`: what App Store Connect reads of the app and refused on 2026-12-22 (D140, #1849),
said by the build, on a pull request too, not by Apple after the merge.

For the Mac App Store (D134), the same job makes an installer package from that app with `mac/store.sh`: the
run's number as its build number, the distribution provisioning profile `mac/embedded.provisionprofile` inside
(it expires on 2027-12-16: a new one from the developer site before then), each program signed again, then the
bundle. On `main`, but at night, it signs with the team's Apple Distribution and installer identities (the `MACOS_APP_*` and
`MACOS_PKG_INSTALLER_*` secrets) and uploads with `xcrun altool`, the App Store Connect key in the
`APPSTORE_CONNECT_API_*` secrets and the app's Apple ID in `mac/apple-id`; elsewhere, an identity the run makes
signs it, and the run's summary names the upload as not run, and why. A failure of that step says its cause in an
annotation of the run: the check, and the secret by its name, never a value nor a tool's own output (`mac/tried.sh`).
Before anything is built, `mac/signs.sh` has each of the two identities sign something small, 30 seconds at most: a
certificate, a password, a name or a key that would stop the Store's step stops the job in its first minutes. The two
certificates may share one private key: both are imported with their key opened to the same tools (`mac/identities.sh`).

The images of Windows' package are the same mark, at the sizes Microsoft asks for. The mark changed, draw them again:

```bash
bash modules/install/windows/assets.sh modules/shell/icons/kitokey.svg
```

On Windows, `nstack release` also makes `dist/install/Kitokey-<version>-x64.msix`, the package the
Microsoft Store takes (D54, PDR-0004), unsigned; it needs the Windows SDK, and refuses to make it while
`windows/identity.json` holds a placeholder (D102): the three values Partner Center's *Product identity*
shows, or no package. `windows-app.yml` signs it
for the run with a certificate it throws away, installs it, upgrades it and removes it
(`windows/trial.ps1`) — it fails if the installed `kitokey.exe` holds `updater`, the name Tauri's
updater plugin is routed by, since the Store updates the package (D102); at each start, it prints what the Store answers for a package it did
not install (`shell.licence_read`, D83), and fails if that read would refuse a recording, and the
state of Kitokey's startup task as Windows holds it (`shell.startup_task`, D84), and fails unless it is off: the package declares it off, and only the user turns it on, in Settings (#1085) —, has the Windows App Certification Kit test it (`windows/certify.ps1`, each
failed test named in the run), and keeps it 7 days with the public certificate and the kit's report,
`appcert-report.xml`: a colleague runs, as
administrator, `Import-Certificate .\Kitokey-this-run.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople`,
then opens the package. For a release, the package is also laid with its symbols in `Kitokey-<version>-x64.msixupload`,
the file to give Partner Center (D262). What certification reads: [`windows/certification.md`](./windows/certification.md).
