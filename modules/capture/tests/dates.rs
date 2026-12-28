//! The local hour a session is named and dated by (`contracts/session-audio`), and the library that gives it (ADR-0029):
//! jiff, chrono being no longer maintained.

use std::process::Command;

use kitokey_capture::{day_and_hour, stamp};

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

/// Windows has no table of time zones: without jiff's own, a session would be named and dated in UTC there.
#[test]
fn on_windows_the_program_carries_the_table_of_time_zones() {
    let linked = linked("x86_64-pc-windows-msvc");
    assert!(linked.iter().any(|name| name == "jiff-tzdb"), "no jiff-tzdb in {linked:?}");
}

/// The form of a meeting's files, whatever the library: to the second and to the minute, both cut and not rounded, the
/// offset said, `+00:00` and not `Z`.
#[test]
fn an_instant_is_written_to_the_second_with_its_offset_and_a_folder_named_to_the_minute() {
    for (given, stamped, named) in [
        ("2026-10-13T14:05:59.999+02:00", "2026-10-13T14:05:59+02:00", "2026-10-13_14-05"),
        ("2026-01-02T03:04:05-03:30", "2026-01-02T03:04:05-03:30", "2026-01-02_03-04"),
        ("2026-12-31T23:59:00+00:00", "2026-12-31T23:59:00+00:00", "2026-12-31_23-59"),
    ] {
        let at = jiff::ZonedDateTime::strptime("%Y-%m-%dT%H:%M:%S%.f%:z", given).unwrap();
        assert_eq!((stamp(&at).as_str(), day_and_hour(&at).as_str()), (stamped, named), "{given}");
    }
}

/// What a command of the system answers, on one line.
fn answer(program: &str, arguments: &[&str]) -> String {
    let output = Command::new(program).args(arguments).env_remove("TZ").output().unwrap();
    assert!(output.status.success(), "{program} {arguments:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// Now, as a child of this test stamps it, reading the zone anew: `zone` in its `TZ`, or none, as on a person's computer.
fn now_of_a_child(zone: Option<&str>) -> String {
    let folder = tempfile::tempdir().unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args(["--exact", "the_offset_written_is_the_systems_own", "--test-threads=1"])
        .env_remove("TZ")
        .env("KITOKEY_TEST_NOW_IN", folder.path());
    if let Some(zone) = zone {
        child.env("TZ", zone);
    }
    assert!(child.status().unwrap().success());
    std::fs::read_to_string(folder.path().join("now")).unwrap()
}

/// Two zones that change no hour in the year, one on each side of UTC, one of them not on a whole hour. On Windows too:
/// jiff reads `TZ` there, in the table the program carries.
#[test]
fn now_is_written_in_the_zone_named() {
    for (zone, offset) in [("Asia/Kathmandu", "+05:45"), ("America/Phoenix", "-07:00")] {
        let made = now_of_a_child(Some(zone));
        assert!(made.ends_with(offset), "{zone}: {made}");
    }
}

/// The offset written is the one the system itself says, no `TZ` set (ADR-0029). A zone jiff does not find is
/// written as UTC, which a computer in UTC would not tell from its own: GitHub's Windows machine, which is, is given
/// Nepal's zone for the time of the test. A developer's computer is left as it is.
#[test]
fn the_offset_written_is_the_systems_own() {
    if let Some(folder) = std::env::var_os("KITOKEY_TEST_NOW_IN") {
        let now = jiff::ZonedDateTime::now();
        std::fs::write(std::path::Path::new(&folder).join("now"), stamp(&now)).unwrap();
        return;
    }
    let own_zone = (cfg!(windows) && std::env::var_os("GITHUB_ACTIONS").is_some()).then(|| answer("tzutil", &["/g"]));
    if own_zone.is_some() {
        answer("tzutil", &["/s", "Nepal Standard Time"]);
    }
    let system = match cfg!(windows) {
        true => answer("powershell", &["-NoProfile", "-Command", "[DateTimeOffset]::Now.ToString('zzz')"]),
        false => answer("date", &["+%z"]),
    };
    let made = now_of_a_child(None);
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

/// The program itself: `record` names its folder before it opens a source, so one that finds none leaves the name to
/// read. Linux alone, where a test can hide every source; elsewhere it would record this computer's sound.
#[cfg(target_os = "linux")]
#[test]
fn record_names_its_folder_by_the_hour_of_the_zone() {
    let nowhere = tempfile::tempdir().unwrap();
    let alsa = nowhere.path().join("alsa.conf");
    std::fs::write(&alsa, "").unwrap();
    for form in ["v1", "v3"] {
        let sessions = tempfile::tempdir().unwrap();
        let there = || {
            let output = Command::new("date")
                .arg("+%Y-%m-%d_%H-%M")
                .env("TZ", "Asia/Kathmandu")
                .output()
                .unwrap();
            String::from_utf8(output.stdout).unwrap().trim().to_string()
        };
        let before = there();
        let mut record = Command::new(env!("CARGO_BIN_EXE_kitokey-capture"));
        record.arg("record").arg(sessions.path());
        if form != "v3" {
            record.args(["--as", form]);
        }
        let output = record
            .env("TZ", "Asia/Kathmandu")
            .env("HOME", nowhere.path())
            .env("KITOKEY_LOG_DIR", nowhere.path())
            .env("PIPEWIRE_REMOTE", "kitokey-none")
            .env("PULSE_SERVER", format!("unix:{}/none", nowhere.path().display()))
            .env("XDG_RUNTIME_DIR", nowhere.path())
            .env("ALSA_CONFIG_PATH", &alsa)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        let after = there();
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(said.contains("no source could be opened"), "{form}: {said}");
        let named: Vec<_> = std::fs::read_dir(sessions.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert!(
            named.len() == 1 && (named[0] == before || named[0] == after),
            "{form}: {named:?}, where it was {before} to {after}"
        );
    }
}
