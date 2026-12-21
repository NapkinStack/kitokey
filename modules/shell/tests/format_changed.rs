//! D130's commands: each change Settings asks of the formats — made, duplicated, renamed, changed,
//! deleted, hidden, shown again, made the default — as the page sends it, applied to the settings
//! read from their file, written, read back as after a restart, and offered at once; a change
//! `Refused` refuses says why and changes nothing. Names and words here are made up.

use kitokey_shell::formats::{self, Change, Formats, Refused, Section};
use kitokey_shell::settings::{self, Settings};
use kitokey_shell::words::Language;
use serde_json::{Value, json};

/// A change as the page sends it.
fn asked(change: Value) -> Change {
    serde_json::from_value(change).expect("a change the page sends reads")
}

/// The change applied to the settings the file holds, written as the command writes it, then read back as a new start reads
/// them: what `formats_offered` returns then, and what the change answered.
fn changed(path: &std::path::Path, change: Value) -> (Result<String, Refused>, Value) {
    let mut settings = settings::read(path).unwrap_or_default();
    let answer = settings::format_changed(&mut settings, asked(change), Language::French, |settings| {
        settings::write(path, settings)
    })
    .unwrap();
    let read = settings::read(path).unwrap_or_default();
    assert_eq!(read.formats, settings.formats, "what is held is what the file holds");
    (
        answer,
        serde_json::to_value(formats::offered(&read.formats, Language::French)).unwrap(),
    )
}

fn offered<'a>(formats: &'a Value, structure: &str) -> Option<&'a Value> {
    formats.as_array().unwrap().iter().find(|format| format["structure"] == structure)
}

fn sections() -> Value {
    json!([
        { "title": "Contexte", "about": "Où en est le client." },
        { "title": "Suites", "about": "Qui fait quoi, pour quand." },
    ])
}

#[test]
fn each_change_is_written_read_back_after_a_restart_and_offered_at_once() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");

    // Made.
    let (made, formats) = changed(
        &path,
        json!({ "change": "made", "name": "Lancement client", "sections": sections(), "actions": 1 }),
    );
    assert_eq!(made, Ok("lancement_client".to_string()));
    assert_eq!(
        offered(&formats, "lancement_client"),
        Some(
            &json!({ "structure": "lancement_client", "name": "Lancement client", "default": false, "shown": true,
                      "sections": sections(), "actions": 1 })
        )
    );
    // A built-in one carries its sections too, in the person's words, as its copy starts (D130's screen: its card
    // drawn from them, the editor of its copy filled with them).
    assert_eq!(
        offered(&formats, "stand_up").map(|format| (&format["sections"][2], &format["actions"])),
        Some((
            &json!({ "title": "Actions", "about": "Chaque tâche convenue ou demandée\u{a0}: quoi, qui et pour quand." }),
            &json!(2)
        ))
    );

    // Duplicated: one of the person's.
    let (twin, formats) = changed(
        &path,
        json!({ "change": "duplicated", "of": "lancement_client", "name": "Lancement bis" }),
    );
    assert_eq!(twin, Ok("lancement_bis".to_string()));
    assert_eq!(offered(&formats, "lancement_bis").unwrap()["name"], "Lancement bis");
    let read = settings::read(&path).unwrap();
    assert_eq!(
        read.formats.own("lancement_bis").unwrap().sections,
        read.formats.own("lancement_client").unwrap().sections
    );
    assert_eq!(read.formats.own("lancement_bis").unwrap().actions, Some(1));

    // Renamed: its name, never its structure.
    let (renamed, formats) = changed(
        &path,
        json!({ "change": "renamed", "structure": "lancement_bis", "name": "Relance client" }),
    );
    assert_eq!(renamed, Ok("lancement_bis".to_string()));
    assert_eq!(offered(&formats, "lancement_bis").unwrap()["name"], "Relance client");

    // Changed: its sections and the one holding the actions.
    let (changed_to, _) = changed(
        &path,
        json!({ "change": "changed", "structure": "lancement_bis",
                "sections": [{ "title": "Relance", "about": "Ce que le client attend." }], "actions": null }),
    );
    assert_eq!(changed_to, Ok("lancement_bis".to_string()));
    let read = settings::read(&path).unwrap();
    assert_eq!(
        read.formats.own("lancement_bis").unwrap().sections,
        [Section {
            title: "Relance".into(),
            about: "Ce que le client attend.".into()
        }]
    );
    assert_eq!(read.formats.own("lancement_bis").unwrap().actions, None);

    // Made the default.
    let (default, formats) = changed(&path, json!({ "change": "default", "structure": "lancement_client" }));
    assert_eq!(default, Ok("lancement_client".to_string()));
    assert_eq!(offered(&formats, "lancement_client").unwrap()["default"], true);
    assert_eq!(offered(&formats, "general").unwrap()["default"], false);

    // Hidden, then shown again: a built-in one.
    let (hidden, formats) = changed(&path, json!({ "change": "hidden", "structure": "interview", "hidden": true }));
    assert_eq!(hidden, Ok("interview".to_string()));
    assert_eq!(offered(&formats, "interview").unwrap()["shown"], false);
    let (shown, formats) = changed(&path, json!({ "change": "hidden", "structure": "interview", "hidden": false }));
    assert_eq!(shown, Ok("interview".to_string()));
    assert_eq!(offered(&formats, "interview").unwrap()["shown"], true);

    // Deleted: gone, and the default it was is `general` again.
    let (deleted, formats) = changed(&path, json!({ "change": "deleted", "structure": "lancement_client" }));
    assert_eq!(deleted, Ok("lancement_client".to_string()));
    assert_eq!(offered(&formats, "lancement_client"), None);
    assert_eq!(offered(&formats, "general").unwrap()["default"], true);
}

#[test]
fn a_built_in_format_is_duplicated_its_sections_in_the_persons_language() {
    // Each built-in one, in both languages: its sections in minutes/v5's order (its README's table,
    // written here again, never read from the shell), the actions where they were, what goes in each
    // section said.
    let expected: [(&str, &[&str], &[&str], usize); 6] = [
        (
            "general",
            &["Highlights", "Actions", "Key points"],
            &["Points saillants", "Actions", "Points clés"],
            1,
        ),
        (
            "one_to_one",
            &["Updates", "Feedback", "Actions"],
            &["Avancement", "Retours", "Actions"],
            2,
        ),
        (
            "stand_up",
            &["Progress", "Blockers", "Actions"],
            &["Avancées", "Blocages", "Actions"],
            2,
        ),
        (
            "client_call",
            &["Needs", "Questions", "Next steps"],
            &["Besoins", "Questions", "Prochaines étapes"],
            2,
        ),
        (
            "interview",
            &["Background", "Answers", "Questions", "Next steps"],
            &["Parcours", "Réponses", "Questions", "Prochaines étapes"],
            3,
        ),
        (
            "project_review",
            &["Status", "Risks", "Decisions", "Actions"],
            &["État", "Risques", "Décisions", "Actions"],
            3,
        ),
    ];
    assert_eq!(expected.map(|(built, ..)| built), formats::BUILT_IN);
    for (built, english, french, actions) in expected {
        for (language, titles) in [(Language::English, english), (Language::French, french)] {
            let mut formats = Formats::default();
            let made = formats
                .change(asked(json!({ "change": "duplicated", "of": built, "name": "Copie" })), language)
                .unwrap_or_else(|refused| panic!("{built} in {language:?} not duplicated: {refused:?}"));
            let copy = formats.own(&made).unwrap();
            let read: Vec<&str> = copy.sections.iter().map(|section| section.title.as_str()).collect();
            assert_eq!(read, titles, "{built} in {language:?}");
            assert_eq!(copy.actions, Some(actions), "{built} in {language:?}: the actions where they were");
            assert!(
                copy.sections.iter().all(|section| !section.about.trim().is_empty()),
                "{built} in {language:?}: what goes in each section said"
            );
        }
    }
}

#[test]
fn a_change_refused_says_why_and_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    let mut kept = Settings::default();
    kept.formats
        .made(
            "Lancement client",
            vec![Section {
                title: "A".into(),
                about: "B".into(),
            }],
            None,
        )
        .unwrap();
    settings::write(&path, &kept).unwrap();
    let before = std::fs::read_to_string(&path).unwrap();

    for (change, why) in [
        (
            json!({ "change": "made", "name": "lancement CLIENT", "sections": sections(), "actions": null }),
            json!({ "refused": "name_taken" }),
        ),
        (
            json!({ "change": "made", "name": "", "sections": sections(), "actions": null }),
            json!({ "refused": "name" }),
        ),
        (
            json!({ "change": "made", "name": "Autre", "sections": [], "actions": null }),
            json!({ "refused": "sections" }),
        ),
        (
            json!({ "change": "made", "name": "Autre", "sections": [{ "title": "A", "about": "B" }, { "title": "", "about": "C" }], "actions": null }),
            json!({ "refused": "section", "at": 1 }),
        ),
        (
            json!({ "change": "made", "name": "Autre", "sections": sections(), "actions": 5 }),
            json!({ "refused": "actions" }),
        ),
        (
            json!({ "change": "renamed", "structure": "general", "name": "Autre" }),
            json!({ "refused": "built_in" }),
        ),
        (
            json!({ "change": "deleted", "structure": "stand_up" }),
            json!({ "refused": "built_in" }),
        ),
        (
            json!({ "change": "hidden", "structure": "lancement_client", "hidden": true }),
            json!({ "refused": "not_built_in" }),
        ),
        (
            json!({ "change": "deleted", "structure": "nowhere" }),
            json!({ "refused": "unknown" }),
        ),
        (
            json!({ "change": "duplicated", "of": "nowhere", "name": "Autre" }),
            json!({ "refused": "unknown" }),
        ),
        (
            json!({ "change": "hidden", "structure": "general", "hidden": true }),
            json!({ "refused": "default" }),
        ),
    ] {
        let (answer, _) = changed(&path, change.clone());
        let refused = answer.expect_err(&format!("{change} made"));
        assert_eq!(serde_json::to_value(refused).unwrap(), why, "{change}");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), before, "{change} changed the file");
    }
    // Refused with no file yet: none is written.
    let unwritten = folder.path().join("unwritten.toml");
    let (answer, _) = changed(&unwritten, json!({ "change": "renamed", "structure": "general", "name": "Autre" }));
    assert!(answer.is_err());
    assert!(!unwritten.exists(), "a change refused wrote the settings");
    // A hidden one is never the default.
    let (hidden, _) = changed(&path, json!({ "change": "hidden", "structure": "interview", "hidden": true }));
    assert!(hidden.is_ok());
    let (answer, _) = changed(&path, json!({ "change": "default", "structure": "interview" }));
    assert_eq!(serde_json::to_value(answer.unwrap_err()).unwrap(), json!({ "refused": "hidden" }));
}

#[test]
fn the_formats_are_offered_in_settings_order_then_the_hidden_built_in_ones() {
    let mut formats = Formats::default();
    formats.hide("stand_up", true).unwrap();
    formats
        .made(
            "Notes",
            vec![Section {
                title: "Notes".into(),
                about: "Tout".into(),
            }],
            None,
        )
        .unwrap();
    let offered = formats::offered(&formats, Language::English);
    let structures: Vec<&str> = offered.iter().map(|format| format.structure.as_str()).collect();
    assert_eq!(
        structures,
        [
            "general",
            "one_to_one",
            "client_call",
            "interview",
            "project_review",
            "notes",
            "stand_up"
        ]
    );
    // A built-in one's sections in the person's language, shown or hidden: Settings draws its card
    // from them.
    for (built, titles) in [
        ("general", ["Highlights", "Actions", "Key points"]),
        ("stand_up", ["Progress", "Blockers", "Actions"]),
    ] {
        let format = offered.iter().find(|format| format.structure == built).unwrap();
        let read: Vec<&str> = format.sections.iter().map(|section| section.title.as_str()).collect();
        assert_eq!(read, titles, "{built} offered in English");
    }
}
