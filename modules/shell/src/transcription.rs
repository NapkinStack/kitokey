//! A transcript, made: the program that hears a session is started on its folder and waited
//! for. The shell reads none of what it hears — the program writes `transcript.jsonl`
//! (`contracts/transcript/v1`) in the session's folder, and says in one sentence what failed.
//! A Whisper that ends on a graphics device before its first segment is started once more on the
//! processor, as the minutes' engine is (D184, D204).

use std::{
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant},
};
use tracing::{error, info, warn};

use crate::{
    errors::Watch,
    summarising::{self, Cause},
};

/// How a transcript ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Made {
    /// Written whole, in this session's folder.
    Written(PathBuf),
    /// Not written, or not whole: the program's own sentence, when it gave one. Run again,
    /// the program goes on from where it was. With its cause, when the program named one this version knows.
    Failed(String, Option<Cause>),
}

/// Who hears it: a Whisper model file, or Apple's SpeechAnalyzer in a language (D42), as
/// `kitokey-transcription` takes them.
#[derive(Debug, Clone, PartialEq)]
pub enum Hearer {
    Model(PathBuf),
    SpeechAnalyzer {
        language: String,
    },
    /// A service the user named (D43): its address, its model — the language is the meeting's,
    /// told when it says one (D65).
    Service {
        provider: String,
        model: String,
    },
}

/// Why a service named to hear is not saved (D43).
#[derive(Debug, Clone, PartialEq)]
pub enum Refused {
    /// No `http://` or `https://` address of a host.
    Address,
    /// For the voices alone: neither https nor this computer's (`telling::service_named`).
    InClear,
    /// No model named.
    Model,
    /// A host elsewhere than this computer, the user's agreement to it not given.
    NotAgreed(String),
    /// A service that transcribes no more, by its name (#1802).
    Withdrawn(&'static str),
}

/// A service named to hear, checked before anything is saved: its host, and the host the user
/// agreed to — none for this computer's own, where nothing of a meeting leaves it (ADR-0013).
pub fn service_named(provider: &str, model: &str, agreed: bool) -> Result<(String, Option<String>), Refused> {
    if let Some(name) = crate::providers::hearing_withdrawn(provider.trim()) {
        return Err(Refused::Withdrawn(name));
    }
    named_service(provider, model, agreed)
}

/// `service_named`, whatever the service is for: one that transcribes no more still writes the minutes.
pub fn named_service(provider: &str, model: &str, agreed: bool) -> Result<(String, Option<String>), Refused> {
    let provider = provider.trim();
    let host = crate::providers::host(provider).ok_or(Refused::Address)?;
    if model.trim().is_empty() {
        return Err(Refused::Model);
    }
    if crate::providers::local(provider) {
        return Ok((host, None));
    }
    if !agreed {
        return Err(Refused::NotAgreed(host));
    }
    Ok((host.clone(), Some(host)))
}

/// The keyring's account of a transcription service's key: apart from the minutes', which is
/// the host alone — one host may hear and write with two keys.
pub fn key_account(host: &str) -> String {
    format!("transcription {host}")
}

impl Hearer {
    /// Who hears, as the settings chose it: Apple's SpeechAnalyzer only while this Mac still offers
    /// it with its model there (`apple_ready`, asked only then) — otherwise the Whisper model, so
    /// that a choice the Mac no longer answers never fails every transcript.
    pub fn chosen(engine: crate::settings::Engine, model: &Path, language: &str, apple_ready: impl FnOnce() -> bool) -> Hearer {
        match engine {
            crate::settings::Engine::SpeechAnalyzer if apple_ready() => Hearer::SpeechAnalyzer { language: language.into() },
            _ => Hearer::Model(model.to_path_buf()),
        }
    }

    /// Who hears, as the settings say it: a service only once the user agreed to its host — or it
    /// is this computer —, as the minutes are sent (ADR-0013); else as `chosen` says.
    pub fn of(settings: &crate::settings::Settings, language: &str, apple_ready: impl FnOnce() -> bool) -> Hearer {
        if settings.engine == crate::settings::Engine::Service
            && let (Some(provider), Some(model)) = (&settings.transcription_provider, &settings.transcription_model)
        {
            let host = crate::providers::host(provider);
            let agreed = crate::providers::local(provider) || (host.is_some() && host == settings.transcription_agreed);
            if agreed {
                return Hearer::Service {
                    provider: provider.clone(),
                    model: model.clone(),
                };
            }
        }
        let engine = match settings.engine {
            crate::settings::Engine::Service => crate::settings::Engine::Whisper,
            engine => engine,
        };
        Hearer::chosen(engine, &settings.model, language, apple_ready)
    }

    /// Its name, as the page says who hears.
    pub fn name(&self) -> String {
        match self {
            Hearer::Model(model) => named(model),
            Hearer::SpeechAnalyzer { .. } => "SpeechAnalyzer".into(),
            Hearer::Service { model, .. } => model.clone(),
        }
    }
}

/// A transcript in the making. Dropped, it stops nothing; ended, the program is stopped, and
/// what it had written is kept for the next run.
pub struct Transcription {
    program: Arc<Mutex<Child>>,
    /// Stopped by Kitokey — quitting, or « Annuler » —: never started again on the processor (D204).
    stopped: Arc<AtomicBool>,
}

impl Transcription {
    /// Starts the program that hears on a session's folder, with who hears. How it ended
    /// comes once on the receiver: `Written` only when it ended well with the transcript there.
    pub fn start(program: &Path, folder: &Path, hearer: &Hearer) -> io::Result<(Self, Receiver<Made>)> {
        Self::start_with(program, folder, hearer, None, None)
    }

    /// The same, a service's key handed in the program's environment, never its arguments; and the
    /// language the meeting is spoken in, when it or the settings say one (D65) — told to Whisper
    /// and a service, and to SpeechAnalyzer when it hears it.
    pub fn start_with(
        program: &Path,
        folder: &Path,
        hearer: &Hearer,
        key: Option<&str>,
        spoken: Option<&str>,
    ) -> io::Result<(Self, Receiver<Made>)> {
        let (trace, making) = crate::log::making();
        let _making = making.enter();
        let mut args: Vec<std::ffi::OsString> = vec![folder.into()];
        let model = match hearer {
            Hearer::Model(model) => {
                args.extend(["--model".into(), model.into()]);
                if let Some(spoken) = spoken {
                    args.extend(["--language".into(), spoken.into()]);
                }
                named(model)
            }
            Hearer::SpeechAnalyzer { language } => {
                // It hears French and English, and detects none: the system's language otherwise (D64).
                let language = spoken.filter(|spoken| matches!(*spoken, "fr" | "en")).unwrap_or(language);
                args.extend(["--engine", "speechanalyzer", "--language", language].map(Into::into));
                "SpeechAnalyzer".to_string()
            }
            Hearer::Service { provider, model, .. } => {
                args.extend(["--provider", provider, "--model", model].map(Into::into));
                // None said: the service detects it — never the app's language (D64, D65).
                if let Some(spoken) = spoken {
                    args.extend(["--language".into(), spoken.into()]);
                }
                model.clone()
            }
        };
        let started = Started {
            program: program.to_path_buf(),
            model: model.clone(),
            computes: matches!(hearer, Hearer::Model(_)),
            args,
            key: key.map(str::to_string),
            trace,
        };
        info!(session = %named(folder), model = %model, "shell.transcript");
        let transcript = folder.join("transcript.jsonl");
        // Counted before the program starts: one it writes at once is this run's (#1852).
        let before = segments(&transcript);
        let (child, mut heard) = started.spawn(&[])?;
        let program = Arc::new(Mutex::new(child));
        let stopped = Arc::new(AtomicBool::new(false));
        let (tell, made) = mpsc::channel();
        let (waited, folder, halted) = (Arc::clone(&program), folder.to_path_buf(), Arc::clone(&stopped));
        // Only a Whisper takes a graphics device, and only it is started again without one (D204).
        let mut again = matches!(hearer, Hearer::Model(_));
        let making = making.clone();
        thread::spawn(move || {
            let _making = making.enter();
            // Its end told to its watch: an error, unless Kitokey stopped it (D261).
            let end = |heard: &Heard, status: Option<std::process::ExitStatus>, written: bool| match status {
                Some(status) if !halted.load(Ordering::SeqCst) => heard.watch.ended_with(status, written),
                _ => heard.watch.stopped(),
            };
            let (status, why, cause) = loop {
                // Asked, not waited on with the program held: `end` may need it meanwhile.
                let status = loop {
                    match waited.lock().map(|mut child| child.try_wait()) {
                        Ok(Ok(None)) => thread::sleep(Duration::from_millis(100)),
                        Ok(Ok(Some(status))) => break Some(status),
                        _ => break None,
                    }
                };
                // A second for what it wrote last to be read; then what was read is what it said.
                let until = Instant::now() + Duration::from_secs(1);
                let (why, place) = (heard.said(until), heard.place(until));
                let cause = heard.cause();
                let written = status.is_some_and(|status| status.success()) && transcript.is_file();
                end(&heard, status, written);
                if written || !again {
                    break (status, why, cause);
                }
                // Ended on a graphics device before its first segment, and not by Kitokey: started
                // once more on the processor, as the minutes' engine is (D184). A run that wrote a
                // segment is taken up as it is today, at its next start (D93).
                if place.as_deref().is_none_or(|place| place == crate::llm::PROCESSOR) || segments(&transcript) > before {
                    break (status, why, cause);
                }
                again = false;
                let Ok(mut child) = waited.lock() else { break (status, why, cause) };
                if halted.load(Ordering::SeqCst) {
                    break (status, why, cause);
                }
                warn!(session = %named(&folder), ran_on = place.as_deref().unwrap_or_default(), detail = %crate::log::without(&why, folder.parent()), "shell.transcript_on_processor");
                match started.spawn(&["--processor"]) {
                    Ok((next, listened)) => {
                        *child = next;
                        heard = listened;
                    }
                    Err(_) => break (status, why, cause),
                }
            };
            let written = status.is_some_and(|status| status.success()) && transcript.is_file();
            match written {
                true => info!("shell.transcript_written"),
                false => error!(detail = %crate::log::without(&why, folder.parent()), status = ?status, "shell.transcript_failed"),
            }
            let _ = tell.send(if written { Made::Written(folder) } else { Made::Failed(why, cause) });
        });
        Ok((Self { program, stopped }, made))
    }

    /// Stops the program now: Kitokey is quitting. What it had heard stays written.
    pub fn end(&self) {
        if let Ok(mut child) = self.program.lock() {
            self.stopped.store(true, Ordering::SeqCst);
            // Only while it runs: once it is waited for, its group's number may be another's.
            #[cfg(unix)]
            if let (Ok(None), Ok(group)) = (child.try_wait(), i32::try_from(child.id())) {
                // SAFETY: a signal sent to the group this program leads, which it was started in.
                unsafe { libc::kill(-group, libc::SIGKILL) };
            }
            let _ = child.kill();
        }
    }

    /// Stops the program on the user's word, « Annuler » (D92): within two seconds, without
    /// waiting here. What it had written is the shell's to settle once it is said ended.
    pub fn cancel(&self) {
        (self.stopper())();
    }

    /// The same, to be held by the making's token (`crate::cancel::Cancel::hold`).
    pub fn stopper(&self) -> impl FnOnce() + Send + 'static {
        let (program, stopped) = (Arc::clone(&self.program), Arc::clone(&self.stopped));
        move || {
            if let Ok(_held) = program.lock() {
                stopped.store(true, Ordering::SeqCst);
            }
            thread::spawn(move || cancel(&program));
        }
    }

    /// The group its program leads, which a cancel empties: what is waited for before Kitokey leaves (#961).
    #[cfg(unix)]
    pub fn group(&self) -> Option<i32> {
        self.program.lock().ok().and_then(|child| i32::try_from(child.id()).ok())
    }
}

/// How a transcript's program is started, kept to start it once more on the processor (D204).
struct Started {
    program: PathBuf,
    /// Who hears, as the log names it.
    model: String,
    /// It hears by itself: a Whisper.
    computes: bool,
    args: Vec<std::ffi::OsString>,
    key: Option<String>,
    trace: String,
}

/// What a started program says: its last sentence on the error stream, where it runs, and the cause of its failure.
struct Heard {
    watch: Watch,
    last: Arc<Mutex<String>>,
    place: Arc<Mutex<Option<String>>>,
    cause: Arc<Mutex<Option<Cause>>>,
    errors_read: Receiver<()>,
    output_read: Receiver<()>,
}

impl Heard {
    /// Its last sentence, once its error stream is read to its end, or `until` has come: a
    /// program of its own may keep that stream open after it ended.
    fn said(&self, until: Instant) -> String {
        let _ = self.errors_read.recv_timeout(until.saturating_duration_since(Instant::now()));
        self.last.lock().map(|said| said.clone()).unwrap_or_default()
    }

    /// Where it said it runs, once its output is read to its end, or `until` has come.
    fn place(&self, until: Instant) -> Option<String> {
        let _ = self.output_read.recv_timeout(until.saturating_duration_since(Instant::now()));
        self.place.lock().ok().and_then(|place| place.clone())
    }

    /// The cause it named, once `place` waited for its output.
    fn cause(&self) -> Option<Cause> {
        self.cause.lock().ok().and_then(|cause| *cause)
    }
}

impl Started {
    fn spawn(&self, more: &[&str]) -> io::Result<(Child, Heard)> {
        let mut command = crate::background::command(&self.program);
        command.args(&self.args).args(more).env("KITOKEY_TRACE", &self.trace);
        command.env_remove("KITOKEY_PROVIDER_KEY");
        if let Some(key) = &self.key {
            command.env("KITOKEY_PROVIDER_KEY", key);
        }
        // A group of its own: ended, whatever it started ends with it.
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let watch = Watch::of("kitokey-transcription", Some(&self.model));
        // Its first argument is the meeting's folder.
        let transcript = Path::new(&self.args[0]).join("transcript.jsonl");
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .inspect_err(|error| watch.not_started(error))
            .inspect_err(|error| error!(detail = %error, "shell.transcript_failed"))?;
        let (Some(output), Some(errors)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(io::Error::other("the program that hears could not be listened to"));
        };
        let (last, place) = (Arc::new(Mutex::new(String::new())), Arc::new(Mutex::new(None)));
        let cause = Arc::new(Mutex::new(None));
        let ((errors_done, errors_read), (output_done, output_read)) = (mpsc::channel(), mpsc::channel());
        let (kept, watched) = (Arc::clone(&last), watch.clone());
        thread::spawn(move || {
            last_line(errors, &kept, &watched);
            let _ = errors_done.send(());
        });
        // Its output is read to its end, so that it never fills and holds the program up; where it
        // runs is kept from it (`ran_on`, D203), and why it failed (D283).
        let (told, named, says) = (Arc::clone(&place), Arc::clone(&cause), watch.clone());
        thread::spawn(move || {
            ran_on(output, &told, &named, &says);
            let _ = output_done.send(());
        });
        // A service is bounded by the program itself, and SpeechAnalyzer computes in a program of the Mac's.
        if self.computes {
            watch.works_within(crate::errors::frozen::WORKS, child.id(), move || {
                std::fs::metadata(&transcript).map_or(0, |file| file.len())
            });
        }
        Ok((
            child,
            Heard {
                watch,
                last,
                place,
                cause,
                errors_read,
                output_read,
            },
        ))
    }
}

/// Reads the program's output to its end, keeping the last place it said it runs on, the cause it said its failure by,
/// and for `watch` its code.
fn ran_on(stream: impl Read, place: &Mutex<Option<String>>, cause: &Mutex<Option<Cause>>, watch: &Watch) {
    for line in BufReader::new(stream).split(b'\n').map_while(Result::ok) {
        watch.spoke();
        let text = String::from_utf8_lossy(&line);
        watch.says(&text);
        if let (Some(code), Ok(mut cause)) = (summarising::failed(&text), cause.lock()) {
            *cause = Cause::of(&code);
        }
        let Ok(said) = serde_json::from_slice::<serde_json::Value>(&line) else {
            continue;
        };
        if let (Some("ran_on"), Some(where_), Ok(mut place)) = (said["event"].as_str(), said["place"].as_str(), place.lock()) {
            *place = Some(where_.to_string());
        }
    }
}

/// The segments a transcript holds; none when it is not there.
fn segments(transcript: &Path) -> usize {
    let Ok(file) = std::fs::File::open(transcript) else { return 0 };
    BufReader::new(file)
        .split(b'\n')
        .map_while(Result::ok)
        .filter(|line| serde_json::from_slice::<serde_json::Value>(line).is_ok_and(|line| line["type"] == "segment"))
        .count()
}

/// How long a program told to stop is given before it is killed, with what it started: the two
/// seconds « Annuler » promises hold it, the shell's waiting a tenth of a second at a time (D92).
const GRACE: Duration = Duration::from_secs(1);

/// Stops a program that leads a group of its own, and whatever it started: TERM to the group, a
/// second's grace, then KILL to what is left of it. The group is taken while its leader runs, its
/// number its own then; within the grace, no other process can have been given it.
#[cfg(unix)]
pub(crate) fn cancel(program: &Mutex<Child>) {
    let running = |child: &mut Child| matches!(child.try_wait(), Ok(None));
    let Some(group) = program
        .lock()
        .ok()
        .and_then(|mut child| running(&mut child).then(|| i32::try_from(child.id()).ok()).flatten())
    else {
        return;
    };
    // SAFETY: signals sent to the group this program leads, which it was started in.
    unsafe { libc::kill(-group, libc::SIGTERM) };
    let until = std::time::Instant::now() + GRACE;
    // SAFETY: signal 0 sends nothing: it asks whether the group still holds a process.
    while std::time::Instant::now() < until && unsafe { libc::kill(-group, 0) } == 0 {
        thread::sleep(Duration::from_millis(50));
    }
    // SAFETY: as above; none left, it reaches no one.
    unsafe { libc::kill(-group, libc::SIGKILL) };
}

/// Elsewhere, the program alone: no step starts one of its own there — the one program a step
/// starts, SpeechAnalyzer's helper, is macOS's alone.
#[cfg(not(unix))]
pub(crate) fn cancel(program: &Mutex<Child>) {
    if let Ok(mut child) = program.lock() {
        let _ = child.kill();
    }
}

/// A file's or a folder's own name, never its path: the path says whose meetings and where.
pub(crate) fn named(path: &Path) -> String {
    path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Reads a program's error stream to its end, keeping its last line that is not blank as it goes; those written
/// for a report alone go to its watch.
pub(crate) fn last_line(stream: impl Read, kept: &Mutex<String>, watch: &Watch) {
    for line in BufReader::new(stream).split(b'\n').map_while(Result::ok) {
        let line = String::from_utf8_lossy(&line).trim().to_string();
        if watch.hears(&line) {
            continue;
        }
        if let (false, Ok(mut kept)) = (line.is_empty(), kept.lock()) {
            *kept = line;
        }
    }
}

/// The last session of a folder of sessions: the one whose name comes last — a session is
/// named by when it started — among those that hold a `session.json`.
pub fn latest(sessions: &Path) -> Option<PathBuf> {
    let folders = std::fs::read_dir(sessions).ok()?.filter_map(Result::ok).map(|entry| entry.path());
    folders.filter(|folder| folder.join("session.json").is_file()).max()
}
