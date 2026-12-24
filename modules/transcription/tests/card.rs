//! The graphics card's line (D267, criterion 2), as the program says it: `card::tell` is what `kitokey-transcription` gives
//! whisper.cpp to call. Said in a process of its own, this file's started again; the device is ggml's processor, which
//! every build has under the name `CPU`: no test needs a card.

use std::process::Command;

use kitokey_transcription::card;

/// Names the place the process started again tells.
const PLACE: &str = "KITOKEY_TEST_PLACE";

#[test]
#[ignore = "speaks: started by the tests of this file, in a process of its own"]
fn told() {
    let Ok(place) = std::env::var(PLACE) else { return };
    card::tell(&place);
}

/// What the process wrote for a place: its output's event, its error stream.
fn said(place: &str) -> (String, String) {
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["told", "--exact", "--ignored", "--nocapture", "--test-threads=1"])
        .env(PLACE, place)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let out = String::from_utf8(output.stdout).unwrap();
    let event = out
        .lines()
        .find_map(|line| line.find("{\"event\"").map(|at| line[at..].to_string()));
    (event.unwrap_or_default(), String::from_utf8(output.stderr).unwrap())
}

#[test]
fn a_device_ggml_names_has_its_line_beside_where_it_runs() {
    let (event, err) = said("CPU");
    assert!(event.starts_with(r#"{"event":"ran_on","place":"CPU"}"#), "{event}");
    let line = err.trim_end();
    let fields: serde_json::Value = serde_json::from_str(line.strip_prefix("kitokey-gpu: 1 ").expect(&err)).unwrap();
    assert!(line.lines().count() == 1 && !fields["card"].as_str().unwrap().is_empty(), "{err}");
}

#[test]
fn the_processor_has_where_it_runs_alone() {
    let (event, err) = said("processor");
    assert!(
        event.starts_with(r#"{"event":"ran_on","place":"processor"}"#) && err.is_empty(),
        "{event} {err}"
    );
}

/// whisper.cpp takes a card only where there is one: that the program gives it this function is read in its source.
#[test]
fn the_program_gives_it_to_whisper_cpp() {
    let main = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/main.rs")).unwrap();
    assert_eq!(main.matches(".telling(card::tell);").count(), 1);
}
