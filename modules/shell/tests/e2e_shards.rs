//! The window's e2e cut in shards by `scripts/e2e_shards.py`, balanced by `scripts/e2e_times.txt`
//! (#862): each shard runs under `scripts/e2e.sh`'s timeout of 1200 s, so no shard is planned beyond
//! 1000 s, the rest a margin for a loaded machine. One scenario too long for any shard is split, never
//! given more time (#1413). Unix only, as the module's other tests that drive its scripts.
#![cfg(unix)]

use std::{collections::HashMap, fs, process::Command};

/// The most a shard is planned for, in seconds: `e2e.sh`'s 1200 s less a margin (#1413).
const PLANNED_AT_MOST: f64 = 1000.0;

/// The window's shards a full run plays, as `e2e_sharded.sh` and `headless.sh` default to (#1464, #1843).
const SHARDS: usize = 5;

#[test]
fn a_full_run_plays_the_shards_planned_here() {
    let here = env!("CARGO_MANIFEST_DIR");
    for script in ["e2e_sharded.sh", "headless.sh"] {
        let text = fs::read_to_string(format!("{here}/scripts/{script}")).unwrap();
        assert!(
            text.contains(&format!("${{KITOKEY_E2E_SHARDS:-{SHARDS}}}")),
            "scripts/{script} does not default to {SHARDS} shards"
        );
    }
}

/// What `judge` says and ends with, given the commit each shard left — here the one judged, another, or none.
fn judged(shards: &[(&str, Option<&str>)]) -> (Option<i32>, String) {
    let there = tempfile::tempdir().unwrap();
    let scripts = there.path().join("scripts");
    fs::create_dir(&scripts).unwrap();
    for script in ["e2e_sharded.sh", "e2e_shards.py", "e2e_window.py", "e2e_times.txt"] {
        fs::copy(format!("{}/scripts/{script}", env!("CARGO_MANIFEST_DIR")), scripts.join(script)).unwrap();
    }
    let git = |args: &[&str]| {
        let done = Command::new("git").current_dir(there.path()).args(args).output().unwrap();
        assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
        String::from_utf8(done.stdout).unwrap()
    };
    git(&["init", "-q"]);
    git(&[
        "-c",
        "user.name=a",
        "-c",
        "user.email=a@b",
        "commit",
        "-q",
        "--no-verify",
        "--allow-empty",
        "-m",
        "one",
    ]);
    let here = git(&["rev-parse", "HEAD"]);
    for (number, commit) in shards {
        let shard = there.path().join(".evidence/shards").join(number);
        fs::create_dir_all(&shard).unwrap();
        if let Some(commit) = commit {
            fs::write(shard.join("commit"), if *commit == "here" { &here } else { *commit }).unwrap();
        }
    }
    let judged = Command::new("bash")
        .arg(scripts.join("e2e_sharded.sh"))
        .arg("judge")
        .output()
        .unwrap();
    (judged.status.code(), String::from_utf8_lossy(&judged.stdout).into_owned())
}

/// Shards played on several machines are one run only when each played the commit judged.
#[test]
fn a_shard_played_at_another_commit_is_not_judged() {
    let (code, said) = judged(&[("0", Some("here")), ("3", Some("another\n"))]);
    assert_eq!(code, Some(1), "{said}");
    assert!(
        said.starts_with("e2e: FAILED — shard 3 was played at another, judged at "),
        "{said}"
    );
}

#[test]
fn a_shard_that_does_not_say_its_commit_is_not_judged() {
    let (code, said) = judged(&[("0", Some("here")), ("3", None)]);
    assert_eq!(code, Some(1), "{said}");
    assert!(
        said.starts_with("e2e: FAILED — shard 3 was played at a commit it does not say, judged at "),
        "{said}"
    );
}

#[test]
fn no_shard_of_the_window_is_planned_beyond_1000_s_with_the_times_measured() {
    let here = env!("CARGO_MANIFEST_DIR");
    let Ok(output) = Command::new("python3")
        .args([
            "-I",
            &format!("{here}/scripts/e2e_shards.py"),
            "lists",
            &SHARDS.to_string(),
            &format!("{here}/scripts/e2e_window.py"),
            &format!("{here}/scripts/e2e_times.txt"),
        ])
        .output()
    else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("python3 is not there: the shards are not planned");
        return;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    // Each scenario's time as the planner reads it, one not listed counted as the median.
    let times = fs::read_to_string(format!("{here}/scripts/e2e_times.txt")).unwrap();
    let measured: HashMap<&str, f64> = times
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (name, seconds) = line.split_once(' ').unwrap();
            (name, seconds.trim().parse().unwrap())
        })
        .collect();
    let mut sorted: Vec<f64> = measured.values().copied().collect();
    sorted.sort_by(f64::total_cmp);
    let half = sorted.len() / 2;
    let median = if sorted.len().is_multiple_of(2) {
        (sorted[half - 1] + sorted[half]) / 2.0
    } else {
        sorted[half]
    };
    let shards = String::from_utf8_lossy(&output.stdout);
    let planned: Vec<(f64, &str)> = shards
        .lines()
        .map(|shard| {
            (
                shard.split(',').map(|name| measured.get(name).copied().unwrap_or(median)).sum(),
                shard,
            )
        })
        .collect();
    assert_eq!(planned.len(), SHARDS, "{shards}");
    // A name main() no longer calls leaves the one it calls at the median (lina, #1417): every name
    // timed is one the shards hold, and the sweep whole is gone for its two halves.
    let called: Vec<&str> = shards.lines().flat_map(|shard| shard.split(',')).collect();
    let mut stale: Vec<&str> = measured.keys().copied().filter(|name| !called.contains(name)).collect();
    stale.sort_unstable();
    assert!(stale.is_empty(), "e2e_times.txt times scenarios main() does not call: {stale:?}");
    assert!(
        !measured.contains_key("focus_swept"),
        "focus_swept is played as focus_swept_fr and focus_swept_en"
    );
    // Each store's screenshots a scenario of its own, the shards free to place them apart (#1791).
    assert!(
        !called.contains(&"store_shots")
            && ["store_shots_microsoft", "store_shots_mac"]
                .iter()
                .all(|name| called.contains(name)),
        "store_shots is played as store_shots_microsoft and store_shots_mac"
    );
    for (seconds, shard) in &planned {
        assert!(
            *seconds <= PLANNED_AT_MOST,
            "a shard planned for {seconds:.0} s, beyond {PLANNED_AT_MOST} s: {shard}"
        );
    }
}
