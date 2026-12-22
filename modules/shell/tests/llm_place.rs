//! #1797: where `kitokey-llm` runs, read from what the built one writes — its real lines, no stand-in's.

use kitokey_shell::llm;

/// What the built `kitokey-llm` (b12774) wrote of its devices on a computer with a graphics card, 2026-12-22, started as
/// the window starts it but for the arguments named: every line of its log that names one, in order (#1797).
const ON_THE_CARD: &str = "\
0.00.037.391 I llama_prepare_model_devices: using device Vulkan0 (AMD Radeon 860M Graphics (RADV KRACKAN1)) (0000:c4:00.0) - 17856 MiB free
0.00.037.976 I load_tensors: offloaded 6/6 layers to GPU
0.00.037.977 I load_tensors:      Vulkan0 model buffer size =     0.99 MiB
0.00.037.977 I load_tensors:  Vulkan_Host model buffer size =     0.13 MiB
0.00.039.829 I llama_kv_cache:    Vulkan0 KV buffer size =     1.25 MiB
0.00.040.316 W resolve_fused_ops: layer 0 is assigned to device Vulkan0 but Flash Attention over K/V rows is assigned to device CPU (usually due to missing support)
0.00.045.040 I sched_reserve:    Vulkan0 compute buffer size =     3.52 MiB";
/// `--device none`.
const NO_DEVICE: &str = "\
0.00.050.007 I load_tensors: offloaded 6/6 layers to GPU
0.00.050.007 I load_tensors:   CPU_Mapped model buffer size =     1.12 MiB
0.00.050.391 I llama_kv_cache:        CPU KV buffer size =     1.25 MiB
0.00.050.902 I sched_reserve:        CPU compute buffer size =     3.68 MiB";
/// `-ngl 0`: a card taken, given no layer.
const NO_LAYER: &str = "\
0.00.050.855 I llama_prepare_model_devices: using device Vulkan0 (AMD Radeon 860M Graphics (RADV KRACKAN1)) (0000:c4:00.0) - 17856 MiB free
0.00.051.877 I load_tensors: offloaded 0/6 layers to GPU
0.00.051.877 I load_tensors:  Vulkan_Host model buffer size =     1.17 MiB
0.00.052.709 I llama_kv_cache:        CPU KV buffer size =     1.25 MiB
0.00.053.682 I sched_reserve:    Vulkan0 compute buffer size =     1.64 MiB";
/// Without `-lv 4`, on the card.
const DEFAULT_LEVEL: &str = "\
0.00.087.185 W resolve_fused_ops: layer 0 is assigned to device Vulkan0 but Flash Attention over K/V rows is assigned to device CPU (usually due to missing support)
0.00.249.554 I srv  server_on_li: listening on http://127.0.0.1:18197";

#[test]
fn where_the_engine_runs_is_read_from_what_the_built_one_writes() {
    let place = |log: &str| log.lines().fold(None, llm::place_said);
    assert_eq!(place(ON_THE_CARD).as_deref(), Some("Vulkan0"));
    assert_eq!(place(NO_DEVICE).as_deref(), Some("processor"));
    assert_eq!(
        place(NO_LAYER).as_deref(),
        Some("processor"),
        "a card given no layer writes nothing"
    );
    assert_eq!(place(DEFAULT_LEVEL), None, "silence is no witness");
    // Layers on both, whichever is said first: the card's.
    let both = |first: &str, then: &str| {
        place(&format!(
            "I llama_kv_cache: {first} KV buffer size = 1 MiB\nI llama_kv_cache: {then} KV buffer size = 1 MiB"
        ))
    };
    assert_eq!(both("CPU", "Vulkan0").as_deref(), Some("Vulkan0"));
    assert_eq!(both("Vulkan0", "CPU").as_deref(), Some("Vulkan0"));
}

#[test]
fn where_the_minutes_were_made_is_kept_beside_the_settings_for_the_minutes_it_made_alone() {
    // D186: the place is kept in the shell's own file, each meeting by its folder's name with the `made`
    // of the minutes the engine wrote; minutes made again, or restored, say nothing.
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("state").join("minutes-ran.json");
    let made = "2026-12-14T10:00:00+01:00";
    assert_eq!(llm::ran_on(&file, "standup", Some(made)), None, "no file, nothing said");
    llm::keep_ran(&file, "standup", made, "Vulkan0").unwrap();
    llm::keep_ran(&file, "retro", made, "processor").unwrap();
    assert_eq!(llm::ran_on(&file, "standup", Some(made)).as_deref(), Some("Vulkan0"));
    assert_eq!(llm::ran_on(&file, "retro", Some(made)).as_deref(), Some("processor"));
    assert_eq!(
        llm::ran_on(&file, "standup", Some("2026-12-14T11:00:00+01:00")),
        None,
        "other minutes"
    );
    assert_eq!(llm::ran_on(&file, "standup", None), None, "minutes that say no time");
    assert_eq!(llm::ran_on(&file, "planning", Some(made)), None, "another meeting");
    llm::keep_ran(&file, "standup", "2026-12-14T11:00:00+01:00", "processor").unwrap();
    assert_eq!(
        llm::ran_on(&file, "standup", Some(made)),
        None,
        "made again: the earlier place is gone"
    );
    assert_eq!(
        llm::ran_on(&file, "standup", Some("2026-12-14T11:00:00+01:00")).as_deref(),
        Some("processor")
    );
    // Unreadable, or a place out of bounds: nothing said, never a meeting lost.
    std::fs::write(&file, "{").unwrap();
    assert_eq!(llm::ran_on(&file, "standup", Some(made)), None);
    std::fs::write(&file, format!(r#"{{"standup":{{"made":"{made}","ran_on":"Vulkan0\n"}}}}"#)).unwrap();
    assert_eq!(llm::ran_on(&file, "standup", Some(made)), None);
}
