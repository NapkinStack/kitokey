//! The voices step (ADR-0023, D199), tried with a diarizer played here: it tells a turn wherever
//! the call's track is not silent, its label the loudness it holds. No model, no voice of anyone.

use std::{fs, io, path::Path};

use kitokey_voices::{Diarizer, Told, Turn, tell};
use serde_json::{Value, json};

/// Each stretch of non-silent samples is one turn, labelled by its loudness, so that two
/// loudnesses are two voices. It can be told to fail, and it counts what it was asked.
#[derive(Default)]
struct Played {
    asked: Vec<Option<u32>>,
    fails: bool,
}

impl Diarizer for Played {
    fn name(&self) -> (String, String) {
        ("played".into(), "a-model".into())
    }

    fn voices(&mut self, track: &[f32], hint: Option<u32>) -> io::Result<Told> {
        self.asked.push(hint);
        if self.fails {
            return Err(io::Error::other("the engine stopped"));
        }
        let mut turns: Vec<Turn> = Vec::new();
        let mut since: Option<(usize, i32)> = None;
        for (at, sample) in track.iter().chain(&[0.0]).enumerate() {
            let loud = (sample * 10.0).round() as i32;
            match since {
                Some((start, was)) if was != loud => {
                    // Labelled 9 less its loudness: the engine's own labels, numbered again by the step.
                    let label = 9 - was as u32;
                    turns.push(Turn {
                        start: start as f64 / 16_000.0,
                        end: at as f64 / 16_000.0,
                        label,
                    });
                    since = (loud != 0).then_some((at, loud));
                }
                None if loud != 0 => since = Some((at, loud)),
                _ => {}
            }
        }
        Ok(Told {
            turns,
            ran_on: Some("processor".into()),
        })
    }
}

/// The call's track of a `session-audio/v1` meeting: `seconds` long, each stretch at its loudness.
fn track(path: &Path, seconds: f64, stretches: &[(f64, f64, f32)]) {
    let mut bytes = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff".to_vec();
    for n in 0..(seconds * 16_000.0) as usize {
        let at = n as f64 / 16_000.0;
        let loud = stretches
            .iter()
            .find(|(from, to, _)| (*from..*to).contains(&at))
            .map_or(0.0, |s| s.2);
        bytes.extend_from_slice(&((loud * 32767.0) as i16).to_le_bytes());
    }
    fs::write(path, bytes).unwrap();
}

const MADE: &str = "2026-12-15T10:42:07+01:00";

/// A stopped meeting whose transcript is complete: two voices on the call's track (loudness 0.5
/// then 0.8, then 0.5 again), one segment of `local` that overlaps them, and the hint given.
fn meeting(hint: Option<u32>) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();
    fs::write(
        at.join("session.json"),
        r#"{"contract":"session-audio/v1","started":"2026-12-15T10:30:00+01:00","stopped":"2026-12-15T10:31:00+01:00"}"#,
    )
    .unwrap();
    track(&at.join("me.wav"), 20.0, &[(1.0, 2.0, 0.5)]);
    track(&at.join("others.wav"), 20.0, &[(1.0, 4.0, 0.5), (5.0, 9.0, 0.8), (10.0, 12.0, 0.5)]);
    let segment = |speaker: &str, track: &str, start: f64, end: f64| json!({"type": "segment", "speaker": speaker, "track": track, "voice": null, "start": start, "end": end, "text": "…"});
    let lines = [
        json!({"type": "header", "contract": "transcript/v1", "engine": "played", "model": "a-model", "language": "fr", "context": null}),
        segment("me", "local", 1.0, 2.0),
        // Mostly the first voice, a little of the second: it takes the first.
        segment("others", "remote", 1.2, 5.6),
        segment("others", "remote", 5.6, 8.9),
        // Where no turn is: no voice told.
        segment("others", "remote", 13.0, 14.0),
        segment("others", "remote", 10.1, 11.9),
        json!({"type": "complete", "duration": 20.0, "made": MADE}),
    ];
    let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
    fs::write(at.join("transcript.jsonl"), text).unwrap();
    if let Some(hint) = hint {
        fs::write(at.join("voices.json"), json!({"contract": "voices/v1", "hint": hint}).to_string()).unwrap();
    }
    folder
}

fn voices(folder: &Path) -> Value {
    serde_json::from_slice(&fs::read(folder.join("voices.json")).unwrap()).unwrap()
}

/// `voices.json` without `made`, which each run writes anew (D93).
fn unmade(folder: &Path) -> Value {
    let mut file = voices(folder);
    assert!(file["made"].is_string(), "{file}");
    file.as_object_mut().unwrap().remove("made");
    file
}

#[test]
fn each_segment_of_remote_takes_the_turn_covering_most_of_it_labels_counted_by_first_speech() {
    let folder = meeting(Some(2));
    let before = fs::read(folder.path().join("transcript.jsonl")).unwrap();
    let mut engine = Played::default();
    tell(folder.path(), &mut engine).unwrap();
    assert_eq!(engine.asked, [Some(2)]);
    let file = voices(folder.path());
    assert_eq!(file["contract"], "voices/v1");
    assert_eq!(file["hint"], 2);
    assert_eq!(file["aligned_on"], MADE);
    assert_eq!(
        (&file["engine"], &file["model"], &file["ran_on"]),
        (&json!("played"), &json!("a-model"), &json!("processor"))
    );
    assert!(file["made_in"].as_f64().unwrap() >= 0.0, "{file}");
    // The engine's 4 (0.5) speaks first: it is « 1 »; its 1 (0.8) is « 2 ». Not 13.0: no turn.
    assert_eq!(
        file["told"],
        json!([
            {"track": "remote", "start": 1.2, "voice": "1"},
            {"track": "remote", "start": 5.6, "voice": "2"},
            {"track": "remote", "start": 10.1, "voice": "1"},
        ])
    );
    assert_eq!(
        fs::read(folder.path().join("transcript.jsonl")).unwrap(),
        before,
        "the transcript is never written"
    );
}

#[test]
fn a_number_of_one_tells_no_voice_and_asks_no_engine() {
    let folder = meeting(Some(1));
    let mut engine = Played::default();
    tell(folder.path(), &mut engine).unwrap();
    assert!(engine.asked.is_empty());
    let file = voices(folder.path());
    assert_eq!(
        (&file["hint"], &file["aligned_on"], &file["told"]),
        (&json!(1), &json!(MADE), &json!([]))
    );
    assert!(file["made"].is_string());
    assert!(file.get("engine").is_none() && file.get("model").is_none(), "{file}");
    assert!(!folder.path().join("derived").exists());
}

#[test]
fn without_a_number_or_a_complete_transcript_nothing_runs_and_nothing_is_written() {
    let none = meeting(None);
    let mut engine = Played::default();
    assert!(tell(none.path(), &mut engine).is_err());
    assert!(!none.path().join("voices.json").exists());

    let going = meeting(Some(2));
    let path = going.path().join("transcript.jsonl");
    let text = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        text.lines()
            .filter(|line| !line.contains("complete"))
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    )
    .unwrap();
    let kept = fs::read(going.path().join("voices.json")).unwrap();
    assert!(tell(going.path(), &mut engine).is_err());
    assert_eq!(
        fs::read(going.path().join("voices.json")).unwrap(),
        kept,
        "the hint stays as the shell wrote it"
    );

    // A transcript with no `made` has nothing to tie the voices to (ADR-0023).
    let old = meeting(Some(2));
    let path = old.path().join("transcript.jsonl");
    fs::write(
        &path,
        fs::read_to_string(&path).unwrap().replace(&format!(r#","made":"{MADE}""#), ""),
    )
    .unwrap();
    assert!(tell(old.path(), &mut engine).is_err());
    assert!(engine.asked.is_empty(), "no engine asked");
}

#[test]
fn an_engine_that_fails_leaves_the_hint_and_no_turns() {
    let folder = meeting(Some(2));
    let mut engine = Played {
        fails: true,
        ..Played::default()
    };
    assert!(tell(folder.path(), &mut engine).is_err());
    assert_eq!(voices(folder.path()), json!({"contract": "voices/v1", "hint": 2}));
    assert!(!folder.path().join("derived/turns.json").exists());
}

/// Kill points (D93): after the turns are kept and before `voices.json` is renamed; with a
/// `voices.json` half written beside; after `voices.json` is written. Each run again gives the
/// same file but for `made`, and the turns are read back, the engine not asked again.
#[test]
fn killed_anywhere_and_run_again_it_writes_the_same_file_and_reads_its_turns_back() {
    let whole = meeting(Some(2));
    tell(whole.path(), &mut Played::default()).unwrap();
    let expected = unmade(whole.path());
    let turns = fs::read(whole.path().join("derived/turns.json")).unwrap();

    // Killed once the turns were kept: voices.json still holds the hint alone.
    let killed = meeting(Some(2));
    fs::create_dir(killed.path().join("derived")).unwrap();
    fs::write(killed.path().join("derived/turns.json"), &turns).unwrap();
    let mut engine = Played::default();
    tell(killed.path(), &mut engine).unwrap();
    assert!(engine.asked.is_empty(), "the turns are read back");
    assert_eq!(unmade(killed.path()), expected);

    // Killed while voices.json was written beside: the half file is replaced.
    let half = meeting(Some(2));
    fs::write(half.path().join("voices.json.part"), "{\"contract\": \"voi").unwrap();
    tell(half.path(), &mut Played::default()).unwrap();
    assert_eq!(unmade(half.path()), expected);
    assert!(!half.path().join("voices.json.part").exists());

    // Killed while the turns were written beside: computed again.
    let cut = meeting(Some(2));
    fs::create_dir(cut.path().join("derived")).unwrap();
    fs::write(cut.path().join("derived/turns.json.part"), "{\"eng").unwrap();
    tell(cut.path(), &mut Played::default()).unwrap();
    assert_eq!(unmade(cut.path()), expected);

    // Run again once done: the same.
    let mut engine = Played::default();
    tell(whole.path(), &mut engine).unwrap();
    assert!(engine.asked.is_empty());
    assert_eq!(unmade(whole.path()), expected);
}

#[test]
fn turns_made_with_another_hint_or_model_are_made_again() {
    let folder = meeting(Some(2));
    tell(folder.path(), &mut Played::default()).unwrap();
    fs::write(
        folder.path().join("voices.json"),
        json!({"contract": "voices/v1", "hint": 3}).to_string(),
    )
    .unwrap();
    let mut engine = Played::default();
    tell(folder.path(), &mut engine).unwrap();
    assert_eq!(engine.asked, [Some(3)]);
    assert_eq!(voices(folder.path())["hint"], 3);
}

/// No file the step writes holds an embedding (#1230): `derived/turns.json` is times and labels.
#[test]
fn no_file_it_writes_holds_more_than_times_and_labels() {
    let folder = meeting(Some(2));
    let before: Vec<_> = walk(folder.path());
    tell(folder.path(), &mut Played::default()).unwrap();
    let written: Vec<_> = walk(folder.path())
        .into_iter()
        .filter(|path| !before.contains(path) || path.ends_with("voices.json"))
        .collect();
    assert_eq!(written.len(), 2, "{written:?}");
    let turns: Value = serde_json::from_slice(&fs::read(folder.path().join("derived/turns.json")).unwrap()).unwrap();
    let keys: Vec<_> = turns.as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys, ["engine", "hint", "length", "made_in", "model", "ran_on", "turns"]);
    for turn in turns["turns"].as_array().unwrap() {
        let keys: Vec<_> = turn.as_object().unwrap().keys().cloned().collect();
        assert_eq!(keys, ["end", "label", "start"]);
    }
    // No array of numbers anywhere but a turn's own three fields.
    for path in written {
        let value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert!(!holds_a_vector(&value), "{path:?}");
    }
}

fn walk(folder: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(walk(&path))
        } else {
            found.push(path)
        }
    }
    found
}

fn holds_a_vector(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.iter().any(Value::is_number) || items.iter().any(holds_a_vector),
        Value::Object(fields) => fields.values().any(holds_a_vector),
        _ => false,
    }
}
