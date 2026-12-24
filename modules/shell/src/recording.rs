//! A recording, supervised: the program that records is started, listened to as
//! `contracts/recording/v1` describes it, and told to stop. The shell records nothing itself —
//! and a recording goes on if the shell does not.

use std::{
    fs,
    io::{self, BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;
use tracing::{error, info, warn};

use crate::errors::Watch;

/// The program that records, as its package names it.
pub(crate) const PROGRAM: &str = "kitokey-capture";

/// One of a session's two sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Me,
    Others,
}

/// What a recording made known, in the order it happened.
#[derive(Debug, Clone, PartialEq)]
pub enum Said {
    /// A source could not be opened: its file will be silence, the other is still recorded.
    Unavailable(Source, String),
    /// The recording runs, in this session's folder, from this microphone and this output — as
    /// the system names each, or nothing when it did not say which one.
    Started(PathBuf, Option<String>, Option<String>),
    /// A source has given no sound for a while.
    Silent(Source),
    /// The microphone has sent nothing at all for a while, exact zeros — muted on the device
    /// itself, or not ready — which no quiet room gives (#361). An output sends exact zeros
    /// whenever nothing plays: the meeting's side stays `Silent`.
    Nothing,
    /// A source that was silent gives sound again.
    Heard(Source),
    /// How loud a source is now, from 0 to 1, for a meter.
    Level(Source, f32),
    /// A source is recorded from another device now: its name, as `Started` names one (D31).
    Moved(Source, Option<String>),
    /// No device for a source: the system names none or, for the microphone, a call let go of it,
    /// never said which. Nothing of it is recorded until one comes.
    Lost(Source),
    /// The microphone named at the start is not there: the recording goes on as with none (D74).
    MicrophoneGone,
    /// The microphone said gone is there again, a stream following or not (D74).
    MicrophoneBack,
    /// The recording was stopped: its folder, and its length in seconds.
    Stopped(PathBuf, f64),
    /// The program ended without having said it stopped: its own sentence, when it gave one.
    Failed(String),
}

/// A line of the program's output as the contract describes it — or nothing: a line that is
/// no event, or an event this version does not know, is passed over.
pub fn read(line: &str) -> Option<Said> {
    let event: Value = serde_json::from_str(line).ok()?;
    let source = || match event["source"].as_str() {
        Some("me") => Some(Source::Me),
        Some("others") => Some(Source::Others),
        _ => None,
    };
    let folder = || event["folder"].as_str().map(PathBuf::from);
    match event["event"].as_str()? {
        "unavailable" => Some(Said::Unavailable(
            source()?,
            event["reason"].as_str().unwrap_or_default().to_string(),
        )),
        "started" => Some(Said::Started(
            folder()?,
            event["sources"]["me"].as_str().and_then(device),
            event["sources"]["others"].as_str().and_then(device),
        )),
        "silent" => match source()? {
            Source::Me if event["nothing"] == true => Some(Said::Nothing),
            source => Some(Said::Silent(source)),
        },
        "heard" => Some(Said::Heard(source()?)),
        // Another device, or none: a name, or null — anything else is no event (recording/v1).
        "device" => match &event["device"] {
            serde_json::Value::Null if event.get("device").is_some() => Some(Said::Lost(source()?)),
            serde_json::Value::String(name) => Some(Said::Moved(source()?, device(name))),
            _ => None,
        },
        "level" => Some(Said::Level(source()?, event["level"].as_f64()?.clamp(0.0, 1.0) as f32)),
        "stopped" => Some(Said::Stopped(folder()?, event["seconds"].as_f64().unwrap_or(0.0))),
        "microphone_gone" => Some(Said::MicrophoneGone),
        "microphone_back" => Some(Said::MicrophoneBack),
        _ => None,
    }
}

/// What each side is recorded from now, as the recording said it: the microphone, then the
/// output — none when it named none, or has none (D33).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Devices([Option<String>; 2]);

impl Devices {
    pub fn heard(&mut self, said: &Said) {
        let side = |source: &Source| usize::from(*source == Source::Others);
        match said {
            Said::Started(_, me, others) => self.0 = [me.clone(), others.clone()],
            Said::Moved(source, name) => self.0[side(source)] = name.clone(),
            Said::Lost(source) | Said::Unavailable(source, _) => self.0[side(source)] = None,
            _ => {}
        }
    }

    pub fn names(&self) -> [Option<String>; 2] {
        self.0.clone()
    }
}

/// Above this, a level is sound: about -40 dB of the loudest a side can be, under a voice and
/// over the nothing of a side at rest (`recording/v1` says 0 is silence, and no more). The silence
/// a user is told of stays capture's own measure (`silent`).
pub const ABOVE_SILENCE: f32 = 0.33;

/// What the small window says of a side being heard (D49).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Check {
    /// Nothing heard yet of what it is recorded from now.
    #[default]
    Listening,
    Heard,
    /// Capture says it has given no sound for a while.
    Silent,
    /// Capture says the microphone sends nothing at all (`Said::Nothing`).
    Nothing,
    /// No device: nothing of it is recorded now, so there is nothing to check.
    Waiting,
}

/// Each side's check, the microphone then the output, as the recording said them.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Checks {
    now: [Check; 2],
    /// A silence capture said: it says it once per silence (`recording/v1`), and neither a device
    /// changed nor a side back from waiting makes it say it again.
    silence: [Option<Check>; 2],
    /// When capture said a side silent, for the bar to say it once two minutes have passed (D90).
    silent_since: [Option<Instant>; 2],
}

/// How long a side was silent before capture said it (`recording/v1`'s `silent`).
const SAID_SILENT_AFTER: f64 = 10.0;

impl Checks {
    pub fn heard(&mut self, said: &Said) {
        self.heard_at(said, Instant::now());
    }

    /// What a recording said, at a given time.
    pub fn heard_at(&mut self, said: &Said, at: Instant) {
        let side = |source: &Source| usize::from(*source == Source::Others);
        match said {
            Said::Heard(source) | Said::Lost(source) | Said::Unavailable(source, _) => self.silent_since[side(source)] = None,
            _ => {}
        }
        let (index, check) = match said {
            Said::Unavailable(source, _) | Said::Lost(source) => (side(source), Check::Waiting),
            // Back on a device and still silent: its silence counted from the device back, the time
            // with none being no silence.
            Said::Moved(source, _) => {
                let check = self.silence[side(source)].unwrap_or(Check::Listening);
                if check == Check::Silent {
                    self.silent_since[side(source)].get_or_insert(at);
                }
                (side(source), check)
            }
            // The zeros a recording keeps in the place of a side with no device are remembered
            // for when it has one, and no news until then.
            Said::Silent(source) => {
                self.silence[side(source)] = Some(Check::Silent);
                if self.now[side(source)] == Check::Waiting {
                    return;
                }
                self.silent_since[side(source)].get_or_insert(at);
                (side(source), Check::Silent)
            }
            Said::Nothing => {
                self.silence[0] = Some(Check::Nothing);
                if self.now[0] == Check::Waiting {
                    return;
                }
                (0, Check::Nothing)
            }
            Said::Heard(source) => {
                self.silence[side(source)] = None;
                if self.now[side(source)] == Check::Waiting {
                    return;
                }
                (side(source), Check::Heard)
            }
            Said::Level(source, level) if *level > ABOVE_SILENCE && self.now[side(source)] == Check::Listening => {
                (side(source), Check::Heard)
            }
            _ => return,
        };
        self.now[index] = check;
    }

    pub fn now(&self) -> [Check; 2] {
        self.now
    }

    /// How long each side has been silent, in seconds, while it is said silent: none otherwise.
    pub fn silent_for(&self, at: Instant) -> [Option<f64>; 2] {
        [0, 1].map(|side| {
            let since = self.silent_since[side].filter(|_| self.now[side] == Check::Silent)?;
            Some(at.saturating_duration_since(since).as_secs_f64() + SAID_SILENT_AFTER)
        })
    }
}

/// A device's name made fit to show: on one line, its spaces collapsed, and short. A name
/// that says nothing of which device it is gives none: a desktop's default named for itself,
/// the capture's own words for a device it could not open or name.
fn device(name: &str) -> Option<String> {
    let words: Vec<&str> = name
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    let name = words.join(" ");
    if ["", "unavailable", "unnamed", "default_input"].contains(&name.as_str()) {
        return None;
    }
    Some(match name.char_indices().nth(80) {
        Some((cut, _)) => format!("{}…", &name[..cut]),
        None => name,
    })
}

/// The lines of a stream, whatever bytes they hold: what is not text is read with its
/// unreadable bytes replaced, never taken for the stream's end — a reader that let go there
/// would close the stream under a program that is still recording.
fn lines(stream: impl Read) -> impl Iterator<Item = String> {
    let lines = BufReader::new(stream).split(b'\n').map_while(Result::ok);
    lines.map(|line| String::from_utf8_lossy(&line).trim_end_matches('\r').to_string())
}

/// A microphone the program lists: its `name` is what it takes back, nothing to show; its `description`
/// is what a person reads (`recording/v1`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Listed {
    pub name: String,
    pub description: String,
}

/// How long the program is given to list them: it reads a graph it gives two seconds.
const LISTED_WITHIN: Duration = Duration::from_secs(5);

/// The microphones the system offers by name, as the program lists them (`recording/v1`); none, nothing
/// to choose from. It reads the system and opens nothing. One that fails, or does not answer, is an error.
pub fn microphones(program: &Path) -> io::Result<Vec<Listed>> {
    let watch = Watch::of(PROGRAM, None);
    let mut asked = crate::background::command(program)
        .arg("microphones")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .inspect_err(|error| watch.not_started(error))?;
    let given = Instant::now();
    let done = loop {
        if let Some(status) = asked.try_wait()? {
            break status;
        }
        if given.elapsed() > LISTED_WITHIN {
            watch.frozen();
            let _ = asked.kill();
            let _ = asked.wait();
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the program did not list the microphones"));
        }
        thread::sleep(Duration::from_millis(10));
    };
    let mut errors = Vec::new();
    let _ = asked.stderr.take().map(|mut said| said.read_to_end(&mut errors));
    watch.read(&errors, done);
    if !done.success() {
        return Err(io::Error::other("the program could not list the microphones"));
    }
    let Some(output) = asked.stdout.take() else {
        return Err(io::Error::other("the program could not be listened to"));
    };
    Ok(lines(output)
        .filter_map(|line| {
            let event: Value = serde_json::from_str(&line).ok()?;
            if event["event"] != "microphone" {
                return None;
            }
            let name = event["name"].as_str().filter(|name| !name.is_empty())?.to_string();
            let description = device(event["description"].as_str()?)?;
            Some(Listed { name, description })
        })
        .collect())
}

/// A recording in progress: the program, and what it says. Dropped, it stops nothing: the
/// program records on, and is stopped by a signal.
pub struct Recording {
    held: Held,
}

/// How the shell holds the program that records.
enum Held {
    /// Started here: its input and output are this shell's.
    Started {
        program: Child,
        input: ChildStdin,
        watch: Watch,
        /// Its error stream was read to its end.
        errors_read: Receiver<()>,
    },
    /// Found running, started by a Kitokey ended since: only a signal reaches it (#773).
    Found(Kept),
}

impl Recording {
    /// Starts the program that records, into a new session of this folder of sessions. What
    /// it says comes apart from the hold on it, so that one may listen while another stops
    /// it: it ends on `Stopped` or `Failed`, then closes.
    /// `microphone`: the one the user named (D74); none, Auto.
    pub fn start(program: &Path, sessions: &Path, microphone: Option<&str>) -> io::Result<(Self, Receiver<Said>)> {
        let (trace, making) = crate::log::making();
        let _making = making.enter();
        info!("shell.recording");
        let watch = Watch::of(PROGRAM, None);
        let mut program = crate::background::command(program)
            .arg("record")
            .arg(sessions)
            .args(microphone.into_iter().flat_map(|name| ["--microphone", name]))
            .env("KITOKEY_TRACE", &trace)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .inspect_err(|error| watch.not_started(error))
            .inspect_err(|error| error!(detail = %error, "shell.recording_failed"))?;
        let (input, output, errors) = (program.stdin.take(), program.stdout.take(), program.stderr.take());
        let (Some(input), Some(output), Some(errors)) = (input, output, errors) else {
            return Err(io::Error::other("the program that records could not be listened to"));
        };
        // Its error stream is read as it comes, so that it never fills: the last sentence is
        // what it says of a failure.
        let (heard, (all_read, errors_read)) = (watch.clone(), mpsc::channel());
        let complaint = thread::spawn(move || {
            let said = lines(errors).filter(|line| !heard.hears(line) && !line.trim().is_empty()).last();
            let _ = all_read.send(());
            said.unwrap_or_default()
        });
        let (tell, said) = mpsc::channel();
        let (making, sessions, speaks) = (making.clone(), sessions.to_path_buf(), watch.clone());
        thread::spawn(move || {
            let _making = making.enter();
            // Read to its end, so that the program is never held up. "stopped" is the last word:
            // whoever listens hears the end there, though the program may take its time to go.
            let mut tell = Some(tell);
            let mut levels = false;
            for event in lines(output).filter_map(|line| read(&line)) {
                speaks.spoke();
                // Its levels never cease while it records (`recording/v1`): from the first one on, a silence is a hang.
                if matches!(event, Said::Level(..)) && !std::mem::replace(&mut levels, true) {
                    speaks.speaks_within(crate::errors::frozen::RECORDS, || 0);
                }
                let last = matches!(event, Said::Stopped(..));
                match &event {
                    Said::Started(folder, ..) => info!(session = %crate::transcription::named(folder), "shell.recording_started"),
                    Said::Unavailable(source, why) => warn!(source = ?source, detail = %why, "shell.recording_unavailable"),
                    Said::Moved(source, _) => info!(source = ?source, "shell.recording_moved"),
                    Said::Lost(source) => warn!(source = ?source, "shell.recording_lost"),
                    Said::Stopped(_, seconds) => info!(seconds, "shell.recording_stopped"),
                    Said::MicrophoneGone => warn!("shell.recording_microphone_gone"),
                    Said::MicrophoneBack => info!("shell.recording_microphone_back"),
                    _ => {}
                }
                if let Some(listener) = if last { tell.take() } else { tell.clone() } {
                    let _ = listener.send(event);
                }
            }
            let Some(tell) = tell else { return };
            // Its output is closed and it never said "stopped": it failed, and its error stream
            // holds why once it has ended.
            let why = complaint.join().unwrap_or_default().trim().to_string();
            error!(detail = %crate::log::without(&why, Some(&sessions)), "shell.recording_failed");
            let _ = tell.send(Said::Failed(why));
        });
        Ok((
            Self {
                held: Held::Started {
                    program,
                    input,
                    watch,
                    errors_read,
                },
            },
            said,
        ))
    }

    /// Tells the program to stop: it writes its files whole, says `stopped`, and ends. One found
    /// running is told by a termination signal, which `recording/v1` makes the same order — once
    /// its number is still that program's.
    pub fn stop(&mut self) -> io::Result<()> {
        match &mut self.held {
            Held::Started { input, .. } => {
                input.write_all(b"stop\n")?;
                input.flush()
            }
            Held::Found(kept) if !kept.running() => Err(io::ErrorKind::NotFound.into()),
            #[cfg(unix)]
            Held::Found(kept) => {
                let id = libc::pid_t::try_from(kept.id).map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
                // SAFETY: a signal sent to a number checked to be the program kept, nothing else.
                match unsafe { libc::kill(id, libc::SIGTERM) } {
                    0 => Ok(()),
                    _ => Err(io::Error::last_os_error()),
                }
            }
            #[cfg(not(unix))]
            Held::Found(_) => Err(io::ErrorKind::Unsupported.into()),
        }
    }

    /// The program's number for the system: what stops a recording whose shell is gone.
    pub fn id(&self) -> u32 {
        match &self.held {
            Held::Started { program, .. } => program.id(),
            Held::Found(kept) => kept.id,
        }
    }

    /// Waits for the program to end, so that nothing of it is left in the system's table of
    /// programs: for whoever heard its output close. One found running is not this shell's to wait for.
    pub fn wait(self) {
        if let Held::Started {
            mut program,
            watch,
            errors_read,
            ..
        } = self.held
            && let Ok(status) = program.wait()
        {
            let _ = errors_read.recv_timeout(Duration::from_secs(1));
            watch.ended(status);
        }
    }

    /// Whether the program has ended.
    pub fn ended(&mut self) -> bool {
        match &mut self.held {
            Held::Started { program, .. } => !matches!(program.try_wait(), Ok(None)),
            Held::Found(kept) => !kept.running(),
        }
    }
}

/// What the shell keeps of the recording it runs, beside its settings, so that a Kitokey started
/// again after its shell was ended finds the recording left running (#773): the program's number,
/// when the system started it — with the number, no other program can be it —, and its session.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Kept {
    pub id: u32,
    pub since: u64,
    pub folder: PathBuf,
}

impl Kept {
    /// What is kept of a program running now, recording this session: none where the system does
    /// not say when a program started — all but Linux —, or once the program is gone.
    pub fn of(id: u32, folder: &Path) -> Option<Self> {
        Some(Self {
            id,
            since: since(id)?,
            folder: folder.to_path_buf(),
        })
    }

    fn running(&self) -> bool {
        since(self.id) == Some(self.since)
    }
}

/// Keeps it whole: a file beside, renamed over it.
pub fn keep(file: &Path, kept: &Kept) -> io::Result<()> {
    let part = file.with_extension("part");
    fs::write(&part, serde_json::to_vec(kept)?)?;
    fs::rename(&part, file)
}

/// Keeps nothing: the recording ended. Nothing kept already is no failure.
pub fn forget(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// When the system started this program, in its ticks since it booted (`/proc/<id>/stat`, the 22nd
/// field): none when it is gone, or ended and not yet waited for, or where there is no `/proc`.
pub fn since(id: u32) -> Option<u64> {
    let stat = fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
    // After the program's name, in parentheses that may hold anything: its state, then the fields.
    let mut fields = stat.get(stat.rfind(')')? + 1..)?.split_whitespace();
    if matches!(fields.next()?, "Z" | "X" | "x") {
        return None;
    }
    fields.nth(18)?.parse().ok()
}

/// A recording found running, left by a Kitokey ended before this one (#773).
pub struct Found {
    pub recording: Recording,
    /// What it says from now: only its end, `Stopped` or `Failed` — its output went with the shell
    /// that read it.
    pub said: Receiver<Said>,
    pub folder: PathBuf,
    /// Its `session.json` says `stopped` already: it was told to stop, and is ending.
    pub stopping: bool,
    /// How long it has recorded, from its session's start.
    pub seconds: f64,
}

/// How often a recording found is looked at, to know it ended: no output says it.
const LOOKED_AT_EVERY: Duration = Duration::from_millis(200);

/// The recording a Kitokey ended before this one left running, as `file` keeps it — or none:
/// nothing kept, a file that cannot be read or does not read, a program gone or another under its
/// number. What finds nothing is removed — what cannot be read, a file or a folder in its place, is set
/// aside as `<file>.unreadable-<now>`, never deleted: nothing is left to find.
/// `now`: seconds since 1970.
pub fn find(file: &Path, now: i64) -> Option<Found> {
    let text = match fs::read(file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        // Not readable — no permission, or a folder in its place —: set aside, never deleted (it may
        // not be the shell's), so that the next `keep` works.
        Err(error) => {
            let aside = file.with_file_name(format!(
                "{}.unreadable-{now}",
                file.file_name().unwrap_or_default().to_string_lossy()
            ));
            let name = aside.file_name().unwrap_or_default().to_string_lossy().to_string();
            match fs::rename(file, &aside) {
                Ok(()) => warn!(kind = ?error.kind(), aside = %name, "shell.recording_unread"),
                Err(moved) => warn!(kind = ?error.kind(), not_set_aside = ?moved.kind(), "shell.recording_unread"),
            }
            return None;
        }
    };
    let kept = match serde_json::from_slice::<Kept>(&text) {
        Ok(kept) if kept.running() => kept,
        Ok(_) => {
            info!("shell.recording_gone");
            let _ = forget(file);
            return None;
        }
        Err(_) => {
            warn!("shell.recording_unread");
            let _ = forget(file);
            return None;
        }
    };
    let (started, stopped) = times(&kept.folder);
    let seconds = started.map_or(0.0, |started| now.saturating_sub(started).max(0) as f64);
    let (tell, said) = mpsc::channel();
    let watched = kept.clone();
    thread::spawn(move || {
        while watched.running() {
            thread::sleep(LOOKED_AT_EVERY);
        }
        // Ended: stopped, its files whole, when its session says so (`session-audio`); else not.
        let _ = tell.send(match times(&watched.folder) {
            (Some(started), Some(stopped)) => {
                info!("shell.recording_stopped");
                Said::Stopped(watched.folder.clone(), stopped.saturating_sub(started).max(0) as f64)
            }
            _ => {
                error!("shell.recording_failed");
                Said::Failed(String::new())
            }
        });
    });
    Some(Found {
        folder: kept.folder.clone(),
        recording: Recording { held: Held::Found(kept) },
        said,
        stopping: stopped.is_some(),
        seconds,
    })
}

/// When a session started and stopped, as its `session.json` says, in seconds since 1970.
fn times(folder: &Path) -> (Option<i64>, Option<i64>) {
    let session: Option<Value> = fs::read(folder.join("session.json"))
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok());
    let at = |field: &str| session.as_ref()?.get(field)?.as_str().and_then(crate::sessions::instant);
    (at("started"), at("stopped"))
}
