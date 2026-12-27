//! The row of a meeting's steps (D263): each step to do, running, done, or no longer matching; what the row says, and
//! when it is there. The page's own functions, run by Node on what the shell answers.

mod page;

use std::process::Command;

/// `script` run by Node after the page's script that declares `declaration`, `script`'s last line printing JSON; none
/// where Node is not, which a CI runner always has (as tests/meter.rs).
fn played(declaration: &str, script: &str) -> Option<serde_json::Value> {
    let script = format!("const src = require('fs').readFileSync(process.argv[1], 'utf8').replace(/\\r\\n/g, '\\n');\n{script}");
    let Ok(output) = Command::new("node").args(["-e", &script, &page::holding(declaration)]).output() else {
        assert!(std::env::var_os("CI").is_none(), "node is not there on this CI runner");
        eprintln!("NOT RUN: node is not there");
        return None;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

/// `rowOf` on what was read with the page (`drawn`) and what the shell makes now (`now`): the three states, the step
/// said first, and the sentence.
const ROW: &str = r#"
const words = { transcript_not_made: "T-failed.", minutes_not_made: "M-failed.", minutes_redo_failed: "M-redo-failed.", voices_not_told: "V-failed.",
  minutes_other_version: "M-other.", corrected_since: "M-corrected.", voices_other_version: "V-other.", both_other_version: "Both-other." };
const none = { minutes: null, minutes_waiting: [], transcript: null, between: [], voices: [], voices_next: [], voices_untold: [], voices_made: {},
  transcripts_waiting: [], transcripts_failed: {}, transcripts_failed_said: {}, transcripts_made: {}, failed: {}, failed_said: {}, awaiting: {}, made: {}, llm_waiting: {}, stopped: {} };
const read = (drawn, now) => {
  const { rowOf } = new Function("words", "asked", "drawn", `${src}; makings = asked; stepsDrawn = drawn; return { rowOf };`)(words,
    { ...none, ...now }, { name: "m", transcript: "done", voices: "done", minutes: "done", why: null, made: { transcript: 0, voices: 0, minutes: 0 }, ...drawn });
  return rowOf("m");
};
const again = (drawn, now = {}) => read(drawn, now).again;
const row = (drawn, now = {}) => {
  const { states, on, says, ready } = read(drawn, now);
  return [states.transcript, states.voices, states.minutes, on, says, ready];
};
const making = { name: "m", model: "x", seconds: 3 };
"#;

fn rows(cases: &str) -> Option<serde_json::Value> {
    played("function rowOf(", &format!("{ROW}\nconsole.log(JSON.stringify([{cases}]));"))
}

#[test]
fn every_step_is_in_the_row_while_one_runs_each_in_its_state() {
    let Some(said) = rows(
        r#"row({ transcript: "todo", voices: "todo", minutes: "todo" }, { transcript: { ...making, then: true }, voices_next: ["m"] }),
        row({ transcript: "todo", voices: "todo", minutes: "todo" }, { transcript: { ...making, then: false } }),
        row({ voices: "off", minutes: "todo" }, { minutes: making }),
        row({ voices: "alone", minutes: "todo" }, { between: ["m"] }),
        row({ minutes: "todo", voices: "todo" }, { minutes: making, voices: ["m"] }),
        row({ voices: "stale" }, { voices: ["m"] }),
        row({}, { minutes: { ...making, name: "another" } })"#,
    ) else {
        return;
    };
    assert_eq!(
        said,
        serde_json::json!([
            ["running", "next", "next", "transcript", "", false],
            // Nothing follows: none is promised (#1795, D239).
            ["running", "todo", "todo", "transcript", "", false],
            ["done", "off", "running", "minutes", "", false],
            ["done", "alone", "running", "minutes", "", false],
            ["done", "running", "running", "minutes", "", false],
            ["done", "running", "done", "voices", "", false],
            // Another meeting's making is not this one's.
            ["done", "done", "done", null, "", true],
        ])
    );
}

#[test]
fn a_step_no_longer_matching_is_said_with_its_reason_when_nothing_runs() {
    let Some(said) = rows(
        r#"row({ minutes: "stale", why: "version" }),
        row({ minutes: "stale", why: "corrected" }),
        row({ voices: "stale" }),
        row({ voices: "stale", minutes: "stale", why: "version" }),
        row({ voices: "stale", minutes: "stale", why: "corrected" }),
        row({ minutes: "stale", why: "version" }, { awaiting: { m: "host" } }),
        row({ voices: "todo" }),
        row({ voices: "off" })"#,
    ) else {
        return;
    };
    assert_eq!(
        said,
        serde_json::json!([
            ["done", "done", "stale", null, "M-other.", false],
            ["done", "done", "stale", null, "M-corrected.", false],
            ["done", "stale", "done", null, "V-other.", false],
            ["done", "stale", "stale", null, "Both-other.", false],
            ["done", "stale", "stale", null, "V-other. M-corrected.", false],
            // Asked already, its card says what it waits for: not offered a second time.
            ["done", "done", "next", null, "", false],
            // Nothing to make again, and not all made: nothing said, neither « up to date ».
            ["done", "todo", "done", null, "", false],
            ["done", "off", "done", null, "", true],
        ])
    );
}

/// Nothing is made again under a transcript being made or whose turn comes: it would be made on the one before it.
#[test]
fn a_step_is_offered_again_beside_it_never_under_a_transcript_being_made() {
    let Some(offered) = rows(
        r#"again({ voices: "stale", minutes: "stale", why: "version" }),
        again({ voices: "stale", minutes: "stale", why: "version" }, { transcript: making }),
        again({ voices: "stale", minutes: "stale", why: "version" }, { transcripts_waiting: ["m"], transcript: { ...making, name: "another" } }),
        again({ voices: "stale", minutes: "stale", why: "version" }, { voices: ["m"] }),
        again({}, { transcripts_failed: { m: "" } }),
        again({ voices: "todo" })"#,
    ) else {
        return;
    };
    assert_eq!(
        offered,
        serde_json::json!([["voices", "minutes"], [], [], ["minutes"], ["transcript"], []])
    );
}

#[test]
fn a_failure_is_said_once_by_the_row_with_the_cause_named() {
    let Some(said) = rows(
        r#"row({ minutes: "todo" }, { failed: { m: "" }, failed_said: { m: "Because." } }),
        row({}, { failed: { m: "" } }),
        row({ transcript: "todo", voices: "todo", minutes: "todo" }, { transcripts_failed: { m: "" } }),
        row({ transcript: "todo", voices: "todo", minutes: "todo" }, { transcripts_failed: { m: "" }, transcripts_failed_said: { m: "Because." } }),
        row({ voices: "todo" }, { voices_untold: ["m"] }),
        row({ minutes: "stale", why: "version" }, { voices_untold: ["m"] }),
        row({ voices: "todo", minutes: "todo" }, { voices_untold: ["m"], minutes: making })"#,
    ) else {
        return;
    };
    assert_eq!(
        said,
        serde_json::json!([
            ["done", "done", "failed", null, "M-failed. Because.", false],
            ["done", "done", "failed", null, "M-redo-failed.", false],
            ["failed", "todo", "todo", null, "T-failed.", false],
            ["failed", "todo", "todo", null, "T-failed. Because.", false],
            ["done", "failed", "done", null, "V-failed.", false],
            ["done", "failed", "stale", null, "V-failed. M-other.", false],
            // Never « done » while the summary is still written (#1770 F1).
            ["done", "failed", "running", "minutes", "", false],
        ])
    );
}

/// « Redo the voices » pressed, the shell says the step on its way before it says it running: read in between, the row
/// stays, or the focus on it would be left to the page's start (WCAG 2.2 SC 2.4.3).
#[test]
fn the_voices_on_their_way_with_nothing_else_running_keep_the_row() {
    let Some(said) = rows(
        r#"[...row({ voices: "stale" }, { voices_next: ["m"] }), read({ voices: "stale" }, { voices_next: ["m"] }).shows],
        [...row({ voices: "stale" }, { voices_next: ["m"], minutes: making }), true]"#,
    ) else {
        return;
    };
    assert_eq!(
        said,
        serde_json::json!([
            ["done", "running", "done", "voices", "", false, true],
            ["done", "next", "running", "minutes", "", false, true],
        ])
    );
}

/// The page is drawn again a moment after a step ends, later when someone types in it: until then, what was made since
/// it was drawn counts.
#[test]
fn a_step_made_since_the_page_was_drawn_is_done_and_what_was_made_before_it_no_longer_matches() {
    let Some(said) = rows(
        r#"row({ minutes: "todo" }, { made: { m: 1 } }),
        row({ voices: "stale" }, { voices_made: { m: 1 } }),
        row({}, { transcripts_made: { m: 1 } }),
        row({ transcript: "todo", voices: "todo", minutes: "todo" }, { transcripts_made: { m: 1 } }),
        row({}, { transcripts_made: { m: 1 }, voices_made: { m: 1 }, made: { m: 1 } })"#,
    ) else {
        return;
    };
    assert_eq!(
        said,
        serde_json::json!([
            ["done", "done", "done", null, "", true],
            ["done", "done", "done", null, "", true],
            ["done", "stale", "stale", null, "Both-other.", false],
            ["done", "todo", "todo", null, "", false],
            ["done", "done", "done", null, "", true],
        ])
    );
}

#[test]
fn a_summary_no_longer_matches_on_another_version_or_before_the_last_correction() {
    let Some(said) = played(
        "function minutesStale(",
        r#"const { minutesStale } = new Function(`${src}; return { minutesStale };`)();
const at = (...edited) => ({ state: "present", segments: edited.map((one) => ({ edited: one })) });
const made = { state: "present", made: "2026-12-14T10:00:00+01:00" };
console.log(JSON.stringify([minutesStale(made, at(null), false), minutesStale(made, at(null), true), minutesStale(made, at(null, "2026-12-14T11:00:00+01:00"), false),
  minutesStale(made, at("2026-12-14T09:00:00+01:00"), false), minutesStale(made, at("2026-12-14T11:00:00+01:00"), true), minutesStale({ state: "absent" }, at("2026-12-14T11:00:00+01:00"), false),
  minutesStale(made, { state: "absent" }, false)]));"#,
    ) else {
        return;
    };
    assert_eq!(said, serde_json::json!([null, "version", "corrected", null, "version", null, null]));
}

/// Every state the row can say has its own look, beside its word: none is a shade of another alone (WCAG 2.2 SC 1.4.1).
#[test]
fn each_state_of_a_step_is_drawn() {
    let style = include_str!("../ui/components.css");
    for state in ["running", "done", "stale", "failed", "off", "alone"] {
        assert!(style.contains(&format!("[data-state=\"{state}\"]")), "no look for a step {state}");
    }
}

/// D263, criterion 3: « everything is up to date » is said to who saw the row at work or with something to say. The page
/// left then opened again, the same meeting's, starts afresh; drawn again under the eyes, it does not.
#[test]
fn a_page_left_and_opened_again_forgets_that_its_row_was_seen() {
    let Some(seen) = played(
        "function rowOf(",
        r#"const drawn = (left) => new Function("left", `${src}; makings = null; rowSeen = "m"; rowLeft = left;
          stepsRead("m", { state: "present", complete: true }, "done", { state: "present" }, null); return [rowSeen, rowLeft];`)(left);
        console.log(JSON.stringify([drawn(false), drawn(true)]));"#,
    ) else {
        return;
    };
    assert_eq!(seen, serde_json::json!([["m", false], [null, false]]));
}
