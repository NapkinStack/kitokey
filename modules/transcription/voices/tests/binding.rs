//! The binding to sherpa-onnx links and answers on this system (D199's first day): on a meeting
//! ready to be told, models that do not exist are refused by sherpa-onnx itself, in its own words,
//! not a crash, and nothing is written. It says the version it was built for, and links the system's
//! own libraries alone (D244). `scripts/release.sh` ends on these tests, on the program it leaves.

use std::{ffi::OsString, fs, process::Command};

/// The program tried: the one a release leaves (`KITOKEY_VOICES_PROGRAM`), this build's when none is named.
fn program() -> OsString {
    std::env::var_os("KITOKEY_VOICES_PROGRAM").unwrap_or_else(|| env!("CARGO_BIN_EXE_kitokey-voices").into())
}

/// The version a package's build names (`KITOKEY_VERSION`), Cargo's when unset or empty: as the program reads it.
const VERSION: &str = match option_env!("KITOKEY_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

#[test]
fn it_says_the_version_it_was_built_for() {
    let out = Command::new(program()).arg("--version").output().expect("the program starts");
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("kitokey-voices {VERSION}\n"));
}

/// What the system loads with the program: sherpa-onnx and ONNX Runtime are inside, no package ships them beside it.
#[test]
fn it_links_the_systems_own_libraries_alone() {
    let libraries = linked();
    assert!(!libraries.is_empty(), "no library read");
    let others: Vec<_> = libraries.iter().filter(|library| !the_systems(library)).collect();
    assert!(others.is_empty(), "not the system's own: {others:?}");
}

/// A tool's lines on the program, its libraries one a line.
#[cfg(unix)]
fn said(tool: &str, args: &[&str]) -> Vec<String> {
    let out = Command::new(tool).args(args).arg(program()).output().unwrap();
    assert!(out.status.success(), "{tool}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|line| line.trim().to_owned())
        .collect()
}

#[cfg(target_os = "linux")]
fn linked() -> Vec<String> {
    said("ldd", &[])
}

/// The C and C++ libraries, each found.
#[cfg(target_os = "linux")]
fn the_systems(library: &str) -> bool {
    let own = [
        "linux-vdso.so",
        "/lib64/ld-linux",
        "libc.so",
        "libm.so",
        "libstdc++.so",
        "libgcc_s.so",
        "libdl.so",
        "libpthread.so",
    ];
    !library.contains("not found") && own.iter().any(|name| library.starts_with(name))
}

#[cfg(target_os = "macos")]
fn linked() -> Vec<String> {
    said("otool", &["-L"]).split_off(1)
}

#[cfg(target_os = "macos")]
fn the_systems(library: &str) -> bool {
    library.starts_with("/usr/lib/") || library.starts_with("/System/Library/")
}

/// The names in the program's import table (Microsoft's PE format, *The .idata Section*): no tool reads it on every Windows.
#[cfg(windows)]
fn linked() -> Vec<String> {
    let bytes = fs::read(program()).unwrap();
    let long = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
    let short = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()) as usize;
    let header = long(0x3c);
    let (sections, optional) = (short(header + 6), header + 24);
    let table = optional + short(header + 20);
    // Where an address of the loaded program is in its file.
    let place = |address: usize| {
        (0..sections)
            .map(|n| table + 40 * n)
            .find(|at| (long(at + 12)..long(at + 12) + long(at + 16)).contains(&address))
            .map(|at| address - long(at + 12) + long(at + 20))
            .expect("an address inside a section")
    };
    let name = |at: usize| {
        bytes[at..]
            .iter()
            .take_while(|byte| **byte != 0)
            .map(|byte| *byte as char)
            .collect()
    };
    (place(long(optional + 120))..)
        .step_by(20)
        .map(|entry| long(entry + 12))
        .take_while(|address| *address != 0)
        .map(|address| name(place(address)))
        .collect()
}

/// In System32, but for the C runtime: a person's Windows may not have it, so it is inside.
#[cfg(windows)]
fn the_systems(library: &str) -> bool {
    let library = library.to_lowercase();
    let runtime = library.starts_with("vcruntime") || library.starts_with("msvcp");
    let system = std::path::Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32");
    // `api-ms-win-…`: names Windows resolves by itself, no file of their own.
    !runtime && (library.starts_with("api-ms-win-") || system.join(&library).is_file())
}

#[test]
fn models_that_do_not_exist_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();
    fs::write(
        at.join("session.json"),
        r#"{"contract":"session-audio/v1","started":"2026-12-15T10:30:00+01:00","stopped":"2026-12-15T10:31:00+01:00"}"#,
    )
    .unwrap();
    let silence = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff\0\0\0\0";
    fs::write(at.join("me.wav"), silence).unwrap();
    fs::write(at.join("others.wav"), silence).unwrap();
    fs::write(
        at.join("transcript.jsonl"),
        "{\"type\":\"complete\",\"duration\":0.0,\"made\":\"2026-12-15T10:42:07+01:00\"}\n",
    )
    .unwrap();
    let hint = r#"{"contract":"voices/v1","hint":2}"#;
    fs::write(at.join("voices.json"), hint).unwrap();
    let out = Command::new(program())
        .arg(at)
        .args([
            "--segmentation",
            "no-such-segmentation.onnx",
            "--embedding",
            "no-such-embedding.onnx",
            "--threshold",
            "0.5",
        ])
        .env("KITOKEY_LOG", "off")
        .output()
        .expect("the program starts");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr: {stderr}");
    // sherpa-onnx's own line: the library was called, not a refusal written before it.
    assert!(stderr.contains("does not exist"), "{stderr}");
    assert!(stderr.contains("the models were refused"), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).lines().last(), Some(r#"{"event":"failed"}"#));
    assert_eq!(fs::read_to_string(at.join("voices.json")).unwrap(), hint);
}
