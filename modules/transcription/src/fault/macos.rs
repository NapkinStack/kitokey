//! macOS: an exception of Mach, handled by a thread of crash-handler's while every other one is held.
//! One of them may hold the loader's lock, so the modules are listed as they are loaded, and the
//! stack of the thread that faulted is read through the kernel, which refuses a wrong address. An abort is no exception
//! of Mach: its signal is handled here, on the thread that asked it.

use std::{
    ffi::{CStr, c_char, c_int, c_void},
    sync::atomic::{AtomicPtr, AtomicUsize, Ordering::Relaxed},
};

use crash_handler::{CrashContext, ExceptionType};
use mach2::{
    kern_return::KERN_SUCCESS, structs::arm_thread_state64_t, thread_act::thread_get_state, thread_status::ARM_THREAD_STATE64,
    traps::mach_task_self, vm::mach_vm_read_overwrite,
};

use super::{Name, carries, unwound};

pub fn prepare() {
    unsafe extern "C" {
        #[link_name = "_ZSt13set_terminatePFvvE"]
        fn set_terminate(handler: extern "C" fn()) -> *const c_void;
        fn _dyld_register_func_for_add_image(added: extern "C" fn(*const Header, isize));
    }
    // SAFETY: the functions given live as long as the program. The first is called at once for
    // each module already loaded, then for each one to come.
    unsafe {
        _dyld_register_func_for_add_image(added);
        // An exception of C++ nobody caught is an abort, without the library's sentence, which may name a file.
        set_terminate(uncaught);
    }
}

/// Takes the abort's signal from crash-handler (0.8.1): its own hands it to its thread and waits on a parking_lot
/// condition, which takes memory the first time — a program that aborts in its allocator may never end.
pub fn watch_aborts() {
    // SAFETY: `aborted` takes no memory and no lock; the system's own action comes back as it is called.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = aborted as *const () as usize;
        action.sa_flags = libc::SA_SIGINFO | libc::SA_RESETHAND;
        libc::sigaction(libc::SIGABRT, &action, std::ptr::null_mut());
    }
}

extern "C" fn aborted(signal: c_int, _: *mut libc::siginfo_t, context: *mut c_void) {
    // SAFETY: the system gives a signal's handler the state its thread was in, for as long as it runs.
    let frame = unsafe { (*(*context.cast::<libc::ucontext_t>()).uc_mcontext).__ss.__fp };
    super::say("abort", signal as u64, || match UNCAUGHT_AT.load(Relaxed) {
        0 => caller(frame as usize),
        address => Some(address),
    });
    // SAFETY: held until this returns, then the program ends by it, whoever sent the first.
    unsafe { libc::raise(signal) };
}

/// A module as `mach-o/loader.h` has it, its commands behind it.
#[repr(C)]
struct Header {
    magic: u32,
    processor: [u32; 2],
    kind: u32,
    commands: u32,
    commands_size: u32,
    flags: [u32; 2],
}

/// `segment_command_64`, up to its size in memory.
#[repr(C)]
struct Segment {
    command: u32,
    size: u32,
    name: [u8; 16],
    address: u64,
    length: u64,
}

const SEGMENT: u32 = 0x19;

struct Module {
    start: AtomicUsize,
    length: AtomicUsize,
    path: AtomicPtr<c_char>,
}

/// The modules loaded: a program that computes on the graphics card has some hundreds.
static MODULES: [Module; 4096] = [const {
    Module {
        start: AtomicUsize::new(0),
        length: AtomicUsize::new(0),
        path: AtomicPtr::new(std::ptr::null_mut()),
    }
}; 4096];
static LOADED: AtomicUsize = AtomicUsize::new(0);

extern "C" fn added(header: *const Header, _slide: isize) {
    // SAFETY: the loader gives a module it holds whole, its commands one after the other behind its header.
    unsafe {
        let mut command = header.add(1).cast::<Segment>();
        let mut length = 0;
        for _ in 0..(*header).commands {
            if (*command).command == SEGMENT && (*command).name.starts_with(b"__TEXT\0") {
                length = (*command).length as usize;
            }
            command = command.byte_add((*command).size as usize);
        }
        let mut found: libc::Dl_info = std::mem::zeroed();
        if libc::dladdr(header.cast(), &mut found) == 0 {
            return;
        }
        if let Some(module) = MODULES.get(LOADED.fetch_add(1, Relaxed)) {
            module.path.store(found.dli_fname.cast_mut(), Relaxed);
            module.length.store(length, Relaxed);
            module.start.store(header as usize, Relaxed);
        }
    }
}

pub fn module(address: usize) -> Option<(Name, usize)> {
    let module = MODULES.iter().take(LOADED.load(Relaxed)).find(|module| {
        let start = module.start.load(Relaxed);
        start != 0 && (start..start + module.length.load(Relaxed)).contains(&address)
    })?;
    let mut name = Name::new();
    // SAFETY: the loader's own text, kept while the module is.
    let path = unsafe { CStr::from_ptr(module.path.load(Relaxed)) };
    path.to_bytes().iter().for_each(|byte| name.path(*byte));
    Some((name, module.start.load(Relaxed)))
}

/// The frame an abort was asked under, by the one of ours that aborts: 0 when another asked it.
static ASKED_UNDER: AtomicUsize = AtomicUsize::new(0);

/// Where an exception nobody caught ended the program: 0 when none did. Told by the unwinder, on the thread that threw:
/// `std::terminate` keeps no frame of its own there, and a walk of the frames alone misses who called it.
static UNCAUGHT_AT: AtomicUsize = AtomicUsize::new(0);

/// This function's own frame: where its caller's is kept, then where it returns.
macro_rules! frame {
    () => {{
        let frame: *const usize;
        // SAFETY: reads the register every function of an Apple computer keeps for it.
        unsafe { std::arch::asm!("mov {}, x29", out(reg) frame) };
        frame
    }};
}

extern "C" fn uncaught() {
    ASKED_UNDER.store(frame!() as usize, Relaxed);
    // No function of ours is told by its start: Apple's linker merges what it keeps of neighbours that unwind alike.
    UNCAUGHT_AT.store(unwound(|_| false).unwrap_or(0), Relaxed);
    // SAFETY: ends the program.
    unsafe { libc::abort() }
}

/// ggml's abort calls this in place of writing its own sentence, then aborts: its own frame is the one kept.
#[cfg(feature = "whisper")]
pub unsafe extern "C" fn engine_aborts(_sentence: *const c_char) {
    let frame = frame!();
    // SAFETY: a frame starts with where its caller's is.
    ASKED_UNDER.store(unsafe { *frame }, Relaxed);
}

pub fn cause(context: &CrashContext) -> (&'static str, u64) {
    let Some(exception) = context.exception else { return ("other", 0) };
    let kind = match exception.kind {
        kind if kind == ExceptionType::BadAccess as u32 => "memory",
        kind if kind == ExceptionType::BadInstruction as u32 => "instruction",
        kind if kind == ExceptionType::Arithmetic as u32 => "arithmetic",
        kind if kind == ExceptionType::Breakpoint as u32 => "trap",
        _ => "other",
    };
    (kind, exception.kind.into())
}

pub fn address(context: &CrashContext, _kind: &str) -> Option<usize> {
    let mut state = arm_thread_state64_t::new();
    let mut count = arm_thread_state64_t::count();
    // SAFETY: a state of the size said, of a thread that is held.
    let read = unsafe { thread_get_state(context.thread, ARM_THREAD_STATE64, (&raw mut state).cast(), &mut count) };
    (read == KERN_SUCCESS).then_some(state.__pc as usize)
}

/// Where the abort was asked: the first call met, from `frame` or the frame it was asked under, that does not only
/// carry it.
fn caller(mut frame: usize) -> Option<usize> {
    let under = ASKED_UNDER.load(Relaxed);
    if under != 0 {
        frame = under;
    }
    for _ in 0..128 {
        let [next, back] = words(frame)?;
        // A system's library signs where it returns to: the address is the low 47 bits.
        let address = (back & 0x7fff_ffff_ffff).wrapping_sub(1);
        let (name, _) = module(address)?;
        if !carries(&name) {
            return Some(address);
        }
        frame = next;
    }
    None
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

pub fn write(line: &[u8]) {
    // SAFETY: the bytes given, once; a stream that is closed takes nothing.
    unsafe { libc::write(libc::STDERR_FILENO, line.as_ptr().cast(), line.len()) };
}
