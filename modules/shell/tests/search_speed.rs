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
