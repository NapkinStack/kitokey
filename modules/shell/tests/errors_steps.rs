//! A failure in Kitokey itself that leaves it running (D268): one stable code, on the written list, and never the
//! sentence. One test at a time: the reports are this whole program's.

use std::{
    io,
    sync::{Mutex, MutexGuard, OnceLock},
};

use kitokey_shell::{
    errors::{
        codes::{Whose, whose},
        reports::{self, kept},
        steps,
    },
    model::{self, Failed},
    settings::Refused,
    words::{Failure, Refusal},
};

/// The word every detail of these tests holds: never in a report.
const MARK: &str = "marguerite";

fn alone() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    static FOLDER: OnceLock<tempfile::TempDir> = OnceLock::new();
    let one = ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let folder = FOLDER.get_or_init(|| tempfile::tempdir().unwrap()).path();
    reports::keep_in(folder);
    let _ = std::fs::remove_file(folder.join("reports.json"));
    one
}

fn said() -> Vec<(String, String)> {
    let kept = kept();
    let text = serde_json::to_string(&kept).unwrap();
    assert!(!text.contains(MARK), "{text}");
    kept.into_iter().map(|report| (report.code, report.ended)).collect()
}

/// A failure of the system's, as the code hands it on: a sentence that names a folder, then its number.
fn system(number: i32) -> String {
    format!("{MARK}: {}", io::Error::from_raw_os_error(number))
}

#[test]
fn a_command_that_fails_is_reported_by_its_code_and_the_systems_number() {
    let _alone = alone();
    let (full, refused, other) = if cfg!(windows) { (112, 5, 1117) } else { (28, 13, 5) };
    steps::command(Failure::MeetingFile, &system(other));
    steps::command(Failure::MeetingFile, &system(full));
    steps::command(Failure::SettingsUnwritten, &system(refused));
    steps::command(Failure::Keyring, MARK);
    // A number that is not the system's, in a sentence of its own.
    steps::command(Failure::Unexpected, &format!("(os error {MARK})"));
    let one = |code: &str, ended: &str| (code.to_string(), ended.to_string());
    assert_eq!(
        said(),
        [
            one("meeting.unwritable", &format!("error {other}")),
            one("disk.full", &format!("error {full}")),
            one("right.missing", &format!("error {refused}")),
            one("keyring.refused", ""),
            one("command.unexpected", ""),
        ]
    );
}

#[test]
fn each_number_of_a_full_disk_or_a_missing_right_has_that_name() {
    let _alone = alone();
    let (full, refused): (&[i32], &[i32]) = if cfg!(windows) {
        (&[112, 39], &[5, 19, 1314])
    } else if cfg!(target_os = "macos") {
        (&[28, 69], &[13, 1, 30])
    } else {
        (&[28, 122], &[13, 1, 30])
    };
    for number in full.iter().chain(refused) {
        steps::command(Failure::MeetingFile, &system(*number));
    }
    let named = |numbers: &[i32], code: &str| -> Vec<_> {
        let one = |number: &i32| (code.to_string(), format!("error {number}"));
        numbers.iter().map(one).collect()
    };
    assert_eq!(said(), [named(full, "disk.full"), named(refused, "right.missing")].concat());
}

#[test]
fn what_the_person_ends_or_a_program_reports_makes_none() {
    let _alone = alone();
    for failure in [
        Failure::Busy,
        Failure::SettingsUnread(Refused::SessionsNotWhole { line: 3 }),
        Failure::ModelAbsent,
        Failure::BadAddress,
        Failure::InClear,
        Failure::Confidential,
        Failure::FolderUnmade,
        Failure::ProgramNotStarted,
        Failure::ExportNotWritten,
        Failure::ExportTooLong,
        Failure::VoicesChanged,
    ] {
        steps::command(failure, MARK);
    }
    steps::fetch(MARK, &Failed::Cut(MARK.into()));
    steps::fetch(MARK, &Failed::Cancelled);
    assert_eq!(said(), []);
}

/// One code is told from many places: the report says which, a file of the code and its line, as the relay takes it.
#[test]
fn a_command_that_fails_is_reported_with_where_it_was_told() {
    let _alone = alone();
    steps::command(Failure::Unexpected, MARK);
    let here = line!() - 1;
    steps::command(Failure::Unexpected, MARK);
    let places: Vec<_> = kept().into_iter().filter_map(|report| report.place).collect();
    assert_eq!(places, [here, here + 2].map(|line| format!("tests/errors_steps.rs:{line}")));
    said();
}

/// The computer in one line, for the log: what a report says of it, and nothing that says whose it is.
#[test]
fn the_computer_is_said_as_a_report_says_it() {
    let said = reports::computer();
    assert!(
        said.starts_with(&format!("Kitokey {}, {} ", kitokey_shell::VERSION, std::env::consts::OS)),
        "{said}"
    );
    assert!(said.ends_with(" GB") && !said.contains(['/', '\\', '\n']), "{said}");
}

#[test]
fn a_fetch_that_fails_is_reported_with_the_model_of_the_list() {
    let _alone = alone();
    let file = model::file(&model::DEFAULT);
    steps::fetch(file, &Failed::NoRoom { needed: 2, free: 1 });
    steps::fetch(MARK, &Failed::NotPublished(MARK.into()));
    let models: Vec<_> = kept().into_iter().map(|report| (report.code, report.model)).collect();
    assert_eq!(
        models,
        [
            ("download.no_room".to_string(), Some(file.to_string())),
            ("download.not_published".to_string(), None)
        ]
    );
    said();
}

#[test]
fn each_failures_code_is_on_the_list_and_kitokeys() {
    let refused = Refused::Unopened;
    for failure in [
        Failure::Unexpected,
        Failure::MeetingFile,
        Failure::SettingsUnread(refused),
        Failure::SettingsLocked(refused),
        Failure::SettingsUnwritten,
        Failure::Keyring,
        Failure::FolderNotOpened,
        Failure::LinkNotOpened,
        Failure::KeyboardSettings,
        Failure::Autostart,
        Failure::Trash(Refusal::NotAllowed),
        Failure::Trash(Refusal::NoSpace),
        Failure::Trash(Refusal::Other),
    ] {
        let code = steps::code_of(failure).unwrap();
        assert_eq!(whose(code), Some(Whose::Kitokey), "{code}");
    }
}
