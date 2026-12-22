//! The shell's program as the tests that read it as text see it: `src/main.rs`, then each `src/app/<area>.rs`
//! in their names' order (D236), their lines ended by `\n` whatever the checkout, and an item's `pub(crate)`
//! left out, so that `fn name(` and `struct Name` open its line wherever the item lives.

use std::path::Path;

pub fn shell() -> String {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("main.rs")];
    let mut areas: Vec<_> = std::fs::read_dir(src.join("app"))
        .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
        .unwrap_or_default();
    areas.retain(|path| path.extension().is_some_and(|extension| extension == "rs"));
    areas.sort();
    files.extend(areas);
    files
        .iter()
        .map(|file| std::fs::read_to_string(file).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
        .replace("\r\n", "\n")
        .replace("\npub(crate) ", "\n")
}
