//! One program the shell started, watched for a report from its start to its end (D261).

use std::{
    io,
    path::{Path, PathBuf},
    process::{ChildStderr, ExitStatus, Output},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};

use super::{
    End, Seen, Witness,
    codes::{FAILED, LIST, Whose, whose},
    frozen::{Quiet, SHORTER},
    reports,
    working::computed,
};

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
    /// The code it said its failure by, when the list names it (D268).
    said: Mutex<Option<&'static str>>,
    /// How many lines it said.
    spoke: AtomicU64,
    /// The service it asks is Kitokey's own engine.
    engine: bool,
    /// Where the system counts the programs it ended for want of memory, and how many as this one started.
    memory: Option<PathBuf>,
    memory_kills: Option<u64>,
}

impl Watch {
    /// Before `program` is started with `model`.
    pub fn of(program: &'static str, model: Option<&str>) -> Self {
        Self::counting(program, model, memory_events())
    }

    /// The same, of a program that asks the service at `provider`: Kitokey's own engine, on this computer with a model
    /// of the signed list, fails for Kitokey and not for a service (D268).
    pub fn asking(program: &'static str, model: &str, provider: &str) -> Self {
        let here = provider.starts_with("http://127.0.0.1:") && crate::registry::list().lists(model);
        Self::made(program, Some(model), memory_events(), here)
    }

    /// The same, the system's count of the programs it ended for want of memory read in `memory`.
    pub fn counting(program: &'static str, model: Option<&str>, memory: Option<PathBuf>) -> Self {
        Self::made(program, model, memory, false)
    }

    fn made(program: &'static str, model: Option<&str>, memory: Option<PathBuf>, engine: bool) -> Self {
        Self(Arc::new(Watched {
            program,
            model: model.map(str::to_string),
            witness: Mutex::new(Some(Witness::default())),
            said: Mutex::default(),
            spoke: AtomicU64::new(0),
            engine,
            memory_kills: memory_kills(memory.as_deref()),
            memory,
        }))
    }

    fn witness(&self) -> MutexGuard<'_, Option<Witness>> {
        self.0.witness.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// It said something, whatever it is.
    pub fn spoke(&self) {
        self.0.spoke.fetch_add(1, Ordering::Relaxed);
    }

    /// From now to its end, it is reported as frozen, once, when it says nothing for `limit` and what it writes, as
    /// `written` measures it, does not grow. Nothing is stopped for it.
    pub fn speaks_within(&self, limit: Duration, written: impl Fn() -> u64 + Send + 'static) {
        let limit = limit / SHORTER.load(Ordering::Relaxed);
        let (watched, look) = (Arc::downgrade(&self.0), (limit / 10).min(Duration::from_secs(1)));
        thread::spawn(move || {
            let mut quiet = Quiet::of(limit);
            while let Some(watch) = watched.upgrade().map(Self).filter(|watch| watch.witness().is_some()) {
                let said = watch.0.spoke.load(Ordering::Relaxed).wrapping_add(written());
                if quiet.too_long(Instant::now(), said) {
                    return watch.frozen();
                }
                drop(watch);
                thread::sleep(look);
            }
        });
    }

    /// The same, of the program `pid` when it works on this computer: as long as it computes, it is slow and not frozen.
    pub fn works_within(&self, limit: Duration, pid: u32, written: impl Fn() -> u64 + Send + 'static) {
        self.speaks_within(limit, move || written().wrapping_add(computed(pid)));
    }

    /// The service it asks is Kitokey's own engine, on this computer.
    pub fn asks_kitokey(&self) -> bool {
        self.0.engine
    }

    /// It did not answer in the time it was given.
    pub fn frozen(&self) {
        self.report(Seen {
            code: "program.frozen".into(),
            ended: String::new(),
            place: None,
            graphics: None,
        });
    }

    /// Takes a line of its error stream. True for one written for a report alone, which no one is shown.
    pub fn hears(&self, line: &str) -> bool {
        match self.witness().as_mut() {
            Some(witness) => witness.hears(line),
            None => Witness::default().hears(line),
        }
    }

    /// Takes a line of its output: the code of a failure it says is kept, one the list does not name is not.
    pub fn says(&self, line: &str) {
        if let Some((code, _)) = crate::summarising::failed(line).and_then(|code| LIST.iter().find(|(listed, _)| *listed == code)) {
            *self.0.said.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(code);
        }
    }

    /// It left by itself before it was ready, its failure being `code`.
    pub fn ended_by(&self, status: ExitStatus, code: &'static str) {
        *self.0.said.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(code);
        self.ended(status);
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
        self.ended_with(status, status.success());
    }

    /// The same, and whether it `made` what was asked of it: a program that says it ended well and leaves nothing failed.
    pub fn ended_with(&self, status: ExitStatus, made: bool) {
        let Some(witness) = self.witness().take() else { return };
        let end = end_of(status);
        let failed = || (!made).then(|| self.failure(end)).flatten();
        if let Some(mut seen) = witness.at_the_end(end).or_else(failed) {
            if seen.code == "killed" {
                seen.code = super::killed(self.0.memory_kills, memory_kills(self.0.memory.as_deref())).into();
            }
            self.report(seen);
        }
    }

    /// The step that failed, by the code it said, else by the shell's own; none when only the person or a service can
    /// end it, or when the system asked the program to leave.
    fn failure(&self, end: End) -> Option<Seen> {
        if !matches!(end, End::Code(_)) {
            return None;
        }
        let code = self
            .0
            .said
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .unwrap_or(FAILED);
        let ours = match whose(code)? {
            Whose::Kitokey => true,
            Whose::Service => self.0.engine,
            Whose::Person => false,
        };
        ours.then(|| Seen {
            code: code.into(),
            ended: end.said(),
            place: None,
            graphics: None,
        })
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
        String::from_utf8_lossy(&output.stdout).lines().for_each(|line| self.says(line));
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
