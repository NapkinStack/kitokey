//! What the voices program owes for the C and C++ libraries inside sherpa-onnx's archive, which cargo-about does not
//! see (D244): its page names each library the archive holds, at the archive's version, and carries each text of
//! `notices/` whole. Its crates and its licences'
//! texts are read by the module's own `tests/notices.rs`. A new archive makes it red: `scripts/notices.py` says how to
//! make the page again.

use std::{collections::BTreeSet, fs, path::Path, process::Command};

const PAGE: &str = include_str!("../THIRD-PARTY-NOTICES.html");

/// Each value the page gives `attribute`.
fn named(attribute: &str) -> BTreeSet<&'static str> {
    PAGE.split(attribute)
        .skip(1)
        .map(|rest| rest.trim_start_matches("=\"").split('"').next().unwrap())
        .collect()
}

/// The libraries of a system's archive.
fn held(system: &str) -> BTreeSet<String> {
    // Named from its folder: a Windows path's colon is a host's to GNU tar.
    let out = Command::new("tar")
        .arg("-tjf")
        .arg(archive(system))
        .current_dir(env!("SHERPA_ONNX_ARCHIVE_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "tar: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter_map(|line| line.trim_end().rsplit('/').next())
        .filter_map(|file| file.strip_prefix("lib").unwrap_or(file).rsplit_once('.'))
        .filter(|(_, kind)| ["a", "lib"].contains(kind))
        .map(|(library, _)| library.to_owned())
        .collect()
}

fn archive(system: &str) -> String {
    format!("sherpa-onnx-v2.0.4-{system}.tar.bz2")
}

/// This system's archive, and the others' where `fetch-sherpa-onnx.sh --all` put them.
#[test]
fn the_notices_name_each_library_the_archive_holds() {
    let own = if cfg!(windows) {
        "win-x64-static-MT-Release-lib"
    } else if cfg!(target_os = "macos") {
        "osx-arm64-static-lib"
    } else {
        "linux-x64-static-lib"
    };
    for system in ["linux-x64-static-lib", "osx-arm64-static-lib", "win-x64-static-MT-Release-lib"] {
        if system != own && !Path::new(env!("SHERPA_ONNX_ARCHIVE_DIR")).join(archive(system)).is_file() {
            continue;
        }
        let mut page: BTreeSet<_> = named("data-library").into_iter().map(str::to_owned).collect();
        // One page for the three systems: Windows' archive alone holds no PortAudio.
        if system.starts_with("win-") {
            page.remove("sherpa-onnx-portaudio_static");
        }
        assert_eq!(held(system), page, "{system}: the archive's libraries, then the page's");
    }
}

/// Eigen, hclust-cpp and JSON are headers, no library of the archive: their texts alone say they are there.
#[test]
fn the_notices_carry_each_text_whole_under_what_it_is_for() {
    let page = PAGE.replace('\r', "");
    let sections: Vec<_> = page.split("<h3>").collect();
    let texts: Vec<_> = fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("notices"))
        .unwrap()
        .map(|file| file.unwrap().path())
        .collect();
    assert!(!texts.is_empty(), "no text in notices/");
    for file in texts {
        let text = fs::read_to_string(&file).unwrap().replace('\r', "");
        let text = text
            .trim_start_matches('\u{feff}')
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let whole = format!("<pre class=\"licence-text\">{text}</pre>");
        assert!(
            sections.iter().any(|section| section.contains("<li>") && section.contains(&whole)),
            "{} is not on the page",
            file.display()
        );
    }
}

/// The versions under each library are those this version of sherpa-onnx builds with.
#[test]
fn the_notices_are_of_the_archive_linked() {
    let lock = include_str!("../Cargo.lock").replace('\r', "");
    let linked = lock.split("name = \"sherpa-onnx-sys\"\nversion = \"").nth(1).unwrap();
    let linked = format!("sherpa-onnx@{}", linked.split('"').next().unwrap());
    assert_eq!(named("data-archive"), BTreeSet::from([linked.as_str()]));
}
