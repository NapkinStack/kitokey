//! The speakers' names a person gave the meeting (#1205, `summarising/v1`, `session-audio/v3`'s `speakers.json`): each
//! line of the request says its voice's name, else its side's, beside the transcript's word, and one rule says what that name is — so
//! the minutes name who does what. Without `speakers.json`, or with nothing in it the contract allows, the request is
//! the one sent before, byte for byte.

mod common;

use std::{fs, path::Path};

use common::{MINUTES, answering, program, provider};
use kitokey_summary::{Names, read_transcript, request_in, request_named, speakers};

const TRANSCRIPT: &str = concat!(
    r#"{"type": "header", "contract": "transcript/v1", "engine": "an-engine", "model": "a-model", "language": "fr", "context": null}"#,
    "\n",
    r#"{"type": "segment", "speaker": "me", "track": "local", "voice": null, "start": 3.0, "end": 5.0, "text": "On commence par la 2.4 : Hugo, où en sont les tests ?"}"#,
    "\n",
    r#"{"type": "segment", "speaker": "others", "track": "remote", "voice": null, "start": 10.0, "end": 12.0, "text": "Tout passe depuis la correction du cache."}"#,
    "\n",
);

const RULE: &str = "A name in brackets after \"me\" or \"others\" is the one the user gave that side: write it for them.";
/// The same where a line takes a voice's name.
const VOICE_RULE: &str =
    "A name in brackets after \"me\" or \"others\" is the one the user gave whoever says that line: write it for them.";

fn named(me: Option<&str>, others: Option<&str>) -> Names {
    Names {
        me: me.map(str::to_string),
        others: others.map(str::to_string),
        ..Names::default()
    }
}

#[test]
fn each_line_says_its_sides_name_and_one_rule_says_what_it_is() {
    let segments = read_transcript(TRANSCRIPT).unwrap();
    let asked = request_named(&segments, None, None, &named(Some("Sarah"), Some("L’équipe produit")));
    assert!(asked.contains("[00:03] me (Sarah): On commence par la 2.4"), "{asked}");
    assert!(asked.contains("[00:10] others (L’équipe produit): Tout passe"), "{asked}");
    assert_eq!(asked.matches(RULE).count(), 1, "{asked}");
    // The rule comes with the others on speakers, before the transcript.
    assert!(asked.find(RULE).unwrap() < asked.find("Transcript:\n").unwrap());
    // One side named: the other keeps the transcript's word alone.
    let asked = request_named(&segments, None, None, &named(None, Some("Camille")));
    assert!(
        asked.contains("[00:03] me: On commence") && asked.contains("[00:10] others (Camille): Tout passe"),
        "{asked}"
    );
}

#[test]
fn without_names_the_request_is_the_one_sent_before() {
    let segments = read_transcript(TRANSCRIPT).unwrap();
    let before = request_in(&segments, Some("Quatre personnes."), None);
    assert_eq!(request_named(&segments, Some("Quatre personnes."), None, &Names::default()), before);
    assert!(!before.contains(RULE) && before.contains("[00:03] me: On commence"));
}

#[test]
fn the_rule_follows_the_sides_sentence_whole_and_nothing_else_moves() {
    // The sides' rule is D5's third criterion: the name's rule comes right after its last words, never inside it,
    // and the request is otherwise the one sent before, but for the names on the lines.
    let segments = read_transcript(TRANSCRIPT).unwrap();
    let before = request_in(&segments, Some("Quatre personnes."), None);
    let asked = request_named(
        &segments,
        Some("Quatre personnes."),
        None,
        &named(Some("Sarah"), Some("L’équipe produit")),
    );
    let at = asked.find(RULE).unwrap();
    assert!(asked[..at].ends_with("or the names the meeting or the context gives.\n"), "{asked}");
    assert!(before.starts_with(&asked[..at]), "{asked}");
    let unnamed = asked
        .replacen(&format!("{RULE}\n"), "", 1)
        .replace("me (Sarah):", "me:")
        .replace("others (L’équipe produit):", "others:");
    assert_eq!(unnamed, before);
}

#[test]
fn speakers_json_is_read_as_the_contract_says() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path().join("speakers.json");
    assert_eq!(speakers(folder.path()), Names::default());
    fs::write(&at, r#"{"me":"Sarah","others":"   ","voices":{"remote/1":"Hugo"},"extra":1}"#).unwrap();
    let mut held = named(Some("Sarah"), None);
    held.voices.insert("remote/1".into(), "Hugo".into());
    assert_eq!(speakers(folder.path()), held);
    fs::write(&at, format!(r#"{{"me":42,"others":"{}"}}"#, "a".repeat(61))).unwrap();
    assert_eq!(speakers(folder.path()), Names::default());
    fs::write(&at, r#"{"me":"Sa\nrah","others":"Camille, Hugo et Léa"}"#).unwrap();
    assert_eq!(speakers(folder.path()), named(None, Some("Camille, Hugo et Léa")));
    for text in ["[\"Sarah\"]", "not json", ""] {
        fs::write(&at, text).unwrap();
        assert_eq!(speakers(folder.path()), Names::default(), "{text}");
    }
}

fn sent(folder: &Path) -> String {
    let (address, received) = provider("200 OK", answering(MINUTES, "stop"));
    let output = program()
        .arg(folder)
        .args(["--provider", &address, "--model", "a-model"])
        .env_remove("KITOKEY_PROVIDER_KEY")
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let (_, asked) = received.recv().unwrap();
    let asked: serde_json::Value = serde_json::from_str(&asked).unwrap();
    asked["messages"][0]["content"].as_str().unwrap().to_string()
}

#[test]
fn the_program_sends_the_names_the_meeting_holds() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("transcript.jsonl"), TRANSCRIPT).unwrap();
    let before = sent(folder.path());
    assert!(!before.contains(RULE) && before.contains("[00:10] others: Tout passe"), "{before}");
    fs::write(folder.path().join("speakers.json"), r#"{"me":"Sarah","others":"L’équipe produit"}"#).unwrap();
    let asked = sent(folder.path());
    assert!(
        asked.contains("[00:03] me (Sarah): ") && asked.contains("[00:10] others (L’équipe produit): ") && asked.contains(RULE),
        "{asked}"
    );
    // A file that is no JSON object: the request sent before.
    fs::write(folder.path().join("speakers.json"), "[]").unwrap();
    assert_eq!(sent(folder.path()), before);
}

/// A meeting whose voices a person told apart: Hugo and Maya on the call, a third voice left without a name, a line
/// whose voice is not known, and the person who records.
const VOICES: &str = concat!(
    r#"{"type": "header", "contract": "transcript/v1", "engine": "an-engine", "model": "a-model", "language": "fr", "context": null}"#,
    "\n",
    r##"{"type": "segment", "speaker": "others", "track": "remote", "voice": "#1", "given": "2026-12-23T10:00:00+01:00", "start": 3.0, "end": 5.0, "text": "Je prends les tests."}"##,
    "\n",
    r##"{"type": "segment", "speaker": "others", "track": "remote", "voice": "#2", "given": "2026-12-23T10:00:00+01:00", "start": 10.0, "end": 12.0, "text": "Et moi le cache."}"##,
    "\n",
    r##"{"type": "segment", "speaker": "others", "track": "remote", "voice": "#3", "given": "2026-12-23T10:00:00+01:00", "start": 20.0, "end": 22.0, "text": "D'accord."}"##,
    "\n",
    r#"{"type": "segment", "speaker": "others", "voice": null, "start": 30.0, "end": 32.0, "text": "On se revoit lundi."}"#,
    "\n",
    r##"{"type": "segment", "speaker": "me", "voice": "#1", "given": "2026-12-23T10:00:00+01:00", "start": 40.0, "end": 42.0, "text": "Parfait."}"##,
    "\n",
);

#[test]
fn each_line_says_its_voices_name() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("transcript.jsonl"), VOICES).unwrap();
    let before = sent(folder.path());
    assert!(
        !before.contains(VOICE_RULE) && !before.contains(RULE) && before.contains("[00:03] others: Je prends"),
        "{before}"
    );
    let names = folder.path().join("speakers.json");
    fs::write(&names, r##"{"voices":{"remote/#1":"Hugo","remote/#2":"Maya"}}"##).unwrap();
    let asked = sent(folder.path());
    for line in [
        "[00:03] others (Hugo): Je prends",
        "[00:10] others (Maya): Et moi",
        // A voice without a name, and a voice not known, keep the transcript's word.
        "[00:20] others: D'accord",
        "[00:30] others: On se revoit",
        // The same label on the other track is another voice.
        "[00:40] me: Parfait",
    ] {
        assert!(asked.contains(line), "{line}\n{asked}");
    }
    assert_eq!(asked.matches(VOICE_RULE).count(), 1, "{asked}");
    assert!(!asked.contains(RULE), "{asked}");
    // A voice's name comes before its side's; a line whose voice has none takes the side's.
    fs::write(
        &names,
        r##"{"me":"Sarah","others":"L’équipe","voices":{"remote/#1":"Hugo","local/#1":"Léa"}}"##,
    )
    .unwrap();
    let asked = sent(folder.path());
    for line in [
        "(Hugo): Je prends",
        "(L’équipe): Et moi",
        "(L’équipe): On se revoit",
        "me (Léa): Parfait",
    ] {
        assert!(asked.contains(line), "{line}\n{asked}");
    }
    // A voice named that no line has: the sides' rule stays.
    fs::write(&names, r##"{"me":"Sarah","voices":{"remote/#9":"Hugo"}}"##).unwrap();
    let asked = sent(folder.path());
    assert!(asked.contains(RULE) && !asked.contains(VOICE_RULE), "{asked}");
    // Names no line takes — a voice of an earlier transcript, a name the contract refuses —: the request sent before.
    for held in [
        r##"{"voices":{"remote/1":"Hugo"}}"##.to_string(),
        r##"{"voices":{"remote/#1":" ","remote/#2":42,"remote/#3":"Hu\ngo"}}"##.to_string(),
        r##"{"voices":["Hugo"]}"##.to_string(),
    ] {
        fs::write(&names, &held).unwrap();
        assert_eq!(sent(folder.path()), before, "{held}");
    }
}
