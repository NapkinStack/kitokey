//! D161, criterion 3: the toast says successes only. A failure is said where it stays until the next attempt — the
//! page's banner, `#page-said`, or beside its cause —, never by the toast, which is erased after a few seconds (WAI-ARIA
//! APG Alert: « avoid designing alerts that disappear automatically »; Apple's HIG: « Use an alert — not a
//! notification — to display an error message »).

mod page;

/// The window's scripts, one after the other (D235).
static PAGE: std::sync::LazyLock<String> = std::sync::LazyLock::new(page::script);

/// What the toast may say: each a success, or the result of an action that ended as asked.
const SUCCESSES: &[&str] = &[
    "minutes_copied",
    "dates_saved",
    "diagnostic_copied",
    // The diagnostic copied, nothing in it: the copy succeeded, there was nothing to copy.
    "diagnostic_empty",
    "version_back_said",
    "title_proposed",
    // A service kept for a meeting, forgotten from Settings (D250); not forgotten, it is said under its list.
    "kept_forgotten",
    // The reports' sending turned off as asked, and the banner answered (D265); a choice not saved is said in the banner.
    "report_auto_off",
    "report_offer_said",
    // A problem told, sent or kept to leave (D269); refused, it is said in its dialog.
    "problem_said",
    // A making ended while another screen was shown (criterion 4).
    "minutes_ready_here",
    "transcript_ready_here",
];

/// The text of each call `say(…)`'s arguments, the function's own definition left out.
fn says(page: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (at, _) in page.match_indices("say(") {
        let before = page[..at].chars().next_back();
        if before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') || page[..at].ends_with("function ") {
            continue;
        }
        let open = at + "say(".len();
        let mut depth = 1;
        let mut end = open;
        for (i, c) in page[open..].char_indices() {
            match c {
                '(' | '{' | '[' => depth += 1,
                ')' | '}' | ']' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                end = open + i;
                break;
            }
        }
        found.push(&page[open..end]);
    }
    found
}

/// The first argument of a call's arguments: up to the first comma outside parentheses, braces and brackets.
fn first(arguments: &str) -> &str {
    let mut depth = 0;
    for (i, c) in arguments.char_indices() {
        match c {
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => return &arguments[..i],
            _ => {}
        }
    }
    arguments
}

/// Each `words.<key>` a text names.
fn keys(text: &str) -> Vec<&str> {
    text.match_indices("words.")
        .map(|(at, _)| {
            let rest = &text[at + "words.".len()..];
            &rest[..rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())]
        })
        .collect()
}

#[test]
fn the_toast_says_successes_only() {
    let calls = says(&PAGE);
    assert!(calls.len() >= SUCCESSES.len(), "say( read {} times: {calls:?}", calls.len());
    for call in calls {
        let said = first(call);
        let named = keys(said);
        assert!(!named.is_empty(), "say({said}…): the toast says a sentence of words/, by its key");
        for key in named {
            assert!(
                SUCCESSES.contains(&key),
                "say({said}…): « {key} » is not a success; a failure is said in #page-said or beside its cause (D161)"
            );
        }
    }
}

#[test]
fn the_reading_finds_each_call_and_its_first_argument() {
    let page = "function say(text, action = null) {}\n\
                say(words.minutes_copied);\n\
                say(lines ? words.diagnostic_copied : words.diagnostic_empty);\n\
                say(words.version_back_said, { label: words.undo, act: () => swap().then(() => refresh(), (why) => say(fill(words.previous_failed, why))) });\n\
                essay(words.other); toast.say(words.other);";
    let firsts: Vec<&str> = says(page).into_iter().map(first).collect();
    assert_eq!(
        firsts,
        [
            "words.minutes_copied",
            "lines ? words.diagnostic_copied : words.diagnostic_empty",
            "words.version_back_said",
            "fill(words.previous_failed, why)",
        ]
    );
}
