//! A program that says nothing for its written time (D268): reported once as frozen, and never stopped for it; the
//! time a computer slept is not counted. On the three systems alike: a program it needs is this file's own, started again.

use std::{
    process::{Command, Stdio},
    sync::{
        OnceLock,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::errors::{Watch, frozen::Quiet, reports, working};

const LIMIT: Duration = Duration::from_secs(60);
/// Names what the program started again does.
const PLAYED: &str = "KITOKEY_TEST_FROZEN";

#[test]
#[ignore = "waits or computes for a minute: started by the tests of this file, in a process of its own"]
fn played() {
    let Ok(part) = std::env::var(PLAYED) else {
        return;
    };
    match part.as_str() {
        "waits" => thread::sleep(LIMIT),
        "computes" => {
            let start = Instant::now();
            while start.elapsed() < LIMIT {
                std::hint::spin_loop();
            }
        }
        "panics" => std::process::exit(101),
        other => panic!("no such part: {other}"),
    }
}

/// This file's program, to be started again for `part`.
fn program(part: &str) -> Command {
    let mut program = Command::new(std::env::current_exe().unwrap());
    program
        .args(["played", "--exact", "--ignored", "--test-threads=1"])
        .env(PLAYED, part)
        .stdout(Stdio::null());
    program
}

/// One folder for this whole program: its tests run side by side, each with programs named for it.
fn kept_apart() {
    static FOLDER: OnceLock<tempfile::TempDir> = OnceLock::new();
    reports::keep_in(FOLDER.get_or_init(|| tempfile::tempdir().unwrap()).path());
}

#[test]
fn a_silence_is_too_long_once_and_again_only_after_a_word() {
    let (mut quiet, start) = (Quiet::of(LIMIT), Instant::now());
    let mut looks = |from: u64, to: u64, said: u64| -> Vec<u64> {
        (from..to)
            .filter(|second| quiet.too_long(start + Duration::from_secs(*second), said))
            .collect()
    };
    assert_eq!(looks(0, 200, 7), [60]);
    // A word, then as long a silence.
    assert_eq!(looks(200, 300, 8), [260]);
}

#[test]
fn what_is_said_in_time_is_never_too_long() {
    let (mut quiet, start) = (Quiet::of(LIMIT), Instant::now());
    assert!((0..600).all(|second| !quiet.too_long(start + Duration::from_secs(second), second / 50)));
}

#[test]
fn the_time_a_computer_slept_is_not_counted() {
    let (mut quiet, start) = (Quiet::of(LIMIT), Instant::now());
    assert!(!quiet.too_long(start, 0));
    // Asleep for eight hours, then again.
    let night = Duration::from_secs(8 * 3600);
    assert!(!quiet.too_long(start + night, 0));
    assert!(!quiet.too_long(start + 2 * night, 0));
    let awake = (1..=60).position(|second| quiet.too_long(start + 2 * night + Duration::from_secs(second), 0));
    assert!(awake.is_some(), "awake again, the silence counts");
}

#[test]
fn a_program_that_hangs_is_reported_once_and_goes_on() {
    kept_apart();
    let of = |program: &str| -> Vec<_> { reports::kept().into_iter().filter(|report| report.program == program).collect() };
    let mut child = program("waits").spawn().unwrap();
    let limit = Duration::from_millis(300);
    let hangs = Watch::of("hangs", None);
    hangs.speaks_within(limit, || 0);
    // One that speaks, one whose file grows, one that ended: none is frozen.
    let speaks = Watch::of("speaks", None);
    speaks.speaks_within(limit, || 0);
    let grows = Watch::of("grows", None);
    let size = AtomicU64::new(0);
    grows.speaks_within(limit, move || size.fetch_add(1, Ordering::Relaxed));
    let stopped = Watch::of("stopped", None);
    stopped.speaks_within(limit, || 0);
    stopped.stopped();
    let until = Instant::now() + Duration::from_millis(1500);
    while Instant::now() < until {
        speaks.spoke();
        thread::sleep(Duration::from_millis(20));
    }
    let said = of("hangs");
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!((said[0].code.as_str(), said[0].count), ("program.frozen", 1));
    for program in ["speaks", "grows", "stopped"] {
        assert_eq!(of(program), [], "{program}");
    }
    assert!(child.try_wait().unwrap().is_none(), "stopped for it");
    // It goes on being watched: what ends it later is reported too.
    hangs.hears("thread 'main' (7) panicked at src/step.rs:12:5:");
    hangs.read(b"", program("panics").status().unwrap());
    assert_eq!(of("hangs").last().unwrap().code, "panic");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_program_that_computes_is_slow_and_not_frozen() {
    kept_apart();
    let (mut waits, mut computes) = (program("waits").spawn().unwrap(), program("computes").spawn().unwrap());
    // Two seconds of a processor in all of these, on a computer busy with ten others.
    let limit = Duration::from_secs(10);
    let watches = [("waits", waits.id()), ("computes", computes.id())].map(|(name, pid)| {
        let watch = Watch::of(name, None);
        watch.works_within(limit, pid, || 0);
        watch
    });
    thread::sleep(limit + Duration::from_secs(3));
    let (idle, busy) = (working::worked(waits.id()), working::worked(computes.id()));
    let counted = working::computed(computes.id());
    let after = working::worked(computes.id());
    for child in [&mut waits, &mut computes] {
        child.kill().unwrap();
        child.wait().unwrap();
    }
    drop(watches);
    let of = |program: &str| reports::kept().into_iter().filter(|report| report.program == program).count();
    assert_eq!((of("waits"), of("computes")), (1, 0), "{idle:?} {busy:?}");
    assert!(idle.is_some_and(|used| used < 1000), "{idle:?}");
    assert!(busy.is_some_and(|used| (1000..15_000).contains(&used)), "{busy:?}");
    // What counts as computing is a whole second of a processor, never less.
    let seconds = |used: Option<u64>| used.unwrap() / 1000;
    assert!((seconds(busy)..=seconds(after)).contains(&counted), "{busy:?} {counted} {after:?}");
}

#[test]
fn what_cannot_be_measured_is_never_a_silence() {
    let mut gone = program("panics").spawn().unwrap();
    gone.wait().unwrap();
    // Windows still says what a program used once it is gone, as long as the one that started it holds it.
    let unsaid = if cfg!(windows) { u32::MAX } else { gone.id() };
    assert_eq!(working::worked(unsaid), None);
    assert_ne!(working::computed(unsaid), working::computed(unsaid));
}
