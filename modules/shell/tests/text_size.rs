//! D175: the text size kept — the zoom the person left, written and read again — and GNOME's text scale, taken at start
//! only when the desktop says a sensible one.

use std::fs;

use kitokey_shell::{
    settings::{Settings, read, write},
    zoom::scale,
};

fn written(text: &str) -> Result<Settings, String> {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    fs::write(&path, text).unwrap();
    read(&path).map_err(|unread| unread.detail)
}

#[test]
fn the_zoom_left_is_written_and_read_again() {
    // None kept: 1, the page as drawn.
    assert_eq!(Settings::default().zoom, 1.0);
    assert_eq!(written("reminder = false\n").unwrap().zoom, 1.0);
    assert_eq!(written("zoom = 1.4\n").unwrap().zoom, 1.4);
    assert_eq!(written("zoom = 2\n").unwrap().zoom, 2.0);
    // Outside what Ctrl + and Ctrl − reach (0.2 to 10): the page as drawn, the rest of the file kept.
    for odd in ["zoom = 0.1\n", "zoom = 50.0\n", "zoom = -1.0\n", "zoom = nan\n", "zoom = inf\n"] {
        assert_eq!(written(odd).unwrap().zoom, 1.0, "{odd}");
    }
    assert!(written("zoom = \"big\"\n").is_err());
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    fs::write(&path, "# mine\nreminder = false\n").unwrap();
    let mut settings = read(&path).unwrap();
    settings.zoom = 1.4;
    write(&path, &settings).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("zoom = 1.4") && text.contains("# mine"), "{text}");
    settings.offer = false;
    write(&path, &settings).unwrap();
    assert_eq!(read(&path).unwrap().zoom, 1.4);
}

#[test]
fn gnomes_text_scale_is_taken_when_it_is_one_a_person_sets() {
    // GNOME Settings' « Large Text » is 1.25; Tweaks reach 0.5 to 3.
    assert_eq!(scale(Some(1.25)), 1.25);
    assert_eq!(scale(Some(0.5)), 0.5);
    assert_eq!(scale(Some(3.0)), 3.0);
    // No answer, or one no person sets: the page as drawn.
    for odd in [
        None,
        Some(0.0),
        Some(0.49),
        Some(3.01),
        Some(-1.25),
        Some(f64::NAN),
        Some(f64::INFINITY),
    ] {
        assert_eq!(scale(odd), 1.0, "{odd:?}");
    }
}
