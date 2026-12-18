//! The binding to sherpa-onnx links and answers on this system (D199's first day): on a meeting
//! ready to be told, models that do not exist are refused by sherpa-onnx itself, in its own words,
//! not a crash, and nothing is written.

use std::{fs, process::Command};

#[test]
fn models_that_do_not_exist_are_refused() {
    let folder = tempfile::tempdir().unwrap();
    let at = folder.path();
    fs::write(
        at.join("session.json"),
        r#"{"contract":"session-audio/v1","started":"2026-12-15T10:30:00+01:00","stopped":"2026-12-15T10:31:00+01:00"}"#,
    )
    .unwrap();
    let silence = b"RIFF\xff\xff\xff\xffWAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data\xff\xff\xff\xff\0\0\0\0";
    fs::write(at.join("me.wav"), silence).unwrap();
    fs::write(at.join("others.wav"), silence).unwrap();
    fs::write(
        at.join("transcript.jsonl"),
        "{\"type\":\"complete\",\"duration\":0.0,\"made\":\"2026-12-15T10:42:07+01:00\"}\n",
    )
    .unwrap();
    let hint = r#"{"contract":"voices/v1","hint":2}"#;
    fs::write(at.join("voices.json"), hint).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
        .arg(at)
        .args([
            "--segmentation",
            "no-such-segmentation.onnx",
            "--embedding",
            "no-such-embedding.onnx",
            "--threshold",
            "0.5",
        ])
        .env("KITOKEY_LOG", "off")
        .output()
        .expect("the program starts");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr: {stderr}");
    // sherpa-onnx's own line: the library was called, not a refusal written before it.
    assert!(stderr.contains("does not exist"), "{stderr}");
    assert!(stderr.contains("the models were refused"), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).lines().last(), Some(r#"{"event":"failed"}"#));
    assert_eq!(fs::read_to_string(at.join("voices.json")).unwrap(), hint);
}
