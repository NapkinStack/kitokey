//! The hour the minutes are dated by, and the library that gives it (ADR-0029): jiff, chrono being no longer maintained.

mod common;

use std::{fs, process::Command, time::SystemTime};

use common::{MINUTES, answering, program, provider};

/// The crates linked into the program built for `target`, as `name` alone. Not offline, as `tests/notices.rs` says why.
fn linked(target: &str) -> Vec<String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree", "--locked", "--edges", "normal", "--prefix", "none", "--format", "{p}", "--target", target,
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "cargo tree: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_string))
        .collect()
}

#[test]
fn the_program_links_jiff_and_no_chrono_on_any_system() {
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc", "aarch64-apple-darwin"] {
        let linked = linked(target);
        assert!(!linked.iter().any(|name| name == "chrono"), "{target}: chrono in {linked:?}");
        assert!(linked.iter().any(|name| name == "jiff"), "{target}: no jiff in {linked:?}");
    }
}

/// Windows has no table of time zones: without jiff's own, the minutes would be dated in UTC there.
#[test]
fn on_windows_the_program_carries_the_table_of_time_zones() {
    let linked = linked("x86_64-pc-windows-msvc");
    assert!(linked.iter().any(|name| name == "jiff-tzdb"), "no jiff-tzdb in {linked:?}");
}

/// Two zones that change no hour in the year, one on each side of UTC, one of them not on a whole hour.
#[test]
fn the_minutes_are_dated_now_at_the_hour_of_the_computers_zone() {
    for (zone, offset) in [("Asia/Kathmandu", "+05:45"), ("America/Phoenix", "-07:00")] {
        let folder = tempfile::tempdir().unwrap();
        let transcript = concat!(
            r#"{"type": "header", "contract": "transcript/v1", "engine": "an-engine", "model": "a-model", "language": "fr", "context": null}"#,
            "\n",
            r#"{"type": "segment", "speaker": "me", "start": 0.0, "end": 2.0, "text": "Le 3 juin."}"#,
            "\n",
            r#"{"type": "complete", "duration": 2.0}"#,
            "\n",
        );
        fs::write(folder.path().join("transcript.jsonl"), transcript).unwrap();
        let (address, _received) = provider("200 OK", answering(MINUTES, "stop"));
        let seconds = || SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs() as i64;
        let before = seconds();
        let output = program()
            .arg(folder.path())
            .args(["--provider", &address, "--model", "a-model"])
            .env_remove("KITOKEY_PROVIDER_KEY")
            .env("TZ", zone)
            .output()
            .unwrap();
        let after = seconds();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let minutes = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
        let made = minutes.lines().find_map(|line| line.strip_prefix("made: ")).unwrap();
        assert_eq!(made.len(), "2026-10-13T15:12:40+02:00".len(), "{zone}: {made}");
        assert!(made.ends_with(offset), "{zone}: {made}");
        let instant = chrono::DateTime::parse_from_rfc3339(made).unwrap().timestamp();
        assert!(
            (before..=after).contains(&instant),
            "{zone}: {made} is not between {before} and {after}"
        );
    }
}
