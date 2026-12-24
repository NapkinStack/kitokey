//! A native fault in the voices program (D267): one line on the error stream says where. What that line
//! holds is held by `kitokey-transcription`'s own tests; here, that this program, too, is watched.
//! sherpa-onnx catches its own exceptions, so the fault is given from outside.
#![cfg(unix)]

use std::{
    net::TcpListener,
    os::unix::process::ExitStatusExt,
    path::Path,
    process::{Command, Stdio},
};

#[test]
fn a_signal_that_stops_the_voices_program_is_said_in_one_line() {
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
    // An abort alone: a SEGV sent, not met, is swallowed by the handler Rust's own library installs.
    let kill = Command::new("kill").args(["-s", "ABRT", &program.id().to_string()]).status();
    assert!(kill.unwrap().success());
    let output = program.wait_with_output().unwrap();
    let err = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<_> = err.lines().filter(|line| !line.is_empty()).collect();
    let [line] = lines[..] else {
        panic!("one line was expected: {err}")
    };
    assert!(line.starts_with("kitokey-fault: 1 kind=abort code=0x6 module="), "{line}");
    assert!(!line.contains("zirconium") && !line.contains('/'), "{line}");
    assert_eq!(output.status.signal(), Some(6));
    #[cfg(target_os = "linux")]
    assert!(!output.status.core_dumped(), "the system took the program's memory");
}
