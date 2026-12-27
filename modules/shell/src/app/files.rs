//! What Kitokey opens or writes outside itself: dates, calendar files, exports, folders, logs, pages.

use crate::*;

/// A meeting's diagnostic, for the page to copy: every program's log lines of its makings, then
/// each track's level — nothing of the meeting, which no line holds (D29).
#[tauri::command]
pub(crate) async fn diagnostic(shell: State<'_, Shell>, name: String) -> Result<String, Told> {
    if !shell.settings().developer {
        return Err(shell.told(Failure::Unexpected, "the developer mode is off"));
    }
    let session = session_folder(&shell, &name)?;
    let folder = log::folder().ok_or_else(|| shell.told(Failure::Unexpected, "this system names no folder for logs"))?;
    // Each track's level beside the logs: whether a side was heard at all, in numbers (D39) —
    // read away from the window's thread, an hour of tracks taking a second.
    tauri::async_runtime::spawn_blocking(move || {
        let lines = log::diagnostic(&folder, &name);
        let levels = kitokey_shell::levels::levels(&session);
        if lines.is_empty() { levels } else { format!("{lines}\n{levels}") }
    })
    .await
    .map_err(|error| shell.told(Failure::Unexpected, error))
}

/// A failure of the window's page, as it reports its own (D29): an error, its kind and where in
/// the page's code — never its sentence ([`errors::page::failed`]).
#[tauri::command]
pub(crate) fn page_failed(kind: String, file: String, line: u32, column: u32) {
    errors::page::failed(&kind, &file, line, column);
}

/// Opens the logs' folder in the system's file manager, made when nothing was logged yet.
#[tauri::command]
pub(crate) fn open_logs(shell: State<'_, Shell>) -> Result<(), Told> {
    let folder = log::folder().ok_or_else(|| shell.told(Failure::FolderNotOpened, "this system names no folder for logs"))?;
    std::fs::create_dir_all(&folder).map_err(|error| shell.told(Failure::FolderNotOpened, error))?;
    opening(&shell, &folder)
}

/// What a meeting's lines offer to the calendar (D115, D260): the day they are read against — the meeting's own, as its
/// folder or its session.json says it, or the one the user set — and each one's date and event, or none.
#[derive(serde::Serialize)]
pub(crate) struct Resolved {
    day: String,
    dates: Vec<Option<Offered>>,
}

#[derive(serde::Serialize)]
struct Offered {
    id: String,
    date: String,
}

#[tauri::command]
pub(crate) fn dates_resolved(
    shell: State<'_, Shell>,
    name: String,
    lines: Vec<dates::Line>,
    made: Option<String>,
    day: Option<String>,
) -> Option<Resolved> {
    let day = match day {
        Some(day) => chrono::NaiveDate::parse_from_str(&day, "%Y-%m-%d").ok()?,
        None => sessions::day(&shell.settings().sessions, &name)?,
    };
    let said = |date: chrono::NaiveDate| date.format("%Y-%m-%d").to_string();
    let offered = dates::offered(&lines, made.as_deref(), day).into_iter();
    Some(Resolved {
        day: said(day),
        dates: offered
            .map(|offer| offer.map(|dates::Offer { id, date }| Offered { id, date: said(date) }))
            .collect(),
    })
}

/// One ticked date, as the page shows it: its day, the action's what and who, its passage, the meeting's name.
#[derive(serde::Deserialize)]
pub(crate) struct Ticked {
    date: String,
    what: String,
    who: Option<String>,
    passage: Option<String>,
    meeting: String,
}

/// Opens Google Calendar's own screen on a ticked date, the event pre-filled and unsaved (D115): nothing leaves
/// before this gesture. A confidential meeting's only once the page asked again and the user confirmed (`confirmed`,
/// PDR-0007 §4, amended 2026-11-24, #1319): unconfirmed, refused here, whatever the page showed.
#[tauri::command]
pub(crate) fn date_google(shell: State<'_, Shell>, name: String, item: Ticked, confirmed: Option<bool>) -> Result<(), Told> {
    if confirmed != Some(true) && confidential::marked(&session_folder(&shell, &name)?) {
        return Err(shell.told(
            Failure::LinkNotOpened,
            "a confidential meeting's dates leave only once confirmed again",
        ));
    }
    let date = chrono::NaiveDate::parse_from_str(&item.date, "%Y-%m-%d").map_err(|error| shell.told(Failure::LinkNotOpened, error))?;
    let event = dates::Event {
        date,
        what: &item.what,
        who: item.who.as_deref(),
        passage: item.passage.as_deref(),
        meeting: &item.meeting,
    };
    browsing(&shell, dates::google(&event))
}

/// Where the ticked dates go as an `.ics`, chosen in the system's own dialog, its name the meeting's; none when the
/// user closes it (D115). Allowed for a confidential meeting: the file stays on this computer (PDR-0007).
#[tauri::command]
pub(crate) async fn dates_file_chosen(app: AppHandle, name: String) -> Option<PathBuf> {
    use tauri_plugin_dialog::DialogExt;
    let folder = sessions::folder(&app.state::<Shell>().settings().sessions, &name)?;
    let chosen = app
        .dialog()
        .file()
        .set_file_name(format!("{}.ics", named(&folder)))
        .add_filter("iCalendar", &["ics"]);
    chosen.blocking_save_file()?.into_path().ok()
}

/// Where a meeting's summary is exported (D121), chosen in the system's own dialog, its name the meeting's and its
/// extension the format's; none when the user closes it. Allowed for a confidential meeting: the user exports it
/// explicitly, and the file stays on this computer (PDR-0007, amended 2026-11-24).
#[tauri::command]
pub(crate) async fn export_file_chosen(app: AppHandle, name: String, format: exporting::Format) -> Option<PathBuf> {
    use tauri_plugin_dialog::DialogExt;
    let folder = sessions::folder(&app.state::<Shell>().settings().sessions, &name)?;
    let (filter, ext) = match format {
        exporting::Format::Pdf => ("PDF", "pdf"),
        exporting::Format::Md => ("Markdown", "md"),
    };
    let chosen = app
        .dialog()
        .file()
        .set_file_name(format!("{}.{ext}", named(&folder)))
        .add_filter(filter, &[ext]);
    chosen.blocking_save_file()?.into_path().ok()
}

/// Writes a meeting's summary at `to` as a PDF or Markdown, by `kitokey-export` (`exporting/v1`, D121): the summary
/// alone, its title the meeting's, in the page's language.
#[tauri::command(async)]
pub(crate) fn meeting_export(shell: State<'_, Shell>, name: String, format: exporting::Format, to: PathBuf) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let language = shell.language();
    let said = words::exported(language);
    let meeting = meeting_said(&folder, language);
    let kept = speakers::read(&folder);
    let (me, others) = kept.sides(said.me, said.others);
    let input = exporting::Input {
        to: &to,
        name: &meeting,
        transcript: said.transcript,
        me,
        others,
        time: said.time,
        speaker: said.speaker,
        text: said.text,
        dates: None,
    };
    let tag = match language {
        Language::French => "fr",
        Language::English => "en",
    };
    exporting::file(&program("kitokey-export", "KITOKEY_EXPORT"), &folder, format, tag, &input)
        .inspect(|()| {
            tracing::info!(format = format.name(), "shell.meeting_exported");
            shell.exported.lock().unwrap().insert(folder.clone(), to.clone());
        })
        .map_err(|why| shell.told(why.told(Failure::ExportNotWritten), why))
}

/// Writes the ticked dates at `to` as an `.ics`, by `kitokey-export` (`exporting/v1`'s `ics`, D115): each a
/// whole day, its title and notes as the page shows them, its UID stable for the summary and the action.
#[tauri::command(async)]
pub(crate) fn dates_ics(shell: State<'_, Shell>, name: String, to: PathBuf, dates: Vec<exporting::Dated>) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let language = shell.language();
    let said = words::exported(language);
    let meeting = meeting_said(&folder, language);
    // Each side by the name the user gave it (#1205), else the page's word.
    let kept = speakers::read(&folder);
    let (me, others) = kept.sides(said.me, said.others);
    let input = exporting::Input {
        to: &to,
        name: &meeting,
        transcript: said.transcript,
        me,
        others,
        time: said.time,
        speaker: said.speaker,
        text: said.text,
        dates: Some(&dates),
    };
    let tag = match language {
        Language::French => "fr",
        Language::English => "en",
    };
    exporting::ics(&program("kitokey-export", "KITOKEY_EXPORT"), &folder, tag, &input)
        .inspect(|()| tracing::info!(dates = dates.len(), "shell.dates_saved"))
        .map_err(|why| shell.told(why.told(Failure::DatesNotSaved), why))
}

/// « À propos »'s links (D123): a closed list of addresses the shell opens in the system's browser. The page names
/// one by its word — `source`, `licences`, `privacy` —, never hands an address: any other word is refused.
#[tauri::command]
pub(crate) fn about_open(shell: State<'_, Shell>, which: String) -> Result<(), Told> {
    let address: std::ffi::OsString = match which.as_str() {
        "source" => "https://github.com/NapkinStack/kitokey".into(),
        // The notice its package laid beside the program, read with no network; the repository's copy only for a
        // build run from the tree (D208, #1331).
        "licences" => std::env::current_exe()
            .ok()
            .and_then(|program| kitokey_shell::notices::installed(&program))
            .map_or_else(|| kitokey_shell::notices::ON_THE_FORGE.into(), PathBuf::into_os_string),
        "privacy" => match shell.language() {
            Language::French => "https://kitokey.com/fr/privacy/".into(),
            Language::English => "https://kitokey.com/en/privacy/".into(),
        },
        _ => return Err(shell.told(Failure::LinkNotOpened, "« À propos » has no such link")),
    };
    browsing(&shell, &address)
}

/// Opens an address in the system's browser; `KITOKEY_BROWSER` names another program, as the e2e's stand-in that
/// writes down the address it is handed and opens nothing.
pub(crate) fn browsing(shell: &Shell, address: impl AsRef<std::ffi::OsStr>) -> Result<(), Told> {
    by_the_system(&[address.as_ref()], false).map_err(|error| shell.told(Failure::LinkNotOpened, error))
}

/// Hands an address, a folder or a file to show to the program the system opens it with, `KITOKEY_BROWSER` in its place
/// when named. With `waited`, its refusal is this function's; else it is not known.
fn by_the_system(what: &[&std::ffi::OsStr], waited: bool) -> std::io::Result<()> {
    let opener = std::env::var_os("KITOKEY_BROWSER").map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(windows) {
            "explorer"
        } else {
            "xdg-open"
        })
    });
    let mut started = kitokey_shell::background::command(opener).args(what).spawn()?;
    if waited {
        return kitokey_shell::background::ended(started);
    }
    // Waited for on a thread of its own, so that nothing of it is left in the system's table.
    std::thread::spawn(move || started.wait());
    Ok(())
}

/// Opens a session's folder in the system's file manager.
#[tauri::command]
pub(crate) fn open_folder(shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    opening(&shell, &session_folder(&shell, &name)?)
}

/// Shows the file last exported from a meeting's page in the system's file manager (D282, [`kitokey_shell::folders::shown`]):
/// the one the shell kept, never one the page names. On the Mac `open` ends at once, and says when it was refused.
#[tauri::command(async)]
pub(crate) fn open_exported(shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let file = shell.exported.lock().unwrap().get(&session_folder(&shell, &name)?).cloned();
    let file = file.ok_or_else(|| shell.told(Failure::FolderNotOpened, "nothing was exported from this meeting"))?;
    let shown = kitokey_shell::folders::shown(&file, cfg!(target_os = "macos"))
        .ok_or_else(|| shell.told(Failure::FolderNotOpened, "the exported file is not there"))?;
    by_the_system(&shown, cfg!(target_os = "macos")).map_err(|error| shell.told(Failure::FolderNotOpened, error))
}

/// Opens a folder in the system's file manager. One that is gone is refused here: the system's program starts all the
/// same, and says nothing back.
pub(crate) fn opening(shell: &Shell, folder: &Path) -> Result<(), Told> {
    if !folder.is_dir() {
        return Err(shell.told(Failure::FolderNotOpened, "the folder is not there"));
    }
    by_the_system(&[folder.as_os_str()], false).map_err(|error| shell.told(Failure::FolderNotOpened, error))
}

/// « Exporter chaque compte rendu » (D109): the summary just written, written to the folder chosen
/// too, by `kitokey-export` (`exporting/v1`), named by its meeting's folder; never a confidential
/// meeting's, a folder chosen being one a service may copy (D60). Not written there, it is said on
/// its page until it is.
pub(crate) fn export_written(shell: &Shell, folder: &Path) {
    let Some(chosen) = shell.settings().export else {
        return;
    };
    if confidential::marked(folder) {
        return;
    }
    // The example tried is an invented meeting: nothing of it in the user's folder (D126).
    if shell.examples.lock().unwrap().contains(folder) {
        return;
    }
    let language = shell.language();
    let said = words::exported(language);
    let name = meeting_said(folder, language);
    let to = chosen.join(format!("{}.md", named(folder)));
    // Each side by the name the user gave it (#1205), else the page's word.
    let kept = speakers::read(folder);
    let (me, others) = kept.sides(said.me, said.others);
    let input = exporting::Input {
        to: &to,
        name: &name,
        transcript: said.transcript,
        me,
        others,
        time: said.time,
        speaker: said.speaker,
        text: said.text,
        dates: None,
    };
    let tag = match language {
        Language::French => "fr",
        Language::English => "en",
    };
    match exporting::markdown(&program("kitokey-export", "KITOKEY_EXPORT"), folder, tag, &input) {
        Ok(()) => {
            tracing::info!("shell.exported");
            shell.not_exported.lock().unwrap().remove(folder);
        }
        Err(why) => {
            tracing::warn!(detail = %why, "shell.export_failed");
            shell.not_exported.lock().unwrap().insert(folder.to_path_buf(), why.late());
        }
    }
}
