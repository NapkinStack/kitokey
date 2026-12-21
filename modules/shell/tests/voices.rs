//! D131: each line of a transcript says who spoke, named by the user (#1230's S2, `transcript/v1`'s « a voice given »,
//! #1244, #1251). A name given to one line gives that line alone a voice of the person's own — a label starting with
//! `#`, its `given` the instant —, the name kept in `speakers.json`'s `voices` (`session-audio/v3`); a name given to a
//! voice names every line of that voice; a transcript made again keeps the voices given, carried over by the
//! segment's stretch of the clock (D113), and a given line no new one falls within is returned, never dropped.

use std::{fs, path::Path};

use kitokey_shell::voices::{self, Refused};
use serde_json::{Value, json};

const HEADER: &str = r#"{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}"#;

fn segment(speaker: &str, track: &str, start: f64, end: f64, text: &str) -> String {
    json!({"type": "segment", "speaker": speaker, "track": track, "voice": null, "start": start, "end": end, "text": text}).to_string()
}

/// Four lines: one of « Vous », three of the call, and the `complete` line when `complete`.
fn transcript(complete: bool) -> String {
    let mut lines = vec![
        HEADER.to_string(),
        segment("me", "local", 0.0, 1.0, "On commence."),
        segment("others", "remote", 1.5, 3.0, "Les tests passent."),
        segment("others", "remote", 3.5, 5.0, "Je confirme pour la 2.4."),
        segment("others", "remote", 5.5, 7.0, "Et la démo vendredi."),
    ];
    if complete {
        lines.push(r#"{"type":"complete","duration":7.0}"#.to_string());
    }
    lines.iter().map(|line| format!("{line}\n")).collect()
}

fn meeting(contract: &str, complete: bool) -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::write(
        folder.path().join("session.json"),
        format!(r#"{{"contract":"{contract}","started":"2026-11-30T14:05:00+01:00","stopped":"2026-11-30T14:35:00+01:00","tracks":{{}}}}"#),
    )
    .unwrap();
    fs::write(folder.path().join("transcript.jsonl"), transcript(complete)).unwrap();
    folder
}

fn lines(folder: &Path) -> Vec<Value> {
    fs::read_to_string(folder.join("transcript.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn speakers(folder: &Path) -> Value {
    fs::read(folder.join("speakers.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(Value::Null)
}

const WHEN: &str = "2026-11-30T15:00:00+01:00";
const LATER: &str = "2026-11-30T15:05:00+01:00";

#[test]
fn a_name_given_to_one_line_gives_that_line_alone_a_voice_of_the_person_s_own() {
    let folder = meeting("session-audio/v3", true);
    let before = lines(folder.path());
    let label = voices::line_named(folder.path(), "remote", 3.5, "  Maya ", WHEN);
    assert_eq!(label, Ok("#1".to_string()));
    let after = lines(folder.path());
    assert_eq!(after.len(), before.len(), "the lines in the same order, none added");
    for (at, (was, now)) in before.iter().zip(&after).enumerate() {
        if at == 3 {
            let mut expected = was.clone();
            expected["voice"] = json!("#1");
            expected["given"] = json!(WHEN);
            assert_eq!(now, &expected, "the line named: its voice and given alone");
        } else {
            assert_eq!(now, was, "line {at} as it was");
        }
    }
    assert_eq!(speakers(folder.path()), json!({"voices": {"remote/#1": "Maya"}}));
    // Written whole: nothing left beside.
    let left: Vec<_> = fs::read_dir(folder.path()).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left.len(), 3, "{left:?}");
}

#[test]
fn the_same_name_on_another_line_of_the_track_is_the_same_voice_another_name_a_new_one() {
    let folder = meeting("session-audio/v3", true);
    assert_eq!(voices::line_named(folder.path(), "remote", 1.5, "Maya", WHEN), Ok("#1".to_string()));
    assert_eq!(voices::line_named(folder.path(), "remote", 5.5, "Maya", WHEN), Ok("#1".to_string()));
    assert_eq!(
        voices::line_named(folder.path(), "remote", 3.5, "Karim", LATER),
        Ok("#2".to_string())
    );
    let voices_of: Vec<Value> = lines(folder.path())
        .iter()
        .skip(1)
        .take(4)
        .map(|line| line["voice"].clone())
        .collect();
    assert_eq!(voices_of, vec![Value::Null, json!("#1"), json!("#2"), json!("#1")]);
    assert_eq!(
        speakers(folder.path()),
        json!({"voices": {"remote/#1": "Maya", "remote/#2": "Karim"}})
    );
}

#[test]
fn a_name_given_to_a_voice_names_every_line_of_it_the_transcript_unchanged() {
    let folder = meeting("session-audio/v3", true);
    voices::line_named(folder.path(), "remote", 1.5, "Maya", WHEN).unwrap();
    voices::line_named(folder.path(), "remote", 5.5, "Maya", WHEN).unwrap();
    let before = fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap();
    assert_eq!(voices::voice_named(folder.path(), "remote", 5.5, "Maya Durand", LATER), Ok(()));
    assert_eq!(fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap(), before);
    assert_eq!(speakers(folder.path()), json!({"voices": {"remote/#1": "Maya Durand"}}));
}

#[test]
fn a_name_given_to_a_voice_not_told_names_its_side_as_before() {
    let folder = meeting("session-audio/v3", true);
    fs::write(folder.path().join("speakers.json"), r#"{"me":"Sarah"}"#).unwrap();
    let before = fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap();
    assert_eq!(voices::voice_named(folder.path(), "remote", 3.5, "L’équipe produit", WHEN), Ok(()));
    assert_eq!(fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap(), before);
    assert_eq!(speakers(folder.path()), json!({"me": "Sarah", "others": "L’équipe produit"}));
}

#[test]
fn a_voice_a_producer_told_is_given_a_label_of_the_person_s_own_on_each_of_its_lines() {
    let folder = meeting("session-audio/v3", true);
    let told: String = transcript(true)
        .lines()
        .map(|line| {
            let mut value: Value = serde_json::from_str(line).unwrap();
            if value["track"] == "remote" && value["start"] != json!(3.5) {
                value["voice"] = json!("2");
            }
            format!("{value}\n")
        })
        .collect();
    fs::write(folder.path().join("transcript.jsonl"), told).unwrap();
    assert_eq!(voices::voice_named(folder.path(), "remote", 1.5, "Maya", WHEN), Ok(()));
    let after = lines(folder.path());
    let given: Vec<(Value, Value)> = after
        .iter()
        .skip(1)
        .take(4)
        .map(|line| (line["voice"].clone(), line["given"].clone()))
        .collect();
    assert_eq!(
        given,
        vec![
            (Value::Null, Value::Null),
            (json!("#1"), json!(WHEN)),
            (Value::Null, Value::Null),
            (json!("#1"), json!(WHEN)),
        ],
        "the producer's label `2` never named: each of its lines given `#1`"
    );
    assert_eq!(speakers(folder.path()), json!({"voices": {"remote/#1": "Maya"}}));
}

#[test]
fn a_voice_the_voices_step_told_in_voices_json_is_named_on_each_of_its_lines_alone() {
    let folder = meeting("session-audio/v3", true);
    let made: String = transcript(true).replace(r#""duration":7.0}"#, r#""duration":7.0,"made":"2026-11-30T14:40:00+01:00"}"#);
    fs::write(folder.path().join("transcript.jsonl"), made).unwrap();
    fs::write(
        folder.path().join("voices.json"),
        r#"{"contract":"voices/v1","hint":2,"aligned_on":"2026-11-30T14:40:00+01:00","engine":"e","model":"m","made":"2026-11-30T14:41:00+01:00","told":[{"track":"remote","start":1.5,"voice":"1"},{"track":"remote","start":3.5,"voice":"2"},{"track":"remote","start":5.5,"voice":"1"}]}"#,
    )
    .unwrap();
    assert_eq!(voices::voice_named(folder.path(), "remote", 5.5, "Maya", WHEN), Ok(()));
    let given: Vec<(Value, Value)> = lines(folder.path())
        .iter()
        .skip(1)
        .take(4)
        .map(|line| (line["voice"].clone(), line["given"].clone()))
        .collect();
    assert_eq!(
        given,
        vec![
            (Value::Null, Value::Null),
            (json!("#1"), json!(WHEN)),
            (Value::Null, Value::Null),
            (json!("#1"), json!(WHEN)),
        ],
        "the step's voice `1` named on its two lines, voice `2` and « Vous » untouched"
    );
    assert_eq!(
        speakers(folder.path()),
        json!({"voices": {"remote/#1": "Maya"}}),
        "« Les autres » itself never renamed"
    );
}

#[test]
fn a_name_is_refused_before_complete_on_no_line_blank_too_long_or_before_v3_nothing_written() {
    let cases: [(&str, bool, &str, f64, &str, Refused); 5] = [
        ("session-audio/v3", false, "remote", 3.5, "Maya", Refused::NotComplete),
        ("session-audio/v3", true, "remote", 9.0, "Maya", Refused::NoSuchLine),
        ("session-audio/v3", true, "remote", 3.5, "   ", Refused::Name),
        ("session-audio/v3", true, "remote", 3.5, &"x".repeat(61), Refused::Name),
        ("session-audio/v2", true, "remote", 3.5, "Maya", Refused::NotOffered),
    ];
    for (contract, complete, track, start, name, refused) in cases {
        let folder = meeting(contract, complete);
        let before = fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap();
        assert_eq!(
            voices::line_named(folder.path(), track, start, name, WHEN),
            Err(refused.clone()),
            "{contract} {name}"
        );
        assert_eq!(
            voices::voice_named(folder.path(), track, start, name, WHEN),
            Err(refused),
            "{contract} {name}"
        );
        assert_eq!(fs::read_to_string(folder.path().join("transcript.jsonl")).unwrap(), before);
        assert!(!folder.path().join("speakers.json").exists());
    }
}

/// The transcript made again: other times, as a new making writes them.
fn made_again(complete: bool) -> String {
    let mut lines = vec![
        HEADER.to_string(),
        segment("me", "local", 0.1, 0.9, "On commence."),
        segment("others", "remote", 1.6, 2.6, "Les tests passent."),
        segment("others", "remote", 2.7, 3.3, "Oui."),
        segment("others", "remote", 3.6, 4.8, "Je confirme pour la 2.4."),
    ];
    if complete {
        lines.push(r#"{"type":"complete","duration":7.0}"#.to_string());
    }
    lines.iter().map(|line| format!("{line}\n")).collect()
}

#[test]
fn a_transcript_made_again_keeps_the_voices_given_by_their_stretch_of_the_clock() {
    let folder = meeting("session-audio/v3", true);
    voices::line_named(folder.path(), "remote", 1.5, "Maya", WHEN).unwrap();
    voices::line_named(folder.path(), "remote", 5.5, "Karim", LATER).unwrap();
    voices::line_named(folder.path(), "local", 0.0, "Sarah", WHEN).unwrap();
    let previous = folder.path().join("transcript-previous.jsonl");
    fs::rename(folder.path().join("transcript.jsonl"), &previous).unwrap();
    fs::write(folder.path().join("transcript.jsonl"), made_again(true)).unwrap();
    let lost = voices::carried(&previous, &folder.path().join("transcript.jsonl"));
    // Karim's line, 5.5–7.0: no new segment's middle falls within it — said, never dropped.
    assert_eq!(lost, Ok(vec![("remote".to_string(), 5.5)]));
    let after = lines(folder.path());
    let given: Vec<(Value, Value)> = after
        .iter()
        .skip(1)
        .take(4)
        .map(|line| (line["voice"].clone(), line["given"].clone()))
        .collect();
    assert_eq!(
        given,
        vec![
            (json!("#1"), json!(WHEN)), // local 0.1–0.9, middle 0.5 within Sarah's 0.0–1.0
            (json!("#1"), json!(WHEN)), // remote 1.6–2.6, middle 2.1 within Maya's 1.5–3.0
            (json!("#1"), json!(WHEN)), // remote 2.7–3.3, middle 3.0 within Maya's, both ends included
            (Value::Null, Value::Null), // remote 3.6–4.8, never given
        ]
    );
    assert_eq!(
        speakers(folder.path()),
        json!({"voices": {"remote/#1": "Maya", "remote/#2": "Karim", "local/#1": "Sarah"}}),
        "the names stay with their labels"
    );
}

#[test]
fn within_two_given_stretches_the_one_given_last_wins_and_nothing_is_carried_before_complete() {
    let folder = meeting("session-audio/v3", true);
    let previous = folder.path().join("transcript-previous.jsonl");
    let given: String = [
        HEADER.to_string(),
        json!({"type": "segment", "speaker": "others", "track": "remote", "voice": "#2", "given": LATER, "start": 1.0, "end": 3.0, "text": "a"}).to_string(),
        json!({"type": "segment", "speaker": "others", "track": "remote", "voice": "#1", "given": WHEN, "start": 2.0, "end": 4.0, "text": "b"}).to_string(),
        r#"{"type":"complete","duration":7.0}"#.to_string(),
    ]
    .iter()
    .map(|line| format!("{line}\n"))
    .collect();
    fs::write(&previous, given).unwrap();
    let made = folder.path().join("transcript.jsonl");
    fs::write(&made, made_again(false)).unwrap();
    assert_eq!(voices::carried(&previous, &made), Err(Refused::NotComplete));
    assert_eq!(
        fs::read_to_string(&made).unwrap(),
        made_again(false),
        "nothing carried while it is made"
    );
    fs::write(&made, made_again(true)).unwrap();
    assert_eq!(voices::carried(&previous, &made), Ok(vec![]));
    // 2.7–3.3, middle 3.0, within both: `#2`, given last (15:05 after 15:00).
    assert_eq!(lines(folder.path())[3]["voice"], json!("#2"));
    assert_eq!(lines(folder.path())[3]["given"], json!(LATER));
}

#[test]
fn a_voice_made_again_takes_the_name_of_the_named_voice_it_overlaps_most_on_every_line_of_it() {
    let folder = meeting("session-audio/v3", true);
    let previous = folder.path().join("transcript-previous.jsonl");
    let given: String = [
        HEADER.to_string(),
        json!({"type": "segment", "speaker": "others", "track": "remote", "voice": "#1", "given": WHEN, "start": 1.0, "end": 3.0, "text": "a"}).to_string(),
        json!({"type": "segment", "speaker": "others", "track": "remote", "voice": "#1", "given": WHEN, "start": 3.5, "end": 5.0, "text": "b"}).to_string(),
        json!({"type": "segment", "speaker": "others", "track": "remote", "voice": "#2", "given": LATER, "start": 5.5, "end": 7.0, "text": "c"}).to_string(),
        r#"{"type":"complete","duration":7.0}"#.to_string(),
    ]
    .iter()
    .map(|line| format!("{line}\n"))
    .collect();
    fs::write(&previous, given).unwrap();
    // Made again by a producer that tells voices: « A » over `#1`'s stretches, and once at 8.0–9.0, past every
    // stretch named before; « B » over `#2`'s.
    let voiced = |voice: &str, start: f64, end: f64| {
        json!({"type": "segment", "speaker": "others", "track": "remote", "voice": voice, "start": start, "end": end, "text": "x"})
            .to_string()
    };
    let made_text: String = [
        HEADER.to_string(),
        segment("me", "local", 0.1, 0.9, "On commence."),
        voiced("A", 1.2, 2.8),
        voiced("A", 3.6, 4.9),
        voiced("B", 5.6, 6.9),
        voiced("A", 8.0, 9.0),
        r#"{"type":"complete","duration":10.0}"#.to_string(),
    ]
    .iter()
    .map(|line| format!("{line}\n"))
    .collect();
    let made = folder.path().join("transcript.jsonl");
    fs::write(&made, made_text).unwrap();
    assert_eq!(voices::carried(&previous, &made), Ok(vec![]));
    let after: Vec<(Value, Value)> = lines(folder.path())
        .iter()
        .skip(1)
        .take(5)
        .map(|line| (line["voice"].clone(), line["given"].clone()))
        .collect();
    assert_eq!(
        after,
        vec![
            (Value::Null, Value::Null),  // local, never given
            (json!("#1"), json!(WHEN)),  // « A », within `#1`'s stretch
            (json!("#1"), json!(WHEN)),  // « A », within `#1`'s stretch
            (json!("#2"), json!(LATER)), // « B », within `#2`'s stretch
            (json!("#1"), json!(WHEN)),  // « A », past every stretch: its voice is `#1`'s, so is its name
        ]
    );
}

/// A segment the person gave `voice` at `given`.
fn named(track: &str, voice: &str, given: &str, start: f64, end: f64) -> Value {
    json!({"type": "segment", "speaker": "others", "track": track, "voice": voice, "given": given, "start": start, "end": end, "text": "a"})
}

/// A new segment, its voice the producer's (`None`: none told).
fn told(track: &str, voice: Option<&str>, start: f64, end: f64) -> Value {
    json!({"type": "segment", "speaker": "others", "track": track, "voice": voice, "start": start, "end": end, "text": "x"})
}

fn written(segments: &[Value]) -> String {
    std::iter::once(HEADER.to_string())
        .chain(segments.iter().map(Value::to_string))
        .chain(std::iter::once(r#"{"type":"complete","duration":10.0}"#.to_string()))
        .map(|line| format!("{line}\n"))
        .collect()
}

type Carried = (Result<Vec<(String, f64)>, Refused>, usize, Vec<(Value, Value)>);

/// `previous` carried to `made`: what `carried` returns, what `lost` counts then, and each new line's voice and given.
fn carry(previous: &[Value], made: &[Value]) -> Carried {
    let folder = tempfile::tempdir().unwrap();
    let (was, now) = (folder.path().join("previous.jsonl"), folder.path().join("transcript.jsonl"));
    fs::write(&was, written(previous)).unwrap();
    fs::write(&now, written(made)).unwrap();
    let carried = voices::carried(&was, &now);
    let lost = voices::lost(&was, &now);
    let after = lines(folder.path())
        .iter()
        .skip(1)
        .take(made.len())
        .map(|line| (line["voice"].clone(), line["given"].clone()))
        .collect();
    (carried, lost, after)
}

#[test]
fn a_line_takes_the_voice_its_middle_falls_within_its_start_before_the_stretch_or_its_middle_on_the_stretch_s_start() {
    let previous = [named("remote", "#1", WHEN, 2.0, 4.0)];
    // 1.5–3.5: its start before the stretch, its middle 2.5 within. 1.0–3.0: its middle 2.0, the stretch's start.
    for (start, end) in [(1.5, 3.5), (1.0, 3.0)] {
        let (carried, _, after) = carry(&previous, &[told("remote", None, start, end)]);
        assert_eq!(carried, Ok(vec![]), "{start}–{end}");
        assert_eq!(after, vec![(json!("#1"), json!(WHEN))], "{start}–{end}");
    }
}

#[test]
fn a_new_line_never_takes_a_voice_named_on_the_other_track_and_that_named_line_is_said_lost() {
    // Sarah named on « Vous » at 1.0–3.0; the call's new line, at the same time, never was.
    let (carried, lost, after) = carry(&[named("local", "#1", WHEN, 1.0, 3.0)], &[told("remote", None, 1.5, 2.5)]);
    assert_eq!(after, vec![(Value::Null, Value::Null)]);
    assert_eq!(carried, Ok(vec![("local".to_string(), 1.0)]));
    assert_eq!(lost, 1, "what the page says after the redo");
}

#[test]
fn within_two_given_stretches_the_one_given_last_wins_whatever_their_order_in_the_file() {
    let previous = [named("remote", "#1", WHEN, 1.0, 3.0), named("remote", "#2", LATER, 2.0, 4.0)];
    let (_, _, after) = carry(&previous, &[told("remote", None, 2.7, 3.3)]);
    assert_eq!(after, vec![(json!("#2"), json!(LATER))]);
}

#[test]
fn a_voice_made_again_takes_the_named_voice_it_shares_the_most_time_with() {
    // « A » shares 2 s with `#1` (1.0–3.0) and 0.5 s with `#2` (3.0–5.0); its line at 8.0–9.0 falls within neither.
    let previous = [named("remote", "#1", WHEN, 1.0, 3.0), named("remote", "#2", LATER, 3.0, 5.0)];
    let (_, _, after) = carry(
        &previous,
        &[told("remote", Some("A"), 1.0, 3.5), told("remote", Some("A"), 8.0, 9.0)],
    );
    assert_eq!(after[1], (json!("#1"), json!(WHEN)));
}

#[test]
fn a_voice_made_again_never_takes_a_voice_named_on_the_other_track() {
    // « A » on the call shares 3 s with « Vous »'s `#2` (0.0–4.0) and 1 s with the call's `#1` (1.0–2.0).
    let previous = [named("local", "#2", WHEN, 0.0, 4.0), named("remote", "#1", LATER, 1.0, 2.0)];
    let (_, _, after) = carry(
        &previous,
        &[told("remote", Some("A"), 0.5, 3.5), told("remote", Some("A"), 8.0, 9.0)],
    );
    assert_eq!(after[1], (json!("#1"), json!(LATER)));
}

#[test]
fn a_voice_made_again_sharing_as_much_time_with_two_named_voices_takes_the_one_named_last() {
    // « A », 1.0–4.0, middle 2.5 within neither: 1 s with `#1` (1.0–2.0), 1 s with `#2` (3.0–4.0), named later.
    let previous = [named("remote", "#1", WHEN, 1.0, 2.0), named("remote", "#2", LATER, 3.0, 4.0)];
    let (_, _, after) = carry(&previous, &[told("remote", Some("A"), 1.0, 4.0)]);
    assert_eq!(after, vec![(json!("#2"), json!(LATER))]);
}
