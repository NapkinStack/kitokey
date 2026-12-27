//! What Kitokey promises is said of the meetings, since it sends its technical error reports (D265, PDR-0014): none of
//! the sentences D247's table retires (`docs/project/drawings/D247-a-meeting-read-again/sentences.md`) is left in the
//! page, in the shell's words, or in the stores' listings — whose shots keep their own text until D258.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// As the table gives them, in lower case, their spaces plain; the start is enough where the rest was kept.
const RETIRED: [&str; 14] = [
    "rien ne quitte cet ordinateur",
    "nothing leaves this computer",
    "tout reste sur cet ordinateur",
    "everything stays on this computer",
    "rien n’est envoyé nulle part",
    "nothing is sent anywhere",
    "rien n’est envoyé sans votre demande",
    "nothing is sent unless you ask",
    "sur cet ordinateur, rien ne part",
    "on this computer, nothing leaves",
    "sur votre ordinateur : rien n’est envoyé",
    "on your computer: nothing is sent",
    "it has no account or server",
    "rien ne quitte votre ordinateur",
];

/// A text as it is read: its lines joined, the marks that begin a comment's lines left out, one kind of space and
/// of apostrophe.
fn read(text: &str) -> String {
    let words = text.replace("\\u{a0}", " ").replace('\'', "’").to_lowercase();
    let marks = |word: &&str| !word.chars().all(|c| "/!*#".contains(c));
    words.split_whitespace().filter(marks).collect::<Vec<_>>().join(" ")
}

fn retired_in(text: &str) -> Vec<&'static str> {
    let text = read(text);
    RETIRED.into_iter().filter(|retired| text.contains(retired)).collect()
}

/// Every file under `folder` with one of these endings.
fn files(folder: &Path, endings: &[&str], found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display())) {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, endings, found);
        } else if path.extension().is_some_and(|e| endings.iter().any(|ending| e == *ending)) {
            found.push(path);
        }
    }
}

#[test]
fn no_sentence_that_says_nothing_leaves_is_left() {
    let module = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut wrong = Vec::new();
    // The listings are Markdown; the shots' text is not.
    for (folder, endings) in [("ui", &["html", "js", "css"][..]), ("src", &["rs"]), ("../../docs/store", &["md"])] {
        let mut found = Vec::new();
        files(&module.join(folder), endings, &mut found);
        assert!(found.len() > 1, "{folder}: read nothing");
        for file in found {
            let retired = retired_in(&fs::read_to_string(&file).unwrap());
            wrong.extend(retired.iter().map(|retired| format!("{}: « {retired} »", file.display())));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} sentences to say of the meetings:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_retired_sentence_is_found_however_its_file_writes_it() {
    for written in [
        "x: \"Réunion confidentielle\\u{a0}: rien ne quitte cet ordinateur.\"",
        "// Nothing is ticked, and nothing leaves this\n// computer before",
        "votre ordinateur\u{a0}: rien n'est envoyé. sur votre ordinateur\u{a0}: rien n'est envoyé",
    ] {
        assert_eq!(retired_in(written).len(), 1, "{written}");
    }
    assert!(retired_in("Cette réunion reste sur cet ordinateur").is_empty());
}
