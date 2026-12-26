//! The tracks a recording left as WAV — its compressing stopped, killed or failed — kept as FLAC when Kitokey has nothing
//! else to do (D278, #1215): when `kitokey-capture keep` runs (`recording/v1`, *Keeping later*), and what stops it. Every
//! sample is read back before a WAV goes, and that is capture's; nothing is asked and nothing is shown here.

use std::path::{Path, PathBuf};

/// The tracks left, taken up by one run at a time.
#[derive(Default)]
pub struct Keeping {}

/// No track is being kept, and none will be, for as long as this is held.
pub struct Held {}

impl Keeping {
    pub fn take_up(&self, _program: &Path, _sessions: &dyn Fn() -> PathBuf, _busy: &dyn Fn() -> bool) {}

    pub fn held(&self) -> Held {
        Held {}
    }
}
