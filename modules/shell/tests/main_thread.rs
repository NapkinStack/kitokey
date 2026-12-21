//! A window's focus is asked on the main thread alone (D92, #824). Asked from another thread, the
//! toolkit's getter sends its question to the main thread and waits for the answer: a caller holding
//! a lock the main thread then takes — `show`'s, the transcription's line — waits for ever, the
//! window frozen and nothing told. Read from the source: the race it guards is not one a test can
//! make happen at will.
//!
//! The minutes being written and their model are set and freed under the meeting's one lock, and
//! read under it (#1754): read apart, `makings` said nothing was being written while `making` still
//! refused « Refaire ». Read from the source for the same reason.

mod shell_sources;

static MAIN: std::sync::LazyLock<String> = std::sync::LazyLock::new(shell_sources::shell);

/// The body of `fn <name>(`, to its closing brace at the start of a line.
fn body(name: &str) -> &'static str {
    body_in(&MAIN, name)
}

fn body_in<'a>(source: &'a str, name: &str) -> &'a str {
    let start = source
        .find(&format!("\nfn {name}("))
        .unwrap_or_else(|| panic!("no fn {name} in main.rs"));
    let end = source[start..]
        .match_indices("\n}")
        .map(|(at, _)| at + start)
        .find(|&at| source[at + 2..].starts_with('\n') || source[at + 2..].starts_with("\r\n"))
        .expect("the function's end");
    &source[start..end]
}

/// Windows' checkout writes `\r\n` (CI, run 44217193636): a function ends there all the same.
#[test]
fn a_function_ends_at_its_brace_whatever_the_line_ends() {
    let source = "use x;\r\n\r\nfn tell_made(a: u8) {\r\n    a;\r\n}\r\n\r\nfn other() {}\r\n";
    assert_eq!(body_in(source, "tell_made"), "\nfn tell_made(a: u8) {\r\n    a;\r");
}

#[test]
fn the_focus_is_asked_on_the_main_thread_alone() {
    // Only `tell_made` asks it: another caller would ask it from wherever it runs.
    let callers: Vec<&str> = MAIN
        .match_indices("window_focused(")
        .filter(|(at, _)| !MAIN[..*at].ends_with("fn "))
        .map(|(at, _)| {
            let from = MAIN[..at].rfind("\nfn ").expect("inside a function") + 4;
            let name = &MAIN[from..];
            &name[..name.find('(').unwrap()]
        })
        .collect();
    assert_eq!(callers, ["tell_made"], "window_focused is asked by tell_made alone");

    // Within it, inside what is handed to the main thread, never before.
    let told = body("tell_made");
    let handed = told
        .find("run_on_main_thread(")
        .expect("tell_made hands the focus's question to the main thread");
    let asked = told.find("window_focused(").unwrap();
    assert!(asked > handed, "tell_made asks the focus on its caller's thread:\n{told}");
}

/// Whether the guard `let [mut ]writing = shell.writing_minutes.lock()…;` is held at `at` in `body`:
/// bound before it, not dropped, and its block not closed in between.
fn writing_held(body: &str, at: usize) -> bool {
    let Some(bound) = [
        "let mut writing = shell.writing_minutes.lock().unwrap();",
        "let writing = shell.writing_minutes.lock().unwrap();",
    ]
    .iter()
    .filter_map(|guard| body[..at].rfind(guard))
    .max() else {
        return false;
    };
    // A `drop(writing)` inside a block it then leaves (an early return) does not end the hold.
    let between = &body[bound..at];
    let mut depth = 0i32;
    for (i, c) in between.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth < 0 || (depth == 0 && between[i..].starts_with("drop(writing)")) {
            return false;
        }
    }
    true
}

/// Where the minutes' model is read apart from their meeting's lock, and why it may be.
const MODEL_READ_ALONE: [(&str, &str); 1] = [(
    "minutes_ended",
    "the thread that wrote the minutes reads their model to measure them; it is freed later, with the meeting, by minutes_next",
)];

#[test]
fn the_minutes_model_is_set_freed_and_read_with_their_meeting() {
    // Every hold of its lock, whatever it does with it, under the meeting's: set, freed or read.
    let held: Vec<usize> = MAIN.match_indices("minutes_by.lock()").map(|(at, _)| at).collect();
    let mut alone = Vec::new();
    for at in &held {
        let from = MAIN[..*at].rfind("\nfn ").expect("inside a function");
        let name = &MAIN[from + 4..];
        let name = &name[..name.find('(').unwrap()];
        if MODEL_READ_ALONE.iter().any(|(named, _)| *named == name) {
            // Read only: what it does with the lock, a copy, never a change.
            assert!(
                MAIN[*at..].starts_with("minutes_by.lock().unwrap().clone()"),
                "{name} may only read the minutes' model alone, never set or free it"
            );
            alone.push(name);
            continue;
        }
        assert!(
            writing_held(body(name), at - from),
            "{name} holds the minutes' model's lock outside their meeting's: `makings` can read one without the other"
        );
    }
    // Each exception still in use, and the model set, freed and read by `makings` somewhere.
    for (named, why) in MODEL_READ_ALONE {
        assert!(
            alone.contains(&named),
            "{named} no longer reads the minutes' model alone ({why}): remove it from MODEL_READ_ALONE"
        );
    }
    for name in ["write_minutes_from", "minutes_next", "makings"] {
        assert!(
            body(name).contains("minutes_by.lock()"),
            "{name} no longer holds the minutes' model's lock"
        );
    }
}
