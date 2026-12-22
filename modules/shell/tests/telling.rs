//! The voices step, started by the shell (D200, ADR-0023): a number given keeps a `voices.json`
//! with its hint, and once the transcript is complete starts `kitokey-voices` on the meeting, as
//! the shell starts transcription (ADR-0013). Played with a script given the same arguments: no
//! model, no sound. A segment's voice is read in the order `voices/v1` sets.
#![cfg(unix)]

use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, mpsc::Receiver},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    model::Published,
    registry::{Hint, Voices},
    settings::Settings,
    summarising::Cause,
    telling::{self, Model, Service, Steps, Teller, Told},
};
use sha2::{Digest, Sha256};

const MADE: &str = "2026-12-15T10:42:07+01:00";

/// A meeting's folder whose transcript holds a segment of each track, complete when `made` is given.
fn meeting(root: &Path, made: Option<&str>) -> PathBuf {
    let folder = root.join("2026-12-15-10-00-00");
    fs::create_dir_all(&folder).unwrap();
    let mut lines = String::from(
        "{\"type\":\"header\",\"contract\":\"transcript/v1\"}\n\
         {\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":null,\"start\":0.0,\"end\":3.2,\"text\":\"a\"}\n\
         {\"type\":\"segment\",\"speaker\":\"me\",\"track\":\"local\",\"voice\":null,\"start\":3.4,\"end\":5.1,\"text\":\"b\"}\n\
         {\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":\"#Léa\",\"given\":\"2026-12-15T11:00:00+01:00\",\"start\":6.0,\"end\":8.0,\"text\":\"c\"}\n",
    );
    if let Some(made) = made {
        lines.push_str(&format!("{{\"type\":\"complete\",\"duration\":9.0,\"made\":\"{made}\"}}\n"));
    }
    fs::write(folder.join("transcript.jsonl"), lines).unwrap();
    folder
}

fn model() -> Teller {
    Teller::Here(Model {
        segmentation: "/models/model.onnx".into(),
        embedding: "/models/campplus.onnx".into(),
        threshold: 0.5,
    })
}

const HOST: &str = "voices.example";

fn service(key: Option<&str>) -> Teller {
    Teller::Service(
        Service {
            provider: format!("https://{HOST}"),
            model: "a-model".into(),
        },
        key.map(str::to_string),
    )
}

/// A test at a time, for its whole run, from writing its script to its last start: another test's
/// fork while the script is still open for writing keeps it so until that child executes, and the
/// script then cannot be run (ETXTBSY, #1772; #459's rule).
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The voices program, a script: each run appends its arguments and the hint it read to `runs`
/// beside the meeting, then does `then`. Written under `one_at_a_time`, held by the test.
fn program(root: &Path, then: &str) -> Steps {
    let path = root.join("kitokey-voices");
    let script = format!(
        "#!/bin/sh\nhint=$(sed -n 's/.*\"hint\": *\\([0-9]*\\).*/\\1/p' \"$1/voices.json\")\n\
         echo \"$* hint=$hint\" >> \"$1/../runs\"\n{then}\n"
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    Steps::new(path)
}

/// Writes a voices.json made on `$1`'s transcript, from the hint it read.
const WRITES: &str = r#"printf '{"contract":"voices/v1","hint":%s,"aligned_on":"2026-12-15T10:42:07+01:00","engine":"sherpa-onnx","model":"m","made":"2026-12-15T10:43:51+01:00","told":[{"track":"remote","start":0.0,"voice":"1"}]}' "$hint" > "$1/voices.json.part" && mv "$1/voices.json.part" "$1/voices.json""#;

fn runs(root: &Path) -> Vec<String> {
    fs::read_to_string(root.join("runs"))
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

fn end(told: &Receiver<Told>) -> Told {
    told.recv_timeout(Duration::from_secs(10)).expect("the voices step never ended")
}

fn kept(folder: &Path) -> serde_json::Value {
    serde_json::from_str(&fs::read_to_string(folder.join(telling::FILE)).unwrap()).unwrap()
}

#[test]
fn a_number_given_before_the_transcript_is_complete_is_kept_alone_and_starts_nothing() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), None);
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert!(steps.given(&folder, 3, Some(&model()), true).unwrap().is_none());
    assert_eq!(kept(&folder), serde_json::json!({"contract": "voices/v1", "hint": 3}));
    assert_eq!(telling::hint(&folder), Some(3));
    thread::sleep(Duration::from_millis(300));
    assert!(runs(root.path()).is_empty());
}

#[test]
fn once_the_transcript_is_complete_the_number_kept_starts_the_step_with_the_models() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), None);
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    steps.given(&folder, 2, Some(&model()), true).unwrap();
    meeting(root.path(), Some(MADE));
    let told = steps.written(&folder, &model(), true).unwrap().expect("the step starts");
    assert_eq!(end(&told), Told::Made);
    assert_eq!(
        runs(root.path()),
        [format!(
            "{} --segmentation /models/model.onnx --embedding /models/campplus.onnx --threshold 0.5 hint=2",
            folder.display()
        )]
    );
    assert_eq!(kept(&folder)["aligned_on"], MADE);
}

#[test]
fn a_number_given_once_the_transcript_is_complete_starts_the_step_at_once() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    let told = steps.given(&folder, 2, Some(&model()), true).unwrap().expect("the step starts");
    assert_eq!(end(&told), Told::Made);
    assert_eq!(runs(root.path()).len(), 1);
}

/// The meetings whose step runs, for the page's progress card (D232): one while its program runs, none once it ends.
#[test]
fn the_step_is_said_running_while_its_program_runs_and_no_more_once_it_ends() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let gate = root.path().join("gate");
    fs::write(&gate, "").unwrap();
    let steps = program(
        root.path(),
        &format!("while [ -e '{}' ]; do sleep 0.05; done\n{WRITES}", gate.display()),
    );
    assert!(steps.running().is_empty());
    let told = steps.given(&folder, 2, Some(&model()), true).unwrap().expect("the step starts");
    assert_eq!(steps.running(), std::slice::from_ref(&folder));
    fs::remove_file(&gate).unwrap();
    assert_eq!(end(&told), Told::Made);
    assert!(steps.running().is_empty());
}

#[test]
fn a_number_given_while_the_step_runs_stops_it_and_starts_it_again_with_that_number() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), &format!("sleep 5\n{WRITES}"));
    let first = steps.given(&folder, 2, Some(&model()), true).unwrap().unwrap();
    thread::sleep(Duration::from_millis(300));
    let second = steps.given(&folder, 4, Some(&model()), true).unwrap().unwrap();
    assert_eq!(end(&first), Told::Stopped);
    assert_eq!(end(&second), Told::Made);
    let runs = runs(root.path());
    assert_eq!(runs.len(), 2);
    assert!(runs[0].ends_with("hint=2") && runs[1].ends_with("hint=4"), "{runs:?}");
    assert_eq!(kept(&folder)["hint"], 4);
}

#[test]
fn a_number_given_again_later_runs_the_step_again_and_never_touches_the_transcript() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let transcript = fs::read(folder.join("transcript.jsonl")).unwrap();
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert_eq!(end(&steps.given(&folder, 2, Some(&model()), true).unwrap().unwrap()), Told::Made);
    assert_eq!(end(&steps.given(&folder, 3, Some(&model()), true).unwrap().unwrap()), Told::Made);
    let runs = runs(root.path());
    assert_eq!(runs.len(), 2);
    assert!(runs[1].ends_with("hint=3"), "{runs:?}");
    // The voices program alone was started: the transcript is the same, to the byte.
    assert_eq!(fs::read(folder.join("transcript.jsonl")).unwrap(), transcript);
}

#[test]
fn the_step_that_ends_badly_says_why_with_its_last_line() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), "echo 'the models were refused' >&2; exit 1");
    let told = steps.given(&folder, 2, Some(&model()), true).unwrap().unwrap();
    assert_eq!(end(&told), Told::Failed("the models were refused".into(), None));
}

#[test]
fn without_a_number_the_step_turned_off_or_no_call_track_nothing_is_asked_and_nothing_runs() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert!(telling::asked(&folder, true));
    // « Auto » and no number given: nothing runs.
    assert!(steps.written(&folder, &model(), true).unwrap().is_none());
    // A voices.json whose number is no whole number, or is missing, keeps none: nothing runs.
    for kept in [
        r#"{"contract":"voices/v1","hint":"2"}"#,
        r#"{"contract":"voices/v1"}"#,
        r#"{"contract":"voices/v1","hint":-1}"#,
    ] {
        fs::write(folder.join(telling::FILE), kept).unwrap();
        assert!(steps.written(&folder, &model(), true).unwrap().is_none(), "{kept}");
    }
    fs::remove_file(folder.join(telling::FILE)).unwrap();
    // Turned off: nothing asked, a number given is not kept, nothing runs.
    assert!(!telling::asked(&folder, false));
    assert!(steps.given(&folder, 2, Some(&model()), false).unwrap().is_none());
    assert!(!folder.join(telling::FILE).exists());
    fs::write(folder.join(telling::FILE), r#"{"contract":"voices/v1","hint":2}"#).unwrap();
    assert!(steps.written(&folder, &model(), false).unwrap().is_none());
    // A call's track that holds no segment: nothing asked, nothing runs.
    let only_me = root.path().join("only-me");
    fs::create_dir(&only_me).unwrap();
    fs::write(
        only_me.join("transcript.jsonl"),
        format!(
            "{{\"type\":\"segment\",\"speaker\":\"me\",\"track\":\"local\",\"start\":0.0,\"end\":1.0,\"text\":\"b\"}}\n\
             {{\"type\":\"complete\",\"duration\":1.0,\"made\":\"{MADE}\"}}\n"
        ),
    )
    .unwrap();
    assert!(!telling::asked(&only_me, true));
    assert!(steps.given(&only_me, 2, Some(&model()), true).unwrap().is_none());
    assert!(!only_me.join(telling::FILE).exists());
    thread::sleep(Duration::from_millis(300));
    assert!(runs(root.path()).is_empty());
}

#[test]
fn the_step_once_made_on_this_transcript_is_not_run_again_when_it_is_said_written() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert_eq!(end(&steps.given(&folder, 2, Some(&model()), true).unwrap().unwrap()), Told::Made);
    assert!(steps.written(&folder, &model(), true).unwrap().is_none());
    // A transcript made again: another `made`, and the step runs again with the hint last given.
    meeting(root.path(), Some("2026-12-15T12:00:00+01:00"));
    let again = steps
        .written(&folder, &model(), true)
        .unwrap()
        .expect("made again on the new transcript");
    assert_eq!(end(&again), Told::Made);
    assert!(runs(root.path())[1].ends_with("hint=2"));
}

#[test]
fn the_minutes_never_wait_for_the_voices_the_step_starts_and_returns_at_once() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    telling::keep(&folder, 2).unwrap();
    let _one = one_at_a_time();
    let steps = program(root.path(), &format!("sleep 3\n{WRITES}"));
    let started = Instant::now();
    let told = steps.written(&folder, &model(), true).unwrap().unwrap();
    assert!(started.elapsed() < Duration::from_secs(1), "{:?}", started.elapsed());
    assert!(told.try_recv().is_err());
    steps.end();
    assert_eq!(end(&told), Told::Stopped);
}

#[test]
fn a_voice_is_read_given_first_then_from_voices_json_of_the_same_transcript_then_none() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let told = |aligned_on: &str| {
        format!(
            r#"{{"contract":"voices/v1","hint":2,"aligned_on":"{aligned_on}","engine":"e","model":"m","made":"{MADE}","told":[{{"track":"remote","start":0.0,"voice":"1"}},{{"track":"remote","start":6.0,"voice":"2"}}]}}"#
        )
    };
    // None told yet.
    let read = telling::Read::of(&folder);
    assert_eq!(read.voice("remote", 0.0), None);
    assert_eq!(read.voice("remote", 6.0).as_deref(), Some("#Léa"));
    // Told on this transcript: the producer's voice, and the person's word still first.
    fs::write(folder.join(telling::FILE), told(MADE)).unwrap();
    let read = telling::Read::of(&folder);
    assert_eq!(read.voice("remote", 0.0).as_deref(), Some("1"));
    assert_eq!(read.voice("remote", 6.0).as_deref(), Some("#Léa"));
    assert_eq!(read.voice("local", 3.4), None);
    assert_eq!(read.voice("remote", 1.0), None);
    // Told on another transcript: not read.
    fs::write(folder.join(telling::FILE), told("2026-12-14T09:00:00+01:00")).unwrap();
    let read = telling::Read::of(&folder);
    assert_eq!(read.voice("remote", 0.0), None);
    assert_eq!(read.voice("remote", 6.0).as_deref(), Some("#Léa"));
    // A file that does not read is no voice, never a failure.
    fs::write(folder.join(telling::FILE), "{").unwrap();
    assert_eq!(telling::Read::of(&folder).voice("remote", 0.0), None);
}

#[test]
fn the_lines_shown_bear_the_voice_read_given_first_then_told_else_none() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let shown = |folder: &Path| match telling::shown(folder) {
        kitokey_shell::meeting::Read::Present(transcript) => {
            transcript.segments.into_iter().map(|segment| segment.voice).collect::<Vec<_>>()
        }
        other => panic!("{other:?}"),
    };
    let told = |aligned_on: &str| {
        format!(
            r#"{{"contract":"voices/v1","hint":2,"aligned_on":"{aligned_on}","engine":"e","model":"m","made":"{MADE}","told":[{{"track":"remote","start":0.0,"voice":"1"}},{{"track":"remote","start":6.0,"voice":"2"}}]}}"#
        )
    };
    let given = Some("#Léa".to_string());
    assert_eq!(shown(&folder), vec![None, None, given.clone()], "none told: the transcript's own");
    fs::write(folder.join(telling::FILE), told(MADE)).unwrap();
    assert_eq!(
        shown(&folder),
        vec![Some("1".to_string()), None, given.clone()],
        "told on this transcript, the person's word first"
    );
    fs::write(folder.join(telling::FILE), told("2026-12-14T09:00:00+01:00")).unwrap();
    assert_eq!(shown(&folder), vec![None, None, given], "told on another transcript: not read");
}

/// A played host: answers each request with `body`, gives the request lines it was asked.
fn played(bodies: Vec<Vec<u8>>) -> (String, thread::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let root = format!("http://{}/", listener.local_addr().unwrap());
    let handle = thread::spawn(move || {
        let mut asked = Vec::new();
        for body in bodies {
            let (mut stream, _) = listener.accept().unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            asked.push(lines.next().unwrap().unwrap());
            for line in lines {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
        }
        asked
    });
    (root, handle)
}

fn published(root: &str, file: &str, body: &[u8]) -> Published {
    Published {
        address: Box::leak(format!("{root}{file}").into_boxed_str()),
        host: "huggingface.co",
        bytes: body.len() as u64,
        sha256: Box::leak(
            Sha256::digest(body)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
                .into_boxed_str(),
        ),
    }
}

#[test]
fn the_models_files_are_fetched_from_their_address_checked_and_once() {
    let (segmentation, embedding) = (b"segmentation".repeat(100), b"embedding".repeat(100));
    let (root, asked) = played(vec![segmentation.clone(), embedding.clone()]);
    let entry = Voices {
        segmentation: published(&root, "model.onnx", &segmentation),
        embedding: published(&root, "campplus.onnx", &embedding),
        threshold: 0.5,
        hint: Hint::Exact,
    };
    let models = tempfile::tempdir().unwrap();
    let model = telling::fetch(&entry, None, models.path()).unwrap();
    assert_eq!(model.segmentation, models.path().join("model.onnx"));
    assert_eq!(model.embedding, models.path().join("campplus.onnx"));
    assert_eq!(model.threshold, 0.5);
    assert_eq!(fs::read(&model.segmentation).unwrap(), segmentation);
    assert_eq!(fs::read(&model.embedding).unwrap(), embedding);
    assert_eq!(asked.join().unwrap(), ["GET /model.onnx HTTP/1.1", "GET /campplus.onnx HTTP/1.1"]);
    // Here already: nothing is asked (nothing answers now).
    assert_eq!(telling::fetch(&entry, None, models.path()).unwrap(), model);
}

#[test]
fn a_file_that_is_not_the_published_one_is_refused_and_not_kept() {
    let segmentation = b"segmentation".repeat(100);
    let (root, _) = played(vec![b"another file".to_vec()]);
    let entry = Voices {
        segmentation: published(&root, "model.onnx", &segmentation),
        embedding: published(&root, "campplus.onnx", b"x"),
        threshold: 0.5,
        hint: Hint::Exact,
    };
    let models = tempfile::tempdir().unwrap();
    assert!(telling::fetch(&entry, None, models.path()).is_err());
    assert!(!models.path().join("model.onnx").exists());
}

#[test]
fn the_step_is_on_by_default_and_turned_off_in_the_settings_file() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("settings.toml");
    assert!(kitokey_shell::settings::Settings::default().voices);
    fs::write(&file, "voices = false\n").unwrap();
    let off = kitokey_shell::settings::read(&file).unwrap();
    assert!(!off.voices);
    let on = kitokey_shell::settings::Settings { voices: true, ..off };
    kitokey_shell::settings::write(&file, &on).unwrap();
    assert!(kitokey_shell::settings::read(&file).unwrap().voices);
}

#[test]
fn a_number_given_without_the_models_files_is_kept_and_starts_nothing() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert!(steps.given(&folder, 2, None, true).unwrap().is_none());
    assert_eq!(telling::hint(&folder), Some(2));
    thread::sleep(Duration::from_millis(300));
    assert!(runs(root.path()).is_empty());
}

/// The settings once the service is chosen, the host agreed to being `agreed`.
fn chosen(provider: &str, agreed: Option<&str>) -> Settings {
    Settings {
        voices_provider: Some(provider.into()),
        voices_model: Some("a-model".into()),
        voices_agreed: agreed.map(str::to_string),
        ..Settings::default()
    }
}

#[test]
fn the_service_tells_the_voices_only_once_its_host_is_agreed_to() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let address = format!("https://{HOST}");
    assert_eq!(telling::service(&Settings::default(), &folder), None, "on this computer by default");
    assert_eq!(telling::service(&chosen(&address, None), &folder), None);
    assert_eq!(telling::service(&chosen(&address, Some("api.elsewhere.example")), &folder), None);
    let agreed = telling::service(&chosen(&address, Some(HOST)), &folder);
    assert_eq!(
        agreed,
        Some(Service {
            provider: address.clone(),
            model: "a-model".into()
        })
    );
    // An address that names no host is no service, whatever was agreed to.
    assert_eq!(telling::service(&chosen("precision", None), &folder), None);
    let unnamed = Settings {
        voices_model: None,
        ..chosen(&address, Some(HOST))
    };
    assert_eq!(telling::service(&unnamed, &folder), None);
}

/// D60: said confidential, its voices are told on this computer whatever Settings chose — a service at
/// this computer's own address included, as for its transcript.
#[test]
fn a_confidential_meeting_s_voices_are_never_told_by_a_service() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    fs::write(folder.join("session.json"), "{}").unwrap();
    let (elsewhere, here) = (
        chosen(&format!("https://{HOST}"), Some(HOST)),
        chosen("http://127.0.0.1:9000", None),
    );
    assert!(telling::service(&elsewhere, &folder).is_some() && telling::service(&here, &folder).is_some());
    kitokey_shell::confidential::mark(&folder, true).unwrap();
    assert_eq!(telling::service(&elsewhere, &folder), None);
    assert_eq!(telling::service(&here, &folder), None);
}

#[test]
fn a_service_is_started_with_its_address_and_model_its_key_in_the_environment_alone() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(
        root.path(),
        &format!("echo \"key=$KITOKEY_PROVIDER_KEY\" >> \"$1/../keys\"\n{WRITES}"),
    );
    let told = steps
        .given(&folder, 2, Some(&service(Some("a-key-of-the-test"))), true)
        .unwrap()
        .unwrap();
    assert_eq!(end(&told), Told::Made);
    let told = steps.given(&folder, 3, Some(&service(None)), true).unwrap().unwrap();
    assert_eq!(end(&told), Told::Made);
    let asked = |hint| format!("{} --provider https://{HOST} --model a-model hint={hint}", folder.display());
    assert_eq!(runs(root.path()), [asked(2), asked(3)], "the arguments never hold the key");
    assert_eq!(
        fs::read_to_string(root.path().join("keys")).unwrap(),
        "key=a-key-of-the-test\nkey=\n"
    );
}

/// Why a service did not tell the voices is kept for the meeting's page until its step runs again; the number
/// given and the transcript stay as they were.
#[test]
fn a_service_that_fails_says_its_cause_until_the_step_runs_again() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let transcript = fs::read(folder.join("transcript.jsonl")).unwrap();
    let _one = one_at_a_time();
    let refused = |code: &str| {
        format!("echo '{{\"event\":\"hearing\"}}'\necho '{{\"event\":\"failed\"{code}}}'\necho 'the service refused' >&2\nexit 1")
    };
    let steps = program(root.path(), &refused(r#","code":"provider.no_credit""#));
    assert_eq!(steps.failed(&folder), None);
    let told = steps.given(&folder, 2, Some(&service(None)), true).unwrap().unwrap();
    assert_eq!(end(&told), Told::Failed("the service refused".into(), Some(Cause::NoCredit)));
    assert_eq!(steps.failed(&folder), Some(Some(Cause::NoCredit)));
    assert_eq!(kept(&folder), serde_json::json!({"contract": "voices/v1", "hint": 2}));
    assert_eq!(fs::read(folder.join("transcript.jsonl")).unwrap(), transcript);
    // A failure with no code, or one this version does not know: failed all the same, no cause named.
    for code in ["", r#","code":"provider.of_tomorrow""#] {
        program(root.path(), &refused(code));
        let told = steps.given(&folder, 2, Some(&service(None)), true).unwrap().unwrap();
        assert_eq!(end(&told), Told::Failed("the service refused".into(), None));
        assert_eq!(steps.failed(&folder), Some(None));
    }
    // Run again, it is no longer failed: neither while it runs, nor once made.
    program(root.path(), &format!("sleep 1\n{WRITES}"));
    let told = steps.given(&folder, 2, Some(&service(None)), true).unwrap().unwrap();
    assert_eq!(steps.failed(&folder), None);
    assert_eq!(end(&told), Told::Made);
    assert_eq!(steps.failed(&folder), None);
}

/// Neither a run stopped by a number given again, nor one of this computer's engine, which is logged alone.
#[test]
fn a_run_stopped_or_one_of_this_computer_is_not_said_failed() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    let steps = program(root.path(), "sleep 5");
    let told = steps.given(&folder, 2, Some(&service(None)), true).unwrap().unwrap();
    steps.end();
    assert_eq!(end(&told), Told::Stopped);
    assert_eq!(steps.failed(&folder), None);
    program(root.path(), "echo 'the models were refused' >&2; exit 1");
    let told = steps.given(&folder, 2, Some(&model()), true).unwrap().unwrap();
    assert_eq!(end(&told), Told::Failed("the models were refused".into(), None));
    assert_eq!(steps.failed(&folder), None);
}

/// Read from the file, so that it is still said once Kitokey is started again.
#[test]
fn another_number_of_voices_told_than_the_one_asked_is_said_with_both() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let told = |hint: &str, voices: &[&str], aligned_on: &str| {
        let told: Vec<_> = voices
            .iter()
            .enumerate()
            .map(|(at, voice)| serde_json::json!({"track": "remote", "start": at as f64, "voice": voice}))
            .collect();
        let file = format!(
            r#"{{"contract":"voices/v1","hint":{hint},"aligned_on":"{aligned_on}","made":"{MADE}","told":{}}}"#,
            serde_json::Value::from(told)
        );
        fs::write(folder.join(telling::FILE), file).unwrap();
    };
    assert_eq!(telling::other_number(&folder), None, "no file");
    telling::keep(&folder, 3).unwrap();
    assert_eq!(telling::other_number(&folder), None, "not told yet");
    told("3", &["1", "2", "1"], MADE);
    assert_eq!(telling::other_number(&folder), Some((2, 3)));
    told("2", &["1", "2", "3"], MADE);
    assert_eq!(telling::other_number(&folder), Some((3, 2)));
    told("2", &["1", "2", "1"], MADE);
    assert_eq!(telling::other_number(&folder), None, "the number asked");
    // One voice is written with no line told (voices/v1), and a number of none asks nothing.
    told("1", &[], MADE);
    assert_eq!(telling::other_number(&folder), None);
    told("null", &["1", "2"], MADE);
    assert_eq!(telling::other_number(&folder), None);
    told("3", &["1", "2"], "2026-12-14T09:00:00+01:00");
    assert_eq!(telling::other_number(&folder), None, "told on another transcript");
}

#[test]
fn the_voices_key_is_kept_apart_from_the_transcription_s_and_the_minutes() {
    let account = telling::key_account(HOST);
    assert_ne!(account, HOST);
    assert_ne!(account, kitokey_shell::transcription::key_account(HOST));
}
