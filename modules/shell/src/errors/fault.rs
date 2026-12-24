//! A native fault of Kitokey itself (D261, ADR-0026): what stopped it, and where. The handler runs in a program
//! already broken: in the file of this run (`running.rs`), it writes numbers — why, the addresses, and which file
//! each part of the program was loaded from — with no memory taken and no lock; the next start reads the place in
//! them. Nothing of the memory is written, and the program ends as it would have.

use std::{
    fmt::{self, Write as _},
    fs::File,
    io::{self, Write as _},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
};

use crash_handler::{CrashContext, CrashEventResult, CrashHandler};

use super::End;

#[cfg(target_os = "linux")]
#[path = "fault/linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "fault/macos.rs"]
mod system;
#[cfg(windows)]
#[path = "fault/windows.rs"]
mod system;

/// The line of what stopped the program: `stopped signal 11 at 0x7f… 0x7f…`, an abort's calls the innermost first.
const STOPPED: &str = "stopped ";
/// The addresses written, at most: past them, an abort's caller is not known.
const CALLS: usize = 64;
/// The system's C and C++ libraries, which carry an abort and never decide one.
const CARRIERS: [&str; 14] = [
    "libc.so",
    "libc-",
    "libpthread",
    "libstdc++",
    "libgcc_s",
    "libc++",
    "libsystem_",
    "ntdll",
    "kernel32",
    "kernelbase",
    "ucrtbase",
    "vcruntime",
    "msvcp",
    "wow64",
];

/// The folders of a system's own libraries, its drivers' among them: a person's files are in none.
const SYSTEM: [&str; 6] = ["/usr/", "/lib/", "/lib64/", "/System/", "/Library/", ":\\windows\\"];

static FILE: OnceLock<File> = OnceLock::new();
/// One fault a run: what ends a program may fault in its turn.
static SAID: AtomicBool = AtomicBool::new(false);

/// Watches this program for native faults until it ends, each written at the end of `file`.
pub fn watch(file: File) -> io::Result<()> {
    if FILE.set(file).is_err() {
        return Ok(());
    }
    system::prepare();
    // SAFETY: `on_fault` takes no memory and no lock.
    let handler = unsafe { CrashHandler::attach(crash_handler::make_crash_event(on_fault)) }.map_err(io::Error::other)?;
    // Dropped, it would stop watching.
    std::mem::forget(handler);
    Ok(())
}

/// Has the kernel keep nothing of this program when it stops, nor of any it starts from here on, the page's own
/// included. At a limit of 1 alone, not 0, it runs neither systemd-coredump nor Apport (`fs/coredump.c`, not said in
/// `core(5)`; measured on 7.3 with systemd-coredump): the memory may hold
/// a meeting, the command line and the names of the files open say its folder.
#[cfg(target_os = "linux")]
pub fn nothing_kept() {
    let limit = libc::rlimit { rlim_cur: 1, rlim_max: 1 };
    // SAFETY: a limit of this program's own.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &limit) } != 0 {
        // A system whose limit is 0 lets no program raise it: the names are kept there, the memory is not.
        tracing::warn!("shell.stop_kept_by_the_system");
    }
    if let Err(why) = std::fs::write("/proc/self/coredump_filter", "0") {
        tracing::warn!(why = ?why.kind(), "shell.memory_not_withheld");
    }
}

fn on_fault(context: &CrashContext) -> CrashEventResult {
    if let Some(file) = FILE.get().filter(|_| !SAID.swap(true, Relaxed)) {
        let end = system::end(context);
        let mut calls = [0; CALLS];
        let calls = system::calls(context, &mut calls);
        let mut line = Line::<{ 32 + 19 * CALLS }>::new();
        let _ = match end {
            End::Signal(signal) => write!(line, "\n{STOPPED}signal {signal} at"),
            End::Exception(exception) => write!(line, "\n{STOPPED}exception {exception} at"),
            End::Code(code) => write!(line, "\n{STOPPED}exit {code} at"),
        };
        for call in calls.iter() {
            let _ = write!(line, " {call:#x}");
        }
        let _ = line.write_char('\n');
        let _ = (&*file).write_all(line.as_bytes());
        system::modules(file, calls);
    }
    // Not handled: the system, or what watched before, ends the program as without this.
    CrashEventResult::Handled(false)
}

/// The one address of a fault that is no abort.
fn one(calls: &mut [usize], address: usize) -> &[usize] {
    calls.fill(address);
    calls.get(..1).unwrap_or_default()
}

/// Text of a bounded length, made without taking memory: what does not fit is left out.
struct Line<const N: usize> {
    bytes: [u8; N],
    length: usize,
}

impl<const N: usize> Line<N> {
    const fn new() -> Self {
        Self { bytes: [0; N], length: 0 }
    }

    fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..self.length).unwrap_or_default()
    }
}

impl<const N: usize> fmt::Write for Line<N> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            *self.bytes.get_mut(self.length).ok_or(fmt::Error)? = byte;
            self.length += 1;
        }
        Ok(())
    }
}

/// What stopped a run and where, by what its file holds; none when no fault did.
pub(super) fn left(text: &str) -> Option<(End, Option<String>)> {
    let said = text.lines().find_map(|line| line.strip_prefix(STOPPED))?;
    let mut said = said.split(' ');
    let (kind, number) = (said.next()?, said.next()?);
    let end = match kind {
        "signal" => End::Signal(number.parse().ok()?),
        "exception" => End::Exception(number.parse().ok()?),
        _ => return None,
    };
    let calls: Vec<_> = said.filter_map(|call| hex(call.strip_prefix("0x")?)).collect();
    let mut places = calls.iter().map(|call| (module(text, *call), *call));
    let place = if calls.len() > 1 {
        asked(places)
    } else {
        places.next().and_then(|(module, call)| Some((module?, call)))
    };
    let place = place.map(|(module, call)| format!("{}+{:#x}", module.said(), call.wrapping_sub(module.base)));
    Some((end, place))
}

/// A file loaded in the program.
struct Module {
    name: String,
    base: usize,
    /// It is in a folder of the system's.
    system: bool,
}

impl Module {
    /// Its name as a report may hold it: Kitokey's own, or a library's of the system. Any other file mapped in
    /// memory may be a meeting's: a fixed word stands for it.
    fn said(&self) -> &str {
        if super::is_program(&self.name) || self.system && super::is_name(&self.name, "._-+") {
            &self.name
        } else {
            super::OTHER_FILE
        }
    }
}

/// Whether a file is in a folder of the system's, on whichever disk Windows is.
fn is_system(path: &str) -> bool {
    let path = path
        .get(1..)
        .filter(|rest| rest.starts_with(':'))
        .map_or(path.into(), str::to_ascii_lowercase);
    SYSTEM.iter().any(|folder| path.starts_with(folder))
}

/// Where an abort was asked: the first call met past the system's libraries. What comes before them is the handler's
/// — on a Mac, down to the system's call of it, since the handler waits in one of them itself.
fn asked(calls: impl Iterator<Item = (Option<Module>, usize)>) -> Option<(Module, usize)> {
    let mut calls: Vec<_> = calls.collect();
    let is = |module: &Option<Module>, start: &str| {
        module
            .as_ref()
            .is_some_and(|module| module.name.to_ascii_lowercase().starts_with(start))
    };
    if let Some(called) = calls.iter().position(|(module, _)| is(module, "libsystem_platform")) {
        calls.drain(..called);
    }
    let carries = |module: &Option<Module>| CARRIERS.iter().any(|carrier| is(module, carrier));
    let (module, call) = calls
        .into_iter()
        .skip_while(|(module, _)| !carries(module))
        .find(|(module, _)| !carries(module))?;
    // Where a call returns to is past it: the address before is in the call.
    Some((module?, call.wrapping_sub(1)))
}

/// The file loaded at an address, its folder off, and where it starts: the last said, as one may be loaded where another
/// was. A line is `/proc/self/maps`' on the three systems: `start-end rights offset device inode path`.
fn module(text: &str, address: usize) -> Option<Module> {
    let (mut base, mut found) = (0, None);
    for line in text.lines() {
        let mut fields = line.splitn(6, ' ');
        let Some((start, end)) = fields.next().and_then(|range| range.split_once('-')) else {
            continue;
        };
        let (Some(start), Some(end)) = (hex(start), hex(end)) else {
            continue;
        };
        let (offset, path) = (fields.nth(1), fields.nth(2).unwrap_or_default().trim_start());
        // What is no file: the heap, a stack.
        if !path.contains(['/', '\\']) {
            continue;
        }
        if offset.and_then(hex) == Some(0) {
            base = start;
        }
        if (start..end).contains(&address) {
            let path = path.strip_suffix(" (deleted)").unwrap_or(path);
            let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
            let name = name.replace(|c: char| !c.is_ascii_graphic(), "_");
            found = Some(Module {
                name,
                base,
                system: is_system(path),
            });
        }
    }
    found
}

fn hex(digits: &str) -> Option<usize> {
    usize::from_str_radix(digits, 16).ok()
}
