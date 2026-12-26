//! Kitokey itself, watched for a report (D261): a panic is reported as it happens; what leaves no time to — a
//! kill, a fault, a start cut short — is read at the next start, in a file written first, where a
//! clean end is written too. Its lock says whether its Kitokey still runs: a second start, which hands over, changes nothing.

use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, Write},
    path::Path,
    sync::{Mutex, MutexGuard, OnceLock},
};

use super::{Seen, Witness, fault, reports};

/// The program's name in a report.
const PROGRAM: &str = "kitokey";
/// What a run writes first: which version it is, then in which session.
const RUN: &str = "run ";
const SESSION: &str = "session ";
/// A panic on the thread the window lives on, or one that cannot unwind: the program ends of it.
const ENDS: &str = "panic main";
/// One on another thread: Kitokey goes on, or aborts of it.
const GOES_ON: &str = "panic";
/// What Rust says before it aborts, after a panic that cannot unwind (`core/src/panicking.rs`): no error of its own.
const LAST_WORDS: [&str; 2] = ["panic in a function that cannot unwind", "panic in a destructor during cleanup"];

/// It leaves by itself, or is told to.
const LEAVES: &str = "leaves";

/// What stopped a run, and the version it was: another may have been put in its place since.
#[derive(Debug, PartialEq, Eq)]
pub struct Stopped {
    pub version: String,
    pub seen: Seen,
}

/// A run of Kitokey, its file held locked.
#[derive(Debug)]
pub struct Run(File);

impl Run {
    /// Begins a run of `version` in `session` in `file`, and what stopped the one before. None: another Kitokey runs,
    /// or the file cannot be held — then nothing is known of the end of this one.
    pub fn begin(file: &Path, version: &str, session: Option<&str>) -> Option<(Self, Option<Stopped>)> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).ok()?;
        }
        let mut held = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(file)
            .ok()?;
        held.try_lock().ok()?;
        let mut left = Vec::new();
        held.read_to_end(&mut left).ok()?;
        let mut run = Self(held);
        run.0.set_len(0).and_then(|()| run.0.rewind()).ok()?;
        run.writes(&format!("{RUN}{version}")).ok()?;
        // A session not known is written as none: its end would be taken for a crash.
        if let Some(session) = session {
            run.writes(&format!("{SESSION}{session}")).ok()?;
        }
        Some((run, stopped(&String::from_utf8_lossy(&left), version, session)))
    }

    /// Kitokey leaves by itself, or is told to: from now on its end is no error, but for a fault.
    pub fn leaves(&mut self) -> io::Result<()> {
        self.writes(LEAVES)
    }

    /// It panicked, and that is reported.
    pub fn panicked(&mut self, ends: bool) -> io::Result<()> {
        self.writes(if ends { ENDS } else { GOES_ON })
    }

    fn writes(&mut self, line: &str) -> io::Result<()> {
        self.0.write_all(format!("{line}\n").as_bytes())
    }
}

/// What stopped a run, by what it left in its file, read by `version` in `session`.
fn stopped(left: &str, version: &str, session: Option<&str>) -> Option<Stopped> {
    let said = |start: &str| left.lines().find_map(|line| line.strip_prefix(start));
    let wrote = |what: &str| left.lines().any(|line| line == what);
    let before = said(RUN)?;
    let seen = if let Some((end, place)) = fault::left(left) {
        let seen = Seen {
            place,
            ..Witness::default().at_the_end(end)?
        };
        // A panic that could not unwind aborts, from Kitokey's own code, and is reported already. An abort of that code
        // for another cause, memory refused, is not told from it once a panic was survived: it makes no report.
        let own = seen
            .place
            .as_deref()
            .is_none_or(|place| place.split('+').next().is_some_and(super::is_program));
        let reported = seen.code == "fault.abort" && own && (wrote(ENDS) || wrote(GOES_ON));
        (!reported).then_some(seen)
    } else {
        // Another session, or another version put in its place: it was closed with it.
        let gone = before == version && session.is_some() && said(SESSION) == session && !wrote(ENDS) && !wrote(LEAVES);
        gone.then(|| Seen {
            code: "gone".into(),
            ended: String::new(),
            place: None,
            graphics: None,
        })
    };
    seen.map(|seen| Stopped {
        version: before.into(),
        seen,
    })
}

/// This run, while it is held.
static RUNNING: OnceLock<Mutex<Run>> = OnceLock::new();

fn running() -> Option<MutexGuard<'static, Run>> {
    Some(RUNNING.get()?.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
}

/// Watches this Kitokey from here on, its reports kept in `folder`: the program's first step, once it logs.
pub fn watch(folder: &Path) {
    reports::keep_in(folder);
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let aborts = panic.payload_as_str().is_some_and(|said| LAST_WORDS.contains(&said));
        if !aborts {
            // Its place alone: what it says may quote a meeting.
            let place = panic
                .location()
                .and_then(|at| super::code_place(&format!("{}:{}:{}:", at.file(), at.line(), at.column())));
            let seen = Seen {
                code: "panic".into(),
                ended: String::new(),
                place,
                graphics: None,
            };
            reports::report(PROGRAM, seen, None);
        }
        if let Some(mut run) = running() {
            let _ = run.panicked(aborts || std::thread::current().name() == Some("main"));
        }
        before(panic);
    }));
    if let Some((run, before)) = Run::begin(&folder.join("running"), crate::VERSION, session().as_deref()) {
        if let Err(why) = run.0.try_clone().and_then(fault::watch) {
            tracing::warn!(why = ?why.kind(), "shell.faults_not_watched");
        }
        let _ = RUNNING.set(Mutex::new(run));
        if let Some(Stopped { version, seen }) = before {
            reports::report_of(&version, PROGRAM, seen, None);
        }
    }
}

/// Kitokey leaves: the person quits it, or the session ends.
pub fn leaves() {
    if let Some(mut run) = running() {
        let _ = run.leaves();
    }
}

/// What names the person's session on this computer until it ends: this start of the system, and their login.
#[cfg(target_os = "linux")]
fn session() -> Option<String> {
    let read = |file| fs::read_to_string(file).map(|text| text.trim().to_string());
    let login = std::env::var("XDG_SESSION_ID").unwrap_or_default();
    let audit = read("/proc/self/sessionid").unwrap_or_default();
    Some(format!("{} {audit} {login}", read("/proc/sys/kernel/random/boot_id").ok()?))
}

/// This start of the Mac: at a logout, Kitokey is asked to quit, and leaves by itself.
#[cfg(target_os = "macos")]
fn session() -> Option<String> {
    super::system_says(c"kern.bootsessionuuid")
}

/// The login's own number, which Windows gives no other until it starts again.
#[cfg(windows)]
fn session() -> Option<String> {
    use windows::Win32::{
        Foundation::{CloseHandle, HANDLE},
        Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_STATISTICS, TokenStatistics},
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };
    let mut token = HANDLE::default();
    let mut said = TOKEN_STATISTICS::default();
    let (size, mut length) = (size_of::<TOKEN_STATISTICS>() as u32, 0);
    // SAFETY: the token is this process's own, closed here; `said` is ours, its size given with it.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let read = GetTokenInformation(token, TokenStatistics, Some((&raw mut said).cast()), size, &mut length);
        let _ = CloseHandle(token);
        read.ok()?;
    }
    let login = said.AuthenticationId;
    Some(format!("{:x}-{:x}", login.HighPart, login.LowPart))
}
