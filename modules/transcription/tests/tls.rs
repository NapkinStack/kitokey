//! On macOS, HTTPS through the system's TLS (D140, the decider on 2026-12-19): Security.framework, by
//! ureq's native-tls, and the system's trusted roots, so that the Mac App Store's export compliance is
//! answered « no non-exempt encryption ». Neither rustls nor ring is linked into the program built for
//! the Mac; Linux and Windows keep rustls, with aws-lc-rs alone, the provider rustls and ureq maintain (D274).
//! What a build script alone uses is not read: it ships nothing. Both programs of the module are held to it: the
//! transcription's, and the voices' (`voices/`, its own Cargo.lock, ADR-0023), which reaches HTTPS through
//! this crate.

use std::io::Read;
use std::net::TcpListener;
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

use kitokey_transcription::online::asked;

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
        let own: Vec<_> = mac
            .iter()
            .filter(|name| ["rustls", "ring"].contains(&name.as_str()) || name.starts_with("aws-lc"))
            .collect();
        assert!(own.is_empty(), "{program}: the Mac's program links its own TLS: {own:?}");
        assert!(
            mac.iter().any(|name| name == "native-tls") && mac.iter().any(|name| name == "security-framework"),
            "{program}: the Mac's program does not reach the system's TLS: {mac:?}"
        );
    }
}

#[test]
fn on_linux_and_windows_the_program_keeps_rustls_with_aws_lc_rs_alone() {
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
            // The two locks drift apart unseen: ureq 3.6 takes aws-lc-rs where 3.5 takes ring (#1785).
            assert!(
                linked.iter().any(|name| name == "aws-lc-rs") && !linked.iter().any(|name| name == "ring"),
                "{program}, {target}: rustls with another cryptography than aws-lc-rs alone in {linked:?}"
            );
        }
    }
}

/// What is wrong with the agents `source` makes: one built without the module's TLS, one given a second TLS, or made
/// any other way than `Agent::config_builder()`: refused, never read.
fn agents_without_the_tls(source: &str) -> Vec<String> {
    // A whole name: `TlsConfig::default(` is not ureq's `Config::default(`.
    let written = |name: &str| {
        source
            .match_indices(name)
            .any(|(at, _)| !source[..at].ends_with(|before: char| before.is_alphanumeric() || before == '_'))
    };
    let mut wrong: Vec<String> = source
        .split("config_builder()")
        .skip(1)
        .map(|chain| chain.split(".build()").next().unwrap())
        .filter(|chain| !chain.contains(".tls_config(tls())"))
        .map(|chain| format!("an agent built without .tls_config(tls()): {}", chain.trim()))
        .collect();
    let (agents, given) = (source.matches("config_builder()").count(), source.matches(".tls_config(").count());
    if given > agents {
        wrong.push(format!(
            "{given} .tls_config(…) for {agents} agents: the last one given is the one used"
        ));
    }
    for ready_made in [
        "Config::builder(",
        "Config::default(",
        "new_agent(",
        "Agent::from(",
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
        "ureq::connect(",
        "ureq::trace(",
        "ureq::run(",
    ] {
        if written(ready_made) {
            wrong.push(format!("{ready_made}…): an agent made past Agent::config_builder()"));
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
    assert!(agents_without_the_tls("TlsConfig::default(); OtherConfig::builder()").is_empty());
    let twice = "ureq::Agent::config_builder().tls_config(tls()).tls_config(TlsConfig::default()).build()";
    assert_eq!(agents_without_the_tls(twice).len(), 1);
    for past in [
        "ureq::get(address).call()",
        "ureq::connect(address).call()",
        "ureq::trace(address).call()",
        "ureq::Agent::from(config)",
        "let config = Config::default();",
        "let config = Config::builder();",
        "config.new_agent()",
    ] {
        assert_eq!(agents_without_the_tls(past).len(), 1, "{past}");
    }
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

/// Each system's TLS, played with no network: up to 3.4, ureq's `native-tls-no-default` linked native-tls and compiled no
/// connector, and every HTTPS request of the Mac's program ended by a panic.
#[test]
fn an_https_service_is_spoken_to_and_one_that_hangs_up_is_unreachable() {
    let service = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("https://{}/v1", service.local_addr().unwrap());
    let heard = thread::spawn(move || {
        let mut first = [0];
        service.accept().unwrap().0.read_exact(&mut first).map(|()| first[0])
    });
    let refused = asked(&address, "the service", None, "text/plain", b"a body", Duration::from_secs(5)).unwrap_err();
    assert_eq!(refused.code, Some("provider.unreachable"));
    // 22: a TLS handshake was begun.
    assert_eq!(heard.join().unwrap().unwrap(), 22);
}
