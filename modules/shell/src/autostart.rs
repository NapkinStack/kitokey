//! Kitokey started with the user's session (D32), as the desktop's convention has it: an
//! entry in the user's autostart folder ([XDG Autostart]). The file is the setting — what the
//! desktop's own tools change of it is what Settings show. Kitokey writes it once by itself,
//! at its first start, and never again: once turned off, it stays off.
//!
//! [XDG Autostart]: https://specifications.freedesktop.org/autostart-spec/latest/
//!
//! On Windows, the package declares a startup task, off until the user turns it on with
//! Settings' switch (D84, #1085): [`StartupTask`] is read and changed, Windows' Startup settings
//! are the setting, and nothing is written under `AppData\Roaming\autostart`, which Windows never
//! reads. Outside a package — the zip —, there is no task, and Settings offer nothing.
//!
//! On macOS, the app is a login item, off until the user turns it on with the same switch (#642; App Review 2.4.5 iii:
//! nothing opens at login without the user's consent): [`SMAppService`] is read and changed, System Settings › General ›
//! Login Items & Extensions are the setting. Outside its bundle there is no login item, and Settings offer nothing.
//!
//! [`SMAppService`]: https://developer.apple.com/documentation/servicemanagement/smappservice
//! [`StartupTask`]: https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::settings;

/// The entry's name: the package's own desktop entry's.
pub const NAME: &str = "com.napkinstack.Kitokey.desktop";

/// Wholeheard's entry, before D86: its program gone with its package, it starts nothing.
pub const NAME_BEFORE: &str = "dev.wholeheard.Wholeheard.desktop";

/// The tray alone, no window (D17); `TryExec`: a removed package starts nothing.
const ENTRY: &str = "[Desktop Entry]\n\
    Type=Application\n\
    Name=Kitokey\n\
    Comment=Offers to record a call as it starts\n\
    Comment[fr]=Propose d’enregistrer un appel dès qu’il commence\n\
    Exec=kitokey\n\
    TryExec=kitokey\n\
    Icon=com.napkinstack.Kitokey\n\
    Terminal=false\n";

/// Where the entry is on this system: the user's configuration's `autostart` folder; none on
/// Windows and macOS, whose session starts the package's task or the login item instead.
pub fn file() -> Option<PathBuf> {
    if cfg!(any(windows, target_os = "macos")) {
        return None;
    }
    dirs::config_dir().map(|folder| folder.join("autostart").join(NAME))
}

/// Whether the session starts Kitokey: the entry is there, and neither hidden nor turned off
/// by GNOME's key.
pub fn on(entry: &Path) -> bool {
    let Ok(text) = fs::read_to_string(entry) else {
        return false;
    };
    let mut group = "";
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            group = line;
            continue;
        }
        if group != "[Desktop Entry]" {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match (key.trim(), value.trim()) {
            ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false") => return false,
            _ => {}
        }
    }
    true
}

/// Turns it on — the entry written whole — or off — the entry taken away.
pub fn set(entry: &Path, on: bool) -> io::Result<()> {
    if !on {
        return match fs::remove_file(entry) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            done => done,
        };
    }
    if let Some(folder) = entry.parent() {
        fs::create_dir_all(folder)?;
    }
    let draft = entry.with_extension("desktop.part");
    fs::write(&draft, ENTRY).and_then(|()| fs::rename(&draft, entry)).inspect_err(|_| {
        let _ = fs::remove_file(&draft);
    })
}

/// At a start, before `first`: Wholeheard's entry, when there is one, becomes Kitokey's — on if it
/// was on, off if it was turned off — and is taken away. True when there was one.
pub fn carry_over(before: &Path, entry: &Path) -> io::Result<bool> {
    if !before.exists() {
        return Ok(false);
    }
    if on(before) {
        set(entry, true)?;
    }
    set(before, false)?;
    Ok(true)
}

/// At a start: the entry written when the settings say it never was, and that it was, kept in
/// them. True when it was written now. A settings file that cannot be read writes nothing.
pub fn first(entry: &Path, settings_file: &Path) -> io::Result<bool> {
    let mut settings = settings::read(settings_file).map_err(|why| io::Error::new(io::ErrorKind::InvalidData, why.detail))?;
    if settings.autostart.is_some() {
        return Ok(false);
    }
    set(entry, true)?;
    settings.autostart = Some(true);
    settings::write(settings_file, &settings)?;
    Ok(true)
}

/// What the start did of the entry: Wholeheard's carried over, then Kitokey's written once.
#[derive(Debug)]
pub struct AtStart {
    /// `carry_over`'s answer: true when Wholeheard's entry was there.
    pub carried: io::Result<bool>,
    /// `first`'s answer: true when Kitokey's was written now.
    pub written: io::Result<bool>,
}

/// At a start, in this order: Wholeheard's entry carried over (D86), then Kitokey's written when
/// the settings say it never was (D32). The carrying over comes first: the settings carried from
/// Wholeheard say its entry was written once, so `first` alone would leave the session starting
/// nothing.
pub fn at_start(entry: &Path, settings_file: &Path) -> AtStart {
    let carried = carry_over(&entry.with_file_name(NAME_BEFORE), entry);
    let written = first(entry, settings_file);
    AtStart { carried, written }
}

/// The startup task's `TaskId`, as the package's manifest declares it (`install`, D84).
pub const TASK_ID: &str = "KitokeyStartupTask";

/// Windows' state of the package's startup task, as `StartupTaskState` names it; on macOS, the login item's, in the
/// same words: `DisabledByUser` is one that waits for the user's approval in System Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Disabled,
    DisabledByUser,
    Enabled,
    DisabledByPolicy,
    EnabledByPolicy,
}

/// Who holds the switch when Kitokey cannot move it: the user, in the system's own settings — never
/// turned back on by Kitokey —, or a policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Held {
    User,
    Policy,
}

/// What Settings show of a task: on or off, and who holds it when Kitokey cannot change it.
pub fn shown(task: Task) -> (bool, Option<Held>) {
    match task {
        Task::Enabled => (true, None),
        Task::Disabled => (false, None),
        Task::DisabledByUser => (false, Some(Held::User)),
        Task::DisabledByPolicy => (false, Some(Held::Policy)),
        Task::EnabledByPolicy => (true, Some(Held::Policy)),
    }
}

/// Whether an error macOS gives to « on » or « off » leaves nothing more to say: the state asked for is there already, or
/// the user holds the item in System Settings, which the switch's own line then says ([`shown`]).
pub fn settled(on: bool, now: Task) -> bool {
    let (is_on, held) = shown(now);
    is_on == on || held == Some(Held::User)
}

/// The package's startup task as Windows holds it now, or the app's login item as macOS does; none outside a package or
/// a bundle, nor on Linux.
pub fn task() -> Result<Option<Task>, String> {
    #[cfg(windows)]
    return windows_task::read();
    #[cfg(target_os = "macos")]
    return login_item::read();
    #[cfg(not(any(windows, target_os = "macos")))]
    Ok(None)
}

/// Asks the system to turn the task or the login item on, or turns it off. Refused because the user, or a policy on
/// Windows, holds it off, it is no error: the state read next says who holds it.
pub fn turn(on: bool) -> Result<(), String> {
    #[cfg(windows)]
    return windows_task::turn(on);
    #[cfg(target_os = "macos")]
    return login_item::turn(on);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = on;
        Err("this system names no folder for the session's start".to_string())
    }
}

/// How long the system is waited for, on a thread of its own — never the window's.
#[cfg(any(windows, target_os = "macos"))]
const WAIT: std::time::Duration = std::time::Duration::from_secs(5);

#[cfg(any(windows, target_os = "macos"))]
fn waited<T: Send + 'static>(ask: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    let (sent, received) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sent.send(ask());
    });
    received
        .recv_timeout(WAIT)
        .map_err(|_| format!("the system did not answer within {} s", WAIT.as_secs()))?
}

/// The app's login item, through `SMAppService.mainApp` (macOS 13 and later).
#[cfg(target_os = "macos")]
mod login_item {
    use objc2_foundation::{NSBundle, NSError};
    use objc2_service_management::{SMAppService, SMAppServiceStatus};

    use super::{Task, waited};

    fn named(error: &NSError) -> String {
        format!("{} {}", error.domain(), error.code())
    }

    /// Whether Kitokey runs from its bundle: only an app has a login item.
    fn bundled() -> bool {
        NSBundle::mainBundle().bundleIdentifier().is_some()
    }

    fn state(status: SMAppServiceStatus) -> Result<Task, String> {
        Ok(match status {
            SMAppServiceStatus::Enabled => Task::Enabled,
            // Not found: never registered yet, as macOS says it before the first time.
            SMAppServiceStatus::NotRegistered | SMAppServiceStatus::NotFound => Task::Disabled,
            SMAppServiceStatus::RequiresApproval => Task::DisabledByUser,
            other => return Err(format!("macOS names a state of the login item Kitokey does not know: {}", other.0)),
        })
    }

    pub fn read() -> Result<Option<Task>, String> {
        waited(|| {
            // SAFETY: the app's own item, there since macOS 13 — Kitokey asks for 14.6 —, and a property read of it.
            bundled()
                .then(|| state(unsafe { SMAppService::mainAppService().status() }))
                .transpose()
        })
    }

    pub fn turn(on: bool) -> Result<(), String> {
        waited(move || {
            if !bundled() {
                return Err("Kitokey was not started from its app".to_string());
            }
            // SAFETY: as in `read`; both calls take no argument but the error they give back.
            let item = unsafe { SMAppService::mainAppService() };
            if on {
                unsafe { item.registerAndReturnError() }
            } else {
                unsafe { item.unregisterAndReturnError() }
            }
            .or_else(|error| {
                // SAFETY: as in `read`.
                let now = state(unsafe { item.status() })?;
                if super::settled(on, now) { Ok(()) } else { Err(named(&error)) }
            })
        })
    }
}

/// The startup task, through `Windows.ApplicationModel.StartupTask` (Windows 10, version 1607 and later).
#[cfg(windows)]
mod windows_task {
    use windows::{
        ApplicationModel::{Package, StartupTask, StartupTaskState},
        core::{HRESULT, HSTRING},
    };

    use super::{TASK_ID, Task};

    /// `APPMODEL_ERROR_NO_PACKAGE`: the process has no package's identity.
    const NO_PACKAGE: HRESULT = HRESULT::from_win32(15_700);

    fn waited<T: Send + 'static>(ask: impl FnOnce() -> windows::core::Result<T> + Send + 'static) -> Result<T, String> {
        super::waited(move || ask().map_err(|error| error.to_string()))
    }

    /// The package's task; none when Windows did not start Kitokey from a package.
    fn startup_task() -> windows::core::Result<Option<StartupTask>> {
        match Package::Current() {
            Ok(_) => StartupTask::GetAsync(&HSTRING::from(TASK_ID))?.join().map(Some),
            Err(error) if error.code() == NO_PACKAGE => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn named(state: StartupTaskState) -> Result<Task, String> {
        Ok(match state {
            StartupTaskState::Disabled => Task::Disabled,
            StartupTaskState::DisabledByUser => Task::DisabledByUser,
            StartupTaskState::Enabled => Task::Enabled,
            StartupTaskState::DisabledByPolicy => Task::DisabledByPolicy,
            StartupTaskState::EnabledByPolicy => Task::EnabledByPolicy,
            other => {
                return Err(format!(
                    "Windows names a state of the startup task Kitokey does not know: {}",
                    other.0
                ));
            }
        })
    }

    pub fn read() -> Result<Option<Task>, String> {
        waited(|| startup_task()?.map(|task| task.State()).transpose())?
            .map(named)
            .transpose()
    }

    pub fn turn(on: bool) -> Result<(), String> {
        let turned = waited(move || {
            let Some(task) = startup_task()? else {
                return Ok(false);
            };
            if on {
                task.RequestEnableAsync()?.join()?;
            } else {
                task.Disable()?;
            }
            Ok(true)
        })?;
        turned
            .then_some(())
            .ok_or_else(|| "Kitokey was not started from its package".to_string())
    }
}
