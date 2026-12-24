//! `--names` (D253): who is called what, read in the meeting, each name proposed with the line that holds it.
//! Invented meetings, and models played on this machine: no online service, no key of anyone.

mod common;

use std::{fs, path::Path, process::Output, sync::mpsc::Receiver};

use common::{ONLINE, answering, answering_natively, logged, ollama_showing, program, provider, providing};
use serde_json::{Value, json};

/// Each line's track, voice, start and words. The voices, as the request numbers them: V1 `local/1`, V2 `remote/1`,
/// V3 `remote/2`.
const MEETING: [(&str, Option<&str>, f64, &str); 6] = [
    ("local", Some("1"), 1.0, "Bonjour Claire, tu nous entends ?"),
    ("remote", Some("1"), 4.25, "Oui, bonjour à tous."),
    ("remote", Some("2"), 7.5, "Ici Jean-Pierre, je vous rejoins."),
    ("local", Some("1"), 10.0, "Merci Claire. Jean-Pierre, le budget ?"),
    ("remote", None, 14.0, "Hugo ne viendra pas."),
    ("remote", Some("2"), 18.0, "Il est de quarante euros."),
];

fn meeting(lines: &[(&str, Option<&str>, f64, &str)]) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let mut text = json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m", "language": "fr", "context": null })
        .to_string();
    for (track, voice, start, said) in lines {
        let speaker = if *track == "local" { "me" } else { "others" };
        let line = json!({ "type": "segment", "speaker": speaker, "track": track, "voice": voice, "start": start, "end": start + 2.0, "text": said });
        text.push_str(&format!("\n{line}"));
    }
    fs::write(folder.path().join("transcript.jsonl"), text + "\n").unwrap();
    folder
}

fn asking(folder: &Path, address: &str) -> std::process::Command {
    let mut command = program();
    command
        .arg("--names")
        .arg(folder)
        .args(["--provider", address, "--model", "a-model"])
        .env_remove("KITOKEY_PROVIDER_KEY");
    command
}

fn run(folder: &Path, address: &str) -> Output {
    asking(folder, address).output().unwrap()
}

/// The output's lines, read as JSON.
fn lines(output: &Output) -> Vec<Value> {
    let out = String::from_utf8_lossy(&output.stdout);
    out.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}

/// The voices of `proposed`, the last line of a run that ends well.
fn proposed(output: &Output) -> Value {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let last = lines(output).pop().unwrap();
    assert_eq!(last["event"], "proposed", "{last}");
    last["voices"].clone()
}

/// How a run that fails ends: its code, one sentence, and nothing proposed.
fn failed(output: &Output) -> (String, Vec<Value>) {
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.starts_with("kitokey-summary: ") && err.trim().lines().count() == 1, "{err}");
    let mut said = lines(output);
    let last = said.pop().unwrap();
    assert_eq!(last["event"], "failed", "{last}");
    assert!(said.iter().all(|line| line["event"] != "proposed"), "{said:?}");
    (last["code"].as_str().unwrap().to_string(), said)
}

fn naming(names: Value) -> String {
    json!({ "names": names }).to_string()
}

/// What a meeting's names are when the model answers these.
fn named(folder: &Path, names: Value) -> Value {
    let (address, _received) = provider("200 OK", answering(&naming(names), "stop"));
    proposed(&run(folder, &address))
}

fn sent(received: &Receiver<(String, String)>) -> Vec<Value> {
    received.try_iter().map(|(_, body)| serde_json::from_str(&body).unwrap()).collect()
}

fn asked(body: &Value) -> &str {
    body["messages"][0]["content"].as_str().unwrap()
}

#[test]
fn each_voice_gets_at_most_one_name_with_the_line_it_was_read_in_and_the_folder_nothing() {
    let folder = meeting(&MEETING);
    let answer = naming(json!([
        { "line": 1, "name": "Claire", "voice": "V2" },
        { "line": 3, "name": "Jean-Pierre", "voice": "V3" },
        { "line": 4, "name": "Jean-Pierre", "voice": "V2" },
    ]));
    let (address, received) = provider("200 OK", answering(&answer, "stop"));
    let output = run(folder.path(), &address);
    // `local/1` is named by nothing, and absent.
    assert_eq!(
        proposed(&output),
        json!({
            "remote/1": { "name": "Claire", "line": { "speaker": "me", "start": 1.0 } },
            "remote/2": { "name": "Jean-Pierre", "line": { "speaker": "others", "start": 7.5 } },
        })
    );
    let bodies = sent(&received);
    assert_eq!(bodies.len(), 1);
    let said = lines(&output);
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(
        said[0],
        json!({ "event": "sending", "host": "local", "model": "a-model", "characters": asked(&bodies[0]).chars().count() })
    );
    let files: Vec<_> = fs::read_dir(folder.path()).unwrap().map(|file| file.unwrap().file_name()).collect();
    assert_eq!(files, ["transcript.jsonl"]);
}

#[test]
fn the_model_is_sent_each_line_numbered_with_its_voice_and_the_form_of_its_answer() {
    let folder = meeting(&MEETING);
    let (address, received) = provider("200 OK", answering(&naming(json!([])), "stop"));
    assert_eq!(proposed(&run(folder.path(), &address)), json!({}));
    let body = sent(&received).remove(0);
    assert!(
        asked(&body).ends_with(
            "\n1. V1: Bonjour Claire, tu nous entends ?\n2. V2: Oui, bonjour à tous.\n3. V3: Ici Jean-Pierre, je vous rejoins.\n\
             4. V1: Merci Claire. Jean-Pierre, le budget ?\n5. ?: Hugo ne viendra pas.\n6. V3: Il est de quarante euros.\n"
        ),
        "{}",
        asked(&body)
    );
    assert!(asked(&body).contains("V1, V2, V3"), "{}", asked(&body));
    let form = &body["response_format"]["json_schema"]["schema"]["properties"]["names"];
    assert_eq!(form["maxItems"], 3, "{form}");
    assert_eq!(form["items"]["properties"]["voice"]["enum"], json!(["V1", "V2", "V3"]), "{form}");
    assert_eq!(form["items"]["required"], json!(["line", "name", "voice"]), "{form}");
}

#[test]
fn a_proposal_its_line_does_not_prove_is_dropped_and_the_others_are_kept() {
    let folder = meeting(&MEETING);
    let kept = json!({ "line": 3, "name": "Jean-Pierre", "voice": "V3" });
    for dropped in [
        json!({ "line": 2, "name": "Claire", "voice": "V2" }),
        json!({ "line": 0, "name": "Claire", "voice": "V2" }),
        json!({ "line": 7, "name": "Claire", "voice": "V2" }),
        json!({ "line": -1, "name": "Claire", "voice": "V2" }),
        json!({ "line": 1.5, "name": "Claire", "voice": "V2" }),
        json!({ "line": "1", "name": "Claire", "voice": "V2" }),
        json!({ "line": 1, "name": "Claire", "voice": "V4" }),
        json!({ "line": 1, "name": "Claire", "voice": "V0" }),
        json!({ "line": 1, "name": "Claire", "voice": "remote/1" }),
        json!({ "line": 1, "name": "claire", "voice": "V2" }),
        json!({ "line": 1, "name": "Clair", "voice": "V2" }),
        json!({ "line": 1, "name": "laire", "voice": "V2" }),
        json!({ "line": 3, "name": "Jean", "voice": "V2" }),
        json!({ "line": 3, "name": "Pierre", "voice": "V2" }),
        json!({ "line": 1, "name": "", "voice": "V2" }),
        json!({ "line": 1, "name": " ", "voice": "V2" }),
        json!({ "line": 1, "name": "?", "voice": "V2" }),
        json!({ "line": 1, "name": null, "voice": "V2" }),
        json!({ "line": 1, "voice": "V2" }),
        json!({ "name": "Claire", "voice": "V2" }),
        json!({ "line": 1, "name": "Claire" }),
        json!("Claire"),
        json!(null),
    ] {
        assert_eq!(
            named(folder.path(), json!([dropped, kept])),
            json!({ "remote/2": { "name": "Jean-Pierre", "line": { "speaker": "others", "start": 7.5 } } }),
            "{dropped}"
        );
    }
}

#[test]
fn a_dropped_proposal_leaves_its_voice_to_the_next_one() {
    let folder = meeting(&MEETING);
    let names = json!([{ "line": 2, "name": "Claire", "voice": "V2" }, { "line": 4, "name": " Claire ", "voice": "V2" }]);
    assert_eq!(
        named(folder.path(), names),
        json!({ "remote/1": { "name": "Claire", "line": { "speaker": "me", "start": 10.0 } } })
    );
}

#[test]
fn a_name_is_a_whole_word_of_its_line_wherever_it_stands() {
    for (said, name, held) in [
        ("Claire", "Claire", true),
        ("L'idée d'Anne.", "Anne", true),
        ("Claire's here", "Claire", true),
        ("Annette, puis Anne", "Anne", true),
        ("Merci Claire-", "Claire", true),
        ("Merci Jean-Pierre", "Jean", false),
        ("Merci Jean-Pierre", "Pierre", false),
        ("Annette", "Anne", false),
        ("Marianne", "anne", false),
        ("Zoé2", "Zoé", false),
        ("谢谢 小明", "小明", true),
    ] {
        let folder = meeting(&[("local", Some("1"), 0.0, said)]);
        let voices = named(folder.path(), json!([{ "line": 1, "name": name, "voice": "V1" }]));
        assert_eq!(voices.get("local/1").is_some(), held, "{name} in {said}");
    }
    // As speakers.json takes it: 60 characters at most.
    for (long, held) in [(60, true), (61, false)] {
        let name = "É".repeat(long);
        let folder = meeting(&[("local", Some("1"), 0.0, &name)]);
        let voices = named(folder.path(), json!([{ "line": 1, "name": name, "voice": "V1" }]));
        assert_eq!(voices.get("local/1").is_some(), held, "{long}");
    }
}

#[test]
fn a_voice_the_person_named_itself_or_by_its_side_is_not_asked_about() {
    let everyone = json!([
        { "line": 1, "name": "Claire", "voice": "V1" },
        { "line": 1, "name": "Claire", "voice": "V2" },
        { "line": 3, "name": "Jean-Pierre", "voice": "V3" },
    ]);
    for (speakers, asked_about, left) in [
        (
            json!({ "voices": { "remote/1": "Claire" } }),
            json!(["V1", "V3"]),
            vec!["local/1", "remote/2"],
        ),
        (json!({ "others": "L'équipe" }), json!(["V1"]), vec!["local/1"]),
        (json!({ "me": "Sarah" }), json!(["V2", "V3"]), vec!["remote/1", "remote/2"]),
        // What the contract refuses reads as absent.
        (
            json!({ "me": " " }),
            json!(["V1", "V2", "V3"]),
            vec!["local/1", "remote/1", "remote/2"],
        ),
    ] {
        let folder = meeting(&MEETING);
        fs::write(folder.path().join("speakers.json"), speakers.to_string()).unwrap();
        let (address, received) = provider("200 OK", answering(&naming(everyone.clone()), "stop"));
        let voices = proposed(&run(folder.path(), &address));
        assert_eq!(voices.as_object().unwrap().keys().collect::<Vec<_>>(), left, "{speakers}");
        let body = sent(&received).remove(0);
        let form = &body["response_format"]["json_schema"]["schema"]["properties"]["names"];
        assert_eq!(form["items"]["properties"]["voice"]["enum"], asked_about, "{speakers}");
        // No name of the person's goes to the model.
        assert!(
            !asked(&body).contains("Sarah") && !asked(&body).contains("L'équipe"),
            "{}",
            asked(&body)
        );
    }
}

#[test]
fn with_no_voice_to_ask_about_nothing_is_sent_and_no_name_is_proposed() {
    let untold = MEETING.map(|(track, _, start, said)| (track, None, start, said));
    let odd = [
        ("elsewhere", Some("1"), 0.0, "Ici Claire."),
        ("remote", Some(""), 3.0, "Ici Hugo."),
        ("remote", Some("1\n2"), 6.0, "Ici Léa."),
        ("local", Some("1\r2"), 9.0, "Ici Zoé."),
    ];
    let both = r#"{"me":"Sarah","others":"L'équipe"}"#;
    for (folder, speakers) in [(meeting(&untold), "{}"), (meeting(&odd), "{}"), (meeting(&MEETING), both)] {
        fs::write(folder.path().join("speakers.json"), speakers).unwrap();
        let (address, received) = provider("200 OK", answering(&naming(json!([])), "stop"));
        let output = run(folder.path(), &address);
        assert_eq!(proposed(&output), json!({}));
        assert_eq!(lines(&output).len(), 1);
        assert_eq!(received.try_iter().count(), 0);
    }
    // No speech at all is said as for minutes.
    let output = run(meeting(&[]).path(), "http://127.0.0.1:9/v1");
    assert_eq!(failed(&output), ("transcript.no_speech".into(), vec![]));
}

/// `voices/v1`'s own examples: what the voices step writes, never a form made here.
const TOLD: &str = include_str!("../../../contracts/voices/v1/examples/told.json");
const NUMBER_KEPT: &str = include_str!("../../../contracts/voices/v1/examples/number-kept.json");

/// The meeting `TOLD` was made on, as a transcript is written: no voice told in it, its `complete` line's `made`.
/// `changed` alters its lines: the header, `me` at 1.0, `others` at 0.0, 3.4, 9.1 and 12.0 — the last not in `TOLD` —, `complete`.
fn told_apart(voices: &str, changed: impl Fn(&mut Vec<Value>)) -> tempfile::TempDir {
    let folder = meeting(&[
        ("local", None, 1.0, "Bonjour Claire."),
        ("remote", None, 0.0, "Bonjour à tous."),
        ("remote", None, 3.4, "Ici Hugo."),
        ("remote", None, 9.1, "Le budget est voté."),
        ("remote", None, 12.0, "À demain."),
    ]);
    let path = folder.path().join("transcript.jsonl");
    let text = fs::read_to_string(&path).unwrap();
    let mut lines: Vec<Value> = text.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let made = serde_json::from_str::<Value>(TOLD).unwrap()["aligned_on"].clone();
    lines.push(json!({ "type": "complete", "duration": 14.0, "made": made }));
    changed(&mut lines);
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(path, text).unwrap();
    fs::write(folder.path().join("voices.json"), voices).unwrap();
    folder
}

/// The transcript's lines as the model is sent them; none, when nothing is sent.
fn lines_sent(folder: &Path) -> Option<String> {
    let (address, received) = provider("200 OK", answering(&naming(json!([])), "stop"));
    assert_eq!(proposed(&run(folder, &address)), json!({}));
    let body = sent(&received).pop()?;
    Some(asked(&body).rsplit_once("Transcript:\n").unwrap().1.to_string())
}

#[test]
fn the_voices_the_step_told_in_voices_json_are_asked_about() {
    let folder = told_apart(TOLD, |_| ());
    let answer = json!([
        { "line": 2, "name": "Claire", "voice": "V1" },
        { "line": 3, "name": "Hugo", "voice": "V2" },
    ]);
    let hugo = json!({ "name": "Hugo", "line": { "speaker": "others", "start": 3.4 } });
    assert_eq!(
        named(folder.path(), answer.clone()),
        json!({ "remote/1": { "name": "Claire", "line": { "speaker": "me", "start": 1.0 } }, "remote/2": hugo })
    );
    assert_eq!(
        lines_sent(folder.path()).unwrap(),
        "1. V1: Bonjour à tous.\n2. ?: Bonjour Claire.\n3. V2: Ici Hugo.\n4. V1: Le budget est voté.\n5. ?: À demain.\n"
    );
    // A voice told there and named by the person is not asked about.
    fs::write(folder.path().join("speakers.json"), r#"{"voices":{"remote/1":"Claire"}}"#).unwrap();
    assert_eq!(named(folder.path(), answer), json!({ "remote/2": hugo }));
}

#[test]
fn a_person_s_word_comes_before_voices_json_which_comes_before_the_transcript_s_own_voice() {
    let given = "2026-12-15T11:00:00+01:00";
    let folder = told_apart(TOLD, |lines| {
        // `others` at 0.0 given a person's label, at 3.4 said not known; at 9.1 and 12.0 a voice of the producer's.
        lines[2]["voice"] = json!("#a");
        lines[2]["given"] = json!(given);
        lines[3]["given"] = json!(given);
        lines[4]["voice"] = json!("7");
        lines[5]["voice"] = json!("7");
    });
    let answer = json!([{ "line": 2, "name": "Claire", "voice": "V1" }, { "line": 3, "name": "Hugo", "voice": "V2" }, { "line": 3, "name": "Hugo", "voice": "V3" }]);
    assert_eq!(
        lines_sent(folder.path()).unwrap(),
        "1. V1: Bonjour à tous.\n2. ?: Bonjour Claire.\n3. ?: Ici Hugo.\n4. V2: Le budget est voté.\n5. V3: À demain.\n"
    );
    let voices = named(folder.path(), answer);
    assert_eq!(
        voices.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["remote/#a", "remote/1", "remote/7"]
    );
}

#[test]
fn a_label_the_producer_never_writes_leaves_the_line_the_voice_it_had() {
    for label in ["", "0", "01", "1a", "#1"] {
        let mut voices: Value = serde_json::from_str(TOLD).unwrap();
        voices["told"] = json!([{ "track": "remote", "start": 12.0, "voice": label }]);
        let folder = told_apart(&voices.to_string(), |lines| lines[5]["voice"] = json!("7"));
        assert!(
            lines_sent(folder.path()).unwrap().ends_with("5. V1: À demain.\n"),
            "« {label} » took the line's voice"
        );
    }
}

#[test]
fn a_voices_json_not_of_this_transcript_or_not_one_tells_no_voice() {
    let without_made = told_apart(TOLD, |lines| {
        lines.last_mut().unwrap().as_object_mut().unwrap().remove("made");
    });
    let not_complete = told_apart(TOLD, |lines| {
        lines.pop();
    });
    let made_again = told_apart(TOLD, |lines| lines.last_mut().unwrap()["made"] = json!("2026-12-15T10:42:08+01:00"));
    let changed = |change: &dyn Fn(&mut Value)| {
        let mut voices: Value = serde_json::from_str(TOLD).unwrap();
        change(&mut voices);
        told_apart(&voices.to_string(), |_| ())
    };
    let folders = [
        ("no made", without_made),
        ("not complete", not_complete),
        ("made again", made_again),
        ("no made on either side", {
            let folder = changed(&|voices| voices["aligned_on"] = Value::Null);
            let path = folder.path().join("transcript.jsonl");
            let text = fs::read_to_string(&path).unwrap().replace("\"made\"", "\"other\"");
            fs::write(path, text).unwrap();
            folder
        }),
        ("the number alone", told_apart(NUMBER_KEPT, |_| ())),
        ("not JSON", told_apart("{", |_| ())),
        ("another contract", changed(&|voices| voices["contract"] = json!("voices/v2"))),
        (
            "the microphone's track",
            changed(&|voices| {
                voices["told"] = json!([
                    { "track": "local", "start": 0.0, "voice": "1" },
                    { "track": "local", "start": 1.0, "voice": "1" },
                ]);
            }),
        ),
        (
            "a start of no line of others",
            changed(&|voices| {
                voices["told"] = json!([
                    { "track": "remote", "start": 1.0, "voice": "1" },
                    { "track": "remote", "start": 12.01, "voice": "1" },
                ]);
            }),
        ),
        (
            "no label of a producer's",
            changed(&|voices| {
                voices["told"] = json!([
                    { "track": "remote", "start": 0.0, "voice": "#1" },
                    { "track": "remote", "start": 3.4, "voice": "01" },
                    { "track": "remote", "start": 9.1, "voice": "" },
                    { "track": "remote", "start": 12.0, "voice": "1a" },
                ]);
            }),
        ),
    ];
    for (which, folder) in folders {
        assert_eq!(lines_sent(folder.path()), None, "{which}");
    }
}

#[test]
fn a_provider_elsewhere_is_refused_before_the_meeting_is_read() {
    for address in [
        "https://api.example.com/v1",
        "http://192.0.2.1:11434/v1",
        "http://localhost.example.com/v1",
    ] {
        // Not even a transcript to read: the address is what is refused.
        let nothing = tempfile::tempdir().unwrap();
        for key in [None, Some("a-key-for-the-test")] {
            let mut command = asking(nothing.path(), address);
            if let Some(key) = key {
                command.env("KITOKEY_PROVIDER_KEY", key);
            }
            assert_eq!(failed(&command.output().unwrap()), ("settings.invalid".into(), vec![]), "{address}");
        }
    }
}

/// The same against a service that counts what it receives, under a name of the internet's.
#[cfg(target_os = "linux")]
#[test]
fn a_service_elsewhere_receives_nothing() {
    let folder = meeting(&MEETING);
    let (address, received) = provider("200 OK", answering(&naming(json!([])), "stop"));
    let address = address.replace("127.0.0.1", "names.example.com");
    let hosts = tempfile::tempdir().unwrap();
    let mut command = common::program_reaching("unshare", "names.example.com", hosts.path());
    command
        .arg("--names")
        .arg(folder.path())
        .args(["--provider", &address, "--model", "a-model"])
        .env("KITOKEY_LOG_DIR", hosts.path().join("logs"))
        .env_remove("KITOKEY_PROVIDER_KEY");
    let output = common::ran(command.output().unwrap());
    assert_eq!(failed(&output), ("settings.invalid".into(), vec![]));
    assert_eq!(received.try_iter().count(), 0);
}

#[test]
fn a_model_ollama_computes_online_is_refused_before_anything_is_said_to_be_sent() {
    let folder = meeting(&MEETING);
    let (address, received) = ollama_showing(("200 OK", ONLINE), vec![("200 OK", answering_natively("{}", "stop"))]);
    assert_eq!(failed(&run(folder.path(), &address)), ("settings.invalid".into(), vec![]));
    let bodies: Vec<String> = received.try_iter().map(|(_, body)| body).collect();
    assert_eq!(bodies, ["", r#"{"model":"a-model"}"#]);
}

#[test]
fn an_answer_not_in_the_form_asked_is_asked_again_once_then_a_failure_and_never_no_name() {
    let good = naming(json!([{ "line": 1, "name": "Claire", "voice": "V2" }]));
    for bad in ["Claire est V2.", "[]", "{}", r#"{"names": {}}"#, r#"{"names": null}"#] {
        let folder = meeting(&MEETING);
        let (address, received) = providing(vec![("200 OK", answering(bad, "stop")), ("200 OK", answering(&good, "stop"))]);
        assert!(proposed(&run(folder.path(), &address)).get("remote/1").is_some(), "{bad}");
        assert_eq!(received.try_iter().count(), 2, "{bad}");

        let (address, received) = provider("200 OK", answering(bad, "stop"));
        let (code, said) = failed(&run(folder.path(), &address));
        assert_eq!((code.as_str(), said.len()), ("provider.failed", 1), "{bad}");
        assert_eq!(received.try_iter().count(), 2, "{bad}");
    }
    let (address, received) = provider("200 OK", answering(&good, "length"));
    assert_eq!(failed(&run(meeting(&MEETING).path(), &address)).0, "answer.cut_short");
    assert_eq!(received.try_iter().count(), 2);
}

#[test]
fn a_thought_before_the_answer_is_left_out() {
    let answer = format!(
        "<think>V2, sans doute.</think>\n{}",
        naming(json!([{ "line": 1, "name": "Claire", "voice": "V2" }]))
    );
    let (address, _received) = provider("200 OK", answering(&answer, "stop"));
    assert!(proposed(&run(meeting(&MEETING).path(), &address)).get("remote/1").is_some());
}

#[test]
fn a_long_meeting_is_asked_in_parts_each_about_its_own_voices_and_the_first_name_is_kept() {
    let mut long: Vec<_> = (0..60)
        .map(|n| ("local", Some("1"), f64::from(n) * 60.0, "Bonjour Claire."))
        .collect();
    long[59] = ("remote", Some("1"), 3540.0, "Ici Hugo, pas Claire.");
    let folder = meeting(&long);
    let first = naming(json!([{ "line": 2, "name": "Claire", "voice": "V1" }, { "line": 1, "name": "Claire", "voice": "V2" }]));
    let second = naming(json!([{ "line": 1, "name": "Claire", "voice": "V1" }, { "line": 30, "name": "Hugo", "voice": "V2" }]));
    let (address, received) = providing(vec![("200 OK", answering(&first, "stop")), ("200 OK", answering(&second, "stop"))]);
    let output = run(folder.path(), &address);
    let voices = proposed(&output);
    let bodies = sent(&received);
    assert_eq!(bodies.len(), 2);
    let about = |body: &Value| {
        body["response_format"]["json_schema"]["schema"]["properties"]["names"]["items"]["properties"]["voice"]["enum"].clone()
    };
    assert_eq!((about(&bodies[0]), about(&bodies[1])), (json!(["V1"]), json!(["V1", "V2"])));
    // Each part's lines are numbered from one, and a name's line is the meeting's.
    assert!(asked(&bodies[1]).contains("\n1. V1: Bonjour Claire.\n"), "{}", asked(&bodies[1]));
    assert_eq!(
        voices,
        json!({
            "local/1": { "name": "Claire", "line": { "speaker": "me", "start": 60.0 } },
            "remote/1": { "name": "Hugo", "line": { "speaker": "others", "start": 3540.0 } },
        })
    );
    let characters: usize = bodies.iter().map(|body| asked(body).chars().count()).sum();
    assert_eq!(lines(&output)[0]["characters"], characters);
}

#[test]
fn the_log_counts_the_names_and_never_says_one_nor_a_line() {
    let folder = meeting(&MEETING);
    let logs = tempfile::tempdir().unwrap();
    let answer = naming(json!([{ "line": 1, "name": "Claire", "voice": "V2" }, { "line": 2, "name": "Zébulon", "voice": "V3" }]));
    let (address, _received) = provider("200 OK", answering(&answer, "stop"));
    let output = asking(folder.path(), &address)
        .env("KITOKEY_LOG_DIR", logs.path())
        .env("KITOKEY_LOG", "trace")
        .output()
        .unwrap();
    proposed(&output);
    let log = logged(logs.path());
    let last = log.last().unwrap();
    assert_eq!(
        (&last["message"], &last["voices"], &last["proposed"]),
        (&json!("summary.proposed"), &json!(3), &json!(1))
    );
    let text = format!("{log:?}");
    for said in [
        "Claire",
        "Zébulon",
        "Jean-Pierre",
        "Bonjour",
        "budget",
        "remote/1",
        &*folder.path().to_string_lossy(),
    ] {
        assert!(!text.contains(said), "the log holds {said:?}: {text}");
    }
}

#[test]
fn a_key_is_sent_to_the_engine_and_never_proposed() {
    let folder = meeting(&[("remote", Some("1"), 0.0, "Ici a-key-for-the-test.")]);
    let answer = naming(json!([{ "line": 1, "name": "a-key-for-the-test", "voice": "V1" }]));
    let (address, received) = provider("200 OK", answering(&answer, "stop"));
    let output = asking(folder.path(), &address)
        .env("KITOKEY_PROVIDER_KEY", "a-key-for-the-test")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("a-key-for-the-test"));
    let heads: Vec<String> = received.try_iter().map(|(head, _)| head).collect();
    assert!(heads.len() == 1 && heads[0].contains("Bearer a-key-for-the-test"), "{heads:?}");
}

#[test]
fn arguments_in_either_order_and_none_other() {
    let folder = meeting(&MEETING);
    let (address, _received) = provider("200 OK", answering(&naming(json!([])), "stop"));
    let at = folder.path().to_str().unwrap();
    let ran = |args: &[&str]| program().args(args).env_remove("KITOKEY_PROVIDER_KEY").output().unwrap();
    assert_eq!(proposed(&ran(&["--names", at, "--model", "m", "--provider", &address])), json!({}));
    for wrong in [
        vec!["--names", at, "--provider", &address],
        vec!["--names", "--provider", &address, "--model", "m"],
        vec!["--names", at, "--provider", &address, "--model", "m", "--structure", "general"],
        vec!["--names", at, "--provider", &address, "--model", "m", "--format", "f.json"],
    ] {
        let output = ran(&wrong);
        assert!(!output.status.success() && output.stdout.is_empty(), "{wrong:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("--names <session-folder>"),
            "{wrong:?}"
        );
    }
}
