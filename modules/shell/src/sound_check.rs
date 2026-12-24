//! « Vérifier le son » (D88): the program that records, asked only to listen (`contracts/recording/v1`,
//! *Listening*) while the panel shows — each source's device and level, whether the microphone is a
//! Bluetooth headset's, and whether a test sound played was heard on the meeting's side. Nothing is
//! recorded; the microphone is open only between `start` and `stop`.

use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use serde_json::Value;

use crate::{
    errors::Watch,
    recording::{self, ABOVE_SILENCE, Said, Source},
};

/// What the panel shows, as the program last said it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Heard {
    /// Each side's device, the microphone then the meeting's: none until named.
    pub devices: [Option<String>; 2],
    /// Each side said it could not be opened.
    pub unavailable: [bool; 2],
    /// How loud each side is now, from 0 to 1.
    pub levels: [f32; 2],
    /// capture said the microphone listened to is a Bluetooth headset's — it may switch to its call
    /// profile while the panel shows; false when it said not, or nothing: not known.
    pub headset: bool,
    /// Whether the meeting's side rose above silence since a test sound was asked; none, none asked.
    pub test: Option<bool>,
    /// The program ended: on its own, it could not listen.
    pub ended: bool,
    /// It ended in failure: its last sentence, for the log — the panel says its own.
    #[serde(skip)]
    pub failed: Option<String>,
}

#[derive(Default)]
struct State {
    heard: Heard,
    /// The meeting's side's loudest since the test sound was asked.
    peak: Option<f32>,
    /// The last line of its error stream, so far.
    complaint: Option<String>,
    /// Its output and its error stream were read to their end.
    read: bool,
    /// When the program was first seen ended.
    gone: Option<Instant>,
}

/// The program listening, for as long as the panel shows.
pub struct SoundCheck {
    program: Mutex<Child>,
    watch: Watch,
    input: Option<ChildStdin>,
    state: Arc<Mutex<State>>,
}

/// How long the program is given to stop once told, before it is killed: `recording/v1` promises one second.
const STOPS_WITHIN: Duration = Duration::from_secs(1);

/// How long an ended program's streams are waited for: another process may have inherited them, and keep them open.
const READ_WITHIN: Duration = Duration::from_secs(1);

impl SoundCheck {
    /// Starts the program listening — the microphone the user chose, or none for Auto. What it says is
    /// read on a thread of its own, to its end.
    pub fn start(program: &Path, microphone: Option<&str>) -> std::io::Result<Self> {
        let watch = Watch::of(recording::PROGRAM, None);
        let mut program = crate::background::command(program)
            .arg("listen")
            .args(microphone.into_iter().flat_map(|name| ["--microphone", name]))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .inspect_err(|error| watch.not_started(error))?;
        let (output, errors) = (program.stdout.take(), program.stderr.take());
        let (Some(output), Some(errors)) = (output, errors) else {
            let _ = program.kill();
            let _ = program.wait();
            return Err(std::io::Error::other("the program could not be listened to"));
        };
        let input = program.stdin.take();
        let state = Arc::new(Mutex::new(State::default()));
        // Its error stream read as it comes, so that it never fills: the last line is its sentence.
        let (told, watched) = (state.clone(), watch.clone());
        let complaint = thread::spawn(move || {
            let lines = BufReader::new(errors).lines().map_while(Result::ok);
            for line in lines.filter(|line| !watched.hears(line) && !line.trim().is_empty()) {
                told.lock().unwrap().complaint = Some(line);
            }
        });
        let told = state.clone();
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                heard(&mut told.lock().unwrap(), &line);
            }
            let _ = complaint.join();
            told.lock().unwrap().read = true;
        });
        Ok(Self {
            program: Mutex::new(program),
            watch,
            input,
            state,
        })
    }

    /// What the panel shows now. The program is said ended once all it said is read: its sentence is
    /// its last word, read on another thread than the one that sees it end (#916).
    pub fn now(&self) -> Heard {
        let ended = self.program.lock().unwrap().try_wait().ok().flatten();
        let mut state = self.state.lock().unwrap();
        if let Some(status) = ended
            && !state.heard.ended
            && (state.gone.get_or_insert_with(Instant::now).elapsed() > READ_WITHIN || state.read)
        {
            state.heard.ended = true;
            self.watch.ended(status);
            if !status.success() {
                let said = state.complaint.clone().unwrap_or_default();
                tracing::warn!(detail = %said, "shell.sound_check_failed");
                state.heard.failed = Some(said);
            }
        }
        Heard {
            test: state.peak.map(|peak| peak > ABOVE_SILENCE),
            ..state.heard.clone()
        }
    }

    /// A test sound is about to play: the meeting's side is listened to for it from now on.
    pub fn mark(&self) {
        self.state.lock().unwrap().peak = Some(0.0);
    }

    /// Tells the program to stop, and waits for it to end — killed past a second: once this returns,
    /// nothing of it is open.
    pub fn stop(mut self) {
        if let Some(mut input) = self.input.take() {
            let _ = input.write_all(b"stop\n").and_then(|()| input.flush());
        }
        let program = self.program.get_mut().unwrap();
        let told = Instant::now();
        while matches!(program.try_wait(), Ok(None)) && told.elapsed() < STOPS_WITHIN {
            thread::sleep(Duration::from_millis(10));
        }
        if matches!(program.try_wait(), Ok(None)) {
            tracing::warn!("shell.sound_check_killed");
            self.watch.stopped();
            let _ = program.kill();
        }
        if let Ok(status) = program.wait() {
            // What it said last is read first: where it stopped is on its error stream.
            let ended = Instant::now();
            while !self.state.lock().unwrap().read && ended.elapsed() < READ_WITHIN {
                thread::sleep(Duration::from_millis(5));
            }
            self.watch.ended(status);
        }
    }
}

/// One line of the program, as `recording/v1` says it; anything else passed over.
fn heard(state: &mut State, line: &str) {
    let side = |source: Source| usize::from(source == Source::Others);
    match recording::read(line) {
        Some(Said::Moved(source, name)) => {
            let index = side(source);
            state.heard.devices[index] = name;
            state.heard.unavailable[index] = false;
            // Only the microphone's first `device` says it; absent — on a later one — it is not known
            // (`recording/v1`), and the panel says nothing of a headset. `others`' is never read.
            if source == Source::Me {
                let said = serde_json::from_str::<Value>(line)
                    .ok()
                    .and_then(|event| event["headset"].as_bool());
                state.heard.headset = said == Some(true);
            }
        }
        Some(Said::Lost(source)) => state.heard.devices[side(source)] = None,
        Some(Said::Unavailable(source, _)) => state.heard.unavailable[side(source)] = true,
        Some(Said::Level(source, level)) => {
            state.heard.levels[side(source)] = level;
            if source == Source::Others
                && let Some(peak) = &mut state.peak
            {
                *peak = peak.max(level);
            }
        }
        _ => {}
    }
}

/// The one listening the panel holds: whose window asked for it, and when the panel last asked what it
/// hears — a panel that stops asking is gone, and so is its window's listening.
#[derive(Default)]
pub struct Slot {
    held: Option<(SoundCheck, Instant, String)>,
    /// Counted at each opening and each close: an opening that finds it moved while its program
    /// started was closed meanwhile.
    generation: u64,
}

/// Why no listening opened: a recording runs — never both (ADR-0015's amendment) —, or the program
/// could not be started.
#[derive(Debug)]
pub enum Refused {
    Recording,
    NotStarted(String),
    /// The panel closed while it started: the listening started meanwhile is stopped, never kept.
    Closed,
}

impl Slot {
    pub fn is_open(&self) -> bool {
        self.held.is_some()
    }

    /// What the panel shows now; the panel is there to ask.
    pub fn asked(&mut self) -> Option<Heard> {
        let (check, asked, _) = self.held.as_mut()?;
        *asked = Instant::now();
        Some(check.now())
    }

    /// A test sound is about to play: listened to for, and allowed — but while a call holds a
    /// microphone (`call_held`), where it would reach the call through the speakers, and when nothing
    /// listens (D88). Whether it may play.
    pub fn mark(&self, call_held: bool) -> bool {
        match &self.held {
            Some((check, ..)) if !call_held => {
                check.mark();
                true
            }
            _ => false,
        }
    }

    /// The listening taken out, to be stopped: the panel closed, or a recording starting.
    pub fn take(&mut self) -> Option<SoundCheck> {
        // A close that lands while a listening starts wins over it (`open`).
        self.generation += 1;
        self.held.take().map(|(check, ..)| check)
    }

    /// The listening of a panel that has not asked for `unasked`, taken out to be stopped.
    pub fn abandoned(&mut self, unasked: Duration) -> Option<SoundCheck> {
        if self.held.as_ref()?.1.elapsed() > unasked {
            self.take()
        } else {
            None
        }
    }

    /// The listening the window `label` opened, taken out to be stopped: that window is gone.
    pub fn of_window(&mut self, label: &str) -> Option<SoundCheck> {
        if self.held.as_ref()?.2 == label { self.take() } else { None }
    }
}

/// Opens a listening for the window `label`, unless a recording runs. The recording's lock is held
/// from the look to the listening stored — the order `start_recording` takes them in, so neither waits
/// on the other for ever —: a recording asked meanwhile waits, then finds it to stop. The one it
/// replaces is returned, to be stopped.
pub fn open<R>(
    recording: &Mutex<Option<R>>,
    slot: &Mutex<Slot>,
    label: &str,
    start: impl FnOnce() -> std::io::Result<SoundCheck>,
) -> Result<Option<SoundCheck>, Refused> {
    let recording = recording.lock().unwrap();
    if recording.is_some() {
        return Err(Refused::Recording);
    }
    let ticket = {
        let mut slot = slot.lock().unwrap();
        slot.generation += 1;
        slot.generation
    };
    let started = start().map_err(|error| Refused::NotStarted(error.to_string()))?;
    let mut held = slot.lock().unwrap();
    if held.generation != ticket {
        // Closed while it started: stopped here, never kept for the watchdog to find.
        drop(held);
        drop(recording);
        started.stop();
        return Err(Refused::Closed);
    }
    let before = held.held.replace((started, Instant::now(), label.to_string()));
    drop(held);
    drop(recording);
    Ok(before.map(|(check, ..)| check))
}
