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

use common::{answering, logged, program, providing, reading};
use kitokey_summary::{Segment, divided, shape, smaller, structure};
use serde_json::{Value, json};

/// A meeting of four lines whose last one ends at `end`, in seconds.
fn session(end: f64, language: Option<&str>) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let header =
        json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": language, "context": null });
    let mut lines = vec![header];
    for (speaker, start, end, text) in [
        ("me", 0.0, 4.0, "Hugo réserve la salle."),
        ("others", 10.0, (end - 21.0).max(14.0), "Le budget est de 40 euros."),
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

/// Halves are not enough from an hour on: each is again as long as a meeting that was cut or left tasks out. No request
/// holds 30 minutes, whatever the meeting's length, and every part's tasks are written, in the meeting's order.
#[test]
fn a_two_hour_meeting_is_asked_in_parts_none_as_long_as_a_long_meeting_and_keeps_every_task() {
    let folder = tempfile::tempdir().unwrap();
    let mut text = format!(
        "{}\n",
        json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
    );
    // A line each five minutes, two hours: 24 lines, five parts of 24 minutes, each line where it starts.
    for n in 0..24 {
        let start = f64::from(n) * 300.0;
        let line = json!({ "type": "segment", "speaker": "me", "start": start, "end": start + 300.0, "text": format!("Tâche {n}.") });
        text.push_str(&format!("{line}\n"));
    }
    fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
    let part = |n: usize| {
        minutes(
            &format!("Partie {n}."),
            &format!("- Tâche {} [{:02}:00]", n * 5, n * 25),
            &format!("- Point {n} [{:02}:00]", n * 25),
        )
    };
    let join = |name: &str| json!({ "title": name, "summary": format!("Résumé {name}.") }).to_string();
    let mut answers: Vec<String> = (0..5).map(part).collect();
    answers.extend(["a", "b", "c", "La réunion"].map(join));
    let (address, received) = providing(whole(answers));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let requests = sent(&received);
    let parts: Vec<&str> = requests.iter().map(asked).filter(|asked| asked.contains("Transcript:")).collect();
    let mut heard = Vec::new();
    for part in &parts {
        let lines: Vec<usize> = (0..24).filter(|n| part.contains(&format!("me: Tâche {n}.\n"))).collect();
        assert!(lines.len() * 5 < 30, "a request holds {} minutes", lines.len() * 5);
        heard.extend(lines);
    }
    assert_eq!(heard, (0..24).collect::<Vec<_>>(), "each line is asked once, in order");
    assert_eq!(requests.len(), parts.len() * 2 - 1, "one joining for each two summaries");
    // Joined two by two, neighbours alone, the last joining's words written.
    let last = asked(requests.last().unwrap());
    assert!(last.contains("First summary:\nRésumé c.\n\nSecond summary:\nPartie 4."), "{last}");
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.contains("title: \"La réunion\"\n") && written.contains("\n\nRésumé La réunion.\n\n"),
        "{written}"
    );
    let at: Vec<_> = (0..5)
        .map(|n| written.find(&format!("- Tâche {} [", n * 5)).expect("a task is lost"))
        .collect();
    assert!(at.is_sorted(), "{written}");
    assert!((0..5).all(|n| written.contains(&format!("- Point {n} ["))), "{written}");
}

/// Of three parts, the one left alone is joined last,
/// and a time a joining made up, where the structure checks its summary's, is taken out and counted each time.
#[test]
fn an_hour_is_asked_in_three_parts_and_a_made_up_time_of_any_joining_is_counted() {
    let folder = session(LONG, Some("fr"));
    let path = folder.path().join("transcript.jsonl");
    let mut text = fs::read_to_string(&path).unwrap();
    for (start, end) in [(1810.0, 2700.0), (2700.0, 3610.0)] {
        let line = json!({ "type": "segment", "speaker": "me", "start": start, "end": end, "text": "Et après." });
        text.push_str(&format!("{line}\n"));
    }
    fs::write(&path, text).unwrap();
    let third = minutes("La fin.", "- Écrire la suite [45:00]", "- Fini [45:00]");
    let join = |name: &str| json!({ "title": name, "summary": format!("- Résumé {name} [75:55]") }).to_string();
    let (address, received) = providing(whole(vec![first(), second(), third, join("un"), join("deux")]));
    let logs = tempfile::tempdir().unwrap();
    let output = command(folder.path(), &address, &["--structure", "general"])
        .env("KITOKEY_LOG_DIR", logs.path())
        .env_remove("KITOKEY_LOG")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let requests = sent(&received);
    assert_eq!(requests.len(), 5);
    assert!(
        asked(&requests[4]).contains("First summary:\n- Résumé un\n\nSecond summary:\nLa fin.\n"),
        "{}",
        asked(&requests[4])
    );
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    let at: Vec<_> = ["Réserver la salle", "Appeler l'assureur", "Écrire la suite"]
        .map(|task| written.find(task).unwrap())
        .into();
    assert!(at.is_sorted() && !written.contains("75:55"), "{written}");
    let removed: Vec<Value> = logged(logs.path()).into_iter().filter(|line| line["level"] == "WARN").collect();
    assert!(removed.len() == 1 && removed[0]["removed"] == 2, "{removed:?}");
}

/// The fewest parts that keep each under 30 minutes, whatever the length: each line is asked once, in order.
#[test]
fn a_meeting_is_asked_in_the_fewest_parts_under_half_an_hour() {
    for (seconds, expected) in [(1799, 1), (1800, 2), (3600, 3), (7200, 5)] {
        let folder = tempfile::tempdir().unwrap();
        let mut text = format!(
            "{}\n",
            json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
        );
        let lines = (seconds + 5) / 6;
        for n in 0..lines {
            let line =
                json!({ "type": "segment", "speaker": "me", "start": n * 6, "end": (n * 6 + 6).min(seconds), "text": format!("L{n}.") });
            text.push_str(&format!("{line}\n"));
        }
        fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
        let mut answers = vec![minutes("La suite.", "- Avancer", "- On avance"); expected];
        answers.extend(vec![joined(); expected - 1]);
        let (address, received) = providing(whole(answers));
        let output = run(folder.path(), &address, &[]);
        assert!(output.status.success(), "{seconds} s: {}", String::from_utf8_lossy(&output.stderr));
        let requests = sent(&received);
        assert_eq!(requests.len(), expected * 2 - 1, "{seconds} s");
        let heard: Vec<String> = requests[..expected]
            .iter()
            .flat_map(|request| asked(request).lines())
            .filter_map(|line| line.split_once(" me: L"))
            .map(|(_, said)| said.into())
            .collect();
        assert_eq!(heard, (0..lines).map(|n| format!("{n}.")).collect::<Vec<_>>(), "{seconds} s");
    }
}

/// A recording left on: what is said decides, a silence cuts nothing more. Talk of a line every 12 s, then lines alone.
#[test]
fn a_silence_adds_no_part() {
    for (talk, alone, requests) in [
        (20, vec![120], 1),
        (55, vec![90], 3),
        (20, vec![120, 240, 360, 480], 1),
        (0, (0..32).map(|n| n * 15).collect(), 3),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let mut text = format!(
            "{}\n",
            json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
        );
        let said = (0..talk * 5)
            .map(|n| (f64::from(n) * 12.0, 12.0))
            .chain(alone.iter().map(|&at| (f64::from(at) * 60.0, 3.0)));
        for (start, long) in said {
            let line = json!({ "type": "segment", "speaker": "me", "start": start, "end": start + long, "text": "On avance." });
            text.push_str(&format!("{line}\n"));
        }
        fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
        let part = minutes("La suite.", "- Avancer", "- On avance");
        let answers = if requests == 1 {
            vec![part]
        } else {
            vec![part.clone(), part, joined()]
        };
        let (address, received) = providing(whole(answers));
        let output = run(folder.path(), &address, &[]);
        assert!(
            output.status.success(),
            "{talk} min, then {alone:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(sent(&received).len(), requests, "{talk} min, then {alone:?}");
    }
}

/// Both sides heard at once for 20 minutes are 20 minutes, not 40; and a word said during the other's line ends
/// before it: what is left of that line is no silence.
#[test]
fn two_sides_at_once_are_counted_once() {
    // When the other side starts and ends within each line of 12 seconds.
    for (from, to) in [(0, 12), (1, 2)] {
        let folder = tempfile::tempdir().unwrap();
        let mut text = format!(
            "{}\n",
            json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
        );
        for n in 0..100 {
            for (speaker, start, end) in [("me", 0, 12), ("others", from, to)] {
                let line =
                    json!({ "type": "segment", "speaker": speaker, "start": n * 12 + start, "end": n * 12 + end, "text": "On avance." });
                text.push_str(&format!("{line}\n"));
            }
        }
        fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
        let (address, received) = providing(whole(vec![minutes("La suite.", "- Avancer", "- On avance")]));
        let output = run(folder.path(), &address, &[]);
        assert!(
            output.status.success(),
            "the other side from {from} to {to} s: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(sent(&received).len(), 1, "the other side from {from} to {to} s");
    }
}

/// A joining in between fails as the last one does: nothing written, the minutes that were there kept.
#[test]
fn a_failure_of_a_joining_in_between_writes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let mut text = format!(
        "{}\n",
        json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
    );
    for n in 0..8 {
        let start = f64::from(n) * 600.0;
        let line = json!({ "type": "segment", "speaker": "me", "start": start, "end": start + 600.0, "text": "On avance." });
        text.push_str(&format!("{line}\n"));
    }
    fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
    fs::write(folder.path().join("minutes.md"), "before").unwrap();
    let part = minutes("La suite.", "- Avancer", "- On avance");
    let mut answers = whole(vec![part.clone(), part.clone(), part]);
    answers.push(("500 Internal Server Error", "oops".into()));
    let (address, received) = providing(answers);
    assert_eq!(code(&run(folder.path(), &address, &[])), "provider.down");
    assert_eq!(sent(&received).len(), 4);
    assert_eq!(fs::read_to_string(folder.path().join("minutes.md")).unwrap(), "before");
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
        // D276's second criterion: what an ordinary meeting is asked did not change, its actions no list of tasks.
        assert!(
            asked.contains("In the actions, one action a line, a bullet each.") && !asked.contains("a list of \"tasks\""),
            "{asked}"
        );
        let schema = &requests[0]["response_format"]["json_schema"]["schema"];
        let named = more.get(1).map(|name| structure(name).unwrap());
        assert_eq!(*schema, serde_json::from_str::<Value>(&shape(named)).unwrap(), "{end} {more:?}");
    }
}

/// A half is judged by its own lines: a time of the other half, which the whole meeting holds, is taken out of either;
/// those taken out are counted together.
#[test]
fn a_time_of_the_other_half_is_taken_out_of_each_and_both_are_counted() {
    let folder = session(LONG, Some("fr"));
    let one = minutes("La salle.", "- Réserver la salle — Hugo [29:40]", "- 40 euros [00:10]");
    let two = minutes("L'assureur.", "- Appeler l'assureur — Léa [29:40]", "- On se revoit lundi [00:10]");
    let (address, _received) = providing(whole(vec![one, two, joined()]));
    let logs = tempfile::tempdir().unwrap();
    let output = command(folder.path(), &address, &[])
        .env("KITOKEY_LOG_DIR", logs.path())
        .env_remove("KITOKEY_LOG")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.ends_with(
            "- Réserver la salle — Hugo\n- Appeler l'assureur — Léa [29:40]\n\n## Points clés\n\n- 40 euros [00:10]\n- On se revoit lundi\n"
        ),
        "{written}"
    );
    let removed: Vec<Value> = logged(logs.path()).into_iter().filter(|line| line["level"] == "WARN").collect();
    assert_eq!(removed.len(), 1, "{removed:?}");
    assert_eq!(removed[0]["message"], "summary.times_removed");
    assert_eq!(removed[0]["removed"], 2);
}

/// A model that thinks aloud before the joining's answer: its thought is no part of it.
#[test]
fn a_thought_before_the_joining_s_answer_is_left_out() {
    let folder = session(LONG, Some("fr"));
    let thought = format!("<think>\nDeux résumés {{à joindre}}.\n</think>\n\n{}", joined());
    let (address, received) = providing(whole(vec![first(), second(), thought]));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(sent(&received).len(), 3);
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.contains("title: \"Salle et assureur\"\n") && !written.contains("joindre"),
        "{written}"
    );
}

/// A long meeting of one line has no second half: asked once.
#[test]
fn a_long_meeting_of_one_line_is_asked_once() {
    let folder = session(LONG, Some("fr"));
    let transcript = folder.path().join("transcript.jsonl");
    let header = fs::read_to_string(&transcript).unwrap().lines().next().unwrap().to_string();
    let line = json!({ "type": "segment", "speaker": "me", "start": 0.0, "end": LONG, "text": "Hugo réserve la salle." });
    fs::write(&transcript, format!("{header}\n{line}\n")).unwrap();
    let (address, received) = providing(whole(vec![minutes(
        "La salle.",
        "- Réserver la salle — Hugo [00:00]",
        "- La salle [00:00]",
    )]));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(sent(&received).len(), 1);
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

/// Nothing a half says is left out: a decision in one line without a time stays, and so does the sentence that says a
/// half has nothing, which no fixed words tell from it. Said the same by both, it is written once.
#[test]
fn every_line_of_both_halves_is_kept_even_without_a_time() {
    let one = "- Réserver la salle — Hugo [00:00]";
    let second_with = |actions| minutes("Suite.", actions, "- Lundi [29:50]");
    for (halves, expected) in [
        (
            [first(), second_with("Léa appelle l'assureur.")],
            format!("{one}\n\nLéa appelle l'assureur."),
        ),
        (
            [first(), second_with("- Appeler l'assureur — Léa")],
            format!("{one}\n- Appeler l'assureur — Léa"),
        ),
        (
            [second_with("Hugo réserve la salle."), second()],
            "Hugo réserve la salle.\n\n- Appeler l'assureur — Léa [29:40]".to_string(),
        ),
        ([first(), second_with("Aucune tâche.")], format!("{one}\n\nAucune tâche.")),
        (
            [second_with("Aucune tâche."), second_with("Aucune tâche.")],
            "Aucune tâche.".to_string(),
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

/// D276: nor is it asked in parts when its answer is cut, however much the meeting holds: the cut is said.
#[cfg(target_os = "linux")]
#[test]
fn an_online_service_s_cut_answer_is_not_asked_again_in_parts() {
    let folder = dense(37.0, 150);
    let mut command = common::program_reaching("unshare", "api.example.com", folder.path());
    let (address, received) = providing(vec![("200 OK", answering(common::MINUTES, "length"))]);
    let output = command
        .arg(folder.path())
        .args(["--provider", &address.replace("127.0.0.1", "api.example.com")])
        .args(["--model", "qwen3:8b"])
        .env("KITOKEY_PROVIDER_KEY", "a-key-for-the-test")
        .env("KITOKEY_LOG_DIR", folder.path().join("logs"))
        .output()
        .unwrap();
    assert_eq!(code(&common::ran(output)), "answer.cut_short");
    assert_eq!(sent(&received).len(), 1);
}

/// A task as a part's answer lists it, each thing under its key.
fn task([about, task, who, when, time]: [&str; 5]) -> Value {
    json!({ "about": about, "task": task, "who": who, "when": when, "time": time })
}

/// A part's answer with these tasks.
fn part_with(tasks: &[[&str; 5]]) -> String {
    json!({
        "title": "Une partie",
        "summary": { "title": "Résumé", "content": "Une partie." },
        "actions": { "title": "Actions", "tasks": tasks.iter().copied().map(task).collect::<Vec<_>>() },
        "key_points": { "title": "Points clés", "content": "- 40 euros" },
    })
    .to_string()
}

/// D276: a subject the meeting comes back to is written once, its tasks together, whichever part they come from.
#[test]
fn the_tasks_of_one_subject_are_written_together_over_the_whole_meeting() {
    let folder = session(LONG, Some("fr"));
    let answers = [
        part_with(&[
            ["La salle", "Réserver la salle", "Hugo", "", "[00:00]"],
            ["Budget", "- Tenir le budget\n", "Léa", "avant jeudi", "00:10"],
        ]),
        part_with(&[
            ["L'assurance", "Appeler l'assureur", "Léa", "", "[00:00]"],
            ["la salle", "Payer la salle", "Léa", "", "[29:40]"],
        ]),
        joined(),
    ];
    let (address, received) = providing(whole(answers.to_vec()));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let requests = sent(&received);
    let schema = &requests[0]["response_format"]["json_schema"]["schema"]["properties"]["actions"];
    assert_eq!(schema["required"], json!(["title", "tasks"]), "{schema}");
    // Each key is asked for; who, by when and the time may be empty: nobody is made up to fill one.
    let (said, maybe) = (json!({ "type": "string", "minLength": 1 }), json!({ "type": "string" }));
    assert_eq!(
        schema["properties"]["tasks"]["items"],
        json!({
            "type": "object",
            "properties": { "about": said, "task": said, "who": maybe, "when": maybe, "time": maybe },
            "required": ["about", "task", "who", "when", "time"],
            "additionalProperties": false,
        })
    );
    assert!(
        asked(&requests[0]).contains("The actions are a list of \"tasks\"") && !asked(&requests[0]).contains("a bullet each."),
        "{}",
        asked(&requests[0])
    );
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    // The insurer's time is the first part's: taken out of the second's, as before.
    assert!(
        written.contains(
            "## Actions\n\n- Réserver la salle — Hugo [00:00]\n- Payer la salle — Léa [29:40]\n\
             - Tenir le budget — Léa — avant jeudi [00:10]\n- L'assurance — Appeler l'assureur — Léa\n\n## Points clés"
        ),
        "{written}"
    );
}

/// A meeting of `lines` lines over `minutes`, each of some 200 bytes, one task a line: « Tâche n ».
fn dense(minutes: f64, lines: usize) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let mut text = format!(
        "{}\n",
        json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
    );
    let long = minutes * 60.0 / lines as f64;
    for n in 0..lines {
        let said = format!("Tâche {n}. {}", "à faire ".repeat(20));
        let start = n as f64 * long;
        let line = json!({ "type": "segment", "speaker": "me", "start": start, "end": start + long, "text": said });
        text.push_str(&format!("{line}\n"));
    }
    fs::write(folder.path().join("transcript.jsonl"), text).unwrap();
    folder
}

/// The lines of [`dense`] a request holds, and how many bytes its transcript takes there.
fn held(asked: &str) -> (Vec<usize>, usize) {
    let from = asked.find("Transcript:\n").expect("a transcript") + "Transcript:\n".len();
    let said = asked[from..].lines().filter(|line| line.contains(" me: Tâche "));
    let number = |line: &str| line.split("Tâche ").nth(1).unwrap().split('.').next().unwrap().parse().unwrap();
    let lines: Vec<&str> = said.collect();
    (
        lines.iter().map(|line| number(line)).collect(),
        lines.iter().map(|line| line.len() + 1).sum(),
    )
}

/// A provider that reads what it is asked, as an engine does: of a part, one task for each line it holds, all about one
/// thing; of a joining, one summary. An answer to a transcript longer than `most` bytes is cut at its limit.
fn engine(most: usize) -> (String, Receiver<(String, String)>) {
    reading(move |body| {
        let body: Value = serde_json::from_str(body).unwrap();
        let asked = asked(&body);
        if !asked.contains("Transcript:\n") {
            return ("200 OK", answering(&joined(), "stop"));
        }
        let (lines, bytes) = held(asked);
        let tasks: Vec<String> = lines.iter().map(|n| format!("Faire {n}.")).collect();
        let actions = if asked.contains("The actions are a list of \"tasks\"") {
            let tasks: Vec<Value> = tasks.iter().map(|said| task(["", said, "", "", ""])).collect();
            json!({ "title": "Actions", "tasks": tasks })
        } else {
            json!({ "title": "Actions", "content": format!("- {}", tasks.join("\n- ")) })
        };
        let part = json!({
            "title": "Une partie",
            "summary": { "title": "Résumé", "content": "Une partie." },
            "actions": actions,
            "key_points": { "title": "Points clés", "content": "- Le projet avance" },
        });
        ("200 OK", answering(&part.to_string(), if bytes > most { "length" } else { "stop" }))
    })
}

/// Each transcript [`engine`] was sent: its lines, its bytes.
fn transcripts(received: &Receiver<(String, String)>) -> Vec<(Vec<usize>, usize)> {
    let requests = sent(received);
    requests
        .iter()
        .map(asked)
        .filter(|asked| asked.contains("Transcript:\n"))
        .map(held)
        .collect()
}

/// Each task of [`dense`]'s `lines` lines, once and in order.
fn all_written(folder: &Path, lines: usize) {
    let written = fs::read_to_string(folder.join("minutes.md")).unwrap();
    let tasks: Vec<&str> = written.lines().filter(|line| line.starts_with("- Faire ")).collect();
    let expected: Vec<String> = (0..lines).map(|n| format!("- Faire {n}.")).collect();
    assert_eq!(tasks, expected);
}

/// What a part of a long meeting takes in its request, at most: half of what an answer may hold, at three bytes a token.
const PART: usize = 6144;

/// D276: whatever a long meeting holds, no answer has to say more than fits: each part is bounded by its text, not by its
/// time alone; each line is asked once, in order, and every part's tasks are written, those of one subject together.
#[test]
fn a_long_meeting_s_parts_hold_no_more_text_than_an_answer_can_and_no_task_is_lost() {
    for (minutes, lines) in [(37.0, 150), (37.0, 600), (31.0, 31), (180.0, 700)] {
        let folder = dense(minutes, lines);
        let (address, received) = engine(PART);
        let output = run(folder.path(), &address, &[]);
        assert!(
            output.status.success(),
            "{minutes} min, {lines} lines: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let heard = transcripts(&received);
        assert!(
            heard.iter().all(|(_, bytes)| *bytes <= PART),
            "{minutes} min, {lines} lines: {heard:?}"
        );
        let asked: Vec<usize> = heard.iter().flat_map(|(lines, _)| lines.clone()).collect();
        assert_eq!(asked, (0..lines).collect::<Vec<_>>(), "each line is asked once, in order");
        all_written(folder.path(), lines);
    }
}

/// D276: a meeting under half an hour is asked at once, as before; its answer cut, it is asked in parts, not the same
/// again. A part cut is asked in smaller ones, down to a quarter: no line is left out.
#[test]
fn a_cut_answer_s_lines_are_asked_again_in_smaller_parts() {
    for (minutes, lines, most, first) in [(20.0, 100, PART, 100), (37.0, 150, PART / 2, 30), (20.0, 100, PART / 4, 100)] {
        let folder = dense(minutes, lines);
        let (address, received) = engine(most);
        let output = run(folder.path(), &address, &[]);
        assert!(output.status.success(), "{most}: {}", String::from_utf8_lossy(&output.stderr));
        let heard = transcripts(&received);
        assert_eq!(heard[0].0.len(), first, "the first request: {:?}", heard[0]);
        let whole: Vec<usize> = heard
            .iter()
            .filter(|(_, bytes)| *bytes <= most)
            .flat_map(|(lines, _)| lines.clone())
            .collect();
        assert_eq!(
            whole,
            (0..lines).collect::<Vec<_>>(),
            "each line is in one answer that was whole, in order"
        );
        let cut: Vec<_> = heard.iter().filter(|(_, bytes)| *bytes > most).collect();
        assert!(
            (1..cut.len()).all(|n| !cut[..n].contains(&cut[n])),
            "a cut request is sent again as it was"
        );
        all_written(folder.path(), lines);
    }
}

/// D276: a model that never ends is not asked for ever: the smallest part is asked once more, then the cut is said and
/// the minutes that were there are kept.
#[test]
fn an_answer_cut_however_small_its_part_is_ends_in_the_failure_said() {
    let folder = dense(37.0, 150);
    fs::write(folder.path().join("minutes.md"), "before").unwrap();
    let (address, received) = engine(0);
    let output = run(folder.path(), &address, &[]);
    assert_eq!(code(&output), "answer.cut_short");
    let bytes: Vec<usize> = transcripts(&received).iter().map(|(_, bytes)| *bytes).collect();
    assert_eq!(bytes.len(), 4, "{bytes:?}");
    assert!(
        bytes[0] <= PART && bytes[1] <= PART / 2 && bytes[2] <= PART / 4 && bytes[3] == bytes[2],
        "{bytes:?}"
    );
    assert_eq!(fs::read_to_string(folder.path().join("minutes.md")).unwrap(), "before");
}

/// Said the same by two parts, a task is written once, as each other section's content is.
#[test]
fn a_line_two_parts_say_the_same_is_written_once() {
    let folder = session(LONG, Some("fr"));
    let part = |task: &str| part_with(&[["Salle", "Réserver la salle", "", "", ""], ["Salle", task, "", "", ""]]);
    let (address, _) = providing(whole(vec![part("Payer"), part("Ranger"), joined()]));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.contains("## Actions\n\n- Réserver la salle\n- Salle — Payer\n- Salle — Ranger\n\n"),
        "{written}"
    );
}

/// Lines that take these many bytes each in a request, their time and their speaker counted.
fn taking(bytes: &[usize]) -> Vec<Segment> {
    let line = |bytes: &usize| Segment {
        speaker: "me".into(),
        start: 0.0,
        end: 1.0,
        text: "a".repeat(bytes - "[00:00] me: \n".len()),
        voice: None,
        given: false,
    };
    bytes.iter().map(line).collect()
}

fn lines_of(parts: &[&[Segment]]) -> Vec<usize> {
    parts.iter().map(|part| part.len()).collect()
}

/// D276, on each side of the bound: a part holds [`PART`] bytes, not one more; a line longer than that is a part alone.
#[test]
fn a_part_is_full_at_its_bound_and_not_one_byte_past_it() {
    for (bytes, parts) in [
        (vec![PART - 100, 100], vec![2]),
        (vec![PART - 100, 101], vec![1, 1]),
        (vec![100, PART + 1, 100], vec![1, 1, 1]),
    ] {
        assert_eq!(lines_of(&divided(&taking(&bytes))), parts, "{bytes:?}");
    }
}

/// D276, on each side of each bound: what a cut part is asked again in; nothing smaller from a quarter, of one line
/// alone, or where the sections are not joined: it is asked once more then.
#[test]
fn a_cut_part_is_asked_in_smaller_ones_down_to_a_quarter() {
    let again = |bytes: &[usize], named: Option<&str>| {
        let part = taking(bytes);
        smaller(&part, named.map(|named| structure(named).unwrap())).map(|parts| lines_of(&parts))
    };
    let (half, quarter) = (PART / 2, PART / 4);
    for named in [None, Some("general")] {
        assert_eq!(again(&[half, half, 100], named), Some(vec![2, 1]), "past the bound: of the bound");
        assert_eq!(again(&[half, half], named), Some(vec![1, 1]), "at the bound: of its half");
        assert_eq!(
            again(&[quarter, quarter, 100], named),
            Some(vec![2, 1]),
            "past the half: of the half"
        );
        assert_eq!(again(&[quarter, quarter], named), Some(vec![1, 1]), "at the half: of its quarter");
        assert_eq!(
            again(&[quarter - 100, 101], named),
            Some(vec![1, 1]),
            "past the quarter: of the quarter"
        );
        assert_eq!(again(&[quarter - 100, 100], named), None, "at the quarter");
        assert_eq!(again(&[PART + 1], named), None, "one line alone");
    }
    assert_eq!(again(&[half, half, 100], Some("stand_up")), None, "not joined");
}

/// D276: the subjects are kept from one joining to the next: a meeting of four parts groups them as one of two does.
#[test]
fn the_tasks_of_one_subject_are_together_however_many_joinings_it_takes() {
    let folder = dense(37.0, 120);
    let mut turn = 0;
    let (address, received) = reading(move |body| {
        let body: Value = serde_json::from_str(body).unwrap();
        if !asked(&body).contains("Transcript:\n") {
            return ("200 OK", answering(&joined(), "stop"));
        }
        turn += 1;
        let part = json!({
            "title": "Une partie",
            "summary": { "title": "Résumé", "content": format!("La partie {turn}.") },
            "actions": { "title": "Actions", "tasks": [
                task(["Salle", &format!("Salle {turn}"), "", "", ""]),
                task(["Budget", &format!("Budget {turn}"), "", "", ""]),
            ] },
            "key_points": { "title": "Points clés", "content": "- 40 euros" },
        });
        ("200 OK", answering(&part.to_string(), "stop"))
    });
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let parts = transcripts(&received).len();
    assert!(parts > 2, "{parts} parts: no joining of joinings");
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    let tasks: Vec<&str> = written
        .lines()
        .filter(|line| line.starts_with("- Salle ") || line.starts_with("- Budget "))
        .collect();
    let expected: Vec<String> = ["Salle", "Budget"]
        .iter()
        .flat_map(|subject| (1..=parts).map(move |turn| format!("- {subject} {turn}")))
        .collect();
    assert_eq!(tasks, expected);
}

/// D276: a model that puts the person where the subject goes loses nobody. The words are those a Qwen3-4B wrote of the
/// first part of the bench's invented meeting on 2026-12-26: 74 tasks were written without who does them.
#[test]
fn a_person_said_in_the_subject_s_place_is_written_with_the_task() {
    let folder = session(LONG, Some("fr"));
    let first = part_with(&[
        ["Hugo", "valide le devis du projet Lumen dès que possible [00:10]", "", "", ""],
        ["Léa", "corrige les notes de version d'ici vendredi", "Léa", "", "00:10"],
    ]);
    let second = part_with(&[["Samir", "valide le budget du trimestre d'ici vendredi (29:40)", "", "", ""]]);
    let (address, _) = providing(whole(vec![first, second, joined()]));
    let output = run(folder.path(), &address, &[]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
    assert!(
        written.contains(
            "## Actions\n\n- Hugo — valide le devis du projet Lumen dès que possible [00:10]\n\
             - corrige les notes de version d'ici vendredi — Léa [00:10]\n\
             - Samir — valide le budget du trimestre d'ici vendredi [29:40]\n\n"
        ),
        "{written}"
    );
}

/// D276: what a task holds is written, whichever key holds it, and nothing is made up for a key left empty or out.
#[test]
fn nothing_a_task_holds_is_left_out_whichever_key_holds_it() {
    for (said, line) in [
        (
            task(["Salle", "Payer", "Hugo", "jeudi", "[00:10]"]),
            "- Salle — Payer — Hugo — jeudi [00:10]",
        ),
        (task(["la Salle", "Payer la salle.", "", "", ""]), "- Payer la salle."),
        // The same words may mean another thing in the task: who does it and by when are written.
        (
            task(["Léa", "Appeler Léa jeudi", "Léa", "jeudi", ""]),
            "- Appeler Léa jeudi — Léa — jeudi",
        ),
        // Part of a word is not that word.
        (task(["Al", "Appeler Alba", "", "", ""]), "- Al — Appeler Alba"),
        (task(["art", "Un départ", "", "", ""]), "- art — Un départ"),
        // The one time, once, whichever key and brackets it comes in; never two.
        (task(["", "Payer [00:10].", "Hugo", "", "(00:10)"]), "- Payer — Hugo [00:10]"),
        (task(["", "Payer (00:10)", "Hugo", "", ""]), "- Payer — Hugo [00:10]"),
        (task(["", "Payer (la salle)", "", "", "[00:10, 29:40]"]), "- Payer (la salle)"),
        // Words in the time's place, marks that say nothing, keys left out.
        (task(["", "Payer", "—", "-", "avant jeudi"]), "- Payer — avant jeudi"),
        (json!({ "about": "Salle", "who": "Hugo" }), "- Salle — Hugo"),
        (json!({ "about": "Salle" }), "- Salle"),
        (json!({ "task": "Payer", "who": null, "time": 10 }), "- Payer"),
    ] {
        let folder = session(LONG, Some("fr"));
        let mut one: Value = serde_json::from_str(&part_with(&[["", "Ranger", "", "", ""]])).unwrap();
        let two = one.to_string();
        one["actions"]["tasks"] = json!([task(["", " - ", "", "", ""]), said]);
        let (address, _) = providing(whole(vec![one.to_string(), two, joined()]));
        let output = run(folder.path(), &address, &[]);
        assert!(output.status.success(), "{said}: {}", String::from_utf8_lossy(&output.stderr));
        let written = fs::read_to_string(folder.path().join("minutes.md")).unwrap();
        assert!(
            written.contains(&format!("## Actions\n\n{line}\n- Ranger\n\n")),
            "{said}: {written}"
        );
    }
}
