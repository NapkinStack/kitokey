//! The voices step, started by the shell (ADR-0023, D200): the number of voices a person gives is
//! kept in the meeting's `voices.json` (`voices/v1`) with its hint alone; once the transcript is
//! complete, `kitokey-voices` is started on the meeting with the registry's first model, as the
//! shell starts transcription (ADR-0013), and reads that hint. A number given while it runs stops
//! it and starts it again; given later, it runs again on the same audio — never a transcription.
//! Nothing waits for it: the minutes start as they did. A segment's voice is read in the order
//! `voices/v1` sets: a person's word in the transcript, then this file when it was made on that
//! transcript, then none.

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
    time::{Duration, Instant},
};

use serde_json::Value;
use tracing::{error, info};

use crate::{
    confidential, correction,
    errors::Watch,
    meeting_models::Step,
    model::{self, Published},
    providers,
    registry::Voices,
    summarising::{self, Cause},
    transcription::{self, Refused, cancel, last_line, named},
    voices::TRANSCRIPT,
};

/// The step's file, in the meeting's folder (`voices/v1`).
pub const FILE: &str = "voices.json";

/// The step's program, beside Kitokey's.
pub const PROGRAM: &str = "kitokey-voices";

/// This computer's engine, as `voices.json` names it; any other name there is a service's host.
const HERE: &str = "sherpa-onnx";

/// What the step is started with: the model's two files where they are kept, and its threshold.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub segmentation: PathBuf,
    pub embedding: PathBuf,
    pub threshold: f64,
}

/// A service that tells the voices (D239), as `kitokey-voices --provider` asks it; its key goes to the program's
/// environment alone.
#[derive(Clone, PartialEq)]
pub struct Service {
    pub provider: String,
    pub model: String,
    pub key: Option<String>,
}

/// Never its key: a `{:?}` in a log says whether there is one.
impl std::fmt::Debug for Service {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(to, "Service({}, {}, key: {})", self.provider, self.model, self.key.is_some())
    }
}

/// Who tells a meeting's voices: the model on this computer, or a service.
#[derive(Debug, Clone, PartialEq)]
pub enum Teller {
    Here(Model),
    Service(Service),
}

/// The keyring's account of a voices service's key: apart from the transcription's and the minutes' (ADR-0013).
pub fn key_account(host: &str) -> String {
    format!("voices {host}")
}

/// A service named to tell the voices, checked before anything is saved, as one named to hear is: its address in https
/// too, but this computer's.
pub fn service_named(provider: &str, model: &str, agreed: bool) -> Result<(String, Option<String>), Refused> {
    let provider = provider.trim();
    let https = provider.get(..8).is_some_and(|scheme| scheme.eq_ignore_ascii_case("https://"));
    if !https && !providers::local(provider) {
        return Err(Refused::InClear);
    }
    transcription::service_named(provider, model, agreed)
}

/// The address of the settings' service, once its host is agreed to or is this computer's (ADR-0013).
pub fn agreed(settings: &crate::settings::Settings) -> Option<&str> {
    let provider = settings.voices_provider.as_deref()?;
    let host = providers::host(provider)?;
    (providers::local(provider) || settings.voices_agreed.as_ref() == Some(&host)).then_some(provider)
}

/// The service that tells this meeting's voices, its key still to be read: the settings', agreed to — none for a
/// meeting said confidential, whatever they chose (D60).
pub fn service(settings: &crate::settings::Settings, folder: &Path) -> Option<Service> {
    let (provider, model) = agreed(settings).zip(settings.voices_model.as_ref())?;
    (!confidential::marked(folder)).then(|| Service {
        provider: provider.into(),
        model: model.clone(),
        key: None,
    })
}

/// Who tells one meeting's voices in place of Settings' choice, as its page said (D239, D254).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Own {
    /// This computer.
    Here,
    /// A service kept for a meeting (D250), by its address.
    Kept(String),
}

/// The service that tells this meeting's voices, its `own` choice first: one kept only while it is, and agreed to for
/// this meeting; forgotten since, Settings' again.
pub fn service_of(settings: &crate::settings::Settings, folder: &Path, own: Option<&Own>) -> Option<Service> {
    let address = match own {
        Some(Own::Here) => return None,
        Some(Own::Kept(address)) => address,
        None => return service(settings, folder),
    };
    let meeting = folder.file_name().unwrap_or_default().to_string_lossy();
    let mut kept = settings.meeting_services.iter();
    let Some(one) = kept.find(|one| one.step == Step::Voices && one.address == *address && one.agreed(&meeting)) else {
        return service(settings, folder);
    };
    (!confidential::marked(folder)).then(|| Service {
        provider: one.address.clone(),
        model: one.model.clone(),
        key: None,
    })
}

/// The sound a service told the voices of, as `voices.json` names it: this computer's engine names itself.
pub fn left(folder: &Path) -> Option<confidential::Left> {
    let kept = kept_file(folder)?;
    let host = kept["engine"]
        .as_str()
        .filter(|engine| !engine.trim().is_empty() && *engine != HERE)?;
    (!providers::local(&format!("http://{host}"))).then(|| confidential::Left {
        what: confidential::What::Sound,
        host: host.into(),
    })
}

/// Why a meeting's voices were not told, for its page: the cause when the program named one this version knows, and
/// the service's host — none on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failed {
    pub host: Option<String>,
    pub cause: Option<Cause>,
}

/// How a run of the step ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Told {
    /// `voices.json` made.
    Made,
    /// Stopped by a number given again, or by Kitokey quitting: no failure.
    Stopped,
    /// Ended without making it: its last line on the error stream.
    Failed(String),
}

/// The step's model when both its files are in `models`: none is fetched here, only on the person's click (#1795).
pub fn here(voices: &Voices, models: &Path) -> Option<Model> {
    let kept = |published: &Published| Some(models.join(model::file(published))).filter(|file| file.is_file());
    Some(Model {
        segmentation: kept(&voices.segmentation)?,
        embedding: kept(&voices.embedding)?,
        threshold: voices.threshold,
    })
}

/// The model the next voices are told with: the list's, or until both its files are here one that `left` the list (D241).
pub fn serving(voices: &Voices, left: &[Voices], models: &Path) -> Option<Model> {
    here(voices, models).or_else(|| left.iter().find_map(|voices| here(voices, models)))
}

/// The files still in `models` of the entries that `left` the list, each entry's together, each file once; one the
/// list's own entry names too has not left (D241).
pub fn gone(voices: &Voices, left: &[Voices], models: &Path) -> Vec<Vec<String>> {
    let mut seen = vec![model::file(&voices.segmentation), model::file(&voices.embedding)];
    let mut found = Vec::new();
    for voices in left {
        let mut files = Vec::new();
        for file in [&voices.segmentation, &voices.embedding].map(model::file) {
            if !seen.contains(&file) && models.join(file).is_file() {
                seen.push(file);
                files.push(file.to_owned());
            }
        }
        if !files.is_empty() {
            found.push(files);
        }
    }
    found
}

/// What a meeting's page offers while the step's two files are not both here (#1795).
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Offer {
    pub state: Offered,
    /// The bytes still to come of the files not here: what the button says.
    pub missing: u64,
    /// How far both files came, as one, of `bytes`: what its progress says.
    pub held: u64,
    pub bytes: u64,
    /// Why the last fetch failed and what to do, in the user's language.
    pub said: Option<String>,
}

/// Where the fetch of the step's files is: not asked, asked while another model comes, on its way, or failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Offered {
    Offer,
    Waiting,
    Coming,
    Failed,
}

/// The offer of the step's files, none once both are in `models`. `queued`: one of them is asked for and not ended;
/// `on`: the fetch that runs, its file, its bytes come and its whole; `failed`: why the last one of theirs failed.
/// Between the two files no fetch runs: it is still on its way.
pub fn offer(voices: &Voices, models: &Path, queued: bool, on: Option<&(String, u64, u64)>, failed: Option<String>) -> Option<Offer> {
    let files = [&voices.segmentation, &voices.embedding];
    let bytes = files.iter().map(|file| file.bytes).sum();
    let away: Vec<_> = files.into_iter().filter(|file| !models.join(model::file(file)).is_file()).collect();
    if away.is_empty() {
        return None;
    }
    let missing = away.iter().map(|file| file.bytes).sum();
    // Of a file in its place since `on` was read, its bytes are counted as here, never twice.
    let come = on
        .filter(|(file, ..)| away.iter().any(|published| model::file(published) == file))
        .map(|(_, held, _)| *held);
    let state = match (come, on, &failed) {
        (Some(_), ..) => Offered::Coming,
        (None, None, _) if queued => Offered::Coming,
        (None, Some(_), _) if queued => Offered::Waiting,
        (None, _, Some(_)) => Offered::Failed,
        _ => Offered::Offer,
    };
    Some(Offer {
        state,
        missing,
        held: bytes - missing + come.unwrap_or(0),
        bytes,
        said: failed.filter(|_| state == Offered::Failed),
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

/// When the voices told on the transcript as it stands were made: they are known by it (D255); none told, none.
pub fn told_at(folder: &Path) -> Option<String> {
    told(folder)
        .then(|| kept_file(folder)?["made"].as_str().map(str::to_string))
        .flatten()
}

/// What told the voices of the transcript as it stands, as the step named it.
pub fn model(folder: &Path) -> Option<String> {
    let kept = kept_file(folder).filter(|_| told(folder))?;
    kept["model"].as_str().map(str::to_string)
}

/// The number of voices kept for the meeting, given by the person.
pub fn hint(folder: &Path) -> Option<u32> {
    kept_file(folder)?["hint"].as_u64().and_then(|hint| u32::try_from(hint).ok())
}

/// Whether a meeting's voices are still to be made: its number kept, asked for it, none made on this transcript.
pub fn waits(folder: &Path, on: bool) -> bool {
    asked(folder, on) && hint(folder).is_some() && !told(folder)
}

/// Whether a meeting's voices are told with nothing pressed now: those never told; told on another transcript, only once
/// `asked` for before their files were here (D263).
pub fn left_to_tell(folder: &Path, on: bool, asked: bool) -> bool {
    waits(folder, on) && (asked || stage(folder, on) != Stage::Stale)
}

/// Where a meeting's voices stand on its transcript as it is, for the row of its steps (D263).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Todo,
    Done,
    /// Told on another transcript (`aligned_on`, voices/v1): a reader no longer reads them.
    Stale,
    /// Nobody to tell apart: one person on the call, or none heard there.
    Alone,
    Off,
}

/// A meeting's `Stage`, read from its files alone; `on`: the step on in Settings.
pub fn stage(folder: &Path, on: bool) -> Stage {
    if hint(folder) == Some(1) || (complete(folder) && !heard_remote(folder)) {
        Stage::Alone
    } else if told(folder) {
        Stage::Done
    } else if !on {
        Stage::Off
    } else if kept_file(folder).is_some_and(|kept| kept.get("told").is_some()) {
        Stage::Stale
    } else {
        Stage::Todo
    }
}

/// The number of voices the call's lines show, when the step told another number than the one given, on the lines too, and
/// the lines, a person's corrections in them, still show another (D239, ADR-0023): a correction alone never says it
/// (#2040). Someone who hardly spoke may have no line, and is then not counted.
pub fn told_other(folder: &Path) -> Option<usize> {
    let given = hint(folder).filter(|_| told(folder))? as usize;
    let kept = kept_file(folder)?;
    let voices = kept["told"].as_array()?.iter().filter_map(|entry| entry["voice"].as_str());
    if voices.collect::<HashSet<_>>().len() == given {
        return None;
    }
    let crate::meeting::Read::Present(shown) = shown(folder) else {
        return None;
    };
    let read = Read::of(folder);
    let call = || shown.segments.iter().filter(|segment| segment.track == "remote");
    let told: HashSet<&str> = call().filter_map(|segment| read.told(&segment.track, segment.start)).collect();
    let voices: HashSet<&str> = call().filter_map(|segment| segment.voice.as_deref()).collect();
    let another = |voices: &HashSet<&str>| !voices.is_empty() && voices.len() != given;
    (another(&told) && another(&voices)).then_some(voices.len())
}

/// Keeps the number of voices given, alone: the voices made before, on another number, are no
/// longer this meeting's. Written beside then renamed.
pub fn keep(folder: &Path, hint: u32) -> io::Result<()> {
    let kept = serde_json::json!({"contract": "voices/v1", "hint": hint});
    correction::replace(&folder.join(FILE), &format!("{kept}\n"))
}

/// Why a complete transcript's voices cannot be told (D254).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Untold {
    /// The step is off in Settings.
    Off,
    /// A transcript made before `made` was written: nothing to tie the voices to.
    Old,
    /// No segment on the call's track.
    Alone,
}

/// The one reason why the voices of a complete transcript cannot be told, what nothing mends first; none when they can,
/// or while it is not complete.
pub fn untold(folder: &Path, on: bool) -> Option<Untold> {
    if !complete(folder) {
        None
    } else if !heard_remote(folder) {
        Some(Untold::Alone)
    } else if !on {
        Some(Untold::Off)
    } else if made_of(&lines(folder)).is_none() {
        Some(Untold::Old)
    } else {
        None
    }
}

/// Whether the number is asked for this meeting (ADR-0023): the step on, a complete transcript
/// with a `made` to tie the voices to, and a segment on the call's track.
pub fn asked(folder: &Path, on: bool) -> bool {
    complete(folder) && untold(folder, on).is_none()
}

/// Whether a segment is on the call's track.
fn heard_remote(folder: &Path) -> bool {
    lines(folder)
        .iter()
        .any(|line| line["type"] == "segment" && track_of(line) == "remote")
}

/// Whether the transcript is complete, made or not.
fn complete(folder: &Path) -> bool {
    lines(folder).iter().any(|line| line["type"] == "complete")
}

/// A meeting's voices, read in `voices/v1`'s order.
pub struct Read {
    /// None: a voice the person says is not known (`transcript/v1`).
    given: HashMap<(String, i64), Option<String>>,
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
                let voice = segment["voice"].as_str().map(str::to_string);
                Some(((track_of(segment).to_string(), at(segment["start"].as_f64()?)), voice))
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
        match self.given.get(&key) {
            Some(given) => given.clone(),
            None => self.told.get(&key).cloned(),
        }
    }

    /// The voice the step told of that segment, whoever named it since.
    pub fn told(&self, track: &str, start: f64) -> Option<&str> {
        self.told.get(&(track.to_string(), at(start))).map(String::as_str)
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
    /// The address of the service that tells them, none on this computer.
    service: Option<String>,
}

impl Run {
    fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        cancel(&self.program);
    }
}

/// The host of a `sending` line: the call's sound begins to leave.
fn sending(line: &str) -> Option<String> {
    let value: Value = serde_json::from_str(line).ok()?;
    (value["event"] == "sending").then(|| value["engine"].as_str().map(str::to_string))?
}

/// The voices steps running, one at most per meeting.
pub struct Steps {
    program: PathBuf,
    running: Mutex<HashMap<PathBuf, Run>>,
    /// How many times each meeting's voices were made since the start, or a service failed to tell them: its page,
    /// drawn before, is drawn again.
    made: Arc<Mutex<HashMap<PathBuf, u64>>>,
    /// The hosts each meeting's sound began to leave to since the start, as the program's `sending` says them.
    sent: Arc<Mutex<HashMap<PathBuf, String>>>,
    /// Why each meeting's voices were not told, until its step starts again.
    failed: Arc<Mutex<HashMap<PathBuf, Failed>>>,
    /// The service Settings chose, by its address, and the meetings a gesture was made on since, each for the service it
    /// was made for (D239, D254): in memory alone, so that nothing leaves unasked once Kitokey is started again.
    gestures: Mutex<(Option<String>, HashMap<PathBuf, String>)>,
    /// Kitokey is quitting: none starts any more.
    ended: AtomicBool,
}

impl Steps {
    pub fn new(program: PathBuf) -> Steps {
        Steps {
            program,
            running: Mutex::new(HashMap::new()),
            made: Arc::default(),
            sent: Arc::default(),
            failed: Arc::default(),
            gestures: Mutex::default(),
            ended: AtomicBool::new(false),
        }
    }

    /// The service Settings chose, by its address, none on this computer: another than before, the gestures made until now no
    /// longer count.
    pub fn chosen(&self, service: Option<&str>) {
        let mut gestures = self.gestures.lock().unwrap();
        if gestures.0.as_deref() != service {
            *gestures = (service.map(str::to_string), HashMap::new());
        }
    }

    /// A gesture made on the meeting for `service`, the one that tells its voices, none on this computer: a number given, its transcript made again, « try again ».
    /// It counts for one run; the failure before it is no longer said. Made while the meeting is confidential, it is for
    /// this computer alone: it counts for no service once the meeting no longer is.
    pub fn gesture(&self, folder: &Path, service: Option<&str>) {
        self.failed.lock().unwrap().remove(folder);
        // Read under the lock `withdrawn` removes it under: said confidential right after, it goes there.
        let mut gestures = self.gestures.lock().unwrap();
        match service.filter(|_| !confidential::marked(folder)) {
            Some(service) => gestures.1.insert(folder.to_path_buf(), service.into()),
            None => gestures.1.remove(folder),
        };
    }

    /// The making a gesture was for never came, cancelled or failed: it no longer counts, a run begun goes on.
    pub fn forgotten(&self, folder: &Path) {
        self.gestures.lock().unwrap().1.remove(folder);
    }

    /// Whether a gesture still counts for the meeting, with this service.
    fn gestured(&self, folder: &Path, service: &str) -> bool {
        self.gestures
            .lock()
            .unwrap()
            .1
            .get(folder)
            .is_some_and(|made_for| made_for == service)
    }

    /// The host the meeting's sound began to leave to since the start.
    pub fn sent(&self, folder: &Path) -> Option<String> {
        self.sent.lock().unwrap().get(folder).cloned()
    }

    /// Why the meeting's voices were not told, its step not started since.
    pub fn failed(&self, folder: &Path) -> Option<Failed> {
        self.failed.lock().unwrap().get(folder).cloned()
    }

    /// The meetings whose voices were not told, their step not started since: their pages say so (D263).
    pub fn failures(&self) -> Vec<PathBuf> {
        self.failed.lock().unwrap().keys().cloned().collect()
    }

    /// The meeting said confidential: a service's run on it stopped at once, its connection closed with it. Whether one
    /// was; the voices are then still to be told here. The gesture goes under the lock a start reads it under: one not
    /// registered yet is refused there.
    pub fn withdrawn(&self, folder: &Path) -> bool {
        let mut running = self.running.lock().unwrap();
        self.forgotten(folder);
        if !running.get(folder).is_some_and(|run| run.service.is_some()) {
            return false;
        }
        let run = running.remove(folder).expect("read under the same lock");
        let on = run.program.lock().is_ok_and(|mut child| matches!(child.try_wait(), Ok(None)));
        run.stop();
        on
    }

    /// A number of voices given by the person: kept, and once the transcript is complete, the
    /// step started with it — the one running stopped first. Nothing when the number is not asked.
    /// Without a model (its files are not here), the number is kept and nothing starts.
    pub fn given(&self, folder: &Path, hint: u32, teller: Option<&Teller>, on: bool) -> io::Result<Option<Receiver<Told>>> {
        let complete = complete(folder);
        if !on || hint == 0 || (complete && !asked(folder, on)) {
            return Ok(None);
        }
        if !complete && !heard_remote(folder) {
            return Ok(None);
        }
        // The run on the number before stopped first: it would write over the number given. The gesture it used is this
        // number's, unless one was made for another service since: two numbers given at once are one gesture.
        let mut running = self.running.lock().unwrap();
        if let Some(run) = running.remove(folder) {
            run.stop();
            if let Some(service) = run.service {
                self.gestures.lock().unwrap().1.entry(folder.to_path_buf()).or_insert(service);
            }
        }
        drop(running);
        keep(folder, hint)?;
        match teller {
            Some(teller) if complete => self.start(folder, teller),
            _ => Ok(None),
        }
    }

    /// A transcript written: the step started when a number is kept and its voices are not made on
    /// this transcript yet. By a service, only on a gesture made since it was chosen (D239). Never waited for.
    pub fn written(&self, folder: &Path, teller: &Teller, on: bool) -> io::Result<Option<Receiver<Told>>> {
        if !waits(folder, on) {
            return Ok(None);
        }
        self.start(folder, teller)
    }

    /// The step started by whoever `teller` reads, with the number given or the one kept. A service refused at its
    /// start, the meeting said confidential or to be told here since it was read: read again, this computer tells them.
    pub fn told_by(
        &self,
        folder: &Path,
        given: Option<u32>,
        teller: impl Fn() -> Option<Teller>,
        on: bool,
    ) -> io::Result<Option<Receiver<Told>>> {
        let read = teller();
        let started = match (given, &read) {
            (Some(hint), _) => self.given(folder, hint, read.as_ref(), on)?,
            (None, Some(teller)) => self.written(folder, teller, on)?,
            (None, None) => None,
        };
        if started.is_none()
            && matches!(read, Some(Teller::Service(_)))
            && let Some(here @ Teller::Here(_)) = teller()
        {
            return self.written(folder, &here, on);
        }
        Ok(started)
    }

    /// Whether `teller` may start on the meeting with no word asked: always on this computer.
    pub fn may(&self, folder: &Path, teller: &Teller) -> bool {
        match teller {
            Teller::Here(_) => true,
            Teller::Service(service) => self.gestured(folder, &service.provider),
        }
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

    /// How many times each meeting's voices were made since the start, or a service failed to tell them.
    pub fn made(&self) -> HashMap<PathBuf, u64> {
        self.made.lock().unwrap().clone()
    }

    /// Stops every run and starts no other: Kitokey is quitting. What is kept is the number; the step runs at the
    /// next start.
    pub fn end(&self) {
        let mut running = self.running.lock().unwrap();
        self.ended.store(true, Ordering::SeqCst);
        for (_, run) in running.drain() {
            run.stop();
        }
    }

    fn start(&self, folder: &Path, teller: &Teller) -> io::Result<Option<Receiver<Told>>> {
        let mut running = self.running.lock().unwrap();
        if self.ended.load(Ordering::SeqCst) {
            return Ok(None);
        }
        // Read again under the lock `withdrawn` takes: said confidential, or another service chosen, since the teller
        // was read, nothing leaves.
        if matches!(teller, Teller::Service(_)) && (confidential::marked(folder) || !self.may(folder, teller)) {
            info!(session = %named(folder), "shell.voices_not_sent");
            return Ok(None);
        }
        if let Some(run) = running.remove(folder) {
            run.stop();
        }
        let (trace, making) = crate::log::making();
        let _making = making.enter();
        let mut command = crate::background::command(&self.program);
        command.arg(folder).env("KITOKEY_TRACE", &trace).env_remove("KITOKEY_PROVIDER_KEY");
        let (host, service, model) = match teller {
            Teller::Here(model) => {
                command.arg("--segmentation").arg(&model.segmentation);
                command.arg("--embedding").arg(&model.embedding);
                command.arg("--threshold").arg(model.threshold.to_string());
                info!(session = %named(folder), model = %named(&model.embedding), "shell.voices");
                (None, None, named(&model.embedding))
            }
            Teller::Service(service) => {
                command.args(["--provider", &service.provider, "--model", &service.model]);
                if let Some(key) = &service.key {
                    command.env("KITOKEY_PROVIDER_KEY", key);
                }
                let host = providers::host(&service.provider).unwrap_or_default();
                info!(session = %named(folder), host, model = service.model, key = service.key.is_some(), "shell.voices");
                (Some(host), Some(service.provider.clone()), service.model.clone())
            }
        };
        // The gesture counts once: after a failure, nothing is sent again without another.
        self.gestures.lock().unwrap().1.remove(folder);
        self.failed.lock().unwrap().remove(folder);
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let watch = Watch::of(PROGRAM, Some(&model));
        let (heard, says) = (watch.clone(), watch.clone());
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .inspect_err(|error| watch.not_started(error))
            .inspect_err(|error| error!(detail = %error, "shell.voices_failed"))?;
        let (Some(output), Some(errors)) = (child.stdout.take(), child.stderr.take()) else {
            return Err(io::Error::other("the voices step could not be listened to"));
        };
        let (last, kept) = (Arc::new(Mutex::new(String::new())), mpsc::channel());
        let (said, (done, all_read)) = (Arc::clone(&last), kept);
        let cause = Arc::new(Mutex::new(None));
        let (heard_cause, sent, of, read) = (Arc::clone(&cause), Arc::clone(&self.sent), folder.to_path_buf(), done.clone());
        let hearing = making.clone();
        thread::spawn(move || {
            let _making = hearing.enter();
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                says.spoke();
                if let Some(host) = sending(&line) {
                    info!(host, "shell.voices_sending");
                    sent.lock().unwrap().insert(of.clone(), host);
                } else if let Some(code) = summarising::failed(&line) {
                    says.says(&line);
                    *heard_cause.lock().unwrap() = Cause::of(&code);
                }
            }
            let _ = read.send(());
        });
        thread::spawn(move || {
            last_line(errors, &said, &heard);
            let _ = done.send(());
        });
        // A service is bounded by the program itself.
        if service.is_none() {
            watch.works_within(crate::errors::frozen::WORKS, child.id(), || 0);
        }
        let run = Run {
            program: Arc::new(Mutex::new(child)),
            stopped: Arc::new(AtomicBool::new(false)),
            service,
        };
        let (waited, stopped, folder) = (Arc::clone(&run.program), Arc::clone(&run.stopped), folder.to_path_buf());
        running.insert(folder.clone(), run);
        let (tell, told) = mpsc::channel();
        let (times, failures) = (Arc::clone(&self.made), Arc::clone(&self.failed));
        let making = making.clone();
        thread::spawn(move || {
            let _making = making.enter();
            let status = loop {
                match waited.lock().map(|mut child| child.try_wait()) {
                    Ok(Ok(None)) => thread::sleep(Duration::from_millis(100)),
                    Ok(Ok(Some(status))) => break Some(status),
                    _ => break None,
                }
            };
            // Both its outputs read to their end, or a second gone.
            let until = Instant::now() + Duration::from_secs(1);
            for _ in 0..2 {
                let _ = all_read.recv_timeout(until.saturating_duration_since(Instant::now()));
            }
            let made = status.is_some_and(|status| status.success()) && kept_file(&folder).is_some_and(|kept| kept["made"].is_string());
            match status {
                Some(status) if !stopped.load(Ordering::SeqCst) => watch.ended_with(status, made),
                _ => watch.stopped(),
            }
            let ended = if stopped.load(Ordering::SeqCst) {
                Told::Stopped
            } else if made {
                info!("shell.voices_made");
                *times.lock().unwrap().entry(folder.clone()).or_default() += 1;
                Told::Made
            } else {
                let why = last.lock().map(|said| said.clone()).unwrap_or_default();
                error!(detail = %crate::log::without(&why, folder.parent()), status = ?status, "shell.voices_failed");
                let cause = *cause.lock().unwrap();
                let by_service = host.is_some();
                failures.lock().unwrap().insert(folder.clone(), Failed { host, cause });
                if by_service {
                    *times.lock().unwrap().entry(folder.clone()).or_default() += 1;
                }
                Told::Failed(why)
            };
            let _ = tell.send(ended);
        });
        Ok(Some(told))
    }
}
