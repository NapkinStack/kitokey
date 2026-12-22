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
