//! The voices step, started by the shell (D200, ADR-0023): a number given keeps a `voices.json`
//! with its hint, and once the transcript is complete starts `kitokey-voices` on the meeting, as
//! the shell starts transcription (ADR-0013). Played with a script given the same arguments: no
//! model, no sound. A segment's voice is read in the order `voices/v1` sets.
#![cfg(unix)]

use std::{
    collections::HashMap,
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, mpsc::Receiver},
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    model::Published,
    registry::{Hint, Voices},
    telling::{self, Model, Offer, Offered, Steps, Teller, Told},
};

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
    assert_eq!(end(&told), Told::Failed("the models were refused".into()));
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

/// D254: why a complete transcript's voices cannot be told. What nothing mends is said first: nobody else to tell apart.
#[test]
fn a_meeting_whose_voices_cannot_be_told_says_which_of_the_three_it_is() {
    use telling::Untold::{Alone, Off, Old};
    let root = tempfile::tempdir().unwrap();
    let written = |name: &str, tracks: &[&str], end: &str| {
        let folder = root.path().join(name);
        fs::create_dir(&folder).unwrap();
        let segments: String = tracks
            .iter()
            .enumerate()
            .map(|(at, track)| format!("{{\"type\":\"segment\",\"track\":\"{track}\",\"start\":{at}.0,\"end\":{at}.5,\"text\":\"a\"}}\n"))
            .collect();
        fs::write(folder.join("transcript.jsonl"), segments + end).unwrap();
        folder
    };
    let dated = format!("{{\"type\":\"complete\",\"duration\":1.0,\"made\":\"{MADE}\"}}\n");
    let undated = "{\"type\":\"complete\",\"duration\":1.0}\n";
    let called = written("called", &["local", "remote"], &dated);
    let old = written("old", &["remote"], undated);
    let alone = written("alone", &["local", "local"], &dated);
    let old_alone = written("old-alone", &["local"], undated);
    let empty = written("empty", &[], &dated);
    let making = written("making", &["local"], "");
    for (folder, on, why) in [
        (&called, true, None),
        (&called, false, Some(Off)),
        (&old, true, Some(Old)),
        (&old, false, Some(Off)),
        (&alone, true, Some(Alone)),
        (&alone, false, Some(Alone)),
        (&old_alone, true, Some(Alone)),
        (&empty, true, Some(Alone)),
        // Still made, or stopped: nothing is said of its voices yet.
        (&making, true, None),
        (&making, false, None),
    ] {
        assert_eq!(telling::untold(folder, on), why, "{} {on}", folder.display());
        assert_eq!(
            telling::asked(folder, on),
            why.is_none() && folder != &making,
            "{} {on}",
            folder.display()
        );
    }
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
    // What the step told stays read under the person's word, on its own track alone.
    assert_eq!((read.told("remote", 6.0), read.told("local", 6.0)), (Some("2"), None));
    // Told on another transcript: not read.
    fs::write(folder.join(telling::FILE), told("2026-12-14T09:00:00+01:00")).unwrap();
    let read = telling::Read::of(&folder);
    assert_eq!(read.voice("remote", 0.0), None);
    assert_eq!(read.voice("remote", 6.0).as_deref(), Some("#Léa"));
    // A file that does not read is no voice, never a failure.
    fs::write(folder.join(telling::FILE), "{").unwrap();
    assert_eq!(telling::Read::of(&folder).voice("remote", 0.0), None);
}

/// `transcript/v1`: a voice given `null` is one the person says is not known; the step's never takes its place.
#[test]
fn a_voice_the_person_says_is_not_known_is_never_read_from_voices_json() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let transcript = folder.join("transcript.jsonl");
    let text = fs::read_to_string(&transcript).unwrap();
    let unknown = text.replace("\"#Léa\"", "null");
    assert_ne!(unknown, text);
    fs::write(&transcript, unknown).unwrap();
    let told = format!(
        r#"{{"contract":"voices/v1","hint":2,"aligned_on":"{MADE}","engine":"e","model":"m","made":"{MADE}","told":[{{"track":"remote","start":0.0,"voice":"1"}},{{"track":"remote","start":6.0,"voice":"2"}}]}}"#
    );
    fs::write(folder.join(telling::FILE), told).unwrap();
    let read = telling::Read::of(&folder);
    assert_eq!(read.voice("remote", 0.0).as_deref(), Some("1"));
    assert_eq!(read.voice("remote", 6.0), None);
    let kitokey_shell::meeting::Read::Present(shown) = telling::shown(&folder) else {
        panic!("the transcript is read");
    };
    assert_eq!(shown.segments[2].voice, None);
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

/// The two files as the list names them, and where they are kept, none there.
fn listed() -> (Voices, tempfile::TempDir) {
    let file = |name: &str, bytes| Published {
        address: Box::leak(format!("https://huggingface.co/k2/{name}").into_boxed_str()),
        host: "huggingface.co",
        bytes,
        sha256: "",
    };
    let voices = Voices {
        segmentation: file("model.onnx", 90),
        embedding: file("campplus.onnx", 240),
        threshold: 0.5,
        hint: Hint::Exact,
    };
    (voices, tempfile::tempdir().unwrap())
}

#[test]
fn the_steps_model_is_here_only_with_both_its_files() {
    let (voices, models) = listed();
    assert_eq!(telling::here(&voices, models.path()), None);
    fs::write(models.path().join("model.onnx"), "s").unwrap();
    assert_eq!(telling::here(&voices, models.path()), None);
    fs::write(models.path().join("campplus.onnx"), "e").unwrap();
    let model = telling::here(&voices, models.path()).unwrap();
    assert_eq!(model.segmentation, models.path().join("model.onnx"));
    assert_eq!(model.embedding, models.path().join("campplus.onnx"));
    assert_eq!(model.threshold, 0.5);
}

/// #1795: what the page says of the files, from nothing asked to both here — one total, that never goes back.
#[test]
fn the_files_not_here_are_offered_and_their_fetch_said_as_one() {
    let (voices, models) = listed();
    let on = |file: &str, held| Some((file.to_string(), held, 1000));
    let offer = |queued, on: Option<(String, u64, u64)>, failed: Option<&str>| {
        telling::offer(&voices, models.path(), queued, on.as_ref(), failed.map(str::to_string))
    };
    let said = |offer: Option<Offer>| offer.map(|offer| (offer.state, offer.missing, offer.held, offer.bytes, offer.said));
    assert_eq!(said(offer(false, None, None)), Some((Offered::Offer, 330, 0, 330, None)));
    // Another model on its way, theirs not asked: offered all the same, never waiting.
    assert_eq!(offer(false, on("ggml.bin", 5), None).unwrap().state, Offered::Offer);
    assert_eq!(offer(true, on("ggml.bin", 5), None).unwrap().state, Offered::Waiting);
    assert_eq!(
        said(offer(true, on("model.onnx", 60), None)),
        Some((Offered::Coming, 330, 60, 330, None))
    );
    // Cut: why, and only once nothing of theirs is asked any more.
    assert_eq!(
        said(offer(false, None, Some("cut"))),
        Some((Offered::Failed, 330, 0, 330, Some("cut".into())))
    );
    assert_eq!(said(offer(true, None, Some("cut"))), Some((Offered::Coming, 330, 0, 330, None)));
    // The first file in its place, its fetch read just before: its bytes counted once. Then between the two files.
    fs::write(models.path().join("model.onnx"), "s").unwrap();
    assert_eq!(said(offer(true, on("model.onnx", 90), None)).unwrap().2, 90);
    assert_eq!(said(offer(true, None, None)), Some((Offered::Coming, 240, 90, 330, None)));
    assert_eq!(
        said(offer(true, on("campplus.onnx", 100), None)),
        Some((Offered::Coming, 240, 190, 330, None))
    );
    fs::write(models.path().join("campplus.onnx"), "e").unwrap();
    assert_eq!(offer(true, on("campplus.onnx", 240), Some("cut")), None);
}

#[test]
fn a_meetings_voices_wait_until_they_are_made_on_its_transcript() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    let _one = one_at_a_time();
    assert!(!telling::waits(&folder, true), "no number kept");
    telling::keep(&folder, 2).unwrap();
    assert!(telling::waits(&folder, true));
    assert!(!telling::waits(&folder, false), "the step off");
    let steps = program(root.path(), WRITES);
    assert!(steps.made().is_empty());
    assert_eq!(end(&steps.written(&folder, &model(), true).unwrap().unwrap()), Told::Made);
    assert!(!telling::waits(&folder, true));
    assert_eq!(steps.made(), HashMap::from([(folder, 1)]));
}

#[test]
fn once_kitokey_quits_no_step_starts() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    telling::keep(&folder, 2).unwrap();
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    steps.end();
    assert!(steps.written(&folder, &model(), true).unwrap().is_none());
    thread::sleep(Duration::from_millis(300));
    assert!(runs(root.path()).is_empty());
    assert!(telling::waits(&folder, true), "made at the next start");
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

/// D263: where a meeting's voices stand, from its files alone (`voices/v1`): told on this very transcript, told on
/// another, still to tell, nobody to tell apart, or off in Settings.
#[test]
fn a_meetings_voices_say_where_they_stand_on_its_transcript() {
    use telling::{Stage, stage};
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), None);
    assert_eq!(stage(&folder, true), Stage::Todo, "no transcript whole yet");
    assert_eq!(stage(&folder, false), Stage::Off);
    meeting(root.path(), Some(MADE));
    assert_eq!(stage(&folder, true), Stage::Todo, "the number not given");
    telling::keep(&folder, 2).unwrap();
    assert_eq!(stage(&folder, true), Stage::Todo, "given, not told yet: never no longer matching");
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert_eq!(end(&steps.written(&folder, &model(), true).unwrap().unwrap()), Told::Made);
    assert_eq!(stage(&folder, true), Stage::Done);
    assert_eq!(
        stage(&folder, false),
        Stage::Done,
        "told already: turned off since, they are still there"
    );
    // The transcript made again: the voices are those of another.
    meeting(root.path(), Some("2026-12-16T09:00:00+01:00"));
    assert_eq!(stage(&folder, true), Stage::Stale);
    assert_eq!(stage(&folder, false), Stage::Off, "off, nothing offers to tell them again");
    telling::keep(&folder, 1).unwrap();
    assert_eq!(stage(&folder, true), Stage::Alone, "one person: nobody to tell apart");
    telling::keep(&folder, 2).unwrap();
    let transcript = folder.join("transcript.jsonl");
    let mine = fs::read_to_string(&transcript).unwrap();
    let mine: Vec<&str> = mine.lines().filter(|line| !line.contains("remote")).collect();
    fs::write(&transcript, mine.join("\n")).unwrap();
    assert_eq!(stage(&folder, true), Stage::Alone, "nobody spoke on the call");
}

/// D263, criterion 2: voices told on another transcript are not told again by themselves, at a start or as the files
/// come: only a gesture made on the meeting does. Those never told still are (D200, #1795).
#[test]
fn voices_told_on_another_transcript_wait_for_a_gesture_those_never_told_do_not() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    assert!(!telling::left_to_tell(&folder, true, true), "no number kept");
    telling::keep(&folder, 2).unwrap();
    assert!(telling::left_to_tell(&folder, true, false), "never told");
    assert!(!telling::left_to_tell(&folder, false, true), "the step off");
    let _one = one_at_a_time();
    let steps = program(root.path(), WRITES);
    assert_eq!(end(&steps.written(&folder, &model(), true).unwrap().unwrap()), Told::Made);
    assert!(!telling::left_to_tell(&folder, true, true), "told already");
    meeting(root.path(), Some("2026-12-16T09:00:00+01:00"));
    assert!(!telling::left_to_tell(&folder, true, false), "told on another, nothing pressed");
    assert!(telling::left_to_tell(&folder, true, true), "told on another, asked for");
}

/// D263: a step on this computer that failed is said too, until it starts again.
#[test]
fn the_voices_not_told_are_said_by_their_meeting_until_the_step_starts_again() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path(), Some(MADE));
    telling::keep(&folder, 2).unwrap();
    let _one = one_at_a_time();
    let steps = program(root.path(), "exit 1");
    assert!(steps.failures().is_empty());
    assert!(matches!(
        end(&steps.written(&folder, &model(), true).unwrap().unwrap()),
        Told::Failed(_)
    ));
    assert_eq!(steps.failures(), std::slice::from_ref(&folder));
    steps.gesture(&folder, None);
    assert!(steps.failures().is_empty());
}
