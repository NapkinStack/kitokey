//! A meeting titled by Kitokey (D127, criterion 3): with no name the user gave it, the title its summary gives, else
//! its summary's first highlight — the first section's first paragraph or item, its first sentence —, said as
//! Kitokey's guess (`guessed`); the user's own name is never a guess.

use std::fs;

use kitokey_shell::{named, sessions};

/// A folder of the test's own, removed with what it holds when its `TempDir` is dropped (#830).
fn folder(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let held = tempfile::Builder::new()
        .prefix(&format!("kitokey-titled-{name}-"))
        .tempdir()
        .unwrap();
    let made = held.path().to_path_buf();
    let dir = made.join("2026-10-28_14-00");
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("session.json"),
        r#"{"contract":"session-audio/v2","started":"2026-10-28T14:00:00+01:00","stopped":"2026-10-28T14:10:00+01:00","tracks":{}}"#,
    )
    .unwrap();
    (held, made)
}

fn minutes(all: &std::path::Path, title: Option<&str>, first: &str) {
    let named = title.map_or(String::new(), |title| format!("title: {title}\n"));
    fs::write(
        all.join("2026-10-28_14-00").join("minutes.md"),
        format!(
            "---\ncontract: minutes/v4\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n{named}---\n\n\
             ## Points saillants\n\n{first}\n\n## Actions\n\n- Rien\n\n## Points clés\n\n- Rien\n"
        ),
    )
    .unwrap();
}

/// The meeting's title as the list has it, and whether it is Kitokey's guess.
fn listed(all: &std::path::Path) -> (Option<String>, bool) {
    let one = sessions::list(all, None).remove(0);
    (one.title, one.guessed)
}

#[test]
fn no_title_given_the_first_highlight_its_first_sentence_without_its_period_said_as_a_guess() {
    let (_held, all) = folder("sentence");
    minutes(&all, None, "Le devis part vendredi chez le client. La suite plus tard.");
    assert_eq!(listed(&all), (Some("Le devis part vendredi chez le client".into()), true));
    // An abbreviation's period ends no sentence: « M. », « Mr. », « p. ex. » (#1418, nora).
    minutes(&all, None, "M. Dupont présente le budget. Puis le reste.");
    assert_eq!(listed(&all), (Some("M. Dupont présente le budget".into()), true), "« M. »");
    minutes(&all, None, "Mr. Smith signs. Then the rest.");
    assert_eq!(listed(&all), (Some("Mr. Smith signs".into()), true), "« Mr. »");
    minutes(&all, None, "Un point, p. ex. le devis, est revu. Ensuite.");
    assert_eq!(
        listed(&all),
        (Some("Un point, p. ex. le devis, est revu".into()), true),
        "« p. ex. »"
    );
    minutes(&all, None, "Qui paie le devis ? Personne encore.");
    assert_eq!(
        listed(&all),
        (Some("Qui paie le devis ?".into()), true),
        "a question keeps its mark"
    );
    minutes(&all, None, "- Le budget est validé [01:10]\n- Un autre point.");
    assert_eq!(
        listed(&all),
        (Some("Le budget est validé".into()), true),
        "an item, its time left out"
    );
    minutes(&all, None, "Le **budget** est `validé`.");
    assert_eq!(
        listed(&all),
        (Some("Le budget est validé".into()), true),
        "its words, their markup aside"
    );
}

#[test]
fn a_long_highlight_is_cut_on_a_word_with_an_ellipsis_within_a_title_s_80_characters() {
    let (_held, all) = folder("long");
    let said = "Le calendrier du lancement est repoussé de deux semaines pour laisser le temps de recruter deux personnes";
    minutes(&all, None, &format!("- {said} [00:12]"));
    let (title, guessed) = listed(&all);
    let title = title.unwrap();
    assert!(guessed);
    assert!(title.chars().count() <= 80, "{title}");
    let kept = title.strip_suffix('…').expect("an ellipsis where cut");
    assert!(
        said.starts_with(kept) && said[kept.len()..].starts_with(' '),
        "cut on a word: {title}"
    );
    assert!(
        said[kept.len() + 1..].split(' ').next().unwrap().chars().count() + kept.chars().count() + 2 > 80,
        "as many words as fit: {title}"
    );
    let one = "W".repeat(120);
    minutes(&all, None, &one);
    let (title, _) = listed(&all);
    assert_eq!(
        title.as_deref().map(|title| title.chars().count()),
        Some(80),
        "one word longer than a title: its start"
    );
}

#[test]
fn the_summary_s_own_title_comes_first_then_its_highlight_both_guesses_the_user_s_name_never() {
    let (_held, all) = folder("order");
    let dir = all.join("2026-10-28_14-00");
    assert_eq!(listed(&all), (None, false), "no summary: named by its date, no guess");
    minutes(&all, Some("\"Comité budget\""), "Le budget est revu.");
    assert_eq!(listed(&all), (Some("Comité budget".into()), true));
    minutes(&all, None, "Le budget est revu.");
    assert_eq!(listed(&all), (Some("Le budget est revu".into()), true));
    named::write(&dir, "Mon point").unwrap();
    assert_eq!(listed(&all), (Some("Mon point".into()), false), "the user's name wins, no guess");
    named::write(&dir, "").unwrap();
    assert_eq!(
        listed(&all),
        (Some("Le budget est revu".into()), true),
        "their name taken away: the guess comes back"
    );
}

#[test]
fn a_summary_that_does_not_read_or_holds_no_words_gives_no_title() {
    let (_held, all) = folder("none");
    let dir = all.join("2026-10-28_14-00");
    minutes(&all, None, "");
    assert_eq!(listed(&all), (None, false), "a first section with nothing in it");
    fs::write(
        dir.join("minutes.md"),
        "---\ncontract: minutes/v4\nmade: 2026-10-28T15:00:00+01:00\nprovider: local\nmodel: m\ncontext: null\n---\n\n## Points saillants\n\nLe budget.\n",
    )
    .unwrap();
    assert_eq!(listed(&all), (None, false), "one section of three: no summary that reads");
    fs::write(dir.join("minutes.md"), "Le budget.\n").unwrap();
    assert_eq!(listed(&all), (None, false), "no front matter");
}

/// Kitokey's mark said in each language, never empty — an image without a name (WCAG 2.2 SC 1.1.1, 4.1.2) — and each
/// language its own word.
#[test]
fn the_mark_is_said_in_each_language() {
    use kitokey_shell::words::{Language, window};
    let (english, french) = (
        window(Language::English).list.title_guessed,
        window(Language::French).list.title_guessed,
    );
    assert!(!english.trim().is_empty() && !french.trim().is_empty(), "{english:?} {french:?}");
    assert_ne!(english, french);
}
