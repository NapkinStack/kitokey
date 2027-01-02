//! The reports kept (D261): one for an error, with its count, in one file of the shell's state. Their fields
//! are PDR-0014's closed list, decision 4, and no other. Nothing is kept until `keep_in` names a folder, which
//! the program alone does: a test never writes among a person's reports.

use std::{
    cell::Cell,
    fs, io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};

use serde::{Deserialize, Serialize};

use super::{Graphics, Seen};
use crate::registry;

/// The most reports kept; past it, the one seen longest ago goes.
pub const MOST: usize = 20;

/// One technical error, as it is shown, copied and, once Kitokey has an address, sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// When it was last seen, in universal time: this computer's own would say where it is.
    pub time: String,
    /// Kitokey's, when it was seen.
    pub version: String,
    pub system: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_version: Option<String>,
    /// The computer's, in whole gigabytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_gb: Option<u64>,
    /// Which of Kitokey's programs; none for a problem told by the person, which has no program, end nor count (D269).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub program: String,
    /// Its stable code: the kind of error, then, after a point, which one.
    pub code: String,
    /// The step a result that is wrong comes from (D269); none for a failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ended: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The model in use, of Kitokey's signed list alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graphics: Option<Graphics>,
    /// How many times it was seen.
    #[serde(default, skip_serializing_if = "is_default")]
    pub count: u64,
    /// What the person told, as `told::REASONS` names it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reasons: Vec<String>,
    /// The models that made the meeting the person told of, a step each, of the signed list alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_transcript: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_voices: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_summary: Option<String>,
}

impl Report {
    /// This computer, now, with a Kitokey of `version`: what every report says first.
    pub(super) fn now(version: &str) -> Self {
        Self {
            time: jiff::Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
            version: version.into(),
            system: std::env::consts::OS.into(),
            system_version: system_version(),
            memory_gb: registry::this_computer_memory().map(|bytes| (bytes + (1 << 29)) >> 30),
            ..Self::default()
        }
    }

    fn of(version: &str, program: &str, seen: Seen, model: Option<&str>) -> Self {
        Self {
            program: program.into(),
            step: super::codes::step(&seen.code).map(str::to_string),
            code: seen.code,
            ended: seen.ended,
            place: seen.place,
            model: model.filter(|model| registry::list().lists(model)).map(str::to_string),
            graphics: seen.graphics,
            count: 1,
            ..Self::now(version)
        }
    }

    /// A problem the person told, and not an error seen.
    fn is_told(&self) -> bool {
        self.code == super::told::CODE
    }

    /// Whether both say one error: the same end, at the same place, of the same program of one version. A problem told by
    /// the person is itself alone.
    fn same(&self, other: &Self) -> bool {
        if self.is_told() {
            return self == other;
        }
        let error = |report: &Self| {
            let Self {
                version,
                program,
                code,
                ended,
                place,
                ..
            } = report.clone();
            (version, program, code, ended, place)
        };
        error(self) == error(other)
    }
}

/// What becomes of a report kept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// It stays here until a press.
    #[default]
    Unsent,
    /// It leaves by itself, while the sending is on.
    Waits,
    /// The person asked for it: it leaves, the sending on or off.
    Asked,
    Sent,
}

/// Whether the banner offered to send a report.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Offer {
    #[default]
    No,
    Due,
    Made,
}

/// A report and what becomes of it, which is never sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    #[serde(flatten)]
    pub report: Report,
    #[serde(default, skip_serializing_if = "is_default")]
    pub state: State,
    #[serde(default, skip_serializing_if = "is_default")]
    pub offer: Offer,
}

impl Kept {
    /// Whether the banner's press sends it: an error not sent. A problem told was sent by the person already.
    fn is_offered(&self) -> bool {
        self.state == State::Unsent && !self.report.is_told()
    }
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// The tries of one day that reached the server.
#[derive(Default, Serialize, Deserialize)]
struct Tries {
    day: String,
    count: u32,
}

thread_local! {
    /// This thread is making a report: an error met then makes none, so that it never turns in a loop.
    static MAKING: Cell<bool> = const { Cell::new(false) };
}

/// The reports of one folder.
pub struct Reports {
    folder: PathBuf,
    /// Whether the sending is on, asked each time; none in a Kitokey with no address.
    on: Option<Box<dyn Fn() -> bool + Send + Sync>>,
    /// One change at a time.
    changing: Mutex<()>,
}

impl Reports {
    /// Those of a Kitokey with no address: none ever leaves.
    pub fn of(folder: PathBuf) -> Self {
        Self {
            folder,
            on: None,
            changing: Mutex::default(),
        }
    }

    /// Those of a Kitokey with an address: they leave by themselves while `on` says so.
    pub fn sent_when(folder: PathBuf, on: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self {
            on: Some(Box::new(on)),
            ..Self::of(folder)
        }
    }

    fn file(&self) -> PathBuf {
        self.folder.join("reports.json")
    }

    /// Those kept, the last seen at the end, and what becomes of each; a file that does not read holds none.
    pub fn all(&self) -> Vec<Kept> {
        let text = fs::read_to_string(self.file()).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// The reports alone.
    pub fn kept(&self) -> Vec<Report> {
        self.all().into_iter().map(|kept| kept.report).collect()
    }

    /// Changes those kept, one change at a time; nothing is written when nothing changed.
    fn change<T>(&self, change: impl FnOnce(&mut Vec<Kept>) -> T) -> io::Result<T> {
        let _changing = self.changing.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let before = self.all();
        let mut kept = before.clone();
        let answer = change(&mut kept);
        if kept != before {
            self.written(&self.file(), &kept)?;
        }
        Ok(answer)
    }

    /// Whole or not at all: written beside, then renamed over.
    fn written(&self, file: &Path, value: &impl Serialize) -> io::Result<()> {
        fs::create_dir_all(&self.folder)?;
        let beside = file.with_extension("json.new");
        fs::write(&beside, serde_json::to_vec_pretty(value)?).and_then(|()| fs::rename(&beside, file))
    }

    /// Keeps an error seen in `program`, which ran with `model`. The sending off, one the person asked for stays as they
    /// were shown it until it leaves.
    pub fn add(&self, program: &str, seen: Seen, model: Option<&str>) -> io::Result<()> {
        self.add_of(crate::VERSION, program, seen, model)
    }

    fn add_of(&self, version: &str, program: &str, seen: Seen, model: Option<&str>) -> io::Result<()> {
        let mut report = Report::of(version, program, seen, model);
        let on = self.on.as_ref().map(|on| on());
        self.change(|kept| {
            let before = kept.iter().position(|before| before.report.same(&report)).map(|at| kept.remove(at));
            if let Some(asked) = before.as_ref().filter(|before| on == Some(false) && before.state == State::Asked) {
                return kept.push(asked.clone());
            }
            if let Some(before) = &before {
                report.count = before.report.count.saturating_add(1);
            }
            let (state, offer) = match (on, before.map(|before| (before.state, before.offer))) {
                (_, Some((State::Asked, offer))) => (State::Asked, offer),
                (None, _) => (State::Unsent, Offer::No),
                (Some(true), _) => (State::Waits, Offer::No),
                (Some(false), Some((State::Unsent, Offer::Made))) => (State::Unsent, Offer::Made),
                (Some(false), _) => (State::Unsent, Offer::Due),
            };
            kept.push(Kept { report, state, offer });
            kept.drain(..kept.len().saturating_sub(MOST));
        })
    }

    /// Keeps a problem the person told and sent: it leaves by itself, the sending on or off, and is never offered.
    pub fn told(&self, report: &Report) -> io::Result<()> {
        self.change(|kept| {
            kept.push(Kept {
                report: report.clone(),
                state: State::Asked,
                offer: Offer::No,
            });
            kept.drain(..kept.len().saturating_sub(MOST));
        })
    }

    /// Whether the banner has an error to offer.
    pub fn due(&self) -> bool {
        self.all().iter().any(|one| one.offer == Offer::Due)
    }

    /// What became of `report`.
    pub fn state(&self, report: &Report) -> State {
        let all = self.all();
        all.iter()
            .find(|one| one.report.same(report))
            .map_or(State::Unsent, |one| one.state)
    }

    /// What the banner offers to send, the sending turned off: every report not sent, once for each error seen.
    pub fn offered(&self) -> Vec<Report> {
        if self.on.as_ref().is_none_or(|on| on()) {
            return Vec::new();
        }
        self.change(|kept| {
            let mut due = false;
            for one in kept.iter_mut().filter(|one| one.offer == Offer::Due) {
                one.offer = Offer::Made;
                due = true;
            }
            let unsent = kept.iter().filter(|one| due && one.is_offered());
            unsent.map(|one| one.report.clone()).collect()
        })
        .unwrap_or_default()
    }

    /// The person sends `report`, as they were shown it, alone.
    pub fn asked(&self, report: &Report) -> io::Result<()> {
        self.ask(|one| one.report.same(report))
    }

    /// The person sends every report the banner offers.
    pub fn all_asked(&self) -> io::Result<()> {
        self.ask(Kept::is_offered)
    }

    fn ask(&self, which: impl Fn(&Kept) -> bool) -> io::Result<()> {
        self.change(|kept| {
            for one in kept.iter_mut().filter(|one| which(one)) {
                one.state = State::Asked;
            }
        })
    }

    /// The person turned the sending on or off, which `keep` writes. Off, what had not left then stays. Where that cannot
    /// be written, nothing that waits leaves while the sending is off; what the person had asked for still does.
    pub fn turned<E>(&self, on: bool, keep: impl FnOnce() -> Result<(), E>) -> Result<(), E> {
        keep()?;
        if !on && let Err(error) = self.turned_off() {
            tracing::warn!(%error, "shell.reports_unwritten");
        }
        Ok(())
    }

    /// The sending is off: the errors that had not left stay, and are not offered for that. A problem told still leaves.
    pub fn turned_off(&self) -> io::Result<()> {
        self.change(|kept| {
            let held = |one: &&mut Kept| matches!(one.state, State::Waits | State::Asked) && !one.report.is_told();
            for one in kept.iter_mut().filter(held) {
                (one.state, one.offer) = (State::Unsent, Offer::No);
            }
        })
    }

    /// The next report to send: one the person asked for, or, unless those `asked` for leave alone and while the sending
    /// is on, one that waits.
    pub(super) fn leaving(&self, asked: bool) -> Option<Report> {
        let on = self.on.as_ref()?() && !asked;
        let leaves = |one: &Kept| one.state == State::Asked || on && one.state == State::Waits;
        self.all().into_iter().find(leaves).map(|one| one.report)
    }

    /// `report` was received: sent, unless its error was seen again meanwhile.
    pub(super) fn sent(&self, report: &Report) -> io::Result<()> {
        self.settled(report, State::Sent)
    }

    /// `report` was refused for good: it stays here, and is not offered for that.
    pub(super) fn refused(&self, report: &Report) -> io::Result<()> {
        self.settled(report, State::Unsent)
    }

    fn settled(&self, report: &Report, state: State) -> io::Result<()> {
        self.change(|kept| {
            for one in kept.iter_mut().filter(|one| one.report == *report) {
                (one.state, one.offer) = (state, Offer::No);
            }
        })
    }

    /// Counts a try of today's: false past `most` in a day, or when it cannot be counted.
    pub(super) fn a_try_begins(&self, most: u32) -> bool {
        let mut tries = self.tries();
        tries.count += 1;
        tries.count <= most && self.written(&self.tries_file(), &tries).is_ok()
    }

    /// The last try counted reached nobody: nothing left, and it is not counted.
    pub(super) fn a_try_reached_nobody(&self) {
        let mut tries = self.tries();
        tries.count = tries.count.saturating_sub(1);
        let _ = self.written(&self.tries_file(), &tries);
    }

    fn tries_file(&self) -> PathBuf {
        self.folder.join("tries.json")
    }

    fn tries(&self) -> Tries {
        let day = jiff::Timestamp::now().strftime("%F").to_string();
        let text = fs::read_to_string(self.tries_file()).unwrap_or_default();
        serde_json::from_str(&text)
            .ok()
            .filter(|tries: &Tries| tries.day == day)
            .unwrap_or(Tries { day, count: 0 })
    }
}

/// This run's, once the program named their folder.
static REPORTS: OnceLock<Arc<Reports>> = OnceLock::new();

/// Where reports go: beside the logs, in Kitokey's own state.
pub fn folder() -> Option<PathBuf> {
    crate::log::state().map(|state| state.join("reports"))
}

/// Keeps this run's reports in `folder`: the first one named. In a Kitokey with an address, they leave by themselves
/// while the settings say so.
pub fn keep_in(folder: &Path) {
    let on = || crate::settings::file().is_some_and(|file| crate::settings::reports_sent(&file));
    let reports = match super::sending::Address::built() {
        Some(_) => Reports::sent_when(folder.into(), on),
        None => Reports::of(folder.into()),
    };
    let _ = REPORTS.set(Arc::new(reports));
}

/// This run's, for the sending.
pub fn this_run() -> Option<Arc<Reports>> {
    REPORTS.get().cloned()
}

/// What Settings show as an example: every line the report of a failure may hold.
pub fn example() -> Report {
    Report {
        time: "2026-12-24T09:12:41Z".into(),
        version: crate::VERSION.into(),
        system: std::env::consts::OS.into(),
        system_version: system_version(),
        memory_gb: Some(16),
        program: "kitokey-transcription".into(),
        code: "fault.memory".into(),
        ended: "signal 11".into(),
        place: Some("libggml-vulkan.so+0x1a2f40".into()),
        model: Some(crate::model::file(&crate::model::DEFAULT).into()),
        graphics: Some(Graphics {
            card: "10de:2504".into(),
            driver: "nvidia".into(),
            version: "595.58".into(),
        }),
        count: 3,
        ..Report::default()
    }
}

/// This run's reports, the last seen at the end.
pub fn kept() -> Vec<Report> {
    REPORTS.get().map(|reports| reports.kept()).unwrap_or_default()
}

/// The last seen, and what became of it.
pub fn last() -> Option<Kept> {
    REPORTS.get()?.all().pop()
}

/// Reports an error seen in `program`, which ran with `model`. A report that cannot be made or written is one
/// line of the log, without the path it could not write, and changes nothing else.
pub fn report(program: &str, seen: Seen, model: Option<&str>) {
    report_of(crate::VERSION, program, seen, model);
}

/// The same, of a Kitokey of `version`, which this one may have taken the place of.
pub fn report_of(version: &str, program: &str, seen: Seen, model: Option<&str>) {
    let Some(reports) = REPORTS.get() else { return };
    if MAKING.replace(true) {
        return;
    }
    let (code, ended, place) = (seen.code.clone(), seen.ended.clone(), seen.place.clone());
    match reports.add_of(version, program, seen, model) {
        Ok(()) => {
            tracing::warn!(program, code, ended, place, model, "shell.error_reported");
            super::sending::seen();
        }
        Err(error) => tracing::error!(program, code, why = ?error.kind(), "shell.error_not_reported"),
    }
    MAKING.set(false);
}

/// The system's name and version, as `os-release` gives them — the computer's own, not a package's runtime.
#[cfg(target_os = "linux")]
fn system_version() -> Option<String> {
    let text = ["/run/host/os-release", "/etc/os-release"]
        .iter()
        .find_map(|file| fs::read_to_string(file).ok())?;
    released(&text)
}

/// This computer in one line of the log, as a report says it: what a log sent by a person is read against.
pub fn computer() -> String {
    let now = Report::now(crate::VERSION);
    let memory = now.memory_gb.map_or("unknown".into(), |memory| format!("{memory} GB"));
    format!(
        "Kitokey {}, {} {}, {memory}",
        now.version,
        now.system,
        now.system_version.unwrap_or_default()
    )
}

/// `ID` and `VERSION_ID` of an `os-release`, each only in its form; a system that rolls has no version.
pub fn released(text: &str) -> Option<String> {
    let field = |name: &str| {
        let said = text.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix('='))?;
        let said = said.trim().trim_matches(['"', '\'']);
        super::is_name(said, "._-").then(|| said.to_string())
    };
    let name = field("ID")?;
    Some(field("VERSION_ID").map_or(name.clone(), |version| format!("{name} {version}")))
}

#[cfg(target_os = "macos")]
fn system_version() -> Option<String> {
    super::system_says(c"kern.osproductversion")
}

/// The version itself: `GetVersionEx` gives a program the one its manifest names.
#[cfg(windows)]
fn system_version() -> Option<String> {
    use windows::{Wdk::System::SystemServices::RtlGetVersion, Win32::System::SystemInformation::OSVERSIONINFOW};
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: `version` is ours, its size set as the call asks.
    unsafe { RtlGetVersion(&mut version) }.ok().ok()?;
    let OSVERSIONINFOW {
        dwMajorVersion: major,
        dwMinorVersion: minor,
        dwBuildNumber: build,
        ..
    } = version;
    Some(format!("{major}.{minor}.{build}"))
}
