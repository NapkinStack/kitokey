//! Every program the shell starts goes through `background::command` (#1666): on Windows, Kitokey's
//! own program is a window program, and a program started with `Command::new` there would open a
//! console window beside it. Read in the sources, so that a new start cannot forget it.

use std::{fs, path::Path};

#[test]
fn every_program_is_started_without_a_console_of_its_own() {
    let sources = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut started = 0;
    let mut bare = Vec::new();
    // The program's areas, `src/app/` (D236), as well.
    let files = fs::read_dir(&sources).unwrap().chain(fs::read_dir(sources.join("app")).unwrap());
    for entry in files {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "rs") || path.ends_with("background.rs") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for (number, line) in text.lines().enumerate() {
            if line.contains("Command::new(") {
                bare.push(format!("{}:{}: {}", path.display(), number + 1, line.trim()));
            }
            started += line.matches("background::command(").count();
        }
    }
    assert!(
        bare.is_empty(),
        "started with Command::new, a console window on Windows:\n{}",
        bare.join("\n")
    );
    // The shell's sixteen starts, counted on 2026-12-14: a scan that finds none read nothing.
    assert!(started >= 16, "only {started} starts through background::command");
}

#[test]
fn work_seen_begins_the_half_second_again() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // Busy at the fifth look alone: five more are free before it says so.
    let looked = AtomicUsize::new(0);
    assert!(kitokey_shell::background::free(
        &|| looked.fetch_add(1, Ordering::SeqCst) == 4,
        &|| false
    ));
    assert_eq!(looked.load(Ordering::SeqCst), 10);
}
