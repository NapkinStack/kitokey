//! A word found in the meetings (D127 a). Stub: the oracle first.

use std::path::PathBuf;

use serde::Serialize;

use crate::sessions::Listed;

/// The most characters a passage holds, its ellipses included.
pub const PASSAGE_MOST: usize = 160;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub folder: PathBuf,
    pub passage: String,
    pub start: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Found {
    pub titles: Vec<Hit>,
    pub minutes: Vec<Hit>,
    pub transcripts: Vec<Hit>,
}

pub fn found(_listed: &[Listed], _typed: &str, _current: &dyn Fn() -> bool) -> Option<Found> {
    Some(Found::default())
}
