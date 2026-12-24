//! Kitokey's own program, with no display to open its window on, stops as it starts (D261): one report, and nothing
//! changed of how it ends. Apart from `errors_running.rs`: a program being started holds, until it runs, the locks
//! of the one that starts it.
#![cfg(target_os = "linux")]

use std::{
    fs,
    os::unix::process::ExitStatusExt,
    path::Path,
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

fn started(home: &Path) -> std::process::Output {
    started_in(home, "")
}

/// The same, in the login the system names so.
fn started_in(home: &Path, login: &str) -> std::process::Output {
    let mut run = Command::new(env!("CARGO_BIN_EXE_kitokey"))
        .env_clear()
        .env("HOME", home)
        .env("XDG_SESSION_ID", login)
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
        // What watched panics before still has its turn: Rust's own word.
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(said.contains("panicked at "), "{said}");
    }
}

/// Two logins of one start of the computer are two sessions: what the end of one stopped is no error in the other.
#[test]
fn the_session_of_a_run_is_named_by_its_login_too() {
    let home = tempfile::tempdir().unwrap();
    let session = |login: &str| {
        started_in(home.path(), login);
        let left = fs::read_to_string(home.path().join(".local/state/kitokey/reports/running")).unwrap();
        left.lines()
            .find_map(|line| line.strip_prefix("session "))
            .expect(&left)
            .to_string()
    };
    let (first, again, other) = (session("c1"), session("c1"), session("c2"));
    assert_eq!(first, again);
    assert_ne!(first, other);
}

/// Another version was put in place of the one that stopped: its fault is reported as that one's.
#[test]
fn a_fault_of_the_run_before_is_reported_with_the_version_it_stopped() {
    let home = tempfile::tempdir().unwrap();
    let reports = home.path().join(".local/state/kitokey/reports");
    fs::create_dir_all(&reports).unwrap();
    let left = "run 0.0.1\nsession a\n\nstopped signal 11 at 0x5010\n5000-6000 r-xp 00000000 fd:01 11 /opt/kitokey\n";
    fs::write(reports.join("running"), left).unwrap();
    started(home.path());
    let text = fs::read_to_string(reports.join("reports.json")).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&text).unwrap();
    let said = |field: &str| {
        kept.as_array()
            .unwrap()
            .iter()
            .map(|report| report[field].clone())
            .collect::<Vec<_>>()
    };
    // Then this start's own panic, with no display.
    assert_eq!(said("code"), ["fault.memory", "panic"], "{text}");
    assert_eq!(said("version"), ["0.0.1", kitokey_shell::VERSION], "{text}");
    assert_eq!(kept[0]["place"], "kitokey+0x10", "{text}");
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

/// The kernel runs no program that keeps what stopped, systemd-coredump or Apport, for Kitokey nor for what it starts:
/// the memory may hold a meeting, the command line and the files open name its folder. Read
/// while the program waits on the file of its run, before it starts any other, which takes it after itself.
#[test]
fn the_system_is_given_no_memory_of_kitokey_nor_of_what_it_starts() {
    let home = tempfile::tempdir().unwrap();
    let reports = home.path().join(".local/state/kitokey/reports");
    fs::create_dir_all(&reports).unwrap();
    // A pipe nothing is written in: its reader waits.
    let pipe = std::ffi::CString::new(reports.join("running").to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
    let mut run = Command::new(env!("CARGO_BIN_EXE_kitokey"))
        .env_clear()
        .env("HOME", home.path())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let read = |file: &str| fs::read_to_string(format!("/proc/{}/{file}", run.id())).unwrap();
    let said = || {
        let limits = read("limits");
        let limit = limits.lines().find_map(|line| line.strip_prefix("Max core file size")).unwrap();
        let limit = limit.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
        (limit, read("coredump_filter").trim().to_string())
    };
    // At 1 exactly the kernel runs nothing (`fs/coredump.c`); the memory left out besides, where that limit is refused.
    let withheld = ("1 1".to_string(), "00000000".to_string());
    let until = Instant::now() + Duration::from_secs(5);
    while said() != withheld && Instant::now() < until {
        thread::sleep(Duration::from_millis(10));
    }
    let said = said();
    let _ = run.kill();
    let _ = run.wait();
    assert_eq!(said, withheld);
}
