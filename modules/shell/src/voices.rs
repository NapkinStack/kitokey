//! D131: each line of a transcript says who spoke, named by the user (`transcript/v1`, « a voice given », #1244).
//! Oracle stub: nothing is built yet, every call refuses.

use std::{collections::BTreeMap, path::Path};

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
    /// The file could not be read or written.
    File(String),
}

pub fn line_named(_folder: &Path, _track: &str, _start: f64, _name: &str, _when: &str) -> Result<String, Refused> {
    Err(Refused::File("not built".into()))
}

pub fn voice_named(_folder: &Path, _track: &str, _start: f64, _name: &str, _when: &str) -> Result<(), Refused> {
    Err(Refused::File("not built".into()))
}

pub fn carried(_previous: &Path, _made: &Path) -> Result<Vec<(String, f64)>, Refused> {
    Err(Refused::File("not built".into()))
}

pub fn names(_folder: &Path) -> BTreeMap<String, String> {
    BTreeMap::new()
}
