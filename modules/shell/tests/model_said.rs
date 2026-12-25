//! A model is said in the shell as the page says it (D91): `words::model_said` is the page's
//! `modelSaid`, read here from `ui/window.js` and run by Node on the same ids — a divergence on any
//! of them fails, unicode and edge cases included (the verifier's 89 ids, and more). A name the signed list gives
//! goes before that rule, on both sides (D241).

mod page;

use std::{fs, process::Command};

use kitokey_shell::{registry, words};
use serde_json::{Value, json};

/// A file of the minutes' models: no source holds one whole, `tests/registry.rs` says.
fn gguf(name: &str) -> String {
    format!("{name}.gguf")
}

/// Begins, once for this program, with a list a test's key signed: its first model named, its second not, though an
/// earlier list named and recommended it, and the first of a service named too. The earlier list's own first model left it, with its name.
fn begun() {
    static BEGUN: std::sync::Once = std::sync::Once::new();
    BEGUN.call_once(|| {
        let mut list: Value = serde_json::from_str(registry::SHIPPED).unwrap();
        let models = list["llm"].as_array_mut().unwrap();
        models.resize(3, models[0].clone());
        let files = ["gemma-4-12b-it-qat-q4_0", "unnamed-4b-q4_0", "third"];
        for (at, (model, file)) in models.iter_mut().zip(files).enumerate() {
            model["address"] = format!("https://huggingface.co/other/minutes/resolve/main/{}", gguf(file)).into();
            model["memory"] = (at as u64 + 1).into();
            model["good"] = "recommended".into();
            model.as_object_mut().unwrap().remove("name");
        }
        let mut before = [models[0].clone(), models[1].clone()];
        before[0]["address"] = format!("https://huggingface.co/other/minutes/resolve/main/{}", gguf("gemma-4-26B_q4_0-it")).into();
        before[0]["name"] = "Gemma 4 26B".into();
        before[1]["name"] = "An earlier name".into();
        models[0]["name"] = "Gemma 4 12B".into();
        models[1].as_object_mut().unwrap().remove("good");
        list["services"]["OpenRouter"][0]["id"] = "maker/its-model".into();
        list["services"]["OpenRouter"][0]["name"] = "<b>Its</b> name".into();
        let (folder, list) = (tempfile::tempdir().unwrap(), list.to_string());
        let file = folder.path().join("models.list");
        let pair = minisign::KeyPair::generate_unencrypted_keypair().unwrap();
        let signature = minisign::sign(None, &pair.sk, list.as_bytes(), None, None).unwrap().to_string();
        fs::write(&file, format!("{}\n{list}", signature.trim_end())).unwrap();
        fs::write(file.with_extension("known"), json!({ "llm": before }).to_string()).unwrap();
        registry::begin(&file, Some(&pair.pk.to_base64()));
    });
}

#[test]
fn a_model_is_said_by_the_name_the_signed_list_gives_it_and_as_before_without_one() {
    begun();
    for (model, said) in [
        (gguf("gemma-4-12b-it-qat-q4_0"), "Gemma 4 12B"),
        // It left the list: its name is kept with its other settings.
        (gguf("gemma-4-26B_q4_0-it"), "Gemma 4 26B"),
        // The list that rules names it no more.
        (gguf("unnamed-4b-q4_0"), "Unnamed 4b"),
        ("maker/its-model".into(), "<b>Its</b> name"),
        // Of no list.
        (gguf("gemma-4-31b-it-qat-q4_0"), "Gemma 4 31b It"),
    ] {
        assert_eq!(words::model_said(&model), said, "{model}");
    }
}

#[test]
fn every_id_is_said_by_the_shell_exactly_as_the_page_says_it() {
    let here = env!("CARGO_MANIFEST_DIR");
    begun();
    let mut ids: Vec<String> = serde_json::from_str(&fs::read_to_string(format!("{here}/tests/said/model_ids.json")).unwrap()).unwrap();
    assert!(ids.len() >= 89, "{} ids", ids.len());
    // Those the list names, and what every object of JavaScript's holds.
    let names = registry::list().names();
    assert_eq!(names.len(), 3, "{names:?}");
    ids.extend(names.keys().cloned().chain(["constructor".into()]));
    let page = r#"
const fs = require("fs");
const src = fs.readFileSync(process.argv[1], "utf8");
const start = src.indexOf("function modelSaid(model) {");
if (start < 0) throw new Error("no modelSaid in window.js");
let depth = 0, i = src.indexOf("{", start), end;
for (; i < src.length; i++) { if (src[i] === "{") depth++; else if (src[i] === "}") { depth--; if (depth === 0) { end = i + 1; break; } } }
const modelSaid = new Function("modelNames", src.slice(start, end) + "; return modelSaid;")(JSON.parse(process.argv[3]));
console.log(JSON.stringify(JSON.parse(process.argv[2]).map(modelSaid)));
"#;
    // Where Node is not there, the page's side cannot be read: said, and the shell's side still never panics.
    let run = Command::new("node")
        .args([
            "-e",
            page,
            &page::holding("function modelSaid(model) {"),
            &json!(ids).to_string(),
            &json!(names).to_string(),
        ])
        .output();
    let Ok(output) = run else {
        // On a CI runner the comparison is owed: GitHub's Ubuntu and Windows images, where the shell's
        // tests run, carry Node. Elsewhere — a workstation without it — said, and not compared.
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: the page's modelSaid cannot be compared"
        );
        eprintln!("node is not there: the page's modelSaid is not compared");
        for id in &ids {
            words::model_said(id);
        }
        return;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let said: Vec<String> = serde_json::from_slice(&output.stdout).unwrap();
    let differ: Vec<String> = ids
        .iter()
        .zip(&said)
        .filter(|(id, page)| words::model_said(id) != **page)
        .map(|(id, page)| format!("{id:?}: page {page:?}, shell {:?}", words::model_said(id)))
        .collect();
    assert!(
        differ.is_empty(),
        "{} of {} differ:\n{}",
        differ.len(),
        ids.len(),
        differ.join("\n")
    );
}
