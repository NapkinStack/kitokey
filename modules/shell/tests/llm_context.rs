//! #1798: the context `kitokey-llm` is started for, from what the meeting holds. Left to itself, it takes the model's
//! whole window, and the memory that goes with it, whatever the meeting's length.

use std::path::{Path, PathBuf};

use kitokey_shell::llm::{self, context_for};

/// A meeting's folder, removed when the test ends.
struct Meeting(PathBuf);

impl Meeting {
    fn new(name: &str, said: &[&str]) -> Self {
        let folder = std::env::temp_dir().join(format!("kitokey-llm-context-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let mut lines = vec![serde_json::json!({ "type": "header", "contract": "transcript/v1", "engine": "e", "model": "m" })];
        lines.extend(said.iter().enumerate().map(|(at, text)| {
            serde_json::json!({ "type": "segment", "speaker": "me", "track": "local", "start": at, "end": at + 1, "text": text })
        }));
        lines.push(serde_json::json!({ "type": "complete" }));
        let text: String = lines.iter().map(|line| format!("{line}\n")).collect();
        std::fs::write(folder.join("transcript.jsonl"), text).unwrap();
        Self(folder)
    }

    fn holding(self, file: &str, text: &str) -> Self {
        std::fs::write(self.0.join(file), text).unwrap();
        self
    }

    fn context(&self) -> usize {
        self.context_of(llm::WHOLE_CONTEXT)
    }

    fn context_of(&self, whole: usize) -> usize {
        context_for(&self.0, whole)
    }
}

impl Drop for Meeting {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Room for the answer, which `kitokey-summary` bounds at 4096 tokens for an engine of this computer.
const ANSWER: usize = 4096;

#[test]
fn a_short_meeting_is_given_a_small_context_and_a_long_one_the_models_whole() {
    assert_eq!(Meeting::new("short", &["Oui."; 20]).context(), 12_288);
    assert_eq!(
        Meeting::new("long", &["x".repeat(200).as_str(); 2000]).context(),
        llm::WHOLE_CONTEXT
    );
    assert_eq!(llm::WHOLE_CONTEXT, 40_960);
    // D241: a model's own context bounds it, and a short meeting takes no more for a larger one.
    assert_eq!(
        Meeting::new("bounded", &["x".repeat(200).as_str(); 2000]).context_of(32_768),
        32_768
    );
    assert_eq!(Meeting::new("larger", &["Oui."; 20]).context_of(262_144), 12_288);
}

/// The request's own rules in tokens: 921 measured with the general sections (2026-12-22), the rest for a person's format.
const RULES: usize = 1_100;

/// Qwen3's own count of a line as the request writes it, « [12:34] me: … », its vocabulary read from
/// Qwen3-4B's own file (2026-12-22). A digit is a token of its own, and so is the sign before it.
///
/// Held at every length the model's whole context holds: what is given and what is needed only grow with the lines, so
/// a context too small anywhere is too small at the first line that needs more than it, the one asked here for each step.
#[test]
fn what_a_meeting_says_always_fits_beside_the_answer() {
    let digits = "123456789012345678901234567890123456789012345678901234567890";
    let spaced = ["7"; 40].join(" ");
    let commas = ["7"; 30].join(",");
    for (name, said, a_line) in [
        ("word", "Oui.", 12),
        ("run", digits, 71),
        ("spaced", spaced.as_str(), 90),
        ("commas", commas.as_str(), 70),
        ("iban", "FR76 3000 4028 3798 7654 3210", 38),
    ] {
        for step in (4_096..llm::WHOLE_CONTEXT).step_by(4_096) {
            let lines = step.saturating_sub(RULES + ANSWER) / a_line + 1;
            let needed = RULES + lines * a_line + ANSWER;
            let context = Meeting::new(name, &vec![said; lines]).context();
            assert!(
                context >= needed,
                "{name}, {lines} lines: {context} for {needed}, the answer's {ANSWER} among them"
            );
        }
    }
}

#[test]
fn the_context_a_person_wrote_and_the_names_they_gave_are_counted() {
    let said = ["Oui."; 200];
    let bare = Meeting::new("bare", &said).context();
    let written = Meeting::new("written", &said).holding("context.txt", &"Le budget de la ville. ".repeat(600));
    assert!(written.context() >= bare + 6_000, "{} from {bare}", written.context());
    for side in ["me", "others"] {
        let named = Meeting::new(side, &said).holding("speakers.json", &format!(r#"{{"{side}":"{}"}}"#, "N".repeat(60)));
        assert!(named.context() >= bare + 4_096, "{side}: {} from {bare}", named.context());
    }
}

/// #1205: `kitokey-summary` writes a voice's name on its lines, before the side's.
#[test]
fn the_name_given_to_a_voice_alone_is_counted() {
    let said = ["Oui."; 200];
    let bare = Meeting::new("no-voice", &said).context();
    let voices = |name: &str, voices: &str| {
        Meeting::new(name, &said)
            .holding("speakers.json", &format!(r#"{{"voices":{voices}}}"#))
            .context()
    };
    let named = voices("voice", &format!(r#"{{"remote/1":"Zoé","remote/2":"{}"}}"#, "N".repeat(60)));
    assert!(named >= bare + 4_096, "{named} from {bare}");
    assert_eq!(voices("none-named", "{}"), bare);
}

#[test]
fn a_meeting_that_cannot_be_read_asks_for_the_least() {
    // kitokey-summary refuses it: nothing is written, and no memory is taken for it.
    assert_eq!(context_for(Path::new("/nowhere"), llm::WHOLE_CONTEXT), 8_192);
}
