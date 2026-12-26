//! The names Kitokey proposes for a meeting's voices (D255): what `kitokey-summary --names` answers (`summarising/v1`),
//! kept beside the settings and never in the meeting, until the person gives one or sets it aside. Played with a script:
//! no model, no key of anyone.
#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::{
    cancel::Cancel,
    names::{self, Line, Proposed, Searches},
    speakers,
    voices::{self, Refused},
};
use serde_json::{Value, json};

const MADE: &str = "2026-12-15T10:42:07+01:00";
/// When the voices were told, and told again.
const TOLD: &str = "2026-12-15T10:43:51+01:00";
const TOLD_AGAIN: &str = "2026-12-15T12:00:00+01:00";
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
    told(&folder, TOLD);
    folder
}

fn told(folder: &Path, made: &str) {
    let told: Vec<Value> = [(2.0, "1"), (4.0, "2"), (6.0, "1")]
        .map(|(start, voice)| json!({ "track": "remote", "start": start, "voice": voice }))
        .into();
    let voices = json!({ "contract": "voices/v1", "hint": 2, "aligned_on": MADE, "engine": "sherpa-onnx", "model": "m", "made": made, "told": told });
    fs::write(folder.join("voices.json"), voices.to_string()).unwrap();
}

/// As `telling.rs`'s: a script being written while another test forks cannot be run (ETXTBSY, #1772).
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn asked(root: &Path, folder: &Path, script: &str, cancel: &Cancel) -> Result<names::Found, String> {
    let _one = one_at_a_time();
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
    for script in [
        "exit 0",
        &format!("echo '{PROPOSED}'; exit 1"),
        r#"echo '{"event":"proposed"}'"#,
        r#"echo '{"event":"written","voices":{}}'"#,
    ] {
        assert!(asked(root.path(), &folder, script, &Cancel::default()).is_err(), "{script}");
    }
}

#[test]
fn a_search_cancelled_is_stopped() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    let cancel = Cancel::default();
    let (later, began) = (cancel.clone(), Instant::now());
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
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
    assert!(!names::wanted(&file, &folder), "told before: never caught up");
    names::due(&file, &folder).unwrap();
    assert!(names::wanted(&file, &folder), "voices just told, none named, nothing asked yet");
    assert_eq!(names::open(&file, &folder), None);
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
    names::set_aside(&file, &folder, TOLD, "remote/1", true).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/2"]);
    // Asked again on the same voices: still set aside.
    names::keep(&file, &folder, &found()).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/2"]);
    names::set_aside(&file, &folder, TOLD, "remote/1", false).unwrap();
    assert_eq!(shown(&file, &folder), ["remote/1", "remote/2"]);
    names::set_aside(&file, &folder, TOLD, "remote/1", true).unwrap();
    told(&folder, TOLD_AGAIN);
    assert_eq!(names::open(&file, &folder), None, "of other voices: nothing is known");
    names::due(&file, &folder).unwrap();
    assert!(names::wanted(&file, &folder));
    // A page drawn before the voices were told again: its name was of another voice, none is set aside.
    assert!(names::set_aside(&file, &folder, TOLD, "remote/1", true).is_err());
    // Nor while the names of these voices are still looked for: none is proposed yet.
    assert!(names::set_aside(&file, &folder, TOLD_AGAIN, "remote/1", true).is_err());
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
    names::due(&file, &folder).unwrap();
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
fn a_name_read_in_a_longer_word_proves_nothing() {
    for (said, holds) in [
        ("Ici Hugolin.", false),
        ("Ici Hugo-Marie.", false),
        ("Ici Hugo2.", false),
        ("Ici Victor-Hugo.", false),
        ("Ici Hugolin, et Hugo.", true),
        ("Hugo- enfin, oui.", true),
        ("L'Hugo.", true),
    ] {
        let root = tempfile::tempdir().unwrap();
        let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
        names::keep(&file, &folder, &found()).unwrap();
        rewritten(&folder, |line| {
            if line["start"] == 4.0 {
                line["text"] = json!(said);
            }
        });
        assert_eq!(shown(&file, &folder).contains(&"remote/2".to_string()), holds, "{said}");
    }
}

/// A page drawn before the voices were told again: « 1 » may be another person since.
#[test]
fn an_answer_on_voices_told_again_since_is_refused_and_changes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::keep(&file, &folder, &found()).unwrap();
    names::give(&folder, TOLD, 2.0, "Claire", WHEN).unwrap();
    told(&folder, TOLD_AGAIN);
    names::keep(&file, &folder, &found()).unwrap();
    let (before, kept) = (files(&folder), fs::read(&file).unwrap());
    assert_eq!(names::give(&folder, TOLD, 4.0, "Hugo", WHEN), Err(Refused::Changed));
    assert_eq!(names::take_back(&folder, TOLD, "1", "Claire", WHEN), Err(Refused::Changed));
    for aside in [true, false] {
        assert_eq!(names::set_aside(&file, &folder, TOLD, "remote/2", aside), Err(Refused::Changed));
    }
    assert_eq!((files(&folder), fs::read(&file).unwrap()), (before, kept));
    // On the voices as they stand, each is taken.
    names::set_aside(&file, &folder, TOLD_AGAIN, "remote/2", true).unwrap();
    names::take_back(&folder, TOLD_AGAIN, "1", "Claire", WHEN).unwrap();
    names::give(&folder, TOLD_AGAIN, 4.0, "Hugo", WHEN).unwrap();
    // No voices at all any more: refused too.
    fs::remove_file(folder.join("voices.json")).unwrap();
    assert_eq!(names::give(&folder, TOLD_AGAIN, 2.0, "Claire", WHEN), Err(Refused::Changed));
    assert_eq!(
        names::set_aside(&file, &folder, TOLD_AGAIN, "remote/1", true),
        Err(Refused::Changed)
    );
}

#[test]
fn a_voice_named_otherwise_since_keeps_the_persons_name() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    names::give(&folder, TOLD, 2.0, " Anne ", WHEN).unwrap();
    voices::voice_named(&folder, "remote", 2.0, "Paul", "2026-12-15T11:05:00+01:00").unwrap();
    let before = files(&folder);
    assert_eq!(names::take_back(&folder, TOLD, "1", "Anne", WHEN), Err(Refused::Changed));
    assert_eq!(files(&folder), before);
    // Named as it was given again, it is taken back.
    voices::voice_named(&folder, "remote", 2.0, "Anne", "2026-12-15T11:06:00+01:00").unwrap();
    names::take_back(&folder, TOLD, "1", "Anne", WHEN).unwrap();
    assert!(speakers::voices(&folder).is_empty());
}

#[test]
fn nothing_is_wanted_of_a_meeting_whose_voices_are_not_told() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    fs::write(folder.join("voices.json"), r#"{"contract":"voices/v1","hint":2}"#).unwrap();
    assert!(names::due(&file, &folder).is_err() && !names::wanted(&file, &folder));
    fs::remove_file(folder.join("voices.json")).unwrap();
    assert!(names::due(&file, &folder).is_err() && !names::wanted(&file, &folder));
    assert!(names::keep(&file, &folder, &found()).is_err() && !file.exists());
}

#[test]
fn a_transcript_made_again_since_leaves_no_name_wanted() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::due(&file, &folder).unwrap();
    assert!(names::wanted(&file, &folder));
    let (transcript, again) = (folder.join("transcript.jsonl"), "2026-12-15T12:00:00+01:00");
    let text = fs::read_to_string(&transcript).unwrap().replace(MADE, again);
    fs::write(&transcript, text).unwrap();
    assert!(!names::wanted(&file, &folder), "its voices were told on the one before");
    assert!(names::due(&file, &folder).is_err(), "nor due again until they are told on this one");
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
    voices::voice_unnamed(&folder, "remote", "1", "Claire", WHEN).unwrap();
    assert_eq!((read(&folder), speakers::voices(&folder)), (lines, named));
    // The last line of a label taken back, its name goes with it.
    voices::voice_named(&folder, "remote", 4.0, "Hugo", WHEN).unwrap();
    voices::voice_unnamed(&folder, "remote", "2", "Hugo", WHEN).unwrap();
    assert!(!speakers::voices(&folder).values().any(|name| name == "Hugo"));
    assert_eq!(
        voices::voice_unnamed(&folder, "remote", "2", "Hugo", WHEN),
        Err(Refused::NoSuchLine)
    );
}

/// The transcript's lines rewritten by `change`, each read then written again.
fn rewritten(folder: &Path, change: impl Fn(&mut Value)) {
    let file = folder.join("transcript.jsonl");
    let lines = fs::read_to_string(&file).unwrap();
    let lines = lines.lines().map(|line| {
        let mut line = serde_json::from_str(line).unwrap();
        change(&mut line);
        format!("{line}\n")
    });
    let text: String = lines.collect();
    fs::write(&file, text).unwrap();
}

#[test]
fn a_name_is_read_on_its_own_line_alone_not_elsewhere_nor_on_the_other_track() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::keep(&file, &folder, &found()).unwrap();
    // « Hugo » said at another time of the call, and at that very time on the other track: neither is the line shown.
    rewritten(&folder, |line| {
        if line["start"] == 4.0 {
            line["text"] = json!("Ici.");
        } else if line["start"] == 6.0 {
            line["text"] = json!("Hugo ?");
        } else if line["track"] == "local" {
            (line["start"], line["end"], line["text"]) = (json!(4.0), json!(5.0), json!("Hugo ?"));
        }
    });
    assert_eq!(shown(&file, &folder), Vec::<String>::new());
}

#[test]
fn two_meetings_are_kept_side_by_side_and_only_those_due_are_listed() {
    let root = tempfile::tempdir().unwrap();
    let (first, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    let second = root.path().join("2026-12-15_11-00");
    fs::create_dir(&second).unwrap();
    for (name, bytes) in files(&first) {
        fs::write(second.join(name), bytes).unwrap();
    }
    names::due(&file, &first).unwrap();
    names::due(&file, &second).unwrap();
    assert_eq!(names::all_wanted(&file, root.path()), [first.clone(), second.clone()]);
    names::keep(&file, &first, &found()).unwrap();
    assert_eq!(names::all_wanted(&file, root.path()), std::slice::from_ref(&second));
    names::keep(&file, &second, &names::Found::new()).unwrap();
    assert_eq!(shown(&file, &first), ["remote/1", "remote/2"]);
    assert!(names::nobody(&file, &second) && !names::nobody(&file, &first));
}

#[test]
fn nobody_named_is_said_only_while_a_voice_is_unnamed() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    // A voice given to a line of the microphone is none of the call's.
    voices::line_named(&folder, "local", 0.0, "Karim", WHEN).unwrap();
    names::keep(&file, &folder, &names::Found::new()).unwrap();
    assert!(names::nobody(&file, &folder));
    assert_eq!(
        names::unheard(&file, &folder),
        ["remote/1".to_string(), "remote/2".to_string()].into()
    );
    names::keep(&file, &folder, &[("remote/2".to_string(), found()["remote/2"].clone())].into()).unwrap();
    names::set_aside(&file, &folder, TOLD, "remote/2", true).unwrap();
    assert_eq!(
        names::unheard(&file, &folder),
        ["remote/1".to_string()].into(),
        "set aside is not unheard"
    );
    names::keep(&file, &folder, &names::Found::new()).unwrap();
    fs::write(folder.join("speakers.json"), r#"{"others":"L'équipe"}"#).unwrap();
    assert!(!names::nobody(&file, &folder));
}

#[test]
fn a_name_taken_back_leaves_the_voice_named_in_the_same_second() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    voices::voice_named(&folder, "remote", 2.0, "Claire", WHEN).unwrap();
    voices::voice_named(&folder, "remote", 4.0, "Hugo", WHEN).unwrap();
    voices::voice_unnamed(&folder, "remote", "1", "Claire", WHEN).unwrap();
    let named: Vec<String> = speakers::voices(&folder).into_values().collect();
    assert_eq!(named, ["Hugo"]);
    assert_eq!(voices::voice_unnamed(&folder, "remote", "2", "Hugo", WHEN), Ok(()));
    assert!(!folder.join("speakers.json").exists(), "no name left, no file");
}

#[test]
fn a_name_taken_back_on_the_call_leaves_the_same_name_given_at_the_microphone() {
    let root = tempfile::tempdir().unwrap();
    let folder = meeting(root.path());
    // Both tracks speak at the same time, and are named alike in the same second.
    rewritten(&folder, |line| {
        if line["track"] == "local" {
            (line["start"], line["end"]) = (json!(2.0), json!(3.0));
        }
    });
    voices::line_named(&folder, "local", 2.0, "Claire", WHEN).unwrap();
    let read = || -> Vec<Value> {
        let text = fs::read_to_string(folder.join("transcript.jsonl")).unwrap();
        text.lines().map(|line| serde_json::from_str(line).unwrap()).collect()
    };
    let (lines, named) = (read(), speakers::voices(&folder));
    voices::voice_named(&folder, "remote", 2.0, "Claire", WHEN).unwrap();
    assert_eq!((named.len(), speakers::voices(&folder).len()), (1, 2));
    voices::voice_unnamed(&folder, "remote", "1", "Claire", WHEN).unwrap();
    assert_eq!((read(), speakers::voices(&folder)), (lines, named));
}

/// Waits for `holds`, five seconds at most.
fn soon(holds: impl Fn() -> bool) -> bool {
    let until = Instant::now() + Duration::from_secs(5);
    while Instant::now() < until && !holds() {
        thread::sleep(Duration::from_millis(10));
    }
    holds()
}

#[test]
fn a_search_gives_way_to_what_the_person_asks_and_is_taken_up_again() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::due(&file, &folder).unwrap();
    let (searches, busy, asked) = (Searches::default(), AtomicBool::new(true), AtomicUsize::new(0));
    let ask = |_: &Path, cancel: &Cancel| {
        if asked.fetch_add(1, Ordering::SeqCst) > 0 {
            return Ok(found());
        }
        soon(|| cancel.cancelled());
        Err("stopped".to_string())
    };
    thread::scope(|scope| {
        scope.spawn(|| searches.take_up(&file, root.path(), &|| busy.load(Ordering::SeqCst), &ask));
        thread::sleep(Duration::from_millis(900));
        assert_eq!(asked.load(Ordering::SeqCst), 0, "a making asked goes first");
        busy.store(false, Ordering::SeqCst);
        assert!(soon(|| asked.load(Ordering::SeqCst) == 1));
        let began = Instant::now();
        busy.store(true, Ordering::SeqCst);
        assert!(
            soon(|| !searches.running()) && began.elapsed() < Duration::from_millis(500),
            "stopped at once"
        );
        thread::sleep(Duration::from_millis(900));
        assert_eq!(asked.load(Ordering::SeqCst), 1, "nothing beside it");
        assert!(!searches.failed(&folder) && names::wanted(&file, &folder), "no failure: still due");
        busy.store(false, Ordering::SeqCst);
    });
    assert_eq!(asked.load(Ordering::SeqCst), 2);
    assert_eq!(names::open(&file, &folder), Some(found()));
    assert_eq!(searches.told(&folder), 1, "its page is drawn again");
}

#[test]
fn voices_named_while_the_search_waits_are_not_asked_about() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::due(&file, &folder).unwrap();
    let (searches, looked) = (Searches::default(), AtomicUsize::new(0));
    // The person names their side while something else goes first.
    let busy = || {
        if looked.fetch_add(1, Ordering::SeqCst) == 0 {
            fs::write(folder.join("speakers.json"), r#"{"others":"L'équipe"}"#).unwrap();
        }
        false
    };
    searches.take_up(&file, root.path(), &busy, &|_, _| panic!("nobody is left to ask about"));
    assert!(looked.load(Ordering::SeqCst) > 0 && !searches.failed(&folder));
}

#[test]
fn a_quit_stops_the_search_and_leaves_it_due() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::due(&file, &folder).unwrap();
    let (searches, asked) = (Searches::default(), AtomicUsize::new(0));
    let ask = |_: &Path, cancel: &Cancel| {
        if asked.fetch_add(1, Ordering::SeqCst) > 0 {
            return Ok(found());
        }
        soon(|| cancel.cancelled());
        Err("stopped".to_string())
    };
    thread::scope(|scope| {
        scope.spawn(|| searches.take_up(&file, root.path(), &|| false, &ask));
        assert!(soon(|| searches.running()));
        searches.end();
    });
    assert!(names::wanted(&file, &folder) && !searches.failed(&folder));
    searches.take_up(&file, root.path(), &|| false, &ask);
    assert_eq!(asked.load(Ordering::SeqCst), 1, "none starts any more");
}

#[test]
fn a_quit_just_before_a_search_starts_stops_it_too() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::due(&file, &folder).unwrap();
    let (searches, looked, stopped) = (Searches::default(), AtomicUsize::new(0), AtomicBool::new(false));
    // The fifth look is the last one before the search: `end` sees none running yet.
    let busy = || {
        if looked.fetch_add(1, Ordering::SeqCst) == 4 {
            searches.end();
        }
        false
    };
    let ask = |_: &Path, cancel: &Cancel| {
        stopped.store(cancel.cancelled(), Ordering::SeqCst);
        Err("stopped".to_string())
    };
    searches.take_up(&file, root.path(), &busy, &ask);
    assert!(stopped.load(Ordering::SeqCst), "the search was told to stop before it began");
    assert!(names::wanted(&file, &folder) && !searches.failed(&folder), "still due");
}

#[test]
fn a_search_that_failed_is_said_and_not_made_again_unasked() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    let (searches, asked) = (Searches::default(), AtomicUsize::new(0));
    searches.due(&file, &folder).unwrap();
    let ask = |_: &Path, _: &Cancel| {
        // Made again and again: stopped here, for the count below to say it.
        if asked.fetch_add(1, Ordering::SeqCst) > 1 {
            searches.end();
        }
        Err("no".to_string())
    };
    let take_up = || searches.take_up(&file, root.path(), &|| false, &ask);
    take_up();
    take_up();
    assert_eq!(
        (asked.load(Ordering::SeqCst), searches.told(&folder)),
        (1, 2),
        "due, then failed: drawn again twice"
    );
    assert_eq!(searches.all_told(), [(folder.clone(), 2)].into());
    assert!(searches.failed(&folder));
    searches.again(&folder);
    assert!(!searches.failed(&folder));
    take_up();
    assert_eq!(asked.load(Ordering::SeqCst), 2);
    assert!(searches.failed(&folder));
    told(&folder, "2026-12-15T12:43:51+01:00");
    assert!(!searches.failed(&folder), "that search was on the voices before");
}

#[test]
fn names_read_on_voices_told_again_meanwhile_are_looked_for_again() {
    let root = tempfile::tempdir().unwrap();
    let (folder, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    names::due(&file, &folder).unwrap();
    let asked = Mutex::new(Vec::new());
    let ask = |folder: &Path, _: &Cancel| {
        let mut asked = asked.lock().unwrap();
        asked.push(());
        if asked.len() == 1 {
            told(folder, "2026-12-15T12:00:00+01:00");
            names::due(&file, folder).unwrap();
            return Ok(names::Found::new());
        }
        Ok(found())
    };
    Searches::default().take_up(&file, root.path(), &|| false, &ask);
    assert_eq!(asked.lock().unwrap().len(), 2);
    assert_eq!(names::open(&file, &folder), Some(found()));
}

#[test]
fn the_meeting_told_last_is_searched_first_and_a_meeting_deleted_leaves_no_name() {
    let root = tempfile::tempdir().unwrap();
    let (first, file) = (meeting(root.path()), root.path().join("names-proposed.json"));
    let second = root.path().join("2026-12-15_11-00");
    fs::create_dir(&second).unwrap();
    for (name, bytes) in files(&first) {
        fs::write(second.join(name), bytes).unwrap();
    }
    names::due(&file, &first).unwrap();
    names::due(&file, &second).unwrap();
    let asked = Mutex::new(Vec::new());
    let ask = |folder: &Path, _: &Cancel| {
        asked.lock().unwrap().push(folder.to_path_buf());
        Ok(found())
    };
    Searches::default().take_up(&file, root.path(), &|| false, &ask);
    assert_eq!(*asked.lock().unwrap(), [second.clone(), first.clone()]);
    fs::remove_dir_all(&first).unwrap();
    names::due(&file, &second).unwrap();
    assert!(!fs::read_to_string(&file).unwrap().contains("Claire"));
}
