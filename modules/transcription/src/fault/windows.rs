//! Windows: an exception nobody handled, on the thread that raised it; and C's `abort`, which is none
//! there, and which crash-handler gives as one.

use std::{
    ffi::c_void,
    os::windows::io::AsRawHandle,
    ptr::{null, null_mut},
};

use crash_handler::{CrashContext, ExceptionCode};

use super::{Name, carries};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn RtlPcToFileHeader(address: *const c_void, base: *mut *const c_void) -> *const c_void;
    fn GetModuleFileNameW(module: *const c_void, name: *mut u16, length: u32) -> u32;
    fn RtlLookupFunctionEntry(address: u64, base: *mut u64, history: *mut c_void) -> *const Function;
    fn RtlVirtualUnwind(
        handler: u32,
        base: u64,
        address: u64,
        function: *const Function,
        context: *mut c_void,
        data: *mut *const c_void,
        frame: *mut u64,
        pointers: *mut c_void,
    ) -> *const c_void;
    fn WriteFile(file: *const c_void, bytes: *const u8, length: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
}

/// A function as the module that holds it lists it: where it starts, from the module's base.
#[repr(C)]
struct Function {
    start: u32,
}

/// Nothing: Windows' C++ library writes no sentence when an exception is caught by nobody.
pub fn prepare() {}

#[cfg(feature = "whisper")]
pub(super) use super::unsaid as engine_aborts;

/// An exception of C++ (`throw`) nobody caught.
const THROWN: u32 = 0xe06d_7363;
const HEAP_CORRUPTED: u32 = 0xc000_0374;

pub fn cause(context: &CrashContext) -> (&'static str, u64) {
    let code = context.exception_code as u32;
    let made_up = [ExceptionCode::Abort, ExceptionCode::Purecall, ExceptionCode::InvalidParameter];
    let kind = match code {
        // A wrong address, a page that could not be read, a stack that is full, a heap found damaged.
        0xc000_0005 | 0xc000_0006 | 0xc000_00fd | HEAP_CORRUPTED => "memory",
        0xc000_001d | 0xc000_0096 => "instruction",
        0xc000_008c..=0xc000_0095 => "arithmetic",
        0x8000_0003 => "trap",
        THROWN => "abort",
        _ if made_up.into_iter().any(|made| made as u32 == code) => "abort",
        _ => "other",
    };
    (kind, code.into())
}

pub fn address(context: &CrashContext, kind: &str) -> Option<usize> {
    // SAFETY: Windows' own record of the exception, whole while it is handled.
    let raised = unsafe { (*(*context.exception_pointers).ExceptionRecord).ExceptionAddress as usize };
    if kind == "abort" || context.exception_code as u32 == HEAP_CORRUPTED {
        caller(context)
    } else {
        Some(raised)
    }
}

/// Where the abort was asked: the first call met past the system's libraries and what only carries an
/// abort. C's own `abort` is in this program where its library is (`+crt-static`, the voices).
fn caller(context: &CrashContext) -> Option<usize> {
    unsafe extern "C" {
        fn abort() -> !;
        fn _CxxThrowException(object: *mut c_void, kind: *mut c_void) -> !;
    }
    let carriers = [abort as *const () as usize, _CxxThrowException as *const () as usize, engine()].map(start);
    // SAFETY: a copy of the registers as Windows gave them, unwound a call at a time by Windows itself.
    unsafe {
        let mut registers = std::ptr::read((*context.exception_pointers).ContextRecord);
        let mut carried = false;
        for _ in 0..128 {
            let address = registers.Rip as usize;
            if address == 0 {
                return None;
            }
            // Where a call returns to is past it: the address before is in the call.
            let address = address - 1;
            let function = start(address);
            if function.is_some() && carriers.contains(&function) || module(address).is_some_and(|(name, _)| carries(&name)) {
                carried = true;
            } else if carried {
                return Some(address);
            }
            let mut base = 0;
            let listed = RtlLookupFunctionEntry(registers.Rip, &mut base, null_mut());
            if listed.is_null() {
                // A function that calls none is not listed: where it returns to is on top of the stack.
                registers.Rip = *(registers.Rsp as *const u64);
                registers.Rsp += 8;
            } else {
                let (mut data, mut frame) = (null(), 0);
                RtlVirtualUnwind(
                    0,
                    base,
                    registers.Rip,
                    listed,
                    (&raw mut registers).cast(),
                    &mut data,
                    &mut frame,
                    null_mut(),
                );
            }
        }
    }
    None
}

/// ggml's own abort, which every check of whisper.cpp ends in.
fn engine() -> usize {
    #[cfg(feature = "whisper")]
    return whisper_rs::whisper_rs_sys::ggml_abort as *const () as usize;
    #[cfg(not(feature = "whisper"))]
    return 0;
}

/// Where the function that holds an address starts.
fn start(address: usize) -> Option<usize> {
    let mut base = 0;
    // SAFETY: reads what the modules list; the entry lives as long as its module.
    unsafe { RtlLookupFunctionEntry(address as u64, &mut base, null_mut()).as_ref() }
        .map(|function| base as usize + function.start as usize)
}

pub fn module(address: usize) -> Option<(Name, usize)> {
    let mut base = null();
    let mut path = [0u16; 512];
    // SAFETY: a path of the length said, at most.
    let length = unsafe {
        if RtlPcToFileHeader(address as *const c_void, &mut base).is_null() {
            return None;
        }
        GetModuleFileNameW(base, path.as_mut_ptr(), path.len() as u32)
    };
    let mut name = Name::new();
    for unit in path.iter().take(length as usize) {
        name.path(u8::try_from(*unit).unwrap_or(b'_'));
    }
    Some((name, base as usize))
}

pub fn write(line: &[u8]) {
    let mut written = 0;
    // SAFETY: the bytes given, once; a stream that is closed takes nothing.
    unsafe {
        WriteFile(
            std::io::stderr().as_raw_handle(),
            line.as_ptr(),
            line.len() as u32,
            &mut written,
            null_mut(),
        )
    };
}
