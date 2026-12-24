//! A program that says nothing for its written time (D268): reported once as frozen, and never stopped for it; the
//! time a computer slept is not counted.
#![cfg(unix)]

use std::{
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::errors::{Watch, frozen::Quiet, reports};

const LIMIT: Duration = Duration::from_secs(60);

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
    let folder = tempfile::tempdir().unwrap();
    reports::keep_in(folder.path());
    let of = |program: &str| -> Vec<_> { reports::kept().into_iter().filter(|report| report.program == program).collect() };
    let mut child = Command::new("sleep").arg("30").spawn().unwrap();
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
    child.kill().unwrap();
    child.wait().unwrap();
}
