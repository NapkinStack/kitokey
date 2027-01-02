//! Each summary written, written to the folder the user chose too (D109): by `kitokey-export`, as
//! `contracts/exporting/v1` starts it — Markdown, the summary alone. And the dates a user ticks on a
//! meeting's page, as an `.ics` (D115): `ics`, its `dates` on the input.

use std::{
    io::{Read, Write},
    path::Path,
    process::Stdio,
    sync::atomic::Ordering,
    time::{Duration, Instant},
};

use crate::errors::{
    frozen::{Quiet, SHORTER},
    working::computed,
};
use crate::words::Failure;

/// What the program is given on its input: where to write, and the file's words (`exporting/v1`).
#[derive(Clone, Copy, serde::Serialize)]
pub struct Input<'a> {
    pub to: &'a Path,
    pub name: &'a str,
    pub transcript: &'a str,
    pub me: &'a str,
    pub others: &'a str,
    pub time: &'a str,
    pub speaker: &'a str,
    pub text: &'a str,
    /// The `.ics`'s events (`exporting/v1`, *The dates of an `.ics`*); absent for any other format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dates: Option<&'a [Dated]>,
}

/// One ticked date as `exporting/v1` takes it: `id` the action's place in the minutes and when they were made
/// (`a1-1795560900000`), stable for that summary, which the `.ics` makes its UID of; `what` and `who` on one line,
/// as the contract wants them.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Dated {
    pub id: String,
    pub date: String,
    pub what: String,
    pub who: Option<String>,
    pub passage: Option<String>,
}

impl Dated {
    /// The action at `place` (from one) in the minutes' actions: its words on one line, its passage as said.
    pub fn new(place: usize, date: &str, what: &str, who: Option<&str>, passage: Option<&str>) -> Self {
        let one_line = |text: &str| {
            text.split(['\n', '\r'])
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        };
        Dated {
            id: format!("a{place}"),
            date: date.to_string(),
            what: one_line(what),
            who: who.map(one_line).filter(|who| !who.is_empty()),
            passage: passage.map(str::to_string).filter(|passage| !passage.trim().is_empty()),
        }
    }
}

/// How long the program is given without a second of processor time (D268, #1884): a slow computer computes, however long
/// it takes; past this, it is stopped and the export said failed, the next summary never kept waiting behind it.
const BOUND: Duration = Duration::from_secs(60);

/// Why nothing was exported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The program no longer worked, and was ended: another folder would change nothing, trying again may.
    TooLong,
    /// For the logs: its own sentence, or its code.
    Failed(String),
}

impl Why {
    /// Whether it took too long, which another folder would not change (#1884).
    pub fn late(&self) -> bool {
        *self == Why::TooLong
    }

    /// How it is told: `otherwise`, unless it took too long.
    pub fn told(&self, otherwise: Failure) -> Failure {
        if self.late() { Failure::ExportTooLong } else { otherwise }
    }
}

impl std::fmt::Display for Why {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Why::TooLong => write!(f, "kitokey-export no longer worked for {} s", BOUND.as_secs()),
            Why::Failed(why) => f.write_str(why),
        }
    }
}

/// Writes `folder`'s summary as Markdown at `input.to`: done once the program said `written` and
/// ended well; else why, for the logs — its own sentence, or its code.
pub fn markdown(program: &Path, folder: &Path, language: &str, input: &Input) -> Result<(), Why> {
    exported(
        program,
        folder,
        &["--format", "md", "--lang", language, "--without-transcript"],
        input,
    )
}

/// A meeting's summary exported where the user chose (D121): a PDF or Markdown, the summary alone, as a send carries
/// it (PDR-0007 sends never the transcript); done or why, as `markdown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Format {
    Pdf,
    Md,
}

impl Format {
    /// The format as `exporting/v1` names it, and the file's extension.
    pub fn name(self) -> &'static str {
        match self {
            Format::Pdf => "pdf",
            Format::Md => "md",
        }
    }
}

/// Writes `folder`'s summary at `input.to` in `format` (D121).
pub fn file(program: &Path, folder: &Path, format: Format, language: &str, input: &Input) -> Result<(), Why> {
    exported(
        program,
        folder,
        &["--format", format.name(), "--lang", language, "--without-transcript"],
        input,
    )
}

/// Writes `input.dates` as an `.ics` at `input.to` (D115): done or why, as `markdown`.
pub fn ics(program: &Path, folder: &Path, language: &str, input: &Input) -> Result<(), Why> {
    // As the page sends them, each date made what the contract wants: `what` and `who` on one line.
    let dates: Option<Vec<Dated>> = input.dates.map(|dates| {
        dates
            .iter()
            .map(|d| Dated {
                id: d.id.clone(),
                ..Dated::new(0, &d.date, &d.what, d.who.as_deref(), d.passage.as_deref())
            })
            .collect()
    });
    let input = Input {
        dates: dates.as_deref(),
        ..*input
    };
    exported(program, folder, &["--format", "ics", "--lang", language], &input)
}

fn exported(program: &Path, folder: &Path, args: &[&str], input: &Input) -> Result<(), Why> {
    // Without an id, the program writes no log (`exporting/v1`).
    let (trace, making) = crate::log::making();
    let _making = making.enter();
    tracing::info!(session = %crate::transcription::named(folder), "shell.exporting");
    let watch = crate::errors::Watch::of("kitokey-export", None);
    let mut child = crate::background::command(program)
        .arg(folder)
        .args(args)
        .env("KITOKEY_TRACE", &trace)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .inspect_err(|error| watch.not_started(error))
        .map_err(|error| Why::Failed(format!("kitokey-export could not be started ({error})")))?;
    let given = serde_json::to_vec(input).map_err(|error| Why::Failed(error.to_string()))?;
    // Written, then closed: the end of its input is the end of the object.
    let sent = child.stdin.take().map(|mut stdin| stdin.write_all(&given));
    let mut quiet = Quiet::of(BOUND / SHORTER.load(Ordering::Relaxed));
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if !quiet.too_long(Instant::now(), computed(child.id())) => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                watch.frozen();
                let _ = child.kill();
                let _ = child.wait();
                unfinished(input.to, child.id());
                return Err(Why::TooLong);
            }
        }
    };
    let (mut out, mut err) = (String::new(), String::new());
    child.stdout.take().map(|mut stdout| stdout.read_to_string(&mut out));
    child.stderr.take().map(|mut stderr| stderr.read_to_string(&mut err));
    out.lines().for_each(|line| watch.says(line));
    let err = watch.read(err.as_bytes(), status);
    let last = out
        .lines()
        .last()
        .and_then(|line| serde_json::from_str::<serde_json::Value>(line).ok());
    let event = last.as_ref().and_then(|line| line.get("event")?.as_str());
    if status.success() && event == Some("written") {
        return Ok(());
    }
    if let Some(Err(error)) = sent {
        return Err(Why::Failed(format!("kitokey-export's input could not be written ({error})")));
    }
    let code = last.as_ref().and_then(|line| line.get("code")?.as_str()).unwrap_or("none");
    let said = err.trim();
    Err(Why::Failed(if said.is_empty() {
        format!("kitokey-export failed, code {code}")
    } else {
        format!("{said} (code {code})")
    }))
}

/// Removes what a `kitokey-export` ended as it wrote left beside `to`: `exporting/v1` leaves no file half written, and the
/// program, killed, cannot see to it. Its process's number is in the file's name: no other export's is touched.
fn unfinished(to: &Path, pid: u32) {
    if let Some(name) = to.file_name() {
        let _ = std::fs::remove_file(to.with_file_name(format!(".{}.{pid}.part", name.to_string_lossy())));
    }
}
