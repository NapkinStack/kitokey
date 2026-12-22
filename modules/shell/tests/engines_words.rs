//! The words of the engines and their models (D223, D40): a model offered with its size and its host, and named as the
//! page names it. Moved out of `tests/words.rs`, which may only shrink (D233).

use kitokey_shell::words::{self, Language};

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

#[test]
fn a_model_is_said_as_the_page_says_it() {
    // Each as the page's modelSaid says it (node, on window.js's function, 2026-11-12).
    for (model, said) in [
        ("mistral:latest", "Mistral"),
        ("mistral:7b", "Mistral 7b"),
        ("mistral-small-latest", "Mistral Small"),
        ("qwen3:8b", "Qwen3 8b"),
        ("anthropic/claude-sonnet-4-5", "Claude Sonnet 4.5"),
        ("gpt-4.1-mini", "GPT 4.1 Mini"),
        ("llama3.1:8b-instruct-q4_K_M", "Llama3.1 8b Instruct"),
        ("deepseek-coder:6.7b", "Deepseek Coder 6.7b"),
        ("gemma3:27b-it-qat", "Gemma3 27b It"),
        ("mistral-small3.2:24b-instruct-2506-q4_K_M", "Mistral Small3.2 24b Instruct 2506"),
        ("openai/gpt-4o-2024-08-06", "GPT 4o"),
        ("Qwen/Qwen2.5-7B-Instruct-GGUF", "Qwen2.5 7B Instruct GGUF"),
        ("model.Q5_K_M.gguf", "Model"),
        ("phi4:14b-fp16", "Phi4 14b"),
        ("q4_K_M", "q4_K_M"),
        ("llama-3-8b-int8", "Llama 3 8b"),
        ("claude-3-5-haiku-20241022", "Claude 3.5 Haiku"),
        ("x/", "X"),
        ("a b", "A B"),
    ] {
        assert_eq!(words::model_said(model), said, "{model}");
    }
}

#[test]
fn the_menu_s_model_entry_and_its_notice_say_its_size_as_the_window_does_in_french() {
    // The window says « 874 Mo », « 1,6 Go » (window.js `size`); the Kitokey menu's entry and the
    // notice that names it say the size the same way (#1480).
    assert_eq!(
        words::download(Language::French, 874_188_075, "huggingface.co"),
        "Télécharger le modèle (874\u{a0}Mo, huggingface.co)"
    );
    let needed = words::model_needed(Language::French, 1_624_555_275, "huggingface.co");
    assert!(
        needed
            .body
            .contains("«\u{a0}Télécharger le modèle (1,6\u{a0}Go, huggingface.co)\u{a0}»"),
        "{}",
        needed.body
    );
    // In English, the entry is unchanged.
    assert_eq!(
        words::download(Language::English, 874_188_075, "huggingface.co"),
        "Download the model (874 MB, huggingface.co)"
    );
    assert_eq!(
        words::download(Language::English, 1_624_555_275, "huggingface.co"),
        "Download the model (1.6 GB, huggingface.co)"
    );
}

#[test]
fn the_engine_s_no_room_says_its_sizes_as_the_window_does_in_french() {
    // The offer's button says « 10 000 000 Go » (window.js `size`); its refusal, on the same card,
    // says the sizes the same way: French units, digits grouped, a decimal comma (#1478).
    let no_room = |needed, free| words::llm_fetched(&Err(kitokey_shell::model::Failed::NoRoom { needed, free }), Language::French).body;
    assert_eq!(
        no_room(10_000_000_000_000_000, 59_200_000_000),
        "Il faut 10\u{202f}000\u{202f}000\u{a0}Go et 59\u{a0}Go sont libres. Libérez de l’espace, puis réessayez."
    );
    assert_eq!(
        no_room(5_027_783_488, 1_240_000_000),
        "Il faut 5\u{a0}Go et 1,2\u{a0}Go sont libres. Libérez de l’espace, puis réessayez."
    );
    assert_eq!(
        no_room(999_999_999, 874_188_075),
        "Il faut 1\u{a0}Go et 874\u{a0}Mo sont libres. Libérez de l’espace, puis réessayez."
    );
    // In English, the sentence is unchanged.
    assert_eq!(
        words::llm_fetched(
            &Err(kitokey_shell::model::Failed::NoRoom {
                needed: 5_027_783_488,
                free: 1_240_000_000
            }),
            Language::English
        )
        .body,
        "It needs 5.0 GB and 1.2 GB is free. Free up some space, then try again."
    );
}
