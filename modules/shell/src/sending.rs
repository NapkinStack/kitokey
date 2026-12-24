//! A meeting's summary sent to a destination the user set up (D110, PDR-0007), on their gesture each time:
//! what kitokey-send said (`contracts/posting/v1`), and the record of each send — to which destination, when,
//! and what came of it: a page drawn again says it still, « perhaps arrived » first, so that nobody sends twice.
//!
//! The record is the shell's own data, one file beside its settings, each meeting by its folder's name: a
//! meeting renamed keeps its folder (`title.txt`, `session-audio`), so it keeps its sends; no file is added to
//! the session's folder, whose files `session-audio` lists. The record says no address, ever: a destination by
//! its name, as Settings show it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::destinations::Destination;

/// The codes `posting/v1` lists: a code it does not list is read as none (« a later code is added here »).
pub const CODES: [&str; 11] = [
    "address.refused",
    "meeting.unreadable",
    "meeting.confidential",
    "meeting.no_summary",
    "summary.too_large",
    "network.unreachable",
    "destination.silent",
    "destination.gone",
    "destination.busy",
    "destination.refused",
    "destination.failed",
];

/// What kitokey-send said of one send.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "lowercase")]
pub enum Outcome {
    /// The destination answered `2xx`.
    Sent,
    /// It did not: the code a person acts on, when the program named one `posting/v1` lists, and the seconds
    /// to wait when the destination said them (`destination.busy`).
    Failed { code: Option<String>, retry_after: Option<u64> },
}

impl Outcome {
    /// A meeting said confidential, refused before kitokey-send is started, as it would refuse it.
    pub fn confidential() -> Self {
        Outcome::Failed {
            code: Some("meeting.confidential".to_string()),
            retry_after: None,
        }
    }
}

/// Reads kitokey-send's output: its last line is the one that says (`sent`, or `failed` with its code). No
/// line, a line that is not JSON, or an event `posting/v1` does not name: failed, no code.
pub fn read(output: &str) -> Outcome {
    let last = output.lines().rev().find(|line| !line.trim().is_empty());
    let Some(line) = last.and_then(|line| serde_json::from_str::<serde_json::Value>(line).ok()) else {
        return Outcome::Failed {
            code: None,
            retry_after: None,
        };
    };
    match line["event"].as_str() {
        Some("sent") => Outcome::Sent,
        Some("failed") => {
            let code = line["code"].as_str().filter(|code| CODES.contains(code)).map(str::to_string);
            let retry_after = line["retry_after"].as_u64().filter(|_| code.as_deref() == Some("destination.busy"));
            Outcome::Failed { code, retry_after }
        }
        _ => Outcome::Failed {
            code: None,
            retry_after: None,
        },
    }
}

/// One send: to which destination, by its name, when, as RFC 3339, and what kitokey-send said of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sent {
    pub destination: String,
    /// The destination's own `set_up`; none, recorded before it was kept (#1161).
    #[serde(default)]
    pub set_up: Option<String>,
    pub at: String,
    #[serde(flatten)]
    pub outcome: Outcome,
}

/// Every meeting's sends, by its folder's name.
pub type Record = BTreeMap<String, Vec<Sent>>;

/// The record as the file holds it; none yet, or one that cannot be read, is empty: a record lost loses the
/// list and the first-send notice, never a meeting.
pub fn record(file: &Path) -> Record {
    fs::read_to_string(file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Adds a send to the record and writes it whole, beside then in place, as the shell writes its files.
pub fn keep(file: &Path, meeting: &str, sent: Sent) -> io::Result<()> {
    let mut all = record(file);
    all.entry(meeting.to_string()).or_default().push(sent);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    let beside = file.with_extension("json.part");
    fs::write(&beside, serde_json::to_string_pretty(&all).map_err(io::Error::other)?)?;
    fs::rename(&beside, file)
}

/// A meeting's sends that arrived, in the order they were made.
pub fn of<'a>(record: &'a Record, meeting: &str) -> Vec<&'a Sent> {
    record
        .get(meeting)
        .into_iter()
        .flatten()
        .filter(|sent| sent.outcome == Outcome::Sent)
        .collect()
}

/// A meeting's last send to each destination, whatever came of it, in the order they were made: what the page
/// says of each, as long as it is not sent there again.
pub fn last<'a>(record: &'a Record, meeting: &str) -> Vec<&'a Sent> {
    let all = record.get(meeting).map(Vec::as_slice).unwrap_or_default();
    all.iter()
        .enumerate()
        .filter(|(n, sent)| !all[n + 1..].iter().any(|later| later.destination == sent.destination))
        .map(|(_, sent)| sent)
        .collect()
}

/// Whether a destination was ever sent to, from any meeting: before its first, the page says what leaves and
/// where (PDR-0007 §3). A failed send is not one, nor one to another set up before under its name (#1161): what was
/// agreed to is an address, never a name.
pub fn ever(record: &Record, destination: &Destination) -> bool {
    record.values().flatten().any(|sent| {
        sent.destination == destination.name && sent.set_up.as_ref() == Some(&destination.set_up) && sent.outcome == Outcome::Sent
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sent_is_its_last_line() {
        assert_eq!(read("{\"event\":\"sent\"}\n"), Outcome::Sent);
    }

    #[test]
    fn each_code_posting_lists_is_kept_and_an_unknown_one_is_none() {
        for code in CODES {
            let line = format!("{{\"event\":\"failed\",\"code\":\"{code}\"}}");
            assert_eq!(
                read(&line),
                Outcome::Failed {
                    code: Some(code.into()),
                    retry_after: None
                },
                "{code}"
            );
        }
        assert_eq!(
            read("{\"event\":\"failed\",\"code\":\"later.code\"}"),
            Outcome::Failed {
                code: None,
                retry_after: None
            }
        );
    }

    #[test]
    fn an_event_it_does_not_know_before_the_last_line_is_passed_over() {
        let said = "{\"event\":\"progress\"}\n{\"event\":\"failed\",\"code\":\"destination.gone\"}\n";
        assert_eq!(
            read(said),
            Outcome::Failed {
                code: Some("destination.gone".into()),
                retry_after: None
            }
        );
        assert_eq!(read("{\"event\":\"progress\"}\n{\"event\":\"sent\"}\n"), Outcome::Sent);
    }

    #[test]
    fn busy_says_when_to_send_again_and_no_other_code_does() {
        let busy = read("{\"event\":\"failed\",\"code\":\"destination.busy\",\"retry_after\":30}");
        assert_eq!(
            busy,
            Outcome::Failed {
                code: Some("destination.busy".into()),
                retry_after: Some(30)
            }
        );
        let gone = read("{\"event\":\"failed\",\"code\":\"destination.gone\",\"retry_after\":30}");
        assert_eq!(
            gone,
            Outcome::Failed {
                code: Some("destination.gone".into()),
                retry_after: None
            }
        );
    }

    #[test]
    fn no_line_or_not_json_or_another_event_is_a_failure_without_a_code() {
        for said in ["", "\n\n", "not json", "{\"event\":\"checked\"}"] {
            assert_eq!(
                read(said),
                Outcome::Failed {
                    code: None,
                    retry_after: None
                },
                "{said:?}"
            );
        }
    }

    fn send(destination: &str, at: &str, outcome: Outcome) -> Sent {
        Sent {
            destination: destination.into(),
            set_up: Some("2026-11-20T08:00:00.000+01:00".into()),
            at: at.into(),
            outcome,
        }
    }

    fn destination(name: &str, set_up: &str) -> Destination {
        Destination {
            name: name.into(),
            kind: crate::destinations::Kind::Slack,
            shown: "hooks.example/…7f3a".into(),
            set_up: set_up.into(),
        }
    }

    /// The destination `send` sends to, as it is still set up.
    fn kept(name: &str) -> Destination {
        destination(name, "2026-11-20T08:00:00.000+01:00")
    }

    fn silent() -> Outcome {
        Outcome::Failed {
            code: Some("destination.silent".into()),
            retry_after: None,
        }
    }

    #[test]
    fn a_send_is_kept_per_meeting_and_a_destination_known_once_sent_to() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("state").join("sends.json");
        assert!(record(&file).is_empty());
        keep(
            &file,
            "2026-11-20_09-00",
            send("#équipe", "2026-11-23T15:00:00+01:00", Outcome::Sent),
        )
        .unwrap();
        keep(
            &file,
            "2026-11-20_09-00",
            send("#équipe", "2026-11-23T15:05:00+01:00", Outcome::Sent),
        )
        .unwrap();
        let all = record(&file);
        assert_eq!(of(&all, "2026-11-20_09-00").len(), 2);
        assert!(of(&all, "2026-11-21_09-00").is_empty());
        assert!(ever(&all, &kept("#équipe")));
        assert!(!ever(&all, &kept("#clients")));
        assert!(!file.with_extension("json.part").exists());
    }

    #[test]
    fn a_destination_set_up_again_under_its_name_was_never_sent_to() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sends.json");
        keep(&file, "m", send("#équipe", "2026-11-23T15:00:00+01:00", Outcome::Sent)).unwrap();
        let again = destination("#équipe", "2026-11-24T09:00:00.000+01:00");
        assert!(!ever(&record(&file), &again), "agreed to for another address (#1161)");
        // Sent to, it is known in its turn; the meeting's page still lists both.
        let sent = Sent {
            set_up: Some(again.set_up.clone()),
            ..send("#équipe", "2026-11-24T09:05:00+01:00", Outcome::Sent)
        };
        keep(&file, "m", sent).unwrap();
        assert!(ever(&record(&file), &again));
        assert_eq!(of(&record(&file), "m").len(), 2);
    }

    #[test]
    fn a_send_recorded_before_set_up_was_kept_is_listed_and_the_notice_said_once_more() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sends.json");
        let before = r##"{"m":[{"destination":"#équipe","at":"2026-11-23T15:00:00+01:00","outcome":"sent"}]}"##;
        fs::write(&file, before).unwrap();
        let old = destination("#équipe", "");
        assert_eq!(of(&record(&file), "m").len(), 1);
        assert!(!ever(&record(&file), &old), "whose address that name had then is not known");
        let sent = Sent {
            set_up: Some(old.set_up.clone()),
            ..send("#équipe", "2026-11-24T09:05:00+01:00", Outcome::Sent)
        };
        keep(&file, "m", sent).unwrap();
        assert!(ever(&record(&file), &old));
        assert!(!ever(&record(&file), &destination("#équipe", "2026-11-25T09:00:00.000+01:00")));
    }

    #[test]
    fn a_failed_send_is_kept_with_its_outcome_listed_nowhere_and_never_a_first_send() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sends.json");
        let busy = Outcome::Failed {
            code: Some("destination.busy".into()),
            retry_after: Some(30),
        };
        keep(&file, "m", send("#clients", "2026-11-23T15:00:00+01:00", busy.clone())).unwrap();
        let all = record(&file);
        assert!(of(&all, "m").is_empty());
        assert!(!ever(&all, &kept("#clients")));
        assert_eq!(last(&all, "m"), vec![&send("#clients", "2026-11-23T15:00:00+01:00", busy)]);
    }

    #[test]
    fn the_last_send_to_each_destination_is_said_in_their_order() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sends.json");
        keep(&file, "m", send("#équipe", "2026-11-23T15:00:00+01:00", silent())).unwrap();
        keep(&file, "m", send("#clients", "2026-11-23T15:01:00+01:00", Outcome::Sent)).unwrap();
        keep(&file, "m", send("#équipe", "2026-11-23T15:02:00+01:00", Outcome::Sent)).unwrap();
        keep(&file, "other", send("#autre", "2026-11-23T15:03:00+01:00", silent())).unwrap();
        let all = record(&file);
        assert_eq!(
            last(&all, "m"),
            vec![
                &send("#clients", "2026-11-23T15:01:00+01:00", Outcome::Sent),
                &send("#équipe", "2026-11-23T15:02:00+01:00", Outcome::Sent)
            ]
        );
        assert_eq!(last(&all, "other"), vec![&send("#autre", "2026-11-23T15:03:00+01:00", silent())]);
        assert!(last(&all, "none").is_empty());
    }

    #[test]
    fn an_unreadable_record_is_empty_and_never_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sends.json");
        fs::write(&file, "not json").unwrap();
        assert!(record(&file).is_empty());
    }
}
