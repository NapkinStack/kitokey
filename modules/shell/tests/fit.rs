//! Whether a computer's memory holds what the minutes' engine takes for a meeting (D279), with the list shipped.

mod shell_sources;

use kitokey_shell::{
    fit::{self, Fit},
    llm,
    registry::{self, Curated},
};

/// The smallest model recommended here, by its file: the one a computer sold with 8 GB is given (D242).
fn smallest() -> Curated {
    let here = registry::minutes(registry::SHIPPED).unwrap().swap_remove(0);
    let recommended = here.models.into_iter().filter(|model| model.recommended);
    recommended
        .min_by_key(|model| model.local.as_ref().unwrap().published.bytes)
        .unwrap()
}

/// 8 GB as a system reports them, less what the machine keeps for itself.
const EIGHT: u64 = 8_300_000_000;

#[test]
fn eight_bits_are_used_only_where_sixteen_would_not_fit() {
    let model = smallest();
    // A 37-minute meeting asks for 32,768 tokens (#1798): 10.3 GB at 16 bits, 8.1 GB at 8.
    assert_eq!(fit::of(&model, 32_768, 16 << 30), Fit::Whole);
    assert_eq!(fit::of(&model, 32_768, 10_400_000_000), Fit::Whole);
    assert_eq!(fit::of(&model, 32_768, 10_200_000_000), Fit::EightBits);
    assert_eq!(fit::of(&model, 32_768, EIGHT), Fit::EightBits);
    // A short one fits as it is; a longer one does not, even at 8 bits.
    assert_eq!(fit::of(&model, 16_384, EIGHT), Fit::Whole);
    assert_eq!(fit::of(&model, 40_960, EIGHT), Fit::TooLarge);
}

/// A person may start one too large all the same (S6): its context is at 8 bits there too, the least it can take.
#[test]
fn a_model_the_memory_holds_not_at_sixteen_bits_is_started_at_eight() {
    let eight = ["--cache-type-k", "q8_0", "--cache-type-v", "q8_0"];
    assert!(Fit::Whole.options().is_empty());
    assert_eq!(Fit::EightBits.options(), eight);
    assert_eq!(Fit::TooLarge.options(), eight);
}

#[test]
fn a_model_the_list_says_too_little_of_is_started_as_before() {
    let mut model = smallest();
    for memory in [None, Some(1), Some(model.local.as_ref().unwrap().published.bytes + 3_000_000_000)] {
        model.memory = memory;
        assert_eq!(fit::of(&model, 40_960, 1), Fit::Whole, "{memory:?}");
    }
}

/// The memory unknown (`u64::MAX`) judges nothing too large, and no model shipped is started at 8 bits on the memory
/// the list asks for it.
#[test]
fn a_model_shipped_keeps_sixteen_bits_on_the_memory_it_asks_for() {
    for model in registry::minutes(registry::SHIPPED).unwrap().swap_remove(0).models {
        let whole = model.local.as_ref().unwrap().context;
        assert_eq!(fit::of(&model, whole, model.memory.unwrap()), Fit::Whole, "{}", model.id);
        assert_eq!(fit::of(&model, whole, u64::MAX), Fit::Whole, "{}", model.id);
    }
}

/// Too large, the page offers the largest that holds this meeting, or nothing.
#[test]
fn what_fits_in_its_place_is_the_largest_that_holds_the_meeting() {
    let models = registry::minutes(registry::SHIPPED).unwrap().swap_remove(0).models;
    let of = |context, memory| fit::instead(&models, context, memory).map(|model| model.id.clone());
    assert_eq!(of(8_192, EIGHT), Some(smallest().id));
    assert_eq!(of(32_768, EIGHT), Some(smallest().id), "held with its context at 8 bits");
    assert_eq!(of(40_960, EIGHT), None);
    let largest = models.iter().max_by_key(|model| model.memory).unwrap();
    assert_eq!(of(8_192, u64::MAX), Some(largest.id.clone()));
}

/// Where the engine is expected to write next: where it wrote last, whatever the meeting's day.
#[test]
fn the_engine_is_expected_where_it_wrote_last() {
    let file = std::env::temp_dir().join(format!("kitokey-fit-ran-{}.json", std::process::id()));
    let _ = std::fs::remove_file(&file);
    assert_eq!(llm::last_ran_on(&file), None);
    llm::keep_ran(&file, "2026-12-20_10-00", "2026-12-26T10:00:00+01:00", llm::PROCESSOR).unwrap();
    llm::keep_ran(&file, "2026-12-25_10-00", "2026-12-26T10:30:00+02:00", "Vulkan0").unwrap();
    let last = llm::last_ran_on(&file);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(last.as_deref(), Some(llm::PROCESSOR));
}

/// The summary that would start by itself waits for a person only where this computer's engine would write a first one
/// in more than its memory.
#[test]
fn a_first_summary_too_large_for_the_memory_does_not_start_by_itself() {
    let model = smallest().id;
    let folder = std::env::temp_dir().join(format!("kitokey-held-back-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let written = |text: &str| {
        let head = r#"{"type":"header","contract":"transcript/v1","engine":"whisper.cpp","model":"m","language":null,"context":null}"#;
        let line = format!(r#"{{"type":"segment","speaker":"me","track":"local","start":0.0,"end":1.0,"text":"{text}"}}"#);
        let end = r#"{"type":"complete","duration":1.0}"#;
        std::fs::write(folder.join("transcript.jsonl"), format!("{head}\n{line}\n{end}\n")).unwrap();
    };
    let held = |provider: &str, memory| llm::held_back(&folder, (provider, &model), memory);
    written(&"Bonjour. ".repeat(9000));
    assert!(held(llm::MARKER, EIGHT), "a long meeting, 8 GB");
    assert!(!held(llm::MARKER, 16 << 30), "the same, 16 GB");
    assert!(!held(llm::MARKER, 10_400_000_000), "the same, held with its context at 8 bits");
    assert!(!held("https://api.mistral.ai/v1", EIGHT), "a service writes it");
    assert!(
        !llm::held_back(&folder, (llm::MARKER, "mine.gguf"), EIGHT),
        "a file the list says nothing of"
    );
    std::fs::write(folder.join("minutes.md"), "one there").unwrap();
    assert!(!held(llm::MARKER, EIGHT), "one there is made again as asked");
    std::fs::remove_file(folder.join("minutes.md")).unwrap();
    written("Bonjour.");
    assert!(!held(llm::MARKER, EIGHT), "a short meeting");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// Read from the source, no meeting being recorded here: what starts by itself asks it first, a person's press never does.
#[test]
fn a_press_starts_a_summary_whatever_the_memory() {
    let shell = shell_sources::shell();
    let body = |name: &str| {
        let from = shell.find(&format!("\nfn {name}(")).unwrap_or_else(|| panic!("no fn {name}"));
        &shell[from..from + shell[from..].find("\n}\n").unwrap()]
    };
    for by_itself in ["transcribe", "look_again", "confidential_set"] {
        assert!(body(by_itself).contains("held_back(&shell, &folder)"), "{by_itself}");
    }
    for pressed in [
        "minutes_asked",
        "minutes_again",
        "minutes_redo",
        "make_minutes",
        "write_minutes",
        "write_minutes_from",
    ] {
        assert!(!body(pressed).contains("held_back"), "{pressed}");
    }
}
