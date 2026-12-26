//! A program the shell started that really ends by an error (D261), on the three systems alike: this file's own
//! program, started again to provoke it, no shell to write it in. What its end becomes is `Watch`'s to say.

use std::{
    fs,
    process::{Command, Stdio},
    sync::OnceLock,
    time::Duration,
};

use kitokey_shell::errors::{
    Watch,
    reports::{Report, keep_in, kept},
};

/// Names what the program started again does.
const PROVOKED: &str = "KITOKEY_TEST_END";
/// It stands for what a person says: never in a report.
const MARK: &str = "zirconium-perroquet";

#[test]
#[ignore = "ends by an error: started by the tests of this file, in a process of its own"]
fn provoked() {
    let Ok(end) = std::env::var(PROVOKED) else {
        return;
    };
    match end.as_str() {
        "panic" => panic!("{MARK}"),
        // The program goes on after it, and ends well.
        "thread" => assert!(std::thread::spawn(|| panic!("{MARK}")).join().is_err()),
        "memory" => {
            let nowhere = std::hint::black_box(16 as *const u64);
            std::hint::black_box(unsafe { nowhere.read_volatile() });
        }
        "abort" => {
            unsafe extern "C" {
                fn abort() -> !;
            }
            unsafe { abort() }
        }
        "failure" => {
            eprintln!("{MARK}");
            std::process::exit(1);
        }
        "waits" => std::thread::sleep(Duration::from_secs(60)),
        other => panic!("no such end: {other}"),
    }
}

/// This file's program, to be started again for `end`.
fn program(end: &str) -> Command {
    let mut program = Command::new(std::env::current_exe().unwrap());
    program
        .args(["provoked", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
        .env(PROVOKED, end);
    program
}

/// Where this program's reports are kept: one folder for all, each test finding its own by its program's name.
fn here() -> &'static std::path::Path {
    static FOLDER: OnceLock<tempfile::TempDir> = OnceLock::new();
    let folder = FOLDER.get_or_init(|| tempfile::tempdir().unwrap()).path();
    keep_in(folder);
    folder
}

/// The reports of `name`, none of which holds what the person said.
fn of(name: &str) -> Vec<Report> {
    let file = fs::read_to_string(here().join("reports.json")).unwrap_or_default();
    assert!(!file.contains(MARK), "{file}");
    kept().into_iter().filter(|report| report.program == name).collect()
}

#[test]
fn a_program_that_panics_or_faults_makes_one_report_of_the_same_code_on_each_system() {
    here();
    let native = |signal: i32, exception: &str| {
        if cfg!(windows) {
            format!("exception {exception}")
        } else {
            format!("signal {signal}")
        }
    };
    for (end, code, ended, placed) in [
        ("panic", "panic", "exit 101".to_string(), true),
        ("thread", "panic", "exit 0".to_string(), true),
        ("memory", "fault.memory", native(11, "0xc0000005"), false),
        ("abort", "fault.abort", native(6, "0xc0000409"), false),
    ] {
        Watch::of(end, None).output(program(end).output()).unwrap();
        let reports = of(end);
        assert_eq!(reports.len(), 1, "{end}: {reports:?}");
        assert_eq!(
            (reports[0].code.as_str(), reports[0].ended.as_str()),
            (code, ended.as_str()),
            "{end}"
        );
        let place = reports[0].place.as_deref();
        assert_eq!(
            place.is_some_and(|place| place.starts_with("tests/errors_ends.rs:")),
            placed,
            "{end}: {place:?}"
        );
    }
}

#[test]
fn a_failure_said_with_no_code_is_a_step_that_failed_and_its_sentence_is_not_kept() {
    here();
    let output = Watch::of("failure", None).output(program("failure").output()).unwrap();
    assert_eq!(output.status.code(), Some(1));
    let reports = of("failure");
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!((reports[0].code.as_str(), reports[0].ended.as_str()), ("step.failed", "exit 1"));
}

/// Windows gives the one it ended the exit code its killer chose, 1 for most: nothing tells it from a step that failed.
#[test]
fn a_program_killed_from_outside_is_reported_as_the_system_says_it_and_never_one_kitokey_stops() {
    here();
    for (name, stops) in [("outside", false), ("stopped", true)] {
        let watch = Watch::of(name, None);
        let mut running = program("waits").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        if stops {
            watch.stopped();
        }
        running.kill().unwrap();
        watch.ended(running.wait().unwrap());
        let reports = of(name);
        assert_eq!(reports.len(), usize::from(!stops), "{name}: {reports:?}");
        let code = if cfg!(windows) { "step.failed" } else { "killed" };
        assert!(reports.iter().all(|report| report.code.starts_with(code)), "{reports:?}");
    }
}

#[test]
fn a_program_absent_or_with_no_right_to_run_is_reported_by_the_systems_number() {
    let folder = here().join(MARK);
    // A folder in a program's place: no system lets it run.
    fs::create_dir_all(folder.join("refused.exe")).unwrap();
    for (name, code, number) in [
        ("absent", "not_started.missing", 2),
        ("refused", "not_started.refused", if cfg!(windows) { 5 } else { 13 }),
    ] {
        let ran = Command::new(folder.join(name).with_extension("exe")).output();
        assert!(Watch::of(name, None).output(ran).is_err());
        let reports = of(name);
        assert_eq!(reports.len(), 1, "{name}: {reports:?}");
        assert_eq!(
            (reports[0].code.as_str(), reports[0].ended.as_str()),
            (code, format!("error {number}").as_str())
        );
    }
}
