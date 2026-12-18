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
