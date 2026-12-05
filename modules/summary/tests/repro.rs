//! #1221's reproducer counts as summary judges: an answer cut (`done_reason: length`) and asked again is
//! `answer.cut_retried`, not `answer.not_minutes`; the replay fails only on a refused answer or a run
//! without minutes (`scripts/repro_minutes.py --recount`, on its own log).

use std::process::Command;

/// S5's log at a432f653, its answers' content left out: runs 2 and 3 were cut once, then wrote minutes.
const S5: &str = "transcript: 148 turns, 29464 characters
run 1: rc=0 answers=1 took 244.9 s
run 2: rc=0 answers=2 took 608.9 s
run 3: rc=0 answers=2 took 619.8 s
run 4: rc=0 answers=1 took 132.2 s
answers refused: 2 of 6; runs without minutes: 0 of 4; median time 244.9 s
--- answer 1: done_reason=stop eval_count=1331 prompt_eval_count=12234 content=2325 chars thinking=2743 chars
--- answer 2: done_reason=length eval_count=4096 prompt_eval_count=12234 content=10461 chars thinking=2296 chars
--- answer 3: done_reason=stop eval_count=1421 prompt_eval_count=12234 content=2400 chars thinking=4071 chars
--- answer 4: done_reason=length eval_count=4096 prompt_eval_count=12234 content=10283 chars thinking=2627 chars
--- answer 5: done_reason=stop eval_count=1657 prompt_eval_count=12234 content=2900 chars thinking=4770 chars
--- answer 6: done_reason=stop eval_count=1287 prompt_eval_count=12234 content=2100 chars thinking=3420 chars
answer.not_minutes: 2 of 6 answers; runs without minutes: 0 of 4
";

/// The reproducer's recount of `log`: its exit code and what it printed; `None` where python3 is not
/// there, outside CI.
fn recounted(log: &str) -> Option<(i32, String)> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("repro.log");
    std::fs::write(&path, log).unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/repro_minutes.py");
    let Ok(output) = Command::new("python3").arg("-I").arg(script).arg("--recount").arg(&path).output() else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("NOT RUN: python3 is not there");
        return None;
    };
    let said = String::from_utf8_lossy(&output.stdout).to_string() + &String::from_utf8_lossy(&output.stderr);
    Some((output.status.code().unwrap_or(-1), said))
}

#[test]
fn a_cut_asked_again_is_not_refused() {
    let Some((code, said)) = recounted(S5) else { return };
    assert!(
        said.contains("answer.not_minutes: 0 of 6 answers; runs without minutes: 0 of 4"),
        "{said}"
    );
    assert!(said.contains("answer.cut_retried: 2"), "{said}");
    assert_eq!(code, 0, "{said}");
}

#[test]
fn an_answer_refused_still_fails_the_replay() {
    let log = S5.replace("answer 2: done_reason=length", "answer 2: done_reason=stop");
    let Some((code, said)) = recounted(&log) else { return };
    assert!(said.contains("answer.not_minutes: 1 of 6 answers"), "{said}");
    assert!(said.contains("answer.cut_retried: 1"), "{said}");
    assert_eq!(code, 1, "{said}");
}

#[test]
fn a_run_without_minutes_fails_the_replay() {
    let log = S5.replace("run 4: rc=0", "run 4: rc=1");
    let Some((code, said)) = recounted(&log) else { return };
    assert!(
        said.contains("answer.not_minutes: 1 of 6 answers; runs without minutes: 1 of 4"),
        "{said}"
    );
    assert_eq!(code, 1, "{said}");
}
