//! `scripts/e2e_on_github.py`, the manifest's `e2e` (ADR-0028): GitHub's run of this very commit is
//! judged, each reason to refuse it refuses, and what nstack audits is put where it reads it. Played in
//! a repository made for the test, a `gh` and a `headless.sh` of its own in the real ones' place.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

struct Repository {
    root: PathBuf,
    head: String,
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Answers `gh api … <path>`, for the project's repository alone: the runs, a run's earlier attempt, what
/// run 1 left (`artefacts.json`), and the folder `artefact` as the archive number 9, or the file `archive` as it is. `away`: nothing.
const GH: &str = r#"#!/bin/sh
here=$(dirname "$0")
for path; do :; done
echo "$*" >> "$here/asked"
[ ! -e "$here/away" ] || { echo "error connecting to https://api.github.com/x?sig=SECRET" >&2; exit 1; }
case "$path" in
  repos/NapkinStack/kitokey/actions/workflows/e2e.yml/runs*) cat "$here/runs.json" ;;
  repos/NapkinStack/kitokey/actions/runs/1/attempts/1) cat "$here/attempt.json" ;;
  repos/NapkinStack/kitokey/actions/runs/1/artifacts*) cat "$here/artefacts.json" ;;
  repos/NapkinStack/kitokey/actions/artifacts/9/zip)
    [ ! -e "$here/archive" ] || exec cat "$here/archive"
    cd "$here/artefact" && python3 -c 'import shutil; shutil.make_archive("../left", "zip")' && cat ../left.zip ;;
  *) echo "not asked for: $path" >&2; exit 1 ;;
esac
"#;

impl Repository {
    /// One commit, and GitHub's answer: one finished, green run of it, with all it leaves.
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!("kitokey-e2e-github-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut made = Self { root, head: String::new() };
        let script = include_str!("../scripts/e2e_on_github.py");
        made.write("modules/shell/scripts/e2e_on_github.py", script);
        made.write("modules/shell/scripts/headless.sh", "echo HEADLESS; exit 7\n");
        made.write(".gitignore", ".evidence/\nbin/\n");
        made.git(&["init", "-q"]);
        made.git(&["add", "."]);
        made.git(&["commit", "-q", "-m", "one"]);
        made.head = made.git(&["rev-parse", "HEAD"]);
        made.write("bin/gh", GH);
        std::fs::set_permissions(made.root.join("bin/gh"), std::fs::Permissions::from_mode(0o755)).unwrap();
        made.write("bin/artefact/e2e.txt", "  ok    the bar\ne2e: passed\n");
        made.write("bin/artefact/e2e/logs/00-kitokey.jsonl", "{}\n");
        made.write("bin/artefact/e2e/flaky.txt", "the bar\n");
        made.runs(&[made.run(1, "completed", "success")]);
        made.left(&[("e2e-1", 9, "2026-12-25T10:30:00Z")]);
        made
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@localhost",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .current_dir(&self.root)
            .output()
            .expect("git");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).trim().into()
    }

    fn run(&self, id: u32, status: &str, conclusion: &str) -> serde_json::Value {
        serde_json::json!({
            "id": id, "run_attempt": 1, "repository": { "full_name": "NapkinStack/kitokey" }, "head_sha": self.head, "path": ".github/workflows/e2e.yml",
            "status": status, "conclusion": conclusion, "created_at": format!("2026-12-25T10:00:0{id}Z"),
            "run_started_at": format!("2026-12-25T10:00:0{id}Z"),
            "html_url": format!("https://github.com/o/r/actions/runs/{id}"),
        })
    }

    fn runs(&self, runs: &[serde_json::Value]) {
        self.write("bin/runs.json", &serde_json::json!({ "workflow_runs": runs }).to_string());
    }

    /// What run 1 left: each one's name, number and date.
    fn left(&self, artefacts: &[(&str, u32, &str)]) {
        let each = |(name, id, at): &(&str, u32, &str)| serde_json::json!({ "name": name, "id": id, "created_at": at, "expired": false });
        let all: Vec<_> = artefacts.iter().map(each).collect();
        self.write("bin/artefacts.json", &serde_json::json!({ "artifacts": all }).to_string());
    }

    /// The manifest's command, with this variable more; its exit code and what it said.
    fn judged(&self, variable: Option<(&str, &str)>) -> (i32, String) {
        let path = format!("{}:{}", self.root.join("bin").display(), std::env::var("PATH").unwrap());
        let mut command = Command::new("python3");
        command
            .args(["-I", "scripts/e2e_on_github.py"])
            .current_dir(self.root.join("modules/shell"))
            .env("PATH", path)
            .env("GH_REPO", "someone/kitokey")
            .env("NSTACK_EVIDENCE", self.root.join("bin/evidence"));
        for unset in ["KITOKEY_E2E", "KITOKEY_E2E_ONLY", "GITHUB_ACTIONS"] {
            command.env_remove(unset);
        }
        let output = command.envs(variable).output().expect("python3, as the e2e needs it");
        let said = [output.stdout, output.stderr].concat();
        (output.status.code().unwrap(), String::from_utf8_lossy(&said).into())
    }

    /// Refused for this reason, the way to play it here said, and nothing played.
    fn refused(&self, why: &str) {
        let (code, said) = self.judged(None);
        assert_eq!(code, 1, "{why}: {said}");
        for wanted in [why, "e2e: FAILED", "KITOKEY_E2E=local"] {
            assert!(said.contains(wanted), "« {wanted} » missing: {said}");
        }
        assert!(!said.contains("HEADLESS"), "played in silence: {said}");
    }
}

#[test]
fn a_green_run_of_this_commit_passes_names_itself_and_leaves_its_evidence() {
    let one = Repository::new("green");
    let (code, said) = one.judged(None);
    assert_eq!(code, 0, "{said}");
    for wanted in ["https://github.com/o/r/actions/runs/1", "attempt 1", &one.head, "e2e: passed"] {
        assert!(said.contains(wanted), "« {wanted} » missing: {said}");
    }
    for left in [
        "modules/shell/.evidence/e2e.txt",
        "bin/evidence/logs/00-kitokey.jsonl",
        "bin/evidence/flaky.txt",
    ] {
        assert!(one.root.join(left).is_file(), "{left}");
    }
    let asked = std::fs::read_to_string(one.root.join("bin/asked")).unwrap();
    assert!(asked.contains(&format!("head_sha={}", one.head)), "{asked}");
}

#[test]
fn no_run_and_a_run_of_another_repository_commit_or_workflow_are_refused() {
    let one = Repository::new("other");
    one.runs(&[]);
    one.refused("no run of it");
    for (key, value) in [("head_sha", "0".repeat(40)), ("path", ".github/workflows/copr.yml".into())] {
        let mut run = one.run(1, "completed", "success");
        run[key] = value.into();
        one.runs(&[run]);
        one.refused("no run of it");
    }
    let mut run = one.run(1, "completed", "success");
    run["repository"]["full_name"] = "someone/kitokey".into();
    one.runs(&[run]);
    one.refused("no run of it");
    // Another label put on the pull request starts a run whose jobs are all skipped: it played nothing.
    one.runs(&[one.run(1, "completed", "skipped")]);
    one.refused("no run of it");
}

#[test]
fn a_run_not_finished_or_not_successful_is_refused() {
    let one = Repository::new("red");
    one.runs(&[one.run(1, "in_progress", "")]);
    one.refused("not finished: in_progress");
    for conclusion in ["failure", "cancelled", "timed_out", "neutral"] {
        one.runs(&[one.run(1, "completed", conclusion)]);
        one.refused(&format!("not successful: {conclusion}"));
    }
}

#[test]
fn the_last_run_counts_and_a_red_one_before_it_is_said() {
    let one = Repository::new("last");
    one.runs(&[one.run(1, "completed", "success"), one.run(2, "completed", "failure")]);
    one.refused("not successful: failure");
    let skipped = one.run(4, "completed", "skipped");
    one.runs(&[skipped, one.run(1, "completed", "success"), one.run(0, "completed", "failure")]);
    let (code, said) = one.judged(None);
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("runs/1, attempt 1, commit") && said.contains("failure before it: https://github.com/o/r/actions/runs/0"),
        "{said}"
    );
}

#[test]
fn an_older_run_played_again_since_is_the_last_one() {
    let one = Repository::new("again");
    for (status, conclusion) in [("completed", "failure"), ("in_progress", "")] {
        let mut again = one.run(1, status, conclusion);
        again["run_started_at"] = "2026-12-25T14:00:00Z".into();
        one.runs(&[one.run(2, "completed", "success"), again]);
        one.refused("the run is not");
    }
}

#[test]
fn a_red_first_attempt_is_said_and_only_what_the_last_one_left_is_read() {
    let one = Repository::new("attempts");
    one.write("bin/attempt.json", &one.run(1, "completed", "failure").to_string());
    let mut again = one.run(1, "completed", "success");
    again["run_attempt"] = 2.into();
    again["run_started_at"] = "2026-12-25T12:00:00Z".into();
    one.runs(&[again]);
    one.refused("its last attempt left no « e2e-1 »");
    one.left(&[
        ("e2e-1", 7, "2026-12-25T10:30:00Z"),
        ("e2e-1", 8, "2026-12-25T12:10:00Z"),
        ("e2e-1", 9, "2026-12-25T12:20:00Z"),
        ("shard-1-0", 6, "2026-12-25T12:30:00Z"),
    ]);
    let (code, said) = one.judged(None);
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("attempt 2, commit") && said.contains("failure before it: https://github.com/o/r/actions/runs/1, attempt 1"),
        "{said}"
    );
}

#[test]
fn github_away_is_a_refusal_never_a_run_here() {
    let one = Repository::new("away");
    one.write("bin/away", "");
    one.refused("error connecting to https://api.github.com/x?…");
    std::fs::remove_file(one.root.join("bin/away")).unwrap();
    one.write("bin/runs.json", "<html>");
    one.refused("GitHub's answer cannot be read");
}

#[test]
fn a_run_whose_text_or_logs_cannot_be_had_is_refused() {
    let one = Repository::new("artefact");
    one.write("bin/artefact/e2e.txt", "  ok    the bar\ne2e: passed\ne2e: FAILED\n");
    one.refused("its text does not end by « e2e: passed »");
    for text in ["e2e: passed\n", "  ok    the bar\n  FAIL  the page\ne2e: passed\n"] {
        one.write("bin/artefact/e2e.txt", text);
        one.refused("its text says a failure, or no check at all");
    }
    one.write("bin/artefact/e2e.txt", "  ok    the bar\ne2e: passed\n");
    std::fs::remove_dir_all(one.root.join("bin/artefact/e2e/logs")).unwrap();
    one.refused("no log");
    one.write("bin/archive", "<html>");
    one.refused("what the run left cannot be read: ");
    let expired = serde_json::json!({ "name": "e2e-1", "id": 9, "created_at": "2026-12-25T10:30:00Z", "expired": true });
    one.write("bin/artefacts.json", &serde_json::json!({ "artifacts": [expired] }).to_string());
    one.refused("left no « e2e-1 »");
    one.left(&[("shard-1-0", 9, "2026-12-25T10:30:00Z")]);
    one.refused("left no « e2e-1 »");
}

#[test]
fn a_change_not_committed_is_refused_since_github_never_saw_it() {
    let one = Repository::new("changed");
    one.write("modules/shell/scripts/headless.sh", "echo another\n");
    one.refused("not committed");
}

#[test]
fn played_here_when_asked_and_only_then() {
    let one = Repository::new("here");
    // GitHub's own « Module checks » runs this command too, on a runner with no GNOME: headless.sh says so.
    for asked in [("KITOKEY_E2E", "local"), ("KITOKEY_E2E_ONLY", "bar"), ("GITHUB_ACTIONS", "true")] {
        let (code, said) = one.judged(Some(asked));
        assert_eq!((code, said.contains("HEADLESS")), (7, true), "{asked:?}: {said}");
    }
    assert!(!one.root.join("bin/asked").exists(), "GitHub was asked");
    let (code, said) = one.judged(Some(("KITOKEY_E2E", "locale")));
    assert_eq!((code, said.contains("HEADLESS")), (1, false), "{said}");
    assert!(said.contains("« locale »"), "{said}");
}
