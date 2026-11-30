//! A word found in the meetings (D127 a): their titles, their summaries and their transcripts, each group apart, each
//! result with its passage, the transcript's with its time. Meetings made here, for the test: nobody recorded.

use std::{fs, path::Path};

use kitokey_shell::{
    search::{self, Found},
    sessions,
};

const HEADER: &str = r#"{"type":"header","contract":"transcript/v1","engine":"e","model":"m","language":null,"context":null}"#;

fn meeting(root: &Path, name: &str, started: &str, title: Option<&str>, minutes: Option<&str>, lines: &[(f64, &str)]) {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap();
    fs::write(
        folder.join("session.json"),
        format!(r#"{{"contract":"session-audio/v2","started":"{started}","stopped":"{started}","tracks":{{}}}}"#),
    )
    .unwrap();
    if let Some(title) = title {
        fs::write(folder.join("title.txt"), title).unwrap();
    }
    if let Some(minutes) = minutes {
        fs::write(folder.join("minutes.md"), format!("---\ncontract: minutes/v3\n---\n{minutes}\n")).unwrap();
    }
    if !lines.is_empty() {
        let mut text = format!("{HEADER}\n");
        for (start, said) in lines {
            let said = serde_json::to_string(said).unwrap();
            text.push_str(&format!(
                r#"{{"type":"segment","speaker":"me","track":"local","voice":null,"start":{start},"end":{},"text":{said}}}"#,
                start + 2.0
            ));
            text.push('\n');
        }
        text.push_str("{\"type\":\"complete\",\"duration\":900.0}\n");
        fs::write(folder.join("transcript.jsonl"), text).unwrap();
    }
}

fn found(root: &Path, typed: &str) -> Found {
    search::found(&sessions::list(root, None), typed, &|| true).expect("a search no newer one replaced")
}

fn names(hits: &[search::Hit]) -> Vec<String> {
    hits.iter()
        .map(|hit| hit.folder.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn each_kind_is_found_apart_with_its_passage_and_the_transcript_s_time() {
    let root = tempfile::tempdir().unwrap();
    meeting(root.path(), "a", "2026-11-03T10:00:00+01:00", Some("Budget 2027"), None, &[]);
    meeting(
        root.path(),
        "b",
        "2026-11-02T10:00:00+01:00",
        None,
        Some("## Décisions\n\n- Le budget est revu en janvier."),
        &[],
    );
    meeting(
        root.path(),
        "c",
        "2026-11-01T10:00:00+01:00",
        None,
        None,
        &[(3.0, "Bonjour."), (754.2, "Le Budget, on en parle jeudi.")],
    );
    let found = found(root.path(), "budget");
    assert_eq!(names(&found.titles), ["a"]);
    assert_eq!(found.titles[0].passage, "Budget 2027");
    assert_eq!(names(&found.minutes), ["b"]);
    assert_eq!(found.minutes[0].passage, "Le budget est revu en janvier.");
    assert_eq!(found.minutes[0].start, None);
    assert_eq!(names(&found.transcripts), ["c"]);
    assert_eq!(found.transcripts[0].passage, "Le Budget, on en parle jeudi.");
    assert_eq!(found.transcripts[0].start, Some(754.2));
}

#[test]
fn every_word_typed_is_sought_in_one_passage_accents_and_case_aside() {
    let root = tempfile::tempdir().unwrap();
    meeting(
        root.path(),
        "both",
        "2026-11-02T10:00:00+01:00",
        None,
        None,
        &[(10.0, "Le BUDGET sera révisé.")],
    );
    meeting(
        root.path(),
        "apart",
        "2026-11-01T10:00:00+01:00",
        None,
        None,
        &[(10.0, "Le budget."), (20.0, "Il sera revise.")],
    );
    let found = found(root.path(), "  budgét   REVISE ");
    assert_eq!(names(&found.transcripts), ["both"]);
    assert_eq!(found.transcripts[0].passage, "Le BUDGET sera révisé.");
}

#[test]
fn a_long_passage_is_cut_on_spaces_around_the_word() {
    let root = tempfile::tempdir().unwrap();
    let before = "mot ".repeat(300);
    let after = " suite".repeat(300);
    meeting(
        root.path(),
        "long",
        "2026-11-01T10:00:00+01:00",
        None,
        Some(&format!("{before}budget{after}")),
        &[],
    );
    let passage = &found(root.path(), "budget").minutes[0].passage;
    assert!(
        passage.chars().count() <= search::PASSAGE_MOST,
        "{} characters: {passage}",
        passage.chars().count()
    );
    assert!(passage.contains("budget"), "{passage}");
    assert!(passage.starts_with("…") && passage.ends_with("…"), "{passage}");
    // Never a word cut in two: each piece between the ellipses is a whole word.
    let inner = passage.trim_start_matches('…').trim_end_matches('…');
    assert!(
        inner
            .split(' ')
            .filter(|w| !w.is_empty())
            .all(|w| ["mot", "budget", "suite"].contains(&w)),
        "{passage}"
    );
}

#[test]
fn one_result_per_meeting_and_group_the_first_the_meetings_newest_first() {
    let root = tempfile::tempdir().unwrap();
    meeting(
        root.path(),
        "older",
        "2026-11-01T10:00:00+01:00",
        None,
        None,
        &[(5.0, "budget un"), (9.0, "budget deux")],
    );
    meeting(root.path(), "newer", "2026-11-05T10:00:00+01:00", None, None, &[(7.0, "le budget")]);
    let found = found(root.path(), "budget");
    assert_eq!(names(&found.transcripts), ["newer", "older"]);
    assert_eq!(found.transcripts[1].start, Some(5.0));
}

#[test]
fn a_summary_s_front_matter_and_markup_are_not_its_text() {
    let root = tempfile::tempdir().unwrap();
    meeting(
        root.path(),
        "m",
        "2026-11-01T10:00:00+01:00",
        None,
        Some("## Points\n\n1. **Le contrat** est signé."),
        &[],
    );
    assert!(
        found(root.path(), "minutes").minutes.is_empty(),
        "the front matter's contract is no text of the summary"
    );
    assert_eq!(found(root.path(), "contrat").minutes[0].passage, "Le contrat est signé.");
}

#[test]
fn nothing_typed_finds_nothing_and_an_unreadable_file_is_passed_over() {
    let root = tempfile::tempdir().unwrap();
    meeting(root.path(), "good", "2026-11-02T10:00:00+01:00", None, None, &[(1.0, "budget")]);
    meeting(root.path(), "bad", "2026-11-01T10:00:00+01:00", None, Some("budget"), &[]);
    fs::write(root.path().join("bad").join("transcript.jsonl"), "not a transcript\n").unwrap();
    let nothing = found(root.path(), "   ");
    assert!(nothing.titles.is_empty() && nothing.minutes.is_empty() && nothing.transcripts.is_empty());
    let found = found(root.path(), "budget");
    assert_eq!(names(&found.transcripts), ["good"]);
    assert_eq!(names(&found.minutes), ["bad"]);
}

#[test]
fn a_search_a_newer_one_replaced_stops_and_says_so() {
    let root = tempfile::tempdir().unwrap();
    for at in 0..5 {
        meeting(
            root.path(),
            &format!("m{at}"),
            &format!("2026-11-0{}T10:00:00+01:00", at + 1),
            None,
            None,
            &[(1.0, "budget")],
        );
    }
    let listed = sessions::list(root.path(), None);
    let asked = std::cell::Cell::new(0);
    let current = || {
        asked.set(asked.get() + 1);
        asked.get() < 3
    };
    assert!(search::found(&listed, "budget", &current).is_none(), "replaced, it gives nothing");
    assert!(
        asked.get() < listed.len() + 1,
        "it stops at once, not after reading every meeting: asked {} times",
        asked.get()
    );
}

#[test]
fn a_newer_search_asked_makes_the_older_one_no_longer_current() {
    // The shell's own counter (`Shell::searches`): what `searched` hands `found` as « still current ».
    let searches = search::Searches::default();
    let older = searches.begin();
    assert!(searches.current(older), "alone, a search is current");
    let newer = searches.begin();
    assert!(!searches.current(older), "a newer search asked, the older one stops");
    assert!(searches.current(newer), "the newer one goes on");
}

#[test]
fn words_fold_as_the_window_folds_them() {
    // The same table the window's e2e reads against `folded` in ui/window.js: the sidebar and `searched` agree.
    let table: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/folding.json")).unwrap()).unwrap();
    let wrong: Vec<String> = table["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|case| {
            let (text, expected) = (case["text"].as_str().unwrap(), case["folded"].as_str().unwrap());
            let got = search::folded(text);
            (got != expected).then(|| format!("{}: {text:?} gave {got:?}, not {expected:?}", case["why"]))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
