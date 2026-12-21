//! `src/words/` as the tests that read its sentences as text see it (D237): one text, `mod.rs` then each topic.

/// `src/words/` as one text (D237): its `mod.rs`, then each topic in the order `mod.rs` declares it, which
/// rustfmt sorts by name. Every file of the folder is a declared topic.
pub fn words() -> String {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/words/");
    let root = std::fs::read_to_string(format!("{folder}mod.rs")).unwrap();
    let topics: Vec<String> = root
        .lines()
        .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';').map(str::to_owned))
        .collect();
    let files = std::fs::read_dir(folder)
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().extension().is_some_and(|e| e == "rs"));
    assert_eq!(
        files.count(),
        topics.len() + 1,
        "every file of src/words/ is a topic mod.rs declares"
    );
    topics.iter().fold(root.clone(), |text, topic| {
        text + &std::fs::read_to_string(format!("{folder}{topic}.rs")).unwrap()
    })
}
