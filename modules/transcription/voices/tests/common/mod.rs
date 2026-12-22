//! A meeting ready to have its voices told, as every test of the step takes it.

use std::{fs, path::Path};

use serde_json::{Value, json};

/// The call's track of a `session-audio/v1` meeting: `seconds` long, each stretch at its loudness.
pub fn track(path: &Path, seconds: f64, stretches: &[(f64, f64, f32)]) {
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

pub const MADE: &str = "2026-12-15T10:42:07+01:00";

/// A stopped meeting whose transcript is complete: two voices on the call's track (loudness 0.5
/// then 0.8, then 0.5 again), one segment of `local` that overlaps them, and the hint given.
pub fn meeting(hint: Option<u32>) -> tempfile::TempDir {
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
        // Lines are not in the meeting's order (transcript/v1): the second voice's segment comes
        // first here, and the voices are still counted by who speaks first in the meeting.
        segment("others", "remote", 5.6, 8.9),
        // Mostly the first voice, a little of the second: it takes the first.
        segment("others", "remote", 1.2, 5.6),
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

pub fn voices(folder: &Path) -> Value {
    serde_json::from_slice(&fs::read(folder.join("voices.json")).unwrap()).unwrap()
}
