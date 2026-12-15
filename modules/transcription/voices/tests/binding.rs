//! The binding to sherpa-onnx links and answers on this system (D199's first day): models that do
//! not exist are refused by sherpa-onnx itself, in its own words, not a crash.

use std::process::Command;

#[test]
fn models_that_do_not_exist_are_refused() {
    let out = Command::new(env!("CARGO_BIN_EXE_kitokey-voices"))
        .args(["no-such-segmentation.onnx", "no-such-embedding.onnx"])
        .output()
        .expect("the program starts");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr: {stderr}");
    // sherpa-onnx's own line: the library was called, not a refusal written before it.
    assert!(stderr.contains("does not exist"), "{stderr}");
    assert!(stderr.contains("the models were refused"), "{stderr}");
}
