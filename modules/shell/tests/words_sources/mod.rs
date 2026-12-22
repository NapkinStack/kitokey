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
const KEY_STORES: [[&str; 2]; 3] = [
    ["Keychain", "le Trousseau d’accès"],
    ["your keyring", "le trousseau de clés"],
    ["Credential Manager", "le Gestionnaire d’informations d’identification"],
];

/// The sentences written for each system that speak of another thing than a key: a piece each version holds, English
/// then French, then the place each system's names, as `KEY_STORES`. The login switch held, or not moved (#642); a
/// folder refused (#1758).
const OTHER_PLACES: [([&str; 2], [[&str; 2]; 3]); 3] = [
    (
        ["Turned off in ", "Désactivé dans "],
        [
            LOGIN_ITEMS,
            ["in your system’s settings", "dans les réglages de votre système"],
            STARTUP,
        ],
    ),
    (
        ["start-at-login setting", "lancement automatique"],
        [
            LOGIN_ITEMS,
            [
                "Check that your home folder is writable.",
                "Vérifiez que votre dossier personnel est accessible en écriture.",
            ],
            STARTUP,
        ],
    ),
    (
        ["can’t write in this folder", "impossible d’écrire dans ce dossier"],
        [
            ["With the button beside it, choose", "Avec le bouton à côté, choisissez"],
            FOLDER_RIGHTS,
            FOLDER_RIGHTS,
        ],
    ),
];

/// macOS 15's name and later; 14 says « Login Items », « Ouverture » alone.
const LOGIN_ITEMS: [&str; 2] = [
    "in System Settings › General › Login Items & Extensions.",
    "dans Réglages Système › Général › Ouverture et extensions.",
];
const STARTUP: [&str; 2] = ["in Settings › Apps › Startup.", "dans Paramètres › Applications › Démarrage."];
const FOLDER_RIGHTS: [&str; 2] = ["Check that you have permission", "Vérifiez que vous avez le droit"];

/// What a sentence written for each system names there: the system's store of keys, unless it speaks of another place.
pub fn places(sentence: &str) -> [[&'static str; 2]; 3] {
    let other = OTHER_PLACES
        .iter()
        .find(|(said, _)| said.iter().any(|said| sentence.contains(said)));
    other.map_or(KEY_STORES, |(_, places)| *places)
}
