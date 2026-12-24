//! The name the user gave a meeting (D70): `title.txt` of `contracts/session-audio/v2` (and v1), one
//! line of plain text, which the shell writes on the user's word and alone reads. Absent, or anything
//! but one such line, the meeting has no name given: its minutes' title, or its date, names it.

use std::{fs, io, path::Path};

use crate::beside;

/// The file's name, in the meeting's folder.
pub const FILE: &str = "title.txt";

/// As long as the contract lets a title of the minutes be, counted in characters.
pub const MOST: usize = 80;

/// A name within the contract, once trimmed: on one line, not blank, at most `MOST` characters.
pub fn within(text: &str) -> Option<&str> {
    let name = text.trim();
    let one_line = !name.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'));
    // A name that shows nothing would leave an empty row.
    (one_line && !blank(name) && name.chars().count() <= MOST).then_some(name)
}

/// What names nothing: nothing typed, or only marks that show nothing.
pub fn blank(text: &str) -> bool {
    text.chars().all(|c| c.is_whitespace() || unseen(c))
}

/// A character that takes no room of its own: Unicode's default-ignorable code points, and the
/// blank pattern and the interlinear annotation marks fonts draw as nothing.
fn unseen(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
        | '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
        | '\u{2800}' | '\u{3164}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}' | '\u{fff0}'..='\u{fffb}'
        | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e0fff}')
}

/// The name the user gave the meeting, if they gave one.
pub fn read(folder: &Path) -> Option<String> {
    let text = fs::read_to_string(folder.join(FILE)).ok()?;
    within(&text).map(str::to_string)
}

/// Named: the line written whole — a file beside, renamed over it —; blank: removed. Refused before
/// the folder holds `session.json` (`NotFound`), and for what is no such line (`InvalidInput`).
pub fn write(folder: &Path, text: &str) -> io::Result<()> {
    if !folder.join("session.json").is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "the meeting's folder holds no session.json yet",
        ));
    }
    let file = folder.join(FILE);
    if blank(text) {
        return match fs::remove_file(&file) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    let name = within(text).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "not one line of at most 80 characters"))?;
    let beside = folder.join(".title.part");
    let written = fs::write(&beside, format!("{name}\n")).and_then(|()| fs::rename(&beside, &file));
    if written.is_err() {
        let _ = fs::remove_file(&beside);
    }
    written
}

/// Whether the minutes hold another title than the one the person gave: what « Suggest a title » puts in its place (D256).
pub fn offered(folder: &Path) -> bool {
    read(folder).is_some_and(|mine| crate::sessions::guessed(folder).is_some_and(|title| title != mine))
}

/// The person's title set aside for the minutes' (D256): kept in `file` first, so that it is never lost — nor is one of a
/// meeting not there now, in the folder used before or on a disk away.
pub fn suggest(file: &Path, folder: &Path) -> io::Result<()> {
    let mine = read(folder).filter(|_| offered(folder));
    let mine = mine.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "the minutes hold no other title"))?;
    let mut all = beside::read::<String>(file);
    all.insert(beside::meeting(folder), mine);
    beside::write(file, &all)?;
    write(folder, "")
}

/// The person's title set aside, theirs to take back; one typed since ends it.
pub fn kept(file: &Path, folder: &Path) -> Option<String> {
    let mine = beside::read::<String>(file).remove(&beside::meeting(folder))?;
    read(folder).is_none().then_some(mine)
}

/// The person's title back in its place.
pub fn take_back(file: &Path, folder: &Path) -> io::Result<()> {
    let mine = kept(file, folder).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no title was set aside"))?;
    write(folder, &mine)?;
    forget(file, folder)
}

/// The name typed by the person, or emptied: the one set aside before is no longer theirs to take back.
pub fn typed(file: &Path, folder: &Path, text: &str) -> io::Result<()> {
    write(folder, text)?;
    forget(file, folder)
}

/// The meeting on its way to the trash: the person's title goes with it, back in its place, and none stays in `file`.
/// One that cannot be written — a full disk, which the trash is there to relieve — stays, and never holds the meeting.
pub fn leaving(file: &Path, folder: &Path) {
    let left = if kept(file, folder).is_some() {
        take_back(file, folder)
    } else {
        forget(file, folder)
    };
    if let Err(error) = left {
        tracing::warn!(kind = ?error.kind(), "shell.title_not_trashed");
    }
}

fn forget(file: &Path, folder: &Path) -> io::Result<()> {
    let mut all = beside::read::<String>(file);
    if all.remove(&beside::meeting(folder)).is_none() {
        return Ok(());
    }
    beside::write(file, &all)
}
