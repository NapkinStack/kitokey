//! The reports kept (D261): one for an error, with its count, in one file of the shell's state. Their fields
//! are PDR-0014's closed list, decision 4, and no other. Nothing is kept until `keep_in` names a folder, which
//! the program alone does: a test never writes among a person's reports.

use std::{
    cell::Cell,
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
};

use serde::{Deserialize, Serialize};

use super::{Graphics, Seen};
use crate::registry;

/// The most reports kept; past it, the one seen longest ago goes.
pub const MOST: usize = 20;

/// One technical error, as it is shown, copied and, once Kitokey has an address, sent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    /// When it was last seen, in universal time: this computer's own would say where it is.
    pub time: String,
    /// Kitokey's.
    pub version: String,
    pub system: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_version: Option<String>,
    /// The computer's, in whole gigabytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_gb: Option<u64>,
    /// Which of Kitokey's programs.
    pub program: String,
    /// Its stable code: the kind of error, then, after a point, which one.
    pub code: String,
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
    pub count: u64,
}

impl Report {
    fn of(program: &str, seen: Seen, model: Option<&str>) -> Self {
        Self {
            time: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
            version: env!("CARGO_PKG_VERSION").into(),
            system: std::env::consts::OS.into(),
            system_version: system_version(),
            memory_gb: registry::this_computer_memory().map(|bytes| (bytes + (1 << 29)) >> 30),
            program: program.into(),
            code: seen.code,
            ended: seen.ended,
            place: seen.place,
            model: model.filter(|model| registry::list().lists(model)).map(str::to_string),
            graphics: seen.graphics,
            count: 1,
        }
    }

    /// Whether both say one error: the same end, at the same place, of the same program of one version.
    fn same(&self, other: &Self) -> bool {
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

thread_local! {
    /// This thread is making a report: an error met then makes none, so that it never turns in a loop.
    static MAKING: Cell<bool> = const { Cell::new(false) };
}

/// The reports of one folder.
pub struct Reports {
    folder: PathBuf,
    /// One change at a time.
    changing: Mutex<()>,
}

impl Reports {
    pub fn of(folder: PathBuf) -> Self {
        Self {
            folder,
            changing: Mutex::default(),
        }
    }

    fn file(&self) -> PathBuf {
        self.folder.join("reports.json")
    }

    /// Those kept, the last seen at the end; a file that does not read holds none.
    pub fn kept(&self) -> Vec<Report> {
        let text = fs::read_to_string(self.file()).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    /// Keeps an error seen in `program`, which ran with `model`.
    pub fn add(&self, program: &str, seen: Seen, model: Option<&str>) -> io::Result<()> {
        let mut report = Report::of(program, seen, model);
        let _changing = self.changing.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut kept = self.kept();
        if let Some(before) = kept.iter().position(|before| before.same(&report)) {
            report.count = kept.remove(before).count.saturating_add(1);
        }
        kept.push(report);
        kept.drain(..kept.len().saturating_sub(MOST));
        fs::create_dir_all(&self.folder)?;
        // Whole or not at all: written beside, then renamed over.
        let beside = self.file().with_extension("json.new");
        fs::write(&beside, serde_json::to_vec_pretty(&kept)?).and_then(|()| fs::rename(&beside, self.file()))
    }
}

/// This run's, once the program named their folder.
static REPORTS: OnceLock<Reports> = OnceLock::new();

/// Where reports go: beside the logs, in Kitokey's own state.
pub fn folder() -> Option<PathBuf> {
    crate::log::state().map(|state| state.join("reports"))
}

/// Keeps this run's reports in `folder`: the first one named.
pub fn keep_in(folder: &Path) {
    let _ = REPORTS.set(Reports::of(folder.into()));
}

/// This run's reports, the last seen at the end.
pub fn kept() -> Vec<Report> {
    REPORTS.get().map(Reports::kept).unwrap_or_default()
}

/// Reports an error seen in `program`, which ran with `model`. A report that cannot be made or written is one
/// line of the log, without the path it could not write, and changes nothing else.
pub fn report(program: &str, seen: Seen, model: Option<&str>) {
    let Some(reports) = REPORTS.get() else { return };
    if MAKING.replace(true) {
        return;
    }
    let code = seen.code.clone();
    match reports.add(program, seen, model) {
        Ok(()) => tracing::warn!(program, code, "shell.error_reported"),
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
    let mut version = [0u8; 32];
    let mut length = version.len();
    // SAFETY: the name ends with its nul; the system writes `length` bytes at most in `version`, which is ours.
    let read = unsafe {
        libc::sysctlbyname(
            c"kern.osproductversion".as_ptr(),
            version.as_mut_ptr().cast(),
            &mut length,
            std::ptr::null_mut(),
            0,
        )
    };
    let said = std::ffi::CStr::from_bytes_until_nul(&version).ok()?.to_str().ok()?;
    (read == 0 && super::is_name(said, ".")).then(|| said.to_string())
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
