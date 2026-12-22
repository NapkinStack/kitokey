//! The words of the engines and their models (D223, D40): where a key is kept, in each system's own word, and a model
//! offered with its size and its host. Moved out of `tests/words.rs`, which may only shrink (D233).

use kitokey_shell::words::{self, Failure, Language};

const BOTH: [Language; 2] = [Language::English, Language::French];

#[test]
fn the_model_is_offered_with_its_size_and_host_and_its_fetch_is_said() {
    for language in BOTH {
        let entry = words::download(language, 874_188_075, "huggingface.co");
        assert!(entry.contains("874") && entry.contains("huggingface.co"), "{entry}");
        // The notice names the very entry to choose, and keeps the recording.
        let needed = words::model_needed(language, 874_188_075, "huggingface.co");
        assert!(needed.body.contains(&entry), "{}", needed.body);
        let kept = if language == Language::French {
            "L’enregistrement est conservé"
        } else {
            "The recording is saved"
        };
        assert!(needed.body.contains(kept), "{}", needed.body);
        assert!(words::downloading(language, 37).contains("37"));
        // While it comes, its share; every byte there, the check — never "100 %" for a while.
        assert_eq!(words::fetching(language, 0, 874), words::downloading(language, 0));
        assert_eq!(words::fetching(language, 437, 874), words::downloading(language, 50));
        assert_eq!(words::fetching(language, 873, 874), words::downloading(language, 99));
        let checking = words::fetching(language, 874, 874);
        assert!(
            !checking.contains('%') && checking != words::downloading(language, 100),
            "{checking}"
        );
        let refused = words::fetched(&Err("what came is not the published model".into()), true, language);
        assert!(!refused.body.contains("published model"), "{}", refused.body);
        assert_ne!(words::fetched(&Ok(()), true, language).title, refused.title);
        // Another than the one chosen: no transcript said begun, the choice left to the user (D37).
        assert_ne!(
            words::fetched(&Ok(()), false, language).body,
            words::fetched(&Ok(()), true, language).body
        );
    }
    assert_eq!(words::fetched(&Ok(()), true, Language::French).title, "Modèle prêt");
}

/// D223: where a key is kept is said in each system's own word, never « the system keychain »: Apple's Keychain (its
/// app, « Trousseau d'accès » in French), GNOME's and KDE's keyring (« trousseau de clés »), and Windows' Credential
/// Manager (« Gestionnaire d'identification »). Each word is checked here for each system, whatever system runs this.
#[test]
fn where_a_key_is_kept_is_said_in_each_systems_own_word() {
    use words::{System, key_store};
    for (system, english, french) in [
        (System::MacOs, "Keychain", "le Trousseau d’accès"),
        (System::Linux, "your keyring", "le trousseau de clés"),
        (System::Windows, "Credential Manager", "le Gestionnaire d’identification"),
    ] {
        assert_eq!(key_store(system, Language::English), english, "{system:?}");
        assert_eq!(key_store(system, Language::French), french, "{system:?}");
    }
    for language in BOTH {
        let said = words::window(language);
        let store = key_store(System::current(), language);
        for (name, sentence) in [
            ("models_note", said.settings.models_note.to_string()),
            ("destination_address_said", said.list.destination_address_said.to_string()),
            ("key_not_kept", said.settings.key_not_kept.to_string()),
            ("Failure::Keyring", words::failure(Failure::Keyring, language)),
        ] {
            assert!(sentence.contains(store), "{name}, {language:?}: {sentence}");
            for vague in ["system keychain", "trousseau du système"] {
                assert!(!sentence.contains(vague), "{name}, {language:?}: {sentence}");
            }
        }
    }
}
