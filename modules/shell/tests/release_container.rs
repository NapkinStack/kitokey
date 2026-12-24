//! What `scripts/release.sh` hands the container it builds in: the signing worker's address and its secret (D192),
//! by their names alone, so that no value is in a command another program of the machine can read, nor in a log.
//! A stand-in for podman notes each command it is given, and what the container would be given of the environment.
#![cfg(target_os = "linux")]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
    sync::{Mutex, MutexGuard},
};

/// podman, as far as release.sh asks it: `-e NAME` gives the variable as podman has it, or nothing when it has none.
const PODMAN: &str = r#"#!/usr/bin/env bash
printf '%s\n' "podman $1" "${@:2}" >> "$NOTED/commands"
case "$1" in
image) echo 0123456789abcdef ;;
run)
  : > "$NOTED/given"
  while [ $# -gt 0 ]; do
    case "$1" in
    -e)
      case "$2" in
      *=*) echo "$2" ;;
      *) [ -z "${!2+set}" ] || echo "$2=${!2}" ;;
      esac >> "$NOTED/given"
      shift ;;
    *:/target) mkdir -p "${1%:/target}/release" && : > "${1%:/target}/release/kitokey" ;;
    esac
    shift
  done ;;
esac
"#;

/// Invented: neither is the worker's nor its secret.
const WORKER: &str = "https://signer.invalid";
const SECRET: &str = "an-invented-secret";

/// A test at a time, from writing its script to its last start: another test's fork while the script is still open for
/// writing keeps it from being run (ETXTBSY; #459's rule).
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Every command podman was given, the image's making and the container's alike, what the container is given of the
/// environment, and all release.sh said, built with these variables.
fn released(signer: &[(&str, &str)]) -> (String, Vec<String>, String) {
    let _one = one_at_a_time();
    let at = tempfile::tempdir().unwrap();
    let [bin, dist] = ["bin", "dist"].map(|name| at.path().join(name));
    fs::create_dir(&bin).unwrap();
    fs::create_dir(&dist).unwrap();
    fs::write(bin.join("podman"), PODMAN).unwrap();
    fs::set_permissions(bin.join("podman"), fs::Permissions::from_mode(0o755)).unwrap();
    let output = Command::new("bash")
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/release.sh"))
        .env("PATH", format!("{}:{}", bin.display(), std::env::var("PATH").unwrap()))
        .env("NOTED", at.path())
        .env("NSTACK_DIST", &dist)
        .env("XDG_CACHE_HOME", at.path().join("cache"))
        .env("KITOKEY_TARGET", "ubuntu-24.04")
        .env_remove("KITOKEY_SIGNER_URL")
        .env_remove("KITOKEY_SIGNER_SECRET")
        .envs(signer.iter().copied())
        .output()
        .unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{said}");
    let read = |name: &str| fs::read_to_string(at.path().join(name)).unwrap();
    (read("commands"), read("given").lines().map(String::from).collect(), said)
}

#[test]
fn the_container_is_given_the_worker_and_its_secret_by_name() {
    let (commands, given, said) = released(&[("KITOKEY_SIGNER_URL", WORKER), ("KITOKEY_SIGNER_SECRET", SECRET)]);
    for wanted in [format!("KITOKEY_SIGNER_URL={WORKER}"), format!("KITOKEY_SIGNER_SECRET={SECRET}")] {
        assert!(given.contains(&wanted), "{wanted} not given to the container: {given:?}");
    }
    for made in ["podman build", "podman run"] {
        assert!(commands.lines().any(|word| word == made), "{made} not noted: {commands}");
    }
    for value in [WORKER, SECRET] {
        assert!(!commands.contains(value), "{value} is in a command: {commands}");
        assert!(!said.contains(value), "{value} is said: {said}");
    }
}

#[test]
fn without_them_the_container_is_given_neither() {
    let (_, given, _) = released(&[]);
    assert!(given.contains(&"CARGO_TARGET_DIR=/target".to_owned()), "{given:?}");
    assert!(!given.iter().any(|one| one.starts_with("KITOKEY_SIGNER")), "{given:?}");
}
