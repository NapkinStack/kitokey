//! Who is called what (D253): a model on this computer reads it, this program checks it. A name is proposed only with
//! the line of the transcript that holds it, and only for a voice the person left without a name.

use std::{collections::BTreeMap, fs, path::Path};

use serde_json::{Value, json};

use crate::{Names, Refused, Segment, allowed, refused, without_thought};

/// The contract of the voices told apart, as `voices.json` names it.
const VOICES: &str = "voices/v1";

/// The meeting's voices, in the order they are first heard, each with whether it is asked about. A model reads the n-th
/// as `Vn`: a label of the transcript's may be any line of text.
pub struct Voices<'a>(Vec<(&'a str, bool)>);

/// What is asked of one part of the meeting.
pub struct Asked<'a> {
    pub text: String,
    /// The JSON schema of its answer.
    pub shape: String,
    part: &'a [Segment],
    voices: Vec<usize>,
}

/// The names read for the voices, each with its line.
pub type Read<'a> = BTreeMap<&'a str, (String, &'a Segment)>;

/// The lines, each with its voice in `voices/v1`'s order: the one a person gave, else the one the folder's `voices.json`
/// tells when it was made on this transcript, else the transcript's own. A `voices.json` absent, unreadable or of another
/// form tells none.
pub fn told(mut segments: Vec<Segment>, transcript: &str, folder: &Path) -> Vec<Segment> {
    let mut lines = transcript.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
    let made = lines.find(|line| line["type"] == "complete").map(|line| line["made"].clone());
    let kept: Value = fs::read(folder.join("voices.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    if kept["contract"] != VOICES || !kept["aligned_on"].is_string() || made.as_ref() != Some(&kept["aligned_on"]) {
        return segments;
    }
    // To the hundredth, as the transcript holds a start.
    let at = |start: f64| (start * 100.0).round() as i64;
    let voices: BTreeMap<i64, &str> = kept["told"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|told| told["track"] == "remote")
        .filter_map(|told| Some((at(told["start"].as_f64()?), told["voice"].as_str().filter(|voice| numbered(voice))?)))
        .collect();
    for line in segments.iter_mut().filter(|line| line.speaker == "others" && !line.given) {
        if let Some(voice) = voices.get(&at(line.start)) {
            line.voice = Some(format!("remote/{voice}"));
        }
    }
    segments
}

/// Whether a label is one the voices step writes: a number counted from 1.
fn numbered(voice: &str) -> bool {
    !voice.starts_with('0') && !voice.is_empty() && voice.bytes().all(|byte| byte.is_ascii_digit())
}

/// Whether `speakers.json` could name this voice (`session-audio/v3`): its track, then its label on one line.
fn nameable(voice: &str) -> bool {
    voice
        .split_once('/')
        .is_some_and(|(track, label)| matches!(track, "local" | "remote") && !label.is_empty() && !label.contains(['\n', '\r']))
}

/// Whether a line holds a name as whole words, its capitals as they are: neither « Anne » in « Annette », nor « Jean » in
/// « Jean-Pierre ».
fn holds(line: &str, name: &str) -> bool {
    // What a word goes on with: a letter or a digit, or a hyphen before one.
    let goes_on = |mut next: std::iter::Peekable<&mut dyn Iterator<Item = char>>| match next.next() {
        Some('-') => next.peek().is_some_and(|after| after.is_alphanumeric()),
        next => next.is_some_and(char::is_alphanumeric),
    };
    line.match_indices(name).any(|(at, _)| {
        let before: &mut dyn Iterator<Item = char> = &mut line[..at].chars().rev();
        let after: &mut dyn Iterator<Item = char> = &mut line[at + name.len()..].chars();
        !goes_on(before.peekable()) && !goes_on(after.peekable())
    })
}

impl<'a> Voices<'a> {
    /// The voices of a transcript; one whose lines take a name the person gave, its own or its side's, is not asked about.
    pub fn of(segments: &'a [Segment], names: &Names) -> Self {
        let mut voices: Vec<(&str, bool)> = Vec::new();
        for segment in segments {
            if let Some(voice) = segment.voice.as_deref().filter(|voice| nameable(voice))
                && !voices.iter().any(|(known, _)| *known == voice)
            {
                voices.push((voice, names.of(segment).is_none()));
            }
        }
        Self(voices)
    }

    /// How many are asked about.
    pub fn unnamed(&self) -> usize {
        self.0.iter().filter(|(_, asked)| *asked).count()
    }

    fn place(&self, segment: &Segment) -> Option<usize> {
        self.0.iter().position(|(voice, _)| segment.voice.as_deref() == Some(voice))
    }

    /// What is asked of these lines; none, when no voice of theirs is asked about.
    pub fn request(&self, part: &'a [Segment]) -> Option<Asked<'a>> {
        let mut voices: Vec<usize> = part.iter().filter_map(|line| self.place(line)).filter(|&n| self.0[n].1).collect();
        voices.sort_unstable();
        voices.dedup();
        if voices.is_empty() {
            return None;
        }
        let labels: Vec<String> = voices.iter().map(|n| format!("V{}", n + 1)).collect();
        // As text: its keys' order is the order the engine writes, the line first, then the name it holds.
        let shape = format!(
            r#"{{"type":"object","properties":{{"names":{{"type":"array","maxItems":{},"items":{{"type":"object","properties":{{"line":{{"type":"integer"}},"name":{{"type":"string"}},"voice":{{"enum":{}}}}},"required":["line","name","voice"],"additionalProperties":false}}}}}},"required":["names"],"additionalProperties":false}}"#,
            labels.len(),
            json!(labels)
        );
        let mut text = format!(
            "You read the transcript of a meeting to find what the people who speak in it are called.\n\
             Each line of the transcript is its number, the voice that says it, and what was said. A voice is one person: \
             V1, V2 and so on; \"?\" is a voice that is not known.\n\
             Give a name to these voices only: {}. At most one name each, and only when a line shows it: the voice says its \
             own name, or another voice calls it by its name and it is the one that answers.\n\
             A name said to somebody is the name of the one spoken to, never of the voice that says it: when V1 says \
             \"Thank you, Claire\", Claire is not V1. A person the meeting only talks about is none of its voices.\n\
             Copy the name exactly as the line writes it, and give the number of that line. When no line names a voice, leave \
             that voice out: never guess. When no voice is named, \"names\" is an empty list.\n\
             Answer with one JSON object, nothing before or after it, as this JSON schema says:\n{shape}\n\n\
             Transcript:\n",
            labels.join(", ")
        );
        for (n, line) in part.iter().enumerate() {
            let who = self.place(line).map_or("?".into(), |n| format!("V{}", n + 1));
            text.push_str(&format!("{}. {who}: {}\n", n + 1, line.text));
        }
        Some(Asked { text, shape, part, voices })
    }

    /// The names an answer proposes and this program could check: a voice that was asked about, a line that is there and
    /// holds the name. Whatever else it says is left out, the rest kept; an answer of another form is refused.
    pub fn read(&self, answer: &str, asked: &Asked<'a>) -> Result<Read<'a>, Refused> {
        let said: Value = serde_json::from_str(without_thought(answer).trim()).unwrap_or_default();
        let Some(names) = said["names"].as_array() else {
            return refused(
                "answer.not_minutes",
                "the model's answer is not in the form asked: no name was read",
            );
        };
        let mut read = Read::new();
        for said in names {
            let voice = asked.voices.iter().find(|&&n| said["voice"] == format!("V{}", n + 1));
            let line = said["line"]
                .as_u64()
                .and_then(|n| asked.part.get(usize::try_from(n).ok()?.checked_sub(1)?));
            let name = said["name"].as_str().map(str::trim);
            if let (Some(&voice), Some(line), Some(name)) = (voice, line, name)
                && allowed(name)
                && name.contains(char::is_alphabetic)
                && holds(&line.text, name)
            {
                read.entry(self.0[voice].0).or_insert_with(|| (name.to_string(), line));
            }
        }
        Ok(read)
    }
}
