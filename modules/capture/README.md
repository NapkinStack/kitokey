# capture

Records the audio sources of a conversation into a session.

- **Owner**: NapkinStack/maintainers
- **Criticality**: standard
- **Manifest**: [MANIFEST.yaml](./MANIFEST.yaml)

```mermaid
flowchart LR
    M["The microphone"]:::src --> P["kitokey-capture<br/>a program, no window"]:::mod
    O["What the system plays"]:::src --> P
    P -->|"session-audio/v3"| F["The session's folder<br/>session.json · local.wav · remote.wav · clock.jsonl<br/>— each .wav a .flac once stopped"]:::file
    P -.->|"one line per event"| W["Whoever started it:<br/>the shell, a terminal"]:::user

    classDef src fill:#374151,color:#fff
    classDef mod fill:#065f46,color:#fff
    classDef file fill:#1e3a8a,color:#fff
    classDef user fill:#92400e,color:#fff
```

**Legend** — grey: the two sources · green: this module · blue: what it provides, the
contract · orange: who reads its events. It consumes no contract.

## Getting started

```bash
nstack bootstrap capture     # the toolchain's components and, on Linux, the sound headers
nstack check capture         # format and lint
nstack test capture          # no audio device needed, nobody recorded
nstack run capture           # lists the devices the system offers
nstack e2e capture           # records two notes on devices made for the run: nobody is recorded
```

Recording — **the people recorded know it**:

```bash
cargo run --release -- record <sessions-folder>   # until Ctrl-C, a TERM signal, or "stop" on its input
cargo run --release -- record <sessions-folder> --as v2   # the same, its tracks kept as WAV
cargo run --release -- record <sessions-folder> --as v1   # the same, in the first form
cargo run --release -- listen     # each source's device and level, nothing written, until the same or its input closes
```

**Listening** (D88, `recording/v1`'s *Listening*) is what « Vérifier le son » runs before a recording:
`device` for each source, then its `level` ten times a second, no folder and no file, stopped within a
second as a recording is — and when its input closes, unlike a recording, so that no microphone outlives
a shell that crashed. `me` is what a recording would take — the microphone named with
`--microphone`, else the call's, else the default input — opened **actively**, a headset's too: a
Bluetooth headset may switch to its call profile while it listens, and the system restores it after
(ADR-0015's amendment of 2026-11-07); `me`'s first `device` says `headset: true` then, `false` for any
other microphone — absent where the graph does not read (D88). It is never part of a recording.

**`nstack e2e capture`** runs the scenarios without a call and without a voice, sealed off the
computer's sound: in a bubblewrap (`bwrap`) whose `/dev` holds no sound card and which reaches
neither the desktop's PipeWire nor the system bus, on a PipeWire of its own that sees no
hardware — the computer's microphones, speakers and headsets, a pair of AirPods connecting
during the run included, cannot be opened, and the desktop's defaults are never moved: its
default output and input are two silent devices of its own, a note
is played into each, and the program records them in both forms — stopped as a user stops it,
read while it writes, left silent, killed, and with the same sound in both sources to see that
the tracks keep one clock. The second form's notes rest away from zero and carry two unequal
channels in 24 bits, so that a track centred, mixed or cut shows; and one source stops and
comes back. There `pw-record` records both sources beside the program: a hole both hold at the same
place came with the sound, from the player or PipeWire, and is said; one the track alone holds fails (#2020). It runs nothing where PipeWire or `bwrap` is missing or where the system refuses
it a namespace, and stops at once, NOT RUN, if a device not its own shows in its graph, a sound
card is held, or the graph does not answer; what it saw is in `.evidence/e2e.txt`, its logs in `$NSTACK_EVIDENCE/logs`
(`.evidence/e2e/logs` when run alone), where nstack reads them after the run: a warning or an
error the manifest's `evidence.provoked` does not declare is said. A real call, a real microphone and a
headset stay a person's to try. Scenario P listens, stopped by `stop`, by a TERM signal and by its input closed, and with a named
microphone taken away (nothing said, its level at 0): each note's
level is seen, the run's folder is left as it was, and a stand-in headset runs while it listens alone,
said `headset: true` — the e2e's own microphone `false`.

## What it says while it runs

One JSON object per line on its output; errors go to the error stream.

| `event` | When | Carries |
|---|---|---|
| `started` | The two files exist and grow | `folder`, `sources` |
| `unavailable` | A source could not be opened, the other is recorded: it has no file at all — with `--as v1`, it is written as silence | `source`, `reason` |
| `silent` | A source has given no sound for ten seconds | `source` |
| `heard` | A source told silent gives sound again | `source` |
| `stopped` | The files are finished and `session.json` says so; then each track is kept as FLAC, and the program's end, well, says the tracks are final | `folder`, `seconds` |
| `microphone_gone` | The microphone named at the start is not there: `me` goes on as with none named | |
| `microphone_back` | It is there again, a stream following or not | |

A source is named for the device the system's default stands for when the recording starts — read from PipeWire's metadata — so that a microphone other than the call's shows at once; `kitokey-capture devices` prints it as `stands_for`. Unread, the default's own name.

A recording follows the user's devices (D31): when the default changes — another chosen, a headset
unplugged — the system moves the stream, and the track goes on in the form it opened with, the
system converting the new device's sound to it. The program says `device` with the new one's name,
or `null` when the system names none, and `session.json` keeps each change with when
(`recording/v1`, `session-audio/v2`).

The local side records the microphone the call holds (D66, ADR-0015), on Linux where PipeWire's tools
answer, read from the same reading of the graph as below:

| In the graph | `me` records | Said |
|---|---|---|
| An application other than Kitokey holds a source, not simply the default | That source, under the track's form; of several, the one running, then the oldest stream | `device`, with its description |
| That source is a headset's virtual input (`bluez5.loopback=true`), or a filter fed by one | The same, on a passive stream (`src/passive.rs`, its `node.passive` the one the running PipeWire reads as such: `call::passive_value`): it never makes the source run, so never asks for the headset's profile; a stream linked to a source that does not run receives no form, holds no track and is not named | `device`, once it received its form |
| Nobody, and another default input | The default, as above | As above |
| Nobody, and the default is a headset's | Nothing: no stream at all, until a call takes it | `unavailable` at the start; later, `device: null`, if a device was said |

`kitokey-capture --version` prints its version, the package's (D78), and opens nothing.

A microphone can be named at the start (D74, `recording/v1`): `kitokey-capture microphones` lists them,
`record … --microphone <name>` takes one, and neither a call nor a new default moves it.

| Named | `me` records | Said |
|---|---|---|
| A source that is there | That one, the whole recording | `started`, its description |
| A headset's virtual input, or a filter fed by one | As above: no stream at all but while a call holds it, then passive; a profile is never asked for | `unavailable` with the sentence that it waits; `device`, then `device: null` |
| A name not found at the start, or seen to have gone | As with none named, the track going on | `microphone_gone`, then as above. A graph that does not read during a recording says nothing and moves nothing |
| A name gone that is there again | As above: an ordinary source at once; a headset's only with a call on it | `microphone_back`, a stream following or not |

A track that waits from the start has no file until it is taken, in the form then negotiated, opening on
zeros the clock names; never taken, it has no track, as a source that could not be opened. Taken back, it
goes on in its form, the system converting; the gap is zeros the clock names. A graph that does not read
leaves what is open as it is; at the start, a default named `bluez_…`, or not named at all, waits and any
other opens. `--as v1` does not follow a call's microphone, and records none with a headset's default; its `others`
still follows the call's output. macOS and Windows: the default, as above.

`device` on `me` says what is being recorded now: a stream is named when it has a track, that is, when it
has received its form, and `session.json` holds a track gained before `device` names it. A name said is
closed by the next, when another stream takes over at once, and otherwise by `device: null`; `stopped`
closes the last. A stream that never received a form has said nothing, so it owes no `null`.

**What this does not prevent.** A default input that *becomes* a headset's during a recording is moved there
by the system, on capture's active stream, until a reading of the graph closes it: up to a second between
readings, plus what `pw-dump` takes, up to two. That can pass the 500 ms of WirePlumber's script: the profile
can switch, and a call be cut, by that one move. No fast path is built; the cost is known and named here.

The other side follows the call (D41, ADR-0011), where PipeWire's tools answer: once a second capture
reads the graph (`pw-dump`); when an application other than capture holds a microphone and all its
sound plays on one output that is not the default — earbuds a call picked itself —, the remote stream
is moved there by its `target.object` (`pw-metadata`), said `device` with that output's name and
kept in `session.json`; when the call leaves it, back to the default. No call, a call on the
default or on several outputs: the default, as above. A graph that does not read, or a stream that
cannot be moved, leaves the default, logged once (`capture.not_followed`).

What it does is logged too — each event but the levels, each source opened with its device,
rate and channels, a gap of zeros written for a mute source, a stream's error, a failure with its
detail; never a sound, nor a session's path (ADR-0007): one JSON line per step in
`$XDG_STATE_HOME/kitokey/logs/capture.<date>.jsonl` (UTC), fourteen days kept and the folder
under 50 MB. `KITOKEY_LOG_DIR`, an absolute path, puts them elsewhere; `KITOKEY_LOG=debug`
asks for more; `KITOKEY_TRACE` is the id of the making the shell passes.

These lines are a contract: [`recording/v1`](../../contracts/recording/v1/README.md), which the shell reads. They are the same lines in both forms, and still name the sources `me` and `others` where the second form's files are `local` and `remote`.

**Once stopped, a track kept as FLAC** (D87, `session-audio/v3`, ADR-0016): after `stopped`, `record`
writes each track as `<track>.flac.part` with libFLAC, reads it back from the disk with Symphonia and
compares every sample with the WAV, renames it `<track>.flac`, and only then removes the WAV — killed at
any point, each track is a whole WAV, a whole FLAC, or both. A track that cannot be kept so stays its
WAV, logged as `capture.not_kept`; a second interrupt or TERM signal stops the compressing; the program
ends well either way. Measured on 2026-11-07 on a machine of 16 processors, on the bench's meeting
(`modules/platform`, `session-audio/v2`, 24 bits, two channels at 48 kHz): its 5 minutes, 172 MB of WAV,
weigh 33 % (`headset`) to 36 % (the three others) as FLAC, compressed in 1.2 s; the same played twelve
times, an hour — 2,063 MB of WAV — weighs 731 MB (35 %), compressed in 14 s: 0.4 % of its length, in
5 MB of memory. `--as v2` and `--as v1` are never compressed.

**Kept later** (D272, `recording/v1`, *Keeping later*): `kitokey-capture keep <sessions-folder>` takes up what
that left as WAV — alone, beside a `.flac.part`, or beside its FLAC, which is read back and not written again when
it is equal —, in the stopped sessions of `session-audio/v3` alone, and prints one `kept` line a track. The line
`stop`, its input closed or a signal stops it; the next run takes up the rest. `record` and `keep` hold a session
by `capture.lock` in its folder, gone with the program that holds it: the second to come leaves the session, logged
as `capture.left_to_another`.

## What it owes its crates' authors

`release` puts `THIRD-PARTY-NOTICES.html` beside the program, for the package to ship (D102): each
crate the program links under its licence's text — and libFLAC's and libogg's notices, under
Xiph.Org's BSD licence, under libflac-sys, which builds them in. It is made with cargo-about from
`about.toml`, whose `accepted` list refuses any other licence, GPL among them, and committed;
`tests/notices.rs` is red once it no longer names the crates the program links, and `about.toml`'s
header gives the two commands that make it again.

## Contracts

- Provided: [`session-audio/v3`](../../contracts/session-audio/v3/README.md), `experimental`
  — each source as delivered, with the session's clock, each track kept as FLAC once stopped: what
  `record` writes, and so what the tray records (ADR-0004, ADR-0016)
- Provided: [`session-audio/v2`](../../contracts/session-audio/v2/README.md), `experimental`
  — the same, its tracks kept as WAV: what `record … --as v2` writes
- Provided: [`session-audio/v1`](../../contracts/session-audio/v1/README.md), `experimental`
  — the first form, two files at 16 kHz: what `record … --as v1` writes, to compare with it
- Provided: [`recording/v1`](../../contracts/recording/v1/README.md), `experimental`
  — what `record` says while it records
- Consumed: none

## Decisions

[ADR-0002](../../docs/adr/0002-a-rust-core-of-programs-and-a-web-view-shell.md): a program
of its own, in Rust, on one audio library. ADR-0015, in its own pull request: the local side, and the
`pipewire` crate for one stream.
