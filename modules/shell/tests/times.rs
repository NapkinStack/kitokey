//! D281 (#1578): a moment of a meeting is written one way wherever its page shows it, says it aloud or copies it —
//! « 1:05 », « 1:02:05 » past an hour, as a player writes it — and an English hour has no leading zero.

use std::process::Command;

mod page;

/// What the page's own functions answer, run by Node; `None` where Node is not there, never on CI.
fn answered(script: &str) -> Option<serde_json::Value> {
    let files: Vec<String> = ["const clock = (", "const hours = (", "function minutesCopied("]
        .iter()
        .map(|declared| page::holding(declared))
        .collect();
    let Ok(output) = Command::new("node").args(["-e", script]).args(&files).output() else {
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: the times cannot be read"
        );
        eprintln!("NOT RUN: node is not there, the page's times are not read");
        return None;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

const CUT: &str = r#"
// A Windows checkout ends its lines in CRLF.
const read = (at) => require("fs").readFileSync(process.argv[at], "utf8").replace(/\r\n/g, "\n");
const cut = (src, from, to) => { const at = src.indexOf(from), end = src.indexOf(to, at); if (at < 0 || end < 0) throw new Error("no " + from); return src.slice(at, end + to.length); };
const page = new Function(`
  ${cut(read(1), "const clock = (", "\n};\n")}
  ${cut(read(2), "const hours = (", ";\n")}
  ${cut(read(3), "function minutesCopied(", "\n}\n")}
  return { clock, hours, minutesCopied };`)();
"#;

#[test]
fn a_moment_is_written_as_a_player_writes_it() {
    let Some(said) = answered(&format!(
        "{CUT}console.log(JSON.stringify([0, 4, 59.9, 60, 65.9, 600, 3599, 3600, 3725, 36000].map(page.clock)));"
    )) else {
        return;
    };
    assert_eq!(
        said,
        serde_json::json!([
            "0:00", "0:04", "0:59", "1:00", "1:05", "10:00", "59:59", "1:00:00", "1:02:05", "10:00:00"
        ])
    );
}

#[test]
fn the_summary_copied_writes_its_moments_as_the_page_shows_them() {
    let body = r#"<li>a <time data-second=\"65\">01:05</time></li><li>b <time data-second=\"7259\">120:59</time></li><p>[01:05]</p>"#;
    let Some(said) = answered(&format!("{CUT}console.log(JSON.stringify(page.minutesCopied(\"{body}\")));")) else {
        return;
    };
    assert_eq!(
        said,
        r#"<li>a <time data-second="65">1:05</time></li><li>b <time data-second="7259">2:00:59</time></li><p>[01:05]</p>"#
    );
}

#[test]
fn an_hour_of_the_page_has_no_leading_zero_in_english() {
    let Some(said) = answered(&format!(
        "{CUT}const at = new Date(2026, 9, 18, 14, 30), early = new Date(2026, 9, 18, 9, 5);
console.log(JSON.stringify([\"en\", \"fr\"].map((locale) => [at, early].map((one) => new Intl.DateTimeFormat(locale, page.hours({{ locale }})).format(one).replace(/\\s/g, \" \")))));"
    )) else {
        return;
    };
    assert_eq!(said, serde_json::json!([["2:30 PM", "9:05 AM"], ["14:30", "09:05"]]));
}

#[test]
fn the_page_has_one_function_for_a_moment_and_one_for_an_hour() {
    let script = page::script();
    assert!(!script.contains("playClock"), "a second way to write a moment");
    // Beside `clock`: the running time of a recording, a length, a making's time, a day: each is another value.
    let padded = script.matches("padStart(2, \"0\")").count();
    assert_eq!(padded, 6, "a time is written by `clock`, `elapsed` or `length`, never in place");
    assert_eq!(script.matches("hour: ").count(), 1, "an hour is written by `hours`, never in place");
}
