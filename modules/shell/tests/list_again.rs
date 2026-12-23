//! The signed list read again as Settings open (D221): the page's own `listReadAgain` and `ui/window/start.js`, run by
//! Node, the shell's answer stood in.

use std::process::Command;

use serde_json::{Value, json};

const PAGE: &str = r##"
const fs = require("fs");
const [ui, given] = [process.argv[1], JSON.parse(process.argv[2])];
const draw = fs.readFileSync(`${ui}/window/draw.js`, "utf8").replaceAll("\r\n", "\n");
const cut = (from) => draw.slice(draw.indexOf(from), draw.indexOf("\n}\n", draw.indexOf(from)) + 3);
const said = { textContent: "" }, on = {}, asked = [];
let drawn = 0;
const any = () => ({ hidden: true, dataset: {}, addEventListener() {}, classList: { contains: () => false } });
const document = {
  hidden: true,
  getElementById: (id) => (id === "offered-refreshed" ? said : id.endsWith("-panel") ? null : any()),
  querySelector: () => null,
  querySelectorAll: () => (given.typing ? [{ value: "sk-1", defaultValue: "" }] : []),
};
const location = { hash: given.at };
const window = {
  addEventListener: (kind, act) => (on[kind] = act),
  scrollTo() {},
  __TAURI__: { core: { invoke: async (name) => {
    asked.push(name);
    if (given.answer === "refused") throw null;
    return given.answer;
  } } },
};
new Function("document", "window", "location", "refresh", "setInterval", "leavePage", "notShown", "paneSays", "history",
  `let listRefused = false, words = { offered_refresh_failed: "refused" }, inMenu = false, drawnAddress = null, serviceAnswer = null, nameRefused = null; const guided = {};
  const redoOnTheWay = () => {}, redoArrived = () => {};
  ${cut("function choosing()")} ${cut("async function listReadAgain()")} ${fs.readFileSync(`${ui}/window/start.js`, "utf8")}`,
)(document, window, location, async () => (drawn += 1), () => {}, () => {}, () => {}, () => {}, {});
const settled = () => new Promise((done) => setTimeout(done, 5));
(async () => {
  await settled();
  for (const to of given.then ?? []) {
    const oldURL = `tauri://localhost/${location.hash}`;
    location.hash = to;
    on.hashchange({ oldURL });
    await settled();
  }
  // What the opening and each address draw by themselves is not the list's.
  console.log(JSON.stringify({ read: asked.filter((name) => name === "registry_refresh").length, drawn: drawn - 1 - (given.then ?? []).length, said: said.textContent }));
})();
"##;

/// What the window did, opened as `given` says; none where Node is not there.
fn window(given: Value) -> Option<Value> {
    let ui = concat!(env!("CARGO_MANIFEST_DIR"), "/ui");
    let Ok(output) = Command::new("node").args(["-e", PAGE, ui, &given.to_string()]).output() else {
        // As tests/meter.rs: owed on a CI runner, which carries Node; said elsewhere.
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: the list cannot be read again"
        );
        eprintln!("NOT RUN: node is not there");
        return None;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

#[test]
fn it_is_read_when_settings_open_whichever_way_and_at_none_of_their_tabs() {
    let Some(elsewhere) = window(json!({ "at": "", "answer": false })) else {
        return;
    };
    assert_eq!(elsewhere["read"], 0, "nothing asked before Settings open");
    let reached = window(json!({ "at": "", "answer": false, "then": ["#/settings", "#/settings/listening"] })).unwrap();
    assert_eq!(reached["read"], 1, "once, not at a tab");
    let built = window(json!({ "at": "#/settings/listening", "answer": false })).unwrap();
    assert_eq!(built["read"], 1, "a window that opens on Settings");
}

#[test]
fn a_newer_list_draws_settings_again_but_never_over_what_is_typed() {
    let Some(taken) = window(json!({ "at": "#/settings", "answer": true })) else {
        return;
    };
    assert_eq!(taken, json!({ "read": 1, "drawn": 1, "said": "" }));
    let typing = window(json!({ "at": "#/settings", "answer": true, "typing": true })).unwrap();
    assert_eq!(typing["drawn"], 0, "a key being typed stays");
    let kept = window(json!({ "at": "#/settings", "answer": false })).unwrap();
    assert_eq!(kept, json!({ "read": 1, "drawn": 0, "said": "" }));
    let refused = window(json!({ "at": "#/settings", "answer": "refused" })).unwrap();
    assert_eq!(refused, json!({ "read": 1, "drawn": 0, "said": "refused" }));
}
