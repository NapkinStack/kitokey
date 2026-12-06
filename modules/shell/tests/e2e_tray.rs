//! The buses the e2e asks for the tray's menu (`tray_asks`, scripts/e2e_window.py): the one the
//! watcher names alone, else Kitokey's in the order the bus opened them (`bus_order`), never
//! `busctl list`'s order: past :1.999 it sorts as text, puts a later connection of Kitokey's that
//! answers nothing first, and each ask waits out D-Bus's 25 s (#1411's attest, #1466). The e2e cannot
//! reach a thousand connections on demand, so the order is pinned here (nora's M1 on #1466).
//! The functions are read from the script without Selenium, as the module's other e2e tests do.
//! Unix only, as the module's other tests that drive its scripts.
#![cfg(unix)]

use std::process::Command;

/// The script's `bus_order` and `tray_asks`, called on the cases given as JSON; their answers, in JSON.
const ASK: &str = r#"
import ast, json, pathlib, sys
script = pathlib.Path(sys.argv[1])
tree = ast.parse(script.read_text())
taken = [node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name in ("bus_order", "tray_asks")]
scope = {}
exec(compile(ast.fix_missing_locations(ast.Module(body=taken, type_ignores=[])), str(script), "exec"), scope)
cases = json.loads(sys.argv[2])
print(json.dumps({"ordered": [scope["bus_order"](buses) for buses in cases["ordered"]],
                  "asked": [list(scope["tray_asks"](item, buses)) for item, buses in cases["asked"]]}))
"#;

fn asked(cases: serde_json::Value) -> Option<serde_json::Value> {
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/e2e_window.py");
    let Ok(output) = Command::new("python3").args(["-I", "-c", ASK, script, &cases.to_string()]).output() else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("python3 is not there: the tray's buses are not ordered");
        return None;
    };
    assert!(
        output.status.success(),
        "bus_order or tray_asks could not be called: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Some(serde_json::from_slice(&output.stdout).unwrap())
}

#[test]
fn kitokeys_buses_are_asked_oldest_first_never_as_text_sorts_them() {
    // The two connections of #1411's attest, as `busctl list` gave them.
    let cases = serde_json::json!({
        "ordered": [[":1.1001", ":1.978"], [":1.99", ":1.100", ":1.1000", ":1.2"]],
        "asked": [["/org/ayatana/NotificationItem/kitokey", [":1.1001", ":1.978"]]],
    });
    let Some(said) = asked(cases) else { return };
    assert_eq!(
        said["ordered"],
        serde_json::json!([[":1.978", ":1.1001"], [":1.2", ":1.99", ":1.100", ":1.1000"]]),
        "Kitokey's buses not in the order the bus opened them"
    );
    assert_eq!(
        said["asked"],
        serde_json::json!([[[":1.978", ":1.1001"], "/org/ayatana/NotificationItem/kitokey"]]),
        "an item listed by its path alone not asked of Kitokey's buses, oldest first"
    );
}

#[test]
fn the_bus_the_watcher_names_is_asked_alone() {
    let cases = serde_json::json!({
        "ordered": [],
        "asked": [[":1.1001@/org/ayatana/NotificationItem/kitokey", [":1.978", ":1.1001"]]],
    });
    let Some(said) = asked(cases) else { return };
    assert_eq!(
        said["asked"],
        serde_json::json!([[[":1.1001"], "/org/ayatana/NotificationItem/kitokey"]]),
        "the bus the watcher names not asked alone"
    );
}
