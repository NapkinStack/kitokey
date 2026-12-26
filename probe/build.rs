//! The Swift file, compiled by swiftc and linked on the Mac alone: nothing of it elsewhere.
use std::{env, path::PathBuf, process::Command};

fn said(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output().expect(program);
    assert!(
        out.status.success(),
        "{program} {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn main() {
    println!("cargo:rerun-if-changed=store.swift");
    if env::var("CARGO_CFG_TARGET_OS").unwrap() != "macos" {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "aarch64" => "arm64".to_string(),
        other => other.to_string(),
    };
    let minimum = env::var("MACOSX_DEPLOYMENT_TARGET").expect("MACOSX_DEPLOYMENT_TARGET");
    let target = format!("{arch}-apple-macosx{minimum}");
    let library = out.join("libstore.a");
    let mut swiftc = Command::new("xcrun");
    swiftc.args([
        "swiftc",
        "-parse-as-library",
        "-emit-library",
        "-static",
        "-wmo",
        "-O",
        "-swift-version",
        "5",
    ]);
    swiftc
        .args([
            "-module-name",
            "store",
            "-target",
            &target,
            "store.swift",
            "-o",
        ])
        .arg(&library);
    if env::var_os("CARGO_FEATURE_STORE_TEST").is_some() {
        let platform = said("xcrun", &["--sdk", "macosx", "--show-sdk-platform-path"]);
        let frameworks = format!("{platform}/Developer/Library/Frameworks");
        swiftc.args(["-D", "STORE_TEST", "-F", &frameworks]);
        println!("cargo:rustc-link-search=framework={frameworks}");
        println!("cargo:rustc-link-search=native={platform}/Developer/usr/lib");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{frameworks}");
        println!("cargo:rustc-link-arg=-Wl,-rpath,{platform}/Developer/usr/lib");
    }
    if env::var_os("PROBE_PURCHASE_DATE").is_some() {
        swiftc.args(["-D", "PURCHASE_DATE"]);
    }
    assert!(
        swiftc.status().expect("swiftc").success(),
        "swiftc refused store.swift"
    );
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=store");
    let sdk = said("xcrun", &["--sdk", "macosx", "--show-sdk-path"]);
    println!("cargo:rustc-link-search=native={sdk}/usr/lib/swift");
    let swiftc = said("xcrun", &["--find", "swiftc"]);
    let usr = PathBuf::from(swiftc)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    println!(
        "cargo:rustc-link-search=native={}",
        usr.join("lib/swift/macosx").display()
    );
}
