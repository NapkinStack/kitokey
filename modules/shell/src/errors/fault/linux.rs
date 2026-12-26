//! Linux: a signal, handled on the thread that faulted.

use std::{ffi::c_void, fs::File, io::Write as _};

use crash_handler::CrashContext;

use super::End;

unsafe extern "C" {
    fn backtrace(calls: *mut *mut c_void, length: libc::c_int) -> libc::c_int;
}

/// Asked once before any fault: the first call loads the unwinder, which takes memory.
pub fn prepare() {
    walked(&mut [0; 4]);
}

pub fn end(context: &CrashContext) -> End {
    End::Signal(context.siginfo.ssi_signo as i32)
}

/// An abort's calls, or the address that faulted.
pub fn calls<'a>(context: &CrashContext, calls: &'a mut [usize]) -> &'a [usize] {
    if context.siginfo.ssi_signo as i32 == libc::SIGABRT {
        return walked(calls);
    }
    #[cfg(target_arch = "x86_64")]
    let address = context.context.uc_mcontext.gregs[libc::REG_RIP as usize] as usize;
    #[cfg(target_arch = "aarch64")]
    let address = context.context.uc_mcontext.pc as usize;
    super::one(calls, address)
}

fn walked(calls: &mut [usize]) -> &[usize] {
    // SAFETY: as many addresses as `calls` holds, at most.
    let length = unsafe { backtrace(calls.as_mut_ptr().cast(), calls.len() as libc::c_int) };
    calls.get(..length.max(0) as usize).unwrap_or_default()
}

/// The kernel's own list, copied by calls a signal's handler may make.
pub fn modules(mut file: &File, _calls: &[usize]) {
    // SAFETY: a file opened, read into a buffer of the length said, and closed.
    unsafe {
        let maps = libc::open(c"/proc/self/maps".as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC);
        let mut bytes = [0u8; 1024];
        while let Ok(read @ 1..) = usize::try_from(libc::read(maps, bytes.as_mut_ptr().cast(), bytes.len())) {
            let _ = file.write_all(bytes.get(..read).unwrap_or_default());
        }
        libc::close(maps);
    }
}
