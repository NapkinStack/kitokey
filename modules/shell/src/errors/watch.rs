//! One program the shell started, watched for a report from its start to its end (D261).

use std::{
    io,
    process::{ExitStatus, Output},
    sync::{Arc, Mutex, MutexGuard},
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
    /// The programs the system had ended for want of memory, as it started.
    memory_kills: Option<u64>,
}

impl Watch {
    /// Before `program` is started with `model`.
    pub fn of(program: &'static str, model: Option<&str>) -> Self {
        Self(Arc::new(Watched {
            program,
            model: model.map(str::to_string),
            witness: Mutex::new(Some(Witness::default())),
            memory_kills: memory_kills(),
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
            if seen.code == "killed" && memory_kills() > self.0.memory_kills {
                seen.code = "killed.memory".into();
            }
            self.report(seen);
        }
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

/// The programs of this one's group the system ended for want of memory (cgroup v2, `memory.events`,
/// `oom_kill`); none where it does not say.
#[cfg(target_os = "linux")]
fn memory_kills() -> Option<u64> {
    let groups = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let group = groups.lines().find_map(|line| line.strip_prefix("0::/"))?;
    let events = std::fs::read_to_string(std::path::Path::new("/sys/fs/cgroup").join(group).join("memory.events")).ok()?;
    events.lines().find_map(|line| line.strip_prefix("oom_kill "))?.trim().parse().ok()
}

#[cfg(not(target_os = "linux"))]
fn memory_kills() -> Option<u64> {
    None
}
