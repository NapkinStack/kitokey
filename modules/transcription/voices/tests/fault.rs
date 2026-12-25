//! A native fault in the voices program (D267): one line on the error stream says where. What that line
//! holds is held by `kitokey-transcription`'s own tests; here, that this program, too, is watched.
//! sherpa-onnx catches its own exceptions, so the fault is given from outside.

use std::{
    net::TcpListener,
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
};

/// An abort alone: a SEGV sent, not met, is swallowed by the handler Rust's own library installs.
#[cfg(unix)]
fn stop(program: &Child) {
    let kill = Command::new("kill").args(["-s", "ABRT", &program.id().to_string()]).status();
    assert!(kill.unwrap().success());
}

/// Windows has no signal to send: a thread started in the program on the system's own breakpoint, which nobody handles.
/// The system's libraries are loaded at one address in every program, so this one's address of it is the other's.
#[cfg(windows)]
fn stop(program: &Child) {
    use std::{ffi::c_void, os::windows::io::AsRawHandle, ptr::null};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleA(name: *const i8) -> *const c_void;
        fn GetProcAddress(module: *const c_void, name: *const i8) -> *const c_void;
        fn CreateRemoteThread(
            program: *const c_void,
            security: *const c_void,
            stack: usize,
            start: *const c_void,
            given: *const c_void,
            flags: u32,
            id: *mut u32,
        ) -> *const c_void;
    }
    let mut id = 0;
    // SAFETY: names that end with a zero, and a function the program has, in a process this test started.
    let thread = unsafe {
        let start = GetProcAddress(GetModuleHandleA(c"kernelbase.dll".as_ptr()), c"DebugBreak".as_ptr());
        assert!(!start.is_null(), "no DebugBreak: {}", std::io::Error::last_os_error());
        CreateRemoteThread(program.as_raw_handle(), null(), 0, start, null(), 0, &mut id)
    };
    assert!(!thread.is_null(), "no thread: {}", std::io::Error::last_os_error());
}

#[cfg(unix)]
const SAID: &str = "kitokey-fault: 1 kind=abort code=0x6 module=";
#[cfg(windows)]
const SAID: &str = "kitokey-fault: 1 kind=trap code=0x80000003 module=kernelbase.dll offset=0x";

/// The program ended as it would have, unwatched.
fn ended(status: ExitStatus) {
    #[cfg(unix)]
    assert_eq!(std::os::unix::process::ExitStatusExt::signal(&status), Some(6));
    #[cfg(target_os = "linux")]
    assert!(
        !std::os::unix::process::ExitStatusExt::core_dumped(&status),
        "the system took the program's memory"
    );
    #[cfg(windows)]
    assert_eq!(status.code().unwrap() as u32, 0x8000_0003);
}

#[test]
fn a_fault_that_stops_the_voices_program_is_said_in_one_line() {
    // A service that takes the call and never answers: the program waits there, watched.
    let service = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/v1", service.local_addr().unwrap());
    let program = Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
        .args(["--test", "--provider", &address, "--model", "zirconium"])
        .env("KITOKEY_LOG_DIR", Path::new(env!("CARGO_TARGET_TMPDIR")).join("logs"))
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _called = service.accept().unwrap();
    stop(&program);
    let output = program.wait_with_output().unwrap();
    let err = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<_> = err.lines().filter(|line| !line.is_empty()).collect();
    let [line] = lines[..] else {
        panic!("one line was expected: {err}")
    };
    // Windows names its library in the letters of its file: KERNELBASE.dll.
    assert!(line.to_lowercase().starts_with(SAID), "{line}");
    assert!(!line.contains("zirconium") && !line.contains(['/', '\\']), "{line}");
    ended(output.status);
}
