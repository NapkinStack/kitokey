//! Words folded the same in the shell and in the window (D127): one table, `tests/folding.json`, read here and by
//! the window's e2e (DH, `words_folded`).

use std::{fs, path::Path};

use kitokey_shell::folding;

#[test]
fn words_fold_as_the_window_folds_them() {
    // The same table the window's e2e reads against `folded` in ui/window.js: the sidebar and `searched` agree.
    let table: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/folding.json")).unwrap()).unwrap();
    let wrong: Vec<String> = table["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|case| {
            let (text, expected) = (case["text"].as_str().unwrap(), case["folded"].as_str().unwrap());
            let got = folding::folded(text);
            (got != expected).then(|| format!("{}: {text:?} gave {got:?}, not {expected:?}", case["why"]))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
