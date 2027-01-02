//! What kitokey-llm says of why it fails, read as one word.

use kitokey_shell::llm::{Why, why_said};

/// Why kitokey-llm ended is a word in the log, never its line, which names the model's folder. The lines are b12774's.
#[test]
fn why_the_engine_ended_is_read_from_what_it_says_as_one_word() {
    for (line, why) in [
        (
            "0.00 E ggml_backend_vk_buffer_type_alloc_buffer: vk::Device::allocateMemory: ErrorOutOfDeviceMemory",
            Some(Why::Memory),
        ),
        (
            "0.00 E alloc_tensor_range: failed to allocate Vulkan0 buffer of size 7",
            Some(Why::Memory),
        ),
        (
            "0.00 E llama_model_load: error loading model: unable to allocate Vulkan0 buffer",
            Some(Why::Memory),
        ),
        ("0.00 E ggml_vulkan: device lost on Vulkan0", Some(Why::DeviceLost)),
        (
            "0.00 E llama_model_load: error loading model: llama_model_loader: failed to load model from /nowhere/a.gguf",
            Some(Why::Model),
        ),
        ("0.00 I llama_model_loader: loaded meta data with 0 key-value pairs", None),
    ] {
        assert_eq!(why_said(line), why, "{line}");
    }
    assert!(
        Some(Why::Memory) > Some(Why::Model),
        "the model not loaded, said after it, does not hide the memory"
    );
}
