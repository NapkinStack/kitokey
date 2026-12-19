//! On macOS, HTTPS through the system's TLS (D140, the decider on 2026-12-19): Security.framework, by
//! ureq's native-tls, and the system's trusted roots, so that the Mac App Store's export compliance is
//! answered « no non-exempt encryption ». Neither rustls nor ring is linked into the program built for
//! the Mac; Linux and Windows keep rustls.

use std::process::Command;

/// The crates linked into the program built for `target`, as `name` alone: the normal dependencies,
/// as Cargo resolves them at the lock's versions. Not offline, as `tests/notices.rs` says why.
fn linked(target: &str) -> Vec<String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "tree", "--locked", "--edges", "normal", "--prefix", "none", "--format", "{p}", "--target", target,
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "cargo tree: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_string))
        .collect()
}

#[test]
fn on_macos_the_program_links_the_system_tls_and_neither_rustls_nor_ring() {
    let mac = linked("aarch64-apple-darwin");
    let own: Vec<_> = mac.iter().filter(|name| ["rustls", "ring"].contains(&name.as_str())).collect();
    assert!(own.is_empty(), "the Mac's program links its own TLS: {own:?}");
    assert!(
        mac.iter().any(|name| name == "native-tls") && mac.iter().any(|name| name == "security-framework"),
        "the Mac's program does not reach the system's TLS: {mac:?}"
    );
}

#[test]
fn on_linux_and_windows_the_program_keeps_rustls() {
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        let linked = linked(target);
        assert!(linked.iter().any(|name| name == "rustls"), "{target}: no rustls in {linked:?}");
        assert!(
            !linked.iter().any(|name| name == "native-tls"),
            "{target}: native-tls in {linked:?}"
        );
    }
}
