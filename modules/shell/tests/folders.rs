//! A folder chosen, kept open to the Mac's sandboxed app at its next starts (#1758).

use std::fs;

use kitokey_shell::folders;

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
