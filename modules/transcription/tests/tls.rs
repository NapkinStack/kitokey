//! On macOS, HTTPS through the system's TLS (D140, the decider on 2026-12-19): Security.framework, by
//! ureq's native-tls, and the system's trusted roots, so that the Mac App Store's export compliance is
//! answered « no non-exempt encryption ». Neither rustls nor ring is linked into the program built for
//! the Mac; Linux and Windows keep rustls. Both programs of the module are held to it: the
//! transcription's, and the voices' (`voices/`, its own Cargo.lock, ADR-0023), which reaches HTTPS through
//! this crate.

use std::process::Command;

/// The module's programs: the folder of each one's Cargo.toml, under the module's.
const PROGRAMS: [&str; 2] = [".", "voices"];

/// The crates linked into the program of `program` built for `target`, as `name` alone: the normal
/// dependencies, as Cargo resolves them at the lock's versions. Not offline, as `tests/notices.rs` says why.
fn linked(program: &str, target: &str) -> Vec<String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(program))
        .args([
            "tree", "--locked", "--edges", "normal", "--prefix", "none", "--format", "{p}", "--target", target,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "cargo tree in {program}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_string))
        .collect()
}

#[test]
fn on_macos_the_program_links_the_system_tls_and_neither_rustls_nor_ring() {
    for program in PROGRAMS {
        let mac = linked(program, "aarch64-apple-darwin");
        let own: Vec<_> = mac.iter().filter(|name| ["rustls", "ring"].contains(&name.as_str())).collect();
        assert!(own.is_empty(), "{program}: the Mac's program links its own TLS: {own:?}");
        assert!(
            mac.iter().any(|name| name == "native-tls") && mac.iter().any(|name| name == "security-framework"),
            "{program}: the Mac's program does not reach the system's TLS: {mac:?}"
        );
    }
}

#[test]
fn on_linux_and_windows_the_program_keeps_rustls() {
    for program in PROGRAMS {
        for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
            let linked = linked(program, target);
            assert!(
                linked.iter().any(|name| name == "rustls"),
                "{program}, {target}: no rustls in {linked:?}"
            );
            assert!(
                !linked.iter().any(|name| name == "native-tls"),
                "{program}, {target}: native-tls in {linked:?}"
            );
        }
    }
}
