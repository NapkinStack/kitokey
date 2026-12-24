//! The reports kept of Kitokey's technical errors (D261, PDR-0014): their closed list of fields, one report for
//! one error, and a bounded number of them.

use std::{collections::BTreeSet, fs, io};

use kitokey_shell::{
    errors::{
        Graphics, Seen, not_started,
        reports::{self, MOST, Reports, released},
    },
    model, registry,
};

fn seen(place: &str) -> Seen {
    Seen {
        code: "panic".into(),
        ended: "exit 101".into(),
        place: Some(place.into()),
        graphics: None,
    }
}

#[test]
fn a_report_holds_the_closed_list_and_no_other_field() {
    let folder = tempfile::tempdir().unwrap();
    let reports = Reports::of(folder.path().join("reports"));
    let graphics = Graphics {
        card: "a card".into(),
        driver: "a driver".into(),
        version: "1".into(),
    };
    let whole = Seen {
        graphics: Some(graphics),
        ..seen("src/a.rs:1")
    };
    reports
        .add("kitokey-transcription", whole, Some(model::file(&model::DEFAULT)))
        .unwrap();
    let text = fs::read_to_string(folder.path().join("reports/reports.json")).unwrap();
    let kept: serde_json::Value = serde_json::from_str(&text).unwrap();
    let fields: BTreeSet<&str> = kept[0].as_object().unwrap().keys().map(String::as_str).collect();
    let listed = "code count ended graphics memory_gb model place program system system_version time version";
    assert_eq!(fields, listed.split(' ').collect());
    let of_the_card: BTreeSet<&str> = kept[0]["graphics"].as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(of_the_card, "card driver version".split(' ').collect());
    assert_eq!(kept[0]["system"], std::env::consts::OS);
    assert_eq!(kept[0]["version"], env!("CARGO_PKG_VERSION"));
    assert!(kept[0]["time"].as_str().unwrap().ends_with('Z'), "{text}");
    let memory = registry::this_computer_memory().unwrap() as f64 / f64::from(1 << 30);
    assert!((kept[0]["memory_gb"].as_f64().unwrap() - memory).abs() <= 0.5, "{text}");
}

#[test]
fn a_model_is_named_only_when_the_signed_list_names_it() {
    let folder = tempfile::tempdir().unwrap();
    let reports = Reports::of(folder.path().into());
    let list = registry::shipped();
    let minutes = list.places.iter().map(|place| place.models[0].id.clone());
    let voices = [list.voices.segmentation, list.voices.embedding].map(|voice| model::file(&voice).to_string());
    let whisper = model::file(&list.listed[0].published).to_string();
    for listed in minutes.chain(voices).chain([whisper]) {
        reports.add("kitokey-summary", seen("src/a.rs:1"), Some(&listed)).unwrap();
        assert_eq!(reports.kept()[0].model.as_deref(), Some(listed.as_str()));
    }
    for other in ["marguerite-7b.gguf", "", "models/ggml-large-v3-turbo-q8_0.bin"] {
        reports.add("kitokey-summary", seen("src/a.rs:1"), Some(other)).unwrap();
        assert_eq!(reports.kept()[0].model, None, "{other}");
    }
}

#[test]
fn one_error_ten_times_is_one_report_with_its_count() {
    let folder = tempfile::tempdir().unwrap();
    let reports = Reports::of(folder.path().into());
    for _ in 0..10 {
        reports.add("kitokey-export", seen("src/a.rs:1"), None).unwrap();
    }
    assert_eq!(reports.kept().iter().map(|report| report.count).collect::<Vec<_>>(), [10]);
    // Another place, another program, another end: each another error.
    reports.add("kitokey-export", seen("src/a.rs:2"), None).unwrap();
    reports.add("kitokey-send", seen("src/a.rs:1"), None).unwrap();
    let ended = Seen {
        ended: "signal 6".into(),
        ..seen("src/a.rs:1")
    };
    reports.add("kitokey-export", ended, None).unwrap();
    let code = Seen {
        code: "fault.abort".into(),
        ..seen("src/a.rs:1")
    };
    reports.add("kitokey-export", code, None).unwrap();
    assert_eq!(
        reports.kept().iter().map(|report| report.count).collect::<Vec<_>>(),
        [10, 1, 1, 1, 1]
    );
    // Seen again, it is the last one seen.
    reports.add("kitokey-export", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(reports.kept().last().unwrap().count, 11);
    // Seen by another version, it is another error.
    let file = folder.path().join("reports.json");
    let older = fs::read_to_string(&file).unwrap().replace(env!("CARGO_PKG_VERSION"), "0.0.1");
    fs::write(&file, older).unwrap();
    reports.add("kitokey-export", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(reports.kept().last().unwrap().count, 1);
}

#[test]
fn past_the_most_kept_the_one_seen_longest_ago_goes() {
    let folder = tempfile::tempdir().unwrap();
    let reports = Reports::of(folder.path().into());
    for line in 0..=MOST {
        reports.add("kitokey-export", seen(&format!("src/a.rs:{line}")), None).unwrap();
    }
    let kept = reports.kept();
    assert_eq!(kept.len(), MOST);
    assert_eq!(kept[0].place.as_deref(), Some("src/a.rs:1"));
    assert_eq!(kept[MOST - 1].place, Some(format!("src/a.rs:{MOST}")));
}

#[test]
fn a_file_that_does_not_read_is_replaced_and_a_folder_that_cannot_be_written_is_said() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("reports.json"), "[{\"time\":").unwrap();
    let reports = Reports::of(folder.path().into());
    assert_eq!(reports.kept(), []);
    reports.add("kitokey-export", seen("src/a.rs:1"), None).unwrap();
    assert_eq!(reports.kept().len(), 1);
    let left: Vec<_> = fs::read_dir(folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left, ["reports.json"]);
    // A file where the folder should be.
    let nowhere = Reports::of(folder.path().join("reports.json"));
    assert!(nowhere.add("kitokey-export", seen("src/a.rs:1"), None).is_err());
}

#[test]
fn a_program_that_does_not_start_says_why_by_the_systems_number() {
    let missing = not_started(
        &std::process::Command::new("/nowhere/marguerite/kitokey-export")
            .spawn()
            .unwrap_err(),
    );
    assert_eq!(missing.code, "not_started.missing");
    assert!(missing.ended.starts_with("error "), "{missing:?}");
    let refused = not_started(&io::ErrorKind::PermissionDenied.into());
    assert_eq!((refused.code.as_str(), refused.ended.as_str()), ("not_started.refused", ""));
    let other = not_started(&io::Error::other("Marguerite"));
    assert_eq!(
        (other.code.as_str(), other.ended.as_str(), other.place),
        ("not_started.other", "", None)
    );
}

#[test]
fn reports_are_kept_beside_the_logs_not_among_them() {
    let named = if cfg!(target_os = "linux") {
        "kitokey/reports"
    } else {
        "Kitokey/reports"
    };
    assert!(reports::folder().unwrap().ends_with(named));
}

#[test]
fn a_linux_system_is_named_by_its_release_alone() {
    let fedora = "NAME=\"Fedora Linux\"\nVERSION_ID=45\nID=fedora\nPRETTY_NAME=\"Marguerite's\"\n";
    assert_eq!(released(fedora).as_deref(), Some("fedora 45"));
    assert_eq!(released("ID=\"arch\"\n").as_deref(), Some("arch"));
    assert_eq!(released("ID=\"Marguerite's own\"\nVERSION_ID=1\n"), None);
    assert_eq!(released("VERSION_ID=1\n"), None);
}
