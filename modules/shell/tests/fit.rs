//! Whether a computer's memory holds what the minutes' engine takes for a meeting (D279), with the list shipped.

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
    llm::keep_ran(&file, "2026-12-25_10-00", "2026-12-25T11:00:00+01:00", "Vulkan0").unwrap();
    let last = llm::last_ran_on(&file);
    std::fs::remove_file(&file).unwrap();
    assert_eq!(last.as_deref(), Some(llm::PROCESSOR));
}
