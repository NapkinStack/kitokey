//! What a package owes the authors of the crates it ships (D102), for each of the module's programs:
//! `THIRD-PARTY-NOTICES.html` names every crate linked into the program on the systems it is built for, each under its licence's
//! text, and none that `Cargo.lock` no longer holds. A crate added, removed or moved to another
//! version makes it red, and `about.toml`'s header says how to make it again — for the voices', whose page also names the
//! libraries inside sherpa-onnx's archive (`voices/tests/notices.rs`), `voices/scripts/notices.py`'s (D244).

use std::{collections::BTreeSet, fs, path::PathBuf, process::Command};

/// The module's programs: the folder of each one's Cargo.toml, under the module's.
const PROGRAMS: [&str; 2] = [".", "voices"];

fn folder(program: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(program)
}

/// The page of a program.
fn page(program: &str) -> String {
    fs::read_to_string(folder(program).join("THIRD-PARTY-NOTICES.html")).unwrap()
}

/// The systems a package of kitokey-transcription is built for: about.toml's `targets`.
const TARGETS: [&str; 3] = ["x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin"];

/// Each crate `Cargo.lock` takes from a registry, as `name@version`: the package itself has no source.
fn locked(program: &str) -> BTreeSet<String> {
    let lock = fs::read_to_string(folder(program).join("Cargo.lock")).unwrap();
    lock.split("[[package]]")
        .skip(1)
        .filter(|package| package.lines().any(|line| line.starts_with("source = ")))
        .map(|package| {
            let field = |key: &str| {
                package
                    .lines()
                    .find_map(|line| line.strip_prefix(key)?.strip_prefix(" = \"")?.strip_suffix('"'))
                    .unwrap_or_else(|| panic!("a package of Cargo.lock without its {key}: {package}"))
            };
            format!("{}@{}", field("name"), field("version"))
        })
        .collect()
}

/// Each crate linked into the program on those systems, as Cargo resolves it with every feature,
/// Vulkan's included: the normal dependencies only, neither a procedural macro nor what only it uses: what builds, tests or
/// runs at compile time ships nothing. Not offline: a build fetches
/// only its own system's crates, and Cargo reads the others' to resolve them, fetching each once
/// at the version the lock holds (`--locked`).
fn shipped(program: &str) -> BTreeSet<String> {
    let mut tree = Command::new(env!("CARGO"));
    tree.current_dir(folder(program)).args([
        "tree",
        "--locked",
        "--all-features",
        "--edges",
        "normal,no-proc-macro",
        "--prefix",
        "none",
        "--format",
        "{p}",
    ]);
    for target in TARGETS {
        tree.args(["--target", target]);
    }
    let output = tree.output().unwrap();
    assert!(output.status.success(), "cargo tree: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with("kitokey-"))
        .map(|line| {
            let mut words = line.split_whitespace();
            let name = words.next().unwrap();
            let version = words.next().unwrap().trim_start_matches('v');
            format!("{name}@{version}")
        })
        .collect()
}

/// Each crate the notices name, as `name@version`, from the `data-crate` about.hbs writes.
fn noticed(program: &str) -> BTreeSet<String> {
    page(program)
        .split("data-crate=\"")
        .skip(1)
        .map(|rest| rest.split('"').next().unwrap().to_string())
        .collect()
}

#[test]
fn the_notices_name_every_crate_the_program_links() {
    for program in PROGRAMS {
        let shipped = shipped(program);
        assert!(shipped.len() > 10, "{program}: cargo tree read as {} crates", shipped.len());
        let missing: Vec<_> = shipped.difference(&noticed(program)).cloned().collect();
        assert!(
            missing.is_empty(),
            "{program}: THIRD-PARTY-NOTICES.html misses crates the program links: {missing:?}. Make it again as this file's header says"
        );
    }
}

#[test]
fn the_notices_name_no_crate_the_lock_no_longer_holds() {
    for program in PROGRAMS {
        let stale: Vec<_> = noticed(program).difference(&locked(program)).cloned().collect();
        assert!(
            stale.is_empty(),
            "{program}: THIRD-PARTY-NOTICES.html names crates Cargo.lock no longer holds: {stale:?}. Make it again as this file's header says"
        );
    }
}

#[test]
fn each_licence_in_the_notices_carries_its_text() {
    for program in PROGRAMS {
        let notices = page(program);
        let texts: Vec<_> = notices
            .split("<pre class=\"licence-text\">")
            .skip(1)
            .map(|text| text.split("</pre>").next().unwrap())
            .collect();
        assert!(!texts.is_empty(), "{program}: no licence text in the notices");
        for text in texts {
            assert!(text.trim().len() > 100, "{program}: a licence without its text: {text:?}");
        }
    }
}

/// whisper-rs-sys links whisper.cpp and ggml, under MIT, though the crate says only the Unlicense:
/// about.toml's `clarify` puts their notice under the crate, and it must stay there.
#[test]
fn the_notices_carry_whisper_cpps_licence_under_the_crate_that_links_it() {
    let notices = page(".");
    let carried = notices.split("<h3>").skip(1).any(|licence| {
        licence.starts_with("MIT License")
            && licence.contains("data-crate=\"whisper-rs-sys@")
            && licence.contains("Copyright (c) 2023-2024 The ggml authors")
    });
    assert!(
        carried,
        "whisper.cpp's MIT notice is not under whisper-rs-sys: about.toml's clarify, then make the page again"
    );
}

/// aws-lc's licences ask that its authors' names be kept: cargo-about recognises neither crate's LICENSE and prints
/// the blank form, « Copyright <year> <owner> », without about.toml's `clarify` (D274).
#[test]
fn the_notices_name_aws_lcs_authors() {
    for program in PROGRAMS {
        let notices = page(program);
        for (named, author) in [("aws-lc-sys", "Stephan Mueller"), ("aws-lc-rs", "Copyright Amazon.com, Inc.")] {
            let held = notices
                .split("<h3>")
                .skip(1)
                .any(|licence| licence.contains(&format!("data-crate=\"{named}@")) && licence.contains(author));
            assert!(
                held,
                "{program}: {named}'s notice does not name {author}: about.toml's clarify, then make the page again"
            );
        }
    }
}

/// A crate's licence names who holds its copyright: cargo-about prints the licence's blank form, « <year> <owner> »,
/// for a crate published without its licence file.
#[test]
fn no_crates_licence_is_a_blank_form() {
    for program in PROGRAMS {
        let notices = page(program);
        for licence in notices.split("<h3>").skip(1).filter(|licence| licence.contains("data-crate=\"")) {
            let blank = ["&lt;year&gt;", "&lt;owner&gt;", "&lt;copyright holders&gt;"];
            assert!(
                !blank.iter().any(|form| licence.contains(form)),
                "{program}: a licence without its authors: about.toml's clarify, then make the page again: {}",
                licence.chars().take(400).collect::<String>()
            );
        }
    }
}

/// No GNU licence's text on the page — GPL, LGPL, AGPL, FDL: about.toml accepts none, and a crate's
/// sources may carry one for parts it does not build (libflac-sys, for FLAC's programs). Each opens
/// with the sentence below; MPL-2.0, which names the GPL as a Secondary License, does not.
#[test]
fn the_notices_hold_no_gnu_licence() {
    let gnu = "Everyone is permitted to copy and distribute verbatim copies of this license document";
    let held = PROGRAMS
        .iter()
        .find(|program| page(program).split_whitespace().collect::<Vec<_>>().join(" ").contains(gnu));
    assert!(
        held.is_none(),
        "{held:?}: the notices hold a GNU licence's text: about.toml's clarify, then make the page again"
    );
}

/// No licence text is source code: cargo-about, when a crate's notice is in no licence file or a
/// clarify's checksum no longer matches, falls back on reading whole sources (ring, libflac-sys).
#[test]
fn the_notices_hold_no_source_code() {
    let notices = PROGRAMS.map(page).concat();
    for text in notices.split("<pre class=\"licence-text\">").skip(1) {
        let text = text.split("</pre>").next().unwrap();
        let code = text.lines().map(str::trim_start).find(|line| {
            [
                "#include", "#define", "#ifdef", "#ifndef", "pub fn ", "fn ", "impl ", "use ", "static ", "extern ",
            ]
            .iter()
            .any(|start| line.starts_with(start))
        });
        assert!(
            code.is_none(),
            "the notices hold source code, « {} »: a clarify in about.toml, then make the page again",
            code.unwrap_or_default()
        );
    }
}
