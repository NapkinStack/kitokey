//! sherpa-onnx's build script takes a prebuilt library, sherpa-onnx and onnxruntime inside, from
//! k2-fsa's releases, and checks nothing. This one fails the build unless that archive is in
//! SHERPA_ONNX_ARCHIVE_DIR with the SHA-256 `sherpa-onnx.sha256` records (D199, as ADR-0003 pinned
//! whisper.cpp): the archive the program links is the one reviewed.

use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=sherpa-onnx.sha256");
    println!("cargo:rerun-if-env-changed=SHERPA_ONNX_ARCHIVE_DIR");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let system = match (os.as_str(), arch.as_str()) {
        ("linux", "x86_64") => "linux-x64-static-lib",
        ("macos", "aarch64") => "osx-arm64-static-lib",
        ("windows", "x86_64") => "win-x64-static-MT-Release-lib",
        _ => panic!("no sherpa-onnx archive is pinned for {os} {arch}: add its line to sherpa-onnx.sha256"),
    };
    let name = format!("sherpa-onnx-v2.0.4-{system}.tar.bz2");
    let pinned = include_str!("sherpa-onnx.sha256")
        .lines()
        .find_map(|line| line.strip_suffix(name.as_str()).map(|sum| sum.trim().to_string()))
        .unwrap_or_else(|| panic!("sherpa-onnx.sha256 has no line for {name}"));
    let dir = env::var_os("SHERPA_ONNX_ARCHIVE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("SHERPA_ONNX_ARCHIVE_DIR is not set: build from voices/, or set it, after scripts/fetch-sherpa-onnx.sh"));
    let archive = dir.join(&name);
    println!("cargo:rerun-if-changed={}", archive.display());
    let bytes =
        fs::read(&archive).unwrap_or_else(|e| panic!("{} cannot be read ({e}): run scripts/fetch-sherpa-onnx.sh first", archive.display()));
    let sum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if sum != pinned {
        panic!("{name}: SHA-256 {sum}, but sherpa-onnx.sha256 records {pinned}: not linked");
    }
}
