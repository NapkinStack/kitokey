//! D222: a service not set up is said « To set up » — what the window's engine cards rest on (D218's screen 10) —, and
//! the sidebar's line while the engines arrive is drawn by its own rules alone (screen 9).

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

#[test]
fn the_sidebars_line_shares_its_class_with_nothing_else() {
    // One class for two things: the line fades as a page does, and a page that arrives is laid out as the line.
    let read = |file: &str| std::fs::read_to_string(format!("{}/ui/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let page = read("index.html");
    let line = page
        .lines()
        .find(|line| line.contains("id=\"engines-arriving\""))
        .expect("the sidebar's line");
    let class = line.split("class=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap();
    assert!(read("components.css").contains(&format!("\n.{class} {{")));
    assert!(
        !read("window.css").contains(&format!(".{class} ")),
        "window.css styles .{class} for something else"
    );
    assert!(
        !read("window/draw.js").contains(&format!("\"{class}\"")),
        "the page is given .{class} too"
    );
}
