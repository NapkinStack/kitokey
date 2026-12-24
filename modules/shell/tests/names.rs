//! The names Kitokey proposes for a meeting's voices (D255): what `kitokey-summary --names` answers (`summarising/v1`),
//! kept beside the settings and never in the meeting, until the person gives one or sets it aside. Played with a script:
//! no model, no key of anyone.
#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use kitokey_shell::{
    cancel::Cancel,
    names::{self, Line, Proposed},
    speakers, voices,
};
use serde_json::{Value, json};

const MADE: &str = "2026-12-15T10:42:07+01:00";
const WHEN: &str = "2026-12-15T11:00:00+01:00";
/// The answer's last line, as `summarising/v1` writes it.
const PROPOSED: &str = r#"{"event":"proposed","voices":{"remote/1":{"line":{"speaker":"me","start":0.0},"name":"Claire"},"remote/2":{"line":{"speaker":"others","start":4.0},"name":"Hugo"}}}"#;

/// `me` at 0, voice 1 at 2 and 6, voice 2 at 4 of the call, told in `voices.json` alone, as the voices step leaves them.
fn meeting(root: &Path) -> PathBuf {
    let folder = root.join("2026-12-15_10-00");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("session.json"), r#"{"contract":"session-audio/v3","tracks":{}}"#).unwrap();
    let mut text = String::from("{\"type\":\"header\",\"contract\":\"transcript/v1\"}\n");
    for (speaker, track, start, said) in [
        ("me", "local", 0.0, "Bonjour Claire."),
        ("others", "remote", 2.0, "Bonjour."),
        ("others", "remote", 4.0, "Ici Hugo."),
        ("others", "remote", 6.0, "On commence ?"),
    ] {
        let line = json!({ "type": "segment", "speaker": speaker, "track": track, "voice": null, "start": start, "end": start + 1.0, "text": said });
        text.push_str(&format!("{line}\n"));
    }
    text.push_str(&format!("{}\n", json!({ "type": "complete", "duration": 7.0, "made": MADE })));
    fs::write(folder.join("transcript.jsonl"), text).unwrap();
    told(&folder, "2026-12-15T10:43:51+01:00");
    folder
}

fn told(folder: &Path, made: &str) {
    let told: Vec<Value> = [(2.0, "1"), (4.0, "2"), (6.0, "1")]
        .map(|(start, voice)| json!({ "track": "remote", "start": start, "voice": voice }))
        .into();
    let voices = json!({ "contract": "voices/v1", "hint": 2, "aligned_on": MADE, "engine": "sherpa-onnx", "model": "m", "made": made, "told": told });
    fs::write(folder.join("voices.json"), voices.to_string()).unwrap();
}

fn asked(root: &Path, folder: &Path, script: &str, cancel: &Cancel) -> Result<names::Found, String> {
    let program = root.join("kitokey-summary");
    fs::write(&program, format!("#!/bin/sh\n{script}\n")).unwrap();
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    names::ask(&program, folder, "http://127.0.0.1:1234/v1", "a-model", "a-key", cancel)
}

fn found() -> names::Found {
    let one = |name: &str, speaker: &str, start| Proposed {
        name: name.into(),
        line: Line {
            speaker: speaker.into(),
            start,
        },
    };
    [
        ("remote/1".to_string(), one("Claire", "me", 0.0)),
        ("remote/2".to_string(), one("Hugo", "others", 4.0)),
    ]
    .into()
}

/// Every file of a folder, by its name and bytes.
fn files(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut all: Vec<_> = fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap())
        .map(|file| (file.file_name().to_string_lossy().into_owned(), fs::read(file.path()).unwrap()))
        .collect();
    all.sort();
    all
}

fn shown(file: &Path, folder: &Path) -> Vec<String> {
    names::open(file, folder).unwrap_or_default().into_keys().collect()
}

#[test]
fn the_names_are_asked_of_the_address_given_and_read_as_the_contract_writes_them() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let script = format!(
        r#"[ "$1" = --names ] && [ "$2" = '{}' ] && [ "$3" = --provider ] && [ "$4" = http://127.0.0.1:1234/v1 ] && [ "$5" = --model ] && [ "$6" = a-model ] && [ $# = 6 ] || exit 9
[ "$KITOKEY_PROVIDER_KEY" = a-key ] || exit 8
echo '{{"event":"sending","host":"local","model":"a-model","characters":120}}'
echo '{PROPOSED}'"#,
        folder.display()
    );
    assert_eq!(asked(root.path(), &folder, &script, &Cancel::default()), Ok(found()));
    // No voice to ask about, or none named: an answer all the same.
    let none = r#"echo '{"event":"proposed","voices":{}}'"#;
    assert_eq!(asked(root.path(), &folder, none, &Cancel::default()), Ok(names::Found::new()));
}

#[test]
fn a_search_that_fails_is_never_told_as_a_meeting_that_names_nobody() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let failed = r#"echo '{"event":"failed","code":"provider.failed"}'; echo 'kitokey-summary: no name was read' >&2; exit 1"#;
    assert_eq!(
        asked(root.path(), &folder, failed, &Cancel::default()),
        Err("no name was read".into())
    );
    for script in ["exit 0", &format!("echo '{PROPOSED}'; exit 1"), r#"echo '{"event":"proposed"}'"#] {
        assert!(asked(root.path(), &folder, script, &Cancel::default()).is_err(), "{script}");
    }
}

#[test]
fn a_search_cancelled_is_stopped() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let cancel = Cancel::default();
    let (later, began) = (cancel.clone(), Instant::now());
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        later.cancel();
    });
    assert!(asked(root.path(), &folder, "exec sleep 30", &cancel).is_err());
    assert!(began.elapsed() < Duration::from_secs(10), "{:?}", began.elapsed());
}

#[test]
fn a_name_proposed_is_kept_outside_the_meeting_until_the_person_gives_it() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("config/names-proposed.json"));
    let before = files(&folder);
    assert!(names::wanted(&file, &folder), "voices told, none named, nothing asked yet");
    names::keep(&file, &folder, &found()).unwrap();
    assert_eq!(names::open(&file, &folder), Some(found()));
    assert!(!names::wanted(&file, &folder), "asked once for these voices");
    assert_eq!(files(&folder), before, "nothing of it in the meeting");
    assert!(speakers::voices(&folder).is_empty());
    // Accepted: every line of the voice, and it is proposed no more.
    voices::voice_named(&folder, "remote", 6.0, "Claire", WHEN).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/2"]);
}

#[test]
fn a_name_set_aside_stays_so_until_the_voices_are_told_again() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::keep(&file, &folder, &found()).unwrap();
    names::set_aside(&file, &folder, "remote/1", true).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/2"]);
    // Asked again on the same voices: still set aside.
    names::keep(&file, &folder, &found()).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/2"]);
    names::set_aside(&file, &folder, "remote/1", false).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/1", "remote/2"]);
    names::set_aside(&file, &folder, "remote/1", true).unwrap();
    told(&folder, "2026-12-15T12:00:00+01:00");
    assert_eq!(names::open(&file, &folder), None, "of other voices: nothing is known");
    assert!(names::wanted(&file, &folder));
    names::keep(&file, &folder, &found()).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/1", "remote/2"]);
}

#[test]
fn a_voice_the_person_named_is_neither_replaced_nor_questioned() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::keep(&file, &folder, &found()).unwrap();
    speakers::voice_written(&folder, "remote/2", "Hugues").unwrap();
    assert_eq!(shown(&file, &folder), ["remote/1"]);
    fs::write(folder.join("speakers.json"), r#"{"others":"L'équipe"}"#).unwrap();
    assert_eq!(shown(&file, &folder), Vec::<String>::new());
    fs::remove_file(&file).unwrap();
    assert!(!names::wanted(&file, &folder), "every voice of the call is named by its side");
}

#[test]
fn a_line_corrected_since_proves_nothing_any_more() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::keep(&file, &folder, &found()).unwrap();
    let transcript = folder.join("transcript.jsonl");
    let text = fs::read_to_string(&transcript).unwrap().replace("Ici Hugo.", "Ici Ugo.");
    fs::write(&transcript, text).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/1"]);
}

#[test]
fn nothing_is_wanted_of_a_meeting_whose_voices_are_not_told() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    fs::write(folder.join("voices.json"), r#"{"contract":"voices/v1","hint":2}"#).unwrap();
    assert!(!names::wanted(&file, &folder));
    fs::remove_file(folder.join("voices.json")).unwrap();
    assert!(!names::wanted(&file, &folder));
    assert!(names::keep(&file, &folder, &found()).is_err() && !file.exists());
}

#[test]
fn a_name_given_is_taken_back_and_the_meeting_is_as_it_was() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    // Another line of that voice already given by the person, to the same name: it stays theirs.
    voices::line_named(&folder, "remote", 6.0, "Claire", "2026-12-15T10:50:00+01:00").unwrap();
    let read = |folder: &Path| -> Vec<Value> {
        let text = fs::read_to_string(folder.join("transcript.jsonl")).unwrap();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    };
    let (lines, named) = (read(&folder), speakers::voices(&folder));
    voices::voice_named(&folder, "remote", 2.0, "Claire", WHEN).unwrap();
    assert_ne!(read(&folder), lines);
    voices::voice_unnamed(&folder, "remote", "1", WHEN).unwrap();
    assert_eq!((read(&folder), speakers::voices(&folder)), (lines, named));
    // The last line of a label taken back, its name goes with it.
    voices::voice_named(&folder, "remote", 4.0, "Hugo", WHEN).unwrap();
    voices::voice_unnamed(&folder, "remote", "2", WHEN).unwrap();
    assert!(!speakers::voices(&folder).values().any(|name| name == "Hugo"));
    assert_eq!(
        voices::voice_unnamed(&folder, "remote", "2", WHEN),
        Err(voices::Refused::NoSuchLine)
    );
}
