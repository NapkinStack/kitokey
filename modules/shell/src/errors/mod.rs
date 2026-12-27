//! The technical errors of Kitokey's programs, seen without anything of a meeting (D261, PDR-0014):
//! what a program's end says is read from its status and from three kinds of line of its error
//! stream — where Rust says it panicked, and the two it writes for this, `kitokey-fault` and
//! `kitokey-gpu`. The sentence of an error is never taken: it may quote a meeting's words.
//! A code is the same on the three systems; what the system itself said is beside it, in `ended`.

pub mod address;
pub mod codes;
pub mod fault;
pub mod frozen;
pub mod page;
pub mod reports;
pub mod running;
pub mod sending;
pub mod shorter;
pub mod steps;
pub mod told;
mod watch;
pub mod working;

use std::io;

use serde::{Deserialize, Serialize};

pub use watch::Watch;

/// The line a program writes when it is stopped by a native fault, the version of its form after it.
const FAULT: &str = "kitokey-fault:";
/// The line a program writes once it computes on a graphics card.
const GRAPHICS: &str = "kitokey-gpu:";
/// The faults named alike on the three systems.
const KINDS: [&str; 6] = ["memory", "abort", "instruction", "arithmetic", "trap", "other"];

/// Kitokey's programs, as each names itself where a fault is placed.
const PROGRAMS: [&str; 9] = [
    "kitokey",
    "kitokey-capture",
    "kitokey-export",
    "kitokey-llm",
    "kitokey-send",
    "kitokey-speech",
    "kitokey-summary",
    "kitokey-transcription",
    "kitokey-voices",
];
/// The Mac's libraries an engine computes with, whose files have no ending of a library's.
const FRAMEWORKS: [&str; 6] = [
    "Accelerate",
    "CoreFoundation",
    "CoreML",
    "Foundation",
    "Metal",
    "MetalPerformanceShaders",
];
/// The Mac's graphics driver, the card's family after it.
const MAC_DRIVER: &str = "AGXMetal";
/// Stands for any other file a fault is placed in: its name may be a meeting's.
const OTHER_FILE: &str = "other-file";

/// How a program ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    Code(i32),
    /// A signal's number, on Linux and the Mac.
    Signal(i32),
    /// Windows' exception, which is the program's exit code.
    Exception(u32),
}

impl End {
    /// As a report gives it: what the system itself said.
    fn said(self) -> String {
        match self {
            End::Code(code) => format!("exit {code}"),
            End::Signal(signal) => format!("signal {signal}"),
            End::Exception(exception) => format!("exception {exception:#x}"),
        }
    }
}

/// The card a program computed on, as its driver names both.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Graphics {
    pub card: String,
    pub driver: String,
    pub version: String,
}

/// An error seen in a program's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub code: String,
    pub ended: String,
    /// A file of the code and its line, or a module and its offset; never a folder of a computer.
    pub place: Option<String>,
    pub graphics: Option<Graphics>,
}

/// What a program's error stream said for a report, kept as its lines come.
#[derive(Debug, Default)]
pub struct Witness {
    /// It panicked — and where, when that could be read.
    panicked: Option<Option<String>>,
    /// The fault it named, and its place.
    fault: Option<(Option<&'static str>, Option<String>)>,
    graphics: Option<Graphics>,
}

impl Witness {
    /// Takes a line of the error stream. True for a line written for a report alone, which no one is shown.
    pub fn hears(&mut self, line: &str) -> bool {
        let line = line.trim();
        if let Some(fault) = line.strip_prefix(FAULT) {
            self.fault.get_or_insert_with(|| fault_said(fault));
            return true;
        }
        if let Some(graphics) = line.strip_prefix(GRAPHICS) {
            self.graphics = graphics
                .trim_start()
                .strip_prefix("1 ")
                .and_then(|card| serde_json::from_str(card).ok())
                .or(self.graphics.take());
            return true;
        }
        if let Some((_, place)) = line.strip_prefix("thread '").and_then(|said| said.split_once("panicked at ")) {
            self.panicked.get_or_insert_with(|| code_place(place));
        }
        false
    }

    /// The error this program's end is, once its stream is read; none when it is no error of Kitokey's.
    pub fn at_the_end(self, end: End) -> Option<Seen> {
        let by_status = match end {
            End::Signal(signal) => signal_code(signal),
            End::Exception(exception) => exception_code(exception),
            End::Code(101) => Some("panic"),
            End::Code(_) => None,
        };
        let (code, place) = match (self.fault, self.panicked) {
            // A panic that could not unwind ends in an abort: where it panicked says more.
            (_, Some(place)) => ("panic".to_string(), place),
            (Some((kind, place)), None) => {
                let named = kind.map(|kind| format!("fault.{kind}"));
                (named.or(by_status.map(str::to_string)).unwrap_or("fault.other".into()), place)
            }
            (None, None) => (by_status?.to_string(), None),
        };
        Some(Seen {
            code,
            ended: end.said(),
            place,
            // Only of a program that was stopped: one that went on, or said its failure and left, says no card.
            graphics: self.graphics.filter(|_| by_status.is_some()),
        })
    }
}

/// A killed program's code, by how many the system had ended for want of memory `before` it started and has `now`.
pub fn killed(before: Option<u64>, now: Option<u64>) -> &'static str {
    match before.zip(now) {
        Some((before, now)) if now > before => "killed.memory",
        _ => "killed",
    }
}

/// The error a program that could not be started is, by what the system answered.
pub fn not_started(error: &io::Error) -> Seen {
    let number = error.raw_os_error();
    // Windows' own refusals: its protection's, then a policy's.
    let refused = cfg!(windows) && matches!(number, Some(225 | 1260));
    let code = match error.kind() {
        io::ErrorKind::NotFound => "not_started.missing",
        io::ErrorKind::PermissionDenied => "not_started.refused",
        _ if refused => "not_started.refused",
        _ => "not_started.other",
    };
    Seen {
        code: code.into(),
        ended: number.map(|number| format!("error {number}")).unwrap_or_default(),
        place: None,
        graphics: None,
    }
}

/// A fault's kind and place, each only in its form: a name of ours, a file's name and an offset.
fn fault_said(said: &str) -> (Option<&'static str>, Option<String>) {
    let field = |name: &str| said.split_whitespace().find_map(|part| part.strip_prefix(name)?.strip_prefix('='));
    let kind = field("kind").and_then(|kind| KINDS.into_iter().find(|known| *known == kind));
    let module = field("module").filter(|module| is_name(module, "._-+"));
    let offset = field("offset").filter(|offset| {
        let digits = offset.strip_prefix("0x").unwrap_or_default();
        (1..=16).contains(&digits.len()) && digits.bytes().all(|b| b.is_ascii_hexdigit())
    });
    (
        kind,
        module.zip(offset).map(|(module, offset)| format!("{}+{offset}", known(module))),
    )
}

/// Whether a module is one of Kitokey's programs, by its name.
fn is_program(module: &str) -> bool {
    let lower = module.to_ascii_lowercase();
    PROGRAMS.contains(&lower.strip_suffix(".exe").unwrap_or(&lower))
}

/// A module's name as a report may hold it: one of Kitokey's programs, or a library by the form of its name, the
/// folder being unsaid. Any other file mapped in memory may be a meeting's: a fixed word stands for it.
fn known(module: &str) -> &str {
    let lower = module.to_ascii_lowercase();
    let versioned = lower.split_once(".so.").is_some_and(|(name, version)| {
        !name.is_empty()
            && version
                .split('.')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
    });
    let library = versioned
        || [".so", ".dylib", ".dll"]
            .iter()
            .any(|end| lower.strip_suffix(end).is_some_and(|name| !name.is_empty()));
    let driver = module
        .strip_prefix(MAC_DRIVER)
        .is_some_and(|family| family.bytes().all(|b| b.is_ascii_alphanumeric()));
    if is_program(module) || library || driver || FRAMEWORKS.contains(&module) {
        module
    } else {
        OTHER_FILE
    }
}

/// A panic's `file:line:column:` as a report may hold it: from its library's name or from the
/// program's own folder on — what is before says whose computer built it. None in any other form.
fn code_place(said: &str) -> Option<String> {
    let mut parts = said.trim_end_matches(':').rsplitn(3, ':');
    let (column, line, file) = (parts.next()?, parts.next()?, parts.next()?.replace('\\', "/"));
    let number = |text: &str| (1..=9).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
    let absolute = file.starts_with('/') || file.as_bytes().get(1) == Some(&b':');
    let kept = if let Some(library) = from_its_crate(&file) {
        library
    } else if let Some((_, library)) = file.split_once("/registry/src/").or(file.split_once("/rustc/")) {
        library.split_once('/')?.1
    } else if absolute {
        // Ours, from its `src` on; any other by its name alone.
        file.rfind("/src/")
            .map_or_else(|| file.rsplit('/').next(), |at| Some(&file[at + 1..]))?
    } else {
        &file
    };
    (number(line) && number(column) && kept.ends_with(".rs") && is_name(kept, "._-+/")).then(|| format!("{kept}:{line}"))
}

/// `file` from its crate's own folder on, `name-1.2.3/src/…`, wherever the crates were put to build this Kitokey.
fn from_its_crate(file: &str) -> Option<&str> {
    let (before, _) = file.rsplit_once("/src/")?;
    let at = before.rfind('/').map_or(0, |at| at + 1);
    let versioned = before[at..].match_indices('-').any(|(dash, _)| {
        let mut parts = before[at + dash + 1..].splitn(3, '.');
        let mut number = |whole: bool| {
            parts.next().is_some_and(|part| {
                let digits = part.bytes().take_while(u8::is_ascii_digit).count();
                digits > 0 && (!whole || digits == part.len())
            })
        };
        number(true) && number(true) && number(false)
    });
    versioned.then(|| &file[at..])
}

/// A name of the code's own: short, plain letters and digits, and these marks.
fn is_name(name: &str, marks: &str) -> bool {
    (1..=128).contains(&name.len()) && name.chars().all(|c| c.is_ascii_alphanumeric() || marks.contains(c))
}

/// What the Mac answers of itself under `name`, in the form of a version or an identifier.
#[cfg(target_os = "macos")]
fn system_says(name: &std::ffi::CStr) -> Option<String> {
    let mut answer = [0u8; 64];
    let mut length = answer.len();
    // SAFETY: the name ends with its nul; the system writes `length` bytes at most in `answer`, which is ours.
    let read = unsafe { libc::sysctlbyname(name.as_ptr(), answer.as_mut_ptr().cast(), &mut length, std::ptr::null_mut(), 0) };
    let said = std::ffi::CStr::from_bytes_until_nul(&answer).ok()?.to_str().ok()?;
    (read == 0 && is_name(said, ".-")).then(|| said.to_string())
}

/// A signal that ends a program for its fault, or by the system's hand; none for one that asks it
/// to leave — a session that ends. The bus's number is not the same on Linux and the Mac.
fn signal_code(signal: i32) -> Option<&'static str> {
    const BUS: i32 = if cfg!(target_os = "macos") { 10 } else { 7 };
    const SYS: i32 = if cfg!(target_os = "macos") { 12 } else { 31 };
    match signal {
        11 | BUS => Some("fault.memory"),
        6 => Some("fault.abort"),
        4 => Some("fault.instruction"),
        8 => Some("fault.arithmetic"),
        5 => Some("fault.trap"),
        SYS => Some("fault.other"),
        9 => Some("killed"),
        _ => None,
    }
}

/// Windows' exception codes, named as the signals are; none for a session's end or Ctrl + C.
fn exception_code(exception: u32) -> Option<&'static str> {
    match exception {
        0xC000_0005 | 0xC000_0006 | 0xC000_00FD | 0xC000_0374 => Some("fault.memory"),
        0xC000_0409 => Some("fault.abort"),
        0xC000_001D | 0xC000_0096 => Some("fault.instruction"),
        0xC000_008C..=0xC000_0095 => Some("fault.arithmetic"),
        0x8000_0003 | 0x8000_0004 => Some("fault.trap"),
        // A library missing, or without what is asked of it, or that refused to start.
        0xC000_0135 | 0xC000_0139 | 0xC000_0142 => Some("not_started.incomplete"),
        0xC000_013A | 0..0xC000_0000 => None,
        _ => Some("fault.other"),
    }
}
