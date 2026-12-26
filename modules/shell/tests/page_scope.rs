//! The window's scripts share one scope (D235): a name two of them declare ends the second one's reading, and the page
//! that needs it draws nothing.

mod page;

use std::collections::BTreeMap;

/// What a line declares for every script: a declaration at the line's start, a pattern (`const { a }`) aside.
fn declared(line: &str) -> Option<&str> {
    let line = line.strip_prefix("async ").unwrap_or(line);
    let rest = ["function* ", "function ", "const ", "let ", "class ", "var "]
        .iter()
        .find_map(|kind| line.strip_prefix(kind))?;
    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_' && c != '$')?;
    Some(&rest[..end]).filter(|name| !name.is_empty())
}

#[test]
fn no_two_declarations_of_the_windows_scripts_share_a_name() {
    let scripts = page::scripts();
    let mut names: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (src, text) in &scripts {
        for name in text.lines().filter_map(declared) {
            names.entry(name).or_default().push(src);
        }
    }
    assert!(names.len() > 100, "{} names declared", names.len());
    names.retain(|_, by| by.len() > 1);
    assert!(
        names.is_empty(),
        "declared twice in the scope the window's scripts share: {names:?}"
    );
}
