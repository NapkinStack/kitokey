//! The licence as the shell sees it, and the trial's gate before a recording (PDR-0005, D83):
//! refused on a trial licence whose trial is over, and on the Mac App Store before the trial is
//! started or Kitokey bought (PDR-0010, D139); anything else records.

use std::{fs, path::Path};

use kitokey_shell::{
    licence::{self, Licence, Purchase},
    sessions::instant,
    trial::{self, Left},
};

const DAY: i64 = 86_400;

/// The day the trial began, in these tests.
fn first() -> i64 {
    instant("2026-11-05T09:00:00Z").unwrap()
}

/// A folder of meetings whose trial began on the first day, with ten meetings made here the
/// next day: over 14 days after the first.
fn ten_made() -> tempfile::TempDir {
    made(10)
}

/// The same, with `count` meetings made here.
fn made(count: usize) -> tempfile::TempDir {
    let meetings = tempfile::tempdir().unwrap();
    trial::begin(meetings.path(), first()).unwrap();
    for index in 0..count {
        let name = format!("2026-11-06_10-{index:02}");
        let folder = meetings.path().join(&name);
        fs::create_dir_all(&folder).unwrap();
        let json = format!(
            r#"{{"contract":"session-audio/v2","started":"2026-11-06T10:{index:02}:00Z","stopped":"2026-11-06T10:{index:02}:30Z","tracks":{{}}}}"#
        );
        fs::write(folder.join("session.json"), json).unwrap();
        trial::made(meetings.path(), &name).unwrap();
    }
    meetings
}

#[test]
fn a_recording_is_refused_on_a_trial_licence_once_its_trial_is_over() {
    let meetings = ten_made();
    assert!(licence::refused(&Ok(Licence::Trial), meetings.path(), first() + 14 * DAY));
    assert!(licence::refused(&Ok(Licence::Trial), meetings.path(), first() + 400 * DAY));
}

#[test]
fn a_trial_not_over_records() {
    let meetings = ten_made();
    assert!(!licence::refused(&Ok(Licence::Trial), meetings.path(), first() + 14 * DAY - 1));
    // No trial's day kept in this folder of meetings: never over.
    let none = tempfile::tempdir().unwrap();
    assert!(!licence::refused(&Ok(Licence::Trial), none.path(), first() + 400 * DAY));
}

#[test]
fn a_licence_bought_not_active_not_read_or_not_from_the_store_records_as_today() {
    let meetings = ten_made();
    for licence in [
        Ok(Licence::Bought),
        Ok(Licence::Inactive),
        Ok(Licence::NotFromStore),
        Err("the Store did not answer".to_string()),
    ] {
        assert!(!licence::refused(&licence, meetings.path(), first() + 400 * DAY), "{licence:?}");
    }
}

#[test]
fn settings_say_what_is_left_on_a_trial_licence_alone() {
    let meetings = ten_made();
    let trial = Ok(Licence::Trial);
    assert_eq!(
        licence::left(&trial, meetings.path(), first() + 3 * DAY),
        Some(Left { days: 11, meetings: 0 })
    );
    // Over: nothing is left to say; the refusal says the rest.
    assert_eq!(licence::left(&trial, meetings.path(), first() + 14 * DAY), None);
    // Before its first day, the trial whole.
    let none = tempfile::tempdir().unwrap();
    assert_eq!(licence::left(&trial, none.path(), first()), Some(Left { days: 14, meetings: 10 }));
    for licence in [
        Ok(Licence::Bought),
        Ok(Licence::Inactive),
        Ok(Licence::NotFromStore),
        Err("the Store did not answer".to_string()),
    ] {
        assert_eq!(licence::left(&licence, meetings.path(), first() + 3 * DAY), None, "{licence:?}");
        assert_eq!(licence::left(&licence, none.path(), first()), None, "{licence:?}");
    }
}

#[test]
fn settings_say_the_meetings_left_once_the_days_have_passed() {
    // 14 days past, one meeting short of ten: not over, the meetings alone are left — said, where
    // a trial judged by its days alone would say nothing.
    let meetings = made(9);
    assert_eq!(
        licence::left(&Ok(Licence::Trial), meetings.path(), first() + 20 * DAY),
        Some(Left { days: 0, meetings: 1 })
    );
}

/// The Mac App Store's trial is fourteen days from Apple's own date (PDR-0010): never the ten meetings of Windows'.
#[test]
fn the_mac_app_stores_trial_records_its_thirteenth_day_and_is_refused_its_fifteenth() {
    // No meeting made here: Windows' rule would not be over.
    let meetings = tempfile::tempdir().unwrap();
    let trial = Ok(Licence::TrialSince(first()));
    for records in [first() + 12 * DAY, first() + 14 * DAY - 1, first() - 400 * DAY] {
        assert!(!licence::refused(&trial, meetings.path(), records), "{records}");
    }
    for refused in [first() + 14 * DAY, first() + 400 * DAY] {
        assert!(licence::refused(&trial, meetings.path(), refused), "{refused}");
    }
    assert_eq!(
        licence::left(&trial, meetings.path(), first() + 12 * DAY),
        Some(Left { days: 2, meetings: 0 })
    );
    assert_eq!(licence::left(&trial, meetings.path(), first() + 14 * DAY), None);
}

/// Neither the trial nor the unlock: nothing records until the person chooses one (PDR-0010).
#[test]
fn neither_tried_nor_bought_on_the_mac_app_store_records_nothing() {
    let meetings = tempfile::tempdir().unwrap();
    assert!(licence::refused(&Ok(Licence::NotBought), meetings.path(), first()));
    assert_eq!(licence::left(&Ok(Licence::NotBought), meetings.path(), first()), None);
}

#[test]
fn outside_windows_there_is_nothing_to_buy_from() {
    // Off Windows, no Store: no Store ID, and a purchase that says so at once. The stand-in, which
    // another test of this file may name meanwhile, has no Store ID either.
    if cfg!(not(windows)) {
        assert_eq!(licence::store_id(None), Ok(None));
        let (said, heard) = std::sync::mpsc::channel();
        licence::purchase(None, "9NBLGGH4R315", move |purchase| said.send(purchase).unwrap());
        assert_eq!(heard.recv().unwrap(), Purchase::Nothing);
    }
    // The Store's page, by the product's Store ID, as Microsoft recommends.
    assert_eq!(licence::page("9NBLGGH4R315"), "ms-windows-store://pdp/?ProductId=9NBLGGH4R315");
}

#[test]
fn only_a_product_store_id_of_twelve_letters_and_digits_is_bought_or_opened() {
    // A SKU's Store ID: the product's, then the SKU's own four characters (*Store IDs*).
    assert_eq!(licence::product("9NBLGGH4R315/000N"), Some("9NBLGGH4R315"));
    assert_eq!(licence::product("9NBLGGH4R315"), Some("9NBLGGH4R315"));
    for sku in [
        "",
        "/000N",
        "9NBLGGH4R31/000N",
        "9NBLGGH4R3155/000N",
        "9NBLGGH4R31,/000N",
        "9NBLGGH4R31 /000N",
        "9NBLGGH4R31&/000N",
        "9NBLGGH4R3É/000N",
        "9NBLGGH4R31\"/000N",
    ] {
        assert_eq!(licence::product(sku), None, "{sku:?}");
    }
}

/// What the stand-in says, and what `read` answers then.
fn says(file: &Path, word: &str) -> Result<Licence, String> {
    fs::write(file, word).unwrap();
    licence::read(None)
}

/// What a build from the source answers: not from the Store, or on the Mac a store that cannot be read, which records.
fn unsold(read: Result<Licence, String>) -> bool {
    if cfg!(target_os = "macos") {
        read.is_err()
    } else {
        read == Ok(Licence::NotFromStore)
    }
}

/// The one test that names the stand-in in the environment: tests run side by side, and the
/// environment is the process's.
#[test]
fn the_stand_in_is_read_anew_at_each_start_and_by_a_build_for_the_tests_alone() {
    // SAFETY: no other test of this file reads or writes the environment.
    unsafe { std::env::remove_var("KITOKEY_LICENCE") };
    assert!(unsold(licence::read(None)));
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("licence");
    // SAFETY: as above.
    unsafe { std::env::set_var("KITOKEY_LICENCE", &file) };
    if cfg!(debug_assertions) {
        // Not there: a licence that could not be read.
        assert!(licence::read(None).is_err());
        // Read again each time: turned bought while Kitokey is open, it is bought at the next start.
        assert_eq!(says(&file, "trial\n"), Ok(Licence::Trial));
        assert_eq!(says(&file, "bought\n"), Ok(Licence::Bought));
        assert_eq!(says(&file, "inactive"), Ok(Licence::Inactive));
        assert_eq!(says(&file, "none"), Ok(Licence::NotFromStore));
        assert_eq!(says(&file, "not bought"), Ok(Licence::NotBought));
        assert_eq!(says(&file, "trial since 1793869200\n"), Ok(Licence::TrialSince(1_793_869_200)));
        for unread in ["unread", "trial since", "trial since yesterday"] {
            assert!(says(&file, unread).is_err(), "{unread}");
        }
    } else {
        // A build made for release never reads it: `cargo test --release --test licence`.
        for word in ["trial", "bought", "inactive", "not bought", "trial since 0", "unread"] {
            assert!(unsold(says(&file, word)), "{word}");
        }
    }
}
