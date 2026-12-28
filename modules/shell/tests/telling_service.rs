//! The voices told by a service the person chose (D239): the shell starts `kitokey-voices` with its address and its
//! model, the key in the environment alone, and nothing of a meeting leaves without a gesture made since that choice.
//! Played with a script given the same arguments: no service, no sound.
#![cfg(unix)]

use std::{
    collections::HashSet,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, mpsc::Receiver},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    confidential::{self, Left, What},
    meeting_models::Step,
    services_kept,
    settings::{self, Settings},
    summarising::Cause,
    telling::{self, Model, Own, Service, Steps, Teller, Told},
    voices,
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

/// The number given while the service is chosen, as the window gives it: the gesture first.
fn given(steps: &Steps, folder: &Path, hint: u32) -> Option<Receiver<Told>> {
    steps.gesture(folder, Some(ADDRESS));
    steps.given(folder, hint, Some(&service()), true).unwrap()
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
    let told = given(&steps, &folder, 3).expect("the step starts");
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
        let told = given(&steps, &folder, 3).unwrap();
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
    let told = given(&steps, &folder, 3).unwrap();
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
    let told = given(&steps, &folder, 3).unwrap();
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
    // A gesture made while it is not agreed to is none for it: the voices are told here.
    assert_eq!(telling::agreed(&Settings::default()), None);
    assert_eq!(telling::agreed(&chosen(ADDRESS, None)), None);
    assert_eq!(telling::agreed(&chosen(ADDRESS, Some(HOST))), Some(ADDRESS));
    assert_eq!(telling::agreed(&chosen(own, None)), Some(own));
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

/// Settings on this computer, or with their own service; one kept for the meeting `mine` alone (D250, D254).
fn with_kept(mut settings: Settings, address: &str) -> Settings {
    services_kept::keep(&mut settings.meeting_services, Step::Voices, address, "m-kept", true).unwrap();
    services_kept::agree(&mut settings.meeting_services, Step::Voices, address, "mine");
    settings
}

#[test]
fn a_service_kept_tells_the_meeting_that_chose_it_alone() {
    let root = tempfile::tempdir().unwrap();
    let [mine, next] = ["mine", "next"].map(|name| {
        let folder = root.path().join(name);
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("session.json"), "{}").unwrap();
        folder
    });
    let other = "https://other.example/v1";
    let own = Own::Kept(other.into());
    let who = |settings: &Settings, folder: &Path, own: Option<&Own>| {
        telling::service_of(settings, folder, own).map(|service| (service.provider, service.model))
    };
    let kept = Some((other.to_string(), "m-kept".to_string()));
    let here = with_kept(Settings::default(), other);
    assert_eq!(who(&here, &mine, Some(&own)), kept);
    assert_eq!(who(&here, &next, None), None, "the next meeting is told here");
    assert_eq!(who(&here, &next, Some(&own)), None, "never one whose warning was not accepted");
    // Beside Settings' own service, which stays the others' and this one's once it is said again.
    let settings = with_kept(chosen(ADDRESS, Some(HOST)), other);
    let theirs = Some((ADDRESS.to_string(), "m-diarize".to_string()));
    assert_eq!(who(&settings, &mine, Some(&own)), kept);
    assert_eq!(
        (who(&settings, &mine, None), who(&settings, &next, None)),
        (theirs.clone(), theirs.clone())
    );
    assert_eq!(who(&settings, &mine, Some(&Own::Here)), None);
    // Forgotten since, or kept for another step: Settings' again.
    let mut gone = settings.clone();
    gone.meeting_services[0].step = Step::Transcription;
    assert_eq!(who(&gone, &mine, Some(&own)), theirs);
    // Confidential, nobody's (D60).
    confidential::mark(&mine, true).unwrap();
    assert_eq!(who(&settings, &mine, Some(&own)), None);
}

#[test]
fn a_gesture_counts_for_the_service_it_was_made_for_whatever_another_meeting_s_is() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let steps = program(root.path(), "exit 0");
    let teller = |provider: &str| {
        Teller::Service(Service {
            provider: provider.into(),
            model: "m".into(),
            key: None,
        })
    };
    let (other, another) = ("https://other.example/v1", root.path().join("another"));
    steps.gesture(&folder, Some(other));
    steps.gesture(&another, Some(ADDRESS));
    assert!(steps.may(&folder, &teller(other)) && steps.may(&another, &teller(ADDRESS)));
    assert!(!steps.may(&folder, &teller(ADDRESS)) && !steps.may(&another, &teller(other)));
    // Said to be told here since: none for a service.
    steps.gesture(&folder, None);
    assert!(!steps.may(&folder, &teller(other)));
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
    end(&given(&steps, &folder, 3).unwrap());
    assert!(steps.failed(&folder).is_some());
    steps.gesture(&folder, Some(ADDRESS));
    assert!(steps.failed(&folder).is_none());
    end(&steps.given(&folder, 3, Some(&here()), true).unwrap().unwrap());
    assert_eq!(steps.made().get(&folder), Some(&1));
}

/// The transcript with `lines` lines of the call, one a second, and one of the person's own.
fn heard(folder: &Path, lines: usize) {
    let line = |speaker: &str, track: &str, start: usize| {
        serde_json::json!({"type": "segment", "speaker": speaker, "track": track, "voice": null,
                           "start": start, "end": start + 1, "text": "a"})
    };
    let mut written = vec![serde_json::json!({"type": "header", "contract": "transcript/v1", "engine": "whisper.cpp"})];
    written.extend((0..lines).map(|start| line("others", "remote", start)));
    written.push(line("me", "local", lines));
    written.push(serde_json::json!({"type": "complete", "duration": 9.0, "made": "2026-12-15T10:42:07+01:00"}));
    let written: String = written.iter().map(|line| format!("{line}\n")).collect();
    fs::write(folder.join("transcript.jsonl"), written).unwrap();
}

/// The number said is the one the page's lines show, the person's corrections in it (#2040).
#[test]
fn the_number_of_voices_found_is_the_one_the_lines_show_once_corrected() {
    for engine in [HOST, "sherpa-onnx"] {
        let root = tempfile::tempdir().unwrap();
        let folder = meeting(root.path());
        heard(&folder, 4);
        fs::write(folder.join("session.json"), r#"{"contract":"session-audio/v3"}"#).unwrap();
        let told: Vec<_> = (0..)
            .zip(["1", "2", "3", "3"])
            .map(|(start, voice)| serde_json::json!({"track": "remote", "start": start, "voice": voice}))
            // A voice told where no line starts is on no line.
            .chain([serde_json::json!({"track": "remote", "start": 7.5, "voice": "4"})])
            .collect();
        let kept = serde_json::json!({"contract": "voices/v1", "hint": 2, "engine": engine, "model": "m",
                                      "aligned_on": "2026-12-15T10:42:07+01:00", "made": "2026-12-15T10:43:51+01:00", "told": told});
        fs::write(folder.join(telling::FILE), kept.to_string()).unwrap();
        assert_eq!(telling::told_other(&folder), Some(3), "{engine}");
        let when = "2026-12-15T11:00:00+01:00";
        voices::line_named(&folder, "local", 4.0, "Inès", when).unwrap();
        assert_eq!(
            telling::told_other(&folder),
            Some(3),
            "{engine}: the person's own line is no voice of the call"
        );
        voices::voice_named(&folder, "remote", 0.0, "Ada", when).unwrap();
        assert_eq!(telling::told_other(&folder), Some(3), "{engine}: a name adds no voice");
        voices::line_named(&folder, "remote", 2.0, "Ada", when).unwrap();
        assert_eq!(telling::told_other(&folder), Some(3), "{engine}: the third keeps a line");
        voices::line_named(&folder, "remote", 3.0, "Ada", when).unwrap();
        assert_eq!(
            telling::told_other(&folder),
            None,
            "{engine}: the lines show two voices, as the person said"
        );
    }
}

/// As many voices told as the person said: a correction of theirs alone never makes the page say another number (#2040).
#[test]
fn a_correction_alone_never_says_another_number_of_voices() {
    for engine in [HOST, "sherpa-onnx"] {
        let root = tempfile::tempdir().unwrap();
        let folder = meeting(root.path());
        heard(&folder, 4);
        fs::write(folder.join("session.json"), r#"{"contract":"session-audio/v3"}"#).unwrap();
        let told: Vec<_> = (0..)
            .zip(["1", "2", "1", "2"])
            .map(|(start, voice)| serde_json::json!({"track": "remote", "start": start, "voice": voice}))
            .collect();
        let kept = serde_json::json!({"contract": "voices/v1", "hint": 2, "engine": engine, "model": "m",
                                      "aligned_on": "2026-12-15T10:42:07+01:00", "made": "2026-12-15T10:43:51+01:00", "told": told});
        fs::write(folder.join(telling::FILE), kept.to_string()).unwrap();
        let shown = || {
            let kitokey_shell::meeting::Read::Present(shown) = telling::shown(&folder) else {
                panic!("{engine}: no transcript")
            };
            let call = shown.segments.into_iter().filter(|line| line.track == "remote");
            call.filter_map(|line| line.voice).collect::<HashSet<_>>().len()
        };
        let when = "2026-12-15T11:00:00+01:00";
        assert_eq!((shown(), telling::told_other(&folder)), (2, None), "{engine}");
        voices::line_named(&folder, "remote", 3.0, "Ada", when).unwrap();
        assert_eq!((shown(), telling::told_other(&folder)), (3, None), "{engine}: a new name on a line");
        for start in [0.0, 1.0, 2.0] {
            voices::line_named(&folder, "remote", start, "Ada", when).unwrap();
        }
        assert_eq!(
            (shown(), telling::told_other(&folder)),
            (1, None),
            "{engine}: every line given to one"
        );
    }
}

/// Nothing to say when the page opens, whatever the step told: naming the lines one by one never makes it speak (ines, #2049).
#[test]
fn a_page_that_said_no_other_number_says_none_once_its_lines_are_named() {
    // No voice told; then three, the third where no line starts.
    let nothing: &[(f64, &str)] = &[];
    let one_on_no_line: &[(f64, &str)] = &[(0.0, "1"), (1.0, "2"), (2.0, "1"), (7.5, "3")];
    for engine in [HOST, "sherpa-onnx"] {
        for told in [nothing, one_on_no_line] {
            let root = tempfile::tempdir().unwrap();
            let folder = meeting(root.path());
            heard(&folder, 4);
            fs::write(folder.join("session.json"), r#"{"contract":"session-audio/v3"}"#).unwrap();
            let entry = |(start, voice): &(f64, &str)| serde_json::json!({"track": "remote", "start": start, "voice": voice});
            let kept = serde_json::json!({"contract": "voices/v1", "hint": 2, "engine": engine, "model": "m",
                                          "aligned_on": "2026-12-15T10:42:07+01:00", "made": "2026-12-15T10:43:51+01:00",
                                          "told": told.iter().map(entry).collect::<Vec<_>>()});
            fs::write(folder.join(telling::FILE), kept.to_string()).unwrap();
            assert_eq!(telling::told_other(&folder), None, "{engine}, {told:?}: as opened");
            for (start, name) in [(0.0, "Ada"), (1.0, "Inès"), (2.0, "Maya"), (3.0, "Noé")] {
                voices::line_named(&folder, "remote", start, name, "2026-12-15T11:00:00+01:00").unwrap();
                assert_eq!(telling::told_other(&folder), None, "{engine}, {told:?}: {name} on a line");
            }
        }
    }
}

#[test]
fn another_number_of_voices_found_is_said_whoever_told_them_on_this_transcript_alone() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    heard(&folder, 4);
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
    // A service, and the engine on this computer (#2040).
    for engine in [HOST, "sherpa-onnx"] {
        assert_eq!(other(engine, made, &["1", "2", "1"]), Some(2), "{engine}");
        assert_eq!(other(engine, made, &["1", "2", "3", "4"]), Some(4), "{engine}");
        assert_eq!(other(engine, made, &["1", "2", "3", "1"]), None, "{engine}: everyone was found");
        // The third told where no line of the call starts: the lines show two, but everyone was found.
        assert_eq!(
            other(engine, made, &["1", "2", "1", "2", "3"]),
            None,
            "{engine}: the third is on no line"
        );
        assert_eq!(other(engine, made, &[]), None, "{engine}: no line to count");
        assert_eq!(other(engine, "2026-12-14T10:42:07+01:00", &["1", "2"]), None, "{engine}");
    }
    telling::keep(&folder, 3).unwrap();
    assert_eq!(telling::told_other(&folder), None);
}

/// Said confidential, as the window says it: the file first, then the step told.
fn said_confidential(steps: &Steps, folder: &Path) {
    fs::write(folder.join("session.json"), "{}").unwrap();
    confidential::mark(folder, true).unwrap();
    assert!(!steps.withdrawn(folder), "no service was telling them yet");
}

#[test]
fn said_confidential_between_the_service_read_and_its_start_nothing_is_sent() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    fs::write(folder.join("session.json"), "{}").unwrap();
    let _one = one_at_a_time();
    let steps = program(root.path(), &format!("{SENDS}\n{WRITES}"));
    steps.gesture(&folder, Some(ADDRESS));
    let teller = service();
    // The file written, the step not told yet, then told.
    confidential::mark(&folder, true).unwrap();
    for told in [false, true] {
        if told {
            assert!(!steps.withdrawn(&folder), "no service was telling them yet");
        }
        assert_eq!(steps.may(&folder, &teller), !told);
        assert!(steps.given(&folder, 3, Some(&teller), true).unwrap().is_none(), "a number given");
        assert!(steps.written(&folder, &teller, true).unwrap().is_none(), "a transcript written");
    }
    assert!(runs(root.path()).is_empty());
}

#[test]
fn a_number_given_while_confidential_sends_nothing_once_the_meeting_no_longer_is() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    said_confidential(&steps, &folder);
    // The voices' files not here: the number is kept, nothing starts.
    steps.gesture(&folder, Some(ADDRESS));
    assert!(steps.told_by(&folder, Some(4), || None, true).unwrap().is_none());
    confidential::mark(&folder, false).unwrap();
    // The files come for another meeting: its page offers the service, nothing leaves by itself.
    assert!(!steps.may(&folder, &service()));
    assert!(steps.told_by(&folder, None, || Some(service()), true).unwrap().is_none());
    assert_eq!(telling::hint(&folder), Some(4));
    // A gesture made now counts.
    end(&given(&steps, &folder, 4).expect("asked since"));
    assert_eq!(runs(root.path()).len(), 1);
}

#[test]
fn a_service_refused_at_its_start_the_voices_are_told_on_this_computer() {
    for number in [Some(4), None] {
        let root = tempfile::tempdir().unwrap();
        let folder = meeting(root.path());
        let _one = one_at_a_time();
        let steps = program(root.path(), "exit 1");
        steps.gesture(&folder, Some(ADDRESS));
        // Said confidential once the service is read, before its start: read again, it is this computer.
        let reads = std::cell::Cell::new(0);
        let teller = || {
            reads.set(reads.get() + 1);
            if reads.get() > 1 {
                return Some(here());
            }
            said_confidential(&steps, &folder);
            Some(service())
        };
        let told = steps.told_by(&folder, number, teller, true).unwrap().expect("told here");
        end(&told);
        let runs = runs(root.path());
        assert_eq!(runs.len(), 1, "{runs:?}");
        assert!(runs[0].contains("--segmentation") && !runs[0].contains("--provider"), "{runs:?}");
        assert_eq!(telling::hint(&folder), Some(number.unwrap_or(3)));
    }
}

/// D254: a number given while a service runs passes that run's gesture on to the number, but never over one the person
/// made since for another service.
#[test]
fn a_gesture_made_for_another_service_while_one_runs_stays_its_own_once_a_number_is_given() {
    const OTHER: &str = "https://other.example/v1";
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(
        root.path(),
        &format!("case \"$*\" in *{OTHER}*) {WRITES} ;; *) {SENDS}; exec sleep 30 ;; esac"),
    );
    let first = given(&steps, &folder, 3).expect("the first service starts");
    assert_eq!(sent_soon(&steps, &folder).as_deref(), Some(HOST));
    steps.gesture(&folder, Some(OTHER));
    let other = Teller::Service(Service {
        provider: OTHER.into(),
        model: "m-other".into(),
        key: None,
    });
    let told = steps.given(&folder, 4, Some(&other), true).unwrap();
    assert_eq!(end(&first), Told::Stopped);
    assert_eq!(end(&told.expect("the other service starts on its own gesture")), Told::Made);
    let runs = runs(root.path());
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs[1].contains(&format!("--provider {OTHER} --model m-other")), "{runs:?}");
    // The first's gesture was not kept beside it.
    assert!(!steps.may(&folder, &service()));
}

#[test]
fn another_service_chosen_between_the_first_read_and_its_start_neither_is_sent_anything() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    steps.gesture(&folder, Some(ADDRESS));
    steps.chosen(Some("https://other.example/v1"));
    assert!(steps.given(&folder, 3, Some(&service()), true).unwrap().is_none());
    // A gesture made for the other still counts for it, the first refused.
    steps.gesture(&folder, Some("https://other.example/v1"));
    assert!(steps.written(&folder, &service(), true).unwrap().is_none());
    let Teller::Service(first) = service() else { unreachable!() };
    let other = Teller::Service(Service {
        provider: "https://other.example/v1".into(),
        ..first
    });
    assert!(steps.may(&folder, &other));
    assert!(runs(root.path()).is_empty());
}

#[test]
fn a_gesture_withdrawn_does_not_count_once_the_meeting_is_no_longer_confidential() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    steps.gesture(&folder, Some(ADDRESS));
    said_confidential(&steps, &folder);
    confidential::mark(&folder, false).unwrap();
    assert!(!steps.may(&folder, &service()));
    assert!(steps.written(&folder, &service(), true).unwrap().is_none());
    assert!(runs(root.path()).is_empty());
}

#[test]
fn a_gesture_whose_making_never_came_is_forgotten_and_a_run_begun_goes_on() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exec sleep 30");
    // A transcript asked again, then cancelled or failed: its page offers the service, nothing leaves by itself.
    steps.gesture(&folder, Some(ADDRESS));
    steps.forgotten(&folder);
    assert!(!steps.may(&folder, &service()));
    assert!(steps.written(&folder, &service(), true).unwrap().is_none());
    let told = given(&steps, &folder, 3).unwrap();
    steps.forgotten(&folder);
    assert_eq!(steps.running(), std::slice::from_ref(&folder));
    assert!(steps.withdrawn(&folder));
    assert_eq!(end(&told), Told::Stopped);
}

#[test]
fn two_numbers_given_at_once_the_second_is_sent_with_the_gesture_the_first_used() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    let steps = program(root.path(), "exec sleep 30");
    // Both said before either starts: one gesture for the two.
    steps.gesture(&folder, Some(ADDRESS));
    let first = given(&steps, &folder, 3).unwrap();
    let second = steps
        .given(&folder, 4, Some(&service()), true)
        .unwrap()
        .expect("the number given last is told");
    assert_eq!(end(&first), Told::Stopped);
    assert_eq!(telling::hint(&folder), Some(4));
    // Withdrawn, that gesture goes with the run.
    assert!(steps.withdrawn(&folder));
    assert_eq!(end(&second), Told::Stopped);
    assert!(!steps.may(&folder, &service()));
    // Another service chosen meanwhile, the first one's gesture is not carried to it.
    let third = given(&steps, &folder, 3).unwrap();
    steps.chosen(Some("https://other.example/v1"));
    assert!(steps.given(&folder, 4, None, true).unwrap().is_none());
    assert_eq!(end(&third), Told::Stopped);
    let Teller::Service(first) = service() else { unreachable!() };
    let other = Teller::Service(Service {
        provider: "https://other.example/v1".into(),
        ..first
    });
    assert!(!steps.may(&folder, &other), "sent to a service no gesture was made for");
}

#[test]
fn a_service_with_no_key_is_handed_none_even_one_kitokey_was_started_with() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let _one = one_at_a_time();
    // This test's program alone, started again with a key in its environment: no other test's is changed.
    if std::env::var_os("KITOKEY_PROVIDER_KEY").is_none() {
        let again = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_service_with_no_key_is_handed_none_even_one_kitokey_was_started_with",
                "--nocapture",
            ])
            .env("KITOKEY_PROVIDER_KEY", "sk-inherited")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&again.stdout);
        assert!(
            again.status.success() && said.contains("1 passed"),
            "{said}{}",
            String::from_utf8_lossy(&again.stderr)
        );
        return;
    }
    let steps = program(root.path(), "exit 1");
    steps.gesture(&folder, Some(ADDRESS));
    let Teller::Service(with) = service() else { unreachable!() };
    let without = Teller::Service(Service { key: None, ..with });
    end(&steps.written(&folder, &without, true).unwrap().expect("the step starts"));
    end(&steps.given(&folder, 3, Some(&here()), true).unwrap().expect("told here"));
    let runs = runs(root.path());
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().all(|run| run.ends_with(" key=")), "{runs:?}");
}

#[test]
fn a_service_written_for_a_log_says_whether_it_has_a_key_and_never_the_key() {
    let said = format!("{:?}", service());
    assert!(said.contains("key: true") && !said.contains("sk-voices"), "{said}");
}
