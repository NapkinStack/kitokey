//! An error of the window's page, reported (D268): the file and the line of the page's code, never the sentence.

use kitokey_shell::errors::{page, reports};

/// The word every sentence of these tests holds: never in a report.
const MARK: &str = "marguerite";

#[test]
fn an_error_of_the_page_is_reported_by_its_file_and_its_line_alone() {
    let folder = tempfile::tempdir().unwrap();
    reports::keep_in(folder.path());
    page::failed("TypeError", "tauri://localhost/window/list.js", 17, 74);
    // The same place again, at another column: one error, counted twice.
    page::failed("TypeError", "http://tauri.localhost/window/list.js", 17, 3);
    // A promise refused with what is no error of the language: no kind, no place.
    page::failed("", "", 0, 0);
    // What is no name of the page's code is left out.
    page::failed(MARK, &format!("tauri://localhost/{MARK}.js?q=1"), 4, 1);
    page::failed("Error", &format!("tauri://localhost/Réunion {MARK}.js"), 5, 1);
    let kept: Vec<_> = reports::kept()
        .into_iter()
        .map(|report| (report.program, report.code, report.ended, report.place, report.count))
        .collect();
    let said = |ended: &str, place: Option<&str>, count| {
        (
            "kitokey".to_string(),
            "page.failed".to_string(),
            ended.to_string(),
            place.map(str::to_string),
            count,
        )
    };
    assert_eq!(
        kept,
        [said("TypeError", Some("list.js:17"), 2), said("", None, 2), said("Error", None, 1)]
    );
    let text = std::fs::read_to_string(folder.path().join("reports.json")).unwrap();
    assert!(!text.contains(MARK), "{text}");
}
