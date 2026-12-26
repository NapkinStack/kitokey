//! What `summary` reads and writes, with no provider in sight: the transcript of a session as
//! `contracts/transcript/v1` describes it, and its minutes as `contracts/minutes/v4` does.
//!
//! The minutes exist whole or not at all: an answer that is not minutes is refused before a
//! byte is written, and the file takes its name only once it is complete.

use std::{collections::BTreeMap, fs, io, path::Path};

pub mod log;
pub mod naming;
pub mod provider;

/// The contract this module reads, as the transcript's first line names it.
pub const TRANSCRIPT: &str = "transcript/v1";
/// The contract this module provides, as the minutes' front matter names it.
pub const MINUTES: &str = "minutes/v4";

/// A stretch of speech, as the transcript holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub speaker: String,
    pub start: f64,
    pub end: f64,
    pub text: String,
    /// Its voice, told or given, as `speakers.json` keys it: `<track>/<voice>`; none, not known.
    pub voice: Option<String>,
    /// Whether a person gave it that voice, or said it is not known (`transcript/v1`, `given`).
    pub given: bool,
}

/// Why something a file or a provider gave was refused: one sentence, for the user — and,
/// when a person acts on the cause differently, its code as `summarising/v1` lists it.
#[derive(Debug, PartialEq, Eq)]
pub struct Refused(pub String, pub Option<&'static str>);

fn refused<T>(code: &'static str, why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into(), Some(code)))
}

/// The segments of a transcript, in the order of the meeting. A line still being written —
/// no line feed yet — is left out; a type or a field this version does not know is skipped.
pub fn read_transcript(text: &str) -> Result<Vec<Segment>, Refused> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(end) = text.rfind('\n') else {
        return refused(
            "transcript.unusable",
            "the transcript holds no whole line yet: it is only being started, or it is empty",
        );
    };
    let whole = &text[..end];
    let mut lines = whole.lines();
    let header: serde_json::Value = lines.next().and_then(|line| serde_json::from_str(line).ok()).unwrap_or_default();
    if header["type"] != "header" || header["contract"] != TRANSCRIPT {
        return refused(
            "transcript.unusable",
            format!("this file is not a transcript this version reads: its first line does not name {TRANSCRIPT}"),
        );
    }
    let mut segments = Vec::new();
    let mut known = std::collections::HashSet::new();
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            return refused("transcript.unusable", "the transcript holds a line that is not JSON");
        };
        if value["type"] != "segment" {
            continue;
        }
        let (Some(speaker), Some(start), Some(end), Some(text)) = (
            value["speaker"].as_str(),
            value["start"].as_f64(),
            value["end"].as_f64(),
            value["text"].as_str(),
        ) else {
            return refused(
                "transcript.unusable",
                "the transcript holds a segment without its speaker, its times or its text",
            );
        };
        if text.contains(['\n', '\r']) {
            return refused(
                "transcript.unusable",
                format!("the transcript holds a segment whose text is on more than one line, at {start}"),
            );
        }
        // What the transcript holds is never said back: a failure's sentence is logged (ADR-0007).
        if !matches!(speaker, "me" | "others") {
            return refused(
                "transcript.unusable",
                format!("the transcript holds a segment of a speaker other than me or others, at {start}"),
            );
        }
        if end < start || start < 0.0 {
            return refused(
                "transcript.unusable",
                format!("the transcript holds a segment this version refuses: {start} to {end}"),
            );
        }
        // A segment is known by its speaker and its start: said twice, it is read once.
        // Adding zero makes the two zeros one: -0.0 and 0.0 are the same start.
        if known.insert((speaker == "me", (start + 0.0).to_bits())) {
            let track = value["track"].as_str().unwrap_or(if speaker == "me" { "local" } else { "remote" });
            segments.push(Segment {
                speaker: speaker.into(),
                start,
                end,
                text: text.into(),
                voice: value["voice"].as_str().map(|voice| format!("{track}/{voice}")),
                given: value["given"].is_string(),
            });
        }
    }
    if segments.is_empty() {
        return refused(
            "transcript.no_speech",
            "the transcript holds no speech: there is nothing to write minutes of",
        );
    }
    segments.sort_by(|a, b| a.start.total_cmp(&b.start));
    Ok(segments)
}

/// What a test of a provider sends: one sentence of the program's own, nothing of a meeting.
pub const TEST: &str = "Answer with the single word OK.";

/// The contract of the minutes written in a structure (D111).
pub const MINUTES_IN_A_STRUCTURE: &str = "minutes/v5";

/// A section of a structure (`minutes/v5`): its id, what goes in it said in one line for the
/// front matter, and how the model is asked for it.
#[derive(Debug)]
pub struct Section {
    pub id: &'static str,
    pub about: &'static str,
    pub ask: &'static str,
}

/// A kind of meeting and its sections, in their order (`minutes/v5`, D111).
#[derive(Debug)]
pub struct Structure {
    pub name: &'static str,
    pub sections: &'static [Section],
    /// The id of the section that holds the meeting's actions.
    pub actions: Option<&'static str>,
}

/// How the actions' section is asked, whatever the structure: v4's Actions.
const ASK_ACTIONS: &str = "Every task the meeting agreed on or asked for, one bullet each, even when nobody took it and \
     no date was set: what is to be done — who does it — by when. Go through the whole transcript before writing this \
     section: a task said once counts, and so does one said as a need — something that must be done, prepared, sent \
     again or kept in reserve. A task belongs here, not in another section.";
const ABOUT_ACTIONS: &str = "Every task agreed on or asked for: what — who — by when.";

const fn section(id: &'static str, about: &'static str, ask: &'static str) -> Section {
    Section { id, about, ask }
}

/// The six structures `minutes/v5` names, `general` first: v4's three sections.
pub const STRUCTURES: [Structure; 6] = [
    Structure {
        name: "general",
        sections: &[
            section(
                "summary",
                "What the meeting was for and what came out of it.",
                "What the meeting was for and what came out of it, in a few sentences.",
            ),
            section("actions", ABOUT_ACTIONS, ASK_ACTIONS),
            section(
                "key_points",
                "What was decided, the figures, the dates, what stays open.",
                "What was decided, the figures, the dates, what stays open, one bullet each.",
            ),
        ],
        actions: Some("actions"),
    },
    Structure {
        name: "one_to_one",
        sections: &[
            section(
                "updates",
                "What each person said of their work since last time.",
                "What each person said of their work since last time, one bullet each.",
            ),
            section(
                "feedback",
                "Feedback given or asked for, either way.",
                "Feedback given or asked for, either way, one bullet each, as said.",
            ),
            section("actions", ABOUT_ACTIONS, ASK_ACTIONS),
        ],
        actions: Some("actions"),
    },
    Structure {
        name: "stand_up",
        sections: &[
            section(
                "progress",
                "What each person did and will do next.",
                "What each person did and will do next, one bullet each.",
            ),
            section(
                "blockers",
                "What stops someone, and who can help.",
                "What stops someone, and who can help, one bullet each.",
            ),
            section("actions", ABOUT_ACTIONS, ASK_ACTIONS),
        ],
        actions: Some("actions"),
    },
    Structure {
        name: "client_call",
        sections: &[
            section(
                "needs",
                "The client's situation and what they need.",
                "The client's situation and what they need, in a few sentences.",
            ),
            section(
                "questions",
                "The client's questions and objections, and the answers given.",
                "The client's questions and objections, and the answers given, one bullet each.",
            ),
            section("next_steps", ABOUT_ACTIONS, ASK_ACTIONS),
        ],
        actions: Some("next_steps"),
    },
    Structure {
        name: "interview",
        sections: &[
            section(
                "background",
                "The candidate's background, as said in the meeting.",
                "The candidate's background as said in the meeting, in a few sentences. Never judge the candidate.",
            ),
            section(
                "answers",
                "What the candidate answered, question by question.",
                "What the candidate answered, question by question, one bullet each, as said: never a judgement of the \
                 answer or of the candidate.",
            ),
            section(
                "questions",
                "What the candidate asked, and the answers given.",
                "What the candidate asked, and the answers given, one bullet each.",
            ),
            section("next_steps", ABOUT_ACTIONS, ASK_ACTIONS),
        ],
        actions: Some("next_steps"),
    },
    Structure {
        name: "project_review",
        sections: &[
            section(
                "status",
                "Where the project stands against its plan.",
                "Where the project stands against its plan, in a few sentences.",
            ),
            section("risks", "Each risk or issue raised.", "Each risk or issue raised, one bullet each."),
            section("decisions", "What was decided.", "What was decided, one bullet each."),
            section("actions", ABOUT_ACTIONS, ASK_ACTIONS),
        ],
        actions: Some("actions"),
    },
];

/// The structure of that name, when it is one of the six.
pub fn structure(name: &str) -> Option<&'static Structure> {
    STRUCTURES.iter().find(|structure| structure.name == name)
}

/// A format a person made (`summarising/v1`'s `--format`, D129), read from its file's text: its sections asked
/// in the person's words, the actions' as every structure asks them. Why it is not one, otherwise. The program
/// reads one format and ends: its words are kept for the run, as the six structures' are.
pub fn format(text: &str) -> Result<&'static Structure, String> {
    let format: serde_json::Value = serde_json::from_str(text).map_err(|why| format!("the format is not JSON: {why}"))?;
    let structure = name(format.get("structure")).ok_or("the format's structure is missing or out of bounds")?;
    if self::structure(structure).is_some() {
        return Err(format!("{structure} is one of the six structures: a format never takes its name"));
    }
    let given = format
        .get("sections")
        .and_then(serde_json::Value::as_array)
        .filter(|given| (1..=6).contains(&given.len()));
    let given = given.ok_or("the format holds no sections, or more than six")?;
    let actions = match format.get("actions") {
        None => None,
        actions => Some(name(actions).ok_or("the format's actions are out of bounds")?),
    };
    let mut sections = Vec::with_capacity(given.len());
    for section in given {
        let id = name(section.get("id")).ok_or("a section's id is missing or out of bounds")?;
        let about = section
            .get("about")
            .and_then(serde_json::Value::as_str)
            .filter(|about| !about.is_empty() && about.chars().count() <= 200 && !about.contains(['\n', '\r']))
            .ok_or("a section's about is missing, empty, longer than 200 characters or on two lines")?;
        if sections.iter().any(|known: &Section| known.id == id) {
            return Err(format!("the section {id} is named twice"));
        }
        let (id, about): (&'static str, &'static str) = (kept(id), kept(about));
        sections.push(Section {
            id,
            about,
            ask: if Some(id) == actions { ASK_ACTIONS } else { about },
        });
    }
    if let Some(actions) = actions
        && !sections.iter().any(|section| section.id == actions)
    {
        return Err(format!("the format's actions name no section: {actions}"));
    }
    Ok(Box::leak(Box::new(Structure {
        name: kept(structure),
        sections: Box::leak(sections.into_boxed_slice()),
        actions: actions.map(kept),
    })))
}

/// A name of `minutes/v5`'s: lowercase letters, digits and `_`, one to 40 of them.
fn name(value: Option<&serde_json::Value>) -> Option<&str> {
    value
        .and_then(serde_json::Value::as_str)
        .filter(|name| (1..=40).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
}

/// A word of the format, kept for the run.
fn kept(word: &str) -> &'static str {
    Box::leak(word.to_owned().into_boxed_str())
}

/// The names a person gave the meeting's two sides and its voices (#1205), as `speakers.json` of `session-audio/v3`
/// holds them; none, the line keeps the transcript's word alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    pub me: Option<String>,
    pub others: Option<String>,
    /// Keyed as [`Segment::voice`].
    pub voices: BTreeMap<String, String>,
}

impl Names {
    /// The name a line takes: its voice's, else its side's.
    fn of(&self, segment: &Segment) -> Option<&String> {
        let side = if segment.speaker == "me" { &self.me } else { &self.others };
        self.of_voice(segment).or(side.as_ref())
    }

    fn of_voice(&self, segment: &Segment) -> Option<&String> {
        segment.voice.as_ref().and_then(|voice| self.voices.get(voice))
    }
}

/// The rule said with the names, after the one on the transcript's two words (#1205).
const NAMED: &str = "A name in brackets after \"me\" or \"others\" is the one the user gave that side: write it for them.\n";
/// The same where a line takes a voice's name.
const NAMED_VOICE: &str =
    "A name in brackets after \"me\" or \"others\" is the one the user gave whoever says that line: write it for them.\n";
/// Where it goes: the end of the rule on "me" and "others".
const AFTER_SIDES: &str = "or the names the meeting or the context gives.\n";

/// A name as `session-audio/v3` allows it: one line, 1 to 60 characters, not blank.
fn allowed(name: &str) -> bool {
    !name.trim().is_empty() && name.chars().count() <= 60 && !name.contains(['\n', '\r'])
}

/// The names a meeting's folder holds: each the contract allows, else none; a `speakers.json` absent, unreadable or
/// that is no JSON object, none at all — the meeting read as before.
pub fn speakers(folder: &Path) -> Names {
    let Some(object) = fs::read(folder.join("speakers.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(&bytes).ok())
    else {
        return Names::default();
    };
    let read = |value: &serde_json::Value| value.as_str().filter(|name| allowed(name)).map(str::to_string);
    let name = |key: &str| object.get(key).and_then(read);
    Names {
        me: name("me"),
        others: name("others"),
        voices: object
            .get("voices")
            .and_then(serde_json::Value::as_object)
            .into_iter()
            .flatten()
            .filter_map(|(voice, name)| Some((voice.clone(), read(name)?)))
            .collect(),
    }
}

/// The language a transcript's header names (#1473): a code of ISO 639-1, as the shell writes it (`session-audio`'s
/// `language`), or none — detected by the engine (`null`), or anything else, never put in a request as it is.
pub fn language_of(transcript: &str) -> Option<String> {
    let header: serde_json::Value = serde_json::from_str(transcript.lines().next()?).ok()?;
    let code = header["language"].as_str()?;
    (code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_lowercase())).then(|| code.to_string())
}

/// The sentence of a request that leaves the meeting's language for the model to guess.
const GUESSED: &str = "Write everything in the language the meeting is held in";

/// `asked` with the meeting's language said by its name when the header names one (#1473): a small local model left
/// to infer it followed the language of these instructions, English. Said once more after the transcript, in that
/// language itself: a 1B model follows the last words it reads and their language (gemma3:1b answered in English 2
/// runs in 5 with the first sentence alone). None, `asked` as it is.
pub fn in_language(asked: String, language: Option<&str>) -> String {
    let Some(code) = language else { return asked };
    let (_, coded, closing) = said_in(code);
    let mut asked = asked.replacen(
        GUESSED,
        &format!("Write everything in {coded}, the language the meeting is held in"),
        1,
    );
    asked.push_str(&format!("\n{closing}\n"));
    asked
}

/// A language as a request says it: its name, its name with its code, and the request's last line, in that language.
fn said_in(code: &str) -> (String, String, String) {
    let (name, closing) = match code {
        "fr" => ("French", "Réponds en français, titres compris."),
        "en" => ("English", "Answer in English, the titles included."),
        "de" => ("German", "Antworte auf Deutsch, auch die Titel."),
        "es" => ("Spanish", "Responde en español, también los títulos."),
        "it" => ("Italian", "Rispondi in italiano, anche i titoli."),
        "pt" => ("Portuguese", "Responda em português, incluindo os títulos."),
        "nl" => ("Dutch", "Antwoord in het Nederlands, ook de titels."),
        _ => {
            let coded = format!("the language of ISO 639-1 code \"{code}\"");
            let closing = format!("Answer in {coded}, the titles included.");
            return (coded.clone(), coded, closing);
        }
    };
    (name.into(), format!("{name} ({code})"), closing.into())
}

/// What a provider is asked for `minutes/v4`: [`request_in`] without a structure.
pub fn request(segments: &[Segment], context: Option<&str>) -> String {
    request_in(segments, context, None)
}

/// What a provider is asked: the rules, the structure's sections when there is one (`minutes/v5`),
/// v4's three otherwise, the context the user attached, the meeting.
pub fn request_in(segments: &[Segment], context: Option<&str>, structure: Option<&Structure>) -> String {
    request_named(segments, context, structure, &Names::default())
}

/// [`request_named`] for an engine (`Provider::is_engine`), sent `shape`'s schema (D141): the rules and the meeting the
/// same, the minutes' Markdown form replaced by their JSON — the schema given as text, each content in Markdown, an
/// action a line, the transcript never copied. Ollama advises the schema in the prompt beside its `format`
/// (docs.ollama.com/capabilities/structured-outputs, read 2026-12-05; ollama#18567, 2026-09-21); without it, S5 at
/// 36f8f4a2 copied the transcript into the actions until cut. The decider agreed to this change of D5's request
/// for that engine alone (2026-12-05).
pub fn request_shaped(segments: &[Segment], context: Option<&str>, structure: Option<&Structure>, names: &Names, shape: &str) -> String {
    let mut asked = request_named(segments, context, structure, names);
    let from = asked.find("Open your answer on one line").expect("the request asks its form");
    let (end, sections) = match structure {
        None => ("in this order:\n", STRUCTURES[0].sections),
        Some(structure) => ("What each section holds:\n", structure.sections),
    };
    let to = from + asked[from..].find(end).expect("the request lists its sections") + end.len();
    let form = format!(
        "Answer with one JSON object, nothing before or after it, as this JSON schema says:\n{shape}\n\
         Its \"title\" names the meeting: a few words in the meeting's language saying what it was about, at most \
         80 characters, never a date, without a slash. Each section is an object: its \"title\", a few words in the \
         meeting's language naming the section, never its content; its \"content\", in Markdown, without a title. \
         In the actions, one action a line, a bullet each. Never copy the transcript into a section: write what \
         the meeting said, once. What each section holds, under its key, in this order:\n"
    );
    asked.replace_range(from..to, &form);
    if shape.contains(r#""tasks":"#) {
        let alone = "In the actions, one action a line, a bullet each.";
        let by_task = "The actions are a list of \"tasks\", one object for each task, each thing under its own key: \"about\", the \
                       thing the task is about, in a few words, never a person, worded the same for each task about it; \
                       \"task\", what is to be done; \"who\", who does it; \"when\", by when; \"time\", the one time, as [mm:ss], \
                       of the passage it came from. \"who\", \"when\" and \"time\" are empty where the meeting does not say, \
                       never a guess. A meeting without a task has one, which says so.";
        asked = asked.replacen(alone, by_task, 1);
    }
    let from_sections = asked[from..].find("under its key, in this order:\n").expect("the form ends") + from;
    // The sections listed « 1. … » after it, each named by its key.
    let mut at = from_sections;
    for (n, section) in sections.iter().enumerate() {
        let item = format!("\n{}. ", n + 1);
        at += asked[at..].find(&item).expect("the request lists each section") + item.len();
        asked.insert_str(at, &format!("\"{}\": ", section.id));
    }
    asked
}

/// [`request_in`], each line saying its voice's name, else its side's, beside the transcript's word, « me (Sarah) », and one rule saying
/// what that name is (#1205). Without a name, the request is [`request_in`]'s, byte for byte.
pub fn request_named(segments: &[Segment], context: Option<&str>, structure: Option<&Structure>, names: &Names) -> String {
    let mut asked = String::from(
        "You write the minutes of a meeting from its transcript.\n\
         Write everything in the language the meeting is held in, the three titles included: \
         never use an English word of these instructions as a title.\n\
         Write only what the transcript says: invent no name, no date, no decision.\n\
         When the meeting did not settle who does a task or by when, say so in the meeting's \
         language — \"not specified\", or that it was proposed and not accepted. Never guess.\n\
         A person the meeting talks about is not a participant: never give them an action.\n\
         In the transcript, \"me\" is what the recording machine's microphone heard — the \
         person who recorded and whoever sat beside them — and \"others\" is everyone heard \
         through the machine. These two are the transcript's words, not the meeting's: never \
         write the words \"me\" or \"others\" in the minutes — write, in the meeting's language, \
         the person who recorded and the other participants, or the names the meeting or the \
         context gives.\n\n\
         The transcript was written by a speech recogniser, and holds its errors: a word heard \
         as another that sounds alike, a name or a figure misheard, a sentence written twice or \
         several times in a row, a sentence of \"others\" written again under \"me\" as an echo, \
         a reply missing. Read the meeting through them: where what was meant is certain from \
         the rest of the meeting, write what was meant; where a name, a figure, a date or who \
         does a task is uncertain, write it as heard and say it is uncertain. A sentence written \
         twice counts once. The user's context, when there is one, names who was there and the \
         words of the trade: read the names, the words and who speaks on which side through \
         it. A task said as \"I\" names nobody, and each side may hold several people: give it \
         an owner without doubt only when the meeting names them; otherwise write the likely \
         owner with \"probably\", or none.\n\n\
         Open your answer on one line that names the meeting: a title of first level — a line \
         starting with one number sign and a space, in plain text —, a few words in the \
         meeting's language saying what it was about, at most 80 characters, never a date, without a slash.\n\
         Then answer with exactly three sections and nothing between or after them. Each \
         opens on a title of second level — a line starting with two number signs and a space, \
         in plain text — in this order:\n",
    );
    match structure {
        None => asked.push_str(
            "1. What the meeting was for and what came out of it, in a few sentences.\n\
             2. Every task the meeting agreed on or asked for, one bullet each, even when nobody \
             took it and no date was set: what is to be done — who does it — by when. Go through \
             the whole transcript before writing this section: a task said once counts, and so \
             does one said as a need — something that must be done, prepared, sent again or kept \
             in reserve. A task belongs here, not in the third section.\n\
             3. What was decided, the figures, the dates, what stays open, one bullet each.\n\
             A section with nothing to say says that there is none.\n\
             End each bullet of the second and third sections with one time, as [mm:ss] copied from \
             the transcript, of the passage it came from: never a list, nothing after it, and never \
             make one up.\n\n",
        ),
        Some(structure) => {
            // D111's second spike: a small model copies a skeleton where it misses an order said in words.
            let three = "Then answer with exactly three sections";
            let at = asked.rfind(three).expect("the request names its sections' number");
            let mut skeleton = format!(
                "Then exactly {} sections, nothing between or after them. Your answer is this skeleton, copied line \
                 for line, each <…> replaced:\n\n# <the meeting's title>\n\n",
                structure.sections.len()
            );
            for n in 1..=structure.sections.len() {
                skeleton.push_str(&format!("## <section {n}'s title>\n<section {n}'s content>\n\n"));
            }
            skeleton.push_str(
                "Each title is a few words in the meeting's language naming the section, never its content; the \
                 content goes on the lines below it. What each section holds:\n",
            );
            asked.replace_range(at.., &skeleton);
            // v4's three titles are not the structure's number.
            let titles = "the three titles included";
            let at = asked.find(titles).expect("the request names its titles");
            asked.replace_range(at..at + titles.len(), "the titles included");
            for (n, section) in structure.sections.iter().enumerate() {
                asked.push_str(&format!("{}. {}\n", n + 1, section.ask));
            }
            asked.push_str(
                "A section with nothing to say says that there is none, in a sentence: it is never left \
                 empty, and never filled with what the transcript does not say.\n\
                 End each bullet with one time, as [mm:ss] copied from the transcript, of the passage it \
                 came from: never a list, nothing after it, and never make one up.\n\n",
            );
        }
    }
    if let Some(context) = context.map(str::trim).filter(|context| !context.is_empty()) {
        asked.push_str(&format!("Context given by the user:\n{context}\n\n"));
    }
    if segments.iter().any(|segment| names.of(segment).is_some())
        && let Some(at) = asked.find(AFTER_SIDES)
    {
        let voices = segments.iter().any(|segment| names.of_voice(segment).is_some());
        asked.insert_str(at + AFTER_SIDES.len(), if voices { NAMED_VOICE } else { NAMED });
    }
    asked.push_str("Transcript:\n");
    for segment in segments {
        let seconds = segment.start as u64;
        let who = match names.of(segment) {
            Some(name) => format!("{} ({name})", segment.speaker),
            None => segment.speaker.clone(),
        };
        asked.push_str(&format!("[{:02}:{:02}] {}: {}\n", seconds / 60, seconds % 60, who, segment.text));
    }
    asked
}

/// From how long, in seconds, an engine is not asked a meeting's minutes at once (#1437): it wrote those of a 30-min
/// meeting uncut (2026-11-26); of a 37-min one, it was cut or left out some nine tasks in ten (2026-12-05).
const LONG: f64 = 30.0 * 60.0;

/// The most of a silence, in seconds, that counts in how long a part is: it holds nothing to write, and a recording
/// left on would be cut around each line heard since.
const SILENCE: f64 = 60.0;

/// The parts a meeting's minutes are asked in, by its lines, in order: the fewest that each last less than [`LONG`], of
/// equal time, a line in the part it starts in — one may end a line later —, a part without a line left out. One, asked
/// once. Only v4's sections and `general`'s: another structure's have no one summary to join.
pub fn parts<'a>(segments: &'a [Segment], structure: Option<&Structure>) -> Vec<&'a [Segment]> {
    if !joins(structure) {
        return vec![segments];
    }
    // When each line starts, two said at once counted once and a silence for SILENCE at most.
    let mut starts = Vec::new();
    let (mut lasted, mut heard) = (0.0, segments.first().map_or(0.0, |first| first.start));
    for segment in segments {
        lasted += (segment.start - heard).clamp(0.0, SILENCE);
        starts.push(lasted);
        lasted += (segment.end - segment.start.max(heard)).max(0.0);
        heard = heard.max(segment.end);
    }
    let count = (lasted / LONG).floor() + 1.0;
    // A last line said wholly during another starts at the very end: it is the last part's.
    let part = |line: usize| (starts[line] * count / lasted).min(count - 1.0) as usize;
    let mut parts = Vec::new();
    let mut from = 0;
    for line in 1..segments.len() {
        if part(line) != part(line - 1) {
            parts.push(&segments[from..line]);
            from = line;
        }
    }
    parts.push(&segments[from..]);
    parts
}

/// The most a part of a meeting takes in its request, in bytes, for its answer to fit in what an engine may write
/// (D276): half of it holds every line of the part copied out, at three bytes a token — French is 3.1, a Chinese or
/// Japanese character three —, the other half its thinking and the rest. Qwen3-4B copied 18 kB of a 37-min meeting into
/// its actions, line after line, until it was cut (2026-12-26). The number is the answer's, no model's.
const PART: usize = provider::SHAPED_ANSWER / 2 * 3;

/// A part as those that each hold [`PART`] of text at most, in order, or one line longer than that.
pub fn divided(part: &[Segment]) -> Vec<&[Segment]> {
    divided_by(part, PART)
}

fn divided_by(part: &[Segment], most: usize) -> Vec<&[Segment]> {
    let (mut parts, mut from, mut held) = (Vec::new(), 0, 0);
    for (n, line) in part.iter().enumerate() {
        let long = in_request(line);
        if n > from && held + long > most {
            parts.push(&part[from..n]);
            (from, held) = (n, 0);
        }
        held += long;
    }
    parts.push(&part[from..]);
    parts
}

/// The smaller parts to ask of one whose answer was cut (D276): of [`PART`], else of its half, else of its quarter,
/// where a copy fits in each section. None from there, one line alone or a structure not joined: it is asked once more.
pub fn smaller<'a>(part: &'a [Segment], structure: Option<&Structure>) -> Option<Vec<&'a [Segment]>> {
    let held: usize = part.iter().map(in_request).sum();
    let most = [PART, PART / 2, PART / 4].into_iter().find(|most| held > *most)?;
    (joins(structure) && part.len() > 1).then(|| divided_by(part, most))
}

/// Whether a structure's sections are joined, part after part: v4's and `general`'s; another's have no one summary.
fn joins(structure: Option<&Structure>) -> bool {
    structure.is_none_or(|structure| structure.name == STRUCTURES[0].name)
}

/// What a line takes in a request, in bytes, its time and its speaker's side counted.
fn in_request(line: &Segment) -> usize {
    "[00:00] : \n".len() + line.speaker.len() + line.text.len()
}

/// The minutes of one half, accepted: each section's title as it is written, and its content.
#[derive(Debug)]
pub struct Half {
    sections: Vec<(String, String)>,
    /// How many times its answer held that were not written.
    pub removed: usize,
    /// The subject of each line of its actions; none where the answer lists none.
    subjects: Vec<String>,
}

/// A provider's answer to a half's request — or the reason it is not minutes.
pub fn half(answer: &str, segments: &[Segment], structure: Option<&Structure>) -> Result<Half, Refused> {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};

    let (_, body, removed) = judged(answer, segments, structure)?;
    let titles: Vec<_> = Parser::new(&body)
        .into_offset_iter()
        .filter(|(event, _)| {
            matches!(
                event,
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                })
            )
        })
        .map(|(_, range)| range)
        .collect();
    let ends = titles.iter().skip(1).map(|next| next.start).chain([body.len()]);
    let sections = titles
        .iter()
        .zip(ends)
        .map(|(title, end)| {
            let content = body[title.end..end].trim_matches('\n').trim_end();
            (body[title.clone()].trim_end().to_string(), content.to_string())
        })
        .collect();
    let subjects = match titled(without_thought(answer)) {
        Ok((_, said)) if said.get("actions").is_some() => tasks_of(&said).into_iter().map(|(subject, _)| subject).collect(),
        _ => Vec::new(),
    };
    Ok(Half {
        sections,
        removed,
        subjects,
    })
}

/// Two neighbours' minutes as one half, for the joining that follows: [`joined`], its subjects known.
pub fn half_of_two(
    first: &Half,
    second: &Half,
    answer: &str,
    segments: &[Segment],
    structure: Option<&Structure>,
) -> Result<Half, Refused> {
    let mut both = half(&joined(first, second, answer)?, segments, structure)?;
    both.subjects = by_subject(first, second).map_or(Vec::new(), |(_, subjects)| subjects);
    Ok(both)
}

/// The actions of two halves, those of one subject together, where it was first said, and each line's subject; a line
/// both say the same, once. None when
/// a half's lines are not one for each task: they are written one half after the other then.
fn by_subject(first: &Half, second: &Half) -> Option<(String, Vec<String>)> {
    let mut lines: Vec<(&String, &str)> = Vec::new();
    for half in [first, second] {
        let written: Vec<&str> = half.sections.get(ACTIONS)?.1.lines().collect();
        if written.is_empty() || written.len() != half.subjects.len() {
            return None;
        }
        lines.extend(half.subjects.iter().zip(written));
    }
    let mut order: Vec<&String> = Vec::new();
    for (subject, _) in &lines {
        if !order.contains(subject) {
            order.push(subject);
        }
    }
    let mut said = std::collections::HashSet::new();
    lines.retain(|line| said.insert(*line));
    lines.sort_by_key(|(subject, _)| order.iter().position(|one| one == subject));
    let written = lines.iter().map(|(_, line)| *line).collect::<Vec<_>>().join("\n");
    Some((written, lines.into_iter().map(|(subject, _)| subject.clone()).collect()))
}

/// Where the actions are, of the sections a long meeting is asked in: v4's and `general`'s.
const ACTIONS: usize = 1;

/// What a provider is asked for the one summary of a meeting's two halves (#1437): measured on Qwen3-8B, its words
/// are the trial's.
pub fn request_joined(first: &Half, second: &Half, language: Option<&str>) -> String {
    let (name, closing) = match language.map(said_in) {
        Some((name, _, closing)) => (name, format!("\n{closing}\n")),
        None => ("the language the meeting is held in".into(), String::new()),
    };
    format!(
        "Here are two summaries of one meeting: the first of its beginning, the second of what followed. Write the one \
         summary of the whole meeting, in {name}, for a person who was not there: what the meeting was for and what came \
         out of it, in a few sentences, in one paragraph. Never say that there were two summaries or two parts. Say once \
         what both say. Where the second changes what the first says, write what the second says. Write only what they \
         say: no name, no figure, no decision of your own.\n\
         Answer with one JSON object, nothing before or after it: its \"title\" names the meeting in a few words, at most \
         80 characters, never a date, without a slash; its \"summary\" is the paragraph.\n\n\
         First summary:\n{}\n\nSecond summary:\n{}\n{closing}",
        first.sections[0].1, second.sections[0].1
    )
}

/// The JSON schema of that summary, its keys in the order they are written ([`shape`]).
pub const JOINED: &str = r#"{"type":"object","properties":{"title":{"type":"string","minLength":1},"summary":{"type":"string","minLength":1}},"required":["title","summary"],"additionalProperties":false}"#;

/// The whole meeting's answer, for [`minutes_in`] to judge: the title and the summary of the answer to
/// [`request_joined`], then what both halves hold in each other section.
pub fn joined(first: &Half, second: &Half, answer: &str) -> Result<String, Refused> {
    let (title, said) = titled(without_thought(answer))?;
    let Some(summary) = said.get("summary").and_then(serde_json::Value::as_str) else {
        return no_minutes("its JSON holds no summary");
    };
    let mut written = format!("# {title}\n\n{}\n\n{summary}\n\n", first.sections[0].0);
    let actions = by_subject(first, second).map(|(actions, _)| actions);
    for (n, ((named, one), (_, two))) in first.sections.iter().zip(&second.sections).enumerate().skip(1) {
        let held = actions.clone().filter(|_| n == ACTIONS).unwrap_or_else(|| both(one, two));
        written.push_str(&format!("{named}\n\n{held}\n\n"));
    }
    Ok(written)
}

/// What two halves hold in one section, one after the other, nothing left out: the sentence that says a half has
/// nothing is the model's own, and nothing tells it from a decision. Said the same by both, once.
fn both(one: &str, two: &str) -> String {
    use pulldown_cmark::{Event, Parser, Tag};

    let listed = |text: &str| matches!(Parser::new(text).next(), Some(Event::Start(Tag::List(_))));
    match one == two {
        true => one.into(),
        false => format!("{one}{}{two}", if listed(one) && listed(two) { "\n" } else { "\n\n" }),
    }
}

/// What made the minutes, as their front matter says it.
pub struct Made<'a> {
    /// When: written to the second, with its offset.
    pub at: chrono::DateTime<chrono::FixedOffset>,
    /// The host that answered, or `local` — never a key, never a path.
    pub provider: &'a str,
    pub model: &'a str,
    pub context: Option<&'a str>,
    /// What the call cost, when the provider reported it (`reported`).
    pub cost: Option<Cost>,
    /// How long the making took, in seconds, from its start (`minutes/v4`, D97): written to the
    /// hundredth when it is a number at least zero, else not at all.
    pub made_in: Option<f64>,
    /// The transcript the times of the answer are checked against.
    pub segments: &'a [Segment],
}

/// A price as a provider reported it, its number's text untouched: made by [`reported`] alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cost {
    amount: String,
    currency: &'static str,
}

/// The one host whose cost is read, and the currency its documentation names: "a credit system
/// where the base currency is US dollars" (openrouter.ai/docs/faq, read 2026-11-01).
const PRICED: (&str, &str) = ("openrouter.ai", "USD");

/// The cost in the `usage` of an answer from `host`, as reported (`minutes/v3`, D51): `Err` says
/// why one that was there is not written, for the log. Never estimated.
pub fn reported(host: &str, usage: &serde_json::Value) -> Result<Option<Cost>, &'static str> {
    let cost = &usage["cost"];
    // The user's own key at the model's provider: what was charged here is not what the call cost.
    let upstream = &usage["cost_details"]["upstream_inference_cost"];
    let own_key = usage["is_byok"] == true || !(upstream.is_null() || upstream.as_f64() == Some(0.0));
    if cost.is_null() || host == "local" || own_key {
        return Ok(None);
    }
    if host != PRICED.0 {
        return Err("a provider whose currency no documentation read here names");
    }
    match cost
        .as_number()
        .filter(|number| number.as_f64().is_some_and(|amount| amount >= 0.0))
    {
        Some(number) => Ok(Some(Cost {
            amount: number.to_string(),
            currency: PRICED.1,
        })),
        None => Err("not a number at least zero"),
    }
}

/// Minutes this module accepted: the only thing [`write_minutes`] writes.
#[derive(Debug, PartialEq, Eq)]
pub struct Minutes(String, usize);

impl Minutes {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// How many times the answer held that were not written.
    pub fn removed(&self) -> usize {
        self.1
    }
}

/// Why an answer is not three sections of second level and nothing else — `None` when it is.
/// Read by a CommonMark reader, as whoever opens the file will read it: a title is a title
/// however it is written, and wherever it hides.
fn not_minutes(body: &str, sections: usize) -> Option<String> {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

    // Letters to Unicode, and nothing to a reader: the fillers a text is padded with.
    let shows = |c: char| c.is_alphanumeric() && !matches!(c, '\u{3164}' | '\u{115f}' | '\u{1160}' | '\u{ffa0}');
    let says = |text: &str| text.chars().any(shows);
    let mut opened = false;
    let (mut inside, mut title, mut sub_title) = (0, None, false);
    let mut said: Vec<bool> = Vec::new();
    for event in Parser::new(body) {
        // Whatever comes before the first section — a sentence, a sub-title, a list, a
        // picture, a mark — is not minutes; what has a reason of its own keeps it.
        let opens = matches!(
            event,
            Event::Start(
                Tag::Heading {
                    level: HeadingLevel::H1 | HeadingLevel::H2,
                    ..
                } | Tag::CodeBlock(_)
                    | Tag::HtmlBlock
            ) | Event::Html(_)
        );
        if !std::mem::replace(&mut opened, true) && !opens {
            return Some("it does not open on its first section".into());
        }
        match event {
            Event::Start(Tag::BlockQuote(_) | Tag::List(_) | Tag::Item) => inside += 1,
            Event::End(TagEnd::BlockQuote(_) | TagEnd::List(_) | TagEnd::Item) => inside -= 1,
            Event::Start(Tag::CodeBlock(_)) => return Some("it holds a block of code".into()),
            Event::Start(Tag::HtmlBlock) | Event::Html(_) | Event::InlineHtml(_) => return Some("it holds HTML".into()),
            Event::Start(Tag::Heading { .. }) if inside > 0 => return Some("it holds a title inside a quotation or a list".into()),
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1, ..
            }) => return Some("it holds a title above its sections".into()),
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2, ..
            }) => {
                said.push(false);
                title = Some(false);
            }
            Event::Start(Tag::Heading { .. }) => sub_title = true,
            Event::End(TagEnd::Heading(_)) => {
                if title.take() == Some(false) {
                    return Some("a section has no title".into());
                }
                sub_title = false;
            }
            Event::Text(text) | Event::Code(text) if says(&text) => match (&mut title, said.last_mut()) {
                (Some(named), _) => *named = true,
                (None, _) if sub_title => {}
                (None, Some(section)) => *section = true,
                (None, None) => return Some("it does not open on its first section".into()),
            },
            _ => {}
        }
    }
    if said.len() != sections {
        return Some(match sections {
            3 => format!("{} section(s) of second level where three are expected", said.len()),
            _ => format!("{} section(s) of second level where {sections} are expected", said.len()),
        });
    }
    said.contains(&false).then(|| "a section is empty".into())
}

/// The JSON schema of the minutes asked for (D141, #1221): the meeting's title, then one object per
/// section of the structure — v4's three without one, `general`'s —, its title and its content, each
/// required, nothing else. Plain enough for llama.cpp's grammar, which skips what it cannot hold:
/// no `$ref`, no `pattern`. Written as text, in that order: the engine writes the keys in the order
/// it reads them (llama.cpp's `common/json-schema-to-grammar.cpp`, `_build_object_rule`, read
/// 2026-12-04), and serde_json's map sorts them — the minutes' title came last (S5 at 040f6abc).
pub fn shape(structure: Option<&Structure>) -> String {
    let structure = structure.unwrap_or(&STRUCTURES[0]);
    let text = r#"{"type":"string","minLength":1}"#;
    let section = format!(
        r#"{{"type":"object","properties":{{"title":{text},"content":{text}}},"required":["title","content"],"additionalProperties":false}}"#
    );
    let ids: Vec<String> = structure
        .sections
        .iter()
        .map(|section| serde_json::Value::from(section.id).to_string())
        .collect();
    let properties: String = ids.iter().map(|id| format!(",{id}:{section}")).collect();
    let required: String = ids.iter().map(|id| format!(",{id}")).collect();
    format!(
        r#"{{"type":"object","properties":{{"title":{text}{properties}}},"required":["title"{required}],"additionalProperties":false}}"#
    )
}

/// The same for a part of a long meeting (D276): its actions a list of tasks, what each holds under a key of its own, for
/// the program to write the line and for [`joined`] to put those of one subject together, whichever part they come from.
pub fn shape_of_part(structure: Option<&Structure>) -> String {
    let text = r#"{"type":"string","minLength":1}"#;
    let content = format!(r#""content":{text}}},"required":["title","content"]"#);
    let maybe = r#"{"type":"string"}"#;
    let listed = format!(
        r#""tasks":{{"type":"array","minItems":1,"items":{{"type":"object","properties":{{"about":{text},"task":{text},"who":{maybe},"when":{maybe},"time":{maybe}}},"required":["about","task","who","when","time"],"additionalProperties":false}}}}}},"required":["title","tasks"]"#
    );
    let whole = shape(structure);
    let at = whole.find(r#""actions":{"#).expect("the parts' structure has actions");
    let (before, actions) = whole.split_at(at);
    format!("{before}{}", actions.replacen(&content, &listed, 1))
}

fn no_minutes<T>(why: impl std::fmt::Display) -> Result<T, Refused> {
    refused("answer.not_minutes", format!("the provider's answer is not minutes: {why}"))
}

/// An answer without the thought left before it.
fn without_thought(answer: &str) -> &str {
    let trimmed = answer.trim_start().trim_start_matches('\u{feff}');
    match trimmed.strip_prefix("<think>").and_then(|rest| rest.split_once("</think>")) {
        Some((_, after)) => after.trim_start(),
        None => answer,
    }
}

/// A JSON answer and its title.
fn titled(answer: &str) -> Result<(String, serde_json::Map<String, serde_json::Value>), Refused> {
    let Ok(serde_json::Value::Object(said)) = serde_json::from_str::<serde_json::Value>(answer.trim()) else {
        return no_minutes("its JSON does not read as an object");
    };
    match said.get("title").and_then(serde_json::Value::as_str) {
        Some(title) => Ok((title.to_string(), said)),
        None => no_minutes("its JSON holds no title"),
    }
}

/// The answer as the minutes' Markdown: a thought left before it set aside; JSON in `shape`'s form
/// written as its title and its sections, in the structure's order, judged then as any answer; any
/// other text as it came, an engine that ignored the schema. JSON of another form is not minutes.
fn in_sections<'a>(answer: &'a str, structure: Option<&Structure>) -> Result<std::borrow::Cow<'a, str>, Refused> {
    let answer = without_thought(answer);
    if !answer.trim_start().starts_with(['{', '[']) {
        return Ok(answer.into());
    }
    let (title, said) = titled(answer)?;
    let mut written = format!("# {title}\n\n");
    for section in structure.unwrap_or(&STRUCTURES[0]).sections {
        let part = &said.get(section.id);
        let listed = part.and_then(|part| part["tasks"].as_array()).map(|_| {
            let tasks = tasks_of(&said);
            tasks.iter().map(|(_, task)| format!("- {task}")).collect::<Vec<_>>().join("\n")
        });
        let content = part.and_then(|part| part["content"].as_str());
        let (Some(named), Some(content)) = (part.and_then(|part| part["title"].as_str()), listed.as_deref().or(content)) else {
            return no_minutes(format!("its JSON holds no section {}", section.id));
        };
        written.push_str(&format!("## {named}\n\n{content}\n\n"));
    }
    Ok(written.into())
}

/// The tasks a part's answer lists ([`shape_of_part`]), in order: what each is about, and its line. All a task holds is
/// written, whichever key a model put it under: Qwen3-4B put the person where the subject goes (2026-12-26).
fn tasks_of(said: &serde_json::Map<String, serde_json::Value>) -> Vec<(String, String)> {
    let listed = said["actions"]["tasks"].as_array().into_iter().flatten();
    listed
        .filter_map(|task| Some((held(task, "about").to_lowercase(), line_of(task)?)))
        .collect()
}

/// What a task holds under a key, on one line, without the bullet it may come with; nothing when it says nothing.
fn held(task: &serde_json::Value, key: &str) -> String {
    let words = task[key].as_str().unwrap_or_default().split_whitespace();
    let text = words.collect::<Vec<_>>().join(" ");
    match text.contains(char::is_alphanumeric) {
        true => text.trim_start_matches(['-', '*', '+']).trim_start().into(),
        false => String::new(),
    }
}

/// A task's line: what is to be done — who does it — by when [mm:ss]. What it is about opens the line where the rest does
/// not say it; who and by when are written even where the task says the same words, which may mean another thing there.
fn line_of(task: &serde_json::Value) -> Option<String> {
    let [about, what, who, when, time] = ["about", "task", "who", "when", "time"].map(|key| held(task, key));
    let (what, its_own) = time_apart(&what);
    let bare = time.trim_matches(['[', ']', '(', ')', '.', ' ']);
    let timed = !times_in(bare).is_empty();
    // Words in the time's place are no time: they are said with the rest.
    let words = if timed { "" } else { time.as_str() };
    let time = if timed { Some(bare) } else { its_own };
    let mut line = [what, &who, &when, words]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" — ");
    if !about.is_empty() && !says(&line, &about) {
        line = if line.is_empty() { about } else { format!("{about} — {line}") };
    }
    if line.is_empty() {
        return None;
    }
    Some(time.map_or(line.clone(), |time| format!("{line} [{time}]")))
}

/// Whether a line says these words, whole, whatever the case.
fn says(line: &str, words: &str) -> bool {
    let (line, words) = (line.to_lowercase(), words.to_lowercase());
    let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    line.match_indices(&words)
        .any(|(at, _)| !inside(line[..at].chars().next_back()) && !inside(line[at + words.len()..].chars().next()))
}

/// A task without the one time it may end on, in square brackets or round ones, and that time.
fn time_apart(task: &str) -> (&str, Option<&str>) {
    let text = task.strip_suffix('.').unwrap_or(task);
    [('[', ']'), ('(', ')')]
        .into_iter()
        .find_map(|(open, close)| {
            let (before, time) = text.strip_suffix(close)?.rsplit_once(open)?;
            seconds(time).map(|_| (before.trim_end(), Some(time)))
        })
        .unwrap_or((task, None))
}

/// An answer without the one title of first level it opens on (#353, D48): never judged as a
/// section; said apart, the meeting's name when `minutes/v3` lets it be one. Any other title
/// stays, and is judged.
fn without_title(body: &str) -> (Option<String>, &str) {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag};

    match Parser::new(body).into_offset_iter().next() {
        Some((
            Event::Start(Tag::Heading {
                level: HeadingLevel::H1, ..
            }),
            range,
        )) if body[range.clone()].chars().any(char::is_alphanumeric) => (title(&body[range.clone()]), body[range.end..].trim_start()),
        _ => (None, body),
    }
}

/// The most a title holds, in characters (`minutes/v3`).
const TITLE_MOST: usize = 80;

/// The words of a title of first level, its marks left out, when `minutes/v3` lets them name a
/// meeting: on one line, at most 80 characters, no path. Otherwise none: the minutes are written
/// without it, never refused for it. A key is the program's to refuse, in the whole answer.
fn title(written: &str) -> Option<String> {
    use pulldown_cmark::{Event, Parser};

    let mut words = String::new();
    for event in Parser::new(written) {
        match event {
            Event::Text(text) | Event::Code(text) | Event::Html(text) | Event::InlineHtml(text) => words.push_str(&text),
            Event::SoftBreak | Event::HardBreak => return None,
            _ => {}
        }
    }
    let words = words.trim();
    // Whether words name a path no rule can tell: a slash of any kind leaves the date to name it,
    // « Q3/Q4 » too — a meeting loses a name, never shows a path (`minutes/v3`).
    let path = words.contains(['/', '\\']);
    let one_line = !words.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'));
    let says = words
        .chars()
        .any(|c| c.is_alphanumeric() && !matches!(c, '\u{3164}' | '\u{115f}' | '\u{1160}' | '\u{ffa0}'));
    (one_line && !path && says && words.chars().count() <= TITLE_MOST).then(|| words.to_string())
}

/// The seconds of a time as `minutes/v3` writes one: minutes in two digits or more, seconds from
/// 00 to 59. Anything else, or a time no number can hold, is text.
fn seconds(time: &str) -> Option<u64> {
    let (minutes, seconds) = time.split_once(':')?;
    let digits = |text: &str| text.bytes().all(|b| b.is_ascii_digit());
    if minutes.len() < 2 || seconds.len() != 2 || !digits(minutes) || !digits(seconds) {
        return None;
    }
    let seconds: u64 = seconds.parse().ok().filter(|seconds| *seconds < 60)?;
    minutes.parse::<u64>().ok()?.checked_mul(60)?.checked_add(seconds)
}

/// The times these square brackets hold: `[12:31]`, or a list of them — `[12:31, 14:02]`,
/// `[12:31 et 14:02]`, one word at most between two. Any other words make them text.
fn times_in(inside: &str) -> Vec<u64> {
    if let Some(time) = seconds(inside) {
        return vec![time];
    }
    let read: Vec<Option<u64>> = inside
        .split(|c: char| !c.is_alphanumeric() && c != ':')
        .filter(|word| !word.is_empty())
        .map(seconds)
        .collect();
    let list = read.first().is_some_and(Option::is_some)
        && read.last().is_some_and(Option::is_some)
        && read.len() > 1
        && read.windows(2).all(|pair| pair[0].is_some() || pair[1].is_some());
    if list { read.into_iter().flatten().collect() } else { Vec::new() }
}

/// Where the tail of an item opens, and its times: at the end of the text, past its spaces and one
/// full stop, square brackets holding times, one group or several separated by spaces, `,` or `;`.
fn tail(text: &str) -> Option<(usize, Vec<u64>)> {
    let trimmed = text.trim_end();
    let mut left = trimmed.strip_suffix('.').unwrap_or(trimmed);
    let (mut first, mut times) = (None, Vec::new());
    while let Some(open) = left.strip_suffix(']').and_then(|inner| inner.rfind('[')) {
        let found = times_in(&left[open + 1..left.len() - 1]);
        if found.is_empty() {
            break;
        }
        times.extend(found);
        first = Some(open);
        left = left[..open].trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';'));
    }
    first.map(|first| (first, times))
}

/// Whether square brackets somewhere in `text` hold a time.
fn holds_a_time(text: &str) -> bool {
    text.match_indices('[').any(|(open, _)| {
        text[open + 1..]
            .split_once(']')
            .is_some_and(|(inside, _)| !times_in(inside).is_empty())
    })
}

/// What `minutes/v3` lets an item of Actions or Key points write of its tail: its one time, when it
/// lies in a segment and the item holds no other; otherwise nothing, the line kept. Nothing before
/// the tail ever changes, and an item without one is left as it is: anything else in square
/// brackets is its text. `text` is the item's last text of its own, `earlier` whether what it said
/// before held a time: the answer is where the end to replace starts, with what, and how many times
/// went.
fn item_end(text: &str, earlier: bool, segments: &[Segment]) -> Option<(usize, String, usize)> {
    let (first, times) = tail(text)?;
    let before = &text[..first];
    if let [time] = times[..]
        && !earlier
        && !holds_a_time(before)
        && segments
            .iter()
            .any(|segment| segment.start as u64 <= time && time <= segment.end as u64)
    {
        let trimmed = text.trim_end();
        let bracket = trimmed.strip_suffix('.').unwrap_or(trimmed);
        // Alone on its line, after a sub-list, it stays where it is: joined up, it would be the sub-list's.
        if before.trim().is_empty() {
            return Some((first, bracket[first..].to_string(), 0));
        }
        return Some((before.trim_end().len(), format!(" {}", &bracket[first..]), 0));
    }
    let kept = before.trim_end();
    let kept = kept.strip_suffix([',', ';']).unwrap_or(kept).trim_end();
    Some((kept.len(), String::new(), times.len()))
}

/// The body with only the times `minutes/v3` lets it write, and how many went. Read by the
/// CommonMark reader: only the items under the `first` title and those after it hold one, each its
/// own — v4's second and third, every section of a structure's (`minutes/v5`).
fn with_times_checked(body: &str, segments: &[Segment], first: usize) -> (String, usize) {
    use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};

    let (mut section, mut open, mut edits, mut removed) = (0, Vec::<(usize, Vec<std::ops::Range<usize>>)>::new(), Vec::new(), 0);
    for (event, range) in Parser::new(body).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading {
                level: HeadingLevel::H2, ..
            }) => section += 1,
            Event::Start(Tag::Item) => open.push((range.start, Vec::new())),
            // An item's own text is all of it but the lists inside it, as the minutes' reader has it.
            Event::Start(Tag::List(_)) => {
                if let Some((_, lists)) = open.last_mut() {
                    lists.push(range);
                }
            }
            Event::End(TagEnd::Item) => {
                let Some((start, lists)) = open.pop() else { continue };
                let mut own = Vec::new();
                let mut from = start;
                for list in lists {
                    own.push(from..list.start);
                    from = list.end;
                }
                own.push(from..range.end);
                let Some(last) = own.iter().rposition(|text| !body[text.clone()].trim().is_empty()) else {
                    continue;
                };
                let earlier = own[..last].iter().any(|text| holds_a_time(&body[text.clone()]));
                let text = &body[own[last].clone()];
                if section >= first
                    && let Some((from, written, went)) = item_end(text, earlier, segments)
                {
                    // To the end of its text, and the spaces that follow on its line.
                    let start = own[last].start;
                    let end = start + text.trim_end().len();
                    let spaces = body[end..].trim_start_matches(|c: char| c.is_whitespace() && c != '\n');
                    removed += went;
                    edits.push((start + from..body.len() - spaces.len(), written));
                }
            }
            _ => {}
        }
    }
    edits.sort_by_key(|(range, _): &(std::ops::Range<usize>, String)| std::cmp::Reverse(range.start));
    let mut checked = body.to_string();
    for (range, written) in edits {
        checked.replace_range(range, &written);
    }
    (checked, removed)
}

/// A text as one YAML string: quoted, on one line, with every character a YAML reader
/// refuses or reads otherwise written as its escape.
fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{fffe}' | '\u{ffff}') => {
                out.push_str(&format!("\\u{:04X}", c as u32))
            }
            c => out.push(c),
        }
    }
    out + "\""
}

/// An answer that is minutes: its title, its sections as they are written, and how many times went.
fn judged(answer: &str, segments: &[Segment], structure: Option<&Structure>) -> Result<(Option<String>, String, usize), Refused> {
    // One way to end a line, before anything reads it: readers do not agree on a lone
    // carriage return, and the file is written with the line ends it was judged with.
    let answer = in_sections(answer, structure)?;
    let unified = answer.replace("\r\n", "\n").replace('\r', "\n");
    let (title, body) = without_title(unified.trim().trim_start_matches('\u{feff}').trim());
    // Judged as it will be written: a section that held only a time it may not keep is empty.
    // v4's times are its second and third sections'; in a structure, every section's (`minutes/v5`).
    let (body, removed) = with_times_checked(body, segments, if structure.is_some() { 1 } else { 2 });
    if let Some(why) = not_minutes(&body, structure.map_or(3, |structure| structure.sections.len())) {
        return no_minutes(why);
    }
    Ok((title, body, removed))
}

/// The minutes file for a provider's answer, `minutes/v4` — or the reason the answer is not minutes.
pub fn minutes(answer: &str, made: &Made) -> Result<Minutes, Refused> {
    minutes_in(answer, made, None)
}

/// The minutes file for a provider's answer — `minutes/v5` in a structure, `minutes/v4` without
/// one — or the reason the answer is not minutes.
pub fn minutes_in(answer: &str, made: &Made, structure: Option<&Structure>) -> Result<Minutes, Refused> {
    let (title, body, removed) = judged(answer, made.segments, structure)?;
    let context = made
        .context
        .map(str::trim)
        .filter(|context| !context.is_empty())
        .map_or("null".into(), quoted);
    let named = title.map_or(String::new(), |title| format!("title: {}\n", quoted(&title)));
    let priced = made.cost.as_ref().map_or(String::new(), |cost| {
        format!("cost: {}\ncurrency: {}\n", cost.amount, cost.currency)
    });
    let took = made
        .made_in
        .filter(|seconds| seconds.is_finite() && *seconds >= 0.0)
        .map_or(String::new(), |seconds| {
            format!("made_in: {:?}\n", (seconds * 100.0).round() / 100.0)
        });
    // The structure, its sections in their order, each its id and its line, and where the actions are.
    let structured = structure.map_or(String::new(), |structure| {
        let sections: Vec<_> = structure
            .sections
            .iter()
            .map(|section| serde_json::json!({ "id": section.id, "about": section.about }))
            .collect();
        let actions = structure.actions.map_or(String::new(), |actions| format!("actions: {actions}\n"));
        format!(
            "structure: {}\nsections: {}\n{actions}",
            structure.name,
            serde_json::Value::Array(sections)
        )
    });
    let contract = if structure.is_some() { MINUTES_IN_A_STRUCTURE } else { MINUTES };
    Ok(Minutes(
        format!(
            "---\ncontract: {contract}\nmade: {}\nprovider: {}\nmodel: {}\ncontext: {context}\n{named}{priced}{took}{structured}---\n\n{body}\n",
            made.at.to_rfc3339_opts(chrono::SecondsFormat::Secs, false),
            quoted(made.provider),
            quoted(made.model),
        ),
        removed,
    ))
}

/// Puts the minutes in the session's folder: under their name only once they are whole. The
/// minutes that were there are replaced; a failure before the last step leaves them as they were.
pub fn write_minutes(folder: &Path, minutes: &Minutes) -> io::Result<()> {
    use std::io::Write;
    let draft = folder.join("minutes.md.part");
    // What sits at the draft's name — one left by a crash, or a link — goes first: the draft is
    // made new, never written through a link into another file.
    match fs::remove_file(&draft) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    // Whatever fails, the draft goes: written in part or not renamed, it is no minutes.
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&draft)
        .and_then(|mut file| file.write_all(minutes.as_str().as_bytes()))
        .and_then(|()| fs::rename(&draft, folder.join("minutes.md")))
        .inspect_err(|_| {
            let _ = fs::remove_file(&draft);
        })
}
