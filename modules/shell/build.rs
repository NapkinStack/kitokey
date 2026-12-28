use std::{env, path::PathBuf, process::Command};

#[path = "src/errors/address.rs"]
mod address;

/// Beside the module, in the repository.
const POLICY: &str = "../../docs/privacy.md";

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        store();
    }
    println!("cargo:rerun-if-env-changed=KITOKEY_REPORTS_URL");
    // Given, every report goes there: the person must be able to read in the policy who handles them (D265).
    if let Some(url) = env::var("KITOKEY_REPORTS_URL").ok().filter(|url| !url.is_empty()) {
        println!("cargo:rerun-if-changed={POLICY}");
        let policy = std::fs::read_to_string(POLICY).unwrap_or_default();
        if let Err(why) = address::named(&url, &policy) {
            panic!("KITOKEY_REPORTS_URL: {why}");
        }
    }
    tauri_build::build()
}

/// The Mac App Store's Swift files, compiled into the program (D139): swiftc comes with Apple's command line tools, and
/// the Swift libraries they call are the system's.
fn store() {
    const FILES: [&str; 2] = ["mac/Store.swift", "mac/Bridge.swift"];
    for file in FILES {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64".to_string(),
        other => other.to_string(),
    };
    // Unset outside a release: the first macOS that has all Store.swift calls (AppTransaction).
    let minimum = env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| "13.0".into());
    let made = Command::new("xcrun")
        .args([
            "swiftc",
            "-parse-as-library",
            "-emit-library",
            "-static",
            "-wmo",
            "-O",
            "-swift-version",
            "5",
        ])
        .args(["-module-name", "kitokeystore", "-target", &format!("{arch}-apple-macosx{minimum}")])
        .args(FILES)
        .arg("-o")
        .arg(out.join("libkitokeystore.a"))
        .status()
        .expect("xcrun swiftc: Apple's command line tools are needed");
    assert!(made.success(), "swiftc refused mac/*.swift");
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=kitokeystore");
    // What the Swift files link by name is found beside swiftc and in the SDK.
    let found = |args: &[&str]| {
        let said = Command::new("xcrun").args(args).output().expect("xcrun");
        assert!(said.status.success(), "xcrun {args:?} failed");
        PathBuf::from(String::from_utf8(said.stdout).unwrap().trim())
    };
    let sdk = found(&["--sdk", "macosx", "--show-sdk-path"]);
    let swiftc = found(&["--find", "swiftc"]);
    let tools = swiftc
        .parent()
        .and_then(|bin| bin.parent())
        .expect("swiftc is in a folder of tools");
    println!("cargo:rustc-link-search=native={}", sdk.join("usr/lib/swift").display());
    println!("cargo:rustc-link-search=native={}", tools.join("lib/swift/macosx").display());
    // Linked for a macOS older than 12, Rust's default, the system's libswift_Concurrency is asked for by @rpath.
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}
