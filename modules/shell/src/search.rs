//! A word found in the meetings (D127 a): in their titles, their summaries and their transcripts, each group apart,
//! the meetings in the list's order (newest first), one result per meeting and group — its first passage, the
//! transcript's with its time. Every word typed is sought in one passage, accents and case aside, as the window's
//! own search reads (`folding::folded`). What a search read is kept, folded, between searches (`Corpus`) and read
//! again only once its file changed: a scan of every file took 244 ms on 500 meetings of an hour in release, over D105's
//! 100 ms; kept, see D127's section for the measure.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::SystemTime,
};

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde::Serialize;

use crate::{
    folding::folded,
    meeting::{self, Read},
    sessions::Listed,
};

/// The most characters a passage holds, its ellipses included.
pub const PASSAGE_MOST: usize = 160;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub folder: PathBuf,
    pub passage: String,
    /// The transcript's line: its start, in seconds from the meeting's.
    pub start: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Found {
    pub titles: Vec<Hit>,
    pub minutes: Vec<Hit>,
    pub transcripts: Vec<Hit>,
}

/// The searches asked, counted (D127): each new one takes the next turn, and a search is current until a newer one is
/// asked — the last words typed win.
#[derive(Default)]
pub struct Searches(std::sync::atomic::AtomicU64);

impl Searches {
    /// A new search's turn.
    pub fn begin(&self) -> u64 {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }

    /// Whether the search of `turn` is still the last one asked.
    pub fn current(&self, turn: u64) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst) == turn
    }
}

/// What `typed` finds in `listed`, every file read; `None` once `current` says a newer search replaced this one, asked
/// before each meeting is read.
pub fn found(listed: &[Listed], typed: &str, current: &dyn Fn() -> bool) -> Option<Found> {
    Corpus::default().found(listed, typed, current)
}

/// One passage a search can find: a summary's block or a transcript's line, as written and folded.
struct Piece {
    said: String,
    folded: String,
    start: Option<f64>,
}

/// A file as it was when read: its time of change and its length. A file rewritten is read again.
type Stamp = (Option<SystemTime>, u64);

/// What the searches read, kept between them (D127 b): each summary and transcript's passages, folded once, by file,
/// read again only when the file changed; the meetings no longer listed forgotten.
#[derive(Default)]
pub struct Corpus(Mutex<HashMap<PathBuf, (Stamp, Vec<Piece>)>>);

impl Corpus {
    /// What `typed` finds in `listed`; `None` once `current` says a newer search replaced this one, asked before each
    /// meeting is read.
    pub fn found(&self, listed: &[Listed], typed: &str, current: &dyn Fn() -> bool) -> Option<Found> {
        let words: Vec<String> = folded(typed).split_whitespace().map(str::to_string).collect();
        let mut found = Found::default();
        if words.is_empty() {
            return Some(found);
        }
        let holds = |folded: &str| words.iter().all(|word| folded.contains(word.as_str()));
        let mut kept = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        for session in listed {
            if !current() {
                return None;
            }
            let hit = |piece: &Piece| Hit {
                folder: session.folder.clone(),
                passage: passage_of(&piece.said, &words[0]),
                start: piece.start,
            };
            if let Some(title) = session.title.as_deref().filter(|title| holds(&folded(title))) {
                found.titles.push(Hit {
                    folder: session.folder.clone(),
                    passage: passage_of(title, &words[0]),
                    start: None,
                });
            }
            if let Some(piece) = pieces(&mut kept, &session.folder.join("minutes.md"), summary)
                .iter()
                .find(|piece| holds(&piece.folded))
            {
                found.minutes.push(hit(piece));
            }
            if let Some(piece) = pieces(&mut kept, &session.folder.join("transcript.jsonl"), transcript)
                .iter()
                .find(|piece| holds(&piece.folded))
            {
                found.transcripts.push(hit(piece));
            }
        }
        kept.retain(|file, _| listed.iter().any(|session| file.parent() == Some(session.folder.as_path())));
        Some(found)
    }

    /// Every summary and transcript of `listed` read and kept, before a word is typed: what the first search then finds
    /// kept (the search's field focused, the palette opened).
    pub fn warm(&self, listed: &[Listed]) {
        let mut kept = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        for session in listed {
            pieces(&mut kept, &session.folder.join("minutes.md"), summary);
            pieces(&mut kept, &session.folder.join("transcript.jsonl"), transcript);
        }
    }

    /// How many files are kept: the summaries and transcripts of the meetings listed at the last search.
    pub fn held(&self) -> usize {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len()
    }
}

/// `file`'s passages, as kept while the file is unchanged, else read again by `read`; none for a file that is not there.
fn pieces<'a>(kept: &'a mut HashMap<PathBuf, (Stamp, Vec<Piece>)>, file: &Path, read: fn(&Path) -> Vec<Piece>) -> &'a [Piece] {
    let Ok(about) = fs::metadata(file) else {
        kept.remove(file);
        return &[];
    };
    let stamp = (about.modified().ok(), about.len());
    if kept.get(file).is_none_or(|(was, _)| *was != stamp) {
        kept.insert(file.to_path_buf(), (stamp, read(file)));
    }
    &kept[file].1
}

fn piece(said: String, start: Option<f64>) -> Piece {
    let folded = folded(&said);
    Piece { said, folded, start }
}

/// A summary's blocks, each a passage.
fn summary(file: &Path) -> Vec<Piece> {
    fs::read_to_string(file)
        .ok()
        .and_then(|text| crate::minutes::body(&text).map(blocks))
        .unwrap_or_default()
        .into_iter()
        .map(|block| piece(block, None))
        .collect()
}

/// A transcript's lines, each a passage with its start.
fn transcript(file: &Path) -> Vec<Piece> {
    match file.parent().map(meeting::transcript) {
        Some(Read::Present(transcript)) => transcript
            .segments
            .into_iter()
            .map(|line| piece(line.text, Some(line.start)))
            .collect(),
        _ => Vec::new(),
    }
}

/// A summary's text blocks — each heading, paragraph and item — their markup aside.
fn blocks(body: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut now = String::new();
    let mut end = |now: &mut String| {
        let block = now.split_whitespace().collect::<Vec<_>>().join(" ");
        if !block.is_empty() {
            blocks.push(block);
        }
        now.clear();
    };
    for event in Parser::new(body) {
        match event {
            Event::Text(text) | Event::Code(text) => now.push_str(&text),
            Event::SoftBreak | Event::HardBreak => now.push(' '),
            Event::Start(Tag::Paragraph | Tag::Heading { .. } | Tag::Item) => end(&mut now),
            Event::End(TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item) => end(&mut now),
            _ => {}
        }
    }
    end(&mut now);
    blocks
}

/// `text` whole when it is short; else the words around the first place `word` is, cut on spaces, an ellipsis
/// where cut, at most `PASSAGE_MOST` characters.
fn passage_of(text: &str, word: &str) -> String {
    let text = text.trim();
    if text.chars().count() <= PASSAGE_MOST {
        return text.to_string();
    }
    let pieces: Vec<&str> = text.split_whitespace().collect();
    let at = pieces.iter().position(|piece| folded(piece).contains(word)).unwrap_or(0);
    let (mut from, mut to) = (at, at + 1);
    let length = |from: usize, to: usize| pieces[from..to].iter().map(|p| p.chars().count() + 1).sum::<usize>() + 1;
    // Grown a word on each side in turn, while it fits with its two ellipses.
    loop {
        let grown = if from > 0 && length(from - 1, to) <= PASSAGE_MOST {
            from -= 1;
            true
        } else {
            false
        };
        let grown = if to < pieces.len() && length(from, to + 1) <= PASSAGE_MOST {
            to += 1;
            true
        } else {
            grown
        };
        if !grown {
            break;
        }
    }
    // One word longer than a passage: its start alone.
    let passage: String = pieces[from..to].join(" ").chars().take(PASSAGE_MOST - 2).collect();
    format!(
        "{}{passage}{}",
        if from > 0 { "…" } else { "" },
        if to < pieces.len() { "…" } else { "" }
    )
}
