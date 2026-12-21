//! The window's script as the page loads it (D235): `ui/window/<screen>.js`, classic `defer` scripts sharing one
//! scope, in `ui/index.html`'s order. The tests that read the page's script read them all, one after the other.
// Each test crate that includes it uses part of it (the Rust book's `tests/common/mod.rs`).
#![allow(dead_code)]

use std::{fs, path::PathBuf};

/// Each script of the window, its path under `ui/` and its text, in the order `index.html` loads them.
pub fn scripts() -> Vec<(String, String)> {
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let html = fs::read_to_string(ui.join("index.html")).unwrap();
    let found: Vec<(String, String)> = html
        .split("<script src=\"")
        .skip(1)
        .filter_map(|tag| tag.split_once('"').map(|(src, _)| src.to_string()))
        .filter(|src| src.starts_with("window/"))
        .map(|src| {
            let text = fs::read_to_string(ui.join(&src)).unwrap().replace("\r\n", "\n");
            (src, text)
        })
        .collect();
    assert!(found.len() > 1, "index.html loads the window's scripts from ui/window/");
    found
}

/// The window's scripts, one after the other, read once for a test crate that reads them often.
pub static PAGE: std::sync::LazyLock<String> = std::sync::LazyLock::new(script);

/// The window's scripts, one after the other: what they declare together, as the page sees it.
pub fn script() -> String {
    scripts().into_iter().map(|(_, text)| text).collect()
}

/// The path of the window's script that declares `declaration`, for Node to read it.
pub fn holding(declaration: &str) -> String {
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui");
    let (src, _) = scripts()
        .into_iter()
        .find(|(_, text)| text.contains(declaration))
        .unwrap_or_else(|| panic!("no script of the window declares {declaration}"));
    ui.join(src).display().to_string()
}
