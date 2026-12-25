//! macOS: an exception of Mach, handled by a thread of crash-handler's while every other one is held.
//! One of them may hold the loader's lock, so the modules are listed as they are loaded, and the
//! stack of the thread that faulted is read through the kernel, which refuses a wrong address.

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

/// What crash-handler answers an abort's signal with.
static HEARD: AtomicUsize = AtomicUsize::new(0);

/// Has an abort's signal end the program, whoever sent it. crash-handler's answer, here, has the fault said then goes
/// back to the program: C's `abort` ends it by itself, but one sent from outside would be swallowed.
pub fn end_on_abort() {
    // SAFETY: the system's calls, on an action it fills; the function given lives as long as the program.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGABRT, std::ptr::null(), &mut action) == 0 {
            HEARD.store(action.sa_sigaction, Relaxed);
            action.sa_sigaction = aborted as *const () as usize;
            libc::sigaction(libc::SIGABRT, &action, std::ptr::null_mut());
        }
    }
}

unsafe extern "C" fn aborted(signal: c_int, info: *mut libc::siginfo_t, context: *mut c_void) {
    type Answer = unsafe extern "C" fn(c_int, *mut libc::siginfo_t, *mut c_void);
    // SAFETY: crash-handler's own function, kept before this one took its place, given what it was to be given. The
    // signal sent again waits for this function's end, then ends the program: calls a signal's handler may make.
    unsafe {
        std::mem::transmute::<usize, Answer>(HEARD.load(Relaxed))(signal, info, context);
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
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
        // No exception of Mach: crash-handler gives the signal, under the kind of what a program raises itself.
        kind if kind == ExceptionType::Software as u32 => return ("abort", libc::SIGABRT as u64),
        _ => "other",
    };
    (kind, exception.kind.into())
}

pub fn address(context: &CrashContext, kind: &str) -> Option<usize> {
    let mut state = arm_thread_state64_t::new();
    let mut count = arm_thread_state64_t::count();
    // SAFETY: a state of the size said, of a thread that is held.
    let read = unsafe { thread_get_state(context.thread, ARM_THREAD_STATE64, (&raw mut state).cast(), &mut count) };
    if read != KERN_SUCCESS {
        return None;
    }
    if kind == "abort" {
        match UNCAUGHT_AT.load(Relaxed) {
            0 => caller(state.__fp as usize),
            address => Some(address),
        }
    } else {
        Some(state.__pc as usize)
    }
}

/// Where the abort was asked: the first call met past what only carries an abort. The frames before
/// the system calls a signal's handler are this handler's.
fn caller(mut frame: usize) -> Option<usize> {
    let under = ASKED_UNDER.load(Relaxed);
    let mut carried = under != 0;
    if carried {
        frame = under;
    }
    for _ in 0..128 {
        let [next, back] = words(frame)?;
        // A system's library signs where it returns to: the address is the low 47 bits.
        let address = (back & 0x7fff_ffff_ffff).wrapping_sub(1);
        let (name, _) = module(address)?;
        if name.as_bytes() == b"libsystem_platform.dylib" {
            carried = true;
        } else if carried && !carries(&name) {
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
