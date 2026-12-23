//! The program is compiled as a production one (#1849). Tauri takes a build without its feature `custom-protocol` for a
//! development one, and `tauri build`, which would turn it on, is not what builds Kitokey: Cargo.toml does.

#[test]
fn tauri_is_compiled_for_production() {
    // On the Mac, a development build embeds an Info.plist with no identifier in the program, which App Store Connect
    // refuses (ITMS-90049), and shows its notifications as Terminal's.
    assert!(
        !tauri::is_dev(),
        "tauri is compiled without its feature custom-protocol (Cargo.toml)"
    );
}

#[test]
fn the_least_macos_is_the_build_s_own() {
    // For production, tauri-build sets MACOSX_DEPLOYMENT_TARGET to this field, 10.13 when it is absent, over the one
    // the package is built with: null alone leaves that one.
    let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
    assert_eq!(
        conf.pointer("/bundle/macOS/minimumSystemVersion"),
        Some(&serde_json::Value::Null),
        "tauri.conf.json: bundle.macOS.minimumSystemVersion is not null"
    );
}
