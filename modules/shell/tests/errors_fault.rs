//! A native fault of Kitokey itself (D261): its place is read at the next start, nothing of its memory is written, and
//! it ends as it would have. Each fault is provoked in a process of its own: this file's, started again.

use std::{
    alloc::{GlobalAlloc, Layout, System},
    fs,
    path::Path,
    process::{Command, ExitStatus, Output},
    sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst},
};

use kitokey_shell::errors::{
    Seen,
    running::{self, Run, Stopped},
};

/// Names the fault the process started again provokes, and the folder it runs in.
const PROVOKED: &str = "KITOKEY_TEST_FAULT";
const FOLDER: &str = "KITOKEY_TEST_FOLDER";
const PROGRAM: &str = if cfg!(windows) { "kitokey.exe" } else { "kitokey" };
/// It stands for what a person says, held in the memory of the program that faults.
const MARK: &str = "zirconium-perroquet";

/// From here on the program is broken: a handler that takes memory ends it with this code, on any thread but the test
/// harness's, which may still be settling to wait.
static BROKEN: AtomicBool = AtomicBool::new(false);
const TOOK_MEMORY: i32 = 77;

/// The test harness's thread, the program's first to take memory: the test, and so the fault, is on another.
static HARNESS: AtomicUsize = AtomicUsize::new(0);

/// A number of the thread's own, had without taking memory.
fn thread() -> usize {
    thread_local!(static HERE: u8 = const { 0 });
    HERE.with(|here| std::ptr::from_ref(here) as usize)
}

struct Watched;

#[global_allocator]
static MEMORY: Watched = Watched;

// SAFETY: the system's own allocator, but for a program that is ending.
unsafe impl GlobalAlloc for Watched {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let harness = HARNESS.compare_exchange(0, thread(), SeqCst, SeqCst).unwrap_or_else(|first| first);
        if harness != thread() && BROKEN.swap(false, SeqCst) {
            std::process::exit(TOOK_MEMORY);
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, memory: *mut u8, layout: Layout) {
        unsafe { System.dealloc(memory, layout) }
    }
}

#[test]
#[ignore = "faults: started by the tests of this file, in a process of its own"]
fn provoked() {
    let (Ok(fault), Ok(folder)) = (std::env::var(PROVOKED), std::env::var(FOLDER)) else {
        return;
    };
    let folder = Path::new(&folder);
    let held = std::hint::black_box(format!("{MARK} {}", std::process::id()));
    running::watch(folder);
    let function = match fault.as_str() {
        "abort" => engine_aborts,
        "stack" => stack_filled,
        "panic" => panics_with_no_way_out,
        _ => wrong_address,
    } as unsafe fn();
    fs::write(folder.join("function"), offset(function).to_string()).unwrap();
    assert_ne!(HARNESS.load(SeqCst), thread(), "a fault on the harness's thread is not watched");
    BROKEN.store(true, SeqCst);
    match fault.as_str() {
        "memory" | "abort" | "stack" => unsafe { function() },
        // Rust takes memory to say a panic, before anything is broken.
        "panic" => {
            BROKEN.store(false, SeqCst);
            unsafe { function() }
        }
        "thread" => {
            BROKEN.store(false, SeqCst);
            let faults = || {
                BROKEN.store(true, SeqCst);
                unsafe { wrong_address() }
            };
            std::thread::spawn(faults).join().unwrap();
        }
        other => panic!("no such fault: {other}"),
    }
    std::hint::black_box(held);
}

/// Reads an address no program holds, as a driver would.
#[inline(never)]
unsafe fn wrong_address() {
    let nowhere = std::hint::black_box(16 as *const u64);
    std::hint::black_box(unsafe { nowhere.read_volatile() });
}

/// Aborts as a C++ library does, by C's own `abort`.
#[inline(never)]
unsafe fn engine_aborts() {
    unsafe extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

/// Panics where C called it: Rust cannot unwind, and aborts.
#[inline(never)]
unsafe fn panics_with_no_way_out() {
    extern "C" fn called_by_c() {
        panic!("{MARK}");
    }
    called_by_c();
}

/// Calls itself until its stack is full.
#[inline(never)]
#[allow(unconditional_recursion)]
unsafe fn stack_filled() {
    let held = std::hint::black_box([0u8; 256]);
    unsafe { stack_filled() };
    std::hint::black_box(held);
}

/// Where a function of this program is from the start of its file.
#[cfg(unix)]
fn offset(function: unsafe fn()) -> usize {
    let mut found: libc::Dl_info = unsafe { std::mem::zeroed() };
    assert_ne!(unsafe { libc::dladdr(function as *const _, &mut found) }, 0);
    function as usize - found.dli_fbase as usize
}

#[cfg(windows)]
fn offset(function: unsafe fn()) -> usize {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> usize;
    }
    function as usize - unsafe { GetModuleHandleW(std::ptr::null()) }
}

/// A run that does `fault` in `folder`, under the name of Kitokey's own program: a report says no other's.
fn provokes(fault: &str) -> (tempfile::TempDir, Output) {
    let this = std::env::current_exe().unwrap();
    let folder = tempfile::tempdir_in(this.parent().unwrap()).unwrap();
    let program = folder.path().join(PROGRAM);
    fs::hard_link(this, &program).unwrap();
    let output = Command::new(program)
        .args(["provoked", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
        .env(PROVOKED, fault)
        .env(FOLDER, folder.path())
        .output()
        .unwrap();
    assert_ne!(output.status.code(), Some(TOOK_MEMORY), "{fault}: the handler took memory");
    (folder, output)
}

/// What the next start says of a run that did `fault`, how that run ended, and whether its place is where it was made.
fn faulted(fault: &str) -> (Seen, Output) {
    let (folder, output) = provokes(fault);
    let file = folder.path().join("running");
    let left = String::from_utf8_lossy(&fs::read(&file).unwrap()).into_owned();
    assert!(!left.contains(MARK), "{left}");
    let Stopped { version, seen } = Run::begin(&file, "another", None).unwrap().1.expect(&left);
    assert_eq!(version, kitokey_shell::VERSION);
    let (module, at) = seen.place.as_deref().expect(&left).rsplit_once("+0x").unwrap();
    assert_eq!(module, PROGRAM, "{fault}");
    let function: usize = fs::read_to_string(folder.path().join("function")).unwrap().parse().unwrap();
    let at = usize::from_str_radix(at, 16).unwrap();
    assert!(
        (function..function + 512).contains(&at),
        "{fault}: {at:#x} is not in the function at {function:#x}"
    );
    (seen, output)
}

#[test]
fn a_wrong_address_is_said_at_the_next_start_with_its_place() {
    for fault in ["memory", "thread"] {
        let (seen, output) = faulted(fault);
        assert_eq!(seen.code, "fault.memory", "{fault}");
        ended(&seen, output.status, 11, 0xc000_0005);
    }
}

#[test]
fn an_abort_is_said_where_it_was_asked_not_in_the_systems_library() {
    let (seen, output) = faulted("abort");
    assert_eq!(seen.code, "fault.abort");
    ended(&seen, output.status, 6, 0xc000_0409);
}

/// Its panic was reported as it happened: neither Rust's last word nor the abort is a second error, in the same session too.
#[test]
fn a_panic_that_cannot_unwind_is_one_report_not_two() {
    let (folder, output) = provokes("panic");
    assert!(!output.status.success(), "{}", output.status);
    let reports = fs::read_to_string(folder.path().join("reports.json")).unwrap();
    assert_eq!(reports.matches(r#""panic""#).count(), 1, "{reports}");
    assert!(reports.contains("errors_fault.rs:") && !reports.contains(MARK), "{reports}");
    let file = folder.path().join("running");
    let left = String::from_utf8_lossy(&fs::read(&file).unwrap()).into_owned();
    // Windows ends an abort of Rust's at once: no handler is told of it.
    assert_eq!(left.contains("\nstopped "), cfg!(unix), "{left}");
    let session = left.lines().find_map(|line| line.strip_prefix("session "));
    assert!(session.is_some(), "{left}");
    // What Windows leaves, on each system.
    let unsaid = left.split("\nstopped ").next().unwrap();
    for left in [&left, unsaid] {
        fs::write(&file, left).unwrap();
        assert_eq!(Run::begin(&file, kitokey_shell::VERSION, session).unwrap().1, None, "{left}");
    }
}

/// What watched before still has its turn: Rust's own word of a full stack, and the abort it ends in.
#[cfg(target_os = "linux")]
#[test]
fn a_full_stack_is_said_with_its_place_and_ends_as_rust_ends_it() {
    let (seen, output) = faulted("stack");
    assert_eq!((seen.code.as_str(), seen.ended.as_str()), ("fault.memory", "signal 11"));
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("has overflowed its stack"), "{said}");
    assert_eq!(std::os::unix::process::ExitStatusExt::signal(&output.status), Some(6), "{said}");
}

/// It ended as it would have, unwatched, and the report says so.
fn ended(seen: &Seen, status: ExitStatus, signal: i32, exception: u32) {
    #[cfg(unix)]
    {
        let _ = exception;
        assert_eq!(std::os::unix::process::ExitStatusExt::signal(&status), Some(signal), "{status}");
        assert_eq!(seen.ended, format!("signal {signal}"));
    }
    #[cfg(windows)]
    {
        let _ = signal;
        assert_eq!(status.code().unwrap() as u32, exception, "{status}");
        assert_eq!(seen.ended, format!("exception {exception:#x}"));
    }
}
