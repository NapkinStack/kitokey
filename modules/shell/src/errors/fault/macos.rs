//! macOS: an exception of Mach, handled by a thread of crash-handler's while every other one is held. One of them may
//! hold the loader's lock, so each module is written as it is loaded. An abort is no exception of Mach: its signal is
//! handled here, on the thread that asked it, whose stack is read through the kernel, which refuses a wrong address.

use std::{
    ffi::{CStr, c_char, c_void},
    fs::File,
    io::{self, Write as _},
};

use crash_handler::{CrashContext, ExceptionType};
use mach2::{
    kern_return::KERN_SUCCESS, structs::arm_thread_state64_t, thread_act::thread_get_state, thread_status::ARM_THREAD_STATE64,
    traps::mach_task_self, vm::mach_vm_read_overwrite,
};

use super::End;

unsafe extern "C" {
    fn _dyld_register_func_for_add_image(added: extern "C" fn(*const c_void, isize));
    fn getsegmentdata(module: *const c_void, segment: *const c_char, size: *mut libc::c_ulong) -> *const u8;
}

pub fn prepare() {
    // SAFETY: called at once for each module already loaded, then for each one to come, for as long as the program lives.
    unsafe { _dyld_register_func_for_add_image(added) };
}

extern "C" fn added(module: *const c_void, _slide: isize) {
    let Some(mut file) = super::FILE.get() else { return };
    let start = module as usize;
    // SAFETY: the loader gives a module it holds, and its path, a text that ends with its nul, lives as long.
    let (length, path) = unsafe {
        let mut length = 0;
        getsegmentdata(module, c"__TEXT".as_ptr(), &mut length);
        let mut found: libc::Dl_info = std::mem::zeroed();
        if libc::dladdr(module, &mut found) == 0 || found.dli_fname.is_null() {
            return;
        }
        (length as usize, CStr::from_ptr(found.dli_fname))
    };
    let line = format!("{start:x}-{:x} r-xp 0 0 0 {}\n", start + length, path.to_string_lossy());
    let _ = file.write_all(line.as_bytes());
}

/// Takes the abort's signal from crash-handler (0.8.1): its own hands it to its thread and waits on a parking_lot
/// condition, which takes memory the first time — a program that aborts in its allocator may never end.
pub fn watch_aborts() -> io::Result<()> {
    // SAFETY: `on_abort` takes no memory and no lock; the system's own action comes back as it is called.
    let set = unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_abort as *const () as usize;
        action.sa_flags = libc::SA_SIGINFO | libc::SA_RESETHAND;
        libc::sigaction(libc::SIGABRT, &action, std::ptr::null_mut())
    };
    if set == 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

extern "C" fn on_abort(signal: libc::c_int, _: *mut libc::siginfo_t, context: *mut c_void) {
    // SAFETY: the system gives a signal's handler the state its thread was in, for as long as it runs.
    let frame = unsafe { (*(*context.cast::<libc::ucontext_t>()).uc_mcontext).__ss.__fp };
    super::write_stopped(End::Signal(signal), |calls| walked(frame as usize, calls));
    // SAFETY: held until this returns, then the program ends by it, as without this.
    unsafe { libc::raise(signal) };
}

/// Written as they were loaded.
pub fn modules(_file: &File, _calls: &[usize]) {}

/// The signal the system ends the program with: Mach's own numbers are others.
pub fn end(context: &CrashContext) -> End {
    let is = |kind: ExceptionType| context.exception.is_some_and(|exception| exception.kind == kind as u32);
    End::Signal(if is(ExceptionType::BadAccess) {
        libc::SIGSEGV
    } else if is(ExceptionType::BadInstruction) {
        libc::SIGILL
    } else if is(ExceptionType::Arithmetic) {
        libc::SIGFPE
    } else if is(ExceptionType::Breakpoint) {
        libc::SIGTRAP
    } else {
        libc::SIGSYS
    })
}

/// The address that faulted.
pub fn calls<'a>(context: &CrashContext, calls: &'a mut [usize]) -> &'a [usize] {
    let mut state = arm_thread_state64_t::new();
    let mut count = arm_thread_state64_t::count();
    // SAFETY: a state of the size said, of a thread that is held.
    let read = unsafe { thread_get_state(context.thread, ARM_THREAD_STATE64, (&raw mut state).cast(), &mut count) };
    if read != KERN_SUCCESS {
        return &[];
    }
    super::one(calls, state.__pc as usize)
}

/// The calls that led to `frame`, the innermost first.
fn walked(mut frame: usize, calls: &mut [usize]) -> &[usize] {
    let mut length = 0;
    for call in calls.iter_mut() {
        let Some([next, back]) = words(frame) else { break };
        // A system's library signs where it returns to: the address is the low 47 bits.
        *call = back & 0x7fff_ffff_ffff;
        length += 1;
        frame = next;
    }
    calls.get(..length).unwrap_or_default()
}

/// Two words of this program's memory, or nothing where there is none.
fn words(address: usize) -> Option<[usize; 2]> {
    let mut words = [0usize; 2];
    let size = size_of_val(&words) as u64;
    let mut read = 0;
    // SAFETY: the kernel copies as much as `words` holds, and refuses an address the program does not hold.
    let copied = unsafe { mach_vm_read_overwrite(mach_task_self(), address as u64, size, (&raw mut words) as u64, &mut read) };
    (copied == KERN_SUCCESS && read == size).then_some(words)
}
