//! A transcript made from less sound than was recorded (D269): a result that is wrong and that no program calls an
//! error. The recording is timed here as `kitokey-capture` times it, on Rust's `Instant`: a clock set to another time
//! changes neither, and a computer that slept counts the same for both. What this run did not see from start to stop
//! is not judged: a recording ended by a crash, or found running.

use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use super::{Seen, reports};
use crate::recording::Said;

/// The code it is reported by.
pub const CODE: &str = "sound.shorter";

/// How much shorter than its recording a sound may be: ten seconds and a hundredth of it. The time a stop takes to be
/// said, the second and a half a source may miss at its end, and two clocks' drift are all far under it.
pub fn margin(recorded: Duration) -> Duration {
    Duration::from_secs(10) + recorded / 100
}

/// The recordings timed, each until its transcript is written.
#[derive(Default)]
pub struct Recorded(Mutex<Times>);

#[derive(Default)]
struct Times {
    running: Option<(PathBuf, Instant)>,
    whole: HashMap<PathBuf, Duration>,
}

/// This run's.
pub static RECORDED: LazyLock<Recorded> = LazyLock::new(Recorded::default);

impl Recorded {
    /// What the recording said, `now`.
    pub fn heard(&self, said: &Said, now: Instant) {
        let mut times = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match said {
            Said::Started(folder, ..) => times.running = Some((folder.clone(), now)),
            Said::Stopped(folder, _) => {
                if let Some((_, since)) = times.running.take().filter(|(running, _)| running == folder) {
                    times.whole.insert(folder.clone(), now.duration_since(since));
                }
            }
            Said::Failed(_) => times.running = None,
            _ => {}
        }
    }

    /// The transcript of `folder` is written: whether its sound is shorter than its recording by more than the margin.
    /// Judged once: a transcript made again is made from the same sound.
    pub fn shorter(&self, folder: &Path) -> bool {
        let mut times = self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(recorded) = times.whole.remove(folder) else { return false };
        let sound = crate::meeting::sound(folder).and_then(|seconds| Duration::try_from_secs_f64(seconds).ok());
        sound.is_some_and(|sound| sound + margin(recorded) < recorded)
    }
}

/// Reports it, once, for a transcript just written with `model`.
pub fn judged(folder: &Path, model: Option<&str>) {
    if RECORDED.shorter(folder) {
        let seen = Seen {
            code: CODE.into(),
            ended: String::new(),
            place: None,
            graphics: None,
        };
        reports::report("kitokey", seen, model);
    }
}
