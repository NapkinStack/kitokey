//! What the system's trash takes and what it refuses, on the three systems (ADR-0030, #2043): a file it refuses stays
//! where it is. One test in a program of its own: on Linux the trash is the home's, given by the environment.

use std::fs;

use kitokey_shell::{folders, words::Refusal};

#[cfg(target_os = "linux")]
#[test]
fn a_file_goes_to_the_trash_and_one_it_refuses_stays() {
    use std::os::unix::fs::PermissionsExt;

    let home = tempfile::tempdir().unwrap();
    // SAFETY: the program's one test, before anything else reads the environment.
    unsafe {
        std::env::set_var("HOME", home.path());
        std::env::set_var("XDG_DATA_HOME", home.path().join("share"));
    }
    let trash = home.path().join("share/Trash");
    let names = |folder: &str| -> Vec<_> {
        fs::read_dir(trash.join(folder))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect()
    };

    let taken = home.path().join("taken.wav");
    fs::write(&taken, "taken").unwrap();
    folders::to_trash(std::slice::from_ref(&taken)).unwrap();
    assert!(!taken.exists());
    assert_eq!(fs::read(trash.join("files/taken.wav")).unwrap(), b"taken");
    assert_eq!(names("info"), ["taken.wav.trashinfo"]);

    // Its folder read-only: nothing leaves it.
    let shut = home.path().join("shut");
    fs::create_dir(&shut).unwrap();
    let kept = shut.join("kept.wav");
    fs::write(&kept, "kept").unwrap();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o500)).unwrap();
    let refused = folders::to_trash(std::slice::from_ref(&kept));
    assert_eq!(refused, Err(Refusal::NotAllowed));
    assert_eq!(fs::read(&kept).unwrap(), b"kept");
    assert_eq!(names("files"), ["taken.wav"], "nothing of it left in the trash");
    assert_eq!(names("info"), ["taken.wav.trashinfo"]);

    let next = home.path().join("next.wav");
    fs::write(&next, "next").unwrap();
    let refused = folders::to_trash(&[kept, next.clone()]);
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(refused, Err(Refusal::NotAllowed));
    assert!(!next.exists(), "one refused kept the next from the trash");

    // Refused by the trash itself, its own folder open: the file could be deleted, and is not.
    let shown = home.path().join("shown.wav");
    fs::write(&shown, "shown").unwrap();
    for part in ["files", "info"] {
        fs::set_permissions(trash.join(part), fs::Permissions::from_mode(0o500)).unwrap();
    }
    let refused = folders::to_trash(std::slice::from_ref(&shown));
    for part in ["files", "info"] {
        fs::set_permissions(trash.join(part), fs::Permissions::from_mode(0o700)).unwrap();
    }
    assert!(refused.is_err());
    assert_eq!(fs::read(&shown).unwrap(), b"shown", "deleted instead");
}

/// The disk's own administrative share stands for a network's: it has no Recycle Bin, where a deletion is for good.
#[cfg(windows)]
#[test]
fn a_file_goes_to_the_trash_and_one_it_refuses_stays() {
    let place = tempfile::tempdir().unwrap();
    let name = format!("kitokey-taken-{}", std::process::id());
    let taken = place.path().join(&name);
    fs::write(&taken, "taken").unwrap();
    folders::to_trash(std::slice::from_ref(&taken)).unwrap();
    assert!(!taken.exists());
    let listed = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "(New-Object -ComObject Shell.Application).NameSpace(10).Items() | ForEach-Object Name",
        ])
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&listed.stdout);
    assert!(listed.lines().any(|line| line.trim() == name), "not in the Recycle Bin: {listed}");

    let kept = place.path().join("kept.wav");
    fs::write(&kept, "kept").unwrap();
    let shared = std::path::PathBuf::from(format!(r"\\localhost\{}", kept.display().to_string().replacen(':', "$", 1)));
    assert!(shared.is_file(), "the share is not readable: run as an administrator");
    let next = place.path().join(format!("kitokey-next-{}", std::process::id()));
    fs::write(&next, "next").unwrap();
    assert_eq!(folders::to_trash(&[shared, next.clone()]), Err(Refusal::Other));
    assert_eq!(fs::read(&kept).unwrap(), b"kept");
    assert!(!next.exists(), "one refused kept the next from the trash");
}

#[cfg(target_os = "macos")]
#[test]
fn a_file_goes_to_the_trash_and_one_it_refuses_stays() {
    use std::os::unix::fs::PermissionsExt;

    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
    let place = tempfile::tempdir_in(&home).unwrap();
    let name = format!("kitokey-taken-{}.wav", std::process::id());
    let taken = place.path().join(&name);
    fs::write(&taken, "taken").unwrap();
    folders::to_trash(std::slice::from_ref(&taken)).unwrap();
    assert!(!taken.exists());
    let trashed = home.join(".Trash").join(&name);
    assert!(trashed.exists());
    fs::remove_file(trashed).unwrap();

    let shut = place.path().join("shut");
    fs::create_dir(&shut).unwrap();
    let kept = shut.join("kept.wav");
    fs::write(&kept, "kept").unwrap();
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o500)).unwrap();
    let after = format!("kitokey-next-{}.wav", std::process::id());
    let next = place.path().join(&after);
    fs::write(&next, "next").unwrap();
    let refused = folders::to_trash(&[kept.clone(), next.clone()]);
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(refused, Err(Refusal::Other));
    assert_eq!(fs::read(&kept).unwrap(), b"kept");
    assert!(!next.exists(), "one refused kept the next from the trash");
    fs::remove_file(home.join(".Trash").join(&after)).unwrap();
}
