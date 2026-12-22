//! What the voices program owes for the C and C++ libraries inside sherpa-onnx's archive, which cargo-about does not
//! see (D244): its page names each library the archive holds, at the archive's version. Its crates and its licences'
//! texts are read by the module's own `tests/notices.rs`. A new archive makes it red: `scripts/notices.py` says how to
//! make the page again.

use std::{collections::BTreeSet, process::Command};

const PAGE: &str = include_str!("../THIRD-PARTY-NOTICES.html");

/// Each value the page gives `attribute`.
fn named(attribute: &str) -> BTreeSet<&'static str> {
    PAGE.split(attribute)
        .skip(1)
        .map(|rest| rest.trim_start_matches("=\"").split('"').next().unwrap())
        .collect()
}

#[test]
fn the_notices_name_each_library_the_archive_holds() {
    let system = if cfg!(windows) {
        "win-x64-static-MT-Release-lib"
    } else if cfg!(target_os = "macos") {
        "osx-arm64-static-lib"
    } else {
        "linux-x64-static-lib"
    };
    // Named from its folder: a Windows path's colon is a host's to GNU tar.
    let out = Command::new("tar")
        .arg("-tjf")
        .arg(format!("sherpa-onnx-v2.0.4-{system}.tar.bz2"))
        .current_dir(env!("SHERPA_ONNX_ARCHIVE_DIR"))
        .output()
        .unwrap();
    assert!(out.status.success(), "tar: {}", String::from_utf8_lossy(&out.stderr));
    let listed = String::from_utf8(out.stdout).unwrap();
    let held: BTreeSet<_> = listed
        .lines()
        .filter_map(|line| line.trim_end().rsplit('/').next())
        .filter_map(|file| file.strip_prefix("lib").unwrap_or(file).rsplit_once('.'))
        .filter(|(_, kind)| ["a", "lib"].contains(kind))
        .map(|(library, _)| library)
        .collect();
    assert!(held.contains("onnxruntime"), "the archive read as {held:?}");
    assert_eq!(held, named("data-library"), "the archive's libraries, then the page's");
}

/// The versions under each library are those this version of sherpa-onnx builds with.
#[test]
fn the_notices_are_of_the_archive_linked() {
    let lock = include_str!("../Cargo.lock").replace('\r', "");
    let linked = lock.split("name = \"sherpa-onnx-sys\"\nversion = \"").nth(1).unwrap();
    let linked = format!("sherpa-onnx@{}", linked.split('"').next().unwrap());
    assert_eq!(named("data-archive"), BTreeSet::from([linked.as_str()]));
}
