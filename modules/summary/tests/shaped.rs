//! The minutes asked in their sections' shape (D141, #1221, ADR-0020): an engine — on this computer, or
//! asked with no key; never an online service — is sent the JSON schema of the meeting's sections — Ollama's `format` on its
//! own route, `response_format` on OpenAI's form, which llama.cpp's server reads — and its JSON is
//! written as the minutes it always was. An engine that ignores the schema and answers in sections is
//! still written; an answer that is neither is refused, asked once more, and nothing is written.
//! Against providers played on this machine: no online service, no key of anyone.

mod common;

use std::{fs, path::Path, process::Output};

use common::{MINUTES, answering, answering_natively, answering_natively_having_read, ollama, program, provider, providing};
use kitokey_summary::shape;
use serde_json::{Value, json};

const TRANSCRIPT: &str = concat!(
    r#"{"type": "header", "contract": "transcript/v1", "engine": "an-engine", "model": "a-model", "language": "fr", "context": null}"#,
    "\n",
    r#"{"type": "segment", "speaker": "others", "start": 0.0, "end": 3.2, "text": "On confirme la date du 3 juin ?"}"#,
    "\n",
);

fn session() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("transcript.jsonl"), TRANSCRIPT).unwrap();
    folder
}

fn run(folder: &Path, address: &str, key: Option<&str>, structure: Option<&str>) -> Output {
    run_model(folder, address, key, structure, "a-model")
}

fn run_model(folder: &Path, address: &str, key: Option<&str>, structure: Option<&str>, model: &str) -> Output {
    let mut command = program();
    command
        .arg(folder)
        .args(["--provider", address, "--model", model])
        .env_remove("KITOKEY_PROVIDER_KEY");
    if let Some(structure) = structure {
        command.args(["--structure", structure]);
    }
    if let Some(key) = key {
        command.env("KITOKEY_PROVIDER_KEY", key);
    }
    command.output().unwrap()
}

fn written(folder: &Path, output: &Output) -> String {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    fs::read_to_string(folder.join("minutes.md")).unwrap()
}

/// The body of the request the provider was sent, read as JSON.
fn body(sent: (String, String)) -> Value {
    serde_json::from_str(&sent.1).unwrap()
}

/// v4's minutes (`MINUTES`) as the JSON a schema asks for, under a title.
fn general() -> String {
    json!({
        "title": "Date du lancement",
        "summary": { "title": "Points forts", "content": "La date est fixée au 3 juin." },
        "actions": { "title": "Actions", "content": "- Aucune." },
        "key_points": { "title": "Points clés", "content": "- Le 3 juin." },
    })
    .to_string()
}

/// The schema asked for these sections: an object of the meeting's title and one object per section,
/// its title and its content, each required, nothing else.
fn holds_the_sections(schema: &Value, ids: &[&str]) {
    assert_eq!(schema["type"], "object", "{schema}");
    assert_eq!(schema["additionalProperties"], false, "{schema}");
    let mut required = vec!["title"];
    required.extend_from_slice(ids);
    assert_eq!(schema["required"], json!(required), "{schema}");
    let properties = schema["properties"].as_object().unwrap();
    assert_eq!(properties.keys().count(), ids.len() + 1, "{schema}");
    assert_eq!(schema["properties"]["title"]["type"], "string");
    for id in ids {
        let section = &schema["properties"][id];
        assert_eq!(section["type"], "object", "{id}");
        assert_eq!(section["required"], json!(["title", "content"]), "{id}");
        assert_eq!(section["additionalProperties"], false, "{id}");
        assert_eq!(section["properties"]["title"]["type"], "string", "{id}");
        assert_eq!(section["properties"]["content"]["minLength"], 1, "{id}");
    }
}

#[test]
fn an_ollama_is_asked_for_its_structures_sections_as_a_schema_and_its_json_is_written_as_the_minutes() {
    let folder = session();
    let answer = json!({
        "title": "Point du matin",
        "progress": { "title": "Avancement", "content": "- Léa a fini l'export." },
        "blockers": { "title": "Blocages", "content": "Aucun blocage n'a été signalé." },
        "actions": { "title": "Actions", "content": "- Relire le devis — Hugo — vendredi." },
    });
    let (address, received) = ollama(vec![("200 OK", answering_natively(&answer.to_string(), "stop"))]);
    let minutes = written(folder.path(), &run(folder.path(), &address, None, Some("stand_up")));
    let _version = received.recv().unwrap();
    let (head, sent) = received.recv().unwrap();
    assert!(head.starts_with("POST /api/chat "), "{head}");
    let sent: Value = serde_json::from_str(&sent).unwrap();
    holds_the_sections(&sent["format"], &["progress", "blockers", "actions"]);
    assert!(sent.get("response_format").is_none(), "{sent}");
    assert_eq!(sent["stream"], true, "{sent}");
    assert!(minutes.contains("title: \"Point du matin\"\n"), "{minutes}");
    assert!(
        minutes.ends_with(
            "## Avancement\n\n- Léa a fini l'export.\n\n## Blocages\n\nAucun blocage n'a été signalé.\n\n\
             ## Actions\n\n- Relire le devis — Hugo — vendredi.\n"
        ),
        "{minutes}"
    );
}

#[test]
fn a_server_of_openais_form_on_this_computer_is_asked_by_response_format() {
    // llama.cpp's server, or an Ollama that did not say what it is: OpenAI's form of the schema.
    let folder = session();
    let (address, received) = provider("200 OK", answering(&general(), "stop"));
    let minutes = written(folder.path(), &run(folder.path(), &address, None, None));
    let sent = body(received.recv().unwrap());
    let asked = &sent["response_format"];
    assert_eq!(asked["type"], "json_schema", "{sent}");
    assert_eq!(asked["json_schema"]["name"], "minutes", "{sent}");
    assert_eq!(asked["json_schema"]["strict"], true, "{sent}");
    holds_the_sections(&asked["json_schema"]["schema"], &["summary", "actions", "key_points"]);
    assert!(sent.get("format").is_none(), "{sent}");
    assert!(
        minutes.contains("title: \"Date du lancement\"\n") && minutes.ends_with(MINUTES),
        "{minutes}"
    );
}

#[test]
fn an_engine_that_ignores_the_schema_and_answers_in_sections_is_still_written() {
    for natively in [false, true] {
        let folder = session();
        let (address, received) = if natively {
            ollama(vec![("200 OK", answering_natively(MINUTES, "stop"))])
        } else {
            provider("200 OK", answering(MINUTES, "stop"))
        };
        let minutes = written(folder.path(), &run(folder.path(), &address, None, None));
        assert!(minutes.ends_with(MINUTES), "{minutes}");
        if natively {
            let _version = received.recv().unwrap();
        }
        let sent = body(received.recv().unwrap());
        assert!(sent.get("format").is_some() || sent.get("response_format").is_some(), "{sent}");
    }
}

#[test]
fn a_thought_left_before_the_json_is_not_read_as_the_minutes() {
    let folder = session();
    let thought = format!("<think>\nLe client veut une date.\n</think>\n\n{}", general());
    let (address, _received) = provider("200 OK", answering(&thought, "stop"));
    let minutes = written(folder.path(), &run(folder.path(), &address, None, None));
    assert!(minutes.ends_with(MINUTES) && !minutes.contains("think"), "{minutes}");
}

#[test]
fn a_json_answer_that_is_not_the_minutes_is_refused_asked_once_more_and_nothing_is_written() {
    let mut missing: Value = serde_json::from_str(&general()).unwrap();
    missing.as_object_mut().unwrap().remove("actions");
    let mut empty: Value = serde_json::from_str(&general()).unwrap();
    empty["actions"]["content"] = json!(" ");
    let mut untitled: Value = serde_json::from_str(&general()).unwrap();
    untitled.as_object_mut().unwrap().remove("title");
    let mut headed: Value = serde_json::from_str(&general()).unwrap();
    headed["summary"]["content"] = json!("La date.\n\n## Autre\n\nUne section de trop.");
    for (case, answer) in [
        ("a section missing", missing.to_string()),
        ("no title", untitled.to_string()),
        ("a section empty", empty.to_string()),
        ("a section holding a section", headed.to_string()),
        ("JSON cut", "{\"title\": \"Date".to_string()),
        ("an array", "[]".to_string()),
    ] {
        let folder = session();
        let (address, received) = providing(vec![("200 OK", answering(&answer, "stop"))]);
        let output = run(folder.path(), &address, None, None);
        let out = String::from_utf8_lossy(&output.stdout);
        assert!(
            !output.status.success() && out.contains(r#""code":"answer.not_minutes""#),
            "{case}: {out}"
        );
        // What is missing is said, not only that the answer is not minutes.
        let err = String::from_utf8_lossy(&output.stderr);
        assert!(
            case != "a section missing" || err.contains("its JSON holds no section actions"),
            "{err}"
        );
        assert!(case != "no title" || err.contains("its JSON holds no title"), "{err}");
        assert!(
            received.recv().is_ok() && received.recv().is_ok() && received.try_recv().is_err(),
            "{case}: asked twice"
        );
        assert!(!folder.path().join("minutes.md").exists(), "{case}: nothing written");
    }
}

/// The schema's keys as sent, in their order: the engine's grammar writes them in that order
/// (llama.cpp's json-schema-to-grammar, `_build_object_rule`), so the meeting's title comes first and
/// the sections in their structure's order — never sorted.
#[test]
fn the_schema_is_sent_title_first_then_the_sections_in_their_structures_order() {
    let folder = session();
    let (address, received) = ollama(vec![("200 OK", answering_natively(MINUTES, "stop"))]);
    let _ = run(folder.path(), &address, None, Some("stand_up"));
    let _version = received.recv().unwrap();
    // As it was written, its blanks aside: the order the engine reads. Said to be JSON.
    let (head, sent) = received.recv().unwrap();
    assert!(head.to_lowercase().contains("\r\ncontent-type: application/json\r\n"), "{head}");
    let sent: String = sent.split_whitespace().collect();
    let format = &sent[sent.find("\"format\":").expect("a format")..];
    let at = |key: &str| format.find(&format!("\"{key}\":{{")).unwrap_or_else(|| panic!("{key}: {format}"));
    assert!(
        at("title") < at("progress") && at("progress") < at("blockers") && at("blockers") < at("actions"),
        "{format}"
    );
}

/// What Qwen asks of Qwen3 in thinking mode (huggingface.co/Qwen/Qwen3-8B, Best Practices, read
/// 2026-12-04), `presence_penalty` against endless repetitions (D141, S5 at 040f6abc: 16 384 tokens
/// of one list repeated).
fn qwen_s(sampling: &Value) {
    assert_eq!(sampling["temperature"], json!(0.6), "{sampling}");
    assert_eq!(sampling["top_p"], json!(0.95), "{sampling}");
    assert_eq!(sampling["top_k"], json!(20), "{sampling}");
    assert_eq!(sampling["min_p"], json!(0), "{sampling}");
    assert_eq!(sampling["presence_penalty"], json!(1.5), "{sampling}");
}

fn none_of_qwen_s(sampling: &Value) {
    for setting in ["temperature", "top_p", "top_k", "min_p", "presence_penalty"] {
        assert!(sampling.get(setting).is_none(), "{setting}: {sampling}");
    }
}

#[test]
fn an_engine_asked_with_no_key_answers_in_4096_tokens_at_most_and_a_qwen3_alone_with_qwens_settings() {
    // Ollama's own route: in its options, the window sized to that answer.
    for (model, qwen) in [
        ("qwen3:8b", true),
        ("qwen3", true),
        ("qwen3.5:4b", false),
        ("qwen35:4b", false),
        ("qwen3.6:35b", false),
        ("a-model", false),
    ] {
        let folder = session();
        let (address, received) = ollama(vec![("200 OK", answering_natively(MINUTES, "stop"))]);
        written(folder.path(), &run_model(folder.path(), &address, None, None, model));
        let _version = received.recv().unwrap();
        let options = body(received.recv().unwrap())["options"].clone();
        assert_eq!(options["num_predict"], 4096, "{model}: {options}");
        // The window sized to that answer: below the 16 384 tokens a free answer is given room for.
        assert!(options["num_ctx"].as_u64().unwrap() < 16_384, "{model}: {options}");
        if qwen { qwen_s(&options) } else { none_of_qwen_s(&options) }
    }
    // OpenAI's form: at the body's root.
    for (model, qwen) in [
        ("Qwen3-8B-Q4_K_M.gguf", true),
        ("Qwen3.gguf", true),
        // A Qwen3 taught by a later one is a Qwen3.
        ("Qwen3-4B-Qwen3.6-plus-Reasoning-Distilled.Q4_K_M.gguf", true),
        ("Qwen3.5-4B-Q4_K_M.gguf", false),
        ("Qwen3.8-27B-Q4_K_M.gguf", false),
        ("a-model", false),
    ] {
        let folder = session();
        let (address, received) = provider("200 OK", answering(MINUTES, "stop"));
        written(folder.path(), &run_model(folder.path(), &address, None, None, model));
        let sent = body(received.recv().unwrap());
        assert_eq!(sent["max_tokens"], 4096, "{model}: {sent}");
        assert_eq!(sent["stream"], true, "{model}: {sent}");
        if qwen { qwen_s(&sent) } else { none_of_qwen_s(&sent) }
    }
}

#[test]
fn an_engine_asked_with_no_key_whose_answer_is_cut_is_asked_once_more_then_the_failure_said() {
    // Cut, then whole: written.
    let folder = session();
    let (address, received) = providing(vec![
        ("200 OK", answering(&general(), "length")),
        ("200 OK", answering(&general(), "stop")),
    ]);
    let minutes = written(folder.path(), &run(folder.path(), &address, None, None));
    assert!(minutes.ends_with(MINUTES), "{minutes}");
    assert!(received.recv().is_ok() && received.recv().is_ok() && received.try_recv().is_err());
    // Cut twice, or not minutes then cut: two requests, never a third, the cut said, nothing written.
    for first in [answering(&general(), "length"), answering("[]", "stop")] {
        let folder = session();
        let (address, received) = providing(vec![("200 OK", first), ("200 OK", answering(&general(), "length"))]);
        let output = run(folder.path(), &address, None, None);
        let out = String::from_utf8_lossy(&output.stdout);
        assert!(!output.status.success() && out.contains(r#""code":"answer.cut_short""#), "{out}");
        assert!(received.recv().is_ok() && received.recv().is_ok() && received.try_recv().is_err());
        assert!(!folder.path().join("minutes.md").exists());
    }
    // Any other failure, with no key: asked once, never again (a provider down, said as it was).
    let folder = session();
    let (address, received) = providing(vec![
        ("500 Internal Server Error", "oops".to_string()),
        ("200 OK", answering(&general(), "stop")),
    ]);
    let output = run(folder.path(), &address, None, None);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(!output.status.success() && out.contains(r#""code":"provider.down""#), "{out}");
    assert!(received.recv().is_ok() && received.try_recv().is_err(), "asked once");
    assert!(!folder.path().join("minutes.md").exists());
}

/// Ollama cuts a request longer than its window in silence and says only how much it read (#1083):
/// the cut is judged against the window it was sent, the one sized to the bounded answer.
#[test]
fn ollama_that_read_only_what_its_smaller_window_keeps_is_refused() {
    let folder = session();
    let (address, received) = ollama(vec![("200 OK", answering_natively(MINUTES, "stop"))]);
    written(folder.path(), &run(folder.path(), &address, None, None));
    let _version = received.recv().unwrap();
    let window = body(received.recv().unwrap())["options"]["num_ctx"].as_u64().unwrap() as usize;
    let folder = session();
    let kept = window - (window - 4) / 2;
    let (address, _received) = ollama(vec![("200 OK", answering_natively_having_read(MINUTES, "stop", kept))]);
    let output = run(folder.path(), &address, None, None);
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success() && err.contains("left part of the meeting out"), "{err}");
    assert!(!folder.path().join("minutes.md").exists());
}

/// What the engine asked with no key reads: the request's rules, its sections asked in JSON as the
/// schema says, the schema given as text, each content in Markdown, an action a line, the transcript
/// never copied — as Ollama advises (docs.ollama.com/capabilities/structured-outputs, read 2026-12-05;
/// ollama#18567) and the decider agreed (2026-12-05).
#[test]
fn an_engine_asked_with_no_key_is_asked_its_json_in_words_with_the_schema() {
    for structure in [None, Some("stand_up")] {
        let folder = session();
        let (address, received) = provider("200 OK", answering(MINUTES, "stop"));
        let _ = run(folder.path(), &address, None, structure);
        let sent = body(received.recv().unwrap());
        let asked = sent["messages"][0]["content"].as_str().unwrap();
        let schema = shape(structure.and_then(kitokey_summary::structure));
        let ids = if structure.is_some() {
            ["progress", "blockers", "actions"]
        } else {
            ["summary", "actions", "key_points"]
        };
        for said in [
            "Answer with one JSON object, nothing before or after it, as this JSON schema says:\n",
            "in Markdown",
            "one action a line",
            "Never copy the transcript",
            // The rules stay: what to write, how to read the transcript, the meeting.
            "Write only what the transcript says",
            "The transcript was written by a speech recogniser",
            "On confirme la date du 3 juin ?",
        ] {
            assert!(asked.contains(said), "{structure:?} {said}: {asked}");
        }
        // The schema as sent, keys in the same order.
        let given: String = asked.split_whitespace().collect();
        assert!(
            given.contains(&schema.split_whitespace().collect::<String>()),
            "{structure:?}: {asked}"
        );
        for (n, id) in ids.iter().enumerate() {
            assert!(asked.contains(&format!("\n{}. \"{id}\": ", n + 1)), "{structure:?} {id}: {asked}");
        }
        // Nothing of the Markdown form is asked any more.
        for unsaid in ["number sign", "## <section", "Open your answer"] {
            assert!(!asked.contains(unsaid), "{structure:?} {unsaid}: {asked}");
        }
    }
}

/// What D129 holds of a format a person made, and D111 of a structure, held on the way of an engine asked with no
/// key too: each section asked under its id, in the person's words or the structure's, in their order, the actions'
/// as every structure asks them; the schema's keys the same, in the same order.
#[test]
fn an_engine_asked_with_no_key_is_asked_a_persons_format_and_a_structures_sections_by_their_ids_in_their_order() {
    let format = json!({
        "structure": "client_weekly",
        "sections": [
            {"id": "contexte", "about": "Où en est le client, en deux phrases « sans jargon »."},
            {"id": "demandes", "about": "Ce que le client a demandé, une puce par demande."},
            {"id": "suites", "about": "Ce que chacun fera."}
        ],
        "actions": "suites"
    });
    let actions = "Every task the meeting agreed on or asked for, one bullet each";
    for (given, asks) in [
        (
            vec!["--format", "FORMAT"],
            vec![
                ("contexte", "Où en est le client, en deux phrases « sans jargon ».\n"),
                ("demandes", "Ce que le client a demandé, une puce par demande.\n"),
                ("suites", actions),
            ],
        ),
        (
            vec!["--structure", "stand_up"],
            vec![
                ("progress", "What each person did and will do next, one bullet each.\n"),
                ("blockers", "What stops someone, and who can help, one bullet each.\n"),
                ("actions", actions),
            ],
        ),
    ] {
        let folder = session();
        let file = folder.path().join("format.json");
        fs::write(&file, format.to_string()).unwrap();
        let (address, received) = provider("200 OK", answering(MINUTES, "stop"));
        let _ = program()
            .arg(folder.path())
            .args(["--provider", &address, "--model", "a-model"])
            .args(given.iter().map(|arg| if *arg == "FORMAT" { file.to_str().unwrap() } else { arg }))
            .env_remove("KITOKEY_PROVIDER_KEY")
            .output()
            .unwrap();
        let (_, sent) = received.recv().unwrap();
        let asked = serde_json::from_str::<Value>(&sent).unwrap()["messages"][0]["content"]
            .as_str()
            .unwrap()
            .to_string();
        let schema: String = sent.split_whitespace().collect();
        let schema = &schema[schema.find("\"response_format\":").unwrap()..];
        let (mut said, mut keyed) = (0, schema.find("\"properties\":{\"title\":").expect("the title first"));
        for (n, (id, ask)) in asks.iter().enumerate() {
            let item = format!("\n{}. \"{id}\": {ask}", n + 1);
            let at = asked.find(&item).unwrap_or_else(|| panic!("{given:?} {item}: {asked}"));
            assert!(at > said, "{given:?} {id} out of order: {asked}");
            said = at;
            let key = schema
                .find(&format!("\"{id}\":{{\"type\":\"object\""))
                .unwrap_or_else(|| panic!("{id}: {schema}"));
            assert!(key > keyed, "{given:?} {id} out of order in the schema: {schema}");
            keyed = key;
        }
    }
}

/// Kitokey starts its own engine with a key drawn at each launch (D220): a key says nothing of where an engine is, its
/// address does. All that an engine on this computer is given, it is given with a key too (#1801).
#[test]
fn an_engine_on_this_computer_asked_with_a_key_is_given_all_that_one_without_a_key_is() {
    let key = "0f".repeat(32);
    for host in ["127.0.0.1", "localhost"] {
        let folder = session();
        let (address, received) = providing(vec![
            ("200 OK", answering(&general(), "length")),
            ("200 OK", answering(&general(), "stop")),
        ]);
        let address = address.replace("127.0.0.1", host);
        let output = run_model(folder.path(), &address, Some(&key), None, "Qwen3-8B-Q4_K_M.gguf");
        let minutes = written(folder.path(), &output);
        assert!(minutes.ends_with(MINUTES) && !minutes.contains(&key), "{minutes}");
        // Cut, then whole: asked twice, the same way, the key sent each time.
        for _ in 0..2 {
            let (head, sent) = received.recv().unwrap();
            assert!(head.to_lowercase().contains(&format!("authorization: bearer {key}")), "{head}");
            let sent: Value = serde_json::from_str(&sent).unwrap();
            holds_the_sections(
                &sent["response_format"]["json_schema"]["schema"],
                &["summary", "actions", "key_points"],
            );
            assert_eq!(sent["max_tokens"], 4096, "{sent}");
            qwen_s(&sent);
            let asked = sent["messages"][0]["content"].as_str().unwrap();
            assert!(asked.contains("Answer with one JSON object"), "{asked}");
        }
        assert!(received.try_recv().is_err(), "asked a third time");
    }
}

/// What an online service is asked, unchanged by all this: the request for Markdown, no field of an engine's whatever
/// its model, and a cut answer said at once.
#[cfg(target_os = "linux")]
#[test]
fn an_online_service_is_asked_as_before_and_its_cut_answer_is_not_asked_again() {
    let at = |answers| {
        let folder = session();
        let mut command = common::program_reaching("unshare", "api.example.com", folder.path());
        let (address, received) = providing(answers);
        let output = command
            .arg(folder.path())
            .args(["--provider", &address.replace("127.0.0.1", "api.example.com")])
            .args(["--model", "qwen3:8b", "--structure", "stand_up"])
            .env("KITOKEY_PROVIDER_KEY", "a-key-for-the-test")
            .env("KITOKEY_LOG_DIR", folder.path().join("logs"))
            .output()
            .unwrap();
        (folder, common::ran(output), received)
    };
    let (folder, output, received) = at(vec![("200 OK", answering(MINUTES, "stop"))]);
    let minutes = written(folder.path(), &output);
    assert!(
        minutes.contains("provider: \"api.example.com\"\n") && minutes.ends_with(MINUTES),
        "{minutes}"
    );
    let (head, sent) = received.recv().unwrap();
    assert!(head.to_lowercase().contains("authorization: bearer a-key-for-the-test"), "{head}");
    let sent: Value = serde_json::from_str(&sent).unwrap();
    let mut fields: Vec<_> = sent.as_object().unwrap().keys().map(String::as_str).collect();
    fields.sort_unstable();
    assert_eq!(fields, ["messages", "model", "stream"], "{sent}");
    assert_eq!(sent["stream"], false, "{sent}");
    let asked = sent["messages"][0]["content"].as_str().unwrap();
    assert!(
        asked.contains("Open your answer on one line") && asked.contains("What stops someone") && !asked.contains("JSON"),
        "{asked}"
    );

    let (folder, output, received) = at(vec![
        ("200 OK", answering(MINUTES, "length")),
        ("200 OK", answering(MINUTES, "stop")),
    ]);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(!output.status.success() && out.contains(r#""code":"answer.cut_short""#), "{out}");
    assert!(received.recv().is_ok() && received.try_recv().is_err(), "asked again");
    assert!(!folder.path().join("minutes.md").exists());
}
