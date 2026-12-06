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

#[test]
fn the_meetings_made_hold_a_real_meetings_files_valid_against_session_audio_v2() {
    // A measure proves something of the product only on what the product reads: each folder is a stopped meeting as
    // capture leaves it — `session.json` and each line of `clock.jsonl` valid against the contract's own schemas,
    // each track it names with its file, a WAV whose header says what was recorded —, and every file in LF, whatever
    // the platform writes by default (#1421, 2026-12-05: `tracks: {}` failed the schema; a CRLF went unseen).
    let set = tempfile::tempdir().unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/meetings_made.py");
    let Ok(made) = std::process::Command::new("python3")
        .args(["-I", script])
        .arg(set.path())
        .args(["--count", "2", "--minutes", "1"])
        .output()
    else {
        assert!(std::env::var_os("CI").is_none(), "python3 is not there on this CI runner");
        eprintln!("python3 is not there: the meetings made are not checked");
        return;
    };
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let schema = |name: &str| {
        let path = format!("{}/../../contracts/session-audio/v2/{name}", env!("CARGO_MANIFEST_DIR"));
        let read: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        jsonschema::validator_for(&read).unwrap()
    };
    let (session_schema, clock_schema) = (schema("session.schema.json"), schema("clock.schema.json"));
    let listed = sessions::list(set.path(), None);
    assert_eq!(listed.len(), 2);
    for session in &listed {
        let folder = &session.folder;
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|end| end != "wav") {
                let bytes = std::fs::read(&path).unwrap();
                assert!(!bytes.contains(&b'\r'), "{} in LF", path.display());
            }
        }
        let written: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(folder.join("session.json")).unwrap()).unwrap();
        let invalid: Vec<String> = session_schema.iter_errors(&written).map(|error| error.to_string()).collect();
        assert!(invalid.is_empty(), "{}: {invalid:?} in {written}", folder.display());
        let tracks = written["tracks"].as_object().unwrap();
        assert_eq!(tracks.len(), 2, "a call: the microphone and what the machine played, {written}");
        for track in tracks.keys() {
            let wav = std::fs::read(folder.join(format!("{track}.wav"))).unwrap_or_default();
            assert!(
                wav.len() > 44 && &wav[..4] == b"RIFF" && &wav[8..16] == b"WAVEfmt ",
                "{track}.wav, {}",
                folder.display()
            );
            let (rate, block) = (
                u32::from_le_bytes(wav[24..28].try_into().unwrap()),
                u16::from_le_bytes(wav[32..34].try_into().unwrap()),
            );
            let bits = u16::from_le_bytes(wav[34..36].try_into().unwrap());
            let data = u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize;
            assert_eq!(
                (bits, &wav[36..40], wav.len()),
                (24, &b"data"[..], 44 + data),
                "{track}.wav's header"
            );
            let seconds = data as f64 / (f64::from(rate) * f64::from(block));
            assert!(
                (seconds - session.seconds.unwrap()).abs() < 1.0,
                "{track}.wav holds the meeting: {seconds} s"
            );
        }
        let clock = std::fs::read_to_string(folder.join("clock.jsonl")).unwrap();
        let points: Vec<serde_json::Value> = clock.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        assert!(points.len() >= 12, "a point every ten seconds of each track: {}", points.len());
        for point in &points {
            assert!(clock_schema.is_valid(point), "{point}");
            assert!(tracks.contains_key(point["track"].as_str().unwrap()), "{point}");
        }
    }
}
