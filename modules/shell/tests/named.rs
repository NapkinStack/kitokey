//! The name the user gave a meeting (D70): one line of plain text, before the minutes' title.

use std::{fs, io::ErrorKind};

use kitokey_shell::{
    named::{FILE, MOST, kept, leaving, offered, read, suggest, take_back, typed, within, write},
    sessions,
};

/// A folder of the test's own, removed with what it holds when its `TempDir` is dropped (#830).
fn folder(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let held = tempfile::Builder::new()
        .prefix(&format!("kitokey-named-{name}-"))
        .tempdir()
        .unwrap();
    let made = held.path().to_path_buf();
    (held, made)
}

fn session(folder: &std::path::Path) {
    fs::write(
        folder.join("session.json"),
        r#"{"contract":"session-audio/v2","started":"2026-10-28T14:00:00+01:00","stopped":"2026-10-28T14:10:00+01:00","tracks":{}}"#,
    )
    .unwrap();
}

fn minutes(folder: &std::path::Path, title: &str) {
    fs::write(
        folder.join("minutes.md"),
        format!(
            "---\ncontract: minutes/v2\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\ntitle: {title}\n---\n\n## 1.\n\nA.\n\n## 2.\n\n- B\n\n## 3.\n\n- C\n"
        ),
    )
    .unwrap();
}

fn listed(sessions_folder: &std::path::Path) -> Option<String> {
    sessions::list(sessions_folder, None).remove(0).title
}

#[test]
fn a_name_is_one_line_not_blank_within_its_length_counted_in_characters() {
    assert_eq!(within("  Point budget \n"), Some("Point budget"));
    assert_eq!(within("🎉"), Some("🎉"), "a name need hold no letter");
    assert_eq!(
        within("../../etc/passwd"),
        Some("../../etc/passwd"),
        "a path is a name like another"
    );
    let longest = "é".repeat(MOST);
    assert_eq!(within(&longest), Some(longest.as_str()));
    for not in [
        "\u{200b}",
        "\u{feff}\u{200b}",
        "\u{ad}\u{fe0f}",
        "\u{3164}",
        "\u{2800}",
        "\u{61c}",
        "\u{fff9}",
        "\u{1d173}",
        "\u{34f}",
        "\u{115f}",
        "\u{1160}",
        "\u{17b4}",
        "\u{17b5}",
        "\u{180b}",
        "\u{180f}",
        "\u{200f}",
        "\u{202a}",
        "\u{202e}",
        "\u{2060}",
        "\u{206f}",
        "\u{fe00}",
        "\u{fff0}",
        "\u{fffb}",
        "\u{ffa0}",
        "\u{1bca0}",
        "\u{1bca3}",
        "\u{1d17a}",
        "\u{e0000}",
        "\u{e0fff}",
        "",
        "  \n",
        "two\nlines",
        "tab\there",
        "a\u{2028}b",
        "a\u{7}b",
        &"é".repeat(MOST + 1),
    ] {
        assert_eq!(within(not), None, "{not:?}");
    }
}

#[test]
fn written_whole_read_back_removed_blank_refused_before_session_json_or_for_no_line() {
    let (_held, dir) = folder("write");
    assert_eq!(write(&dir, "Point").unwrap_err().kind(), ErrorKind::NotFound);
    assert!(!dir.join(FILE).exists());
    session(&dir);
    write(&dir, "  Point budget ").unwrap();
    assert_eq!(fs::read_to_string(dir.join(FILE)).unwrap(), "Point budget\n");
    assert_eq!(read(&dir).as_deref(), Some("Point budget"));
    assert_eq!(write(&dir, "two\nlines").unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(read(&dir).as_deref(), Some("Point budget"), "refused, the name stays");
    write(&dir, "   ").unwrap();
    assert!(!dir.join(FILE).exists());
    write(&dir, "").unwrap();
    assert_eq!(read(&dir), None);
    let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, ["session.json"], "nothing is left beside it");
}

#[cfg(unix)]
#[test]
fn it_is_renamed_over_the_old_one_never_written_in_place_and_a_failure_leaves_nothing_beside() {
    use std::os::unix::fs::PermissionsExt;
    let (_held, dir) = folder("whole");
    session(&dir);
    write(&dir, "Avant").unwrap();
    // Refused to anyone writing in place; a rename does not ask the file.
    fs::set_permissions(dir.join(FILE), fs::Permissions::from_mode(0o444)).unwrap();
    write(&dir, "Après").unwrap();
    assert_eq!(read(&dir).as_deref(), Some("Après"));
    fs::remove_file(dir.join(FILE)).unwrap();
    // The rename refused: a folder in its place, that holds something.
    fs::create_dir(dir.join(FILE)).unwrap();
    fs::write(dir.join(FILE).join("x"), "").unwrap();
    assert!(write(&dir, "Encore").is_err());
    assert!(!dir.join(".title.part").exists(), "nothing is left beside it");
}

#[test]
fn a_file_that_is_no_such_line_gives_no_name() {
    let (_held, dir) = folder("read");
    session(&dir);
    for not in [&b"two\nlines\n"[..], b"   \n", b"", b"\xff\xfe", "é".repeat(MOST + 1).as_bytes()] {
        fs::write(dir.join(FILE), not).unwrap();
        assert_eq!(read(&dir), None, "{not:?}");
    }
}

#[test]
fn the_name_comes_before_the_minutes_title_which_comes_back_when_it_goes() {
    let (_held, all) = folder("order");
    let dir = all.join("2026-10-28_14-00");
    fs::create_dir(&dir).unwrap();
    session(&dir);
    assert_eq!(listed(&all), None, "neither: named by its date");
    minutes(&dir, "Du compte rendu");
    assert_eq!(listed(&all).as_deref(), Some("Du compte rendu"));
    write(&dir, "De la main").unwrap();
    assert_eq!(listed(&all).as_deref(), Some("De la main"));
    minutes(&dir, "Refait");
    assert_eq!(listed(&all).as_deref(), Some("De la main"), "minutes made again: the name stays");
    write(&dir, "").unwrap();
    assert_eq!(listed(&all).as_deref(), Some("Refait"));
    fs::remove_file(dir.join("minutes.md")).unwrap();
    assert_eq!(listed(&all), None);
    assert!(all.join("2026-10-28_14-00").is_dir(), "the folder keeps its name");
}

#[test]
fn marks_that_show_nothing_take_the_name_away_as_an_empty_field_does() {
    let (_held, all) = folder("marks");
    let dir = all.join("2026-10-28_14-00");
    fs::create_dir(&dir).unwrap();
    session(&dir);
    write(&dir, "De la main").unwrap();
    write(&dir, "\u{feff}\u{200b} ").unwrap();
    assert!(!dir.join(FILE).exists());
    assert_eq!(write(&dir, "a\nb").unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
}

/// D256: the title of the minutes takes the place of the person's, kept beside the settings until they take it back.
#[test]
fn the_persons_title_gives_way_to_the_minutes_and_comes_back_as_it_was() {
    let (_held, all) = folder("suggested");
    let (dir, file) = (all.join("2026-10-28_14-00"), all.join("config/titles-kept.json"));
    fs::create_dir(&dir).unwrap();
    session(&dir);
    write(&dir, "Lundi 10 h").unwrap();
    assert!(!offered(&dir), "no minutes: no title to suggest");
    assert_eq!(suggest(&file, &dir).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(
        (read(&dir).as_deref(), kept(&file, &dir)),
        (Some("Lundi 10 h"), None),
        "nothing lost"
    );
    minutes(&dir, "Revue produit");
    assert!(offered(&dir));
    suggest(&file, &dir).unwrap();
    assert_eq!(listed(&all).as_deref(), Some("Revue produit"));
    assert!(!offered(&dir), "shown already");
    assert_eq!(kept(&file, &dir).as_deref(), Some("Lundi 10 h"));
    take_back(&file, &dir).unwrap();
    assert_eq!(listed(&all).as_deref(), Some("Lundi 10 h"));
    assert_eq!(kept(&file, &dir), None);
    assert_eq!(take_back(&file, &dir).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(read(&dir).as_deref(), Some("Lundi 10 h"));
}

#[test]
fn a_title_the_minutes_do_not_change_is_not_offered() {
    let (_held, all) = folder("same");
    let dir = all.join("2026-10-28_14-00");
    fs::create_dir(&dir).unwrap();
    session(&dir);
    minutes(&dir, "Revue produit");
    write(&dir, "Revue produit").unwrap();
    assert!(!offered(&dir));
    // Minutes with no title of their own: their first highlight, as an unnamed meeting is named.
    minutes(&dir, "null");
    assert!(offered(&dir));
}

#[test]
fn a_title_kept_is_of_its_meeting_alone_and_a_name_typed_since_ends_it() {
    let (_held, all) = folder("beside");
    let file = all.join("titles-kept.json");
    let dirs = ["2026-10-28_14-00", "2026-10-28_15-00", "2026-10-28_16-00"].map(|name| all.join(name));
    for (dir, name) in dirs.iter().zip(["Un", "Deux", "Trois"]) {
        fs::create_dir(dir).unwrap();
        session(dir);
        minutes(dir, "Refait");
        write(dir, name).unwrap();
        suggest(&file, dir).unwrap();
    }
    typed(&file, &dirs[0], "Tapé").unwrap();
    assert_eq!(kept(&file, &dirs[0]), None, "named by hand since: nothing to take back");
    assert_eq!(take_back(&file, &dirs[0]).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(read(&dirs[0]).as_deref(), Some("Tapé"));
    typed(&file, &dirs[0], "").unwrap();
    assert_eq!(kept(&file, &dirs[0]), None, "emptied since: the older one does not come back");
    assert_eq!(kept(&file, &dirs[1]).as_deref(), Some("Deux"));
    take_back(&file, &dirs[1]).unwrap();
    write(&dirs[1], "").unwrap();
    assert_eq!(kept(&file, &dirs[1]), None, "taken back: no longer kept");
    assert_eq!(kept(&file, &dirs[2]).as_deref(), Some("Trois"), "another's, still kept");
}

/// D256: a meeting on its way to the trash takes its title with it: none stays beside the settings.
#[test]
fn a_meeting_trashed_leaves_with_the_persons_title() {
    let (_held, all) = folder("trashed");
    let file = all.join("titles-kept.json");
    let dirs = ["2026-10-28_14-00", "2026-10-28_15-00", "2026-10-28_16-00"].map(|name| all.join(name));
    for (dir, name) in dirs.iter().zip(["Un", "Deux", "Trois"]) {
        fs::create_dir(dir).unwrap();
        session(dir);
        minutes(dir, "Refait");
        write(dir, name).unwrap();
        suggest(&file, dir).unwrap();
    }
    let left = || fs::read_to_string(&file).unwrap();
    leaving(&file, &dirs[0]);
    assert_eq!(read(&dirs[0]).as_deref(), Some("Un"));
    assert!(!left().contains("Un") && left().contains("Deux"), "its own alone: {}", left());
    // Named since by another program: that name stays, the one set aside goes.
    write(&dirs[1], "Quatre").unwrap();
    leaving(&file, &dirs[1]);
    assert_eq!(read(&dirs[1]).as_deref(), Some("Quatre"));
    assert!(!left().contains("Deux") && left().contains("Trois"), "{}", left());
    // None set aside: nothing changes.
    let before = left();
    leaving(&file, &dirs[0]);
    assert_eq!((read(&dirs[0]).as_deref(), left()), (Some("Un"), before));
}

/// D256: a title that cannot be written — the disk full, `session.json` gone — holds no meeting back from the trash,
/// and is not lost: it stays set aside.
#[test]
fn a_title_that_cannot_be_written_never_holds_a_meeting_from_the_trash() {
    let (_held, all) = folder("unwritten");
    let file = all.join("titles-kept.json");
    let dir = all.join("2026-10-28_14-00");
    fs::create_dir(&dir).unwrap();
    session(&dir);
    minutes(&dir, "Refait");
    write(&dir, "Un").unwrap();
    suggest(&file, &dir).unwrap();
    // Nothing to fail on in what it answers: the meeting goes whatever happens here.
    let goes: fn(&std::path::Path, &std::path::Path) = leaving;
    // `titles-kept.json` cannot be written: a folder is where it is written first.
    let beside = file.with_extension("json.part");
    fs::create_dir(&beside).unwrap();
    goes(&file, &dir);
    assert_eq!(read(&dir).as_deref(), Some("Un"), "its title goes with it all the same");
    assert!(fs::read_to_string(&file).unwrap().contains("Un"));
    // Nor the meeting's own title.
    fs::remove_dir(&beside).unwrap();
    fs::remove_file(dir.join(FILE)).unwrap();
    fs::remove_file(dir.join("session.json")).unwrap();
    goes(&file, &dir);
    assert_eq!(read(&dir), None);
    assert!(fs::read_to_string(&file).unwrap().contains("Un"), "still set aside");
}

/// The meetings' folder changed in Settings, or its disk away: both come back, and the person's title with them.
#[test]
fn a_title_kept_outlives_its_meetings_absence() {
    let (_held, all) = folder("elsewhere");
    let file = all.join("titles-kept.json");
    let [old, new] = ["old/2026-10-28_14-00", "new/2026-10-29_14-00"].map(|name| all.join(name));
    for (dir, name) in [(&old, "Un"), (&new, "Deux")] {
        fs::create_dir_all(dir).unwrap();
        session(dir);
        minutes(dir, "Refait");
        write(dir, name).unwrap();
    }
    suggest(&file, &old).unwrap();
    suggest(&file, &new).unwrap();
    assert_eq!(kept(&file, &old).as_deref(), Some("Un"), "another folder's title set aside");
    take_back(&file, &new).unwrap();
    assert_eq!(kept(&file, &old).as_deref(), Some("Un"), "another folder's title taken back");
    take_back(&file, &old).unwrap();
    assert_eq!(read(&old).as_deref(), Some("Un"));
}

#[test]
fn a_title_that_cannot_be_kept_is_not_taken_away() {
    let (_held, all) = folder("unkept");
    let dir = all.join("2026-10-28_14-00");
    fs::create_dir(&dir).unwrap();
    session(&dir);
    minutes(&dir, "Refait");
    write(&dir, "Le mien").unwrap();
    // A file where the folder should be: nothing can be written there.
    fs::write(all.join("config"), "").unwrap();
    assert!(suggest(&all.join("config/titles-kept.json"), &dir).is_err());
    assert_eq!(read(&dir).as_deref(), Some("Le mien"));
}
