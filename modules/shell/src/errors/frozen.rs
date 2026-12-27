//! What says nothing for too long (D268): a program at work, or the window. Reported, never stopped for it.

use std::{
    sync::atomic::AtomicU32,
    time::{Duration, Instant},
};

/// What `kitokey-capture` is given between two of its levels, said about ten times a second (`recording/v1`).
pub const RECORDS: Duration = Duration::from_secs(60);
/// What a transcript's, the voices' and the minutes' programs are given, when nothing is computed for them meanwhile: a
/// slow computer computes, however long it takes, and the last two say nothing before the end.
pub const WORKS: Duration = Duration::from_secs(30 * 60);
/// What the window is given to answer.
pub const ANSWERS: Duration = Duration::from_secs(60);

/// By how much a test makes these shorter.
pub static SHORTER: AtomicU32 = AtomicU32::new(1);

/// The most one look counts for: looks come every second or so, and between two of them the computer may have slept,
/// time that Windows' clock counts and the two others' do not.
const LOOK: Duration = Duration::from_secs(20);

/// How long nothing was said, the computer awake.
#[derive(Debug)]
pub struct Quiet {
    limit: Duration,
    /// The last look, and how much had been said by then.
    looked: Option<(Instant, u64)>,
    counted: Duration,
}

impl Quiet {
    pub fn of(limit: Duration) -> Self {
        Self {
            limit,
            looked: None,
            counted: Duration::ZERO,
        }
    }

    /// Whether nothing was said for its limit, `said` being how much was, in all, at `now`. True once, until
    /// something is said again.
    pub fn too_long(&mut self, now: Instant, said: u64) -> bool {
        let before = self.looked.replace((now, said));
        let Some((at, _)) = before.filter(|(_, then)| *then == said) else {
            self.counted = Duration::ZERO;
            return false;
        };
        let was = self.counted;
        self.counted += now.saturating_duration_since(at).min(LOOK);
        was < self.limit && self.counted >= self.limit
    }
}
