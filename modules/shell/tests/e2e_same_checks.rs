//! `scripts/e2e_same_checks.py`: two runs of the e2e, on two machines, made the same checks. What a run
//! writes of itself in a name — its folder, a program's number, a port, a time — is no difference; a
//! check made by one alone is, and is named, however it ended.
#![cfg(unix)]

use std::process::Command;

fn compared(name: &str, first: &str, second: &str) -> (Option<i32>, String) {
    let folder = std::env::temp_dir().join(format!("kitokey-same-checks-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("here.txt"), first).unwrap();
    std::fs::write(folder.join("there.txt"), second).unwrap();
    let output = Command::new("python3")
        .args([
            "-I",
            concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/e2e_same_checks.py"),
            "here.txt",
            "there.txt",
        ])
        .current_dir(&folder)
        .output()
        .expect("python3, as the e2e needs it");
    std::fs::remove_dir_all(&folder).unwrap();
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    (output.status.code(), String::from_utf8_lossy(&output.stdout).into())
}

const HERE: &str = "
  ok    test ! -s /srv/a/.cache/kitokey-headless/run-11/tmp/tmp.AbC/errors
  ok    kill -0 1992350
  ok    is 127.0.0.1:38277 127.0.0.1:38277
  ok    ended within two seconds (1.18 s)
  ok    test 92 -ge 90
  ok    the bar
  ok    the bar
  ok    shard 0: e2e: shard (tray): its checks passed
";

#[test]
fn what_a_run_writes_of_itself_is_no_difference_nor_is_a_result() {
    let there = "
  ok    test ! -s /var/lib/e2e/.cache/kitokey-headless/run-7/tmp/tmp.xYz/errors
  ok    kill -0 412
  FAIL  is 127.0.0.1:41731 127.0.0.1:41731
  ok    ended within two seconds (1.71 s)
  ok    test 91 -ge 90
  ok    the bar
  ok    the bar
  FAIL  shard 0 (exit 3): e2e: shard (tray): FAILED
";
    let (code, said) = compared("same", HERE, there);
    assert_eq!((code, said.contains("7 in both")), (Some(0), true), "{said}");
}

#[test]
fn a_check_made_by_one_run_alone_is_named_even_said_once_less() {
    let (code, said) = compared("less", HERE, &HERE.replacen("  ok    the bar\n", "", 1));
    assert_eq!((code, said.contains("only in here.txt: the bar\n")), (Some(1), true), "{said}");
    let (code, said) = compared("more", HERE, &format!("{HERE}  ok    the page\n"));
    assert_eq!((code, said.contains("only in there.txt: the page\n")), (Some(1), true), "{said}");
}

#[test]
fn a_run_with_no_check_is_never_the_same_as_another() {
    assert_eq!(compared("none", "e2e: NOT RUN\n", "e2e: NOT RUN\n").0, Some(1));
}
