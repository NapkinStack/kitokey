//! The volume the system remembers for Kitokey's sound, as main()'s check compares it
//! (`same_volume`, scripts/e2e/listening.py): what the user hears — the level, the mute, each channel's
//! level —, never the layout of the last stream that played. A mono meeting played at the same level
//! writes `"channelMap":["MONO"]` with one level where a stereo one wrote two: the same volume
//! (#1411's attest at 0b35501d, the R section's mono track). A level, a mute or a balance changed is
//! not. The function is read from the script without Selenium, as the module's other e2e tests do.
//! Unix only, as the module's other tests that drive its scripts.
#![cfg(unix)]

use std::process::Command;

/// The script's `same_volume`, called on each pair given as JSON; its answers, in JSON.
const COMPARE: &str = r#"
import ast, json, pathlib, sys
script = pathlib.Path(sys.argv[1])
tree = ast.parse(script.read_text())
taken = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "same_volume"]
scope = {"json": json}
exec(compile(ast.fix_missing_locations(ast.Module(body=taken, type_ignores=[])), str(script), "exec"), scope)
print(json.dumps([scope["same_volume"](one, other) for one, other in json.loads(sys.argv[2])]))
"#;

const KEY: &str = "Output/Audio:application.name:kitokey=";

fn line(json: &str) -> String {
    format!("{KEY}{json}")
}

fn compared(pairs: &[(String, String)]) -> Option<Vec<bool>> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/e2e/listening.py");
    let given = serde_json::to_string(pairs).unwrap();
    let Ok(output) = Command::new("python3").args(["-I", "-c", COMPARE, script, &given]).output() else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("python3 is not there: the remembered volume is not compared");
        return None;
    };
    assert!(
        output.status.success(),
        "same_volume could not be called: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

const STEREO: &str = r#"{"volume":1.000000, "mute":false, "channelVolumes":[1.000000, 1.000000], "channelMap":["FL", "FR"]}"#;

#[test]
fn a_mono_stream_at_the_same_level_is_the_same_volume() {
    // The two lines of #1411's attest, as WirePlumber wrote them.
    let mono = r#"{"volume":1.000000, "mute":false, "channelMap":["MONO"], "channelVolumes":[1.000000]}"#;
    let Some(said) = compared(&[(line(mono), line(STEREO)), (line(STEREO), line(STEREO))]) else {
        return;
    };
    assert_eq!(said, [true, true], "a mono stream at the same level read as a volume changed");
}

#[test]
fn a_level_a_mute_or_a_balance_changed_is_not() {
    let lower = r#"{"volume":0.500000, "mute":false, "channelVolumes":[1.000000, 1.000000], "channelMap":["FL", "FR"]}"#;
    let muted = r#"{"volume":1.000000, "mute":true, "channelVolumes":[1.000000, 1.000000], "channelMap":["FL", "FR"]}"#;
    let left = r#"{"volume":1.000000, "mute":false, "channelVolumes":[0.500000, 1.000000], "channelMap":["FL", "FR"]}"#;
    let quieter_mono = r#"{"volume":1.000000, "mute":false, "channelMap":["MONO"], "channelVolumes":[0.500000]}"#;
    let mut pairs: Vec<(String, String)> = [lower, muted, left, quieter_mono]
        .iter()
        .map(|changed| (line(changed), line(STEREO)))
        .collect();
    // The balance swapped, or one channel brought to another's level: the same levels, not on the
    // same channels (marc's review of #1467).
    let right = r#"{"volume":1.000000, "mute":false, "channelVolumes":[1.000000, 0.500000], "channelMap":["FL", "FR"]}"#;
    let three = r#"{"volume":1.000000, "mute":false, "channelVolumes":[0.500000, 1.000000, 1.000000], "channelMap":["FL", "FR", "LFE"]}"#;
    let lowered = r#"{"volume":1.000000, "mute":false, "channelVolumes":[0.500000, 0.500000, 1.000000], "channelMap":["FL", "FR", "LFE"]}"#;
    pairs.push((line(right), line(left)));
    pairs.push((line(lowered), line(three)));
    let Some(said) = compared(&pairs) else { return };
    assert_eq!(said, [false; 6], "a volume changed read as the same");
}
