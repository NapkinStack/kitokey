//! A program the shell started, watched to its end (D261): what makes a report, and what never does. Played on
//! real programs, on the systems that have a shell to write them in.
#![cfg(unix)]

use std::{cell::Cell, fs, path::Path, process::Command, sync::OnceLock};

use kitokey_shell::errors::{
    Watch, not_started,
    reports::{Report, keep_in, kept, report},
};
use tracing_subscriber::{layer::Context, prelude::*};

/// This test program's own reports: one folder for all, each test finding its own by its program's name.
fn of(program: &str) -> Vec<Report> {
    kept().into_iter().filter(|report| report.program == program).collect()
}

fn here() -> &'static Path {
    static FOLDER: OnceLock<tempfile::TempDir> = OnceLock::new();
    let folder = FOLDER.get_or_init(|| {
        // For every thread: one alone would not hear a line another thread logged first.
        tracing_subscriber::registry().with(Fails).init();
        tempfile::tempdir().unwrap()
    });
    let folder = folder.path();
    keep_in(folder);
    folder
}

/// `script` run whole under a watch for `program`, and what may be shown of its error stream.
fn ran(program: &'static str, script: &str) -> String {
    here();
    let output = Watch::of(program, None)
        .output(Command::new("sh").args(["-c", script]).output())
        .unwrap();
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn a_panic_is_one_report_and_its_sentence_is_nowhere_in_it() {
    let shown = ran(
        "panics",
        "printf \"thread 'main' (1) panicked at src/a.rs:3:4:\\nMarguerite said 12\\n\" >&2; exit 101",
    );
    assert!(shown.ends_with("Marguerite said 12"), "{shown}");
    let reports = of("panics");
    assert_eq!(reports.len(), 1);
    assert_eq!(
        (reports[0].code.as_str(), reports[0].place.as_deref()),
        ("panic", Some("src/a.rs:3"))
    );
    let file = std::fs::read_to_string(here().join("reports.json")).unwrap();
    assert!(!file.contains("Marguerite"), "{file}");
}

#[test]
fn a_native_fault_is_reported_by_the_signal_that_ended_it_and_its_lines_are_not_shown() {
    let shown = ran(
        "faults",
        "echo 'one sentence' >&2; echo 'kitokey-fault: 1 kind=memory code=0xb module=a.so offset=0x10' >&2; kill -SEGV $$",
    );
    assert_eq!(shown, "one sentence");
    let reports = of("faults");
    let said = (reports[0].code.as_str(), reports[0].place.as_deref(), reports[0].ended.as_str());
    assert_eq!(said, ("fault.memory", Some("a.so+0x10"), "signal 11"));
}

#[test]
fn a_program_killed_from_outside_is_reported_and_one_told_to_leave_is_not() {
    ran("killed", "kill -KILL $$");
    // This group of programs lost none for want of memory meanwhile, or the report says so.
    assert!(of("killed")[0].code.starts_with("killed"));
    ran("told", "kill -TERM $$");
    ran("failed", "echo 'no model there' >&2; exit 1");
    ran("well", "exit 0");
    for program in ["told", "failed", "well"] {
        assert_eq!(of(program), [], "{program}");
    }
}

#[test]
fn a_program_kitokey_stopped_makes_no_report_whatever_it_says_then() {
    here();
    let watch = Watch::of("stopped", None);
    assert!(!watch.hears("thread 'main' panicked at src/a.rs:1:1:"));
    watch.clone().stopped();
    // Its lines for a report are still never shown.
    assert!(watch.hears("kitokey-fault: 1 kind=abort code=0x6 module=? offset=?"));
    watch.ended(Command::new("sh").args(["-c", "kill -ABRT $$"]).status().unwrap());
    assert_eq!(of("stopped"), []);
}

thread_local! {
    /// The next line this thread logs meets an error.
    static FAILS: Cell<bool> = const { Cell::new(false) };
}

struct Fails;

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Fails {
    fn on_event(&self, _: &tracing::Event<'_>, _: Context<'_, S>) {
        if FAILS.take() {
            report("log", not_started(&std::io::Error::other("full")), None);
        }
    }
}

#[test]
fn an_error_met_while_a_report_is_made_makes_none() {
    here();
    FAILS.set(true);
    ran("logged", "kill -ABRT $$");
    assert!(!FAILS.get(), "the line that says the report was made met no error");
    assert_eq!(of("logged").len(), 1);
    assert_eq!(of("log"), []);
}

#[test]
fn a_killed_program_is_memorys_when_the_systems_own_count_grew_since_its_start() {
    let events = here().join("memory.events");
    let counted = |kills: u32| fs::write(&events, format!("oom 9\noom_kill {kills}\n")).unwrap();
    for (program, kills, code) in [("starved", 3, "killed.memory"), ("ended", 2, "killed")] {
        counted(2);
        let watch = Watch::counting(program, None, Some(events.clone()));
        counted(kills);
        watch.ended(Command::new("sh").args(["-c", "kill -KILL $$"]).status().unwrap());
        assert_eq!(of(program)[0].code, code);
    }
}

#[test]
fn a_run_makes_one_report_though_its_end_is_read_twice() {
    here();
    let watch = Watch::of("twice", None);
    let status = Command::new("sh").args(["-c", "kill -ABRT $$"]).status().unwrap();
    watch.ended(status);
    watch.ended(status);
    assert_eq!(of("twice")[0].count, 1);
}

#[test]
fn a_program_that_is_not_there_is_reported_without_the_folder_it_was_looked_for_in() {
    here();
    let ran = Command::new("/nowhere/marguerite/kitokey-export").output();
    assert!(Watch::of("absent", None).output(ran).is_err());
    let reports = of("absent");
    assert_eq!(
        (reports[0].code.as_str(), reports[0].ended.as_str()),
        ("not_started.missing", "error 2")
    );
    let file = std::fs::read_to_string(here().join("reports.json")).unwrap();
    assert!(!file.contains("marguerite"), "{file}");
}
