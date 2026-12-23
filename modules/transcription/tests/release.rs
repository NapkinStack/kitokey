//! A release needs no network once `scripts/fetch.sh` ran, and leaves both programs with what they owe (D244).
//! The scripts are the module's; Cargo and curl are stood in, and the archive is a file of this test's: the
//! programs themselves are built, linked and tried by each package's own release.
#![cfg(target_os = "linux")]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::{Command, Output},
};

const ARCHIVE: &str = "sherpa-onnx-v2.0.4-linux-x64-static-lib.tar.bz2";

/// The module's scripts in a folder of their own, the archive's sum recorded as this test's file has it.
fn tree() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();
    let module = Path::new(env!("CARGO_MANIFEST_DIR"));
    for file in [
        "scripts/release.sh",
        "scripts/fetch.sh",
        "voices/scripts/fetch-sherpa-onnx.sh",
        "THIRD-PARTY-NOTICES.html",
        "voices/THIRD-PARTY-NOTICES.html",
    ] {
        fs::create_dir_all(at.join(file).parent().unwrap()).unwrap();
        fs::copy(module.join(file), at.join(file)).unwrap();
    }
    fs::create_dir_all(at.join("voices/.archives")).unwrap();
    fs::write(at.join("voices/.archives").join(ARCHIVE), "the archive").unwrap();
    let sums = Command::new("sha256sum")
        .arg(ARCHIVE)
        .current_dir(at.join("voices/.archives"))
        .output()
        .unwrap();
    fs::write(at.join("voices/sherpa-onnx.sha256"), sums.stdout).unwrap();
    for (name, script) in [
        ("curl", "echo called >> \"$TREE/curl.log\"; exit 7"),
        // Leaves the program of the crate it is run in, as a build does; its tests fail when the tree holds `refused`.
        (
            "cargo",
            "echo \"$PWD $* ${KITOKEY_VOICES_PROGRAM:-}\" >> \"$TREE/cargo.log\"; [ \"$1\" = build ] || { [ ! -e \"$TREE/refused\" ]; exit; }; mkdir -p \"$CARGO_TARGET_DIR/release\"; \
             case $PWD in */voices) name=kitokey-voices ;; *) name=kitokey-transcription ;; esac; : > \"$CARGO_TARGET_DIR/release/$name\"",
        ),
    ] {
        let file = at.join("bin").join(name);
        fs::create_dir_all(at.join("bin")).unwrap();
        fs::write(&file, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
    }
    fs::create_dir(at.join("dist")).unwrap();
    folder
}

fn released(at: &Path) -> Output {
    let path = format!("{}:{}", at.join("bin").display(), std::env::var("PATH").unwrap());
    Command::new("bash")
        .arg(at.join("scripts/release.sh"))
        .envs([("PATH", path.as_str()), ("TREE", at.to_str().unwrap())])
        .env("NSTACK_DIST", at.join("dist"))
        .env("CARGO_TARGET_DIR", at.join("target"))
        .env_remove("KITOKEY_TARGET")
        .output()
        .unwrap()
}

#[test]
fn once_fetched_a_release_downloads_nothing_and_leaves_both_programs_with_their_notices() {
    let tree = tree();
    let at = tree.path();
    let out = released(at);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(!at.join("curl.log").exists(), "curl was called");
    let dist = at.join("dist");
    for left in ["kitokey-transcription", "kitokey-voices"] {
        assert!(dist.join(left).is_file(), "{left} is not left");
    }
    for (left, page) in [
        ("THIRD-PARTY-NOTICES.html", "THIRD-PARTY-NOTICES.html"),
        ("THIRD-PARTY-NOTICES-kitokey-voices.html", "voices/THIRD-PARTY-NOTICES.html"),
    ] {
        assert!(
            fs::read(dist.join(left)).unwrap() == fs::read(at.join(page)).unwrap(),
            "{left} is not {page}"
        );
    }
    // It ends on the program it leaves, tried.
    let cargo = fs::read_to_string(at.join("cargo.log")).unwrap();
    let tried = format!("test --locked --release --test binding {}", dist.join("kitokey-voices").display());
    assert!(cargo.lines().last().unwrap().ends_with(&tried), "{cargo}");
}

#[test]
fn a_program_that_fails_its_trial_is_not_released() {
    let tree = tree();
    fs::write(tree.path().join("refused"), "").unwrap();
    assert!(!released(tree.path()).status.success(), "released all the same");
}

#[test]
fn a_file_missing_or_altered_stops_the_release_and_is_named() {
    for (altered, said) in [(false, "not downloaded"), (true, "SHA-256")] {
        let tree = tree();
        let at = tree.path();
        let archive = at.join("voices/.archives").join(ARCHIVE);
        if altered {
            fs::write(&archive, "another archive").unwrap();
        } else {
            fs::remove_file(&archive).unwrap();
        }
        let out = released(at);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "released all the same");
        assert!(stderr.contains(ARCHIVE) && stderr.contains(said), "{stderr}");
        assert!(!at.join("cargo.log").exists(), "built before its sources were checked");
    }
}

#[test]
fn an_archive_no_sum_is_recorded_for_is_named() {
    let tree = tree();
    let at = tree.path();
    fs::write(at.join("voices/sherpa-onnx.sha256"), "").unwrap();
    let out = released(at);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "released all the same");
    assert!(stderr.contains(&format!("no line for {ARCHIVE}")), "{stderr}");
}
