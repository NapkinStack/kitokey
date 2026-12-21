//! D219 (ADR-0025, decisions 1 and 8): Kitokey writes the minutes on this computer with its own engine,
//! `kitokey-llm`, alone. Nothing of the shell looks for, prefers, installs or names another local engine:
//! a server the person names is taken as any service, through OpenAI's protocol. The engine it no longer
//! names is spelled here in pieces, so that this test is not one that names it.

use std::path::{Path, PathBuf};

/// The engine's name and its port, as the shell's sources must no longer hold them, case aside.
fn banned() -> [String; 2] {
    [["oll", "ama"].concat(), ["114", "34"].concat()]
}

fn files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

#[test]
fn no_source_test_or_page_of_the_shell_names_another_local_engine() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for folder in ["src", "ui", "tests"] {
        files(&root.join(folder), &mut found);
    }
    let mut named = Vec::new();
    for file in &found {
        // A binary (an image, a font) holds no sentence.
        let Ok(text) = std::fs::read_to_string(file) else { continue };
        let lower = text.to_lowercase();
        for (number, line) in lower.lines().enumerate() {
            if banned().iter().any(|word| line.contains(word.as_str())) {
                named.push(format!("{}:{}", file.strip_prefix(root).unwrap().display(), number + 1));
            }
        }
    }
    assert!(found.len() > 100, "the sources were read: {}", found.len());
    assert!(named.is_empty(), "{} lines name it: {named:#?}", named.len());
}
