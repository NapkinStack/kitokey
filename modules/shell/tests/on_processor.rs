//! D204: a Whisper that ends on the graphics card before it wrote its first segment is started
//! once more on the processor (`--processor`, D203), as `kitokey-llm` is (D184). Tried with a
//! program played here: a script given the same arguments as `kitokey-transcription`, which
//! notes each start and says where it runs as whisper.cpp does (`ran_on`).
#![cfg(unix)]

use std::{
    fs,
    io::Write,
    os::unix::fs::PermissionsExt,
    path::PathBuf,
    sync::{Mutex, MutexGuard, mpsc::Receiver},
    time::Duration,
};

use kitokey_shell::transcription::{Hearer, Made, Transcription};

/// The log, kept for the tests to read.
#[derive(Clone, Default)]
struct Kept(std::sync::Arc<Mutex<Vec<u8>>>);

impl Write for Kept {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn kept_log() -> &'static Kept {
    static KEPT: std::sync::OnceLock<Kept> = std::sync::OnceLock::new();
    KEPT.get_or_init(|| {
        let kept = Kept::default();
        let writer = kept.clone();
        let _ = tracing_subscriber::fmt()
            .json()
            .flatten_event(true)
            .with_writer(move || writer.clone())
            .try_init();
        kept
    })
}

/// The log's lines with this message, for this session's folder.
fn logged(message: &str, session: &str) -> Vec<serde_json::Value> {
    let text = String::from_utf8(kept_log().0.lock().unwrap().clone()).unwrap();
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["message"] == message && line["session"] == session)
        .collect()
}

/// A test at a time, for its whole run: a start made again while another test's script is still
/// open for writing could not be run (ETXTBSY).
fn one_at_a_time() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

struct Run {
    folder: tempfile::TempDir,
    transcription: Transcription,
    made: Receiver<Made>,
}

impl Run {
    /// The session's folder `name`, its transcript `already` there if given, heard by `script`.
    fn new(name: &str, already: Option<&str>, script: &str) -> Run {
        kept_log();
        let folder = tempfile::tempdir().unwrap();
        let session = folder.path().join(name);
        fs::create_dir(&session).unwrap();
        if let Some(already) = already {
            fs::write(session.join("transcript.jsonl"), already).unwrap();
        }
        let path = folder.path().join("kitokey-transcription");
        // Each start noted, its arguments on one line, before anything else is done.
        let noted = format!("#!/bin/sh\necho \"$*\" >> \"$(dirname \"$1\")/starts\"\n{script}\n");
        fs::write(&path, noted).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        let hearer = Hearer::Model(PathBuf::from("/models/ggml.bin"));
        let (transcription, made) = Transcription::start_with(&path, &session, &hearer, None, Some("fr")).unwrap();
        Run {
            folder,
            transcription,
            made,
        }
    }

    fn end(&self) -> Made {
        self.made.recv_timeout(Duration::from_secs(10)).expect("the transcript never ended")
    }

    /// Each start's arguments, after the session's folder.
    fn starts(&self) -> Vec<String> {
        fs::read_to_string(self.folder.path().join("starts"))
            .unwrap_or_default()
            .lines()
            .map(|line| line.split_once(' ').map(|(_, rest)| rest.to_string()).unwrap_or_default())
            .collect()
    }

    fn session(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }
}

/// Says it runs on `place`, as the program does once whisper.cpp said it (D203).
fn on(place: &str) -> String {
    format!("echo '{{\"event\":\"hearing\"}}'\necho '{{\"event\":\"ran_on\",\"place\":\"{place}\"}}'")
}

const WHOLE: &str = r#"printf '%s\n' '{"type":"header"}' '{"type":"segment","text":"Bonjour."}' '{"type":"complete"}' > "$1/transcript.jsonl"
echo '{"event":"written"}'"#;

const CARD_LOST: &str = "echo 'kitokey-transcription: the graphics device was lost' >&2\nexit 1";

const CARD: &str = "--model /models/ggml.bin --language fr";
const PROCESSOR: &str = "--model /models/ggml.bin --language fr --processor";

#[test]
fn a_whisper_that_ends_on_the_graphics_card_before_its_first_segment_is_started_once_more_on_the_processor() {
    let _one = one_at_a_time();
    let script = format!(
        "case \" $* \" in *' --processor '*) {}\n{WHOLE};; *) {}\n{CARD_LOST};; esac",
        on("processor"),
        on("Vulkan0")
    );
    let run = Run::new("card-lost", None, &script);
    assert_eq!(run.end(), Made::Written(run.session("card-lost")));
    assert_eq!(run.starts(), [CARD, PROCESSOR], "the second start is the first's, on the processor");
    assert_eq!(
        logged("shell.transcript_on_processor", "card-lost").len(),
        1,
        "its fallback to the processor logged once"
    );
}

#[test]
fn a_second_start_that_ends_as_well_is_said_once_and_no_third_is_made() {
    let _one = one_at_a_time();
    let script = format!(
        "case \" $* \" in *' --processor '*) {}\necho 'kitokey-transcription: out of memory' >&2\nexit 1;; *) {}\n{CARD_LOST};; esac",
        on("processor"),
        on("Vulkan0")
    );
    let run = Run::new("twice", None, &script);
    assert_eq!(run.end(), Made::Failed("kitokey-transcription: out of memory".into(), None));
    assert_eq!(run.starts(), [CARD, PROCESSOR]);
    assert!(run.made.recv_timeout(Duration::from_millis(500)).is_err(), "said once");
}

#[test]
fn a_whisper_that_ends_after_it_wrote_a_segment_is_not_started_again() {
    let _one = one_at_a_time();
    let script = format!(
        "{}\nprintf '%s\\n' '{{\"type\":\"header\"}}' '{{\"type\":\"segment\",\"text\":\"Bonjour.\"}}' > \"$1/transcript.jsonl\"\n{CARD_LOST}",
        on("Vulkan0")
    );
    let run = Run::new("after-a-segment", None, &script);
    assert_eq!(
        run.end(),
        Made::Failed("kitokey-transcription: the graphics device was lost".into(), None)
    );
    assert_eq!(run.starts(), [CARD], "taken up as today, at the next run (D93)");
}

#[test]
fn a_whisper_taken_up_that_ends_after_a_new_segment_is_not_started_again() {
    let _one = one_at_a_time();
    // A transcript that an earlier run began: only the segments of this run count.
    let already = "{\"type\":\"header\"}\n{\"type\":\"segment\",\"text\":\"Avant.\"}\n";
    let script = format!(
        "{}\necho '{{\"type\":\"segment\",\"text\":\"Après.\"}}' >> \"$1/transcript.jsonl\"\n{CARD_LOST}",
        on("Vulkan0")
    );
    let run = Run::new("taken-up", Some(already), &script);
    assert!(matches!(run.end(), Made::Failed(..)));
    assert_eq!(run.starts(), [CARD]);
}

#[test]
fn a_segment_written_as_soon_as_whisper_starts_is_this_runs_never_an_earlier_ones() {
    let _one = one_at_a_time();
    // #1852: a transcript long enough that counting its segments outlasts the program's start. Counted
    // once the program runs, the count takes in the segment that this run adds at the end.
    let already = "{\"type\":\"header\"}\n".to_string() + &"{\"type\":\"segment\",\"text\":\"Avant.\"}\n".repeat(100_000);
    let script = format!(
        "echo '{{\"type\":\"segment\",\"text\":\"Après.\"}}' >> \"$1/transcript.jsonl\"\n{}\n{CARD_LOST}",
        on("Vulkan0")
    );
    let run = Run::new("long-taken-up", Some(&already), &script);
    assert!(matches!(run.end(), Made::Failed(..)));
    assert_eq!(run.starts(), [CARD], "taken up as today, at the next run (D93)");
}

#[test]
fn a_whisper_taken_up_that_ends_on_the_graphics_card_before_a_new_segment_is_started_once_more_on_the_processor() {
    let _one = one_at_a_time();
    // An earlier run's segments are no segment of this run: the card failed it before its own first.
    let already = "{\"type\":\"header\"}\n{\"type\":\"segment\",\"text\":\"Avant.\"}\n";
    let script = format!(
        "case \" $* \" in *' --processor '*) {}\nprintf '%s\\n' '{{\"type\":\"segment\",\"text\":\"Après.\"}}' '{{\"type\":\"complete\"}}' >> \"$1/transcript.jsonl\"\necho '{{\"event\":\"written\"}}';; *) {}\n{CARD_LOST};; esac",
        on("processor"),
        on("Vulkan0")
    );
    let run = Run::new("taken-up-card-lost", Some(already), &script);
    assert_eq!(run.end(), Made::Written(run.session("taken-up-card-lost")));
    assert_eq!(run.starts(), [CARD, PROCESSOR]);
}

#[test]
fn a_whisper_that_ran_on_the_processor_already_is_not_started_again() {
    let _one = one_at_a_time();
    let run = Run::new("processor", None, &format!("{}\n{CARD_LOST}", on("processor")));
    assert!(matches!(run.end(), Made::Failed(..)));
    assert_eq!(run.starts(), [CARD]);
}

#[test]
fn a_whisper_that_never_said_where_it_runs_is_not_started_again() {
    let _one = one_at_a_time();
    // The model refused before whisper.cpp started: no device was taken, none failed it.
    let run = Run::new("unsaid", None, CARD_LOST);
    assert!(matches!(run.end(), Made::Failed(..)));
    assert_eq!(run.starts(), [CARD]);
}

#[test]
fn a_whisper_stopped_by_kitokey_on_the_graphics_card_is_not_started_again() {
    let _one = one_at_a_time();
    for (name, stop) in [
        ("ended", Transcription::end as fn(&Transcription)),
        ("cancelled", Transcription::cancel),
    ] {
        let run = Run::new(name, None, &format!("{}\nsleep 30", on("Vulkan0")));
        let started = std::time::Instant::now();
        while run.starts().is_empty() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
        // Its place said before it is stopped.
        std::thread::sleep(Duration::from_millis(300));
        stop(&run.transcription);
        assert!(matches!(run.end(), Made::Failed(..)), "{name}");
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(
            run.starts(),
            [CARD],
            "{name}: the user's stop, or Kitokey quitting, is no card that failed"
        );
    }
}

#[test]
fn a_second_start_still_on_the_graphics_card_makes_no_third() {
    let _one = one_at_a_time();
    // A program that took a device though told `--processor`: two starts at most, whatever it says.
    let run = Run::new("still-on-the-card", None, &format!("{}\n{CARD_LOST}", on("Vulkan0")));
    assert!(matches!(run.end(), Made::Failed(..)));
    assert!(run.made.recv_timeout(Duration::from_millis(500)).is_err(), "said once");
    assert_eq!(run.starts(), [CARD, PROCESSOR]);
}
