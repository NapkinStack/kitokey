//! One program the shell started, watched for a report from its start to its end (D261).

use std::{
    io,
    path::{Path, PathBuf},
    process::{ChildStderr, ExitStatus, Output},
    sync::{
        Arc, Mutex, MutexGuard,
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

use super::{End, Seen, Witness, reports};

/// A run of one of Kitokey's programs. It makes one report at most, at its end.
#[derive(Debug, Clone)]
pub struct Watch(Arc<Watched>);

#[derive(Debug)]
struct Watched {
    program: &'static str,
    /// The model it runs with, a file's name or a service's id.
    model: Option<String>,
    /// None once its end was read, or once Kitokey stopped it: nothing it does then is an error.
    witness: Mutex<Option<Witness>>,
    /// Where the system counts the programs it ended for want of memory, and how many as this one started.
    memory: Option<PathBuf>,
    memory_kills: Option<u64>,
}

impl Watch {
    /// Before `program` is started with `model`.
    pub fn of(program: &'static str, model: Option<&str>) -> Self {
        Self::counting(program, model, memory_events())
    }

    /// The same, the system's count of the programs it ended for want of memory read in `memory`.
    pub fn counting(program: &'static str, model: Option<&str>, memory: Option<PathBuf>) -> Self {
        Self(Arc::new(Watched {
            program,
            model: model.map(str::to_string),
            witness: Mutex::new(Some(Witness::default())),
            memory_kills: memory_kills(memory.as_deref()),
            memory,
        }))
    }

    fn witness(&self) -> MutexGuard<'_, Option<Witness>> {
        self.0.witness.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Takes a line of its error stream. True for one written for a report alone, which no one is shown.
    pub fn hears(&self, line: &str) -> bool {
        match self.witness().as_mut() {
            Some(witness) => witness.hears(line),
            None => Witness::default().hears(line),
        }
    }

    /// It could not be started.
    pub fn not_started(&self, error: &io::Error) {
        if self.witness().take().is_some() {
            self.report(super::not_started(error));
        }
    }

    /// Kitokey stops it: whatever it says from now on, and however it ends, is no error.
    pub fn stopped(&self) {
        self.witness().take();
    }

    /// It ended by itself, its error stream read.
    pub fn ended(&self, status: ExitStatus) {
        let witness = self.witness().take();
        if let Some(mut seen) = witness.and_then(|witness| witness.at_the_end(end_of(status))) {
            if seen.code == "killed" {
                seen.code = super::killed(self.0.memory_kills, memory_kills(self.0.memory.as_deref())).into();
            }
            self.report(seen);
        }
    }

    /// Reads its error stream as it comes, so that it never fills: the lines that may be shown.
    pub fn follows(&self, errors: Option<ChildStderr>) -> Receiver<String> {
        let (heard, (tell, shown)) = (self.clone(), mpsc::channel());
        if let Some(errors) = errors {
            thread::spawn(move || {
                for line in crate::recording::lines(errors).filter(|line| !heard.hears(line)) {
                    let _ = tell.send(line);
                }
            });
        }
        shown
    }

    /// It ended, its error stream followed: a second at most for what is left of it, which a program it started may hold
    /// open. What may be shown of it.
    pub fn ended_saying(&self, status: ExitStatus, shown: &Receiver<String>) -> String {
        let until = Instant::now() + Duration::from_secs(1);
        let left = || until.saturating_duration_since(Instant::now());
        let lines: Vec<String> = std::iter::from_fn(|| shown.recv_timeout(left()).ok()).collect();
        self.ended(status);
        lines.join("\n")
    }

    /// It ended, `errors` its whole error stream: what a person or the log may be shown of it.
    pub fn read(&self, errors: &[u8], status: ExitStatus) -> String {
        let said = String::from_utf8_lossy(errors);
        let shown: Vec<&str> = said.lines().filter(|line| !self.hears(line)).collect();
        self.ended(status);
        shown.join("\n")
    }

    /// The whole run of a program waited for in one go, its error stream left with what may be shown.
    pub fn output(&self, ran: io::Result<Output>) -> io::Result<Output> {
        let mut output = ran.inspect_err(|error| self.not_started(error))?;
        output.stderr = self.read(&output.stderr, output.status).into_bytes();
        Ok(output)
    }

    fn report(&self, seen: Seen) {
        reports::report(self.0.program, seen, self.0.model.as_deref());
    }
}

/// How the system says a program ended.
#[cfg(unix)]
fn end_of(status: ExitStatus) -> End {
    use std::os::unix::process::ExitStatusExt as _;
    status
        .signal()
        .map_or_else(|| End::Code(status.code().unwrap_or_default()), End::Signal)
}

/// How the system says a program ended: an exception is an exit code whose highest bit is set.
#[cfg(not(unix))]
fn end_of(status: ExitStatus) -> End {
    match status.code().unwrap_or_default() {
        code if code < 0 => End::Exception(code.cast_unsigned()),
        code => End::Code(code),
    }
}

/// How many programs the system ended for want of memory, as `events` counts them (cgroup v2, `oom_kill`).
fn memory_kills(events: Option<&Path>) -> Option<u64> {
    let events = std::fs::read_to_string(events?).ok()?;
    events.lines().find_map(|line| line.strip_prefix("oom_kill "))?.trim().parse().ok()
}

/// Where Linux counts them for this program's group; none on a system that does not say.
fn memory_events() -> Option<PathBuf> {
    let groups = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let group = groups.lines().find_map(|line| line.strip_prefix("0::/"))?;
    Some(Path::new("/sys/fs/cgroup").join(group).join("memory.events"))
}
