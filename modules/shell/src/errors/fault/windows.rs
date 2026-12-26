//! Windows: an exception nobody handled, on the thread that raised it; and C's `abort`, which is none there, and which
//! crash-handler gives as one.

use std::{ffi::c_void, fmt::Write as _, fs::File, io::Write as _, ptr::null_mut};

use crash_handler::{CrashContext, ExceptionCode};

use super::{End, Line};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn RtlCaptureStackBackTrace(skipped: u32, length: u32, calls: *mut *mut c_void, hash: *mut u32) -> u16;
    fn RtlPcToFileHeader(address: *const c_void, base: *mut *const c_void) -> *const c_void;
    fn GetModuleFileNameW(module: *const c_void, name: *mut u16, length: u32) -> u32;
}

/// What the system ends an aborted program with.
const ABORTED: u32 = 0xc000_0409;
/// An exception of C++ nobody caught, which is an abort.
const THROWN: u32 = 0xe06d_7363;
const HEAP_CORRUPTED: u32 = 0xc000_0374;

pub fn prepare() {}

pub fn end(context: &CrashContext) -> End {
    let code = context.exception_code as u32;
    // Codes crash-handler makes up for what C ends by an abort.
    let made_up = [ExceptionCode::Abort, ExceptionCode::Purecall, ExceptionCode::InvalidParameter];
    let aborted = code == THROWN || made_up.into_iter().any(|made| made as u32 == code);
    End::Exception(if aborted { ABORTED } else { code })
}

/// An abort's calls, or the address that faulted: a heap found damaged is said by the system's library, as an abort is.
pub fn calls<'a>(context: &CrashContext, calls: &'a mut [usize]) -> &'a [usize] {
    if matches!(end(context), End::Exception(ABORTED | HEAP_CORRUPTED)) {
        // SAFETY: as many addresses as `calls` holds, at most.
        let length = unsafe { RtlCaptureStackBackTrace(0, calls.len() as u32, calls.as_mut_ptr().cast(), null_mut()) };
        return calls.get(..length.into()).unwrap_or_default();
    }
    // SAFETY: Windows' own record of the exception, whole while it is handled.
    let address = unsafe { (*(*context.exception_pointers).ExceptionRecord).ExceptionAddress as usize };
    super::one(calls, address)
}

/// The module of each call, one line for each.
pub fn modules(mut file: &File, calls: &[usize]) {
    for call in calls {
        let (mut base, mut path) = (std::ptr::null(), [0u16; 512]);
        // SAFETY: a path of the length said, at most.
        let length = unsafe {
            if RtlPcToFileHeader(*call as *const c_void, &mut base).is_null() {
                continue;
            }
            GetModuleFileNameW(base, path.as_mut_ptr(), path.len() as u32)
        };
        let mut line = Line::<640>::new();
        let _ = write!(line, "{:x}-{:x} r-xp 0 0 0 ", base as usize, call + 1);
        for unit in path.iter().take(length as usize) {
            let _ = line.write_char(u8::try_from(*unit).map_or('_', char::from));
        }
        let _ = line.write_char('\n');
        let _ = file.write_all(line.as_bytes());
    }
}
