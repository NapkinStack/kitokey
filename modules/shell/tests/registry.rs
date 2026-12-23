//! The list of models Settings offer (D40, ADR-0010): the file in the repository is the list
//! shipped, and a list that does not read as one is refused whole — in a pull request by these
//! tests, and in Kitokey by the same reading.

use kitokey_shell::model;
use kitokey_shell::registry::{self, Good};

/// A list of one model, with `entry` as its only line's fields.
fn one(entry: &str) -> String {
    format!(r#"{{"version": 1, "whisper": [{{{entry}}}]}}"#)
}

const FINGERPRINT: &str = "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f";

fn entry(address: &str, bytes: &str, sha256: &str) -> String {
    format!(r#""address": "{address}", "bytes": {bytes}, "sha256": "{sha256}", "good": "faster""#)
}

#[test]
fn the_file_in_the_repository_is_the_list_shipped_and_it_reads() {
    let shipped = registry::read(registry::SHIPPED).expect("the list in modules/shell/registry reads");
    assert_eq!(shipped, registry::shipped());
    assert!(!shipped.is_empty());
    // The default model (ADR-0003) is offered first, said recommended.
    assert_eq!(shipped[0].published, model::DEFAULT);
    assert_eq!(shipped[0].good, Some(Good::Recommended));
    assert!(shipped.iter().all(|listed| registry::HOSTS.contains(&listed.published.host)));
}

#[test]
fn a_model_reads_with_its_host_from_its_address() {
    let listed = registry::read(&one(&entry(
        "https://huggingface.co/a/b/resolve/main/ggml-x.bin",
        "264464607",
        FINGERPRINT,
    )))
    .unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].published.host, "huggingface.co");
    assert_eq!(listed[0].published.bytes, 264_464_607);
    assert_eq!(listed[0].published.sha256, FINGERPRINT);
    assert_eq!(model::file(&listed[0].published), "ggml-x.bin");
    assert_eq!(listed[0].good, Some(Good::Faster));
}

#[test]
fn what_it_is_good_for_unknown_to_this_build_shows_the_model_without_a_sentence() {
    let text = one(
        r#""address": "https://huggingface.co/m.bin", "bytes": 1, "sha256": "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f", "good": "for-a-later-build""#,
    );
    assert_eq!(registry::read(&text).unwrap()[0].good, None);
    let without = one(
        r#""address": "https://huggingface.co/m.bin", "bytes": 1, "sha256": "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f""#,
    );
    assert_eq!(registry::read(&without).unwrap()[0].good, None);
}

#[test]
fn a_field_a_later_list_adds_is_read_past() {
    let text = r#"{"version": 1, "notes": "kept by NapkinStack", "whisper": [{"address": "https://huggingface.co/m.bin", "bytes": 1, "sha256": "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f", "languages": ["fr", "en"]}]}"#;
    assert_eq!(registry::read(text).unwrap().len(), 1);
}

#[test]
fn a_list_that_is_not_one_is_refused_whole() {
    let good = entry("https://huggingface.co/m.bin", "1", FINGERPRINT);
    let refused = [
        ("not JSON", "{ the list".to_string()),
        ("no version", r#"{"whisper": []}"#.to_string()),
        ("a version unknown", one(&good).replace(r#""version": 1"#, r#""version": 2"#)),
        ("no models", r#"{"version": 1, "whisper": []}"#.to_string()),
        ("another host", one(&entry("https://example.com/m.bin", "1", FINGERPRINT))),
        (
            "a host's look-alike",
            one(&entry("https://huggingface.co.example.com/m.bin", "1", FINGERPRINT)),
        ),
        ("not over HTTPS", one(&entry("http://huggingface.co/m.bin", "1", FINGERPRINT))),
        ("no file", one(&entry("https://huggingface.co/", "1", FINGERPRINT))),
        (
            "a file that is the folder above",
            one(&entry("https://huggingface.co/a/..", "1", FINGERPRINT)),
        ),
        (
            "a file that is the folder itself",
            one(&entry("https://huggingface.co/a/.", "1", FINGERPRINT)),
        ),
        (
            "a query",
            one(&entry("https://huggingface.co/a/m.bin?download=true", "1", FINGERPRINT)),
        ),
        ("a fragment", one(&entry("https://huggingface.co/a/m.bin#x", "1", FINGERPRINT))),
        (
            "a query before the file",
            one(&entry("https://huggingface.co/a?x=/m.bin", "1", FINGERPRINT)),
        ),
        (
            "a file with a separator of another system",
            one(&entry("https://huggingface.co/a/m\\\\.bin", "1", FINGERPRINT)),
        ),
        ("a size of zero", one(&entry("https://huggingface.co/m.bin", "0", FINGERPRINT))),
        (
            "a size that is no number",
            one(&entry("https://huggingface.co/m.bin", "\"264 MB\"", FINGERPRINT)),
        ),
        (
            "a fingerprint too short",
            one(&entry("https://huggingface.co/m.bin", "1", &FINGERPRINT[1..])),
        ),
        (
            "a fingerprint not hexadecimal",
            one(&entry("https://huggingface.co/m.bin", "1", &FINGERPRINT.replace('4', "g"))),
        ),
        (
            "a fingerprint in capitals",
            one(&entry("https://huggingface.co/m.bin", "1", &FINGERPRINT.to_uppercase())),
        ),
        (
            "one file twice",
            format!(
                r#"{{"version": 1, "whisper": [{{{good}}}, {{{}}}]}}"#,
                entry("https://huggingface.co/other/m.bin", "2", FINGERPRINT)
            ),
        ),
    ];
    for (what, text) in refused {
        assert!(registry::read(&text).is_err(), "{what} should be refused: {text}");
    }
}

#[test]
fn a_list_larger_than_64_kb_is_refused_before_it_is_read() {
    let padding = " ".repeat(registry::LIMIT);
    let text = format!("{}{padding}", one(&entry("https://huggingface.co/m.bin", "1", FINGERPRINT)));
    assert!(registry::read(&text).is_err());
}

/// The model the local engine writes the minutes with (ADR-0020, D142): named by the list as a
/// Whisper model is — its address, size and SHA-256, the sum the download is checked against.
#[test]
fn the_list_shipped_names_the_local_engine_s_model_with_its_size_and_sum() {
    let engine = registry::engine(registry::SHIPPED).expect("the list in modules/shell/registry names the engine's model");
    assert_eq!(model::file(&engine), kitokey_shell::llm::MODEL);
    assert_eq!(engine.host, "huggingface.co");
    assert_eq!(engine.bytes, 5_027_783_488);
    assert_eq!(engine.sha256, "d98cdcbd03e17ce47681435b5150e34c1417f50b5c0019dd560e4882c5745785");
}

#[test]
fn a_list_naming_no_model_for_the_engine_says_so_and_still_reads_for_whisper() {
    let text = one(&entry("https://huggingface.co/a/b/resolve/main/ggml-x.bin", "1", FINGERPRINT));
    assert_eq!(registry::engine(&text).unwrap_err(), "the list names no model for the engine");
    assert!(registry::read(&text).is_ok());
    let no_size = r#"{"version": 1, "whisper": [], "llm": [{"address": "https://huggingface.co/q.gguf", "bytes": 0, "sha256": "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f"}]}"#;
    assert_eq!(registry::engine(no_size).unwrap_err(), "the engine's model: no size");
}

/// The voices step's models (ADR-0023, D200): the list's `voices`, each entry its segmentation file
/// and its embedding file named as a Whisper model is, its clustering threshold and the hint under
/// which it met a spike's threshold. The first is the one the step runs with.
#[test]
fn the_list_shipped_names_the_voices_step_s_models_first_entry() {
    let voices = registry::voices(registry::SHIPPED).expect("the list in modules/shell/registry names the voices' models");
    let first = &voices[0];
    assert_eq!(
        first.segmentation.address,
        "https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/resolve/main/model.onnx"
    );
    assert_eq!(first.segmentation.bytes, 5_992_913);
    assert_eq!(
        first.segmentation.sha256,
        "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079"
    );
    assert_eq!(
        first.embedding.address,
        "https://huggingface.co/csukuangfj/speaker-embedding-models/resolve/main/3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx"
    );
    assert_eq!(first.embedding.bytes, 28_281_165);
    assert_eq!(
        first.embedding.sha256,
        "53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b"
    );
    assert_eq!(first.threshold, 0.5);
    assert_eq!(first.hint, registry::Hint::Exact);
    // Its files are no Whisper model's, nor each other's.
    let whisper: Vec<_> = registry::shipped().iter().map(|listed| model::file(&listed.published)).collect();
    for file in [model::file(&first.segmentation), model::file(&first.embedding)] {
        assert!(!whisper.contains(&file), "{file}");
    }
    assert_ne!(model::file(&first.segmentation), model::file(&first.embedding));
}

fn voices_entry(segmentation_sha: &str, hint: &str) -> String {
    format!(
        r#"{{"version": 1, "whisper": [{{{}}}], "voices": [{{"segmentation": {{"address": "https://huggingface.co/s/model.onnx", "bytes": 5, "sha256": "{segmentation_sha}"}}, "embedding": {{"address": "https://huggingface.co/e/emb.onnx", "bytes": 7, "sha256": "{FINGERPRINT}"}}, "threshold": 0.5{hint}}}]}}"#,
        entry("https://huggingface.co/m.bin", "1", FINGERPRINT)
    )
}

#[test]
fn a_voices_entry_reads_with_its_two_files_its_threshold_and_its_hint() {
    let voices = registry::voices(&voices_entry(FINGERPRINT, r#", "hint": "exact""#)).unwrap();
    assert_eq!(voices.len(), 1);
    assert_eq!(model::file(&voices[0].segmentation), "model.onnx");
    assert_eq!(model::file(&voices[0].embedding), "emb.onnx");
    assert_eq!(voices[0].embedding.bytes, 7);
    assert_eq!(voices[0].hint, registry::Hint::Exact);
    let none = registry::voices(&voices_entry(FINGERPRINT, r#", "hint": "none""#)).unwrap();
    assert_eq!(none[0].hint, registry::Hint::None);
}

#[test]
fn a_voices_entry_without_its_sha256_or_its_hint_is_refused_and_whisper_still_reads() {
    let refused = [
        ("no SHA-256", voices_entry("", r#", "hint": "exact""#)),
        ("a SHA-256 too short", voices_entry(&FINGERPRINT[1..], r#", "hint": "exact""#)),
        ("no hint", voices_entry(FINGERPRINT, "")),
        ("a hint unknown", voices_entry(FINGERPRINT, r#", "hint": "between 2 and 4""#)),
        (
            "another host",
            voices_entry(FINGERPRINT, r#", "hint": "exact""#).replace("huggingface.co/s/", "example.com/s/"),
        ),
        (
            "no threshold",
            voices_entry(FINGERPRINT, r#", "hint": "exact""#).replace(r#", "threshold": 0.5"#, ""),
        ),
        (
            "a threshold out of 0 to 1",
            voices_entry(FINGERPRINT, r#", "hint": "exact""#).replace("0.5", "1.5"),
        ),
        (
            "one file twice",
            voices_entry(FINGERPRINT, r#", "hint": "exact""#).replace("e/emb.onnx", "e/model.onnx"),
        ),
        ("no entry", one(&entry("https://huggingface.co/m.bin", "1", FINGERPRINT))),
        // An empty list names no model either: the step would run with none (lina, #1709 M1).
        (
            "an empty list",
            one(&entry("https://huggingface.co/m.bin", "1", FINGERPRINT)).replacen('{', r#"{"voices": [], "#, 1),
        ),
    ];
    for (what, text) in refused {
        assert!(registry::voices(&text).is_err(), "{what} should be refused: {text}");
        // A build that reads the list for Whisper reads past it.
        assert!(registry::read(&text).is_ok(), "{what}");
    }
}

/// The minutes' curated models (D224, PDR-0012 decision 3): on this computer, the list's `llm`, each
/// with its speed and its quality; for each service Settings offer, `services.<name>`, each with its
/// size too. A place shows 3 to 5 cards, one « Recommended », none made for code.
fn minutes_list(llm: &str, services: &str) -> String {
    format!(
        r#"{{"version": 1, "whisper": [{{{}}}], "llm": [{llm}], "services": {{{services}}}}}"#,
        entry("https://huggingface.co/m.bin", "1", FINGERPRINT)
    )
}

fn here(file: &str, keys: &str) -> String {
    here_needing(file, MEMORY, keys)
}

/// The memory a machine reports that a local model needs (D226): 8 GB, here, unless a test says another.
const MEMORY: u64 = 8_000_000_000;

fn here_needing(file: &str, memory: u64, keys: &str) -> String {
    format!(r#"{{"address": "https://huggingface.co/q/{file}", "bytes": 5, "sha256": "{FINGERPRINT}", "memory": {memory}{keys}}}"#)
}

fn online(id: &str, keys: &str) -> String {
    format!(r#"{{"id": "{id}"{keys}}}"#)
}

const KEYS: &str = r#", "speed": "medium", "quality": "very_good""#;
const SIZED: &str = r#", "size": "large", "speed": "medium", "quality": "very_good""#;

/// Three local models, the first recommended, and three models for each service offered.
fn curated() -> (String, String) {
    let llm = [
        here("a.gguf", &format!(r#"{KEYS}, "good": "recommended""#)),
        here("b.gguf", KEYS),
        here("c.gguf", KEYS),
    ]
    .join(", ");
    let services = registry_services(|name| {
        [
            online(&format!("{name}-1"), &format!(r#"{SIZED}, "good": "recommended""#)),
            online(&format!("{name}-2"), SIZED),
            online(&format!("{name}-3"), SIZED),
        ]
        .join(", ")
    });
    (llm, services)
}

fn registry_services(models: impl Fn(&str) -> String) -> String {
    kitokey_shell::providers::ONLINE
        .iter()
        .map(|service| format!(r#""{}": [{}]"#, service.name, models(service.name)))
        .collect::<Vec<_>>()
        .join(", ")
}

#[test]
fn the_list_shipped_curates_three_to_five_minutes_models_for_each_place_one_recommended_none_for_code() {
    let places = registry::minutes(registry::SHIPPED).expect("the list in modules/shell/registry curates the minutes' models");
    let mut named: Vec<&str> = places.iter().map(|place| place.place.as_str()).collect();
    let mut offered = vec!["here"];
    offered.extend(kitokey_shell::providers::ONLINE.iter().map(|service| service.name));
    assert_eq!(named.len(), offered.len(), "one place each: {named:?}");
    named.sort_unstable();
    offered.sort_unstable();
    assert_eq!(named, offered);
    for place in &places {
        let ids: Vec<&str> = place.models.iter().map(|model| model.id.as_str()).collect();
        assert!((3..=5).contains(&ids.len()), "{}: {ids:?}", place.place);
        // On this computer, one for each memory a computer has (D226): the test below names them.
        if place.place != "here" {
            assert_eq!(place.models.iter().filter(|model| model.recommended).count(), 1, "{}", place.place);
        }
        assert!(
            ids.iter().all(|id| !kitokey_shell::providers::for_code(id)),
            "{}: a model for code: {ids:?}",
            place.place
        );
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), ids.len(), "{}: a model twice", place.place);
    }
    // On this computer, « Recommended » is the model the engine writes with (ADR-0020).
    let here = places.iter().find(|place| place.place == "here").unwrap();
    let engine = registry::engine(registry::SHIPPED).unwrap();
    let recommended = here.models.iter().find(|model| model.recommended).unwrap();
    assert_eq!(recommended.id, model::file(&engine));
    assert_eq!(recommended.size, registry::Size::Bytes(engine.bytes));
}

#[test]
fn a_curated_model_reads_with_its_size_speed_and_quality() {
    let (llm, services) = curated();
    let places = registry::minutes(&minutes_list(&llm, &services)).unwrap();
    let here = places.iter().find(|place| place.place == "here").unwrap();
    assert_eq!(here.models[0].id, "a.gguf");
    assert_eq!(here.models[0].size, registry::Size::Bytes(5));
    assert_eq!(here.models[0].speed, registry::Speed::Medium);
    assert_eq!(here.models[0].quality, registry::Quality::VeryGood);
    assert!(here.models[0].recommended && !here.models[1].recommended);
    let openai = places.iter().find(|place| place.place == "OpenAI").unwrap();
    assert_eq!(openai.models[0].id, "OpenAI-1");
    assert_eq!(openai.models[0].size, registry::Size::Large);
}

#[test]
fn a_curated_model_without_its_speed_quality_or_size_or_a_place_without_one_recommended_is_refused() {
    let (llm, services) = curated();
    let refused = [
        (
            "a local model without its speed",
            llm.replacen(r#", "speed": "medium""#, "", 1),
            services.clone(),
        ),
        (
            "a local model without its quality",
            llm.replacen(r#", "quality": "very_good""#, "", 1),
            services.clone(),
        ),
        (
            "a service's model without its size",
            llm.clone(),
            services.replacen(r#", "size": "large""#, "", 1),
        ),
        (
            "a service's model without its speed",
            llm.clone(),
            services.replacen(r#", "size": "large", "speed": "medium""#, r#", "size": "large""#, 1),
        ),
        (
            "no local model recommended",
            llm.replacen(r#", "good": "recommended""#, "", 1),
            services.clone(),
        ),
        (
            "a local model without the memory it needs",
            llm.replacen(&format!(r#", "memory": {MEMORY}"#), "", 1),
            services.clone(),
        ),
        (
            "two local models recommended for the same memory",
            llm.replacen(&format!(r#"{KEYS}}}"#), &format!(r#"{KEYS}, "good": "recommended"}}"#), 1),
            services.clone(),
        ),
        (
            "a service with two recommended",
            llm.clone(),
            services.replacen(
                &format!(r#""OpenAI-2"{SIZED}"#),
                &format!(r#""OpenAI-2"{SIZED}, "good": "recommended""#),
                1,
            ),
        ),
        (
            "a service with none recommended",
            llm.clone(),
            services.replacen(r#", "good": "recommended""#, "", 1),
        ),
        ("a model for code", llm.clone(), services.replacen("OpenAI-2", "gpt-coder", 1)),
        ("a model twice", llm.clone(), services.replacen("OpenAI-2", "OpenAI-1", 1)),
        (
            "a place of two",
            llm.replacen(&format!(", {}", here("c.gguf", KEYS)), "", 1),
            services.clone(),
        ),
        (
            "a service offered left out",
            llm.clone(),
            services.replacen(r#""Mistral": ["#, r#""Not offered": ["#, 1),
        ),
    ];
    for (what, llm, services) in refused {
        let text = minutes_list(&llm, &services);
        assert!(registry::minutes(&text).is_err(), "{what} should be refused: {text}");
        // The list still reads for Whisper and for the engine's model.
        assert!(registry::read(&text).is_ok(), "{what}");
        assert!(registry::engine(&text).is_ok(), "{what}");
    }
}

#[test]
fn a_speed_or_quality_a_later_list_names_leaves_that_model_out_and_a_service_not_offered_is_read_past() {
    let (llm, services) = curated();
    // b.gguf's quality is a later build's word: the place still shows three, a, c and d.
    let later = llm.replacen(
        &here("b.gguf", KEYS),
        &here("b.gguf", r#", "speed": "medium", "quality": "for-a-later-build""#),
        1,
    );
    let llm = format!("{later}, {}", here("d.gguf", KEYS));
    let services = format!(r#"{services}, "Later": [{}]"#, online("later-1", SIZED));
    let places = registry::minutes(&minutes_list(&llm, &services)).unwrap();
    let here = places.iter().find(|place| place.place == "here").unwrap();
    let ids: Vec<&str> = here.models.iter().map(|model| model.id.as_str()).collect();
    assert_eq!(ids, ["a.gguf", "c.gguf", "d.gguf"]);
    assert!(places.iter().all(|place| place.place != "Later"));
}

/// D226 (ADR-0025 decision 3): each model on this computer says the memory it needs, and « Recommended » is, of the
/// models the list recommends, the largest the machine's memory holds; below them all, the smallest.
#[test]
fn recommended_on_this_computer_is_the_largest_recommended_model_the_memory_holds() {
    let recommended = format!(r#"{KEYS}, "good": "recommended""#);
    let llm = [
        here_needing("a.gguf", 14_000_000_000, &recommended),
        here_needing("b.gguf", 7_000_000_000, &recommended),
        here_needing("c.gguf", 28_000_000_000, KEYS),
    ]
    .join(", ");
    let (_, services) = curated();
    let places = registry::minutes(&minutes_list(&llm, &services)).unwrap();
    let here = places.iter().find(|place| place.place == "here").unwrap();
    assert_eq!(here.models[0].memory, Some(14_000_000_000));
    assert_eq!(here.models[2].memory, Some(28_000_000_000));
    for (memory, id) in [
        (32_000_000_000, "a.gguf"),
        (14_000_000_000, "a.gguf"),
        (13_999_999_999, "b.gguf"),
        (8_000_000_000, "b.gguf"),
        (4_000_000_000, "b.gguf"),
    ] {
        assert_eq!(registry::recommended(here, memory).id, id, "a computer reporting {memory} bytes");
    }
    // The service's places keep their one « Recommended », whatever the memory.
    assert!(
        places
            .iter()
            .filter(|place| place.place != "here")
            .all(|place| place.models.iter().all(|model| model.memory.is_none()))
    );
}

/// The model chosen on this computer, fetched as itself (D224): never « Recommended » under another's name.
#[test]
fn each_of_this_computer_s_models_is_published_under_its_own_file_and_no_other_is() {
    for id in ["Qwen3-4B-Q4_K_M.gguf", "Qwen3-8B-Q4_K_M.gguf", "Qwen3-14B-Q4_K_M.gguf"] {
        let published = registry::engine_named(registry::SHIPPED, id).unwrap();
        assert!(published.address.ends_with(id), "{id}: {}", published.address);
    }
    for id in ["", "absent.gguf", "ggml-large-v3-turbo-q8_0.bin"] {
        registry::engine_named(registry::SHIPPED, id).expect_err(id);
    }
}

#[test]
fn with_one_model_recommended_it_is_recommended_whatever_the_memory() {
    let (llm, services) = curated();
    let places = registry::minutes(&minutes_list(&llm, &services)).unwrap();
    let here = places.iter().find(|place| place.place == "here").unwrap();
    for memory in [1, MEMORY, u64::MAX] {
        assert_eq!(registry::recommended(here, memory).id, "a.gguf", "{memory}");
    }
}

#[test]
fn the_list_shipped_says_the_memory_each_local_model_needs_and_the_first_start_fetches_the_machine_s_recommended() {
    let places = registry::minutes(registry::SHIPPED).unwrap();
    let here = places.iter().find(|place| place.place == "here").unwrap();
    assert!(
        here.models.iter().all(|model| model.memory.is_some_and(|memory| memory > 0)),
        "{:?}",
        here.models
    );
    // Three, from Qwen's official repositories (the decider, 2026-12-22). The memory each needs is calculated: its file,
    // its whole context (40 960 tokens; ADR-0020 says the bytes a token) and 3 GB for the system and the engine, rounded up to 0.1 GB.
    let needs = |bytes: u64, a_token: u64| (bytes + 40_960 * a_token + 3_000_000_000).div_ceil(100_000_000) * 100_000_000;
    let listed: Vec<_> = here
        .models
        .iter()
        .map(|model| (model.id.as_str(), model.memory.unwrap(), model.recommended, model.graphics))
        .collect();
    assert_eq!(
        listed,
        [
            ("Qwen3-8B-Q4_K_M.gguf", needs(5_027_783_488, 147_456), true, None),
            ("Qwen3-4B-Q4_K_M.gguf", needs(2_497_280_256, 147_456), true, None),
            ("Qwen3-14B-Q4_K_M.gguf", needs(9_001_752_960, 163_840), false, Some(16)),
        ]
    );
    // A computer sold with 16 GB, less what its graphics keep, is recommended Qwen3-8B; one with 8 GB, Qwen3-4B;
    // Qwen3-14B is chosen by the person alone.
    for (memory, id) in [
        (64_000_000_000, "Qwen3-8B-Q4_K_M.gguf"),
        (15_000_000_000, "Qwen3-8B-Q4_K_M.gguf"),
        (8_000_000_000, "Qwen3-4B-Q4_K_M.gguf"),
    ] {
        assert_eq!(registry::recommended(here, memory).id, id, "{memory}");
    }
    // A computer with memory enough fetches the engine's model of ADR-0020 (Qwen3-8B); any other, its own
    // « Recommended », the memory stood in.
    assert_eq!(
        registry::engine_for(registry::SHIPPED, u64::MAX).unwrap(),
        registry::engine(registry::SHIPPED).unwrap()
    );
    for memory in [1, 4_000_000_000, 8_000_000_000, 12_000_000_000, 16_000_000_000] {
        let fetched = registry::engine_for(registry::SHIPPED, memory).unwrap();
        assert_eq!(model::file(&fetched), registry::recommended(here, memory).id, "{memory}");
    }
}

#[test]
fn this_computer_says_its_memory() {
    let memory = registry::this_computer_memory().expect("the system reports the memory it has");
    assert!(memory > 1 << 30, "{memory} bytes");
    // The engine writes with, and the first start fetches, this computer's « Recommended ».
    let fetched = registry::engine_for(registry::SHIPPED, memory).unwrap();
    assert_eq!(kitokey_shell::llm::model(), model::file(&fetched));
}

/// D241: what an entry says of how its model is started, and the engine it needs.
fn here_with(field: &str) -> Result<Vec<registry::Place>, String> {
    let (llm, services) = curated();
    let llm = llm.replacen(&here("b.gguf", KEYS), &here("b.gguf", &format!("{KEYS}, {field}")), 1);
    registry::minutes(&minutes_list(&llm, &services))
}

#[test]
fn a_local_model_says_its_context_its_sampling_and_whether_it_reasons_or_is_started_as_before() {
    let local = |field: &str| here_with(field).unwrap()[0].models[1].local.clone().unwrap();
    let bare = local(r#""a_later_field": 1"#);
    assert_eq!((bare.context, bare.options.len()), (kitokey_shell::llm::WHOLE_CONTEXT, 0));
    assert_eq!(local(r#""context": 8192"#).context, 8_192);
    assert_eq!(local(r#""reasoning": true"#).options, ["--reasoning", "on"]);
    assert_eq!(local(r#""reasoning": false"#).options, ["--reasoning", "off"]);
    // Each bound held at its last value; a setting this build does not know is read past.
    for (said, options) in [
        (r#""temperature": 0"#, "--temp 0"),
        (r#""temperature": 2"#, "--temp 2"),
        (r#""top_p": 1.0"#, "--top-p 1.0"),
        (r#""min_p": 1"#, "--min-p 1"),
        (r#""top_k": 0"#, "--top-k 0"),
        (r#""top_k": 1000"#, "--top-k 1000"),
        (r#""presence_penalty": -2"#, "--presence-penalty -2"),
        (r#""presence_penalty": 2.0"#, "--presence-penalty 2.0"),
        (r#""a_later_one": "x", "top_k": 64"#, "--top-k 64"),
    ] {
        assert_eq!(local(&format!(r#""sampling": {{{said}}}"#)).options.join(" "), options);
    }
}

#[test]
fn a_setting_that_is_not_one_refuses_the_list() {
    for field in [
        r#""context": 8191"#,
        r#""context": "40960""#,
        r#""context": -1"#,
        r#""reasoning": "off""#,
        r#""reasoning": null"#,
        r#""sampling": []"#,
        r#""sampling": {"temperature": 2.1}"#,
        r#""sampling": {"temperature": -0.1}"#,
        r#""sampling": {"temperature": "1 --host 0.0.0.0"}"#,
        r#""sampling": {"top_p": 1.1}"#,
        r#""sampling": {"min_p": 1.1}"#,
        r#""sampling": {"top_k": 1001}"#,
        r#""sampling": {"top_k": 20.5}"#,
        r#""sampling": {"presence_penalty": -2.1}"#,
        r#""sampling": {"presence_penalty": 2.1}"#,
        r#""engine": "b12774""#,
        r#""engine": 12774.5"#,
    ] {
        assert!(here_with(field).is_err(), "{field}");
    }
}

#[test]
fn a_model_that_needs_a_later_engine_is_left_out_and_the_rest_of_the_list_kept() {
    let build = kitokey_shell::llm::BUILD;
    let ids = |field: &str| -> Vec<String> { here_with(field).unwrap()[0].models.iter().map(|model| model.id.clone()).collect() };
    assert_eq!(ids(&format!(r#""engine": {build}"#)), ["a.gguf", "b.gguf", "c.gguf"]);
    // Two are left of three: the list is no less a list. What a later engine is told is not this build's to judge.
    assert_eq!(
        ids(&format!(r#""engine": {}, "reasoning": "high""#, build + 1)),
        ["a.gguf", "c.gguf"]
    );
    // The only one recommended needs it: the largest left the memory holds is.
    let (_, services) = curated();
    let later = format!(r#"{KEYS}, "good": "recommended", "engine": {}"#, build + 1);
    let llm = [
        here_needing("a.gguf", 9_000_000_000, &later),
        here_needing("b.gguf", 7_000_000_000, KEYS),
        here_needing("c.gguf", 5_000_000_000, KEYS),
    ];
    let places = registry::minutes(&minutes_list(&llm.join(", "), &services)).unwrap();
    for (memory, id) in [(9_000_000_000, "b.gguf"), (6_000_000_000, "c.gguf"), (1, "c.gguf")] {
        assert_eq!(registry::recommended(&places[0], memory).id, id, "{memory}");
    }
    // None is left: no list for this build.
    let none = [1, 2, 3].map(|at| here_needing(&format!("{at}.gguf"), at, &later)).join(", ");
    assert!(registry::minutes(&minutes_list(&none, &services)).is_err());
}

/// D241: a model is changed by the list alone, so nothing else names one of its files.
#[test]
fn no_source_names_a_minutes_model_s_file_nor_reads_the_list_shipped_past_the_one_held() {
    fn files(folder: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(folder).unwrap().map(Result::unwrap) {
            match entry.path() {
                path if path.is_dir() => files(&path, found),
                path => found.push(path),
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    for folder in ["src", "ui", "tests", "scripts"] {
        files(&root.join(folder), &mut found);
    }
    let places = registry::shipped().places;
    let names: Vec<&str> = places[0].models.iter().map(|model| model.id.as_str()).collect();
    assert!(names.len() >= 3 && found.len() > 100, "{names:?}, {} files", found.len());
    let mut wrong = Vec::new();
    for file in found {
        // A picture or a compiled script holds no sentence of ours.
        let Ok(text) = std::fs::read_to_string(&file) else { continue };
        wrong.extend(
            names
                .iter()
                .filter(|name| text.contains(**name))
                .map(|name| format!("{}: {name}", file.display())),
        );
        if file.starts_with(root.join("src")) && !file.ends_with("registry.rs") && text.contains("registry::SHIPPED") {
            wrong.push(format!("{}: the list shipped", file.display()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// D241: the size a screen says is its entry's: no sentence holds one of its own.
#[test]
fn no_sentence_says_a_size_of_its_own() {
    use kitokey_shell::words::{Language, window};
    for language in [Language::English, Language::French] {
        let said = serde_json::to_string(&window(language))
            .unwrap()
            .replace(['\u{a0}', '\u{202f}'], " ");
        for unit in [" GB", " Go", " MB", " Mo"] {
            for (at, _) in said.match_indices(unit) {
                assert!(
                    !said[..at].ends_with(|before: char| before.is_ascii_digit()),
                    "{language:?}: …{}",
                    &said[at.saturating_sub(20)..at + 3]
                );
            }
        }
    }
}
