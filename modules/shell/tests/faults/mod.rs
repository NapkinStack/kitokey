//! A native fault provoked in a process of its own, a test program started again under the name of Kitokey's, and what
//! the next start reads of it (D261).

use std::{
    fs,
    process::{Command, ExitStatus, Output},
};

use kitokey_shell::errors::{
    Seen,
    running::{Run, Stopped},
};

/// Names the fault the process started again provokes, and the folder it runs in.
pub const PROVOKED: &str = "KITOKEY_TEST_FAULT";
pub const FOLDER: &str = "KITOKEY_TEST_FOLDER";
pub const PROGRAM: &str = if cfg!(windows) { "kitokey.exe" } else { "kitokey" };
/// It stands for what a person says, held in the memory of the program that faults.
pub const MARK: &str = "zirconium-perroquet";
/// How a program ends whose handler took memory once it was broken.
pub const TOOK_MEMORY: i32 = 77;

/// Reads an address no program holds, as a driver would.
#[inline(never)]
pub unsafe fn wrong_address() {
    let nowhere = std::hint::black_box(16 as *const u64);
    std::hint::black_box(unsafe { nowhere.read_volatile() });
}

/// Aborts as a C++ library does, by C's own `abort`.
#[inline(never)]
pub unsafe fn engine_aborts() {
    unsafe extern "C" {
        fn abort() -> !;
    }
    unsafe { abort() }
}

/// Where a function of this program is from the start of its file.
#[cfg(unix)]
pub fn offset(function: unsafe fn()) -> usize {
    let mut found: libc::Dl_info = unsafe { std::mem::zeroed() };
    assert_ne!(unsafe { libc::dladdr(function as *const _, &mut found) }, 0);
    function as usize - found.dli_fbase as usize
}

#[cfg(windows)]
pub fn offset(function: unsafe fn()) -> usize {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> usize;
    }
    function as usize - unsafe { GetModuleHandleW(std::ptr::null()) }
}

/// A run that does `fault` in `folder`, under the name of Kitokey's own program: a report says no other's.
pub fn provokes(fault: &str) -> (tempfile::TempDir, Output) {
    let this = std::env::current_exe().unwrap();
    let folder = tempfile::tempdir_in(this.parent().unwrap()).unwrap();
    let program = folder.path().join(PROGRAM);
    // Linked, macOS may give it any name its file has: this test program's, or another run's. Copied, Linux may refuse
    // to start it while another test's fork still holds it open for writing ("Text file busy").
    if cfg!(target_os = "macos") {
        fs::copy(this, &program).unwrap();
    } else {
        fs::hard_link(this, &program).unwrap();
    }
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
pub fn faulted(fault: &str) -> (Seen, Output) {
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

/// It ended as it would have, unwatched, and the report says so.
pub fn ended(seen: &Seen, status: ExitStatus, signal: i32, exception: u32) {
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
