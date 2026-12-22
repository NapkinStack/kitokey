//! The voices step, started by the shell (ADR-0023, D200): the number of voices a person gives is
//! kept in the meeting's `voices.json` (`voices/v1`) with its hint alone; once the transcript is
//! complete, `kitokey-voices` is started on the meeting with the registry's first model, as the
//! shell starts transcription (ADR-0013), and reads that hint. A number given while it runs stops
//! it and starts it again; given later, it runs again on the same audio — never a transcription.
//! Nothing waits for it: the minutes start as they did. A segment's voice is read in the order
//! `voices/v1` sets: a person's word in the transcript, then this file when it was made on that
//! transcript, then none. A service the person agreed to may tell them instead (D239), never a
//! confidential meeting's; why it failed is kept for the meeting's page.

use std::{
    collections::{HashMap, HashSet},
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

use serde_json::Value;
use tracing::{error, info};

use crate::{
    confidential, correction,
    model::{self, Failed},
    providers,
    registry::Voices,
    settings::Settings,
    store::{self, Store},
    summarising::Cause,
    transcription::{cancel, last_line, named},
    voices::TRANSCRIPT,
};

/// The step's file, in the meeting's folder (`voices/v1`).
pub const FILE: &str = "voices.json";

/// The step's program, beside Kitokey's.
pub const PROGRAM: &str = "kitokey-voices";

/// What the step is started with: the model's two files where they are kept, and its threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub segmentation: PathBuf,
    pub embedding: PathBuf,
    pub threshold: f64,
}

/// A service that tells the voices apart, as `kitokey-voices` takes it (D238).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub provider: String,
    pub model: String,
}

/// Who tells the voices apart: this computer's engine, or a service with its key when one is kept.
pub enum Teller {
    Here(Model),
    Service(Service, Option<String>),
}

/// The service that tells this meeting's voices: the one the settings name, once the user agreed to its
/// host — or it is this computer —, never a confidential meeting's (D60). None: this computer's engine.
pub fn service(settings: &Settings, folder: &Path) -> Option<Service> {
    let (provider, model) = settings.voices_provider.clone().zip(settings.voices_model.clone())?;
    let host = providers::host(&provider)?;
    let agreed = providers::local(&provider) || settings.voices_agreed.as_ref() == Some(&host);
    (agreed && !confidential::marked(folder)).then_some(Service { provider, model })
}

/// The keyring's account of the voices' service: apart from the minutes' and the transcription's, as
/// one host may do each with a key of its own.
pub fn key_account(host: &str) -> String {
    format!("voices {host}")
}

/// How a run of the step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// `voices.json` made.
    Made,
    /// Stopped by a number given again, or by Kitokey quitting: no failure.
    Stopped,
    /// Ended without making it: its last line on the error stream, and its cause when the program
    /// named one this version knows.
    Failed(String, Option<Cause>),
}

/// Fetches the model's files that are not in `models` yet, as Whisper's are (D192): the worker
/// first when a store is built in, Hugging Face behind, each put in its place only with its SHA-256.
pub fn fetch(voices: &Voices, store: Option<&Store>, models: &Path) -> Result<Model, Failed> {
    let kept = |published: &model::Published| -> Result<PathBuf, Failed> {
        let to = models.join(model::file(published));
        if !to.is_file() {
            store::fetch(published, store, &to, &mut |_| {})?;
        }
        Ok(to)
    };
    Ok(Model {
        segmentation: kept(&voices.segmentation)?,
        embedding: kept(&voices.embedding)?,
        threshold: voices.threshold,
    })
}

/// A transcript's lines, those that read.
fn lines(folder: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(folder.join(TRANSCRIPT)).unwrap_or_default();
    text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect()
}

/// A segment's track: its own, else its speaker's (`transcript/v1`).
fn track_of(segment: &Value) -> &str {
    segment["track"]
        .as_str()
        .unwrap_or(if segment["speaker"] == "me" { "local" } else { "remote" })
}

/// The `made` of a complete transcript: none while it is made, or for one made before it was written.
fn made_of(lines: &[Value]) -> Option<String> {
    let complete = lines.iter().find(|line| line["type"] == "complete")?;
    complete["made"].as_str().map(str::to_string)
}

/// The meeting's `voices.json`, as it reads; none when absent or not one.
fn kept_file(folder: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(folder.join(FILE)).ok()?;
    serde_json::from_str::<Value>(&text)
        .ok()
        .filter(|kept| kept["contract"] == "voices/v1")
}

/// Whether the voices step made its voices on the transcript as it stands: a `told` aligned on its `made` (voices/v1).
/// A step failed, never started, or one on a transcript made since, has not.
pub fn told(folder: &Path) -> bool {
    let made = made_of(&lines(folder));
    made.is_some() && kept_file(folder).is_some_and(|kept| kept.get("told").is_some() && kept["aligned_on"].as_str() == made.as_deref())
}

/// The number of voices told on the transcript as it stands and the one asked, when they differ (D239): those the
/// lines bear, one alone being written with no line told (`voices/v1`).
pub fn other_number(folder: &Path) -> Option<(usize, u32)> {
    let asked = hint(folder).filter(|_| told(folder))?;
    let kept = kept_file(folder)?;
    let voices: HashSet<&str> = kept["told"]
        .as_array()?
        .iter()
        .filter_map(|entry| entry["voice"].as_str())
        .collect();
    (asked > 1 && voices.len() != asked as usize).then_some((voices.len(), asked))
}

/// The number of voices kept for the meeting, given by the person.
pub fn hint(folder: &Path) -> Option<u32> {
    kept_file(folder)?["hint"].as_u64().and_then(|hint| u32::try_from(hint).ok())
}

/// Keeps the number of voices given, alone: the voices made before, on another number, are no
/// longer this meeting's. Written beside then renamed.
pub fn keep(folder: &Path, hint: u32) -> io::Result<()> {
    let kept = serde_json::json!({"contract": "voices/v1", "hint": hint});
    correction::replace(&folder.join(FILE), &format!("{kept}\n"))
}

/// Whether the number is asked for this meeting (ADR-0023): the step on, a complete transcript
/// with a `made` to tie the voices to, and a segment on the call's track.
pub fn asked(folder: &Path, on: bool) -> bool {
    on && {
        let lines = lines(folder);
        made_of(&lines).is_some() && lines.iter().any(|line| line["type"] == "segment" && track_of(line) == "remote")
    }
}

/// Whether the transcript is complete, made or not.
fn complete(folder: &Path) -> bool {
    lines(folder).iter().any(|line| line["type"] == "complete")
}

/// A meeting's voices, read in `voices/v1`'s order.
pub struct Read {
    given: HashMap<(String, i64), String>,
    told: HashMap<(String, i64), String>,
}

/// A segment's start, to the hundredth: a segment is known by its track and start.
fn at(start: f64) -> i64 {
    (start * 100.0).round() as i64
}

impl Read {
    pub fn of(folder: &Path) -> Read {
        let lines = lines(folder);
        let segments = lines.iter().filter(|line| line["type"] == "segment");
        let given = segments
            .filter(|segment| segment.get("given").is_some_and(Value::is_string))
            .filter_map(|segment| {
                let voice = segment["voice"].as_str()?;
                Some(((track_of(segment).to_string(), at(segment["start"].as_f64()?)), voice.to_string()))
            })
            .collect();
        let made = made_of(&lines);
        let kept = kept_file(folder).filter(|kept| made.is_some() && kept["aligned_on"].as_str() == made.as_deref());
        let told = kept
            .as_ref()
            .and_then(|kept| kept["told"].as_array())
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let (track, start, voice) = (entry["track"].as_str()?, entry["start"].as_f64()?, entry["voice"].as_str()?);
                Some(((track.to_string(), at(start)), voice.to_string()))
            })
            .collect();
        Read { given, told }
    }

    /// The voice of the segment of `track` that starts at `start`: a person's word first, then the
    /// step's, then none.
    pub fn voice(&self, track: &str, start: f64) -> Option<String> {
        let key = (track.to_string(), at(start));
        self.given.get(&key).or_else(|| self.told.get(&key)).cloned()
    }
}

/// The transcript as the meeting's page shows it (D202): each line's voice read as `Read::voice` says, a person's
/// word first, then the step's.
pub fn shown(folder: &Path) -> crate::meeting::Read<crate::meeting::Transcript> {
    let mut shown = crate::meeting::transcript(folder);
    if let crate::meeting::Read::Present(transcript) = &mut shown {
        let read = Read::of(folder);
        for segment in &mut transcript.segments {
            if let Some(voice) = read.voice(&segment.track, segment.start) {
                segment.voice = Some(voice);
            }
        }
    }
    shown
}

/// A run of the step: its program, and whether it was stopped on purpose.
struct Run {
    program: Arc<Mutex<Child>>,
    stopped: Arc<AtomicBool>,
}

impl Run {
    fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        cancel(&self.program);
    }
}

/// The voices steps running, one at most per meeting.
pub struct Steps {
    program: PathBuf,
    running: Mutex<HashMap<PathBuf, Run>>,
    /// The meetings a service failed to tell, until their step runs again.
    failed: Arc<Mutex<HashMap<PathBuf, Option<Cause>>>>,
}

/// The cause the program's `failed` line names, its output read to its end so that it never fills.
fn cause(output: impl io::Read) -> Option<Cause> {
    let lines = BufReader::new(output).lines().map_while(Result::ok);
    let failed = lines
        .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
        .filter(|said| said["event"] == "failed")
        .last()?;
    Cause::of(failed["code"].as_str()?)
}

impl Steps {
    pub fn new(program: PathBuf) -> Steps {
        Steps {
            program,
            running: Mutex::new(HashMap::new()),
            failed: Arc::default(),
        }
    }

    /// A number of voices given by the person: kept, and once the transcript is complete, the
    /// step started with it — the one running stopped first. Nothing when the number is not asked.
    /// With no teller (the model's files could not be fetched), the number is kept and nothing starts.
    pub fn given(&self, folder: &Path, hint: u32, teller: Option<&Teller>, on: bool) -> io::Result<Option<Receiver<Told>>> {
        let complete = complete(folder);
        if !on || hint == 0 || (complete && !asked(folder, on)) {
            return Ok(None);
        }
        if !complete
            && !lines(folder)
                .iter()
                .any(|line| line["type"] == "segment" && track_of(line) == "remote")
        {
            return Ok(None);
        }
        // The run on the number before stopped first: it would write over the number given.
        if let Some(run) = self.running.lock().unwrap().remove(folder) {
            run.stop();
        }
        keep(folder, hint)?;
        match teller {
            Some(teller) if complete => self.start(folder, teller).map(Some),
            _ => Ok(None),
        }
    }

    /// A transcript written: the step started when a number is kept and its voices are not made on
    /// this transcript yet. Never waited for.
    pub fn written(&self, folder: &Path, teller: &Teller, on: bool) -> io::Result<Option<Receiver<Told>>> {
        let Some(kept) = kept_file(folder).filter(|_| asked(folder, on)) else {
            return Ok(None);
        };
        if !kept["hint"].is_u64() || told(folder) {
            return Ok(None);
        }
        self.start(folder, teller).map(Some)
    }

    /// Whether the last run on this meeting failed at the service, and its cause when it named one (D239).
    pub fn failed(&self, folder: &Path) -> Option<Option<Cause>> {
        self.failed.lock().unwrap().get(folder).copied()
    }

    /// The meetings whose step runs now, for the page's progress card (D232): a run ended, or stopped, is not.
    pub fn running(&self) -> Vec<PathBuf> {
        let running = self.running.lock().unwrap();
        let mut folders: Vec<PathBuf> = running
            .iter()
            .filter(|(_, run)| !run.stopped.load(Ordering::SeqCst))
            .filter(|(_, run)| run.program.lock().is_ok_and(|mut child| matches!(child.try_wait(), Ok(None))))
            .map(|(folder, _)| folder.clone())
            .collect();
        folders.sort();
        folders
    }

    /// Stops every run: Kitokey is quitting. What is kept is the number; the step runs again then.
    pub fn end(&self) {
        for (_, run) in self.running.lock().unwrap().drain() {
            run.stop();
        }
    }

    fn start(&self, folder: &Path, teller: &Teller) -> io::Result<Receiver<Told>> {
        let mut running = self.running.lock().unwrap();
        if let Some(run) = running.remove(folder) {
            run.stop();
        }
        self.failed.lock().unwrap().remove(folder);
        let mut command = crate::background::command(&self.program);
        command.arg(folder).env_remove("KITOKEY_PROVIDER_KEY");
        match teller {
            Teller::Here(model) => {
                command
                    .arg("--segmentation")
                    .arg(&model.segmentation)
                    .arg("--embedding")
                    .arg(&model.embedding)
                    .arg("--threshold")
                    .arg(model.threshold.to_string());
                info!(session = %named(folder), model = %named(&model.embedding), "shell.voices");
            }
            Teller::Service(Service { provider, model }, key) => {
                command.args(["--provider", provider, "--model", model]);
                let host = providers::host(provider).unwrap_or_default();
                info!(session = %named(folder), host, model, key = key.is_some(), "shell.voices");
                // In its environment alone, never its arguments.
                if let Some(key) = key {
                    command.env("KITOKEY_PROVIDER_KEY", key);
                }
            }
        }
        let online = matches!(teller, Teller::Service(..));
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .inspect_err(|error| error!(detail = %error, "shell.voices_failed"))?;
        let (Some(output), Some(errors)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(io::Error::other("the voices step could not be listened to"));
        };
        let (coded, code) = mpsc::channel();
        thread::spawn(move || coded.send(cause(output)));
        let (last, kept) = (Arc::new(Mutex::new(String::new())), mpsc::channel());
        let (said, (done, all_read)) = (Arc::clone(&last), kept);
        thread::spawn(move || {
            last_line(errors, &said);
            let _ = done.send(());
        });
        let run = Run {
            program: Arc::new(Mutex::new(child)),
            stopped: Arc::new(AtomicBool::new(false)),
        };
        let (waited, stopped, folder) = (Arc::clone(&run.program), Arc::clone(&run.stopped), folder.to_path_buf());
        let failed = Arc::clone(&self.failed);
        running.insert(folder.clone(), run);
        let (tell, told) = mpsc::channel();
        thread::spawn(move || {
            let status = loop {
                match waited.lock().map(|mut child| child.try_wait()) {
                    Ok(Ok(None)) => thread::sleep(Duration::from_millis(100)),
                    Ok(Ok(Some(status))) => break Some(status),
                    _ => break None,
                }
            };
            let _ = all_read.recv_timeout(Duration::from_secs(1));
            let made = status.is_some_and(|status| status.success()) && kept_file(&folder).is_some_and(|kept| kept["made"].is_string());
            let ended = if stopped.load(Ordering::SeqCst) {
                Told::Stopped
            } else if made {
                info!("shell.voices_made");
                Told::Made
            } else {
                let why = last.lock().map(|said| said.clone()).unwrap_or_default();
                error!(detail = %crate::log::without(&why, folder.parent()), status = ?status, "shell.voices_failed");
                let cause = code.recv_timeout(Duration::from_secs(1)).ok().flatten();
                if online {
                    failed.lock().unwrap().insert(folder, cause);
                }
                Told::Failed(why, cause)
            };
            let _ = tell.send(ended);
        });
        Ok(told)
    }
}
