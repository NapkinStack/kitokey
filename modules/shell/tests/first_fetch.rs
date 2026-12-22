//! The engine's model a computer short of memory writes with and fetches first (D226). Alone in its program: the
//! memory is read once a run.

use kitokey_shell::{llm, model, registry};

#[test]
fn a_computer_short_of_memory_fetches_the_smaller_model() {
    // SAFETY: the only test of this program, before anything reads the environment.
    unsafe { std::env::set_var("KITOKEY_MEMORY", "8000000000") };
    assert_eq!(registry::this_computer_memory(), Some(8_000_000_000));
    assert_eq!(llm::model(), "Qwen3-4B-Q4_K_M.gguf");
    let fetched = registry::engine_named(registry::SHIPPED, llm::model()).unwrap();
    assert_eq!((model::file(&fetched), fetched.bytes), (llm::model(), 2_497_280_256));
}
