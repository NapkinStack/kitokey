# ADR-0030 — A meeting goes to the trash by each system's own call, `trash` being no longer maintained

> The framework's words: `.nstack/handbook/glossary.md`.

- **Status**: Accepted — option 3, and on Linux choice A, a refused file stays where it is (#2043): the choice of the coordinator, to whom the decider left it on 2026-12-28. Linux tried in part, Windows tried on a share, macOS read
- **Date**: 2026-12-28
- **Decision makers**: the decider, `@napkinstack-admin`
- **Scope**: module `shell` — one function, `to_trash` (`src/folders.rs`), and the calls it makes (`src/trash.rs`)
- **Reversibility**: easy — one function called from four places, and no file of a meeting changes

---

```mermaid
flowchart LR
    S["shell<br/>to_trash"]:::now --> W["Windows<br/>ITransferSource"]:::new
    S --> M["macOS<br/>NSFileManager"]:::new
    S --> L["Linux<br/>GLib, g_file_trash"]:::new
    S -.-> T["trash 5.4.2"]:::old
    W & M & L --> Q{"Can the trash<br/>take it?"}:::ask
    Q -->|yes| IN["In the trash"]:::new
    Q -->|no| ST["Left where it is,<br/>the person is told"]:::new
```

**Legend** — blue: our program · green: what this decision brings · brown, dotted: what goes away · grey: the question each
system answers.

## Context

- `trash` 5.4.2 (2026-12-13) is « the final planned release. No further bug fixes, security fixes, or support are planned »
  ([its README](https://github.com/Byron/trash-rs)). Its repository is archived. No RustSec advisory names it (read 2026-12-28).
- Version 1.1.1 ships 5.2.9; `main` holds 5.4.2 since #2033, for 1.2.0. It corrects what touched our promise, « never deleted »: before 5.4.1, a
  file on a network share was deleted for good on Windows, and the call answered success.
- We use one of its functions out of all it does: move to the trash. We list, restore and purge nothing.

## Problem

What sends a meeting to the trash on the three systems, now that `trash` takes no more fixes, and what becomes of a file the
trash refuses?

## Constraints

- A file the trash cannot take stays where it is, and the person is told. Never deleted instead, never a question of the system's.
- The Mac App Store's sandbox: by `NSFileManager`, never the Finder (#2011).
- A licence `deny.toml` already accepts.

---

## Prior art

**Dominant convention of the field:** each system's own call, with a guard on Windows against deletion for good. Electron and Qt
do so on Windows, Electron on the Mac too; on Linux one runs the desktop's command and the other writes the trash itself.

| Reference *(read on 2026-12-28)* | Windows | macOS | Linux |
|---|---|---|---|
| [Electron](https://github.com/electron/electron/tree/main/shell/common), `platform_util_*` | `IFileOperation`; its `PreDeleteItem` aborts when the item cannot be recycled | `NSFileManager` | the command of the desktop: `gio trash`, or KDE's `kioclient` |
| [Qt](https://github.com/qt/qtbase/tree/dev/src/corelib/io), `qfilesystemengine_*` | the same guard: « stop the operation if the file will be deleted rather than trashed » | not read | its own code of the freedesktop trash |
| [GLib](https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/glocalfile.c), `g_file_trash` | — | — | the [freedesktop trash](https://specifications.freedesktop.org/trash/1.0/), or the desktop portal in a confined program |

**Libraries examined** *([crates.io](https://crates.io), read on 2026-12-28; downloads a day are means, all versions)*:

| Library | Born | Last version | Last 90 days | A day, 1–21 Oct. | A day, 30 Nov.–20 Dec. | Depend on it | Who keeps it |
|---|---|---|---|---|---|---|---|
| `trash` | 2019-07 | 5.4.2, 2026-12-13 | 3,364,194 | 21,401 | 50,500 | 236 | nobody, archived |
| [`trash2`](https://github.com/kingchenc/trash2) | 2026-12-26 | 5.8.0, 2026-12-27 | 213 | 0 | 0 | 2, one its own | one person, two days |
| [`junkyard`](https://github.com/errmayank/junkyard) | 2026-05 | 0.1.0, 2026-06-13 | 1,634 | 9 | 39 | 0 | one person, 11 commits |
| [`meridian-files`](https://github.com/hexmoss-dev/meridian) | 2026-12 | 0.9.0, 2026-12-26 | 2,298 | 0 | 117 | 3 | one person; Linux alone |

No successor has an audience: `trash` is still the one its users download, more than before it was closed.
What the systems' calls would go through has one, and is in our lock file already: `windows` (149,307,897 downloads in
90 days), `objc2-foundation` (81,368,764), `gio` (27,120,298). A search of crates.io for « recycle bin trash » shows no other library
that moves files to the three systems' trash and is used: the next by downloads, `rightkit-fs` (14,981), `arcforge-platform-fs`
(6,224) and `trash-core` (285), describe themselves as doing something else.

---

## What each choice does with a file the trash refuses

### Linux, played on 2026-12-28

Three small programs, one per library, called on one file of 100 kB: Fedora 45, btrfs, GLib 2.90.2 through `gio` 0.18.4, each
with a `HOME` and an `XDG_DATA_HOME` of its own. `trash` 5.2.9 and 5.4.2 did the same in every case.

| Case | `trash` 5.2.9 and 5.4.2 | GLib, `g_file_trash` |
|---|---|---|
| Same disk as the home | in the home's trash | in the home's trash |
| The file's folder is not writable | error « permission denied », file kept; **an empty file stays in the trash, with no record of it** | error « permission denied », file kept, nothing left |
| Another btrfs subvolume, not mounted on its own (writable root or not) | copied into the home's trash, then removed | **refused** (`NOT_SUPPORTED`, « system internal mounts »), file kept |
| The same, the copy cut short | error, file kept; **40,960 bytes stay in the trash, with no record of them** | refused before any copy |
| A file on a tmpfs, the home on btrfs | in the trash of that mount | **refused**, the same words, file kept |

*Not played: a disk mounted on its own, with a trash and without.* The sandbox this was tried in allows neither a mount nor a
container. Read in the sources: with a writable root, both make `.Trash-<uid>` there; without, `trash` copies into the home's
trash and GLib refuses. A subvolume stands for it in part only: `trash` looks for mount points, GLib for a change of device
that is also a mount point.

### Windows and macOS, as read

| | Windows: a network share, a file too large | macOS: a volume with no trash |
|---|---|---|
| `trash` 5.2.9, in 1.1.1 | **deleted for good**, success said; too large: the system asks | error, file kept |
| `trash` 5.4.2, frozen, in `main` | error, file kept | error, file kept |
| `trash2` 5.8.0, by its changelog | error, file kept | error, file kept |
| `junkyard` 0.1.0 | **may be deleted for good**: its `PreDeleteItem` lets all through, and the loss is seen after, as an error | error, file kept |
| The systems' calls | error, file kept, with the guard of Electron and Qt | error, file kept |

What the systems' own pages say, and do not:

- **Windows**: `FOFX_RECYCLEONDELETE` sends a deleted file « to the Recycle Bin rather than permanently deleting it »
  ([flags](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperation-setoperationflags), since
  Windows 8). An error from `PreDeleteItem` cancels « the delete operation and all subsequent operations »
  ([page](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperationprogresssink-predeleteitem)): that
  is the guard. `PostDeleteItem` is handed nothing « if the item was fully deleted »
  ([page](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifileoperationprogresssink-postdeleteitem)): that is
  the second look, too late to save the file. No page says that `PreDeleteItem` loses its recycle flag on a share: Electron and Qt rely on it.
- **macOS**: `trashItem` returns false and an error when the item « was not moved to the trash »
  ([page](https://developer.apple.com/documentation/foundation/filemanager/trashitem(at:resultingitemurl:)), since 10.8). It does not
  speak of a volume with no trash.

**The tries that would prove them, on the forge** *(as proposed; `modules/shell/tests/errors_trash.rs` is what was written)*:

| System | Try | Green when |
|---|---|---|
| Windows | the test shares a folder of the machine (`New-SmbShare`) and sends `\\localhost\<share>\meeting.wav` | an error comes back **and** the file is still there; without the guard, the same test is red |
| Windows | a file on the machine's own disk | the file is in the Recycle Bin: `PostDeleteItem` was handed an item |
| macOS | a small disk image (`hdiutil`), mounted, its root made not writable, the file in a folder of it | an error comes back and the file is still there; if the Mac trashes it all the same, the file is in a trash |
| macOS | a file in the home | the call gives the address of the file in the trash, and it exists |
| Linux | the cases played above, and a disk image mounted on its own, with a trash and without | as the table says |

---

## Options considered

### Option 1 — a maintained library

- Advantages: `trash2` keeps `trash`'s names: one line changes. Its behaviour on a refusal is the best of the table.
- Drawbacks: two days old, one author, no user to speak of, some 11,000 lines with its tests, for one function we call. We would hand
  « never deleted » to somebody the field does not know. `junkyard` breaks the promise on Windows; `meridian-files` is Linux alone.
- Cost of getting out: one function.

### Option 2 — a fork of ours

- Advantages: nothing changes for the person.
- Drawbacks: about 3,500 lines to keep, of which we use one path; listing, restoring and purging come with it.

### Option 3 — the systems' own calls

- Advantages: what the field does. Maintained by Microsoft, Apple and GNOME. No new library: the three bindings are in our lock file;
  `trash` and `urlencoding`, which it alone asks for, leave. The Mac's call is the one we already choose.
- Drawbacks: Windows needs a guard of ours, unsafe code, in the order of a hundred lines *(estimate)*. `gio` 0.18, which Tauri's GTK 3
  holds us to, is a binding of 2023-12: it goes when Tauri leaves GTK 3.
- **What a person may notice**, on Linux: a meetings folder on another disk whose root they cannot write to, on a btrfs subvolume
  not mounted on its own, or on a mount GLib holds for the system's. Today its meetings are copied into the home's trash; GLib
  refuses, and the meeting stays, with « The system trash refused these files. »
- Cost of getting out: one function.

### Option 4 — do nothing: stay on `trash` 5.4.2

- Advantages: no work. No known defect loses a file.
- Drawbacks: no defect would be corrected, the unlisted remains seen on Linux among them, and an advisory « unmaintained » would turn our check of the dependencies red on any day.

---

## Recommendation

**Option 3**, after 1.2.0, `trash` 5.4.2 holding until then.

- **Windows**: `ITransferSource::RecycleItem`, as `trash` 5.4.2, which only recycles; not `IFileOperation`, which needs a guard.
  [Microsoft's page](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itransfersource-recycleitem)
  does not say what it does with an item it cannot recycle. Tried on 2026-12-28 on GitHub's Windows machine
  ([run](https://github.com/NapkinStack/kitokey/actions/runs/52330409547)), a file on `\\localhost\C$`: an error, the file still
  there; `trash` 5.2.9, on the same share, said it succeeded and the file was lost.
- **macOS**: `trashItemAtURL`, as today.
- **Linux**: `g_file_trash`, through `gio`.
- **Several files**: one refused does not keep the others from the trash, on the three systems; `trash` 5.4.2 did so on Windows
  alone. The person is told the first refusal.

### On Linux, A for a meeting whose own disk has no trash

The [specification](https://specifications.freedesktop.org/trash/1.0/) allows both, and asks that a refusal be said.

- **A — refuse (chosen).** The meeting stays where it is and Kitokey says that the system's trash refused it: to be rid of it,
  the person deletes it in their file manager.
- **B — copy.** The meeting leaves its disk and is found in the home's trash, after a wait that grows with its audio, and it takes
  its size on the home's disk until the trash is emptied; that copy would be code of ours, since GLib makes none.
- **Why A**: it never fills one disk while the person frees another, leaves no half copy, and is what GLib does; its price is
  that a few people who can delete a meeting from Kitokey today no longer could.

---

## Success criterion

> We will consider this was the right call if **no program we ship depends on `trash`, and on Linux, Windows and macOS a test sends a
> file to the trash and another sees a refused file still in its place** is observed before **2027-03-31**.

What we do if it is not: `trash2` is read again on that date, by its age, its users and its second maintainer.

---

## Consequences

**Positive:** the promise « never deleted » rests on the systems, and is tested on the three.

**Negative and accepted debt:** unsafe code of ours on Windows, about forty lines; the Linux change above.

**Impacts on other modules or contracts:** none.

**Context files this changes:** the entry `trash` of `modules/shell/MANIFEST.yaml`.

**Rule to automate:** cargo-deny's `bans` refuses `trash` once it is gone; the tests of `to_trash` on the three systems.

**Not known yet:** Linux with a disk mounted on its own, a file too large for the Recycle Bin, and macOS: read, not played. How many people keep their
meetings on a disk GLib refuses: nothing measures it.

---

## Rejected alternatives

- **The command `gio trash`**, as Electron: the same code as the library already loaded, plus a program that may be missing.
- **The desktop portal called by us**: GLib does it by itself in a confined program.
- **A trash of Kitokey's own**: a person looks for a deleted meeting in their system's trash.
