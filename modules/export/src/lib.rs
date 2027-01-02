//! export: a meeting's folder read into one model, then written as a file (D108).
//!
//! It reads three contracts and nothing else: `session-audio` for when the meeting started,
//! `minutes` v1 to v4 — and v5's named sections as they come — for the summary, `transcript/v1`
//! for what was said. The words a file shows that no contract carries come from the caller.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

mod ics;
mod pdf;
pub use ics::{Dated, ics};
pub use pdf::{Data, Face, chosen, pdf};
pub use typst::text::FontInfo;

/// What the caller asks to be written.
#[derive(Clone, Copy, Debug)]
pub struct Include {
    pub summary: bool,
    pub transcript: bool,
    pub speakers: bool,
    pub times: bool,
}

impl Include {
    pub fn all() -> Self {
        Include {
            summary: true,
            transcript: true,
            speakers: true,
            times: true,
        }
    }
}

/// The words a file shows that no contract carries: the shell's, in the user's language.
#[derive(Clone, Debug)]
pub struct Labels {
    pub transcript: String,
    pub me: String,
    pub others: String,
    pub time: String,
    pub speaker: String,
    pub text: String,
}

/// A section of the summary: its title as the model wrote it, its body as Markdown.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub body: String,
}

/// Who spoke a segment: the track it was heard on (`transcript/v1`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Speaker {
    Me,
    Others,
}

/// A stretch of speech, its start and its end in seconds from the session's start.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub start: f64,
    pub end: Option<f64>,
    pub speaker: Speaker,
    pub text: String,
}

/// A meeting, as every format writes it.
#[derive(Clone, Debug, Default)]
pub struct Meeting {
    /// The summary's `title`, when it holds one within `minutes`' bounds.
    pub title: Option<String>,
    /// `started`, as the session wrote it.
    pub started: Option<String>,
    /// The transcript's `duration`, in seconds.
    pub duration: Option<f64>,
    pub transcript_model: Option<String>,
    pub summary_model: Option<String>,
    /// The summary's sections, in their order: read by their place, whatever their number.
    pub sections: Vec<Section>,
    /// The segments in the meeting's order.
    pub segments: Vec<Segment>,
}

impl Meeting {
    /// Reads a meeting's folder; a file absent is a part absent, never an error.
    pub fn read(folder: &Path) -> io::Result<Self> {
        let mut meeting = Meeting::default();
        if let Some(session) = optional(&folder.join("session.json"))? {
            let session: Value = serde_json::from_str(&session).map_err(|error| named(&folder.join("session.json"), error))?;
            meeting.started = session["started"].as_str().map(str::to_string);
        }
        if let Some(minutes) = optional(&folder.join("minutes.md"))? {
            read_minutes(&minutes, &mut meeting);
        }
        if let Some(transcript) = optional(&folder.join("transcript.jsonl"))? {
            read_transcript(&transcript, &mut meeting);
        }
        Ok(meeting)
    }
}

fn optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(named(path, error)),
    }
}

/// Why a file of the meeting was not read, under the file's name alone: its path says whose computer it is.
fn named(path: &Path, error: impl std::fmt::Display) -> io::Error {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    io::Error::other(format!("{name}: {error}"))
}

/// `minutes`: a front matter of `key: value` lines, a value in double quotes read as JSON;
/// then sections of second level, found by their place.
fn read_minutes(text: &str, meeting: &mut Meeting) {
    let mut lines = text.lines();
    if lines.next() == Some("---") {
        for line in lines.by_ref().take_while(|line| *line != "---") {
            let Some((key, value)) = line.split_once(':') else { continue };
            let value = value.trim();
            let value = if value.starts_with('"') {
                serde_json::from_str::<String>(value).ok()
            } else {
                Some(value.to_string())
            };
            let value = value.filter(|value| !value.is_empty() && value != "null");
            match key {
                "model" => meeting.summary_model = value,
                "title" => meeting.title = value.filter(|title| a_title(title)),
                _ => {}
            }
        }
    } else {
        lines = text.lines();
    }
    for line in lines {
        if let Some(title) = line.strip_prefix("## ") {
            meeting.sections.push(Section {
                title: title.trim().to_string(),
                body: String::new(),
            });
        } else if let Some(section) = meeting.sections.last_mut() {
            section.body.push_str(line);
            section.body.push('\n');
        }
    }
    for section in &mut meeting.sections {
        section.body = section.body.trim().to_string();
    }
}

/// `minutes`' bounds for a title: one line, not blank, no control character, 80 characters at most.
fn a_title(title: &str) -> bool {
    !title.trim().is_empty() && !title.chars().any(char::is_control) && title.chars().count() <= 80
}

/// `transcript/v1`: its header's model, its segments sorted by `start`, its `complete` duration.
fn read_transcript(text: &str, meeting: &mut Meeting) {
    for line in text.lines() {
        let Ok(line) = serde_json::from_str::<Value>(line) else { continue };
        match line["type"].as_str() {
            Some("header") => meeting.transcript_model = line["model"].as_str().map(str::to_string),
            Some("segment") => {
                let speaker = if line["speaker"] == "me" { Speaker::Me } else { Speaker::Others };
                if let (Some(start), Some(text)) = (line["start"].as_f64(), line["text"].as_str()) {
                    meeting.segments.push(Segment {
                        start,
                        end: line["end"].as_f64(),
                        speaker,
                        text: text.to_string(),
                    });
                }
            }
            Some("complete") => meeting.duration = line["duration"].as_f64(),
            _ => {}
        }
    }
    meeting.segments.sort_by(|a, b| a.start.total_cmp(&b.start));
}

/// The meeting as Markdown: CommonMark, a YAML front matter — title, date, duration, models —, the
/// summary's sections, then the transcript as a GFM table.
pub fn markdown(meeting: &Meeting, include: Include, labels: &Labels) -> String {
    let mut out = String::from("---\n");
    // Each value written as JSON: a JSON string, number or object is YAML too.
    if let Some(title) = &meeting.title {
        out += &format!("title: {}\n", Value::from(title.as_str()));
    }
    if let Some(started) = &meeting.started {
        out += &format!("date: {}\n", Value::from(started.as_str()));
    }
    if let Some(duration) = meeting.duration {
        out += &format!("duration: {}\n", Value::from(duration));
    }
    let mut models = serde_json::Map::new();
    if let Some(model) = &meeting.transcript_model {
        models.insert("transcript".into(), model.as_str().into());
    }
    if let Some(model) = &meeting.summary_model {
        models.insert("summary".into(), model.as_str().into());
    }
    if !models.is_empty() {
        out += &format!("models: {}\n", Value::Object(models));
    }
    out += "---\n";
    if let Some(title) = &meeting.title {
        out += &format!("\n# {}\n", escaped(title));
    }
    if include.summary {
        for section in &meeting.sections {
            out += &format!("\n## {}\n\n{}\n", section.title, section.body);
        }
    }
    if include.transcript && !meeting.segments.is_empty() {
        out += &format!("\n## {}\n\n", escaped(&labels.transcript));
        let mut head = vec![];
        if include.times {
            head.push(labels.time.as_str());
        }
        if include.speakers {
            head.push(labels.speaker.as_str());
        }
        head.push(labels.text.as_str());
        out += &row(head.iter().map(|cell| escaped(cell)));
        out += &row(head.iter().map(|_| "---".to_string()));
        for segment in &meeting.segments {
            let mut cells = vec![];
            if include.times {
                cells.push(time(segment.start));
            }
            if include.speakers {
                cells.push(escaped(match segment.speaker {
                    Speaker::Me => &labels.me,
                    Speaker::Others => &labels.others,
                }));
            }
            cells.push(escaped(&segment.text));
            out += &row(cells.into_iter());
        }
    }
    out
}

fn row(cells: impl Iterator<Item = String>) -> String {
    format!("| {} |\n", cells.collect::<Vec<_>>().join(" | "))
}

/// A time as the meeting's page says it: `mm:ss`, and `hh:mm:ss` once past an hour (R9).
fn time(seconds: f64) -> String {
    let whole = seconds.max(0.0) as u64;
    let (hours, minutes, seconds) = (whole / 3600, whole / 60 % 60, whole % 60);
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

/// Text said as it is, and left to edit: only what CommonMark and GFM could read as markup inside a
/// line — emphasis, code, a link, HTML, an entity, a strikethrough, a cell's end — is escaped.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '&' | '~') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The meeting as an HTML page: `lang` set, `name` its title when the summary gives none, real
/// headings, the summary's Markdown rendered, the transcript a table its columns headed. Written well
/// formed — every element closed, every attribute quoted —, so that an XML reader reads it too.
pub fn html(meeting: &Meeting, include: Include, labels: &Labels, lang: &str, name: &str) -> String {
    let title = text(meeting.title.as_deref().unwrap_or(name));
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"{}\">\n<head>\n<meta charset=\"utf-8\" />\n<title>{title}</title>\n</head>\n<body>\n<h1>{title}</h1>\n",
        text(lang)
    );
    if include.summary {
        for section in &meeting.sections {
            out += &format!("<h2>{}</h2>\n", text(&section.title));
            use pulldown_cmark::{Event, HeadingLevel, Tag, TagEnd};
            // A model's raw HTML is said as text, never run; its links and images are said as their
            // words, never followed nor fetched — as the shell says them; its headings come under
            // the section's own h2, so that the page keeps its outline.
            let events = pulldown_cmark::Parser::new(&section.body).filter_map(|event| match event {
                Event::Html(raw) | Event::InlineHtml(raw) => Some(Event::Text(raw)),
                Event::Start(Tag::Link { .. } | Tag::Image { .. }) | Event::End(TagEnd::Link | TagEnd::Image) => None,
                Event::Start(Tag::Heading { level, id, classes, attrs }) => Some(Event::Start(Tag::Heading {
                    level: level.max(HeadingLevel::H3),
                    id,
                    classes,
                    attrs,
                })),
                Event::End(TagEnd::Heading(level)) => Some(Event::End(TagEnd::Heading(level.max(HeadingLevel::H3)))),
                event => Some(event),
            });
            pulldown_cmark::html::push_html(&mut out, events);
        }
    }
    if include.transcript && !meeting.segments.is_empty() {
        out += &format!("<h2>{}</h2>\n<table>\n<thead>\n<tr>", text(&labels.transcript));
        let mut head = vec![];
        if include.times {
            head.push(&labels.time);
        }
        if include.speakers {
            head.push(&labels.speaker);
        }
        head.push(&labels.text);
        for column in head {
            out += &format!("<th scope=\"col\">{}</th>", text(column));
        }
        out += "</tr>\n</thead>\n<tbody>\n";
        for segment in &meeting.segments {
            out += "<tr>";
            if include.times {
                out += &format!("<td>{}</td>", time(segment.start));
            }
            if include.speakers {
                let who = match segment.speaker {
                    Speaker::Me => &labels.me,
                    Speaker::Others => &labels.others,
                };
                out += &format!("<td>{}</td>", text(who));
            }
            out += &format!("<td>{}</td></tr>\n", text(&segment.text));
        }
        out += "</tbody>\n</table>\n";
    }
    out += "</body>\n</html>\n";
    out
}

/// Text in HTML, as said: the five characters that could be markup written as entities.
fn text(said: &str) -> String {
    said.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The meeting as a Word document: Word's heading styles — « heading 1 » the meeting, « heading 2 » each
/// section and the transcript, « heading 3 » a model's own headings —, the summary's Markdown as
/// paragraphs and runs, the transcript a table its head in bold. As in the page, a model's raw HTML,
/// links and images are said as their words. Its language is `lang`'s, in the defaults every run takes
/// (`w:lang`): a screen reader reads it with that voice. A list is Word's (`w:numPr`), announced as one.
pub fn docx(meeting: &Meeting, include: Include, labels: &Labels, name: &str, lang: &str) -> io::Result<Vec<u8>> {
    use docx_rs::{
        AbstractNumbering, Docx, Level, LevelJc, LevelText, NumberFormat, Numbering, Paragraph, Run, SpecialIndentType, Start, Style,
        StyleType, Table, TableCell, TableRow,
    };
    // Each heading style at its outline level: what Word's navigation pane and a document's outline read.
    let heading = |id: &str, name: &str, size: usize, level: usize| {
        Style::new(id, StyleType::Paragraph).name(name).bold().size(size).outline_lvl(level)
    };
    let mut doc = Docx::new()
        .add_style(heading("Heading1", "heading 1", 32, 0))
        .add_style(heading("Heading2", "heading 2", 26, 1))
        .add_style(heading("Heading3", "heading 3", 24, 2))
        .add_style(
            Style::new("ListBullet", StyleType::Paragraph)
                .name("List Bullet")
                .indent(Some(360), None, None, None),
        );
    // Word's two kinds of list, nine levels each: a bullet — « • », « ◦ », « ▪ » in turn, as Word's and
    // LibreOffice's default bullets show the depth —, then a decimal counted at each level.
    let list = |id: usize, format: &str, text: &dyn Fn(usize) -> String| {
        (0..9).fold(AbstractNumbering::new(id), |list, level| {
            list.add_level(
                Level::new(
                    level,
                    Start::new(1),
                    NumberFormat::new(format),
                    LevelText::new(text(level)),
                    LevelJc::new("left"),
                )
                .indent(Some(720 * (level as i32 + 1)), Some(SpecialIndentType::Hanging(360)), None, None),
            )
        })
    };
    doc = doc
        .add_abstract_numbering(list(BULLETS, "bullet", &|level| {
            ["\u{2022}", "\u{25e6}", "\u{25aa}"][level % 3].to_string()
        }))
        .add_abstract_numbering(list(DECIMALS, "decimal", &|level| format!("%{}.", level + 1)))
        .add_numbering(Numbering::new(BULLETS, BULLETS));
    let line = |style: &str, said: &str| Paragraph::new().style(style).add_run(Run::new().add_text(said));
    doc = doc.add_paragraph(line("Heading1", meeting.title.as_deref().unwrap_or(name)));
    if include.summary {
        let mut counted = vec![];
        for section in &meeting.sections {
            doc = doc.add_paragraph(line("Heading2", &section.title));
            for paragraph in paragraphs(&section.body, &mut counted) {
                doc = doc.add_paragraph(paragraph);
            }
        }
        for numbering in counted {
            doc = doc.add_numbering(numbering);
        }
    }
    if include.transcript && !meeting.segments.is_empty() {
        doc = doc.add_paragraph(line("Heading2", &labels.transcript));
        let cell = |said: &str, bold: bool| {
            let run = Run::new().add_text(said);
            TableCell::new().add_paragraph(Paragraph::new().add_run(if bold { run.bold() } else { run }))
        };
        let mut head = vec![];
        if include.times {
            head.push(cell(&labels.time, true));
        }
        if include.speakers {
            head.push(cell(&labels.speaker, true));
        }
        head.push(cell(&labels.text, true));
        let mut rows = vec![TableRow::new(head)];
        for segment in &meeting.segments {
            let mut cells = vec![];
            if include.times {
                cells.push(cell(&time(segment.start), false));
            }
            if include.speakers {
                cells.push(cell(
                    match segment.speaker {
                        Speaker::Me => &labels.me,
                        Speaker::Others => &labels.others,
                    },
                    false,
                ));
            }
            cells.push(cell(&segment.text, false));
            rows.push(TableRow::new(cells));
        }
        // A paragraph after the table, as Word always writes one: LibreOffice's text export of a body
        // that ends on a table runs without end (#1707).
        doc = doc.add_table(Table::new(rows)).add_paragraph(Paragraph::new());
    }
    let mut built = doc.build();
    // The transcript's head declared its table's header row (`w:tblHeader`): bold alone tells a screen
    // reader nothing. docx-rs 0.4.22 has no such mark, so it goes into the part it writes, on the one
    // table's first row.
    let document = String::from_utf8(built.document).map_err(io::Error::other)?;
    built.document = document
        .replacen("<w:tr><w:trPr />", "<w:tr><w:trPr><w:tblHeader /></w:trPr>", 1)
        .into_bytes();
    // Nor a language: it goes into the defaults' run, last of its properties as the schema orders them.
    let styles = String::from_utf8(built.styles).map_err(io::Error::other)?;
    let said = format!("<w:lang w:val=\"{}\" />", word_language(lang));
    let styles = match (styles.find("<w:rPrDefault><w:rPr />"), styles.find("</w:rPr></w:rPrDefault>")) {
        (Some(_), _) => styles.replacen("<w:rPrDefault><w:rPr />", &format!("<w:rPrDefault><w:rPr>{said}</w:rPr>"), 1),
        (None, Some(at)) => format!("{}{said}{}", &styles[..at], &styles[at..]),
        (None, None) => return Err(io::Error::other("docx-rs wrote no run defaults")),
    };
    built.styles = styles.into_bytes();
    let mut out = io::Cursor::new(vec![]);
    built.pack(&mut out).map_err(io::Error::other)?;
    Ok(out.into_inner())
}

/// Word's numbering of bullets, and of numbered lists: each numbered list its own count from where it
/// starts, numbered from `COUNTED` on.
const BULLETS: usize = 2;
const DECIMALS: usize = 3;
const COUNTED: usize = 3;

/// A language's tag as Word names it: a bare French or English with its main region, any other as given.
fn word_language(lang: &str) -> String {
    match lang {
        "fr" => "fr-FR".to_string(),
        "en" => "en-US".to_string(),
        other => other.to_string(),
    }
}

/// A section's Markdown as Word's paragraphs: a list item a « List Bullet » paragraph numbered as
/// Word's list — a bullet or a count, one level deeper when nested, each numbered list's count pushed
/// onto `counted` —, a heading a « heading 3 », bold and italics kept as runs; raw HTML, links and
/// images said as their words.
fn paragraphs(markdown: &str, counted: &mut Vec<docx_rs::Numbering>) -> Vec<docx_rs::Paragraph> {
    use docx_rs::{IndentLevel, LevelOverride, Numbering, NumberingId, Paragraph, Run};
    use pulldown_cmark::{Event, Tag, TagEnd};
    let (mut out, mut runs, mut style): (Vec<Paragraph>, Vec<Run>, Option<&str>) = (vec![], vec![], None);
    // The lists open, each its numbering's id; the item whose words are being read, its id and level.
    let (mut bold, mut italic, mut lists, mut item) = (0, 0, vec![], None::<(usize, usize)>);
    let flush = |out: &mut Vec<Paragraph>, runs: &mut Vec<Run>, style: Option<&str>, item: Option<(usize, usize)>| {
        if !runs.is_empty() {
            let mut paragraph = Paragraph::new();
            if let Some(style) = style {
                paragraph = paragraph.style(style);
            }
            if let Some((id, level)) = item {
                paragraph = paragraph.numbering(NumberingId::new(id), IndentLevel::new(level));
            }
            out.push(runs.drain(..).fold(paragraph, Paragraph::add_run));
        }
    };
    for event in pulldown_cmark::Parser::new(markdown) {
        match event {
            Event::Start(Tag::Heading { .. }) => style = Some("Heading3"),
            Event::Start(Tag::List(first)) => {
                // The item's own words, before the list nested in it.
                flush(&mut out, &mut runs, style, item.take());
                let id = match first {
                    Some(start) => {
                        let id = COUNTED + counted.len();
                        let level = lists.len();
                        counted.push(Numbering::new(id, DECIMALS).add_override(LevelOverride::new(level).start(start as usize)));
                        id
                    }
                    None => BULLETS,
                };
                lists.push(id);
            }
            Event::End(TagEnd::List(_)) => {
                lists.pop();
                item = None;
            }
            Event::Start(Tag::Item) => {
                flush(&mut out, &mut runs, style, item.take());
                style = Some("ListBullet");
                item = lists.last().map(|id| (*id, lists.len() - 1));
            }
            Event::Start(Tag::Strong) => bold += 1,
            Event::End(TagEnd::Strong) => bold -= 1,
            Event::Start(Tag::Emphasis) => italic += 1,
            Event::End(TagEnd::Emphasis) => italic -= 1,
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock) => {
                // A list item's first paragraph alone is counted: a second one goes on under it.
                flush(&mut out, &mut runs, style, item.take());
                if lists.is_empty() {
                    style = None;
                }
            }
            Event::Text(said) | Event::Code(said) | Event::Html(said) | Event::InlineHtml(said) => {
                let mut run = Run::new().add_text(said.as_ref());
                if bold > 0 {
                    run = run.bold();
                }
                if italic > 0 {
                    run = run.italic();
                }
                runs.push(run);
            }
            Event::SoftBreak | Event::HardBreak => runs.push(Run::new().add_text(" ")),
            _ => {}
        }
    }
    flush(&mut out, &mut runs, style, item);
    out
}

/// The transcript as SubRip subtitles: each segment numbered cues between its start and its end (`cues`),
/// its speaker in brackets before it — SDH's speaker identification. SubRip escapes nothing: the text is
/// written as said.
pub fn srt(meeting: &Meeting, include: Include, labels: &Labels) -> String {
    let mut out = String::new();
    for (number, cue) in cues(meeting, include, |segment| format!("[{}] ", speaker(segment, labels)))
        .into_iter()
        .enumerate()
    {
        out += &format!(
            "{}\n{} --> {}\n{}\n\n",
            number + 1,
            stamp(cue.start, ','),
            stamp(cue.end, ','),
            cue.lines.join("\n")
        );
    }
    out
}

/// The transcript as WebVTT: each segment a cue between its start and its end, its text escaped as
/// WebVTT asks — `&`, `<` and `>`. Its speaker is a voice (`<v>`) for a machine, and said in the cue
/// too, « Moi : … », as SDH names who speaks: most players show no voice (a browser's `<track>`,
/// libass). The colon as `lang` writes it: French puts a no-break space before it.
pub fn vtt(meeting: &Meeting, include: Include, labels: &Labels, lang: &str) -> String {
    let colon = if lang.split('-').next() == Some("fr") { "\u{a0}: " } else { ": " };
    let mut out = String::from("WEBVTT\n");
    for cue in cues(meeting, include, |segment| format!("{}{colon}", speaker(segment, labels))) {
        let text = cue.lines.iter().map(|line| vtt_escaped(line)).collect::<Vec<_>>().join("\n");
        let said = match include.speakers {
            true => format!("<v {name}>{text}</v>", name = vtt_escaped(speaker(cue.segment, labels))),
            false => text,
        };
        out += &format!("\n{} --> {}\n{said}\n", stamp(cue.start, '.'), stamp(cue.end, '.'));
    }
    out
}

/// What a line of subtitle holds at most, and a cue's lines: Netflix's English (USA) Timed Text Style
/// Guide, its SDH rules included (« 42 characters per line », « Maximum two lines »), and its Subtitle
/// Templates guide, §5 (« 42 characters per line for most Latin alphabet languages »).
const LINE: usize = 42;
const LINES: usize = 2;

/// A cue a player shows: its segment, its time, its lines as they are shown.
struct Cue<'a> {
    segment: &'a Segment,
    start: f64,
    end: f64,
    lines: Vec<String>,
}

/// The cues a subtitle shows: each segment that ends after it starts, when the transcript is asked for.
/// Its speaker's `name` opens its first line, when speakers are asked for. A segment that fits one line
/// is one cue as said; a longer one is broken between words into lines of at most `LINE` characters, the
/// name counted, `LINES` a cue, each cue lasting the share of the segment's time its characters are.
fn cues<'a>(meeting: &'a Meeting, include: Include, name: impl Fn(&Segment) -> String) -> Vec<Cue<'a>> {
    let segments = if include.transcript { &meeting.segments[..] } else { &[] };
    let mut out = vec![];
    for segment in segments {
        let Some(end) = segment.end.filter(|end| *end > segment.start) else {
            continue;
        };
        let name = if include.speakers { name(segment) } else { String::new() };
        let width = |line: &str| line.chars().count();
        if width(&name) + width(&segment.text) <= LINE && !segment.text.contains('\n') {
            out.push(Cue {
                segment,
                start: segment.start,
                end,
                lines: vec![format!("{name}{}", segment.text)],
            });
            continue;
        }
        let mut lines: Vec<String> = vec![];
        let mut line = String::new();
        for word in segment.text.split_whitespace() {
            let room = if lines.is_empty() {
                LINE.saturating_sub(width(&name))
            } else {
                LINE
            };
            if !line.is_empty() && width(&line) + 1 + width(word) > room {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
        let chunks: Vec<&[String]> = lines.chunks(LINES).collect();
        let size = |chunk: &[String]| width(&chunk.join(" ")) as f64;
        let total: f64 = chunks.iter().map(|chunk| size(chunk)).sum();
        let mut said = 0.0;
        for (at, chunk) in chunks.iter().enumerate() {
            let start = segment.start + (end - segment.start) * said / total;
            said += size(chunk);
            let stop = if at + 1 == chunks.len() {
                end
            } else {
                segment.start + (end - segment.start) * said / total
            };
            let mut lines = chunk.to_vec();
            if at == 0 {
                lines[0] = format!("{name}{}", lines[0]);
            }
            out.push(Cue {
                segment,
                start,
                end: stop,
                lines,
            });
        }
    }
    out
}

fn speaker<'a>(segment: &Segment, labels: &'a Labels) -> &'a str {
    match segment.speaker {
        Speaker::Me => &labels.me,
        Speaker::Others => &labels.others,
    }
}

/// `hh:mm:ss` then the milliseconds, after a comma for SubRip, a full stop for WebVTT.
fn stamp(seconds: f64, separator: char) -> String {
    let ms = (seconds.max(0.0) * 1000.0).round() as u64;
    let (hours, minutes, seconds, ms) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000);
    format!("{hours:02}:{minutes:02}:{seconds:02}{separator}{ms:03}")
}

fn vtt_escaped(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
