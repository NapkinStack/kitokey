//! What a native fault leaves (D267, ADR-0026): when an engine written in C++, or a graphics driver,
//! stops the program on a wrong address or an abort, one line on the error stream says where —
//!
//! ```text
//! kitokey-fault: 1 kind=memory code=0xb module=libvulkan_radeon.so offset=0x1f3a2
//! ```
//!
//! — then the program ends as it would have. No memory is written anywhere: it may hold a meeting. On Linux the
//! system, too, is given none; what Windows and macOS keep of a program that stopped is ADR-0026's to say.
//! The shell reads that line; `1` is its form's number, `?` what could not be told. `kind` is the
//! same on the three systems — `memory`, `abort`, `instruction`, `arithmetic`, `trap`, `other` —,
//! `code` the system's own: a signal, a Windows exception, a Mach exception. A module is a file's
//! name, never its folder, which names the person.
//!
//! What runs in the handler runs in a program already broken: it takes no memory and no lock of
//! ours, and it never panics.

#[cfg(unix)]
use std::ffi::{c_int, c_void};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use crash_handler::{CrashContext, CrashEventResult, CrashHandler};

/// Watches this program for native faults, until it ends. Where the system refuses, the program goes on unwatched.
pub fn watch() {
    system::prepare();
    // SAFETY: `on_fault` takes no memory and no lock, and calls only what a broken program can.
    let watching = unsafe { CrashHandler::attach(crash_handler::make_crash_event(on_fault)) };
    match watching {
        // Watched to its last instruction: dropped, it would stop here.
        Ok(handler) => {
            std::mem::forget(handler);
            #[cfg(target_os = "macos")]
            system::watch_aborts();
        }
        Err(why) => tracing::warn!(detail = %why, "fault.unwatched"),
    }
    // whisper.cpp's own abort writes a sentence that names the folder it was built in, and starts a debugger.
    #[cfg(feature = "whisper")]
    // SAFETY: the function given lives as long as the program.
    unsafe {
        whisper_rs::whisper_rs_sys::ggml_set_abort_callback(Some(system::engine_aborts));
    }
}

/// One line a program: Windows says a call of a pure virtual function, then the abort it makes of it.
static SAID: AtomicBool = AtomicBool::new(false);

fn on_fault(context: &CrashContext) -> CrashEventResult {
    let (kind, code) = system::cause(context);
    say(kind, code, || system::address(context, kind));
    // Not handled: the system, or what watched before, ends the program as without this.
    CrashEventResult::Handled(false)
}

/// Writes the line, once, its place at the address `at` finds.
fn say(kind: &str, code: u64, at: impl FnOnce() -> Option<usize>) {
    if !SAID.swap(true, Relaxed) {
        let mut line = Line::new();
        line.text(b"\nkitokey-fault: 1 kind=");
        line.text(kind.as_bytes());
        line.text(b" code=");
        line.hex(code);
        let place = at().and_then(|address| system::module(address).map(|(name, base)| (name, address.wrapping_sub(base))));
        line.text(b" module=");
        match place {
            Some((name, offset)) => {
                line.text(name.as_bytes());
                line.text(b" offset=");
                line.hex(offset as u64);
            }
            None => line.text(b"? offset=?"),
        }
        line.text(b"\n");
        system::write(line.as_bytes());
    }
}

/// The module that holds an address of this program, and the address's offset in it.
pub fn place(address: usize) -> Option<(String, usize)> {
    let (name, base) = system::module(address)?;
    Some((String::from_utf8_lossy(name.as_bytes()).into_owned(), address - base))
}

/// Text of a bounded length, made without taking memory: what does not fit is left out.
struct Text<const N: usize> {
    bytes: [u8; N],
    length: usize,
}

type Line = Text<256>;
/// A module's name, its folder off.
type Name = Text<96>;

impl<const N: usize> Text<N> {
    const fn new() -> Self {
        Self { bytes: [0; N], length: 0 }
    }

    fn push(&mut self, byte: u8) {
        if let Some(place) = self.bytes.get_mut(self.length) {
            *place = byte;
            self.length += 1;
        }
    }

    fn text(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.push(*byte);
        }
    }

    fn hex(&mut self, number: u64) {
        self.text(b"0x");
        let digits = (64 - number.leading_zeros()).div_ceil(4).max(1);
        for digit in (0..digits).rev() {
            let digit = (number >> (4 * digit) & 0xf) as u8;
            self.push(if digit < 10 { b'0' + digit } else { b'a' + digit - 10 });
        }
    }

    /// A byte of a path: a folder's end starts the name again; a space or a letter that is not ASCII is `_`.
    fn path(&mut self, byte: u8) {
        match byte {
            b'/' | b'\\' => self.length = 0,
            _ => self.push(if byte.is_ascii_graphic() { byte } else { b'_' }),
        }
    }

    fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..self.length).unwrap_or_default()
    }
}

/// Whether a module only carries an abort, and never decides one: the system's C and C++ libraries.
fn carries(module: &Name) -> bool {
    let name = module.as_bytes();
    CARRIERS
        .iter()
        .any(|carrier| name.get(..carrier.len()).is_some_and(|start| start.eq_ignore_ascii_case(carrier)))
}

#[cfg(target_os = "linux")]
const CARRIERS: &[&[u8]] = &[b"libc.so", b"libc-", b"libpthread", b"libstdc++", b"libgcc_s", b"libc++"];
#[cfg(target_os = "macos")]
const CARRIERS: &[&[u8]] = &[b"libsystem_", b"libc++"];
#[cfg(windows)]
const CARRIERS: &[&[u8]] = &[b"ntdll", b"kernel32", b"kernelbase", b"ucrtbase", b"vcruntime", b"msvcp"];

#[cfg(unix)]
type Frame = *mut c_void;

#[cfg(unix)]
unsafe extern "C" {
    fn _Unwind_Backtrace(each: unsafe extern "C" fn(Frame, *mut c_void) -> c_int, walk: *mut c_void) -> c_int;
    fn _Unwind_GetIP(frame: Frame) -> usize;
    fn _Unwind_GetRegionStart(frame: Frame) -> usize;
}

#[cfg(unix)]
struct Walk {
    /// Whether a function of ours, by where it starts, only carries an abort too.
    carrier: fn(usize) -> bool,
    /// What carries an abort was met: what comes before it is ours, on the way to its end.
    carried: bool,
    found: Option<usize>,
}

/// Where the abort was asked, by the unwinder: the first call met past what only carries an abort.
#[cfg(unix)]
fn unwound(carrier: fn(usize) -> bool) -> Option<usize> {
    unsafe extern "C" fn each(frame: Frame, walk: *mut c_void) -> c_int {
        // SAFETY: `walk` is the one given below; `frame` is the unwinder's.
        let (walk, address, function) = unsafe {
            (
                &mut *walk.cast::<Walk>(),
                _Unwind_GetIP(frame).wrapping_sub(1),
                _Unwind_GetRegionStart(frame),
            )
        };
        if (walk.carrier)(function) || system::module(address).is_some_and(|(name, _)| carries(&name)) {
            walk.carried = true;
        } else if walk.carried {
            walk.found = Some(address);
            return 1;
        }
        0
    }
    let mut walk = Walk {
        carrier,
        carried: false,
        found: None,
    };
    // SAFETY: `each` reads what it is given and stops the walk when it found.
    unsafe { _Unwind_Backtrace(each, (&raw mut walk).cast()) };
    walk.found
}

/// ggml's abort calls this in place of writing its own sentence, then aborts.
#[cfg(all(feature = "whisper", not(target_os = "macos")))]
pub(crate) unsafe extern "C" fn unsaid(_sentence: *const std::ffi::c_char) {}

#[cfg(target_os = "linux")]
#[path = "fault/linux.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "fault/macos.rs"]
mod system;
#[cfg(windows)]
#[path = "fault/windows.rs"]
mod system;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_written_in_hexadecimal_whole() {
        for number in [0, 9, 10, 15, 16, 0x1f3a2, u64::MAX] {
            let mut line = Line::new();
            line.hex(number);
            assert_eq!(line.as_bytes(), format!("{number:#x}").as_bytes());
        }
    }

    #[test]
    fn a_module_is_a_files_name_without_its_folder_a_space_or_a_letter_that_is_not_ascii() {
        for (path, name) in [
            ("/opt/zirconium/lib/libggml.so.1", "libggml.so.1"),
            (r"D:\zirconium\Kitokey\kitokey-voices.exe", "kitokey-voices.exe"),
            ("/opt/a driver é.so", "a_driver___.so"),
            ("alone", "alone"),
        ] {
            let mut module = Name::new();
            path.bytes().for_each(|byte| module.path(byte));
            assert_eq!(module.as_bytes(), name.as_bytes());
        }
    }

    #[test]
    fn what_does_not_fit_is_left_out() {
        let mut name = Name::new();
        name.text(&[b'a'; 97]);
        assert_eq!(name.as_bytes(), [b'a'; 96]);
    }

    #[test]
    fn the_systems_libraries_alone_carry_an_abort() {
        let named = |name: &str| {
            let mut module = Name::new();
            module.text(name.as_bytes());
            carries(&module)
        };
        assert!(CARRIERS.iter().all(|name| named(std::str::from_utf8(name).unwrap())));
        assert!(!named("kitokey-transcription") && !named("libvulkan_radeon.so") && !named("libcurl.so.4"));
    }
}
