//! D131: each line of a transcript says who spoke, named by the user (#1230's S2). `transcript/v1`'s « a voice
//! given » (#1244): once complete, the shell sets one segment's `voice` to a label of the person's own — starting with
//! `#` — and its `given` to when, the file replaced whole; the label's name is kept in `speakers.json`'s `voices`
//! (`session-audio/v3`). A transcript made again keeps the voices given, carried by each segment's stretch of the
//! clock (D113); a given line no new one falls within is said, never dropped. No voice's sound is ever measured.

use std::path::Path;

use serde_json::Value;

use crate::{correction, speakers, telling};

/// The transcript's name, in the meeting's folder.
pub const TRANSCRIPT: &str = "transcript.jsonl";

/// Why a name is not given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// No `complete` line: the transcript is still made, or was stopped.
    NotComplete,
    /// No segment of that track starts there.
    NoSuchLine,
    /// A name the contract refuses: blank, over 60 characters, a line break.
    Name,
    /// A meeting before `session-audio/v3`, which holds no names.
    NotOffered,
    /// The voices were told again, or named otherwise, since the page showed them (D255).
    Changed,
    /// The file could not be read or written.
    File(String),
}

fn file_error(error: impl ToString) -> Refused {
    Refused::File(error.to_string())
}

/// A transcript as its lines, each kept as written, and each parsed.
struct Lines {
    raw: Vec<String>,
    parsed: Vec<Option<Value>>,
}

impl Lines {
    fn read(file: &Path) -> Result<Lines, Refused> {
        let text = std::fs::read_to_string(file).map_err(file_error)?;
        let raw: Vec<String> = text.split_inclusive('\n').map(str::to_string).collect();
        let parsed = raw.iter().map(|line| serde_json::from_str(line.trim_end()).ok()).collect();
        Ok(Lines { raw, parsed })
    }

    fn complete(&self) -> bool {
        self.parsed.iter().flatten().any(|value| value["type"] == "complete")
    }

    /// Each segment, by its index among the lines.
    fn segments(&self) -> impl Iterator<Item = (usize, &Value)> {
        self.parsed
            .iter()
            .enumerate()
            .filter_map(|(at, value)| value.as_ref().filter(|value| value["type"] == "segment").map(|value| (at, value)))
    }

    /// The segment of `track` that starts at `start`, to the hundredth: a segment is known by its speaker and start.
    fn find(&self, track: &str, start: f64) -> Option<usize> {
        let speaker = correction::speaker(track);
        self.segments()
            .find(|(_, value)| value["speaker"] == speaker && value["start"].as_f64().is_some_and(|at| (at - start).abs() < 0.005))
            .map(|(at, _)| at)
    }

    /// Segment `at` given `voice` at `given`, its line written anew, every other field as it was.
    fn set(&mut self, at: usize, voice: Value, given: &str) {
        if let Some(value) = self.parsed[at].as_mut() {
            value["voice"] = voice;
            value["given"] = Value::String(given.to_string());
            self.raw[at] = format!("{value}\n");
        }
    }

    /// Segment `at` given no voice any more, every other field as it was.
    fn unset(&mut self, at: usize) {
        if let Some(value) = self.parsed[at].as_mut() {
            value["voice"] = Value::Null;
            if let Some(segment) = value.as_object_mut() {
                segment.remove("given");
            }
            self.raw[at] = format!("{value}\n");
        }
    }

    fn write(&self, file: &Path) -> Result<(), Refused> {
        correction::replace(file, &self.raw.concat()).map_err(file_error)
    }
}

/// A segment's track: its own, else its speaker's (`transcript/v1`).
fn track_of(segment: &Value) -> &str {
    segment["track"]
        .as_str()
        .unwrap_or(if segment["speaker"] == "me" { "local" } else { "remote" })
}

/// What every naming checks first, in this order: the meeting holds names, the name is one the contract allows, the
/// transcript is complete and holds that line. Nothing is written before.
fn ready(folder: &Path, track: &str, start: f64, name: &str) -> Result<(Lines, usize, String), Refused> {
    if !speakers::offered(folder) {
        return Err(Refused::NotOffered);
    }
    let name = name.trim();
    if !speakers::allowed(name) {
        return Err(Refused::Name);
    }
    let lines = Lines::read(&folder.join(TRANSCRIPT))?;
    if !lines.complete() {
        return Err(Refused::NotComplete);
    }
    let at = lines.find(track, start).ok_or(Refused::NoSuchLine)?;
    Ok((lines, at, name.to_string()))
}

/// The person's label for `name` on `track`: the one already named so, else the next `#n` neither the names nor the
/// transcript use.
fn label_for(folder: &Path, lines: &Lines, track: &str, name: &str) -> String {
    let names = speakers::voices(folder);
    let prefix = format!("{track}/");
    if let Some(key) = names
        .iter()
        .find(|(key, named)| key.starts_with(&prefix) && named.as_str() == name)
        .map(|(key, _)| key)
    {
        return key[prefix.len()..].to_string();
    }
    let number = |label: &str| label.strip_prefix('#').and_then(|n| n.parse::<u32>().ok());
    let in_names = names.keys().filter_map(|key| key.strip_prefix(&prefix)).filter_map(number);
    let in_lines = lines
        .segments()
        .filter(|(_, segment)| track_of(segment) == track)
        .filter_map(|(_, segment)| segment["voice"].as_str().and_then(number));
    format!("#{}", in_names.chain(in_lines).max().unwrap_or(0) + 1)
}

/// The line of `track` starting at `start` given to `name`, it alone: a label of the person's own, `given` set to
/// `when`, the name kept with it. The label is returned.
pub fn line_named(folder: &Path, track: &str, start: f64, name: &str, when: &str) -> Result<String, Refused> {
    let (mut lines, at, name) = ready(folder, track, start, name)?;
    let label = label_for(folder, &lines, track, &name);
    speakers::voice_written(folder, &format!("{track}/{label}"), &name).map_err(file_error)?;
    lines.set(at, Value::String(label.clone()), when);
    lines.write(&folder.join(TRANSCRIPT))?;
    Ok(label)
}

/// The voice of the line of `track` starting at `start` named `name`, every line of it: a voice of the person's own,
/// its name; a voice not told, its side's (#1205); a producer's label, a label of the person's own given first to each
/// of its lines — a producer's label holds within one transcript only (`transcript/v1`).
pub fn voice_named(folder: &Path, track: &str, start: f64, name: &str, when: &str) -> Result<(), Refused> {
    let (mut lines, at, name) = ready(folder, track, start, name)?;
    // A line's voice as the page shows it (D202): a person's word, then the voices step's, then the transcript's own.
    let read = telling::Read::of(folder);
    let voice_of = |segment: &Value| {
        segment["start"]
            .as_f64()
            .and_then(|start| read.voice(track_of(segment), start))
            .or_else(|| segment["voice"].as_str().map(str::to_string))
    };
    let voice = lines.parsed[at].as_ref().and_then(voice_of);
    match voice {
        None => {
            let mut sides = speakers::read(folder);
            if track == "local" {
                sides.me = Some(name);
            } else {
                sides.others = Some(name);
            }
            speakers::write(folder, &sides).map(|_| ()).map_err(file_error)
        }
        Some(label) if label.starts_with('#') => speakers::voice_written(folder, &format!("{track}/{label}"), &name).map_err(file_error),
        Some(told) => {
            let label = label_for(folder, &lines, track, &name);
            speakers::voice_written(folder, &format!("{track}/{label}"), &name).map_err(file_error)?;
            let same: Vec<usize> = lines
                .segments()
                .filter(|(_, segment)| track_of(segment) == track && voice_of(segment).as_deref() == Some(told.as_str()))
                .map(|(at, _)| at)
                .collect();
            for at in same {
                lines.set(at, Value::String(label.clone()), when);
            }
            lines.write(&folder.join(TRANSCRIPT))
        }
    }
}

/// `name`, given at `when` to the voice the step told as `voice`, taken back (D255): its lines given then are the step's
/// again, and a label no line has any more loses its name. Lines the person gave otherwise stay theirs, and a voice they
/// named otherwise since is left as it is.
pub fn voice_unnamed(folder: &Path, track: &str, voice: &str, name: &str, when: &str) -> Result<(), Refused> {
    let mut lines = Lines::read(&folder.join(TRANSCRIPT))?;
    let read = telling::Read::of(folder);
    let told = |segment: &Value| segment["start"].as_f64().and_then(|start| read.told(track, start)) == Some(voice);
    let named: Vec<(usize, Value)> = lines
        .segments()
        .filter(|(_, segment)| track_of(segment) == track && segment["given"] == when && told(segment))
        .map(|(at, segment)| (at, segment["voice"].clone()))
        .collect();
    let Some(label) = named.first().map(|(_, label)| label.clone()) else {
        return Err(Refused::NoSuchLine);
    };
    let key = format!("{track}/{}", label.as_str().unwrap_or_default());
    if speakers::voices(folder).get(&key).map(String::as_str) != Some(name) {
        return Err(Refused::Changed);
    }
    for (at, _) in named {
        lines.unset(at);
    }
    lines.write(&folder.join(TRANSCRIPT))?;
    let kept = lines
        .segments()
        .any(|(_, segment)| track_of(segment) == track && segment["voice"] == label);
    if kept {
        return Ok(());
    }
    speakers::voice_forgotten(folder, &key).map_err(file_error)
}

/// A segment a person gave a voice: its track, stretch, voice and when.
struct Given {
    track: String,
    start: f64,
    end: f64,
    voice: Value,
    given: String,
    instant: Option<chrono::DateTime<chrono::FixedOffset>>,
}

fn given_in(lines: &Lines) -> Vec<Given> {
    lines
        .segments()
        .filter_map(|(_, segment)| {
            let given = segment["given"].as_str().filter(|given| !given.is_empty())?;
            Some(Given {
                track: track_of(segment).to_string(),
                start: segment["start"].as_f64()?,
                end: segment["end"].as_f64()?,
                voice: segment.get("voice").cloned().unwrap_or(Value::Null),
                given: given.to_string(),
                instant: chrono::DateTime::parse_from_rfc3339(given).ok(),
            })
        })
        .collect()
}

/// For each segment of `made`, the given segment it takes its voice from: of the same track, the segment's middle
/// within its stretch, both ends included; within two, the one given last.
fn matches<'a>(given: &'a [Given], made: &Lines) -> Vec<(usize, Option<&'a Given>)> {
    made.segments()
        .map(|(at, segment)| {
            let track = track_of(segment);
            let found = match (segment["start"].as_f64(), segment["end"].as_f64()) {
                (Some(start), Some(end)) => {
                    let middle = (start + end) / 2.0;
                    given
                        .iter()
                        .filter(|one| one.track == track && one.start <= middle && middle <= one.end)
                        .max_by_key(|one| one.instant)
                }
                _ => None,
            };
            (at, found)
        })
        .collect()
}

/// The given segments that no new segment falls within: each its track and start.
fn unmatched(given: &[Given], made: &Lines) -> Vec<(String, f64)> {
    given
        .iter()
        .filter(|one| {
            !made
                .segments()
                .any(|(_, segment)| match (segment["start"].as_f64(), segment["end"].as_f64()) {
                    (Some(start), Some(end)) => {
                        let middle = (start + end) / 2.0;
                        track_of(segment) == one.track && one.start <= middle && middle <= one.end
                    }
                    _ => false,
                })
        })
        .map(|one| (one.track.clone(), one.start))
        .collect()
}

/// A line of a transcript: its index among the lines, its start and its end.
type Stretch = (usize, f64, f64);

/// For each voice `made`'s producer told (a label not of the person's own), the given voice of the same track it
/// overlaps most in time, as diarization tools match speakers across two runs: every line of it takes that voice and
/// that voice's latest `given`. Within two equal, the one given last.
fn by_voice(given: &[Given], made: &Lines) -> Vec<(usize, Value, String)> {
    // By track and voice, its lines: each its index, start and end.
    let mut told: std::collections::BTreeMap<(&str, &str), Vec<Stretch>> = Default::default();
    for (at, segment) in made.segments() {
        if let (Some(voice), Some(start), Some(end)) = (segment["voice"].as_str(), segment["start"].as_f64(), segment["end"].as_f64())
            && !voice.starts_with('#')
        {
            told.entry((track_of(segment), voice)).or_default().push((at, start, end));
        }
    }
    let mut taken = Vec::new();
    for ((track, _), its) in told {
        // Each given voice of the track: its time shared with this one, and its segment given last.
        let mut best: Option<(f64, &Given)> = None;
        for one in given.iter().filter(|one| one.track == track) {
            let of_it = given.iter().filter(|other| other.track == track && other.voice == one.voice);
            let shared: f64 = of_it
                .clone()
                .map(|other| {
                    its.iter()
                        .map(|&(_, start, end)| (end.min(other.end) - start.max(other.start)).max(0.0))
                        .sum::<f64>()
                })
                .sum();
            let last = of_it.max_by_key(|other| other.instant).unwrap_or(one);
            if shared > 0.0 && best.is_none_or(|(most, by)| shared > most || (shared == most && last.instant > by.instant)) {
                best = Some((shared, last));
            }
        }
        if let Some((_, by)) = best {
            taken.extend(its.iter().map(|&(at, _, _)| (at, by.voice.clone(), by.given.clone())));
        }
    }
    taken
}

/// The voices given in `previous` carried to `made`, a transcript made again, once it is complete: each voice its
/// producer told takes the given voice it overlaps most, on every line of it; then each new segment whose middle
/// falls within a given one's stretch takes its `voice` and `given` (D113, `transcript/v1`). The given
/// segments no new one falls within are returned, each its track and start.
pub fn carried(previous: &Path, made: &Path) -> Result<Vec<(String, f64)>, Refused> {
    let mut lines = Lines::read(made)?;
    if !lines.complete() {
        return Err(Refused::NotComplete);
    }
    let given = given_in(&Lines::read(previous)?);
    if given.is_empty() {
        return Ok(Vec::new());
    }
    let lost = unmatched(&given, &lines);
    // A voice the producer told takes its name on every line of it first; then each line within a given stretch
    // takes that stretch's voice, the narrower naming written last.
    let mut taken = by_voice(&given, &lines);
    taken.extend(
        matches(&given, &lines)
            .into_iter()
            .filter_map(|(at, by)| by.map(|by| (at, by.voice.clone(), by.given.clone()))),
    );
    if !taken.is_empty() {
        for (at, voice, given) in taken {
            lines.set(at, voice, &given);
        }
        lines.write(made)?;
    }
    Ok(lost)
}

/// How many given segments of `previous` `current` holds no line for: what the page says after a redo. Unreadable
/// files, none.
pub fn lost(previous: &Path, current: &Path) -> usize {
    let (Ok(previous), Ok(current)) = (Lines::read(previous), Lines::read(current)) else {
        return 0;
    };
    unmatched(&given_in(&previous), &current).len()
}
