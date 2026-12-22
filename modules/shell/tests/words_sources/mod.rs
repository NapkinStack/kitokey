//! `src/words/` as the tests that read its sentences as text see it (D237): one text, `mod.rs` then each topic.

/// `src/words/` as one text (D237): its `mod.rs`, then each topic in the order `mod.rs` declares it, which
/// rustfmt sorts by name — a topic that is a folder read the same way, its `mod.rs` then its own files (the
/// window's words, one file per screen). Every file of a folder is a topic its `mod.rs` declares.
pub fn words() -> String {
    folder(concat!(env!("CARGO_MANIFEST_DIR"), "/src/words/"))
}

fn folder(folder: &str) -> String {
    let root = std::fs::read_to_string(format!("{folder}mod.rs")).unwrap();
    let topics: Vec<String> = root
        .lines()
        .filter_map(|line| line.strip_prefix("mod ")?.strip_suffix(';').map(str::to_owned))
        .collect();
    let files = std::fs::read_dir(folder).unwrap().filter(|entry| {
        let path = entry.as_ref().unwrap().path();
        path.is_dir() || path.extension().is_some_and(|e| e == "rs")
    });
    assert_eq!(files.count(), topics.len() + 1, "every file of {folder} is a topic mod.rs declares");
    topics.iter().fold(root.clone(), |text, topic| {
        let file = format!("{folder}{topic}.rs");
        text + &if std::path::Path::new(&file).is_file() {
            std::fs::read_to_string(file).unwrap()
        } else {
            self::folder(&format!("{folder}{topic}/"))
        }
    })
}

/// The word each system has for where a key is kept (D223), English then French: macOS, Linux, Windows.
pub const KEY_STORES: [[&str; 2]; 3] = [
    ["Keychain", "le Trousseau d’accès"],
    ["your keyring", "le trousseau de clés"],
    ["Credential Manager", "le Gestionnaire d’informations d’identification"],
];

/// Whether a sentence written for each system speaks of another thing than where a key is kept: the login switch
/// (#642), a folder (#1758). Any other names the system's store.
pub fn speaks_of_no_key(sentence: &str) -> bool {
    const SAID: [&str; 6] = [
        "start-at-login setting",
        "lancement automatique",
        "Turned off in ",
        "Désactivé dans ",
        "can’t write in this folder",
        "impossible d’écrire dans ce dossier",
    ];
    SAID.iter().any(|said| sentence.contains(said))
}
