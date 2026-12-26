//! A folder chosen, kept open to the Mac's sandboxed app at its next starts (#1758).

use std::fs;

use kitokey_shell::folders;

mod shell_sources;

#[test]
fn a_folder_chosen_is_kept_on_the_mac_and_opened_again() {
    let place = tempfile::tempdir().unwrap();
    let folder = place.path().join("Meetings");
    fs::create_dir(&folder).unwrap();
    let kept = place.path().join(folders::SESSIONS);
    assert_eq!(folders::open(&kept), Ok(false), "nothing kept yet");
    folders::keep(Some(&folder), &kept).unwrap();
    // Elsewhere the path is enough: nothing is written.
    assert_eq!(kept.exists(), cfg!(target_os = "macos"));
    assert_eq!(folders::open(&kept), Ok(cfg!(target_os = "macos")));
    assert_eq!(
        fs::read_dir(place.path()).unwrap().count(),
        if cfg!(target_os = "macos") { 2 } else { 1 }
    );
}

/// The Mac App Store's sandbox opens the file saved, never its folder: `open <folder>` fails there with -54, and
/// `open -R <file>` shows it (measured on macOS 26.7.3).
#[test]
fn an_exported_file_is_shown_selected_on_the_mac_and_by_its_folder_elsewhere() {
    let place = tempfile::tempdir().unwrap();
    let file = place.path().join("summary.md");
    assert_eq!(folders::shown(&file, true), None, "the file gone");
    fs::write(&file, "x").unwrap();
    assert_eq!(folders::shown(&file, true).unwrap(), ["-R".as_ref(), file.as_os_str()]);
    assert_eq!(folders::shown(&file, false).unwrap(), [place.path().as_os_str()]);
    // Elsewhere the folder is enough, as before; without it, nothing.
    fs::remove_file(&file).unwrap();
    assert!(folders::shown(&file, false).is_some());
    assert_eq!(folders::shown(&place.path().join("gone").join("summary.md"), false), None);
}

#[test]
fn with_no_folder_or_one_that_cannot_be_kept_the_one_before_is_forgotten() {
    let place = tempfile::tempdir().unwrap();
    let kept = place.path().join(folders::EXPORT);
    fs::write(&kept, "another folder's").unwrap();
    folders::keep(None, &kept).unwrap();
    assert!(!kept.exists());
    // Nothing to forget is no failure.
    folders::keep(None, &kept).unwrap();
    fs::write(&kept, "another folder's").unwrap();
    let gone = folders::keep(Some(&place.path().join("not there")), &kept);
    assert_eq!(gone.is_err(), cfg!(target_os = "macos"));
    assert!(!kept.exists());
}

/// Read from the source, as in `main_thread.rs`: only a sandboxed Mac loses the folder, and no test runs the window there.
#[test]
fn each_folder_chosen_is_kept_under_its_own_name_and_opened_before_the_settings_are_read() {
    let source: String = shell_sources::shell().split_whitespace().collect::<String>().replace(",)", ")");
    let saved = &source[source.find("fnsettings_saved(").unwrap()..];
    for wired in [
        // A path typed that the sandbox lets nobody write in is refused before it is saved.
        "sessions::writable(&sessions).map_err(|error|shell.told(Failure::FolderUnmade,error))?;settings.sessions=sessions;",
        "sessions::writable(&folder).map_err(|error|shell.told(Failure::FolderUnmade,error))?;Some(folder)",
        "let(sessions_chosen,export_chosen)=(change.sessions.is_some(),change.export.is_some());",
        "(sessions_chosen,folders::SESSIONS,Some(settings.sessions.as_path()))",
        "(export_chosen,folders::EXPORT,settings.export.as_deref())",
        "ifchosen&&letErr(detail)=folders::keep(folder,&file.with_file_name(name))",
    ] {
        assert!(saved.contains(wired), "settings_saved: {wired}");
    }
    let start = &source[source.find("fnmain(){").unwrap()..];
    let named = start
        .find("fornamein[folders::SESSIONS,folders::EXPORT]")
        .expect("both are opened at the start");
    let opened = start
        .find("folders::open(&file.with_file_name(name))")
        .expect("opened at the start");
    let read = start.find("letread=settings::file()").expect("the settings are read at the start");
    assert!(named < opened && opened < read, "opened before the settings are read");
}
