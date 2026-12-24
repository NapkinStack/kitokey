//! Linux: a signal, handled on the thread that faulted. Only calls a signal's handler may make
//! (`signal-safety(7)`), but for an abort, whose caller is found by the unwinder: the program asked
//! for it itself, in no lock of the loader's.

use std::ffi::{c_int, c_void};

use crash_handler::CrashContext;

use super::{Name, carries};

pub fn prepare() {
    unsafe extern "C" {
        #[link_name = "_ZSt13set_terminatePFvvE"]
        fn set_terminate(handler: extern "C" fn()) -> *const c_void;
    }
    // The kernel gives this program's memory to nobody, a file or systemd-coredump and Apport: it may hold a meeting.
    // A limit of 0 (`RLIMIT_CORE`) leaves the choice to the program that receives it, and Apport keeps it.
    // SAFETY: an attribute of this program's own.
    if unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0) } != 0 {
        tracing::warn!("fault.memory_not_withheld");
    }
    // An exception of C++ nobody caught is an abort, without the library's sentence, which may name a file.
    // SAFETY: the function given lives as long as the program.
    unsafe { set_terminate(uncaught) };
}

extern "C" fn uncaught() {
    // SAFETY: ends the program.
    unsafe { libc::abort() }
}

#[cfg(feature = "whisper")]
pub(super) use super::unsaid as engine_aborts;

pub fn cause(context: &CrashContext) -> (&'static str, u64) {
    let signal = context.siginfo.ssi_signo;
    let kind = match signal as c_int {
        libc::SIGSEGV | libc::SIGBUS => "memory",
        libc::SIGABRT => "abort",
        libc::SIGILL => "instruction",
        libc::SIGFPE => "arithmetic",
        libc::SIGTRAP => "trap",
        _ => "other",
    };
    (kind, signal.into())
}

pub fn address(context: &CrashContext, kind: &str) -> Option<usize> {
    #[cfg(target_arch = "x86_64")]
    let address = context.context.uc_mcontext.gregs[libc::REG_RIP as usize] as usize;
    #[cfg(target_arch = "aarch64")]
    let address = context.context.uc_mcontext.pc as usize;
    if kind == "abort" {
        caller().or(Some(address))
    } else {
        Some(address)
    }
}

type Frame = *mut c_void;

unsafe extern "C" {
    fn _Unwind_Backtrace(each: unsafe extern "C" fn(Frame, *mut c_void) -> c_int, walk: *mut c_void) -> c_int;
    fn _Unwind_GetIP(frame: Frame) -> usize;
    fn _Unwind_GetRegionStart(frame: Frame) -> usize;
}

#[derive(Default)]
struct Walk {
    /// The system's library was met: what comes before it is this handler.
    carried: bool,
    found: Option<usize>,
}

/// Where the abort was asked: the first call met past the system's library and what only carries an abort.
fn caller() -> Option<usize> {
    unsafe extern "C" fn each(frame: Frame, walk: *mut c_void) -> c_int {
        // SAFETY: `walk` is the one given below; `frame` is the unwinder's.
        let (walk, address, function) = unsafe {
            (
                &mut *walk.cast::<Walk>(),
                _Unwind_GetIP(frame).wrapping_sub(1),
                _Unwind_GetRegionStart(frame),
            )
        };
        let carrier = function == uncaught as *const () as usize || aborts(function);
        if carrier || module(address).is_some_and(|(name, _)| carries(&name)) {
            walk.carried = true;
        } else if walk.carried {
            walk.found = Some(address);
            return 1;
        }
        0
    }
    let mut walk = Walk::default();
    // SAFETY: `each` reads what it is given and stops the walk when it found.
    unsafe { _Unwind_Backtrace(each, (&raw mut walk).cast()) };
    walk.found
}

/// Whether a function is ggml's own abort, which every check of whisper.cpp ends in.
fn aborts(function: usize) -> bool {
    #[cfg(feature = "whisper")]
    return function == whisper_rs::whisper_rs_sys::ggml_abort as *const () as usize;
    #[cfg(not(feature = "whisper"))]
    return function == 0;
}

/// The file mapped at an address, and where it starts, read from the kernel's own list.
pub fn module(address: usize) -> Option<(Name, usize)> {
    // SAFETY: a file opened, read and closed, by calls a signal's handler may make.
    let file = unsafe { libc::open(c"/proc/self/maps".as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
    if file < 0 {
        return None;
    }
    let mut maps = Maps::new(address);
    let mut bytes = [0u8; 512];
    let found = loop {
        // SAFETY: as many bytes as the buffer holds, at most.
        let read = unsafe { libc::read(file, bytes.as_mut_ptr().cast(), bytes.len()) };
        let read = usize::try_from(read).unwrap_or(0);
        if read == 0 {
            break None;
        }
        if bytes.iter().take(read).any(|byte| maps.byte(*byte)) {
            break Some((maps.name, maps.base));
        }
    };
    // SAFETY: the file opened above.
    unsafe { libc::close(file) };
    found
}

/// `/proc/self/maps` read a byte at a time: `start-end rights offset device inode   path`.
struct Maps {
    address: usize,
    field: usize,
    blank: bool,
    start: usize,
    end: usize,
    offset: usize,
    /// Where the file being read starts: its part at offset 0 comes first.
    base: usize,
    name: Name,
}

impl Maps {
    fn new(address: usize) -> Self {
        Self {
            address,
            field: 0,
            blank: false,
            start: 0,
            end: 0,
            offset: 0,
            base: 0,
            name: Name::new(),
        }
    }

    /// Takes a byte; true when the line it ends is the address's, with a file.
    fn byte(&mut self, byte: u8) -> bool {
        const PATH: usize = 6;
        let digit = |number: usize| number << 4 | char::from(byte).to_digit(16).unwrap_or(0) as usize;
        if byte == b'\n' {
            let named = !self.name.as_bytes().is_empty();
            if named && self.offset == 0 {
                self.base = self.start;
            }
            if named && (self.start..self.end).contains(&self.address) {
                return true;
            }
            *self = Self {
                base: self.base,
                ..Self::new(self.address)
            };
            return false;
        }
        if self.field < PATH && (byte == b' ' || byte == b'-' && self.field == 0) {
            // The path comes after several spaces.
            if !self.blank {
                self.field += 1;
            }
            self.blank = true;
            return false;
        }
        self.blank = false;
        match self.field {
            0 => self.start = digit(self.start),
            1 => self.end = digit(self.end),
            3 => self.offset = digit(self.offset),
            PATH => self.name.path(byte),
            _ => {}
        }
        false
    }
}

pub fn write(line: &[u8]) {
    // SAFETY: the bytes given, once; a stream that is closed takes nothing.
    unsafe { libc::write(libc::STDERR_FILENO, line.as_ptr().cast(), line.len()) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_found_in_the_file_mapped_there_from_where_that_file_starts() {
        let maps = "\
            10000000-10001000 r--p 00000000 fd:01 11     /opt/zirconium/kitokey-voices\n\
            10001000-10005000 r-xp 00001000 fd:01 11     /opt/zirconium/kitokey-voices\n\
            10005000-10006000 rw-p 00000000 00:00 0 \n\
            7f0000000000-7f0000002000 r--p 00000000 fd:01 12   /usr/lib/a driver.so (deleted)\n\
            7f0000002000-7f0000009000 r-xp 00002000 fd:01 12   /usr/lib/a driver.so (deleted)\n";
        let at = |address| {
            let mut read = Maps::new(address);
            maps.bytes()
                .any(|byte| read.byte(byte))
                .then(|| (String::from_utf8_lossy(read.name.as_bytes()).into_owned(), read.base))
        };
        assert_eq!(at(0x1000_1234), Some(("kitokey-voices".into(), 0x1000_0000)));
        assert_eq!(at(0x7f00_0000_2000), Some(("a_driver.so_(deleted)".into(), 0x7f00_0000_0000)));
        assert_eq!(at(0x7f00_0000_9000), None);
        assert_eq!(at(0x1000_5000), None);
        assert_eq!(at(0), None);
    }
}
