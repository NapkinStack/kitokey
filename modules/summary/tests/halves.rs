//! A long meeting's minutes (#1437): an engine is asked each half's, then one summary of the two; the tasks and the
//! points of both are kept. A shorter meeting, an online service and another structure are asked once, as before.
//! Against providers played on this machine: no online service, no key of anyone.

mod common;

use std::{
    fs,
    path::Path,
    process::{Output, Stdio},
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

use common::{answering, program, providing};
use serde_json::{Value, json};

/// A meeting of four lines whose last one ends at `end`, in seconds.
fn session(end: f64, language: Option<&str>) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let header =
        json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": language, "context": null });
    let mut lines = vec![header];
    for (speaker, start, end, text) in [
        ("me", 0.0, 4.0, "Hugo réserve la salle."),
        ("others", 10.0, 14.0, "Le budget est de 40 euros."),
        ("me", end - 20.0, end - 15.0, "Léa appelle l'assureur."),
        ("others", end - 10.0, end, "On se revoit lundi."),
    ] {
        lines.push(json!({ "type": "segment", "speaker": speaker, "start": start, "end": end, "text": text }));
    }
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
    folder
}

const LONG: f64 = 30.0 * 60.0;

fn command(folder: &Path, address: &str, more: &[&str]) -> std::process::Command {
    let mut command = program();
    command
        .arg(folder)
        .args(["--provider", address, "--model", "a-model"])
        .args(more)
        .env_remove("KITOKEY_PROVIDER_KEY");
    command
}

fn run(folder: &Path, address: &str, more: &[&str]) -> Output {
    command(folder, address, more).output().unwrap()
}

fn minutes(summary: &str, actions: &str, points: &str) -> String {
    json!({
        "title": "Une moitié",
        "summary": { "title": "Résumé", "content": summary },
        "actions": { "title": "Actions", "content": actions },
        "key_points": { "title": "Points clés", "content": points },
    })
    .to_string()
}

fn first() -> String {
    minutes("La salle et le budget.", "- Réserver la salle — Hugo [00:00]", "- 40 euros [00:10]")
}

fn second() -> String {
    minutes(
        "L'assureur et la suite.",
        "- Appeler l'assureur — Léa [29:40]",
        "- On se revoit lundi [29:50]",
    )
}

fn joined() -> String {
    json!({ "title": "Salle et assureur", "summary": "La réunion a réglé la salle, puis l'assureur." }).to_string()
}

fn whole(answers: Vec<String>) -> Vec<(&'static str, String)> {
    answers.iter().map(|answer| ("200 OK", answering(answer, "stop"))).collect()
}

/// The requests the provider was sent, each one's body.
fn sent(received: &Receiver<(String, String)>) -> Vec<Value> {
    received.try_iter().map(|(_, body)| serde_json::from_str(&body).unwrap()).collect()
}

fn asked(body: &Value) -> &str {
    body["messages"][0]["content"].as_str().unwrap()
}

fn code(output: &Output) -> String {
    assert!(!output.status.success());
    let out = String::from_utf8_lossy(&output.stdout);
    let last: Value = serde_json::from_str(out.lines().last().unwrap()).unwrap();
    last["code"].as_str().unwrap_or_default().to_string()
}

#[test]
fn a_long_meeting_is_asked_in_two_halves_then_one_summary_and_keeps_the_tasks_of_both() {
    let folder = session(LONG, Some("fr"));
    let (address, received) = providing(whole(vec![first(), second(), joined()]));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let requests = sent(&received);
    assert_eq!(requests.len(), 3);
    // Each half's own lines, at the meeting's own times.
    let (one, two, join) = (asked(&requests[0]), asked(&requests[1]), asked(&requests[2]));
    assert!(
        one.contains("[00:00] me: Hugo") && one.contains("[00:10] others: Le budget") && !one.contains("assureur"),
        "{one}"
    );
    assert!(
        two.contains("[29:40] me: Léa") && two.contains("[29:50] others: On se") && !two.contains("budget"),
        "{two}"
    );
    // The joining: the two summaries alone, in the meeting's language, in its own shape, bounded as any answer.
    assert!(
        join.starts_with("Here are two summaries of one meeting: the first of its beginning, the second of what followed."),
        "{join}"
    );
    assert!(
        join.contains("summary of the whole meeting, in French, for a person who was not there"),
        "{join}"
    );
    assert!(
        join.contains(
            "First summary:\nLa salle et le budget.\n\nSecond summary:\nL'assureur et la suite.\n\nRéponds en français, titres compris.\n"
        ),
        "{join}"
    );
    assert!(!join.contains("Réserver") && !join.contains("Transcript:"), "{join}");
    let schema = &requests[2]["response_format"]["json_schema"]["schema"];
    assert_eq!(schema["required"], json!(["title", "summary"]), "{schema}");
    assert_eq!(schema["properties"]["summary"]["type"], "string", "{schema}");
    assert_eq!(requests[2]["max_tokens"], 4096);
    // One file, as a meeting asked once gives: its title and summary the joining's, the rest both halves', in order.
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.contains("contract: minutes/v4\n") && written.contains("title: \"Salle et assureur\"\n"),
        "{written}"
    );
    let body = written.splitn(3, "---").nth(2).unwrap();
    assert_eq!(
        body,
        "\n\n## Résumé\n\nLa réunion a réglé la salle, puis l'assureur.\n\n\
         ## Actions\n\n- Réserver la salle — Hugo [00:00]\n- Appeler l'assureur — Léa [29:40]\n\n\
         ## Points clés\n\n- 40 euros [00:10]\n- On se revoit lundi [29:50]\n"
    );
    // Said once, before anything leaves: both halves' requests counted.
    let out = String::from_utf8_lossy(&output.stdout);
    let events: Vec<Value> = out.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(events.len(), 2, "{out}");
    assert_eq!(events[0]["event"], "sending");
    assert_eq!(events[0]["characters"], one.chars().count() + two.chars().count());
    assert_eq!(events[1]["event"], "written");
}

#[test]
fn a_shorter_meeting_and_another_structure_are_asked_once() {
    let one_to_one = json!({
        "title": "Point",
        "updates": { "title": "Travail", "content": "- La salle [00:00]" },
        "feedback": { "title": "Retours", "content": "- Aucun." },
        "actions": { "title": "Actions", "content": "- Aucune." },
    });
    for (end, answer, more) in [
        (LONG - 1.0, first(), &[][..]),
        (LONG, one_to_one.to_string(), &["--structure", "one_to_one"][..]),
    ] {
        let folder = session(end, Some("fr"));
        let (address, received) = providing(whole(vec![answer]));
        let output = run(folder.path(), &address, more);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let requests = sent(&received);
        assert_eq!(requests.len(), 1, "{end} {more:?}");
        let asked = asked(&requests[0]);
        assert!(asked.contains("Hugo réserve") && asked.contains("On se revoit"), "{asked}");
    }
}

#[test]
fn a_long_meeting_in_the_general_structure_is_asked_in_halves_and_written_in_it() {
    let folder = session(LONG, None);
    let (address, received) = providing(whole(vec![first(), second(), joined()]));
    let output = run(folder.path(), &address, &["--structure", "general"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let requests = sent(&received);
    assert_eq!(requests.len(), 3);
    // No language named by the header: the joining is asked in the meeting's.
    let join = asked(&requests[2]);
    assert!(
        join.contains("in the language the meeting is held in, for a person") && !join.contains("French"),
        "{join}"
    );
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.contains("contract: minutes/v5\n") && written.contains("Hugo [00:00]\n- Appeler"),
        "{written}"
    );
}

/// A half without a task says so: its sentence is left out beside the other half's tasks, kept when neither has one.
#[test]
fn a_half_with_nothing_to_say_does_not_deny_the_other_ones_tasks() {
    let none = |points| minutes("Rien.", "Aucune tâche.", points);
    let one = "- Réserver la salle — Hugo [00:00]";
    for (halves, expected) in [
        ([first(), none("- Lundi [29:50]")], one),
        ([none("- 40 euros [00:10]"), second()], "- Appeler l'assureur — Léa [29:40]"),
        ([none("- 40 euros [00:10]"), none("- Lundi [29:50]")], "Aucune tâche."),
        // Said as a bullet, it is no task either; two bullets without a time are.
        ([first(), minutes("Suite.", "- Aucune.", "- Lundi [29:50]")], one),
        (
            [first(), minutes("Suite.", "- Appeler\n- Écrire", "- Lundi [29:50]")],
            "- Réserver la salle — Hugo [00:00]\n- Appeler\n- Écrire",
        ),
        // A task written as a sentence, its time beside it, is one.
        (
            [first(), minutes("Suite.", "Léa appelle [29:40]", "- Lundi [29:50]")],
            "- Réserver la salle — Hugo [00:00]\n\nLéa appelle [29:40]",
        ),
    ] {
        let folder = session(LONG, Some("fr"));
        let (address, _received) = providing(whole(vec![halves[0].clone(), halves[1].clone(), joined()]));
        let output = run(folder.path(), &address, &[]);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
        assert!(
            written.contains(&format!("## Actions\n\n{expected}\n\n## Points clés")),
            "{expected}\n{written}"
        );
    }
}

/// Each of the three requests fails as the one request does: a cut answer or one that is not minutes asked once more,
/// any other failure said at once; nothing written, the minutes that were there kept.
#[test]
fn a_failure_of_any_of_the_three_requests_writes_nothing_and_says_its_cause() {
    let good = [first(), second(), joined()];
    for turn in 0..3 {
        for (bad, expected, requests) in [
            (("500 Internal Server Error", "oops".to_string()), "provider.down", turn + 1),
            (("200 OK", answering(&good[turn], "length")), "answer.cut_short", turn + 2),
            (("200 OK", answering("[]", "stop")), "answer.not_minutes", turn + 2),
        ] {
            let folder = session(LONG, Some("fr"));
            fs::write(folder.path().join("minutes.md"), "before").unwrap();
            let mut answers = whole(good[..turn].to_vec());
            answers.push(bad);
            let (address, received) = providing(answers);
            let output = run(folder.path(), &address, &[]);
            assert_eq!(code(&output), expected, "request {turn}");
            assert_eq!(sent(&received).len(), requests, "request {turn}, {expected}");
            assert_eq!(fs::read_to_string(folder.path().join("minutes.md")).unwrap(), "before");
            assert!(!folder.path().join("minutes.md.part").exists());
        }
    }
}

/// Asked once more, each of the three: a first answer refused loses nothing.
#[test]
fn each_of_the_three_requests_is_asked_once_more() {
    let folder = session(LONG, Some("fr"));
    let cut = |answer: String| ("200 OK", answering(&answer, "length"));
    let good = |answer: String| ("200 OK", answering(&answer, "stop"));
    let (address, received) = providing(vec![
        cut(first()),
        good(first()),
        good("[]".into()),
        good(second()),
        good(json!({ "title": "Sans résumé" }).to_string()),
        good(joined()),
    ]);
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(sent(&received).len(), 6);
}

/// Cancelled, the program is killed (`shell`'s « Cancel »): between two answers as before the first, nothing is left.
#[test]
fn stopped_at_any_of_the_three_requests_it_leaves_the_minutes_that_were_there() {
    let good = [first(), second(), joined()];
    for turn in 0..3 {
        let folder = session(LONG, Some("fr"));
        fs::write(folder.path().join("minutes.md"), "before").unwrap();
        let (address, received) = common::then_silent(whole(good[..turn].to_vec()));
        let mut child = command(folder.path(), &address, &[])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let until = Instant::now() + Duration::from_secs(30);
        for _ in 0..=turn {
            received
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .expect("the request came");
        }
        child.kill().unwrap();
        child.wait().unwrap();
        assert_eq!(
            fs::read_to_string(folder.path().join("minutes.md")).unwrap(),
            "before",
            "request {turn}"
        );
        assert!(!folder.path().join("minutes.md.part").exists());
    }
}

/// An online service, reached with a key, writes as long an answer as it needs: a long meeting is asked once.
#[cfg(target_os = "linux")]
#[test]
fn an_online_service_is_asked_a_long_meeting_once() {
    let folder = session(LONG, Some("fr"));
    let mut command = common::program_reaching("unshare", "api.example.com", folder.path());
    let (address, received) = providing(vec![("200 OK", answering(common::MINUTES, "stop"))]);
    let output = command
        .arg(folder.path())
        .args([
            "--provider",
            &address.replace("127.0.0.1", "api.example.com"),
            "--model",
            "qwen3:8b",
        ])
        .env("KITOKEY_PROVIDER_KEY", "a-key-for-the-test")
        .env("KITOKEY_LOG_DIR", folder.path().join("logs"))
        .output()
        .unwrap();
    let output = common::ran(output);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(sent(&received).len(), 1);
}
