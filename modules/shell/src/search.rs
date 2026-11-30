//! A word found in the meetings (D127 a): in their titles, their summaries and their transcripts, each group apart,
//! the meetings in the list's order (newest first), one result per meeting and group — its first passage, the
//! transcript's with its time. Every word typed is sought in one passage, accents and case aside, as the window's
//! own search reads (`folded`, ui/window.js). The files are read as they are, no index: D127 b measures the scan.

use std::{fs, path::PathBuf};

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::{CodePointMapData, props::GeneralCategory, props::GeneralCategoryGroup};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde::Serialize;

use crate::{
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

/// Text as it is sought: decomposed, its marks taken away, in lower case — the whole text lowered, as JavaScript's
/// `toLowerCase` does, so a final sigma is the window's (`tests/folding.json`).
pub fn folded(text: &str) -> String {
    let categories = CodePointMapData::<GeneralCategory>::new();
    let unmarked: String = DecomposingNormalizerBorrowed::new_nfd()
        .normalize(text)
        .chars()
        .filter(|c| !GeneralCategoryGroup::Mark.contains(categories.get(*c)))
        .collect();
    unmarked.to_lowercase()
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

/// What `typed` finds in `listed`; `None` once `current` says a newer search replaced this one, asked before each
/// meeting is read.
pub fn found(listed: &[Listed], typed: &str, current: &dyn Fn() -> bool) -> Option<Found> {
    let words: Vec<String> = folded(typed).split_whitespace().map(str::to_string).collect();
    let mut found = Found::default();
    if words.is_empty() {
        return Some(found);
    }
    let holds = |text: &str| {
        let text = folded(text);
        words.iter().all(|word| text.contains(word.as_str()))
    };
    for session in listed {
        if !current() {
            return None;
        }
        let hit = |passage: &str, start| Hit {
            folder: session.folder.clone(),
            passage: passage_of(passage, &words[0]),
            start,
        };
        if let Some(title) = session.title.as_deref().filter(|title| holds(title)) {
            found.titles.push(hit(title, None));
        }
        if let Some(block) = fs::read_to_string(session.folder.join("minutes.md"))
            .ok()
            .and_then(|text| crate::minutes::body(&text).map(blocks))
            .and_then(|blocks| blocks.into_iter().find(|block| holds(block)))
        {
            found.minutes.push(hit(&block, None));
        }
        if let Read::Present(transcript) = meeting::transcript(&session.folder)
            && let Some(line) = transcript.segments.iter().find(|line| holds(&line.text))
        {
            found.transcripts.push(hit(&line.text, Some(line.start)));
        }
    }
    Some(found)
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
