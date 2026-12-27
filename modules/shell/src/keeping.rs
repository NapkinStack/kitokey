//! The tracks a recording left as WAV — its compressing stopped, killed or failed — kept as FLAC when Kitokey has nothing
//! else to do (D278, #1215): when `kitokey-capture keep` runs (`recording/v1`, *Keeping later*), and what stops it. Every
//! sample is read back before a WAV goes, and that is capture's; nothing is asked and nothing is shown here.

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use crate::{
    background::{self, LOOK},
    errors::Watch,
};

/// How long the program told to stop has to end before it is ended: killed, it leaves each track whole all the same.
const GRACE: Duration = Duration::from_secs(5);

/// The tracks left, taken up by one run at a time.
#[derive(Default)]
pub struct Keeping {
    one: Mutex<()>,
    /// Held while the program runs, and while audio is deleted.
    at_work: Mutex<()>,
    /// How many wait to delete audio: the program running gives way to them.
    asked: AtomicUsize,
}

/// No track is being kept, and none will be, for as long as this is held.
pub struct Held<'a> {
    _at_work: MutexGuard<'a, ()>,
}

/// How a run of the program ended.
#[derive(PartialEq)]
enum Run {
    /// Told to stop: what is left is taken up later.
    GaveWay,
    /// By itself: what is left could not be kept, and waits for another recording's end or Kitokey's next start.
    Ended,
}

fn locked(one: &Mutex<()>) -> MutexGuard<'_, ()> {
    one.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Keeping {
    /// Keeps the tracks left in `sessions`, read anew each time, once nothing is `busy`; gives way to what starts, and is
    /// taken up after it.
    pub fn take_up(&self, program: &Path, sessions: &dyn Fn() -> PathBuf, busy: &dyn Fn() -> bool) {
        let _one = locked(&self.one);
        while any_left(&sessions()) {
            background::free(busy, &|| false);
            let _at_work = locked(&self.at_work);
            match run(program, &sessions(), &|| busy() || self.asked.load(Ordering::SeqCst) > 0) {
                Ok(Run::GaveWay) => {}
                Ok(Run::Ended) => return,
                Err(error) => return tracing::warn!(detail = %error, "shell.keeping_failed"),
            }
        }
    }

    /// For whoever deletes a meeting's audio, before its files are listed: the program running told to stop, its end waited for.
    pub fn held(&self) -> Held<'_> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let _at_work = locked(&self.at_work);
        self.asked.fetch_sub(1, Ordering::SeqCst);
        Held { _at_work }
    }
}

/// Whether a stopped session of `session-audio/v3` in `sessions` still has a WAV: what `keep` takes up.
fn any_left(sessions: &Path) -> bool {
    let left = |folder: PathBuf| {
        ["local.wav", "remote.wav"].iter().any(|wav| folder.join(wav).exists())
            && fs::read(folder.join("session.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .is_some_and(|session| session["contract"] == "session-audio/v3" && session["stopped"].is_string())
    };
    fs::read_dir(sessions).is_ok_and(|entries| entries.filter_map(Result::ok).any(|entry| left(entry.path())))
}

/// `kitokey-capture keep` to its end, told to stop as soon as `give_way` says so. Kitokey gone, its input closes, which
/// stops it too.
fn run(program: &Path, sessions: &Path, give_way: &dyn Fn() -> bool) -> io::Result<Run> {
    let (trace, making) = crate::log::making();
    let _making = making.enter();
    tracing::info!("shell.keeping");
    let watch = Watch::of(crate::recording::PROGRAM, None);
    let mut child = background::command(program)
        .arg("keep")
        .arg(sessions)
        .env("KITOKEY_TRACE", &trace)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .inspect_err(|error| watch.not_started(error))?;
    let shown = watch.follows(child.stderr.take());
    let mut told: Option<Instant> = None;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        match told {
            None if give_way() => {
                // Refused, it is ending already.
                if let Some(input) = child.stdin.as_mut() {
                    let _ = input.write_all(b"stop\n").and_then(|()| input.flush());
                }
                told = Some(Instant::now());
            }
            Some(at) if at.elapsed() >= GRACE => {
                tracing::warn!("shell.keeping_killed");
                watch.stopped();
                child.kill()?;
                child.wait()?;
                return Ok(Run::GaveWay);
            }
            _ => thread::sleep(LOOK),
        }
    };
    let said = watch.ended_saying(status, &shown);
    if !status.success() {
        return Err(io::Error::other(crate::log::without(&said, Some(sessions))));
    }
    tracing::info!(gave_way = told.is_some(), "shell.keeping_ended");
    Ok(if told.is_some() { Run::GaveWay } else { Run::Ended })
}
