//! A result that is wrong and that Kitokey cannot see, told by the person (D269, PDR-0014): one or several reasons of a
//! closed list, and the models that made the meeting. Nothing of the meeting is in it, its date included.

use std::path::Path;

use super::reports::Report;
use crate::{
    meeting::{self, Read},
    minutes, registry, telling,
};

/// The type such a report has in place of an error's code.
pub const CODE: &str = "told";

/// The reasons, in the order they are asked in (`reasons.md` of D247's drawings).
pub const REASONS: [&str; 7] = [
    "told.voices_mixed",
    "told.words_wrong",
    "told.words_missing",
    "told.summary_wrong",
    "told.summary_incomplete",
    "told.sound_missing",
    "told.screen_other",
];

/// What would leave about the meeting of `folder`, no reason given yet: a model for each step made, when Kitokey's signed
/// list names it.
pub fn about(folder: &Path) -> Report {
    let listed = |said: Option<String>| registry::list().name_of(&said?);
    let transcript = match meeting::transcript(folder) {
        Read::Present(made) => made.model,
        _ => None,
    };
    // Its sections' titles are for a page: none is read here.
    let summary = match minutes::minutes(folder, [""; 3]) {
        Read::Present(made) => made.model,
        _ => None,
    };
    Report {
        code: CODE.into(),
        model_transcript: listed(transcript),
        model_voices: listed(telling::model(folder)),
        model_summary: listed(summary),
        ..Report::now(crate::VERSION)
    }
}

/// `report` for the reasons given, in the list's order; none when none is of the list.
pub fn for_reasons(report: Report, given: &[String]) -> Option<Report> {
    let reasons = REASONS.iter().filter(|reason| given.iter().any(|one| one == *reason));
    let reasons: Vec<String> = reasons.map(|reason| reason.to_string()).collect();
    (!reasons.is_empty()).then_some(Report { reasons, ..report })
}
