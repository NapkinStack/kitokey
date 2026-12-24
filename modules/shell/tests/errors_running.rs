//! Kitokey itself, stopped on an error (D261): reported as it happens, or at its next start; closed by the
//! person, by the end of the session or by the computer switched off, it leaves nothing.

use std::{fs, path::Path};

use kitokey_shell::errors::{Seen, running::Run};

/// What the start after says, when a run of `session` did `then` and stopped there.
fn after(then: impl FnOnce(&mut Run, &Path), session: Option<&str>, next: Option<&str>) -> Option<Seen> {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("reports").join("running");
    let (mut run, before) = Run::begin(&file, session).unwrap();
    assert_eq!(before, None, "a first start");
    then(&mut run, &file);
    drop(run);
    Run::begin(&file, next).unwrap().1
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
    assert_eq!(after(|run, _| run.leaves().unwrap(), Some("1 a"), Some("1 a")), None);
    // Another login, the computer started again, another version in its place.
    assert_eq!(after(|_, _| {}, Some("1 a"), Some("1 b")), None);
    // A system that does not tell its session.
    assert_eq!(after(|_, _| {}, None, None), None);
    assert_eq!(after(|_, _| {}, Some("1 a"), None), None);
}

#[test]
fn a_panic_reported_as_it_happened_is_not_said_again_at_the_next_start() {
    let same = Some("1 a");
    assert_eq!(after(|run, _| run.panicked(true).unwrap(), same, same), None);
    // On another thread Kitokey went on: what stopped it after is another error.
    assert_eq!(
        code(after(|run, _| run.panicked(false).unwrap(), same, same)).as_deref(),
        Some("gone")
    );
}

#[test]
fn a_fault_left_in_its_file_is_said_at_the_next_start_whichever_the_session() {
    let faults = |line: &'static str| {
        move |_: &mut Run, file: &Path| {
            let kept = fs::read_to_string(file).unwrap();
            fs::write(file, format!("{kept}{line}\n")).unwrap();
        }
    };
    let memory = "kitokey-fault: 1 kind=memory code=0xb module=libwebkit.so offset=0x2a";
    for next in ["1 a", "2 b"] {
        let seen = after(faults(memory), Some("1 a"), Some(next)).unwrap();
        assert_eq!(
            (seen.code.as_str(), seen.place.as_deref()),
            ("fault.memory", Some("libwebkit.so+0x2a"))
        );
    }
    // A panic that could not unwind ends in an abort: one error, reported already.
    let abort = "panic\nkitokey-fault: 1 kind=abort code=0x6 module=kitokey offset=0x1";
    assert_eq!(after(faults(abort), Some("1 a"), Some("1 a")), None);
    let alone = "kitokey-fault: 1 kind=abort code=0x6 module=kitokey offset=0x1";
    assert_eq!(code(after(faults(alone), Some("1 a"), Some("1 a"))).as_deref(), Some("fault.abort"));
    let other = "panic\nkitokey-fault: 1 kind=memory code=0xb module=kitokey offset=0x1";
    assert_eq!(
        code(after(faults(other), Some("1 a"), Some("1 a"))).as_deref(),
        Some("fault.memory")
    );
}

#[test]
fn a_second_kitokey_started_beside_the_first_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("running");
    let (run, _) = Run::begin(&file, Some("1 a")).unwrap();
    assert!(Run::begin(&file, Some("1 a")).is_none());
    drop(run);
    assert_eq!(code(Run::begin(&file, Some("1 a")).unwrap().1).as_deref(), Some("gone"));
}

#[test]
fn a_folder_that_cannot_be_written_stops_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("a-file");
    fs::write(&file, "").unwrap();
    assert!(Run::begin(&file.join("running"), Some("1 a")).is_none());
}

/// The program itself, with no display to open its window on: it stops as it starts.
#[cfg(target_os = "linux")]
mod program {
    use std::{
        fs,
        os::unix::process::ExitStatusExt,
        path::Path,
        process::{Command, Stdio},
        thread,
        time::{Duration, Instant},
    };

    fn started(home: &Path) -> std::process::Output {
        let mut run = Command::new(env!("CARGO_BIN_EXE_kitokey"))
            .env_clear()
            .env("HOME", home)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        while run.try_wait().unwrap().is_none() && Instant::now() < until {
            thread::sleep(Duration::from_millis(10));
        }
        let _ = run.kill();
        run.wait_with_output().unwrap()
    }

    #[test]
    fn a_start_that_fails_before_the_window_is_one_report_counted_at_each_start() {
        let home = tempfile::Builder::new().prefix("marguerite").tempdir().unwrap();
        for count in 1..=2 {
            let output = started(home.path());
            assert_eq!(output.status.signal(), None, "{output:?}");
            let text = fs::read_to_string(home.path().join(".local/state/kitokey/reports/reports.json")).unwrap();
            let kept: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(kept.as_array().unwrap().len(), 1, "{text}");
            assert_eq!(
                (&kept[0]["program"], &kept[0]["code"]),
                (&"kitokey".into(), &"panic".into()),
                "{text}"
            );
            assert_eq!(kept[0]["count"], count, "{text}");
            assert!(kept[0]["place"].as_str().unwrap().contains(".rs:"), "{text}");
            assert!(!text.contains("marguerite"), "{text}");
        }
    }

    #[test]
    fn a_folder_that_cannot_hold_reports_changes_nothing_of_how_it_ends() {
        let (home, blocked) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let state = blocked.path().join(".local/state/kitokey");
        fs::create_dir_all(&state).unwrap();
        fs::write(state.join("reports"), "a file where the folder goes").unwrap();
        let (as_ever, ended) = (started(home.path()), started(blocked.path()));
        assert_eq!(as_ever.status, ended.status);
        let logs = fs::read_dir(state.join("logs"))
            .unwrap()
            .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap());
        let said: String = logs.collect();
        assert_eq!(said.matches("shell.error_not_reported").count(), 1, "{said}");
    }
}
