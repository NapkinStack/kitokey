//! On macOS, HTTPS through the system's TLS (D140, the decider on 2026-12-19): Security.framework, by
//! ureq's native-tls, and the system's trusted roots, so that the Mac App Store's export compliance is
//! answered « no non-exempt encryption ». Neither rustls nor ring is linked into the program built for
//! the Mac; Linux and Windows keep rustls, with ring alone. Both programs of the module are held to it: the
//! transcription's, and the voices' (`voices/`, its own Cargo.lock, ADR-0023), which reaches HTTPS through
//! this crate.

use std::path::Path;
use std::process::Command;

/// The module's programs: the folder of each one's Cargo.toml, under the module's.
const PROGRAMS: [&str; 2] = [".", "voices"];

/// The crates linked into the program of `program` built for `target`, as `name` alone: the normal
/// dependencies, as Cargo resolves them at the lock's versions. Not offline, as `tests/notices.rs` says why.
fn linked(program: &str, target: &str) -> Vec<String> {
    let output = Command::new(env!("CARGO"))
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(program))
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
fn on_linux_and_windows_the_program_keeps_rustls_with_ring_alone() {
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
            // The two locks drift apart unseen: ureq 3.6 takes aws-lc-rs where 3.4 takes ring (#1785).
            assert!(
                linked.iter().any(|name| name == "ring") && !linked.iter().any(|name| name.starts_with("aws-lc")),
                "{program}, {target}: rustls with another cryptography than ring alone in {linked:?}"
            );
        }
    }
}

/// What is wrong with the agents `source` makes: one built without the module's TLS, or made past the builder.
fn agents_without_the_tls(source: &str) -> Vec<String> {
    let mut wrong: Vec<String> = source
        .split("config_builder()")
        .skip(1)
        .map(|chain| chain.split(".build()").next().unwrap())
        .filter(|chain| !chain.contains(".tls_config(tls())"))
        .map(|chain| format!("an agent built without .tls_config(tls()): {}", chain.trim()))
        .collect();
    for ready_made in [
        "Agent::new_with_defaults(",
        "Agent::new_with_config(",
        "ureq::agent(",
        "ureq::get(",
        "ureq::post(",
        "ureq::put(",
        "ureq::delete(",
        "ureq::head(",
        "ureq::patch(",
        "ureq::options(",
        "ureq::run(",
    ] {
        if source.contains(ready_made) {
            wrong.push(format!("{ready_made}…): ureq's own agent, without the module's TLS"));
        }
    }
    wrong
}

fn sources(folder: &Path) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push((path.display().to_string(), std::fs::read_to_string(&path).unwrap()));
        }
    }
    found
}

/// Read in both programs' sources (#1776): no test runs on the Mac, where an agent without it fails at its first request.
#[test]
fn every_agent_is_given_the_tls_that_takes_the_systems_on_macos() {
    let sources: Vec<_> = PROGRAMS
        .iter()
        .flat_map(|program| sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join(program).join("src")))
        .collect();
    let built: usize = sources.iter().map(|(_, text)| text.matches("config_builder()").count()).sum();
    assert!(built > 0, "no agent found: this test reads nothing");
    let wrong: Vec<_> = sources
        .iter()
        .flat_map(|(file, text)| agents_without_the_tls(text).into_iter().map(move |why| format!("{file}: {why}")))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The reading itself: each way to miss the TLS is seen, the right one passes.
    let right = "ureq::Agent::config_builder()\n    .tls_config(tls())\n    .build()";
    assert!(agents_without_the_tls(right).is_empty());
    let without = "ureq::Agent::config_builder().build(); other().tls_config(tls())";
    assert_eq!(agents_without_the_tls(without).len(), 1);
    assert_eq!(agents_without_the_tls("ureq::get(address).call()").len(), 1);
}

#[test]
fn on_macos_the_tls_is_the_systems_with_the_systems_roots() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/online.rs")).unwrap();
    let tls = text.split_once("fn tls() -> TlsConfig {").expect("the module's TLS").1;
    let mac = tls.split_once("if cfg!(target_os = \"macos\") {").expect("the Mac's branch").1;
    let mac = mac.split_once("} else {").expect("the others' branch").0;
    for given in [".provider(TlsProvider::NativeTls)", ".root_certs(RootCerts::PlatformVerifier)"] {
        assert!(mac.contains(given), "the Mac's TLS lacks {given}: {mac}");
    }
}
