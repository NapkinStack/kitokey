//! Kitokey started with the user's session (D32): an entry of the user's autostart folder, as
//! the XDG Autostart specification has it — the file is the setting, written once by itself.

use std::fs;

use kitokey_shell::{autostart, settings};

#[test]
fn the_entry_starts_the_tray_alone_and_nothing_once_the_package_is_gone() {
    let folder = tempfile::tempdir().unwrap();
    let entry = folder.path().join("autostart").join(autostart::NAME);
    assert_eq!(autostart::NAME, "com.napkinstack.Kitokey.desktop");
    assert!(!autostart::on(&entry));
    autostart::set(&entry, true).unwrap();
    assert!(autostart::on(&entry));
    let text = fs::read_to_string(&entry).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.first(), Some(&"[Desktop Entry]"), "{text}");
    // The tray, no window (D17); a removed package starts nothing.
    let wanted = ["Type=Application", "Exec=kitokey", "TryExec=kitokey"]; // gitleaks:allow: "kitokey" holds "key", no secret
    for line in wanted {
        assert!(lines.contains(&line), "{line} in {text}");
    }
    assert!(!text.contains("--window") && !text.contains("Hidden=true"), "{text}");
    autostart::set(&entry, false).unwrap();
    assert!(!entry.exists() && !autostart::on(&entry));
    // Off twice is off.
    autostart::set(&entry, false).unwrap();
}

#[test]
fn what_the_desktops_tools_turn_off_is_off() {
    let folder = tempfile::tempdir().unwrap();
    let entry = folder.path().join(autostart::NAME);
    for off in ["Hidden=true", "X-GNOME-Autostart-enabled=false", "Hidden = true"] {
        fs::write(&entry, format!("[Desktop Entry]\nType=Application\nExec=kitokey\n{off}\n")).unwrap();
        assert!(!autostart::on(&entry), "{off}");
    }
    fs::write(
        &entry,
        "[Desktop Entry]\nType=Application\nExec=kitokey\nHidden=false\nX-GNOME-Autostart-enabled=true\n",
    )
    .unwrap();
    assert!(autostart::on(&entry));
    // A key of another group is not the entry's.
    fs::write(&entry, "[Desktop Entry]\nExec=kitokey\n[Desktop Action other]\nHidden=true\n").unwrap();
    assert!(autostart::on(&entry));
}

#[test]
fn the_first_start_writes_it_once_and_never_again_once_turned_off() {
    let folder = tempfile::tempdir().unwrap();
    let entry = folder.path().join("autostart").join(autostart::NAME);
    let file = folder.path().join("kitokey").join("settings.toml");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "# mine\nreminder = false\n").unwrap();
    assert!(autostart::first(&entry, &file).unwrap());
    assert!(autostart::on(&entry));
    let written = fs::read_to_string(&file).unwrap();
    assert!(
        written.contains("# mine") && written.contains("reminder = false") && written.contains("autostart = true"),
        "{written}"
    );
    assert!(!autostart::first(&entry, &file).unwrap());
    // Turned off — by Settings or by the desktop's tools: the next starts leave it off.
    autostart::set(&entry, false).unwrap();
    assert!(!autostart::first(&entry, &file).unwrap() && !entry.exists());
    // No settings file yet is a first start too.
    let fresh = folder.path().join("fresh").join("settings.toml");
    let other = folder.path().join("other").join(autostart::NAME);
    assert!(autostart::first(&other, &fresh).unwrap() && autostart::on(&other));
    assert_eq!(settings::read(&fresh).unwrap().autostart, Some(true));
    // A settings file that cannot be read is never written over, and nothing starts by itself.
    let broken = folder.path().join("broken.toml");
    fs::write(&broken, "reminder = maybe\n").unwrap();
    let third = folder.path().join("third").join(autostart::NAME);
    assert!(autostart::first(&third, &broken).is_err() && !third.exists());
    assert_eq!(fs::read_to_string(&broken).unwrap(), "reminder = maybe\n");
}

#[test]
fn the_settings_file_keeps_whether_it_was_written() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("settings.toml");
    assert_eq!(settings::read(&file).unwrap().autostart, None);
    fs::write(&file, "autostart = false\n").unwrap();
    assert_eq!(settings::read(&file).unwrap().autostart, Some(false));
    let mut changed = settings::read(&file).unwrap();
    changed.autostart = Some(true);
    settings::write(&file, &changed).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "autostart = true\n");
}

#[test]
fn wholeheards_entry_becomes_kitokeys_and_an_entry_turned_off_stays_off() {
    let folder = tempfile::tempdir().unwrap();
    let before = folder.path().join(autostart::NAME_BEFORE);
    let entry = folder.path().join(autostart::NAME);
    assert_eq!(autostart::NAME_BEFORE, "dev.wholeheard.Wholeheard.desktop");
    // On under Wholeheard: on under Kitokey, Wholeheard's gone — its program is, once the package is replaced.
    fs::write(&before, "[Desktop Entry]\nType=Application\nExec=wholeheard\nTryExec=wholeheard\n").unwrap();
    assert!(autostart::carry_over(&before, &entry).unwrap());
    assert!(autostart::on(&entry) && !before.exists());
    assert!(fs::read_to_string(&entry).unwrap().contains("Exec=kitokey"));
    // Nothing left to carry: nothing done, Kitokey's own kept.
    assert!(!autostart::carry_over(&before, &entry).unwrap() && autostart::on(&entry));
    // Turned off under Wholeheard: off under Kitokey too.
    fs::remove_file(&entry).unwrap();
    fs::write(&before, "[Desktop Entry]\nType=Application\nExec=wholeheard\nHidden=true\n").unwrap();
    assert!(autostart::carry_over(&before, &entry).unwrap());
    assert!(!before.exists() && !autostart::on(&entry));
}

#[test]
fn at_the_start_a_wholeheard_user_who_had_it_start_with_the_session_keeps_it_under_kitokey() {
    let folder = tempfile::tempdir().unwrap();
    let entry = folder.path().join("autostart").join(autostart::NAME);
    let before = folder.path().join("autostart").join(autostart::NAME_BEFORE);
    // As Wholeheard left it: its entry on, its settings — carried over — saying it was written once.
    let file = folder.path().join("kitokey").join("settings.toml");
    fs::create_dir_all(before.parent().unwrap()).unwrap();
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&before, "[Desktop Entry]\nType=Application\nExec=wholeheard\n").unwrap();
    fs::write(&file, "autostart = true\n").unwrap();
    let start = autostart::at_start(&entry, &file);
    assert!(matches!(start.carried, Ok(true)) && matches!(start.written, Ok(false)), "{start:?}");
    assert!(autostart::on(&entry) && !before.exists(), "on under Kitokey, Wholeheard's gone");
    // Turned off under Wholeheard: still off, and never written by itself.
    fs::remove_file(&entry).unwrap();
    fs::write(&before, "[Desktop Entry]\nType=Application\nExec=wholeheard\nHidden=true\n").unwrap();
    let start = autostart::at_start(&entry, &file);
    assert!(matches!(start.carried, Ok(true)) && matches!(start.written, Ok(false)), "{start:?}");
    assert!(!autostart::on(&entry) && !before.exists());
}

// On Windows, the package's startup task (D84): Windows' Startup settings are the setting, and
// what Settings show is what Windows says of the task.

#[test]
fn each_state_of_the_windows_startup_task_is_shown_as_windows_holds_it() {
    use autostart::{Held, Task};
    assert_eq!(autostart::shown(Task::Enabled), (true, None));
    assert_eq!(autostart::shown(Task::Disabled), (false, None));
    // Turned off by the user in Windows: shown off, and only Windows turns it back on.
    assert_eq!(autostart::shown(Task::DisabledByUser), (false, Some(Held::User)));
    assert_eq!(autostart::shown(Task::DisabledByPolicy), (false, Some(Held::Policy)));
    assert_eq!(autostart::shown(Task::EnabledByPolicy), (true, Some(Held::Policy)));
}

#[test]
fn the_task_read_is_the_one_the_package_manifest_declares() {
    assert_eq!(autostart::TASK_ID, "KitokeyStartupTask");
}

#[test]
fn the_entry_is_the_setting_on_linux_alone() {
    if cfg!(any(windows, target_os = "macos")) {
        // No entry under AppData\Roaming\autostart nor Library/Application Support/autostart, which no session reads.
        assert!(autostart::file().is_none());
        // Neither a package nor a bundle here: Settings offer nothing.
        assert_eq!(autostart::task(), Ok(None));
    } else {
        assert!(autostart::file().is_some());
        assert_eq!(autostart::task(), Ok(None));
    }
}

#[test]
fn where_the_login_switch_is_turned_back_on_is_named_as_each_system_names_it() {
    // The three systems' sentences, whatever system runs this (`by_system!`).
    let words = include_str!("../src/words/window/settings.rs");
    for place in [
        // macOS 15's name and later; 14 says « Login Items », « Ouverture » alone.
        "System Settings › General › Login Items & Extensions.",
        "Réglages Système › Général › Ouverture et extensions.",
        "in Settings › Apps › Startup.",
        "dans Paramètres › Applications › Démarrage.",
    ] {
        assert_eq!(words.matches(place).count(), 1, "{place}");
    }
}

/// macOS answers « on » with an error when the user has not approved the item, or when it is on already: the switch then
/// says where to turn it back on, as on Windows, which refuses with no error — never a second explanation (#642).
#[test]
fn a_refusal_the_switch_itself_explains_is_no_failure() {
    use autostart::Task;
    assert!(
        autostart::settled(true, Task::DisabledByUser),
        "held: the switch's own line says where"
    );
    assert!(autostart::settled(true, Task::Enabled) && autostart::settled(false, Task::Disabled));
    assert!(autostart::settled(false, Task::DisabledByUser), "off, waiting or not");
    assert!(!autostart::settled(true, Task::Disabled) && !autostart::settled(false, Task::Enabled));
}

#[test]
fn a_switch_that_cannot_be_moved_sends_to_what_each_system_holds_it_by() {
    let words = include_str!("../src/words/failures.rs");
    for place in [
        "Check that your home folder is writable.",
        "Vérifiez que votre dossier personnel est accessible en écriture.",
        "Change it in System Settings › General › Login Items & Extensions.",
        "Changez-le dans Réglages Système › Général › Ouverture et extensions.",
        "Change it in Settings › Apps › Startup.",
        "Changez-le dans Paramètres › Applications › Démarrage.",
    ] {
        assert_eq!(words.matches(place).count(), 1, "{place}");
    }
}
