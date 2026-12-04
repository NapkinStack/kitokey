//! The minutes asked in their sections' shape (D141, #1221, ADR-0020): an engine on this computer,
//! asked with no key, is sent the JSON schema of the meeting's sections — Ollama's `format` on its
//! own route, `response_format` on OpenAI's form, which llama.cpp's server reads — and its JSON is
//! written as the minutes it always was. An engine that ignores the schema and answers in sections is
//! still written; an answer that is neither is refused, asked once more, and nothing is written.
//! Against providers played on this machine: no online service, no key of anyone.

mod common;

use std::{fs, path::Path, process::Output};

use common::{MINUTES, answering, answering_natively, ollama, program, provider, providing};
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
    let mut command = program();
    command
        .arg(folder)
        .args(["--provider", address, "--model", "a-model"])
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
fn a_server_of_openais_form_on_this_computer_is_asked_by_response_format_and_a_provider_with_a_key_is_not() {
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
    // A key: a provider of its own, asked as before, its Markdown written as before.
    let folder = session();
    let (address, received) = provider("200 OK", answering(MINUTES, "stop"));
    let minutes = written(folder.path(), &run(folder.path(), &address, Some("a-key-for-the-test"), None));
    let sent = body(received.recv().unwrap());
    assert!(sent.get("response_format").is_none() && sent.get("format").is_none(), "{sent}");
    assert!(minutes.ends_with(MINUTES), "{minutes}");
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
    let mut headed: Value = serde_json::from_str(&general()).unwrap();
    headed["summary"]["content"] = json!("La date.\n\n## Autre\n\nUne section de trop.");
    for (case, answer) in [
        ("a section missing", missing.to_string()),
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
        assert!(
            received.recv().is_ok() && received.recv().is_ok() && received.try_recv().is_err(),
            "{case}: asked twice"
        );
        assert!(!folder.path().join("minutes.md").exists(), "{case}: nothing written");
    }
}
