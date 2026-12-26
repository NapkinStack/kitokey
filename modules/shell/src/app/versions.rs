//! The versions of a meeting's transcript and summary, and which summary was made on which transcript.

use std::path::{Path, PathBuf};

use super::*;

pub(crate) type MadeAt = Option<chrono::DateTime<chrono::FixedOffset>>;

/// When each version of a meeting's transcript and summary was made (D113, D189, #1070): the one shown first,
/// then each kept (`versions`) — none where the file is absent or says no time.
pub(crate) struct Versions {
    pub(crate) transcripts: Vec<(PathBuf, MadeAt)>,
    pub(crate) minutes: Vec<(PathBuf, MadeAt)>,
}

impl Versions {
    /// Whether the summary made at `summary` was made on the transcript made at `transcript`, among all of them.
    pub(crate) fn on(&self, summary: MadeAt, transcript: MadeAt) -> bool {
        let (Some(summary), Some(transcript)) = (summary, transcript) else {
            return false;
        };
        let next = self
            .transcripts
            .iter()
            .filter_map(|(_, made)| *made)
            .filter(|made| *made > transcript)
            .min();
        made_on(summary, transcript, next)
    }

    /// A transcript and the summary made from it are one version (#1070, the coordinator's decision,
    /// 2026-11-21): the kept summary made on the kept transcript at `kept`, the newest, that comes back with it
    /// when the one shown was made on the transcript shown.
    pub(crate) fn paired(&self, kept: &Path) -> Option<PathBuf> {
        let made = self.transcripts.iter().find(|(file, _)| file == kept)?.1;
        let shown = self.transcripts.first()?.1;
        self.on(self.minutes.first()?.1, shown).then_some(())?;
        self.summary_of(made)
    }

    /// The kept summary made on the transcript made at `transcript`, the newest.
    pub(crate) fn summary_of(&self, transcript: MadeAt) -> Option<PathBuf> {
        self.minutes
            .iter()
            .skip(1)
            .filter(|(_, made)| self.on(*made, transcript))
            .max_by_key(|(_, made)| *made)
            .map(|(file, _)| file.clone())
    }

    /// The summary shown was made on a transcript kept, not on the one shown.
    pub(crate) fn minutes_on_other(&self) -> bool {
        let (Some((_, shown)), Some((_, minutes))) = (self.transcripts.first(), self.minutes.first()) else {
            return false;
        };
        !self.on(*minutes, *shown) && self.transcripts.iter().skip(1).any(|(_, kept)| self.on(*minutes, *kept))
    }
}

#[cfg(test)]
mod tests {
    use super::Versions;
    use std::path::PathBuf;

    #[test]
    fn a_kept_transcript_comes_back_with_the_summary_made_on_it_among_three() {
        let at = |hour: u32| Some(chrono::DateTime::parse_from_rfc3339(&format!("2026-12-14T{hour:02}:00:00+01:00")).unwrap());
        let file = |name: &str| PathBuf::from(name);
        // Three transcripts made at 9, 11 and 13 h, the one shown the newest; a summary made after each.
        let all = Versions {
            transcripts: vec![(file("t13"), at(13)), (file("t9"), at(9)), (file("t11"), at(11))],
            minutes: vec![(file("m14"), at(14)), (file("m12"), at(12)), (file("m10"), at(10))],
        };
        assert_eq!(all.paired(&file("t9")), Some(file("m10")));
        assert_eq!(all.paired(&file("t11")), Some(file("m12")));
        assert!(!all.minutes_on_other());
        // The summary shown made on the transcript of 11 h: none comes back with a kept one, and the page says so.
        let other = Versions {
            minutes: vec![(file("m12"), at(12)), (file("m10"), at(10))],
            ..all
        };
        assert_eq!(other.paired(&file("t9")), None);
        assert!(other.minutes_on_other());
        // A kept transcript no summary was made on comes back alone.
        let alone = Versions {
            transcripts: vec![(file("t13"), at(13)), (file("t11"), at(11))],
            minutes: vec![(file("m14"), at(14))],
        };
        assert_eq!(alone.paired(&file("t11")), None);
    }
}
