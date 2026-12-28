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

/// When minutes made now say they were made, checked to be now and to the second: `zone` in `TZ`, or none, as on a
/// person's computer.
fn made_now(zone: Option<&str>) -> String {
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
    let mut command = program();
    command
        .arg(folder.path())
        .args(["--provider", &address, "--model", "a-model"])
        .env_remove("KITOKEY_PROVIDER_KEY")
        .env_remove("TZ");
    if let Some(zone) = zone {
        command.env("TZ", zone);
    }
    let seconds = || SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs() as i64;
    let before = seconds();
    let output = command.output().unwrap();
    let after = seconds();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let minutes = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    let made = minutes.lines().find_map(|line| line.strip_prefix("made: ")).unwrap();
    assert_eq!(made.len(), "2026-10-13T15:12:40+02:00".len(), "{zone:?}: {made}");
    let instant = made.parse::<jiff::Timestamp>().unwrap().as_second();
    assert!(
        (before..=after).contains(&instant),
        "{zone:?}: {made} is not between {before} and {after}"
    );
    made.to_string()
}

/// What a command of the system answers, on one line.
fn answer(program: &str, arguments: &[&str]) -> String {
    let output = Command::new(program).args(arguments).env_remove("TZ").output().unwrap();
    assert!(output.status.success(), "{program} {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// Two zones that change no hour in the year, one on each side of UTC, one of them not on a whole hour. On every
/// system: jiff reads `TZ` on Windows too, and there from its own table.
#[test]
fn the_minutes_are_dated_now_at_the_hour_of_the_zone_named() {
    for (zone, offset) in [("Asia/Kathmandu", "+05:45"), ("America/Phoenix", "-07:00")] {
        let made = made_now(Some(zone));
        assert!(made.ends_with(offset), "{zone}: {made}");
    }
}

/// The offset written is the one the system itself says, no `TZ` set (ADR-0029). A zone jiff does not find is
/// written as UTC, which a computer in UTC would not tell from its own: GitHub's Windows machine, which is, is given
/// Nepal's zone for the time of the test. A developer's computer is left as it is.
#[test]
fn the_offset_written_is_the_systems_own() {
    let own_zone = (cfg!(windows) && std::env::var_os("GITHUB_ACTIONS").is_some()).then(|| answer("tzutil", &["/g"]));
    if own_zone.is_some() {
        answer("tzutil", &["/s", "Nepal Standard Time"]);
    }
    let system = match cfg!(windows) {
        true => answer("powershell", &["-NoProfile", "-Command", "[DateTimeOffset]::Now.ToString('zzz')"]),
        false => answer("date", &["+%z"]),
    };
    let made = made_now(None);
    if let Some(zone) = &own_zone {
        answer("tzutil", &["/s", zone]);
        assert_eq!(system, "+05:45", "the zone given to this machine was not taken");
    }
    assert_eq!(
        made[19..].replace(':', ""),
        system.replace(':', ""),
        "{made}, where the system says {system}"
    );
}
