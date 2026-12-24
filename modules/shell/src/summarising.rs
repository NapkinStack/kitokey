//! Minutes, made: `kitokey-summary` is started on a session's folder with a provider, a model and,
//! when one is kept, its key — and what it says is read as `contracts/summarising/v1` describes
//! it: where the request goes before it leaves, then whether the minutes are written. The
//! shell reads none of the minutes here; the program writes `minutes.md` (`minutes/v1`).

use std::{
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::Duration,
};
use tracing::{error, info};

use crate::errors::Watch;

/// What a making says, in its order.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Before anything leaves the machine: who receives the request, as the minutes name it.
    Sending { host: String, model: String, characters: u64 },
    /// The end, once.
    Ended(Made),
}

/// How a making ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Made {
    /// Written whole, in this session's folder.
    Written(PathBuf),
    /// Not written: the program's own sentence, or why there is none — and its cause, when the
    /// program named one this version knows.
    Failed(String, Option<Cause>),
}

/// Why minutes were not made, as `summarising/v1` codes it: each calls for its own gesture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Unreachable,
    TooSlow,
    RefusedKey,
    NoCredit,
    UnknownModel,
    TooMany,
    Down,
    NoTimes,
    /// The voices step's own three (D240): no voice told, a sound too long, a request refused without a known cause.
    NoVoices,
    TooLong,
    RefusedRequest,
    Redirected,
    ProviderFailed,
    CutShort,
    NotMinutes,
    TranscriptUnusable,
    NoSpeech,
    Settings,
    Unwritable,
}

impl Cause {
    /// The cause a code names; a code this version does not know names none (summarising/v1).
    pub fn of(code: &str) -> Option<Self> {
        Some(match code {
            "provider.unreachable" => Cause::Unreachable,
            "provider.too_slow" => Cause::TooSlow,
            "provider.redirected" => Cause::Redirected,
            "answer.cut_short" => Cause::CutShort,
            "provider.refused_key" => Cause::RefusedKey,
            "provider.no_credit" => Cause::NoCredit,
            "provider.unknown_model" => Cause::UnknownModel,
            "provider.too_many" => Cause::TooMany,
            "provider.down" => Cause::Down,
            "provider.no_times" => Cause::NoTimes,
            "provider.no_voices" => Cause::NoVoices,
            "provider.too_long" => Cause::TooLong,
            "provider.refused_request" => Cause::RefusedRequest,
            "provider.failed" => Cause::ProviderFailed,
            "answer.not_minutes" => Cause::NotMinutes,
            "transcript.unusable" => Cause::TranscriptUnusable,
            "transcript.no_speech" => Cause::NoSpeech,
            "settings.invalid" => Cause::Settings,
            "minutes.unwritable" => Cause::Unwritable,
            _ => return None,
        })
    }
}

/// Minutes in the making. Ended, the program is stopped; the minutes that were there stay.
pub struct Summarising {
    watch: Watch,
    program: Arc<Mutex<Child>>,
}

/// `making` held where whoever ends it looks for it, then ended if `unwanted`. In that order: its meeting said
/// confidential before the reading, the reading says so; after it, `confidential_set` finds the making and ends it. No
/// lock is kept while `unwanted` reads.
pub fn hold(held: &Mutex<Option<Summarising>>, making: Summarising, unwanted: impl FnOnce() -> bool) {
    *held.lock().unwrap() = Some(making);
    if unwanted()
        && let Some(making) = held.lock().unwrap().as_ref()
    {
        making.end();
    }
}

impl Summarising {
    /// Starts `kitokey-summary` on a session's folder. The key goes to its environment only — a
    /// key in Kitokey's own environment never does.
    pub fn start(program: &Path, folder: &Path, provider: &str, model: &str, key: Option<&str>) -> io::Result<(Self, Receiver<Event>)> {
        Self::start_as(program, folder, provider, model, key, &[])
    }

    /// The same, in the format chosen (D130): what `formats::argument` gives, after the model.
    pub fn start_as(
        program: &Path,
        folder: &Path,
        provider: &str,
        model: &str,
        key: Option<&str>,
        shape: &[String],
    ) -> io::Result<(Self, Receiver<Event>)> {
        let (trace, making) = crate::log::making();
        let _making = making.enter();
        let mut command = crate::background::command(program);
        command
            .arg(folder)
            .args(["--provider", provider, "--model", model])
            .args(shape)
            .env("KITOKEY_TRACE", &trace);
        let host = crate::providers::host(provider).unwrap_or_default();
        info!(session = %crate::transcription::named(folder), host, model, key = key.is_some(), "shell.minutes");
        command.env_remove("KITOKEY_PROVIDER_KEY");
        if let Some(key) = key {
            command.env("KITOKEY_PROVIDER_KEY", key);
        }
        // A group of its own, as the transcript's: cancelled, whatever it started ends with it (D92).
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let watch = Watch::asking("kitokey-summary", model, provider);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .inspect_err(|error| watch.not_started(error))
            .inspect_err(|error| error!(detail = %error, "shell.minutes_failed"))?;
        let (Some(output), Some(errors)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(io::Error::other("the program that writes the minutes could not be listened to"));
        };
        // Any other service is bounded by the program itself, but for a person's own engine, which nothing bounds.
        if watch.asks_kitokey() {
            watch.works_within(crate::errors::frozen::WORKS, child.id(), crate::llm::computed);
        }
        let program = Arc::new(Mutex::new(child));
        let (tell, events) = mpsc::channel();
        // Its output, read to its end: `sending` passed on as it comes; the rest is said at the end.
        let (said, (read, all_read)) = (tell.clone(), mpsc::channel());
        let says = watch.clone();
        let written = Arc::new(AtomicBool::new(false));
        let heard_written = Arc::clone(&written);
        let cause = Arc::new(Mutex::new(None));
        let heard_cause = Arc::clone(&cause);
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                says.spoke();
                if let Some(sending) = sending(&line) {
                    let _ = said.send(sending);
                } else if event(&line).as_deref() == Some("written") {
                    heard_written.store(true, Ordering::SeqCst);
                } else if let Some(code) = failed(&line) {
                    says.says(&line);
                    *heard_cause.lock().unwrap() = Cause::of(&code);
                }
            }
            let _ = read.send(());
        });
        let last = Arc::new(Mutex::new(String::new()));
        let (kept, (errors_read, errors_all)) = (Arc::clone(&last), mpsc::channel());
        let (heard, watched) = (watch.clone(), watch.clone());
        thread::spawn(move || {
            crate::transcription::last_line(errors, &kept, &heard);
            let _ = errors_read.send(());
        });
        let (waited, folder) = (Arc::clone(&program), folder.to_path_buf());
        let (making, sessions) = (making.clone(), folder.parent().map(Path::to_path_buf));
        thread::spawn(move || {
            let _making = making.enter();
            let status = loop {
                match waited.lock().map(|mut child| child.try_wait()) {
                    Ok(Ok(None)) => thread::sleep(Duration::from_millis(100)),
                    Ok(Ok(Some(status))) => break Some(status),
                    _ => break None,
                }
            };
            // A second for what it said last to be read.
            let _ = all_read.recv_timeout(Duration::from_secs(1));
            let _ = errors_all.recv_timeout(Duration::from_secs(1));
            let ended_well = status.is_some_and(|status| status.success());
            // Written: said so, by a program that ended well, the file there — minutes of before
            // standing alone are not the new ones.
            let there = ended_well && written.load(Ordering::SeqCst) && folder.join("minutes.md").is_file();
            if let Some(status) = status {
                watched.ended_with(status, there);
            }
            let made = if there {
                Made::Written(folder)
            } else {
                let said = last.lock().map(|said| said.clone()).unwrap_or_default();
                let said = said.strip_prefix("kitokey-summary: ").unwrap_or(&said).to_string();
                let why = match (said.is_empty(), status) {
                    (false, _) => said,
                    (true, Some(status)) => format!("kitokey-summary stopped without saying why ({status})"),
                    (true, None) => "kitokey-summary could not be waited for".into(),
                };
                Made::Failed(why, *cause.lock().unwrap())
            };
            match &made {
                Made::Written(_) => info!("shell.minutes_written"),
                Made::Failed(why, _) => {
                    error!(detail = %crate::log::without(why, sessions.as_deref()), status = ?status, "shell.minutes_failed")
                }
            }
            let _ = tell.send(Event::Ended(made));
        });
        Ok((Self { program, watch }, events))
    }

    /// Stops the program now: Kitokey is quitting. Nothing half-written is left by it.
    pub fn end(&self) {
        if let Ok(mut child) = self.program.lock() {
            self.watch.stopped();
            let _ = child.kill();
        }
    }

    /// Stops the program on the user's word, « Annuler » (D92), as a transcript's: within two
    /// seconds, without waiting here; the minutes there stay.
    pub fn cancel(&self) {
        (self.stopper())();
    }

    /// The same, to be held by the making's token (`crate::cancel::Cancel::hold`).
    pub fn stopper(&self) -> impl FnOnce() + Send + 'static {
        let (program, watch) = (Arc::clone(&self.program), self.watch.clone());
        move || {
            watch.stopped();
            thread::spawn(move || crate::transcription::cancel(&program));
        }
    }

    /// The group its program leads, which a cancel empties: what is waited for before Kitokey leaves (#961).
    #[cfg(unix)]
    pub fn group(&self) -> Option<i32> {
        self.program.lock().ok().and_then(|child| i32::try_from(child.id()).ok())
    }
}

/// The event a line of the contract names; none for a line that is not one.
fn event(line: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    Some(value.get("event")?.as_str()?.to_string())
}

/// The last line a program left on its error stream, its name off; or that it said nothing.
pub fn last_said(stderr: &str, name: &str, status: impl std::fmt::Display) -> String {
    let said = stderr.lines().map(str::trim).rfind(|line| !line.is_empty()).unwrap_or("");
    let said = said.strip_prefix(&format!("{name}: ")).unwrap_or(said);
    if said.is_empty() {
        format!("{name} stopped without saying why ({status})")
    } else {
        said.to_string()
    }
}

/// The cause on a test's output's last line (D72), read by its code alone; a code unknown: none.
pub fn test_cause(out: &str) -> Option<Cause> {
    out.lines()
        .rfind(|line| !line.trim().is_empty())
        .and_then(failed)
        .and_then(|code| Cause::of(&code))
}

/// The code of a `failed` line of the contract; none for any other line.
pub fn failed(line: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    if value.get("event")?.as_str()? != "failed" {
        return None;
    }
    Some(value.get("code")?.as_str()?.to_string())
}

/// A `sending` line of the contract; any other line — a later version's event, or none — is not.
fn sending(line: &str) -> Option<Event> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    if value.get("event")?.as_str()? != "sending" {
        return None;
    }
    Some(Event::Sending {
        host: value.get("host")?.as_str()?.to_string(),
        model: value.get("model")?.as_str()?.to_string(),
        characters: value.get("characters")?.as_u64()?,
    })
}
