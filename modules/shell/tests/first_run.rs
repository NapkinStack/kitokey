//! The first run's first screen (D221, D227): the default models are asked for by its button alone, their total size
//! said first (App Store Review Guidelines 4.2.3(ii)). The page's `ui/first-run.js`, run by Node over a page of a few
//! elements, the shell's commands stood in and each one written down.

use std::process::Command;

use serde_json::{Value, json};

const PAGE: &str = r##"
const fs = require("fs");
class Node_ {
  constructor(tag, cls = "", text = "") {
    Object.assign(this, { tagName: tag.toUpperCase(), className: cls, own: text ?? "", children: [], attributes: {}, dataset: {}, style: {}, hidden: false, id: "", on: {}, parent: null });
  }
  get textContent() { return this.own + this.children.map((c) => c.textContent).join(""); }
  set textContent(text) { this.children = []; this.own = String(text); }
  get firstChild() { return this.children[0] ?? null; }
  put(all, first) {
    for (const one of all) { one.remove?.(); one.parent = this; }
    this.children = first ? [...all, ...this.children] : [...this.children, ...all];
  }
  append(...all) { this.put(all, false); }
  prepend(...all) { this.put(all, true); }
  replaceChildren(...all) { for (const c of this.children) c.parent = null; this.children = []; this.put(all, false); }
  remove() { if (this.parent) this.parent.children = this.parent.children.filter((c) => c !== this); this.parent = null; }
  setAttribute(k, v) { this.attributes[k] = String(v); }
  getAttribute(k) { return this.attributes[k] ?? null; }
  addEventListener(kind, act) { this.on[kind] = act; }
  focus() { document.activeElement = this; }
  contains(one) { return this.all().includes(one); }
  all() { return [this, ...this.children.flatMap((c) => c.all?.() ?? [])]; }
}
const body = new Node_("body"), welcome = new Node_("main");
welcome.id = "welcome";
body.append(welcome);
const document = {
  activeElement: body,
  visibilityState: "visible",
  getElementById: (id) => body.all().find((n) => n.id === id) ?? null,
  querySelector: () => welcome.children.find((n) => /\bfirst-run\b/.test(n.className)) ?? null,
  addEventListener() {}, removeEventListener() {},
};
const asked = [], ticks = [];
let read = JSON.parse(process.argv[2]);
const answers = {
  makings: () => read,
  models_offered: () => ({ auto_hearing: { state: "download" } }),
  sound_check_open: () => ({ opened: false }),
  sound_check_now: () => null,
};
const window = {
  addEventListener() {}, removeEventListener() {},
  __TAURI__: { core: { invoke: async (name) => (asked.push(name), answers[name]?.() ?? null) } },
};
const element = (tag, cls, text) => new Node_(tag, cls, text);
const fill = (text, ...by) => by.reduce((said, one) => said.replace("{}", one), text);
const words = new Proxy({ locale: "en", first_download: "Download ({})", first_got: "{} of {}", first_engines: "{} %" }, { get: (all, key) => all[key] ?? key });
const { showFirstRun } = new Function(
  "document", "window", "element", "fill", "icon", "size", "emptyPicture", "levelTrack", "setInterval", "clearInterval", "location", "waiting",
  fs.readFileSync(process.argv[1], "utf8") + "; return { showFirstRun };",
)(document, window, element, fill, () => new Node_("svg"), (n) => `${n} B`, () => new Node_("svg"), () => new Node_("span"),
  (act) => (ticks.push(act), act), (act) => ticks.includes(act) && ticks.splice(ticks.indexOf(act), 1), { hash: "" }, (one, on) => one.setAttribute("aria-disabled", on));
const settled = () => new Promise((done) => setTimeout(done, 5));
const seen = () => {
  const by = (id) => document.getElementById(id);
  return {
    screen: document.querySelector()?.id ?? null,
    fetches: asked.filter((name) => /fetch/.test(name)),
    buttons: (document.querySelector()?.all() ?? []).filter((n) => n.tagName === "BUTTON" && !n.hidden).map((n) => [n.id, n.textContent, /primary/.test(n.className)]),
    focus: document.activeElement.id,
    told: (document.querySelector()?.all() ?? []).filter((n) => n.attributes.role === "status").map((n) => n.textContent).join(""),
    progress: by("first-progress") && [by("first-progress").getAttribute("aria-valuenow"), by("first-progress-said").textContent],
  };
};
(async () => {
  await showFirstRun(words);
  await settled();
  const steps = [];
  for (const step of JSON.parse(process.argv[3])) {
    if (step.press) {
      const button = document.getElementById(step.press);
      button.focus();
      let held = false;
      if (step.repeat) button.on.keydown?.({ key: "Enter", repeat: true, preventDefault: () => (held = true) });
      if (held) { steps.push(seen()); continue; }
      button.on.click({ detail: step.detail ?? 0 });
    }
    if ("read" in step) read = step.read;
    if (step.left) welcome.replaceChildren();
    if (step.again) await showFirstRun(words);
    await settled();
    // What the screen shows as it is drawn, before the shell is read again.
    const chip = document.getElementById("first-engines");
    const drawn = chip && !chip.hidden ? chip.textContent : null;
    for (const tick of [...ticks]) await tick();
    steps.push({ ...seen(), drawn });
  }
  console.log(JSON.stringify(steps));
})();
"##;

/// The first screen drawn while the shell says `read`, then each of `steps` — a button pressed, what the shell says
/// next, the first run left or opened again —, and what shows after each. None where Node is not there.
fn after(read: Value, steps: Value) -> Option<Vec<Value>> {
    let page = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/first-run.js");
    let Ok(output) = Command::new("node")
        .args(["-e", PAGE, page, &read.to_string(), &steps.to_string()])
        .output()
    else {
        // As tests/meter.rs: owed on a CI runner, which carries Node; said elsewhere.
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: the first run cannot be run"
        );
        eprintln!("NOT RUN: node is not there");
        return None;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

fn missing() -> Value {
    json!({ "first_bytes": 500, "model_fetching": null })
}

#[test]
fn nothing_is_fetched_before_the_button_that_says_the_size() {
    let Some(seen) = after(missing(), json!([{}])) else { return };
    assert_eq!(seen[0]["fetches"], json!([]), "asked for with no press");
    assert_eq!(
        seen[0]["buttons"],
        json!([["first-skip", "first_skip", false], ["first-next", "Download (500 B)", true]])
    );
    assert_eq!(seen[0]["progress"], Value::Null, "no progress before the press");
}

#[test]
fn pressed_it_fetches_once_and_becomes_continue_in_place_focused_and_said() {
    let steps = json!([{ "press": "first-next" }, { "press": "first-next", "detail": 2 }, { "press": "first-next" }]);
    let Some(seen) = after(missing(), steps) else { return };
    assert_eq!(seen[0]["screen"], "first-promise", "it stays on the screen");
    assert_eq!(seen[0]["fetches"], json!(["first_fetch"]));
    assert_eq!(seen[0]["buttons"], json!([["first-next", "first_next", true]]));
    assert_eq!(seen[0]["focus"], "first-next");
    assert_eq!(seen[0]["told"], "first_getting · first_next");
    // The second click of a double click is not « Continue ».
    assert_eq!(seen[1]["screen"], "first-promise");
    assert_eq!(seen[2]["screen"], "first-sound");
    assert_eq!(seen[2]["fetches"], json!(["first_fetch"]), "asked once");
}

#[test]
fn enter_held_down_on_download_does_not_go_on() {
    let steps = json!([{ "press": "first-next" }, { "press": "first-next", "repeat": true }]);
    let Some(seen) = after(missing(), steps) else { return };
    assert_eq!(seen[1]["screen"], "first-promise");
}

#[test]
fn the_progress_counts_every_default_model_in_one_total() {
    let steps = json!([
        { "press": "first-next" },
        { "read": { "first_bytes": 500, "model_fetching": { "file": "a", "held": 100, "bytes": 300 } } },
        { "read": { "first_bytes": 200, "model_fetching": { "file": "b", "held": 50, "bytes": 200 } } },
        { "read": { "first_bytes": 0, "model_fetching": null } },
    ]);
    let Some(seen) = after(missing(), steps) else { return };
    let progress: Vec<&Value> = seen.iter().map(|one| &one["progress"]).collect();
    assert_eq!(
        json!(progress),
        json!([
            ["0", "0 B of 500 B"],
            ["20", "100 B of 500 B"],
            ["70", "350 B of 500 B"],
            ["100", "500 B of 500 B"]
        ])
    );
}

#[test]
fn skipped_nothing_is_fetched_and_the_first_run_goes_on() {
    let Some(seen) = after(missing(), json!([{ "press": "first-skip" }])) else {
        return;
    };
    assert_eq!(seen[0]["screen"], "first-sound");
    assert_eq!(seen[0]["fetches"], json!([]));
    assert_eq!(
        seen[0]["drawn"],
        Value::Null,
        "nothing comes: no place kept for how far it came (#1818)"
    );
}

#[test]
fn the_sound_screen_says_how_far_the_models_came_as_it_is_drawn() {
    // #1818: shown a moment later, the chip pushed « Continue » down under the click.
    let steps = json!([
        { "press": "first-next" },
        { "read": { "first_bytes": 500, "model_fetching": { "file": "a", "held": 100, "bytes": 300 } } },
        { "press": "first-next" },
    ]);
    let Some(seen) = after(missing(), steps) else { return };
    assert_eq!(seen[2]["screen"], "first-sound");
    assert_eq!(seen[2]["drawn"], "20 %");
}

#[test]
fn the_sound_screen_drawn_before_the_shell_answers_says_nothing_came_yet() {
    // #1818: « Continue » pressed before how far the models came was read once.
    let steps = json!([{ "press": "first-next", "read": null }, { "press": "first-next" }]);
    let Some(seen) = after(missing(), steps) else { return };
    assert_eq!(seen[1]["screen"], "first-sound");
    assert_eq!(seen[1]["drawn"], "0 %");
}

#[test]
fn the_setup_run_again_once_every_model_came_keeps_no_place_on_the_sound_screen() {
    // #1818: the share the first setup read is not the second's.
    let steps = json!([
        { "press": "first-next" },
        { "left": true },
        { "read": { "first_bytes": 0, "model_fetching": null }, "again": true },
        { "press": "first-next" },
    ]);
    let Some(seen) = after(missing(), steps) else { return };
    assert_eq!(seen[2]["screen"], "first-promise");
    assert_eq!(seen[3]["screen"], "first-sound");
    assert_eq!(seen[3]["drawn"], Value::Null);
}

#[test]
fn nothing_missing_or_already_coming_nothing_is_offered() {
    let Some(here) = after(json!({ "first_bytes": 0, "model_fetching": null }), json!([{}])) else {
        return;
    };
    assert_eq!(here[0]["buttons"], json!([["first-next", "first_next", true]]));
    assert_eq!(here[0]["progress"], Value::Null);
    let coming = json!({ "first_bytes": 500, "model_fetching": { "file": "a", "held": 100, "bytes": 300 } });
    let coming = after(coming, json!([{}])).unwrap();
    assert_eq!(coming[0]["buttons"], json!([["first-next", "first_next", true]]));
    assert_eq!(coming[0]["progress"], json!(["20", "100 B of 500 B"]));
    assert_eq!(coming[0]["fetches"], json!([]), "a fetch on is not asked again");
}
