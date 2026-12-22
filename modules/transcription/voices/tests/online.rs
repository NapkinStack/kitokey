//! pyannoteAI (D238), tried against a service and an upload address played here on this machine:
//! what leaves, what is made of each answer, what is deleted. No meeting, no service of anyone's.

mod common;

use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output},
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use common::{MADE, meeting, voices};
use kitokey_transcription::online::Refused;
use kitokey_voices::{online::Online, tell};
use serde_json::{Value, json};

const KEY: &str = "a-key-of-the-test";
const SIGNATURE: &str = "a-signature-of-the-test";

/// A request as it came: to the service or to the upload address, its first line, its head, its body.
#[derive(Clone)]
struct Asked {
    to: &'static str,
    line: String,
    head: String,
    body: Vec<u8>,
}

/// What a test has the service answer to a request (`GET /v1/jobs/…`), the nth of that line,
/// instead of its usual answer. A status of 0 answers nothing for a second.
type Instead = fn(&str, usize) -> Option<(u16, String)>;

struct Played {
    address: String,
    asked: Arc<Mutex<Vec<Asked>>>,
}

fn listens(
    to: &'static str,
    asked: Arc<Mutex<Vec<Asked>>>,
    answer: impl Fn(&str, usize) -> (u16, String) + Send + Sync + 'static,
) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let answer = Arc::new(answer);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let (asked, answer) = (asked.clone(), answer.clone());
            thread::spawn(move || {
                let mut stream = stream.unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let (mut head, mut length) = (String::new(), 0);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                        break;
                    }
                    if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap();
                    }
                    head.push_str(&line);
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                let line = head.lines().next().unwrap_or_default().trim_end_matches(" HTTP/1.1").to_string();
                let nth = {
                    let mut asked = asked.lock().unwrap();
                    let nth = asked.iter().filter(|before| before.to == to && before.line == line).count();
                    asked.push(Asked {
                        to,
                        line: line.clone(),
                        head,
                        body,
                    });
                    nth
                };
                let (status, answered) = answer(&line, nth);
                if status == 0 {
                    thread::sleep(Duration::from_secs(1));
                    return;
                }
                let _ = stream.write_all(
                    format!(
                        "HTTP/1.1 {status} Status\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answered}",
                        answered.len()
                    )
                    .as_bytes(),
                );
            });
        }
    });
    address
}

/// The turns of `common::meeting`'s two voices, as the service says them.
fn succeeded() -> String {
    json!({"jobId": "job-1", "status": "succeeded", "output": {
    "diarization": [], "speakers": [],
    "exclusiveDiarization": [
        {"speaker": "SPEAKER_01", "start": 1.0, "end": 4.0},
        {"speaker": "SPEAKER_00", "start": 5.0, "end": 9.0},
        {"speaker": "SPEAKER_01", "start": 10.0, "end": 12.0},
    ]}})
    .to_string()
}

/// The service and its upload address, answering as pyannoteAI's pages say, but where `instead` does.
fn played(instead: Instead) -> Played {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let upload = listens("upload", asked.clone(), move |line, nth| {
        instead(line, nth).unwrap_or((200, String::new()))
    });
    let address = listens("service", asked.clone(), move |line, nth| {
        instead(line, nth).unwrap_or_else(|| match line {
            "POST /v1/media/input" => (201, json!({"url": format!("{upload}/kept?signature={SIGNATURE}")}).to_string()),
            "POST /v1/diarize" => (200, r#"{"jobId":"job-1","status":"created"}"#.into()),
            "GET /v1/jobs/job-1" if nth == 0 => (200, r#"{"jobId":"job-1","status":"running"}"#.into()),
            "GET /v1/jobs/job-1" => (200, succeeded()),
            _ if line.starts_with("DELETE ") => (204, String::new()),
            _ => (404, r#"{"message":"no such route"}"#.into()),
        })
    });
    Played { address, asked }
}

impl Played {
    fn engine(&self) -> Online {
        Online::new(&self.address, "precision-3", Some(KEY))
            .unwrap()
            .patient(Duration::from_secs(20), Duration::from_millis(1))
    }

    fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap().clone()
    }

    fn lines(&self) -> Vec<String> {
        self.asked().into_iter().map(|asked| asked.line).collect()
    }

    /// The name the sound was given at the service, from the first request.
    fn media(&self) -> String {
        let first: Value = serde_json::from_slice(&self.asked()[0].body).unwrap();
        first["url"].as_str().unwrap().to_string()
    }

    /// The two deletions, in their order, each asked once.
    fn deletions(&self) -> Vec<String> {
        self.lines().into_iter().filter(|line| line.starts_with("DELETE ")).collect()
    }

    fn both(&self) -> Vec<String> {
        let media = self.media().replace(':', "%3A").replace('/', "%2F");
        vec!["DELETE /v1/jobs/job-1/output".into(), format!("DELETE /v1/media?url={media}")]
    }
}

/// The step fails: its cause and its sentence, one line, the pre-signed address nowhere in it.
fn refused(folder: &Path, mut engine: Online) -> (Option<&'static str>, String) {
    let error = tell(folder, &mut engine).unwrap_err();
    let refused = error
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Refused>())
        .expect("a refusal");
    let why = refused.why.clone();
    assert!(!why.contains('\n') && !why.contains(SIGNATURE) && !why.contains(KEY), "{why}");
    (refused.code, why)
}

fn program(folder: &Path, address: &str, logs: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
        .arg(folder)
        .args(["--provider", address, "--model", "precision-3"])
        .env("KITOKEY_PROVIDER_KEY", KEY)
        .env("KITOKEY_LOG_DIR", logs)
        .env_remove("KITOKEY_LOG")
        .output()
        .unwrap()
}

fn logged(logs: &Path) -> String {
    fs::read_dir(logs)
        .unwrap()
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect()
}

#[test]
fn the_service_is_asked_for_the_number_given_and_its_turns_become_the_meeting_s_voices() {
    let service = played(|_, _| None);
    let folder = meeting(Some(2));
    let before = fs::read(folder.path().join("transcript.jsonl")).unwrap();
    tell(folder.path(), &mut service.engine()).unwrap();

    let asked = service.asked();
    let job = asked.iter().find(|asked| asked.line == "POST /v1/diarize").unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&job.body).unwrap(),
        json!({"url": service.media(), "model": "precision-3", "numSpeakers": 2, "exclusive": true})
    );
    let mut file = voices(folder.path());
    let made = file.as_object_mut().unwrap().remove("made").unwrap();
    let made_in = file.as_object_mut().unwrap().remove("made_in").unwrap();
    assert!(made.is_string() && made_in.as_f64().unwrap() >= 0.0, "{made} {made_in}");
    // The voices/v1 fields and no other; where a service runs is not known, so not said.
    assert_eq!(
        file,
        json!({
            "contract": "voices/v1", "hint": 2, "aligned_on": MADE,
            "engine": service.address.trim_start_matches("http://"), "model": "precision-3",
            "told": [
                {"track": "remote", "start": 1.2, "voice": "1"},
                {"track": "remote", "start": 5.6, "voice": "2"},
                {"track": "remote", "start": 10.1, "voice": "1"},
            ]
        })
    );
    assert_eq!(fs::read(folder.path().join("transcript.jsonl")).unwrap(), before);
}

#[test]
fn the_call_s_track_and_the_number_of_voices_leave_and_nothing_else() {
    let service = played(|_, _| None);
    let folder = meeting(Some(2));
    tell(folder.path(), &mut service.engine()).unwrap();
    let asked = service.asked();

    // The sound: once, to the upload address, the call's track sample for sample.
    let sounds: Vec<_> = asked.iter().filter(|asked| asked.to == "upload").collect();
    assert_eq!(sounds.len(), 1);
    let sound = sounds[0];
    assert!(sound.line.starts_with("PUT /kept?signature="), "{}", sound.line);
    assert!(
        sound.head.to_ascii_lowercase().contains("content-type: application/octet-stream"),
        "{}",
        sound.head
    );
    let track = fs::read(folder.path().join("others.wav")).unwrap();
    let samples = |wav: &[u8]| -> Vec<i32> {
        wav[44..]
            .chunks(2)
            .map(|pair| i32::from(i16::from_le_bytes([pair[0], pair[1]])))
            .collect()
    };
    let (sent, kept) = (samples(&sound.body), samples(&track));
    assert_eq!((&sound.body[..4], sent.len()), (&b"RIFF"[..], kept.len()));
    assert!(
        sent.iter().zip(&kept).all(|(sent, kept)| (sent - kept).abs() <= 1),
        "the call's track, whole and alone"
    );

    // The key: on every request to the service, on none to the upload address.
    let bearer = format!("authorization: bearer {KEY}");
    for one in &asked {
        let keyed = one.head.to_ascii_lowercase().contains(&bearer);
        assert_eq!(keyed, one.to == "service", "{}", one.line);
        assert_eq!(one.head.contains(KEY), keyed, "{}", one.line);
    }

    // The rest: these fields alone, the sound's name at the service saying nothing.
    let media = service.media();
    let name = media.strip_prefix("media://").unwrap();
    assert!(name.len() == 32 && name.bytes().all(|b| b.is_ascii_hexdigit()), "{media}");
    assert_eq!(serde_json::from_slice::<Value>(&asked[0].body).unwrap(), json!({"url": media}));
    let folder_name = folder.path().file_name().unwrap().to_str().unwrap();
    for one in asked.iter().filter(|asked| asked.to == "service") {
        let said = format!("{}{}", one.head, String::from_utf8_lossy(&one.body));
        assert!(
            !said.contains(folder_name) && !said.contains("others") && !said.contains('…'),
            "{said}"
        );
        assert!(one.line.starts_with("POST ") || one.body.is_empty(), "{}", one.line);
    }

    // Another meeting has another name there.
    let other = meeting(Some(2));
    let again = played(|_, _| None);
    tell(other.path(), &mut again.engine()).unwrap();
    assert_ne!(again.media(), media);
}

#[test]
fn without_tls_only_this_computer_is_reached() {
    for address in [
        "http://api.example.com",
        "http://192.0.2.1:8080",
        "http://127.example.com",
        "http://localhost.example.com",
    ] {
        let why = Online::new(address, "precision-3", Some(KEY))
            .err()
            .unwrap_or_else(|| panic!("{address}"));
        assert!(why.contains("https://"), "{why}");
    }
    for address in [
        "https://api.pyannote.ai",
        "http://localhost:8080",
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
    ] {
        assert!(Online::new(address, "precision-3", Some(KEY)).is_ok(), "{address}");
    }
}

#[test]
fn a_sound_is_never_sent_to_an_upload_address_without_tls_or_that_is_none() {
    for answered in [
        r#"{"url":"http://upload.example.com/kept?signature=a-signature-of-the-test"}"#,
        r#"{"url":"file:///etc/passwd"}"#,
        r#"{"url":"not an address"}"#,
        r#"{"url":3}"#,
        r#"{}"#,
        "not JSON",
    ] {
        static ANSWERED: Mutex<&str> = Mutex::new("");
        *ANSWERED.lock().unwrap() = answered;
        let service = played(|line, _| (line == "POST /v1/media/input").then(|| (201, ANSWERED.lock().unwrap().to_string())));
        let (code, _) = refused(meeting(Some(2)).path(), service.engine());
        assert_eq!(code, Some("provider.failed"), "{answered}");
        assert_eq!(service.lines(), ["POST /v1/media/input"], "{answered}");
    }
}

#[test]
fn the_sound_and_the_result_are_deleted_once_the_answer_is_read_or_the_job_failed() {
    let service = played(|_, _| None);
    tell(meeting(Some(2)).path(), &mut service.engine()).unwrap();
    assert_eq!(service.deletions(), service.both());
    assert_eq!(service.lines().last(), service.both().last(), "once nothing else is asked");

    for status in ["failed", "canceled"] {
        let service = match status {
            "failed" => played(|line, _| line.starts_with("GET ").then(|| (200, r#"{"status":"failed"}"#.into()))),
            _ => played(|line, _| line.starts_with("GET ").then(|| (200, r#"{"status":"canceled"}"#.into()))),
        };
        refused(meeting(Some(2)).path(), service.engine());
        assert_eq!(service.deletions(), service.both(), "{status}");
    }

    // Refused, or cut short, the sound may be there: its deletion is asked for, no job's is.
    let refusals: [Instead; 2] = [
        |line, _| line.starts_with("PUT ").then(|| (403, "<Error/>".into())),
        |line, _| line.starts_with("PUT ").then(|| (503, String::new())),
    ];
    for instead in refusals {
        let service = played(instead);
        refused(meeting(Some(2)).path(), service.engine());
        assert_eq!(service.deletions(), service.both()[1..]);
    }

    // The job was refused: there is no result, and the sound was sent.
    let service = played(|line, _| (line == "POST /v1/diarize").then(|| (402, "{}".into())));
    refused(meeting(Some(2)).path(), service.engine());
    assert_eq!(service.deletions(), service.both()[1..]);
}

#[test]
fn a_deletion_refused_is_logged_and_the_voices_stay_told() {
    let refusals: [Instead; 2] = [
        |line, _| line.starts_with("DELETE ").then(|| (500, "{}".into())),
        // Its job still reads the sound.
        |line, _| line.starts_with("DELETE ").then(|| (409, "{}".into())),
    ];
    for instead in refusals {
        let service = played(instead);
        let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
        let out = program(folder.path(), &service.address, logs.path());
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        assert_eq!(voices(folder.path())["told"].as_array().unwrap().len(), 3);
        let log = logged(logs.path());
        assert_eq!(log.matches("voices.not_deleted").count(), 2, "{log}");
        assert!(!log.contains(KEY) && !log.contains(SIGNATURE), "{log}");
    }

    // Gone already is deleted: nothing to say.
    let service = played(|line, _| line.starts_with("DELETE ").then(|| (404, "{}".into())));
    let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
    assert!(program(folder.path(), &service.address, logs.path()).status.success());
    assert!(!logged(logs.path()).contains("voices.not_deleted"));
}

/// The job still runs when the step gives up: the service refuses both deletions (409), each is
/// asked once, and the service's own 48 hours do the rest.
#[test]
fn no_answer_in_time_ends_the_step_and_each_deletion_is_asked_once() {
    let service = played(|line, _| match line {
        "GET /v1/jobs/job-1" => Some((200, r#"{"status":"running"}"#.into())),
        _ if line.starts_with("DELETE ") => Some((409, "{}".into())),
        _ => None,
    });
    let folder = meeting(Some(2));
    let engine = service.engine().patient(Duration::from_millis(500), Duration::from_millis(1));
    let (code, _) = refused(folder.path(), engine);
    assert_eq!(code, Some("provider.too_slow"));
    assert_eq!(service.deletions(), service.both());
    assert_eq!(voices(folder.path()), json!({"contract": "voices/v1", "hint": 2}));
}

#[test]
fn each_failure_has_its_reason_keeps_the_number_and_the_transcript_and_run_again_tells() {
    let failures: [(&str, Instead, Option<&str>, &str); 11] = [
        (
            "the key refused",
            |line, _| (line == "POST /v1/media/input").then(|| (401, "{}".into())),
            Some("provider.refused_key"),
            "refused the key",
        ),
        (
            "no subscription",
            |line, _| (line == "POST /v1/media/input").then(|| (402, "{}".into())),
            Some("provider.no_credit"),
            "lack of credit",
        ),
        (
            "too many requests",
            |line, _| (line == "POST /v1/diarize").then(|| (429, "{}".into())),
            Some("provider.too_many"),
            "too many requests",
        ),
        (
            "nothing answered",
            |line, _| (line == "POST /v1/diarize").then(|| (0, String::new())),
            Some("provider.too_slow"),
            "did not answer in time",
        ),
        (
            "the job failed",
            |line, _| line.starts_with("GET ").then(|| (200, r#"{"status":"failed"}"#.into())),
            Some("provider.failed"),
            "could not tell the voices",
        ),
        (
            "the job canceled",
            |line, _| line.starts_with("GET ").then(|| (200, r#"{"status":"canceled"}"#.into())),
            Some("provider.failed"),
            "its job canceled",
        ),
        (
            "an answer not read",
            |line, _| line.starts_with("GET ").then(|| (200, "<html>".into())),
            Some("provider.failed"),
            "could not be read",
        ),
        // The upload address was given no key: it cannot have refused one.
        (
            "the sound refused",
            |line, _| line.starts_with("PUT ").then(|| (403, "<Error/>".into())),
            Some("provider.failed"),
            "refused the sound",
        ),
        (
            "the upload address down",
            |line, _| line.starts_with("PUT ").then(|| (503, String::new())),
            Some("provider.down"),
            "(HTTP 503)",
        ),
        (
            "sent elsewhere",
            |line, _| (line == "POST /v1/diarize").then(|| (307, "{}".into())),
            Some("provider.redirected"),
            "sent the request elsewhere",
        ),
        (
            "refused in its words",
            |line, _| (line == "POST /v1/diarize").then(|| (400, r#"{"message":"No such\nmodel."}"#.into())),
            None,
            "(HTTP 400): No such model.",
        ),
    ];
    for (what, instead, code, said) in failures {
        let service = played(instead);
        let folder = meeting(Some(2));
        let before = fs::read(folder.path().join("transcript.jsonl")).unwrap();
        let engine = service.engine().patient(Duration::from_millis(700), Duration::from_millis(1));
        let (cause, why) = refused(folder.path(), engine);
        assert_eq!(cause, code, "{what}: {why}");
        assert!(why.contains(said), "{what}: {why}");
        assert_eq!(voices(folder.path()), json!({"contract": "voices/v1", "hint": 2}), "{what}");
        assert_eq!(fs::read(folder.path().join("transcript.jsonl")).unwrap(), before, "{what}");
        // Nothing that starts something is asked twice.
        let lines = service.lines();
        for line in lines.iter().filter(|line| !line.starts_with("GET ")) {
            assert_eq!(lines.iter().filter(|other| *other == line).count(), 1, "{what}: {line}");
        }

        tell(folder.path(), &mut played(|_, _| None).engine()).unwrap();
        assert_eq!(voices(folder.path())["told"].as_array().unwrap().len(), 3, "{what}");
    }

    let gone = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", gone.local_addr().unwrap());
    drop(gone);
    let (code, _) = refused(meeting(Some(2)).path(), Online::new(&address, "precision-3", None).unwrap());
    assert_eq!(code, Some("provider.unreachable"));
}

#[test]
fn an_answer_whose_turns_are_not_turns_is_refused() {
    for output in [
        json!({"diarization": []}),
        json!({"exclusiveDiarization": [{"start": 1.0, "end": 2.0}]}),
        json!({"exclusiveDiarization": [{"speaker": "A", "start": "1", "end": 2.0}]}),
        json!({"exclusiveDiarization": [{"speaker": "A", "start": 2.0, "end": 1.0}]}),
    ] {
        static OUTPUT: Mutex<String> = Mutex::new(String::new());
        *OUTPUT.lock().unwrap() = json!({"status": "succeeded", "output": output}).to_string();
        let service = played(|line, _| line.starts_with("GET ").then(|| (200, OUTPUT.lock().unwrap().clone())));
        let (code, why) = refused(meeting(Some(2)).path(), service.engine());
        assert!(
            code == Some("provider.failed") && why.contains("could not be read"),
            "{output}: {why}"
        );
        assert_eq!(service.deletions(), service.both(), "{output}");
    }
    // A job's name goes into an address: one that would lead elsewhere is no name.
    let service = played(|line, _| (line == "POST /v1/diarize").then(|| (200, r#"{"jobId":"../media?url=x"}"#.into())));
    let (code, _) = refused(meeting(Some(2)).path(), service.engine());
    assert_eq!(code, Some("provider.failed"));
    assert!(!service.lines().iter().any(|line| line.contains("..")), "{:?}", service.lines());
}

#[test]
fn a_job_that_has_not_begun_is_waited_for() {
    let service = played(|line, nth| match nth {
        _ if !line.starts_with("GET ") => None,
        0 => Some((200, r#"{"status":"pending"}"#.into())),
        1 => Some((200, r#"{"status":"created"}"#.into())),
        _ => None,
    });
    tell(meeting(Some(2)).path(), &mut service.engine()).unwrap();
}

/// Asking where the job is changes nothing there: it alone is asked again, five times in a row at most.
#[test]
fn a_job_s_state_is_asked_again_when_the_service_stumbles() {
    // Five failures, an answer, a failure again: they are counted in a row.
    let service = played(|line, nth| match nth {
        _ if !line.starts_with("GET ") => None,
        5 => Some((200, r#"{"status":"running"}"#.into())),
        0..=6 => Some((503, "{}".into())),
        _ => None,
    });
    tell(meeting(Some(2)).path(), &mut service.engine()).unwrap();

    // The connection cut with no answer.
    let service = played(|line, nth| (line.starts_with("GET ") && nth == 0).then(|| (0, String::new())));
    tell(meeting(Some(2)).path(), &mut service.engine()).unwrap();

    let service = played(|line, _| line.starts_with("GET ").then(|| (429, "{}".into())));
    let (code, _) = refused(meeting(Some(2)).path(), service.engine());
    assert_eq!(code, Some("provider.too_many"));
    assert_eq!(service.lines().iter().filter(|line| line.starts_with("GET ")).count(), 6);

    // A key refused is refused again: not asked a second time.
    let service = played(|line, _| line.starts_with("GET ").then(|| (401, "{}".into())));
    refused(meeting(Some(2)).path(), service.engine());
    assert_eq!(service.lines().iter().filter(|line| line.starts_with("GET ")).count(), 1);
}

#[test]
fn another_number_of_voices_than_the_one_asked_is_said() {
    let service = played(|line, _| {
        let output = json!({"warning": "a warning of the service", "exclusiveDiarization": [{"speaker": "A", "start": 1.0, "end": 12.0}]});
        line.starts_with("GET ")
            .then(|| (200, json!({"status": "succeeded", "output": output}).to_string()))
    });
    let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
    let out = program(folder.path(), &service.address, logs.path());
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let last: Value = serde_json::from_str(String::from_utf8_lossy(&out.stdout).lines().last().unwrap()).unwrap();
    assert_eq!(
        (&last["event"], &last["voices"], &last["told"]),
        (&json!("written"), &json!(1), &json!(3))
    );
    let log = logged(logs.path());
    assert!(
        log.contains("voices.service_warned") && !log.contains("a warning of the service"),
        "{log}"
    );
}

#[test]
fn the_program_tells_the_voices_and_says_the_cause_of_a_failure_on_its_last_line() {
    let service = played(|_, _| None);
    let (folder, logs) = (meeting(Some(2)), tempfile::tempdir().unwrap());
    let out = program(folder.path(), &service.address, logs.path());
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let said: Vec<Value> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!((&said[0]["event"], &said[0]["model"]), (&json!("hearing"), &json!("precision-3")));
    assert_eq!((&said[1]["event"], &said[1]["voices"]), (&json!("written"), &json!(2)));
    let everything = format!("{}{}", logged(logs.path()), String::from_utf8_lossy(&out.stderr));
    assert!(!everything.contains(KEY) && !everything.contains(SIGNATURE), "{everything}");
    let mut files = vec![folder.path().to_path_buf()];
    while let Some(path) = files.pop() {
        if path.is_dir() {
            files.extend(fs::read_dir(path).unwrap().map(|entry| entry.unwrap().path()));
        } else {
            let kept = fs::read(&path).unwrap();
            assert!(!kept.windows(KEY.len()).any(|at| at == KEY.as_bytes()), "{path:?}");
        }
    }

    let service = played(|line, _| (line == "POST /v1/media/input").then(|| (401, "{}".into())));
    let folder = meeting(Some(2));
    for (address, code) in [
        (service.address.as_str(), "provider.refused_key"),
        ("http://api.example.com", "settings.invalid"),
    ] {
        let out = program(folder.path(), address, logs.path());
        assert_eq!(out.status.code(), Some(1));
        let last = String::from_utf8_lossy(&out.stdout).lines().last().map(str::to_string);
        assert_eq!(last, Some(json!({"event": "failed", "code": code}).to_string()));
        assert_eq!(String::from_utf8_lossy(&out.stderr).lines().count(), 1);
    }
}
