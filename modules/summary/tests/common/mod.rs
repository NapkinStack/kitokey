//! A provider played on this machine, for the tests that need one: no online service, no
//! key of anyone.
#![allow(dead_code)]

use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output},
    sync::mpsc::{self, Receiver},
    thread,
};

/// The program, its logs kept in the tests' own folder, never in the user's.
pub fn program() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kitokey-summary"));
    command.env("KITOKEY_LOG_DIR", std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"));
    command
}

pub const MINUTES: &str = "## Points forts\n\nLa date est fixée au 3 juin.\n\n## Actions\n\n- Aucune.\n\n## Points clés\n\n- Le 3 juin.\n";

/// A provider that answers each request with `status` and `body`, and hands back what it was
/// sent: each request's head and its body.
pub fn provider(status: &'static str, body: String) -> (String, Receiver<(String, String)>) {
    providing(vec![(status, body)])
}

/// A provider that answers its requests in turn with these, the last one again after them.
pub fn providing(answers: Vec<(&'static str, String)>) -> (String, Receiver<(String, String)>) {
    played(None, answers)
}

/// A provider that says what it is when asked its version, as Ollama does; that question is handed back too.
pub fn ollama(answers: Vec<(&'static str, String)>) -> (String, Receiver<(String, String)>) {
    played(Some(OLLAMA), answers)
}

/// A provider that answers its first requests with these, then takes the next one and never answers it.
pub fn then_silent(mut answers: Vec<(&'static str, String)>) -> (String, Receiver<(String, String)>) {
    answers.push((SILENT, String::new()));
    played(None, answers)
}

/// What Ollama says of a model that this computer runs (`POST /api/show`), read of Ollama 0.40.25 on 2026-12-24.
pub const HERE: &str = r#"{"modelfile":"FROM /m/blobs/sha256-0","details":{"parent_model":"","format":"gguf","family":"llama"},"capabilities":["completion"]}"#;

/// The same of a model it was given and computes online: the fields docs.ollama.com/cloud names.
pub const ONLINE: &str = r#"{"remote_model":"gpt-oss:120b","remote_host":"https://ollama.com:443","details":{"format":""}}"#;

/// An Ollama that says this of the model it is asked about: that question and its version's are handed back too.
pub fn ollama_showing(show: (&'static str, &'static str), answers: Vec<(&'static str, String)>) -> (String, Receiver<(String, String)>) {
    playing(Some(OLLAMA), Some(show), in_turn(answers))
}

/// What Ollama answers when asked its version.
const OLLAMA: &str = r#"{"version":"0.12.0"}"#;

/// The status of an answer that never comes.
const SILENT: &str = "";

/// `version`: what it answers to `GET /api/version`, without that taking a turn; None, 404 and not handed back.
pub fn played(version: Option<&'static str>, answers: Vec<(&'static str, String)>) -> (String, Receiver<(String, String)>) {
    playing(version, None, in_turn(answers))
}

/// A provider that answers each request with what this makes of its body.
pub fn reading(answer: impl FnMut(&str) -> (&'static str, String) + Send + 'static) -> (String, Receiver<(String, String)>) {
    playing(None, None, answer)
}

/// These answers in turn, the last one again after them.
fn in_turn(answers: Vec<(&'static str, String)>) -> impl FnMut(&str) -> (&'static str, String) + Send + 'static {
    let mut turn = 0;
    move |_| {
        turn += 1;
        answers[(turn - 1).min(answers.len() - 1)].clone()
    }
}

/// `show`: what it answers to `POST /api/show`, without that taking a turn; None, a model of this computer and not
/// handed back.
fn playing(
    version: Option<&'static str>,
    show: Option<(&'static str, &'static str)>,
    mut answer: impl FnMut(&str) -> (&'static str, String) + Send + 'static,
) -> (String, Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", listener.local_addr().unwrap());
    let (sent, received) = mpsc::channel();
    thread::spawn(move || {
        let mut held = Vec::new();
        loop {
            let Ok((stream, _)) = listener.accept() else { return };
            let mut reader = BufReader::new(stream);
            let (mut head, mut length) = (String::new(), 0);
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some(value) = line.to_lowercase().strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap_or(0);
                }
                head.push_str(&line);
            }
            let mut asked = vec![0; length];
            if reader.read_exact(&mut asked).is_err() {
                continue;
            }
            let asking_version = head.starts_with("GET /api/version ");
            let showing = head.starts_with("POST /api/show ");
            if (!asking_version || version.is_some()) && (!showing || show.is_some()) {
                let _ = sent.send((head, String::from_utf8_lossy(&asked).into_owned()));
            }
            let (status, body) = if asking_version {
                version.map_or(("404 Not Found", "{}".to_string()), |version| ("200 OK", version.to_string()))
            } else if showing {
                let (status, body) = show.unwrap_or(("200 OK", HERE));
                (status, body.to_string())
            } else {
                answer(&String::from_utf8_lossy(&asked))
            };
            if status == SILENT {
                held.push(reader);
                continue;
            }
            let answer = format!(
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = reader.get_mut().write_all(answer.as_bytes());
        }
    });
    (address, received)
}

pub fn answering(text: &str, finish: &str) -> String {
    serde_json::json!({ "choices": [{ "message": { "role": "assistant", "content": text }, "finish_reason": finish }] }).to_string()
}

/// An answer the way Ollama's own route gives one.
pub fn answering_natively(text: &str, done: &str) -> String {
    serde_json::json!({ "message": { "role": "assistant", "content": text }, "done": true, "done_reason": done }).to_string()
}

/// The same, saying how many tokens of the request it read, as Ollama does in `prompt_eval_count`.
pub fn answering_natively_having_read(text: &str, done: &str, read: usize) -> String {
    serde_json::json!({ "message": { "role": "assistant", "content": text }, "done": true, "done_reason": done, "prompt_eval_count": read })
        .to_string()
}

/// The program as if this name on the internet led to a stand-in on this machine, in a namespace of its own: the
/// only way a test reaches what is kept to an online service, no test ever calling a real one. `folder` holds the
/// names it reads. Where this system lets no user make one, the test cannot run: it fails, saying so (#918), as a
/// test that proves nothing is never counted green (`tests.md`). The attest's machine allows it. `unshare` is
/// named: a test gives it a program that refuses, as a system without user namespaces does.
#[cfg(target_os = "linux")]
pub fn program_reaching(unshare: &str, name: &str, folder: &Path) -> Command {
    let free = Command::new(unshare).args(["-Urm", "true"]).output();
    assert!(
        free.is_ok_and(|output| output.status.success()),
        "NOT RUN, so not passed: this system lets no user make a namespace (`unshare -Urm`)"
    );
    let hosts = folder.join("hosts");
    std::fs::write(&hosts, format!("127.0.0.1 {name}\n")).unwrap();
    let mut command = Command::new(unshare);
    command
        .args(["-Urm", "sh", "-c", r#"mount --bind "$1" /etc/hosts && shift && exec "$@""#, "sh"])
        .arg(&hosts)
        .arg(env!("CARGO_BIN_EXE_kitokey-summary"));
    command
}

/// What `program_reaching` gave, once it is known to have run.
#[cfg(target_os = "linux")]
pub fn ran(output: Output) -> Output {
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() || !said.contains("mount"),
        "NOT RUN, so not passed: this system lets no user mount: {said}"
    );
    output
}

/// What one run left in its own log folder: one file, its lines read as JSON.
pub fn logged(folder: &Path) -> Vec<serde_json::Value> {
    let files: Vec<_> = fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    assert_eq!(files.len(), 1, "{files:?}");
    let name = files[0].file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("summary.") && name.ends_with(".jsonl"), "{name}");
    let text = fs::read_to_string(&files[0]).unwrap();
    text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
}
