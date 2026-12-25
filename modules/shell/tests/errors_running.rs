//! Kitokey itself, stopped on an error (D261): reported as it happens, or at its next start; closed by the
//! person, by the end of the session or by the computer switched off, it leaves nothing.

use std::{fs, path::Path};

use kitokey_shell::errors::{
    Seen,
    running::{Run, Stopped},
};

/// Begins a run of `version session`, or of a system that does not tell its session.
fn begin(file: &Path, run: Option<&str>) -> Option<(Run, Option<Stopped>)> {
    let (version, session) = run.map_or(("1", None), |run| run.split_once(' ').map(|(v, s)| (v, Some(s))).unwrap());
    Run::begin(file, version, session)
}

/// What the start after says, when a run of `session` did `then` and stopped there.
fn after(then: impl FnOnce(Run, &Path), session: Option<&str>, next: Option<&str>) -> Option<Seen> {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("reports").join("running");
    let (run, before) = begin(&file, session).unwrap();
    assert_eq!(before, None, "a first start");
    then(run, &file);
    begin(&file, next).unwrap().1.map(|stopped| stopped.seen)
}

fn code(seen: Option<Seen>) -> Option<String> {
    seen.map(|seen| seen.code)
}

#[test]
fn stopped_with_no_word_in_the_same_session_it_is_gone() {
    assert_eq!(code(after(|_, _| {}, Some("1 a"), Some("1 a"))).as_deref(), Some("gone"));
}

#[test]
fn closed_or_ended_with_its_session_it_leaves_nothing() {
    assert_eq!(after(|mut run, _| run.leaves().unwrap(), Some("1 a"), Some("1 a")), None);
    // Told to by the end of the session, then by the window's own.
    let twice = |mut run: Run, _: &Path| (0..2).for_each(|_| run.leaves().unwrap());
    assert_eq!(after(twice, Some("1 a"), Some("1 a")), None);
    // Another login, the computer started again, another version in its place.
    assert_eq!(after(|_, _| {}, Some("1 a"), Some("1 b")), None);
    assert_eq!(after(|_, _| {}, Some("1 a"), Some("2 a")), None);
    // A system that does not tell its session.
    assert_eq!(after(|_, _| {}, None, None), None);
    assert_eq!(after(|_, _| {}, Some("1 a"), None), None);
}

#[test]
fn a_fault_while_it_leaves_is_said_all_the_same() {
    let faults = |mut run: Run, file: &Path| {
        run.leaves().unwrap();
        leaves(LINUX.into())(run, file);
    };
    let seen = after(faults, Some("1 a"), Some("2 b")).unwrap();
    assert_eq!(
        (seen.code.as_str(), seen.place.as_deref()),
        ("fault.abort", Some("a_driver.so+0x1010"))
    );
}

#[test]
fn what_stopped_a_run_is_said_at_one_start_alone() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("running");
    let (run, _) = begin(&file, Some("1 a")).unwrap();
    leaves(LINUX.into())(run, &file);
    // The second, stopped with no word, is said for itself: nothing of the first is left under it.
    for said in ["fault.abort", "gone"] {
        let (_run, before) = begin(&file, Some("1 a")).unwrap();
        assert_eq!(code(before.map(|stopped| stopped.seen)).as_deref(), Some(said));
    }
}

#[test]
fn a_panic_reported_as_it_happened_is_not_said_again_at_the_next_start() {
    let same = Some("1 a");
    assert_eq!(after(|mut run, _| run.panicked(true).unwrap(), same, same), None);
    // On another thread Kitokey went on: what stopped it after is another error.
    assert_eq!(
        code(after(|mut run, _| run.panicked(false).unwrap(), same, same)).as_deref(),
        Some("gone")
    );
}

/// What a fault leaves on each system, the modules as Linux lists them, then as the Mac and Windows write them.
const LINUX: &str = "
stopped signal 6 at 0x5010 0x7010 0x7020 0x9011 0x5020
4000-5000 r--p 00000000 fd:01 11       /opt/zirconium/kitokey
5000-6000 r-xp 00001000 fd:01 11       /opt/zirconium/kitokey
6000-7000 rw-p 00000000 00:00 0
7000-8000 r-xp 00000000 fd:01 12       /usr/lib64/libc.so.6
8000-9000 r--p 00000000 fd:01 13       /usr/lib64/a driver.so (deleted)
9000-a000 r-xp 00001000 fd:01 13       /usr/lib64/a driver.so (deleted)
";
const MAC: &str = "5000-6000 r-xp 0 0 0 /Applications/Kitokey.app/Contents/MacOS/kitokey
9000-a000 r-xp 0 0 0 /usr/lib/system/libsystem_kernel.dylib
7000-8000 r-xp 0 0 0 /usr/lib/system/libsystem_platform.dylib
8000-9000 r-xp 0 0 0 /usr/lib/was-here.dylib
8000-9000 r-xp 0 0 0 /usr/lib/libobjc.A.dylib

stopped signal 6 at 0x9010 0x5010 0x7010 0x9020 0x8021 0x5020
";
const WINDOWS: &str = r"
stopped exception 3221226505 at 0x5010 0x8010 0x7010 0x9021
5000-5011 r-xp 0 0 0 D:\zirconium\kitokey.exe
7000-7011 r-xp 0 0 0 C:\Windows\System32\KERNELBASE.dll
8000-8011 r-xp 0 0 0 C:\Windows\System32\ntdll.dll
9000-9022 r-xp 0 0 0 C:\Windows\System32\nvwgf2umx.dll
";

/// Written once the run let its file go: Windows lets nobody else read a file held locked.
fn leaves(text: String) -> impl FnOnce(Run, &Path) {
    move |run, file| {
        drop(run);
        let kept = fs::read_to_string(file).unwrap();
        fs::write(file, kept + &text).unwrap();
    }
}

#[test]
fn an_abort_is_placed_past_the_handler_and_the_systems_libraries_on_each_system() {
    for (left, ended, place) in [
        (LINUX, "signal 6", "a_driver.so+0x1010"),
        (MAC, "signal 6", "libobjc.A.dylib+0x20"),
        (WINDOWS, "exception 0xc0000409", "nvwgf2umx.dll+0x20"),
    ] {
        let seen = after(leaves(left.into()), Some("1 a"), Some("1 a")).unwrap();
        assert_eq!(
            (seen.code.as_str(), seen.ended.as_str(), seen.place.as_deref()),
            ("fault.abort", ended, Some(place))
        );
    }
}

#[test]
fn a_fault_is_said_whichever_the_session_by_the_version_it_stopped() {
    let modules = LINUX.split_once("0x5020").unwrap().1;
    let memory = |at: &str| format!("\nstopped signal 11 at {at}{modules}");
    for next in [Some("1 a"), Some("2 b"), None] {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("running");
        let (run, _) = begin(&file, Some("1 a")).unwrap();
        leaves(memory("0x5123"))(run, &file);
        let Stopped { version, seen } = begin(&file, next).unwrap().1.unwrap();
        assert_eq!(
            (version.as_str(), seen.code.as_str(), seen.place.as_deref()),
            ("1", "fault.memory", Some("kitokey+0x1123"))
        );
    }
    // In no file: a place is never guessed.
    for nowhere in ["0x6010", "0xb000", ""] {
        let seen = after(leaves(memory(nowhere)), Some("1 a"), Some("1 a")).unwrap();
        assert_eq!((seen.code.as_str(), seen.place), ("fault.memory", None), "{nowhere}");
    }
}

/// An abort in no file known, once a panic was survived and reported, may be that panic's own: it makes no second report.
#[test]
fn an_abort_in_no_known_file_is_said_but_after_a_panic_survived() {
    let nowhere = "\nstopped signal 6 at 0xb000\n";
    let seen = after(leaves(nowhere.into()), Some("1 a"), Some("1 a")).unwrap();
    assert_eq!((seen.code.as_str(), seen.place), ("fault.abort", None));
    let survived = |mut run: Run, file: &Path| {
        run.panicked(false).unwrap();
        leaves(nowhere.into())(run, file);
    };
    assert_eq!(after(survived, Some("1 a"), Some("1 a")), None);
}

/// A meeting's sound is mapped in memory, and a program may go astray in it: its name, or its folder's, is never said.
#[test]
fn a_fault_in_a_file_that_is_no_program_nor_a_systems_library_never_gives_its_name() {
    let long = format!("/usr/lib64/{}.so", "a".repeat(900));
    for (path, place) in [
        ("/srv/marguerite/Kitokey/Point-Durand/local.wav", "other-file+0x10"),
        ("/srv/marguerite/Kitokey/Point-Durand.so", "other-file+0x10"),
        ("/srv/marguerite/usr/lib/libdurand.so", "other-file+0x10"),
        (r"D:\marguerite\Point-Durand.dll", "other-file+0x10"),
        (r"D:\marguerite\Windows\Point-Durand.dll", "other-file+0x10"),
        (&long, "other-file+0x10"),
        ("/srv/marguerite/bin/kitokey", "kitokey+0x10"),
        ("/lib64/libc.so.6", "libc.so.6+0x10"),
        ("/System/Library/Extensions/AGXMetalG16X.bundle/AGXMetalG16X", "AGXMetalG16X+0x10"),
        ("/Library/Audio/Plug-Ins/HAL/Some.driver/Contents/MacOS/Some", "Some+0x10"),
        (r"c:\WINDOWS\System32\DriverStore\nvwgf2umx.dll", "nvwgf2umx.dll+0x10"),
    ] {
        let left = format!("\nstopped signal 11 at 0x5010\n5000-6000 r-xp 0 fd:01 11 {path}\n");
        let seen = after(leaves(left), Some("1 a"), Some("1 a")).unwrap();
        assert_eq!(seen.place.as_deref(), Some(place), "{path}");
    }
}

#[test]
fn an_abort_a_panic_ended_in_is_one_error_reported_already() {
    let same = Some("1 a");
    // Rust aborts from Kitokey's own code.
    let own = LINUX.replace("0x9011", "0x5030");
    for how in ["panic", "panic main"] {
        assert_eq!(after(leaves(format!("{how}{own}")), same, same), None, "{how}");
        // Kitokey went on after that panic: a library's abort is another error.
        let seen = after(leaves(format!("{how}{LINUX}")), same, same).unwrap();
        assert_eq!(
            (seen.code.as_str(), seen.place.as_deref()),
            ("fault.abort", Some("a_driver.so+0x1010"))
        );
    }
    let other = "panic\nstopped signal 11 at 0x1\n";
    assert_eq!(code(after(leaves(other.into()), same, same)).as_deref(), Some("fault.memory"));
}

#[test]
fn a_second_kitokey_started_beside_the_first_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("running");
    let (run, _) = begin(&file, Some("1 a")).unwrap();
    assert!(begin(&file, Some("1 a")).is_none());
    drop(run);
    assert_eq!(
        code(begin(&file, Some("1 a")).unwrap().1.map(|stopped| stopped.seen)).as_deref(),
        Some("gone")
    );
}

#[test]
fn a_folder_that_cannot_be_written_stops_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("a-file");
    fs::write(&file, "").unwrap();
    assert!(begin(&file.join("running"), Some("1 a")).is_none());
}
