//! The voices told by a service the person chose (D239): the shell starts `kitokey-voices` with its address and its
//! model, the key in the environment alone, and nothing of a meeting leaves without a gesture made since that choice.
//! Played with a script given the same arguments: no service, no sound.
#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, mpsc::Receiver},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    confidential::{self, Left, What},
    settings::{self, Settings},
    summarising::Cause,
    telling::{self, Model, Service, Steps, Teller, Told},
};

const ADDRESS: &str = "https://voices.example/v1";
const HOST: &str = "voices.example";

/// A meeting with a complete transcript, a line of the call in it, and the number kept before.
fn meeting(root: &Path) -> PathBuf {
    let folder = root.join("2026-12-15-10-00-00");
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("transcript.jsonl"),
        "{\"type\":\"header\",\"contract\":\"transcript/v1\",\"engine\":\"whisper.cpp\"}\n\
         {\"type\":\"segment\",\"speaker\":\"others\",\"track\":\"remote\",\"voice\":null,\"start\":0.0,\"end\":3.2,\"text\":\"a\"}\n\
         {\"type\":\"complete\",\"duration\":9.0,\"made\":\"2026-12-15T10:42:07+01:00\"}\n",
    )
    .unwrap();
    telling::keep(&folder, 3).unwrap();
    folder
}

fn service() -> Teller {
    Teller::Service(Service {
        provider: ADDRESS.into(),
        model: "m-diarize".into(),
        key: Some("sk-voices".into()),
    })
}

fn here() -> Teller {
    Teller::Here(Model {
        segmentation: "/models/model.onnx".into(),
        embedding: "/models/campplus.onnx".into(),
        threshold: 0.5,
    })
}

/// As `telling.rs`'s: a script being written while another test forks cannot be run (ETXTBSY, #1772).
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The voices program, a script: each run appends its arguments and the key it was handed to `runs`, then does `then`.
fn program(root: &Path, then: &str) -> Steps {
    let path = root.join("kitokey-voices");
    fs::write(
        &path,
        format!("#!/bin/sh\necho \"$* key=$KITOKEY_PROVIDER_KEY\" >> \"$1/../runs\"\n{then}\n"),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    Steps::new(path)
}

const SENDS: &str =
    r#"echo '{"event":"hearing","model":"m","engine":"voices.example"}'; echo '{"event":"sending","engine":"voices.example"}'"#;
const WRITES: &str = r#"printf '{"contract":"voices/v1","hint":3,"aligned_on":"2026-12-15T10:42:07+01:00","engine":"voices.example","model":"m","made":"2026-12-15T10:43:51+01:00","told":[]}' > "$1/voices.json""#;

fn runs(root: &Path) -> Vec<String> {
    let read = fs::read_to_string(root.join("runs")).unwrap_or_default();
    read.lines().map(str::to_string).collect()
}

fn end(told: &Receiver<Told>) -> Told {
    told.recv_timeout(Duration::from_secs(10)).expect("the voices step never ended")
}

fn sent_soon(steps: &Steps, folder: &Path) -> Option<String> {
    let since = Instant::now();
    while steps.sent(folder).is_none() && since.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(20));
    }
    steps.sent(folder)
}

#[test]
fn the_service_is_started_with_its_address_and_model_and_the_key_in_the_environment_alone() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), &format!("{SENDS}\n{WRITES}"));
    let told = steps.given(&folder, 3, Some(&service()), true).unwrap().expect("the step starts");
    assert_eq!(end(&told), Told::Made);
    assert_eq!(
        runs(root.path()),
        [format!("{} --provider {ADDRESS} --model m-diarize key=sk-voices", folder.display())]
    );
    assert_eq!(steps.sent(&folder).as_deref(), Some(HOST));
}

#[test]
fn a_number_kept_before_sends_nothing_until_a_gesture_which_counts_once() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    assert!(steps.written(&folder, &service(), true).unwrap().is_none(), "sent with no gesture");
    // The same meeting on this computer needs none: nothing leaves.
    let told = steps.written(&folder, &here(), true).unwrap().expect("told here");
    end(&told);
    steps.gesture(&folder, Some(ADDRESS));
    let told = steps.written(&folder, &service(), true).unwrap().expect("a gesture was made");
    end(&told);
    // It failed: nothing is sent again without another.
    assert!(steps.written(&folder, &service(), true).unwrap().is_none(), "sent again by itself");
    assert_eq!(runs(root.path()).len(), 2);
}

#[test]
fn a_gesture_made_before_the_service_was_chosen_does_not_count_even_if_it_is_chosen_back() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    // Made while the voices were told here, then the service chosen.
    steps.gesture(&folder, None);
    assert!(steps.written(&folder, &service(), true).unwrap().is_none());
    // Made for this service, another chosen, then this one again.
    steps.gesture(&folder, Some(ADDRESS));
    steps.chosen(Some("https://other.example/v1"));
    steps.chosen(Some(ADDRESS));
    assert!(steps.written(&folder, &service(), true).unwrap().is_none());
    assert!(runs(root.path()).is_empty());
}

#[test]
fn a_failure_says_its_cause_and_its_host_until_the_step_starts_again() {
    let codes = [
        ("provider.no_voices", Some(Cause::NoVoices)),
        ("provider.too_long", Some(Cause::TooLong)),
        ("provider.refused_request", Some(Cause::RefusedRequest)),
        ("provider.refused_key", Some(Cause::RefusedKey)),
        ("provider.of_a_later_version", None),
    ];
    for (code, cause) in codes {
        let root = tempfile::tempdir().unwrap();
        let folder = meeting(root.path());
        let _one = one_at_a_time();
        let fails = format!("echo '{{\"event\":\"failed\",\"code\":\"{code}\"}}'; echo 'it failed' >&2; exit 1");
        let steps = program(root.path(), &format!("[ \"$2\" = --provider ] || sleep 30\n{fails}"));
        let told = steps.given(&folder, 3, Some(&service()), true).unwrap().unwrap();
        assert_eq!(end(&told), Told::Failed("it failed".into()));
        let failed = steps.failed(&folder).expect("the failure is kept for the page");
        assert_eq!((failed.host.as_deref(), failed.cause), (Some(HOST), cause), "{code}");
        // Its page, drawn while it ran, is drawn again to say it.
        assert_eq!(steps.made().get(&folder), Some(&1), "{code}");
        let _again = steps.given(&folder, 3, Some(&here()), true).unwrap().unwrap();
        assert!(steps.failed(&folder).is_none(), "said still failed while it runs again");
        steps.end();
    }
}

#[test]
fn said_confidential_while_its_sound_leaves_the_sending_stops_and_its_host_is_said() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), &format!("[ \"$2\" = --provider ] || exit 0\n{SENDS}\nexec sleep 30"));
    let told = steps.given(&folder, 3, Some(&service()), true).unwrap().unwrap();
    assert_eq!(sent_soon(&steps, &folder).as_deref(), Some(HOST));
    assert!(steps.withdrawn(&folder), "a service was telling them");
    assert_eq!(end(&told), Told::Stopped);
    assert!(steps.failed(&folder).is_none(), "stopped on purpose is no failure");
    assert_eq!(steps.sent(&folder).as_deref(), Some(HOST));
    assert_eq!(telling::hint(&folder), Some(3));
    // Told here: nothing to withdraw.
    let _here = steps.given(&folder, 3, Some(&here()), true).unwrap().unwrap();
    assert!(!steps.withdrawn(&folder));
}

#[test]
fn stopped_before_anything_left_no_host_is_said() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(
        root.path(),
        "echo '{\"event\":\"hearing\",\"engine\":\"voices.example\"}'; touch \"$1/heard\"; exec sleep 30",
    );
    let told = steps.given(&folder, 3, Some(&service()), true).unwrap().unwrap();
    let since = Instant::now();
    while !folder.join("heard").exists() && since.elapsed() < Duration::from_secs(10) {
        thread::sleep(Duration::from_millis(20));
    }
    assert!(steps.withdrawn(&folder));
    assert_eq!(end(&told), Told::Stopped);
    assert_eq!(steps.sent(&folder), None);
}

fn chosen(provider: &str, agreed: Option<&str>) -> Settings {
    Settings {
        voices_provider: Some(provider.into()),
        voices_model: Some("m-diarize".into()),
        voices_agreed: agreed.map(str::to_string),
        ..Settings::default()
    }
}

#[test]
fn a_service_is_used_only_once_agreed_to_and_one_of_this_computer_needs_no_agreement() {
    let folder = tempfile::tempdir().unwrap();
    let who = |settings: &Settings| telling::service(settings, folder.path()).map(|service| service.provider);
    assert_eq!(who(&Settings::default()), None);
    assert_eq!(who(&chosen(ADDRESS, None)), None);
    assert_eq!(who(&chosen(ADDRESS, Some("other.example"))), None);
    assert_eq!(who(&chosen(ADDRESS, Some(HOST))).as_deref(), Some(ADDRESS));
    let own = "http://localhost:8080/v1";
    assert_eq!(who(&chosen(own, None)).as_deref(), Some(own));
}

#[test]
fn a_confidential_meeting_has_no_service_not_even_one_of_this_computer() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("session.json"), "{}").unwrap();
    confidential::mark(folder.path(), true).unwrap();
    for settings in [chosen(ADDRESS, Some(HOST)), chosen("http://localhost:8080/v1", None)] {
        assert_eq!(telling::service(&settings, folder.path()), None);
    }
}

#[test]
fn the_choice_is_kept_in_the_settings_file_and_never_a_key() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    settings::write(&file, &chosen(ADDRESS, Some(HOST))).unwrap();
    let read = settings::read(&file).unwrap();
    assert_eq!(
        (
            read.voices_provider.as_deref(),
            read.voices_model.as_deref(),
            read.voices_agreed.as_deref()
        ),
        (Some(ADDRESS), Some("m-diarize"), Some(HOST))
    );
    assert_eq!(telling::key_account(HOST), "voices voices.example");
}

#[test]
fn the_sound_a_service_told_the_voices_of_is_said_to_have_left() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let left = |engine: &str| {
        let kept = format!("{{\"contract\":\"voices/v1\",\"hint\":3,\"engine\":\"{engine}\",\"told\":[]}}");
        fs::write(folder.join(telling::FILE), kept).unwrap();
        telling::left(&folder)
    };
    assert_eq!(left("sherpa-onnx"), None);
    assert_eq!(left("localhost:8080"), None);
    assert_eq!(
        left(HOST),
        Some(Left {
            what: What::Sound,
            host: HOST.into()
        })
    );
}

#[test]
fn a_gesture_after_a_failure_says_it_no_more_and_a_failure_here_draws_no_page_again() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    end(&steps.given(&folder, 3, Some(&service()), true).unwrap().unwrap());
    assert!(steps.failed(&folder).is_some());
    steps.gesture(&folder, Some(ADDRESS));
    assert!(steps.failed(&folder).is_none());
    end(&steps.given(&folder, 3, Some(&here()), true).unwrap().unwrap());
    assert_eq!(steps.made().get(&folder), Some(&1));
}

#[test]
fn another_number_told_by_a_service_is_said_on_this_transcript_alone() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let other = |engine: &str, aligned_on: &str, voices: &[&str]| {
        let told: Vec<_> = (0..)
            .zip(voices)
            .map(|(at, voice)| serde_json::json!({"track": "remote", "start": at, "voice": voice}))
            .collect();
        let kept = serde_json::json!({"contract": "voices/v1", "hint": 3, "engine": engine, "model": "m", "aligned_on": aligned_on,
                                      "made": "2026-12-15T10:43:51+01:00", "told": told});
        fs::write(folder.join(telling::FILE), kept.to_string()).unwrap();
        telling::told_other(&folder)
    };
    let made = "2026-12-15T10:42:07+01:00";
    assert_eq!(other(HOST, made, &["1", "2", "1"]), Some(2));
    assert_eq!(other(HOST, made, &["1", "2", "3", "1"]), None);
    assert_eq!(other(HOST, "2026-12-14T10:42:07+01:00", &["1", "2"]), None);
    assert_eq!(other("sherpa-onnx", made, &["1", "2"]), None);
    telling::keep(&folder, 3).unwrap();
    assert_eq!(telling::told_other(&folder), None);
}
