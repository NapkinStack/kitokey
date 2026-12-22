//! D222: a service not set up is said « To set up » — what the window's engine cards rest on (D218's screen 10).

use kitokey_shell::words::{Language, window};

#[test]
fn a_service_not_set_up_says_to_set_up_never_that_a_key_is_missing() {
    // D222 4, D218's screen 10: the online card not set up is something to do, not a fault.
    let english = window(Language::English);
    let french = window(Language::French);
    assert_eq!(english.list.engine_to_set_up, "To set up");
    assert_eq!(french.list.engine_to_set_up, "À configurer");
    let json = format!(
        "{}{}",
        serde_json::to_string(&english).unwrap(),
        serde_json::to_string(&french).unwrap()
    );
    for gone in ["Key missing", "Clé manquante"] {
        assert!(!json.contains(gone), "« {gone} » is still said");
    }
}
