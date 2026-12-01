//! How long the search takes on a set of meetings (D127, criterion 2): what `searched` does for one word typed —
//! the list read, then every summary and transcript sought —, the median of ten runs for each placed word of
//! `scripts/meetings_made.py`. Ignored by default: it needs the set, made first, and measures, it judges nothing.
//!
//! `scripts/meetings_made.py <set>`, then
//! `KITOKEY_SEARCH_SET=<set> cargo test --release --test search_speed -- --ignored --nocapture`.

use std::time::{Duration, Instant};

use kitokey_shell::{search, sessions};

#[test]
#[ignore = "a measure, on a set made by scripts/meetings_made.py"]
fn the_search_on_a_set_of_meetings_timed() {
    let set = std::env::var("KITOKEY_SEARCH_SET").expect("KITOKEY_SEARCH_SET names the set");
    let set = std::path::Path::new(&set);
    let mut listing: Vec<Duration> = (0..10)
        .map(|_| {
            let started = Instant::now();
            sessions::list(set, None);
            started.elapsed()
        })
        .collect();
    listing.sort();
    println!("SPEED the list alone: median {:.1} ms", listing[5].as_secs_f64() * 1e3);
    for word in ["devis", "budget", "zzqx"] {
        let mut took: Vec<Duration> = Vec::new();
        let mut found = (0, 0, 0);
        for _ in 0..10 {
            let started = Instant::now();
            let listed = sessions::list(set, None);
            let hits = search::found(&listed, word, &|| true).expect("never replaced");
            took.push(started.elapsed());
            found = (hits.titles.len(), hits.minutes.len(), hits.transcripts.len());
        }
        took.sort();
        println!(
            "SPEED {word}: median {:.1} ms, min {:.1} ms, max {:.1} ms; found titles {}, summaries {}, transcripts {}",
            took[5].as_secs_f64() * 1e3,
            took[0].as_secs_f64() * 1e3,
            took[9].as_secs_f64() * 1e3,
            found.0,
            found.1,
            found.2
        );
    }
}

#[test]
fn the_meetings_made_are_read_whole_by_the_shell_and_hold_their_placed_words() {
    // The set measures what the shell reads: every transcript must be one it reads whole — each segment as
    // `transcript/v1` has it, `me` on `local`, `others` on `remote` —, or the search skips lines and is timed on less
    // than an hour (2026-12-01: `them`, and tracks drawn apart from speakers, left 3 lines in 4 unread).
    let set = tempfile::tempdir().unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/meetings_made.py");
    let Ok(made) = std::process::Command::new("python3")
        .args(["-I", script])
        .arg(set.path())
        .args(["--count", "8", "--minutes", "5"])
        .output()
    else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("python3 is not there: the meetings made are not checked");
        return;
    };
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let listed = sessions::list(set.path(), None);
    assert_eq!(listed.len(), 8);
    for session in &listed {
        let written = std::fs::read_to_string(session.folder.join("transcript.jsonl")).unwrap();
        let segments = written.lines().filter(|line| line.contains(r#""type": "segment""#)).count();
        let kitokey_shell::meeting::Read::Present(read) = kitokey_shell::meeting::transcript(&session.folder) else {
            panic!("{} not read", session.folder.display());
        };
        assert!(segments > 40, "five minutes of lines: {segments}");
        assert_eq!(read.segments.len(), segments, "every line read, {}", session.folder.display());
    }
    let devis = search::found(&listed, "devis", &|| true).unwrap();
    assert_eq!(devis.transcripts.len(), 1, "« devis » in the 8th meeting's transcript: {devis:?}");
    assert_eq!(search::found(&listed, "budget", &|| true).unwrap().minutes.len(), 8);
}
