//! A folder chosen, kept open to the Mac's sandboxed app at its next starts (#1758).

use std::{fs, path::Path};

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

/// The Mac's sandbox gives the app a home of its own, which the Finder does not call the home (#2011).
#[test]
fn a_folder_is_said_from_the_persons_home_the_sandboxs_own_told_apart() {
    let said = |folder: &str, home: &str| folders::said(Path::new(folder), Some(Path::new(home)));
    let tilde = |rest: &str| format!("~/{rest}");
    let boxed = "/people/ada/Library/Containers/com.napkinstack.Kitokey/Data";
    assert_eq!(
        said(&format!("{boxed}/Documents/Kitokey"), boxed),
        tilde("Library/Containers/com.napkinstack.Kitokey/Data/Documents/Kitokey")
    );
    assert_eq!(
        said("/people/ada/Meetings", boxed),
        tilde("Meetings"),
        "one chosen in the person's own home"
    );
    assert_eq!(said("/Volumes/Disk/Meetings", boxed), "/Volumes/Disk/Meetings");
    // Elsewhere, as before.
    assert_eq!(said("/people/ada/Documents/Kitokey", "/people/ada"), tilde("Documents/Kitokey"));
    assert_eq!(said("/people/ada", "/people/ada"), "~");
    assert_eq!(said("/srv/meetings", "/people/ada"), "/srv/meetings");
    // A home that only ends as the sandbox's does is the person's own.
    let data = "/people/team/ada/work/Data";
    assert_eq!(said(&format!("{data}/Meetings"), data), tilde("Meetings"));
    assert_eq!(folders::said(Path::new("/srv/meetings"), None), "/srv/meetings");
}

/// Read from the source: the Mac's sandbox refuses the Finder's way, the crate's default, and no test runs in it
/// (measured on macOS 26.7.3, #2011).
#[test]
fn everything_goes_to_the_trash_by_the_one_way_the_macs_sandbox_lets_through() {
    let source: String = shell_sources::shell();
    for direct in ["trash::delete", "TrashContext"] {
        assert!(!source.contains(direct), "{direct}: not through folders::to_trash");
    }
    assert_eq!(source.matches("folders::to_trash(").count(), 4);
    let one = include_str!("../src/folders.rs");
    assert!(one.contains("set_delete_method(DeleteMethod::NsFileManager)"));
}

/// The trash's own error names the whole path of the file it refused, on Windows too since trash 5.4: what a command
/// tells of it goes to the log, which holds no path (`Shell::told`). Read from the source: in each function that sends
/// to the trash, the error is handed to `refusal` alone, which gives its reason.
#[test]
fn what_the_trash_refused_is_told_without_its_own_words() {
    let source: String = shell_sources::shell();
    let senders: Vec<&str> = source
        .split("\n}\n")
        .filter(|function| function.contains("folders::to_trash("))
        .collect();
    assert_eq!(senders.len(), 3);
    for sender in senders {
        let name = sender.split("fn ").nth(1).unwrap().split('(').next().unwrap();
        let mut left: String = sender.split_whitespace().collect();
        assert!(left.contains("refusal("), "{name}: no reason told");
        for allowed in [
            "map_err(|error|",
            "|error:&trash::Error|",
            "refusal(&error)",
            "refusal(error)",
            "refused(&error)",
            "errors::",
        ] {
            left = left.replace(allowed, "");
        }
        for kept in ["error", "map_err(", "trash::Error"] {
            assert!(!left.contains(kept), "{name}: the trash's error used beside its reason, in {left}");
        }
    }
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
