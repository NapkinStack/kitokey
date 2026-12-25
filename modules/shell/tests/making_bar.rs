//! What a meeting's bar says of its summary being written (D92, D232): the step, and what is left of it.

mod page;

use std::process::Command;

#[test]
fn nothing_is_said_left_while_the_summary_engine_is_prepared() {
    // The speed was measured on summaries before: what is left is known, and not said until the engine writes.
    let script = r#"
// A Windows checkout ends its lines in CRLF.
const src = require("fs").readFileSync(process.argv[1], "utf8").replace(/\r\n/g, "\n");
const from = src.indexOf("function paintBar("), end = src.indexOf("  // Each step drawn again", from);
if (from < 0 || end < 0) throw new Error("no paintBar");
const said = (seconds, loading) => {
  const left = {}, step = {}, bar = { dataset: { name: "m" }, setAttribute() {}, contains: () => false, querySelector: (one) => (one === ".left" ? left : null) };
  const document = { getElementById: (id) => ({ making: bar, meeting: { hidden: false }, "making-step": step })[id] };
  const words = { minutes_loading: "preparing", minutes_making: "writing", making_left: "left {}" };
  new Function("document", "words", "makings", "rowOf", "fill", `let rowSeen, rowFolds; const ROW = [], STEP_ICONS = {}; ${src.slice(from, end)}} paintBar();`)(document, words,
    { left: { m: 4 } }, () => ({ on: "minutes", states: {}, shows: true, shown: { seconds, loading } }), (text, value) => text.replace("{}", value));
  return [step.textContent, left.hidden, left.textContent];
};
console.log(JSON.stringify([said(9, false), said(12, true), said(12, false)]));
"#;
    let Ok(output) = Command::new("node")
        .args(["-e", script, &page::holding("function paintBar(")])
        .output()
    else {
        // As tests/meter.rs: owed on a CI runner, which carries Node; said elsewhere.
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: the bar cannot be drawn"
        );
        eprintln!("node is not there: the bar is not drawn");
        return;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let said: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        said,
        serde_json::json!([["writing", true, ""], ["preparing", true, ""], ["writing", false, "left 4"]])
    );
}
