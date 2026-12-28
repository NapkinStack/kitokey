//! The voices step (ADR-0023, D199): after a meeting's transcript is complete, it tells the voices
//! of the call's track apart and writes `voices.json` (`voices/v1`). It knows no engine: an engine
//! is one type behind [`Diarizer`], as transcription's are behind `step::Engine` (ADR-0003).
//!
//! It never writes `transcript.jsonl`. It keeps the engine's turns in `derived/turns.json`, times
//! and labels only (#1230), and reads them back when run again with the same engine, model and
//! hint: a step killed anywhere and run again writes the same `voices.json` but for `made` (D93),
//! whatever a clustering on several threads would have answered a second time.

mod flac;
pub mod online;
pub mod sherpa;

use std::{collections::HashSet, fs, io, path::Path, time::Instant};

use kitokey_transcription::{
    Speaker,
    step::{RATE, read},
};
use serde_json::{Value, json};

/// The contract this step provides.
pub const CONTRACT: &str = "voices/v1";

/// A stretch of one voice of the track: seconds from the session's start, and the engine's label.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub start: f64,
    pub end: f64,
    pub label: u32,
}

/// What an engine answers: anonymous turns, and where it ran, as it said it (D185).
#[derive(Debug, Clone, PartialEq)]
pub struct Told {
    pub turns: Vec<Turn>,
    pub ran_on: Option<String>,
}

/// An engine that tells voices apart. No method returns an embedding (ADR-0023, #1230).
pub trait Diarizer {
    /// The engine and its model, as `voices.json` names them.
    fn name(&self) -> (String, String);
    /// The turns of one track, the number of voices given or not (`exact(n) · none`).
    fn voices(&mut self, track: &[f32], hint: Option<u32>) -> io::Result<Told>;
    /// Whether turns this engine and model gave before, for the same number, stand for an answer.
    fn reads_back(&self, _kept: &[Turn], _hint: u32) -> bool {
        true
    }
}

/// What a run did, for the program to say.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// `voices.json` written, telling this many segments' voices; the voices the engine told, which
    /// may not be the number asked.
    Written {
        told: usize,
        voices: usize,
        ran_on: Option<String>,
    },
}

fn refused<T>(why: impl Into<String>) -> io::Result<T> {
    Err(io::Error::new(io::ErrorKind::InvalidData, why.into()))
}

/// Writes beside, then renames: a reader never sees half a file, and a kill leaves the one before.
fn replace(path: &Path, value: &Value) -> io::Result<()> {
    let beside = path.with_extension("json.part");
    fs::write(&beside, format!("{value}\n"))?;
    fs::rename(&beside, path)
}

/// The number the person gave, as the shell wrote it in `voices.json` (ADR-0023, three states).
fn hint(folder: &Path) -> io::Result<u32> {
    let file = match fs::read(folder.join("voices.json")) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes).unwrap_or_default(),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return refused("no number of voices was given: voices.json is absent"),
        Err(error) => return refused(format!("voices.json cannot be read ({error})")),
    };
    if file["contract"] != CONTRACT {
        return refused("voices.json is not voices/v1");
    }
    match file["hint"].as_u64() {
        Some(n @ 1..=1000) => Ok(n as u32),
        _ => refused("voices.json gives no number of voices of at least 1"),
    }
}

/// The complete transcript's `made`, and the start and end of each segment of `remote`.
fn transcript(folder: &Path) -> io::Result<(String, Vec<(f64, f64)>)> {
    let text = fs::read_to_string(folder.join("transcript.jsonl"))
        .or_else(|error| refused(format!("transcript.jsonl cannot be read ({error})")))?;
    let lines: Vec<Value> = text.lines().map(|line| serde_json::from_str(line).unwrap_or_default()).collect();
    let Some(complete) = lines.last().filter(|line| line["type"] == "complete") else {
        return refused("the transcript is not complete");
    };
    let Some(made) = complete["made"].as_str() else {
        return refused("the transcript says not when it was made: nothing ties voices to it");
    };
    let remote = lines
        .iter()
        .filter(|line| line["type"] == "segment" && line["track"] == Speaker::Others.track())
        .filter_map(|line| Some((line["start"].as_f64()?, line["end"].as_f64()?)))
        .collect();
    Ok((made.to_string(), remote))
}

/// Each segment of `remote` takes the label of the turn that covers it most; none covering it,
/// no voice. Labels are numbered again `1`, `2`… in the order the voices first speak (ADR-0023).
pub fn align(segments: &[(f64, f64)], turns: &[Turn]) -> Vec<(f64, String)> {
    let mut sorted = segments.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut numbered: Vec<u32> = Vec::new();
    let mut told = Vec::new();
    for (start, end) in sorted {
        let covering = |turn: &Turn| (end.min(turn.end) - start.max(turn.start)).max(0.0);
        // The first turn of the most cover wins a tie: the same answer on every run.
        let best = turns.iter().fold(None::<&Turn>, |best, turn| match best {
            Some(kept) if covering(kept) >= covering(turn) => Some(kept),
            _ if covering(turn) > 0.0 => Some(turn),
            kept => kept,
        });
        if let Some(turn) = best {
            let number = match numbered.iter().position(|&label| label == turn.label) {
                Some(at) => at + 1,
                None => {
                    numbered.push(turn.label);
                    numbered.len()
                }
            };
            told.push((start, number.to_string()));
        }
    }
    told
}

/// The turns kept from a run before, when the same engine, model and hint made them on a track
/// of the same length — or `None`, and they are made again.
fn kept(path: &Path, key: &Value) -> Option<(Told, f64)> {
    let kept: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
    if ["engine", "model", "hint", "length"].iter().any(|field| kept[field] != key[field]) {
        return None;
    }
    let turns = kept["turns"]
        .as_array()?
        .iter()
        .map(|turn| {
            Some(Turn {
                start: turn["start"].as_f64()?,
                end: turn["end"].as_f64()?,
                label: turn["label"].as_u64()? as u32,
            })
        })
        .collect::<Option<_>>()?;
    Some((
        Told {
            turns,
            ran_on: kept["ran_on"].as_str().map(Into::into),
        },
        kept["made_in"].as_f64()?,
    ))
}

/// Tells the voices of a meeting's call track and writes `voices.json`. Refused — nothing
/// written, no engine asked — when no number was given, or the transcript is not complete or
/// says not when it was made.
pub fn tell(folder: &Path, engine: &mut dyn Diarizer) -> io::Result<Outcome> {
    let hint = hint(folder)?;
    let (aligned_on, remote) = transcript(folder)?;
    let now = || chrono::Local::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, false);
    if hint == 1 {
        // One voice: nothing to tell apart, no engine asked.
        let file = json!({ "contract": CONTRACT, "hint": 1, "aligned_on": aligned_on, "made": now(), "told": [] });
        replace(&folder.join("voices.json"), &file)?;
        return Ok(Outcome::Written {
            told: 0,
            voices: 1,
            ran_on: None,
        });
    }
    let (_, (_, _, sounds, _)) = read(folder)?;
    let track = sounds
        .into_iter()
        .find(|(speaker, _)| *speaker == Speaker::Others)
        .map(|(_, sound)| sound)
        .unwrap_or_default();
    let (name, model) = engine.name();
    let length = track.len() as f64 / RATE as f64;
    let key = json!({ "engine": name, "model": model, "hint": hint, "length": length });
    let derived = folder.join("derived");
    let path = derived.join("turns.json");
    let (told, made_in) = match kept(&path, &key).filter(|(told, _)| engine.reads_back(&told.turns, hint)) {
        Some(kept) => kept,
        None => {
            let began = Instant::now();
            let told = engine.voices(&track, Some(hint))?;
            let made_in = (began.elapsed().as_secs_f64() * 10.0).round() / 10.0;
            let turns: Vec<Value> = told
                .turns
                .iter()
                .map(|turn| json!({ "start": turn.start, "end": turn.end, "label": turn.label }))
                .collect();
            let mut file = key.clone();
            file["turns"] = turns.into();
            file["ran_on"] = told.ran_on.clone().into();
            file["made_in"] = made_in.into();
            fs::create_dir_all(&derived)?;
            replace(&path, &file)?;
            (told, made_in)
        }
    };
    let aligned = align(&remote, &told.turns);
    let entries: Vec<Value> = aligned
        .iter()
        .map(|(start, voice)| json!({ "track": Speaker::Others.track(), "start": start, "voice": voice }))
        .collect();
    let mut file = json!({ "contract": CONTRACT, "hint": hint, "aligned_on": aligned_on, "engine": name, "model": model,
                           "made": now(), "made_in": made_in, "told": entries });
    if let Some(place) = &told.ran_on {
        file["ran_on"] = place.clone().into();
    }
    replace(&folder.join("voices.json"), &file)?;
    Ok(Outcome::Written {
        told: aligned.len(),
        voices: told.turns.iter().map(|turn| turn.label).collect::<HashSet<_>>().len(),
        ran_on: told.ran_on,
    })
}
