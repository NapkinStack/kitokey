//! `kitokey-llm` (D143, ADR-0020): llama.cpp's server, built with the package, writes the minutes on
//! this computer when its model is here — the one engine of this computer Kitokey writes with (D219). The shell starts it on
//! 127.0.0.1 when a summary needs it, checks it ready (`GET /health`, as llama.cpp's server
//! answers it) — once more with `--device none`, on the processor, when it ended before it was
//! ready, as a graphics card that fails it makes it do (D184) —, and stops it once idle — five minutes, the
//! `keep_alive` default of the local engines it replaces (read on 2026-12-04) — and when Kitokey ends.
//!
//! It answers Kitokey alone (D220): each start draws a key of 256 bits, given to the engine through
//! its environment (`LLAMA_API_KEY`, llama.cpp's `--api-key` without an argument any user of the computer
//! reads) and to `kitokey-summary` as a service's key; `/health` alone answers without it. The key
//! is held in memory only: never logged, never written.
//!
//! No process is left: on Linux the system stops it when Kitokey goes (`PR_SET_PDEATHSIG`, which
//! fires when the thread that started it ends — hence one thread of its own, as long-lived as
//! Kitokey); on Windows a job closed with Kitokey stops it; everywhere, a pid file names it, and
//! an engine an earlier Kitokey left — the same pid running the same program — is stopped before
//! another is started (macOS has no equivalent of the first two).

use std::{
    ffi::OsString,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, ChildStderr, Stdio},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicU32, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use crate::{
    cancel::Cancel,
    context,
    errors::{
        Watch,
        codes::{NOT_READY, NOT_READY_ON_PROCESSOR},
    },
    fit::{self, Fit},
    meeting,
    model::{self, Failed, Published},
    registry, speakers,
    store::{self, Store},
};

/// Who writes, until the engine is asked its address: this computer's, so that no agreement is
/// asked (`providers::local`), and resolved by `Engine::address` just before the making starts.
pub const MARKER: &str = "http://127.0.0.1/kitokey-llm";

/// The build of llama.cpp Kitokey ships (the `install` module pins it): a model whose entry asks for a later one is not
/// offered (D241). Raised with it.
pub const BUILD: u64 = 12_774;

/// The model this computer writes with and fetches at its first start: « Recommended » of the list held, for the
/// memory it reports (D226, D241).
pub fn model() -> &'static str {
    let list = registry::list();
    let local = list.recommended(memory()).local.as_ref();
    model::file(&local.expect("a model of this computer is read with its file").published)
}

/// Whether this computer's memory holds the engine started for `context` tokens (D279). A model of no list is not judged.
pub fn fits(model: &str, context: usize) -> Fit {
    registry::list()
        .run(model)
        .map_or(Fit::Whole, |model| fit::of(model, context, memory()))
}

/// Whether a first summary nobody asked for just now waits for a person (D279): this computer's own engine would write
/// it, in more than its `memory`. Its page then says so and offers what fits. One already there is made again as asked.
pub fn held_back(folder: &Path, (provider, model): (&str, &str), memory: u64) -> bool {
    is_marker(provider)
        && !folder.join("minutes.md").exists()
        && registry::list()
            .run(model)
            .is_some_and(|listed| fit::of(listed, context_for(folder, whole(model)), memory) == Fit::TooLarge)
}

pub fn memory() -> u64 {
    registry::this_computer_memory().unwrap_or(u64::MAX)
}

/// The model the next minutes are written with on this computer when none is named, whole in `models`: « Recommended »,
/// or, until it is here, the one that left the list — chosen as it was then (D241). None: there is one to download.
pub fn serving(models: &Path) -> Option<String> {
    let here = |file: &str| models.join(file).is_file();
    if here(model()) {
        return Some(model().into());
    }
    let list = registry::list();
    let runs = |file: &str| here(file) && !list.needs_later_engine(file);
    let left: Vec<_> = list.left.minutes.iter().filter(|model| runs(&model.id)).cloned().collect();
    if left.is_empty() {
        // Fetched by a Kitokey that kept no entry: the smallest, the surest to fit in this computer's memory.
        return usable(models).into_iter().next();
    }
    let place = registry::Place {
        place: list.places[0].place.clone(),
        models: left,
    };
    Some(registry::recommended(&place, memory()).id.clone())
}

/// « Recommended », where `writes`, the model in use on this computer, left the list or is no more what it recommends
/// (D241): none when the person chose it in the list, `named` the provider and the model of their settings.
pub fn newer(named: Option<(&str, &str)>, writes: &str) -> Option<&'static str> {
    let chosen = named.is_some_and(|(provider, model)| is_marker(provider) && model == writes);
    (writes != model() && !(chosen && registry::list().named(writes).is_some())).then(model)
}

/// The engine's models in `models` that the list does not name, the smallest first (D241).
pub fn unlisted(models: &Path) -> Vec<String> {
    let list = registry::list();
    let mut found: Vec<(u64, String)> = fs::read_dir(models)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let engine = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("gguf"));
            let file = path.file_name()?.to_str()?.to_owned();
            let data = fs::metadata(&path).ok().filter(fs::Metadata::is_file)?;
            (engine && list.named(&file).is_none()).then_some((data.len(), file))
        })
        .collect();
    found.sort();
    found.into_iter().map(|(_, file)| file).collect()
}

/// Those this build's engine runs: one whose entry asks for a later engine stays on disk, to be deleted, never taken (D246).
pub fn usable(models: &Path) -> Vec<String> {
    let list = registry::list();
    let mut files = unlisted(models);
    files.retain(|file| !list.needs_later_engine(file));
    files
}

/// The models this computer can write with, whole in `models`: the listed ones, then those that left the list.
pub fn files(models: &Path) -> Vec<String> {
    let list = registry::list();
    let listed = list.places[0].models.iter().map(|model| model.id.clone());
    let here = listed.filter(|file| models.join(file).is_file());
    here.chain(usable(models)).collect()
}

/// The most tokens `model` is started for: what the list says of it, or `WHOLE_CONTEXT`.
pub fn whole(model: &str) -> usize {
    registry::list().known(model).map_or(WHOLE_CONTEXT, |local| local.context)
}

/// The file that names the engine started: its pid, then its program.
pub const PID_FILE: &str = "kitokey-llm.pid";

/// How long it stays idle before it is stopped: the local engines' usual `keep_alive` default.
pub const IDLE_AFTER: Duration = Duration::from_secs(5 * 60);

/// How the engine is started.
pub struct Launch {
    /// `kitokey-llm`, beside Kitokey's own program.
    pub program: PathBuf,
    /// Arguments given before the engine's own — none for `kitokey-llm`.
    pub before: Vec<OsString>,
    /// The folder its models are in: which one, `Engine::address` is told.
    pub models: PathBuf,
    pub pid_file: PathBuf,
    pub idle_after: Duration,
}

/// The most the engine is started for, in tokens, where the list says nothing of its model: Qwen3's whole context
/// (`qwen3.context_length`, read from the model).
pub const WHOLE_CONTEXT: usize = 40_960;

/// The least any meeting asks for: the request's rules and the answer, in a whole step.
pub const LEAST_CONTEXT: usize = 8192;

/// The engine's context is asked in steps of this many tokens: a meeting a little longer finds it large enough.
const CONTEXT_STEP: usize = 4096;

/// Room for the answer, its thinking counted: what `kitokey-summary` lets an engine of this computer write.
const ANSWER: usize = 4096;

/// What the request holds beside the meeting, in bytes: 4 046 with its schema and general sections (measured
/// 2026-12-22), the rest for a person's own format, six sections of 200 characters at most.
const RULES: usize = 8192;

/// What a line of the transcript costs beside its words, in bytes: « [12:34] others: » and its line feed, whose
/// digits and signs are a token each.
const LINE: usize = 32;

/// How many tokens the engine is started for to write this meeting's minutes, its model's `whole` at most (#1798): left to itself it takes the
/// model's whole context, and its memory, for any meeting. Never less than the request and its answer need, up to the
/// whole: a longer request is refused by the engine (HTTP 400), and the making says so. A folder with no transcript
/// to read asks for the least.
pub fn context_for(folder: &Path, whole: usize) -> usize {
    let segments = match meeting::transcript(folder) {
        meeting::Read::Present(transcript) => transcript.segments,
        meeting::Read::Absent | meeting::Read::Unreadable => Vec::new(),
    };
    let names = speakers::read(folder);
    // « me (Sarah) »: the longest name, a side's or a voice's (#1205), for every line.
    let name = [names.me, names.others]
        .into_iter()
        .flatten()
        .chain(speakers::voices(folder).into_values())
        .map(|name| weight(&name) + 3)
        .max()
        .unwrap_or(0);
    let said: usize = segments.iter().map(|segment| weight(&segment.text) + LINE + name).sum();
    let context = context::read(folder).map_or(0, |text| weight(&text));
    let tokens = (RULES + context + said).div_ceil(2) + ANSWER;
    (tokens.div_ceil(CONTEXT_STEP) * CONTEXT_STEP).min(whole)
}

/// A text's bytes, two to a token at the least, but for a digit and a space or sign before one, each a token of its own
/// for Qwen3 and counted as two bytes: French measured 2.6 to 3.2 bytes a token, digits 1.0 (2026-12-22).
fn weight(text: &str) -> usize {
    let bytes = text.as_bytes();
    let alone =
        |at: usize| bytes[at].is_ascii_digit() || (!bytes[at].is_ascii_alphanumeric() && bytes.get(at + 1).is_some_and(u8::is_ascii_digit));
    bytes.len() + (0..bytes.len()).filter(|&at| alone(at)).count()
}

/// An engine ready: its address, held. Never read, its asker gone, it lets go of the engine as it is dropped.
type Ready = (String, Held);

/// What a making needs of the engine: its model, a file's name in the models folder, and how many tokens (#1798).
struct Needs {
    model: String,
    context: usize,
    /// Where what it is given says it is let go.
    asks: Sender<Ask>,
}

enum Ask {
    Address(Needs, Sender<Result<Ready, String>>),
    /// Of the start whose key this is: a later one is held by others (#1809).
    Release(String),
    Pid(Sender<(Option<u32>, Option<u32>)>),
    Stop(Sender<()>),
}

/// The engine, started and stopped by a thread of its own.
pub struct Engine {
    asks: Sender<Ask>,
    starting: Starting,
    /// How many wait for an address: a start is given up by the last of them alone.
    asking: Mutex<usize>,
}

/// The pid of an engine being started, not yet ready, and since when it is waited for: a stop that cannot wait for it ends it by
/// that pid. Held while the engine's thread asks whether it has ended, so that a pid is never
/// ended once the system may have given it to another process.
type Starting = Arc<Mutex<Option<(u32, Instant)>>>;

/// Why `start` gave up when a stop took the engine still starting: said by `shell.llm_killed`.
const STOPPED: &str = "kitokey-llm was stopped before it was ready";

/// How `start`'s refusal begins when the engine ended before it was ready: a graphics card that
/// fails it does so, and the engine is then started once more on the processor (D184).
const ENDED: &str = "kitokey-llm ended before it was ready";

/// One request at a time: left to itself, the engine opens four, and a model whose context is a window keeps one for each
/// (b12774, `tools/server/server.cpp`; D241).
const ONE_REQUEST: [&str; 2] = ["--parallel", "1"];

/// What keeps the engine off the graphics card: llama.cpp's switch for no offload (b12774,
/// `kitokey-llm --help`).
const ON_PROCESSOR: [&str; 2] = ["--device", "none"];

/// A making that writes with the engine: while one is held, the engine is never idle.
pub struct Held {
    asks: Sender<Ask>,
    /// Where the engine runs, as it said it while it loaded its model: the graphics device its layers
    /// work on (`Vulkan0`, `MTL0`), or `processor` — after D184's fallback too (D186); nothing when it said neither (#1797).
    pub ran_on: Option<String>,
    /// The key this start of the engine answers alone (D220), for `kitokey-summary`.
    pub key: String,
}

/// Never says the key.
impl std::fmt::Debug for Held {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Held").field("ran_on", &self.ran_on).finish_non_exhaustive()
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let _ = self.asks.send(Ask::Release(std::mem::take(&mut self.key)));
    }
}

/// The last engine started, whoever asks (`computed`); zero before the first.
static LAST: AtomicU32 = AtomicU32::new(0);

/// What the engine computed, nothing before the first: minutes are written there, and `kitokey-summary` only waits.
pub fn computed() -> u64 {
    match LAST.load(Ordering::Relaxed) {
        0 => 0,
        pid => crate::errors::working::computed(pid),
    }
}

fn gone() -> String {
    "kitokey-llm's thread has ended".into()
}

impl Engine {
    pub fn new(launch: Launch) -> Self {
        let (asks, asked) = mpsc::channel();
        let starting = Starting::default();
        let started = starting.clone();
        thread::Builder::new()
            .name("kitokey-llm".into())
            .spawn(move || run(&launch, &asked, &started))
            .expect("a thread for kitokey-llm");
        Self {
            asks,
            starting,
            asking: Mutex::default(),
        }
    }

    /// The engine's address for `kitokey-summary`, the engine writing with `model`, a file's name in the models folder
    /// (D224), started for `context` tokens and ready first when it is not; refused, why, said. One running with another
    /// model, or for fewer tokens, is started again, once nobody holds it (#1798). The engine is held until `Held` is
    /// dropped. A model takes the time this computer needs to load it: waited for as long as the engine lives, or until
    /// `cancel` is.
    pub fn address(&self, model: &str, context: usize, cancel: &Cancel) -> Result<(String, Held), String> {
        let (reply, answer) = mpsc::channel();
        let needs = Needs {
            model: model.into(),
            context,
            asks: self.asks.clone(),
        };
        {
            let mut asking = self.asking();
            self.asks.send(Ask::Address(needs, reply)).map_err(|_| gone())?;
            *asking += 1;
        }
        let answered = loop {
            match answer.recv_timeout(Duration::from_millis(100)) {
                Ok(answered) => break answered,
                Err(RecvTimeoutError::Disconnected) => break Err(gone()),
                Err(RecvTimeoutError::Timeout) if cancel.cancelled() && self.give_up() => return Err(STOPPED.into()),
                Err(RecvTimeoutError::Timeout) => {}
            }
        };
        *self.asking() -= 1;
        answered
    }

    fn asking(&self) -> MutexGuard<'_, usize> {
        self.asking.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Gives up the engine still starting, if one is: `start` ends it once it reads that nothing is starting any more.
    /// Waited for by others too, it is left to them — a summary asked while the names are looked for (D255) —, and whether
    /// it was is said: who gives it up waits no more. The count is held until the stop is asked: whoever asks next is behind it.
    fn give_up(&self) -> bool {
        let mut asking = self.asking();
        if *asking > 1 {
            *asking -= 1;
            return true;
        }
        let mut starting = self.starting.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((pid, _)) = starting.take() {
            // What a start given up answers waits for (`run`): asked before anyone else can ask for an engine.
            let _ = self.asks.send(Ask::Stop(mpsc::channel().0));
            tracing::info!(pid, "shell.llm_killed");
        }
        false
    }

    /// For how long an engine has been starting, its model not loaded yet; none is, nothing.
    pub fn loading_for(&self) -> Option<Duration> {
        let starting = self.starting.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        starting.map(|(_, since)| since.elapsed())
    }

    fn pids(&self) -> (Option<u32>, Option<u32>) {
        let (reply, answer) = mpsc::channel();
        if self.asks.send(Ask::Pid(reply)).is_err() {
            return (None, None);
        }
        answer.recv().unwrap_or_default()
    }

    /// The pid of the engine running, if one is.
    pub fn pid(&self) -> Option<u32> {
        self.pids().0
    }

    /// The pid of the last engine started, running or not.
    pub fn last_pid(&self) -> Option<u32> {
        self.pids().1
    }

    /// Stops the engine, if one runs, and returns once it is gone.
    pub fn stop(&self) {
        let (reply, answer) = mpsc::channel();
        if self.asks.send(Ask::Stop(reply)).is_ok() {
            let _ = answer.recv();
        }
    }

    /// Stops the engine, if one runs, and returns once it is gone or once `within` has passed. An
    /// engine still starting is killed then, by its pid, without waiting: macOS has nothing that
    /// would end it with Kitokey, and its model, some gigabytes, would stay loaded until the next start (#1493).
    pub fn stop_within(&self, within: Duration) {
        let (reply, answer) = mpsc::channel();
        if self.asks.send(Ask::Stop(reply)).is_ok() && answer.recv_timeout(within).is_err() {
            let mut starting = self.starting.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if let Some((pid, _)) = starting.take() {
                end(pid);
                tracing::info!(pid, "shell.llm_killed");
            }
        }
    }
}

struct Running {
    child: Child,
    watch: Watch,
    /// The model it holds, a file's name in the models folder.
    model: String,
    /// The tokens it was started for.
    context: usize,
    port: u16,
    ran_on: Option<String>,
    key: String,
    holders: usize,
    idle_since: Instant,
    #[cfg(windows)]
    _job: Option<job::Job>,
}

fn run(launch: &Launch, asked: &Receiver<Ask>, starting: &Starting) {
    let mut running: Option<Running> = None;
    let mut last_pid = None;
    let mut waiting = Vec::new();
    // A start was stopped: its `Ask::Stop` comes behind what was asked meanwhile, for which nothing is started.
    let mut stopping = false;
    let tick = (launch.idle_after / 4).clamp(Duration::from_millis(50), Duration::from_secs(30));
    loop {
        match asked.recv_timeout(tick) {
            Ok(Ask::Address(_, reply)) if stopping => {
                let _ = reply.send(Err(STOPPED.into()));
            }
            Ok(Ask::Address(needs, reply)) => {
                waiting.push((needs, reply));
                stopping |= give(&mut running, &mut waiting, launch, &mut last_pid, starting);
            }
            Ok(Ask::Release(key)) => {
                if let Some(engine) = running.as_mut().filter(|engine| engine.key == key) {
                    engine.holders = engine.holders.saturating_sub(1);
                    if engine.holders == 0 {
                        engine.idle_since = Instant::now();
                    }
                }
                stopping |= give(&mut running, &mut waiting, launch, &mut last_pid, starting);
            }
            Ok(Ask::Pid(reply)) => {
                let _ = reply.send((running.as_ref().map(|engine| engine.child.id()), last_pid));
            }
            Ok(Ask::Stop(reply)) => {
                stopping = false;
                for (_, waited) in waiting.drain(..) {
                    let _ = waited.send(Err(STOPPED.into()));
                }
                stop(&mut running, launch);
                let _ = reply.send(());
            }
            Err(RecvTimeoutError::Timeout) => {
                if running
                    .as_ref()
                    .is_some_and(|engine| engine.holders == 0 && engine.idle_since.elapsed() >= launch.idle_after)
                {
                    tracing::info!("shell.llm_idle");
                    stop(&mut running, launch);
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                stop(&mut running, launch);
                return;
            }
        }
    }
}

/// Who asked for the address, and what they need.
type Waiting = Vec<(Needs, Sender<Result<Ready, String>>)>;

/// Gives the engine to all who wait for it, started first when it is not running, or runs with another model or for fewer
/// tokens than they need — then only once nobody holds it: until that, they wait (#1798). One engine at a time, each
/// some gigabytes of memory: who asked first says which model, and those who need the same one have it with them (D224).
/// Whether it was stopped while it started.
fn give(running: &mut Option<Running>, waiting: &mut Waiting, launch: &Launch, last_pid: &mut Option<u32>, starting: &Starting) -> bool {
    while let Some(model) = waiting.first().map(|(needs, _)| needs.model.clone()) {
        let alike = waiting.iter().filter(|(needs, _)| needs.model == model);
        let context = alike.map(|(needs, _)| needs.context).max().unwrap_or_default();
        if running.as_mut().is_some_and(|engine| !matches!(engine.child.try_wait(), Ok(None))) {
            tracing::warn!("shell.llm_ended");
            stop(running, launch);
        }
        if let Some(engine) = running.as_ref().filter(|engine| engine.model != model || engine.context < context) {
            if engine.holders > 0 {
                return false;
            }
            tracing::info!(from = engine.context, to = context, model, "shell.llm_replaced");
            stop(running, launch);
        }
        let given = match running {
            Some(_) => Ok(()),
            None => started(launch, &model, context, last_pid, starting).map(|engine| *running = Some(engine)),
        };
        // Stopped while it started: nobody is given another engine after it.
        if given.as_ref().is_err_and(|why| why == STOPPED) {
            for (_, reply) in waiting.drain(..) {
                let _ = reply.send(Err(STOPPED.into()));
            }
            return true;
        }
        let (served, others) = std::mem::take(waiting).into_iter().partition(|(needs, _)| needs.model == model);
        *waiting = others;
        for (needs, reply) in Waiting::from(served) {
            let _ = reply.send(match (&given, running.as_mut()) {
                (Ok(()), Some(engine)) => {
                    engine.holders += 1;
                    let address = format!("http://127.0.0.1:{}/v1", engine.port);
                    let held = Held {
                        asks: needs.asks,
                        ran_on: engine.ran_on.clone(),
                        key: engine.key.clone(),
                    };
                    Ok((address, held))
                }
                (Err(why), _) => Err(why.clone()),
                (Ok(()), None) => Err(gone()),
            });
        }
    }
    false
}

/// The engine started with `model`: on the graphics card, else once more on the processor.
fn started(launch: &Launch, model: &str, context: usize, last_pid: &mut Option<u32>, starting: &Starting) -> Result<Running, String> {
    // One wait for who asked, both starts counted: « preparing », once said, is not taken back.
    let since = Instant::now();
    let mut started = start(launch, model, context, &[], last_pid, starting, since);
    if started.as_ref().is_err_and(|why| why.starts_with(ENDED)) {
        // Once, never a third start: what ends on the processor too is said.
        tracing::warn!(pid = *last_pid, "shell.llm_on_processor");
        started = start(launch, model, context, &ON_PROCESSOR, last_pid, starting, since);
    }
    if let Err(why) = &started
        && why != STOPPED
    {
        tracing::warn!(pid = *last_pid, detail = %why, "shell.llm_refused");
    }
    started
}

/// The file of `model` in the models folder: its name comes from settings.toml, and is a name alone, never a path.
fn model_file(launch: &Launch, model: &str) -> Result<PathBuf, String> {
    let file = launch.models.join(model);
    let named = file.file_name().is_some_and(|name| name == model) && file.parent() == Some(launch.models.as_path());
    (named && file.is_file())
        .then_some(file)
        .ok_or_else(|| "kitokey-llm's model is not on this computer".into())
}

fn stop(running: &mut Option<Running>, launch: &Launch) {
    if let Some(mut engine) = running.take() {
        // Ended already, it ended by itself: an error, seen now (D261).
        match engine.child.try_wait() {
            Ok(Some(status)) => engine.watch.ended(status),
            _ => engine.watch.stopped(),
        }
        let _ = engine.child.kill();
        let _ = engine.child.wait();
        let _ = fs::remove_file(&launch.pid_file);
        tracing::info!("shell.llm_stopped");
    }
}

fn start(
    launch: &Launch,
    model: &str,
    context: usize,
    device: &[&str],
    last_pid: &mut Option<u32>,
    starting: &Starting,
    since: Instant,
) -> Result<Running, String> {
    let file = model_file(launch, model)?;
    stale(&launch.pid_file);
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| format!("kitokey-llm's key could not be drawn ({error})"))?;
    let key: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    let mut command = crate::background::command(&launch.program);
    command
        .args(&launch.before)
        .arg("-m")
        .arg(&file)
        .args(device)
        .args(SAYS_WHERE)
        .args(ONE_REQUEST)
        .args(["-c", &context.to_string()])
        .args(fits(model, context).options())
        // Port 0: the engine binds a free port itself and says which. A port picked here and
        // released before the engine binds it can be taken meanwhile: the engine was lost, or
        // another server's answer taken for its own (#1481).
        .args(["--host", "127.0.0.1", "--port", "0"])
        .args(registry::list().known(model).map_or_else(Vec::new, |local| local.options.clone()))
        .env("LLAMA_API_KEY", &key)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // A group of its own: what is sent to Kitokey's group is not sent to it.
        command.process_group(0);
        #[cfg(target_os = "linux")]
        unsafe {
            let parent = std::process::id();
            command.pre_exec(move || {
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
                // Kitokey gone already, between the fork and here: the signal would never come.
                if libc::getppid() as u32 != parent {
                    libc::_exit(0);
                }
                Ok(())
            });
        }
    }
    let watch = Watch::of("kitokey-llm", Some(model));
    let mut child = command
        .spawn()
        .inspect_err(|error| watch.not_started(error))
        .map_err(|error| format!("kitokey-llm could not be started ({error})"))?;
    *last_pid = Some(child.id());
    LAST.store(child.id(), Ordering::Relaxed);
    *starting.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((child.id(), since));
    let (said, place) = listening(child.stderr.take());
    #[cfg(windows)]
    let job = job::bind(&child);
    let program = running_program(child.id()).unwrap_or_else(|| fs::canonicalize(&launch.program).unwrap_or(launch.program.clone()));
    let _ = fs::write(&launch.pid_file, format!("{}\n{}\n", child.id(), program.display()));
    tracing::info!(pid = child.id(), "shell.llm_started");
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(1)))
        .tls_config(crate::tls::config())
        .build()
        .into();
    let mut port = None;
    let refused = loop {
        {
            let mut held = starting.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if held.is_none() {
                break STOPPED.to_string();
            }
            if let Ok(Some(status)) = child.try_wait() {
                *held = None;
                watch.ended_by(status, if device.is_empty() { NOT_READY } else { NOT_READY_ON_PROCESSOR });
                break format!("{ENDED} ({status})");
            }
        }
        port = port.or_else(|| said.try_recv().ok());
        if let Some(port) = port
            && agent
                .get(format!("http://127.0.0.1:{port}/health"))
                .call()
                .is_ok_and(|answer| answer.status() == 200)
        {
            if starting.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take().is_none() {
                break STOPPED.to_string();
            }
            // Ready, its model loaded: where it said it runs, if it did (D186).
            let ran_on = place.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone();
            tracing::info!(
                pid = child.id(),
                port,
                ran_on = ran_on.as_deref().unwrap_or_default(),
                "shell.llm_ready"
            );
            return Ok(Running {
                child,
                watch,
                model: model.into(),
                context,
                port,
                ran_on,
                key,
                holders: 0,
                idle_since: Instant::now(),
                #[cfg(windows)]
                _job: job,
            });
        }
        thread::sleep(Duration::from_millis(250));
    };
    watch.stopped();
    let _ = child.kill();
    let _ = child.wait();
    let _ = fs::remove_file(&launch.pid_file);
    Err(refused)
}

/// What llama.cpp's server writes once it listens (b12774, `server.cpp`, `server_on_listening`).
const LISTENING: &str = "listening on http://127.0.0.1:";

/// What makes llama.cpp say where it runs: its library's « info » lines, `KV_BUFFER`'s among them, are written from level
/// 4 on, and its default is 3 (b12774, `common/log.cpp`, `common_log_get_verbosity`; #1797). What it writes is read here,
/// never kept.
const SAYS_WHERE: [&str; 2] = ["-lv", "4"];

/// What llama.cpp writes for each memory its layers work in, once its model is loaded (b12774, `llama_kv_cache`):
/// « Vulkan0 KV buffer size = … MiB », « CPU KV buffer size = … MiB ». Its « using device … » is no witness: it is
/// written for a graphics device given no layer too, as its count of layers « offloaded » is with no device taken.
const KV_BUFFER: &str = " KV buffer size =";

/// Where an engine ran whose layers were on no graphics device: the transcript's own word (`transcript/v1`, D185),
/// as `kitokey-transcription` says it too (D203).
pub const PROCESSOR: &str = "processor";

/// Where the engine runs once it has said `line`, `place` being what it said before: the first graphics device a layer
/// works on; the processor when they all work there; else as before — silence says no place (#1797).
pub fn place_said(place: Option<String>, line: &str) -> Option<String> {
    let named = line.find(KV_BUFFER).and_then(|at| line[..at].split_whitespace().last());
    match (named, place.as_deref()) {
        (Some("CPU"), None) => Some(PROCESSOR.into()),
        (Some(device), None | Some(PROCESSOR)) if device != "CPU" => Some(device.into()),
        _ => place,
    }
}

/// The port the engine says it listens on, and where it says it runs, read from what
/// it writes; the rest is read to its end all the same, so that the engine never waits on a full pipe.
fn listening(said: Option<ChildStderr>) -> (Receiver<u16>, Arc<Mutex<Option<String>>>) {
    let (port, read) = mpsc::channel();
    let place: Arc<Mutex<Option<String>>> = Arc::default();
    let told = place.clone();
    if let Some(said) = said {
        let _ = thread::Builder::new().name("kitokey-llm-said".into()).spawn(move || {
            let (mut said, mut line) = (BufReader::new(said), Vec::new());
            while said.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
                let text = String::from_utf8_lossy(&line);
                {
                    let mut place = told.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                    *place = place_said(place.take(), &text);
                }
                if let Some(at) = text.find(LISTENING) {
                    let digits: String = text[at + LISTENING.len()..].chars().take_while(char::is_ascii_digit).collect();
                    if let Ok(number) = digits.parse() {
                        let _ = port.send(number);
                    }
                }
                line.clear();
            }
        });
    }
    (read, place)
}

/// An engine an earlier Kitokey left, named by its pid file, stopped — only when that pid still
/// runs the program the file names: a pid the system gave another program since is left alone.
fn stale(pid_file: &Path) {
    let Ok(written) = fs::read_to_string(pid_file) else { return };
    let mut lines = written.lines();
    let pid = lines.next().and_then(|pid| pid.trim().parse::<u32>().ok());
    let program = lines.next().map(PathBuf::from);
    if let (Some(pid), Some(program)) = (pid, program)
        && pid > 1
        && pid != std::process::id()
        && running_program(pid).is_some_and(|running| running == program)
    {
        tracing::info!(pid, "shell.llm_left_stopped");
        end(pid);
    }
    let _ = fs::remove_file(pid_file);
}

#[cfg(target_os = "linux")]
fn running_program(pid: u32) -> Option<PathBuf> {
    fs::read_link(format!("/proc/{pid}/exe")).ok()
}

#[cfg(target_os = "macos")]
fn running_program(pid: u32) -> Option<PathBuf> {
    let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let length = unsafe { libc::proc_pidpath(pid as i32, path.as_mut_ptr().cast(), path.len() as u32) };
    (length > 0).then(|| {
        path.truncate(length as usize);
        PathBuf::from(String::from_utf8_lossy(&path).into_owned())
    })
}

#[cfg(windows)]
fn running_program(pid: u32) -> Option<PathBuf> {
    job::program(pid)
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn running_program(_pid: u32) -> Option<PathBuf> {
    None
}

#[cfg(unix)]
fn end(pid: u32) {
    unsafe { libc::kill(pid as i32, libc::SIGKILL) };
}

#[cfg(windows)]
fn end(pid: u32) {
    job::end(pid);
}

#[cfg(not(any(unix, windows)))]
fn end(_pid: u32) {}

#[cfg(windows)]
mod job {
    use std::{ffi::c_void, os::windows::io::AsRawHandle, path::PathBuf, process::Child};

    use windows::{
        Win32::{
            Foundation::{CloseHandle, HANDLE},
            System::{
                JobObjects::{
                    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                    JobObjectExtendedLimitInformation, SetInformationJobObject,
                },
                Threading::{
                    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE, QueryFullProcessImageNameW,
                    TerminateProcess,
                },
            },
        },
        core::{PCWSTR, PWSTR},
    };

    /// A job that stops the engine when it is closed — by Kitokey, or by the system when Kitokey ends.
    pub struct Job(HANDLE);

    // SAFETY: a job's handle is a kernel object's, usable from any thread.
    unsafe impl Send for Job {}

    impl Drop for Job {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    pub fn bind(child: &Child) -> Option<Job> {
        unsafe {
            let job = Job(CreateJobObjectW(None, PCWSTR::null()).ok()?);
            let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast::<c_void>(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
            .ok()?;
            AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())).ok()?;
            Some(job)
        }
    }

    pub fn program(pid: u32) -> Option<PathBuf> {
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut path = vec![0u16; 32_768];
            let mut length = path.len() as u32;
            let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
            let _ = CloseHandle(process);
            read.ok()?;
            Some(PathBuf::from(String::from_utf16_lossy(&path[..length as usize])))
        }
    }

    pub fn end(pid: u32) {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, pid) {
                let _ = TerminateProcess(process, 1);
                let _ = CloseHandle(process);
            }
        }
    }
}

/// Fetches a model it writes with to `to`, its file (D143): room for what is still to come checked
/// first, then ADR-0010's file from `address`, put in its place only with its published sum. A cut
/// keeps what came, taken up next time; a file that is not the published one is removed.
pub fn fetch(published: &Published, address: &str, to: &Path, progress: &mut dyn FnMut(u64)) -> Result<(), Failed> {
    model::room(published, to)?;
    model::fetch_checked(published, address, to, progress)
}

/// As `fetch`, asked of Kitokey's store first when one is given, its published address after (D192).
pub fn fetch_from(published: &Published, store: Option<&Store>, to: &Path, progress: &mut dyn FnMut(u64)) -> Result<(), Failed> {
    model::room(published, to)?;
    store::fetch(published, store, to, progress)
}

/// Whether who writes is `kitokey-llm`, to be asked its address before the making starts.
pub fn is_marker(provider: &str) -> bool {
    provider == MARKER
}

/// Who writes, as `(provider, model)`, named by what is started: `kitokey-llm` writes with the model chosen, one of the
/// signed list's (D224); a name the list does not hold, kept from before, gives way to this computer's `model` (D226)
/// once it is in `models`, and until then writes if it is there itself (D241). Any other is left as named.
pub fn written_by((provider, model): (String, String), models: &Path) -> (String, String) {
    if !is_marker(&provider) || registry::list().named(&model).is_some() {
        return (provider, model);
    }
    let serving = serving(models).unwrap_or_else(|| self::model().into());
    let stays = serving != self::model() && usable(models).contains(&model);
    (provider, if stays { model } else { serving })
}

/// Where kitokey-llm wrote a meeting's minutes (D186): the minutes' own `made` and the place the engine
/// said. The shell's own data, one file beside its settings, each meeting by its folder's name, as its
/// sends are kept (`sending`): no file is added to the session's folder, whose files `session-audio` lists.
#[derive(serde::Serialize, serde::Deserialize)]
struct Ran {
    made: String,
    ran_on: String,
}

/// Keeps where the engine wrote a meeting's minutes, made at `made`, in place of what was kept for it:
/// written whole, beside then in place.
pub fn keep_ran(file: &Path, meeting: &str, made: &str, ran_on: &str) -> std::io::Result<()> {
    let mut all = crate::beside::read::<Ran>(file);
    all.insert(
        meeting.to_string(),
        Ran {
            made: made.to_string(),
            ran_on: ran_on.to_string(),
        },
    );
    crate::beside::write(file, &all)
}

/// Where the engine wrote last, on this computer: where it is expected to write next (D279).
pub fn last_ran_on(file: &Path) -> Option<String> {
    let all = crate::beside::read::<Ran>(file);
    all.into_values()
        .max_by_key(|ran| crate::dates::instant(&ran.made).map(|made| made.timestamp()))
        .map(|last| last.ran_on)
}

/// Where the engine wrote the minutes made at `made`: only when those are the minutes kept for the
/// meeting — made again elsewhere, restored, or saying no time, nothing; a place empty or holding a
/// control character, nothing.
pub fn ran_on(file: &Path, meeting: &str, made: Option<&str>) -> Option<String> {
    let made = made?;
    crate::beside::read::<Ran>(file)
        .remove(meeting)
        .filter(|kept| kept.made == made)
        .map(|kept| kept.ran_on)
        .filter(|place| !place.is_empty() && !place.chars().any(char::is_control))
}
