//! « Tester » pressed while « Enregistrer » is still keeping the service's key, the keyring slow: the page's own two
//! handlers, `ui/window/settings.js`, run by Node, the shell's answers stood in.

mod page;

use std::process::Command;

use serde_json::{Value, json};

const PAGE: &str = r##"
const fs = require("fs");
const [settings, fields, given] = [process.argv[1], process.argv[2], JSON.parse(process.argv[3])];
const read = (file) => fs.readFileSync(file, "utf8").replaceAll("\r\n", "\n");
const between = (text, from, to) => {
  const [at, end] = [text.indexOf(from), text.indexOf(to)];
  if (at < 0 || end < at) throw new Error(`the page no longer holds: ${from}`);
  return text.slice(at, end);
};
const handlers = between(read(settings), "  const saveHearing = async", "  // Another service chosen: what was said of the last");
const kept = between(read(fields), "let serviceAnswer = null;", "// A sentence in the pane");
const control = () => ({ on: {}, textContent: "", value: "m", checked: true, addEventListener(kind, act) { this.on[kind] = act; }, focus() {} });
const [saveService, ownSave, serviceSaid, box] = [control(), control(), control(), control()];
const made = [], asked = [], saves = [];
const waits = new Map();
const document = { getElementById: (id) => (id === "transcription-said" ? serviceSaid : made.find((one) => one.id === id)) };
const invoke = (name) => {
  if (name === "settings_shown") return Promise.resolve({ transcription_provider: "https://a.example", transcription_model: "m" });
  asked.push(name);
  if (name === "transcription_saved") return new Promise((done, refused) => saves.push({ done, refused }));
  return Promise.resolve();
};
const given_ = {
  document, saveService, ownSave, serviceSaid,
  window: { __TAURI__: { core: { invoke } } },
  element: () => { const one = control(); made.push(one); return one; },
  waiting: (button, on) => waits.set(button.id, on),
  words: { service_tested: "it answers", key_not_kept: "key not kept", not_saved: "not saved" },
  fill: (sentence) => sentence, hostOf: () => "a.example", isHere: () => false,
  hearing: () => ({ address: "https://a.example" }), servicePick: control(), serviceModels: control(), serviceModel: control(),
  address: control(), agreeBox: box, ownAgreeBox: box, ownAddress: () => "https://a.example", ownModel: () => "m", keyNow: () => "k",
  keyed: { typed: () => "sk-new", forget() {} }, noLonger: {}, awaiting: null, locked: false,
  guided: { transcription: { chosen: {} } }, redoKeeps() {}, redoBack() {},
};
new Function(...Object.keys(given_), `${kept}\n${handlers}`)(...Object.values(given_));
const settled = () => new Promise((done) => setTimeout(done, 5));
const seen = () => ({ asked: asked.filter((name) => name === "transcription_tested").length, said: serviceSaid.textContent, waits: waits.get("transcription-test") });
const steps = {
  save: () => saveService.on.click(),
  test: () => made.find((one) => one.id === "transcription-test").on.click(),
  kept: () => saves.shift().done(null),
  "key refused": () => saves.shift().done("why"),
  "not saved": () => saves.shift().refused("why"),
};
(async () => {
  const after = [];
  for (const step of given) {
    steps[step]();
    await settled();
    after.push(seen());
  }
  console.log(JSON.stringify(after));
})();
"##;

/// What the page shows after each step: the tests asked, the sentence said, « Tester » waiting. None where Node is not there.
fn page(steps: &[&str]) -> Option<Vec<Value>> {
    let files = ["const saveHearing = async", "let serviceAnswer = null;"].map(page::holding);
    let Ok(output) = Command::new("node")
        .args(["-e", PAGE])
        .args(files)
        .arg(json!(steps).to_string())
        .output()
    else {
        // As tests/meter.rs: owed on a CI runner, which carries Node; said elsewhere.
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: the service's test cannot be pressed"
        );
        eprintln!("NOT RUN: node is not there");
        return None;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

const WAITING: &str = "« Tester » waits for the key to be kept, and asks nothing before";

#[test]
fn a_test_pressed_while_the_key_is_being_kept_asks_with_it_and_its_answer_stays() {
    let Some(after) = page(&["save", "test", "kept"]) else {
        return;
    };
    assert_eq!(after[1], json!({ "asked": 0, "said": "", "waits": true }), "{WAITING}");
    assert_eq!(after[2], json!({ "asked": 1, "said": "it answers", "waits": false }));
}

#[test]
fn it_waits_for_the_last_of_two_saves() {
    let Some(after) = page(&["save", "save", "kept", "test", "kept"]) else {
        return;
    };
    assert_eq!(after[3], json!({ "asked": 0, "said": "", "waits": true }), "{WAITING}");
    assert_eq!(after[4], json!({ "asked": 1, "said": "it answers", "waits": false }));
}

#[test]
fn a_save_refused_or_a_key_not_kept_stays_said_and_nothing_is_tested() {
    for (refused, said) in [("not saved", "not saved"), ("key refused", "key not kept")] {
        let Some(after) = page(&["save", "test", refused, "test"]) else {
            return;
        };
        assert_eq!(after[2], json!({ "asked": 0, "said": said, "waits": false }), "{refused}");
        assert_eq!(
            after[3],
            json!({ "asked": 1, "said": "it answers", "waits": false }),
            "{refused}, pressed again"
        );
    }
}
