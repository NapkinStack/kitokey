//! How long the search takes on a set of meetings (D127, criterion 2): what `searched` does for one word typed —
//! the list read, then every summary and transcript sought —, the median of ten runs for each placed word of
//! `scripts/meetings_made.py`, through the shell's memory of what it read (`search::Corpus`) once it has read them all
//! once: within D105's 100 ms for an interaction (RAIL's response), measured in release. Ignored by default: it needs
//! the set, made first, and a release build.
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
    // The process's resident memory, in MB, from /proc (Linux): what keeping the passages costs.
    let resident = || {
        let pages: u64 = std::fs::read_to_string("/proc/self/statm")
            .ok()
            .and_then(|statm| statm.split(' ').nth(1)?.parse().ok())
            .unwrap_or(0);
        pages as f64 * 4096.0 / 1e6
    };
    let before = resident();
    let corpus = search::Corpus::default();
    let first = Instant::now();
    corpus.found(&sessions::list(set, None), "zzqx", &|| true);
    println!(
        "SPEED the first search, every file read: {:.1} ms; resident memory {before:.0} MB before, {:.0} MB after",
        first.elapsed().as_secs_f64() * 1e3,
        resident()
    );
    let mut medians = Vec::new();
    for word in ["devis", "budget", "zzqx"] {
        let mut took: Vec<Duration> = Vec::new();
        let mut found = (0, 0, 0);
        for _ in 0..10 {
            let started = Instant::now();
            let listed = sessions::list(set, None);
            let hits = corpus.found(&listed, word, &|| true).expect("never replaced");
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
        medians.push(took[5]);
    }
    let most = medians.iter().max().unwrap();
    assert!(*most <= Duration::from_millis(100), "a search over D105's 100 ms: {most:?}");
}
