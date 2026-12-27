//! Settings: shown, saved, the agreement to online services, the minutes' and keyboard's.

use crate::*;
pub(crate) use kitokey_shell::settings::models_folder;

/// What the agreement page shows before a meeting first leaves for a host (D11's fifth board):
/// to whom, with which model, and what goes — the transcript, its length and how many words; the
/// context the user attached, how many words —; the audio stays. And whether Kitokey's own engine
/// could write them on this computer instead, its model here (D219).
#[derive(serde::Serialize)]
pub(crate) struct Agreement {
    host: String,
    model: String,
    seconds: f64,
    words: usize,
    context_words: Option<usize>,
    here: bool,
}

#[tauri::command]
pub(crate) async fn agreement_shown(shell: State<'_, Shell>, name: String) -> Result<Agreement, Told> {
    let folder = session_folder(&shell, &name)?;
    // Said confidential: nothing is sent, nothing is asked (D60).
    if confidential::marked(&folder) {
        return Err(shell.told(Failure::Confidential, format!("{name} is confidential: nothing is sent")));
    }
    let settings = shell.read_or_told()?;
    let (Some(provider), Some(model)) = (settings.minutes_provider, settings.minutes_model) else {
        return Err(shell.told(Failure::NoneChosen, "no one is chosen to write the minutes"));
    };
    let meeting::Read::Present(transcript) = meeting::transcript(&folder) else {
        return Err(shell.told(Failure::NoTranscript, format!("{name} has no transcript to send")));
    };
    let words = |text: &str| text.split_whitespace().count();
    let listed = sessions::list(&settings.sessions, None)
        .into_iter()
        .find(|listed| listed.folder == folder);
    let said_until = transcript.segments.iter().map(|segment| segment.end).fold(0.0, f64::max);
    Ok(Agreement {
        host: providers::host(&provider).unwrap_or(provider),
        model,
        seconds: listed.and_then(|listed| listed.seconds).unwrap_or(said_until),
        words: transcript.segments.iter().map(|segment| words(&segment.text)).sum(),
        context_words: std::fs::read_to_string(folder.join("context.txt"))
            .ok()
            .map(|context| words(&context))
            .filter(|&n| n > 0),
        here: llm_serving().is_some(),
    })
}

/// The user's word: this meeting is sent; and, when they ticked it, the host is agreed to for the
/// next ones, kept in the settings.
#[tauri::command]
pub(crate) fn agreed(app: AppHandle, shell: State<'_, Shell>, name: String, host: String, remember: bool) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    if confidential::marked(&folder) {
        return Err(shell.told(Failure::Confidential, format!("{name} is confidential: nothing is sent")));
    }
    // The word given is for the host the page showed: chosen otherwise meanwhile, nothing goes.
    let read = shell.read_or_told()?;
    let named = read.minutes_provider.clone().zip(read.minutes_model.clone());
    let now = read.minutes_provider.as_deref().and_then(providers::host);
    if now.as_deref() != Some(host.as_str()) {
        return Err(shell.told(Failure::ProviderChanged, format!("the minutes are no longer written by {host}")));
    }
    if remember {
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        // Kept only for the host shown, as the file still names it.
        if settings.minutes_provider.as_deref().and_then(providers::host).as_deref() != Some(host.as_str()) {
            return Err(shell.told(Failure::ProviderChanged, format!("the minutes are no longer written by {host}")));
        }
        settings.minutes_agreed = Some(host.clone());
        shell.write_or_told(&settings)?;
        *shell.settings.lock().unwrap() = settings;
    }
    let again = shell
        .asked_again
        .lock()
        .unwrap()
        .remove(&folder)
        .filter(|asked| asked.named == named)
        .map(|asked| asked.choice);
    write_minutes(&app, folder, Some(&host), again);
    look_again(&app);
    Ok(())
}

/// Written on this computer instead, for these minutes and the next ones (D219): saved as Settings' « Sur cet
/// ordinateur » saves it, no model named, so that « Recommandé » goes on following this computer (D226); nothing is
/// agreed to, nothing leaves.
#[tauri::command]
pub(crate) fn local_instead(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    if llm_serving().is_none() {
        return Err(shell.told(Failure::ModelUnnamed, "Kitokey's own engine has no model here"));
    }
    {
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        settings.minutes_provider = None;
        settings.minutes_model = None;
        shell.write_or_told(&settings)?;
        *shell.settings.lock().unwrap() = settings;
    }
    make_minutes(&app, folder);
    look_again(&app);
    Ok(())
}

/// One of the models to download: its file, its size, what it is good for — none when
/// this build has no sentence for it —, whether it is here, the one in use, the default one.
#[derive(serde::Serialize)]
pub(crate) struct Offered {
    file: &'static str,
    bytes: u64,
    good: Option<&'static str>,
    here: bool,
    /// By its path: a file of the same name the person chose in another folder is not it (D222).
    used: bool,
    recommended: bool,
}

/// The models Settings offer to transcribe with: the list held's (D40, ADR-0010).
pub(crate) fn offered() -> Vec<registry::Listed> {
    registry::list().listed.clone()
}

/// Where the list read again is kept, beside the models' folder (D241).
pub(crate) fn kept_list() -> PathBuf {
    models_folder().with_file_name("models.list")
}

/// Where the list is read again from — or, for whoever tries Kitokey, `KITOKEY_REGISTRY`.
pub(crate) fn registry_address() -> String {
    std::env::var("KITOKEY_REGISTRY").unwrap_or_else(|_| registry::ADDRESS.to_owned())
}

/// Reads the list again when Settings open, with no gesture (D221): taken only signed by the key
/// built in and newer than the one held, it rules from now on, kept on disk (D241) — `true`, the page is
/// drawn again with it. Refused, the list held stays; the page says it once, an error the first
/// time and `false` after (#826). Nothing read, the network away, is said to the log alone. With no key built in nothing is asked (D56).
#[tauri::command]
pub(crate) async fn registry_refresh(shell: State<'_, Shell>) -> Result<bool, ()> {
    let address = registry_address();
    let host = registry::host(&address).to_owned();
    let read = tauri::async_runtime::spawn_blocking(move || registry::held().read_again(&address, registry::PUBLIC_KEY)).await;
    match read.unwrap_or_else(|error| registry::ReadAgain::Refused(error.to_string())) {
        registry::ReadAgain::Taken => {
            tracing::info!(host = %host, models = offered().len(), "shell.registry_read");
            // Minutes that wait for a model the list names no more wait for the one it recommends (D241).
            for file in shell.llm_waiting.lock().unwrap().values_mut() {
                *file = llm::written_by((llm::MARKER.into(), file.clone()), &models_folder()).1;
            }
            Ok(true)
        }
        registry::ReadAgain::Kept => Ok(false),
        registry::ReadAgain::Unread(detail) => {
            tracing::warn!(host = %host, detail = %detail, "shell.registry_unread");
            Ok(false)
        }
        registry::ReadAgain::Again(detail) => {
            tracing::warn!(host = %host, detail = %detail, said = false, "shell.registry_refused");
            Ok(false)
        }
        registry::ReadAgain::Refused(detail) => {
            tracing::warn!(host = %host, detail = %detail, said = true, "shell.registry_refused");
            Err(())
        }
    }
}

/// A Whisper model the settings page offers.
#[derive(serde::Serialize)]
pub(crate) struct Model {
    path: PathBuf,
    name: String,
    bytes: u64,
}

/// The voices step's model as its card says it (D223).
#[derive(serde::Serialize)]
pub(crate) struct VoicesModel {
    /// Its own name, the same in every language.
    name: &'static str,
    here: bool,
    left: Vec<LeftShown>,
}

/// The service chosen for the voices, as Settings show it (D239).
#[derive(serde::Serialize)]
pub(crate) struct VoicesNamed {
    address: String,
    model: String,
}

/// Here once its two files are, or those of an entry that left the list (D241).
fn voices_model(service: bool) -> VoicesModel {
    VoicesModel {
        name: "3D-Speaker CAM++",
        here: voices_here().is_some(),
        left: voices_gone(service),
    }
}

/// What the settings page shows: the choices as they stand, the models on this computer, and
/// why the file is not written when it could not be read.
#[derive(serde::Serialize)]
pub(crate) struct SettingsShown {
    /// The shortcut's keys as the desktop granted them, and whether its keyboard settings, where
    /// they change, can be opened from here.
    shortcut: Option<String>,
    shortcut_settings: bool,
    sessions: PathBuf,
    /// The same, as people write it: from their home, with a tilde.
    sessions_said: String,
    /// The folder every summary is written to too, said so; none, none (D109).
    export_said: Option<String>,
    after: After,
    reminder: bool,
    /// J, K and « ? » taken as shortcuts (D128).
    single_keys: bool,
    /// The voices step after a transcript, and its question (D202).
    voices: bool,
    voices_model: VoicesModel,
    /// The service that tells the voices (D239), its key never; and those proposed.
    voices_service: Option<VoicesNamed>,
    telling: Vec<providers::Hearing>,
    /// A call another application starts is offered to be recorded (D30).
    offer: bool,
    /// Kitokey starts with the user's session (D32): its entry, as the desktop reads it; on
    /// Windows, the package's startup task, as Windows holds it (D84).
    autostart: bool,
    /// Whether the switch is offered: not on Windows outside a package, which has no task.
    autostart_offered: bool,
    /// Where a summary can be sent (D110): names, kinds, addresses as shown — never one whole.
    destinations: Vec<kitokey_shell::destinations::Destination>,
    /// The version this program says, as `--version` does: shown in « Général »'s « À propos » (#1089, D123).
    version: &'static str,
    /// How its updates come, said in « À propos » (D123, PDR-0001, PDR-0004): `store` on Windows (the Microsoft
    /// Store), `packages` on Linux (the system's package manager, Copr or a PPA); none on macOS, not yet released.
    updates: Option<&'static str>,
    /// Who holds the switch when Kitokey cannot move it: the user in Windows, or a policy.
    autostart_held: Option<autostart::Held>,
    keep_audio: KeepAudio,
    model: PathBuf,
    /// Who hears: the model above, Apple's SpeechAnalyzer (D42), or a service the user named (D43),
    /// its address, model and the host agreed to; its key never: the keyring holds it.
    engine: Engine,
    transcription_provider: Option<String>,
    transcription_model: Option<String>,
    transcription_agreed: Option<String>,
    /// The service that transcribes no more and was chosen, said until the person chooses again (#1802).
    transcription_withdrawn: Option<&'static str>,
    models: Vec<Model>,
    /// The short list of models to download, each said by what it is good for (D37).
    offered: Vec<Offered>,
    /// The services kept for a meeting alone, which Settings can forget (D250).
    services_kept: Vec<services_kept::Listed>,
    /// The services that hear, offered by name (D63).
    hearing: Vec<providers::Hearing>,
    /// The language meetings are spoken in, none: detected; and those offered first (D65).
    meeting_language: Option<String>,
    languages: Vec<(&'static str, &'static str)>,
    /// The language Kitokey speaks, chosen by the user (D64): `fr`, `en`; none, the system's.
    language: Option<&'static str>,
    developer: bool,
    log: Log,
    /// Every window's look (D98).
    appearance: Appearance,
    unreadable: Option<Told>,
    /// The last error seen (D261), what became of its report, and the sending (D265).
    report: Option<errors::reports::Kept>,
    reports_sending: Option<ReportsSending>,
    /// What is left of the trial, said on a trial licence alone, read anew (D83).
    trial: Option<String>,
    /// This build sells Kitokey itself (D139): beside what is left, « Buy Kitokey » and « Restore Purchases ».
    sells: bool,
}

/// The model `kitokey-llm` writes with on this computer: the one the person chose, else the recommended one (D224).
pub(crate) fn llm_chosen(settings: &Settings) -> String {
    let named = settings.minutes_provider.clone().zip(settings.minutes_model.clone());
    let here = named
        .filter(|(provider, _)| llm::is_marker(provider))
        .map(|named| llm::written_by(named, &models_folder()));
    here.map_or_else(llm_own, |(_, model)| model)
}

/// The model `kitokey-llm` writes with when none is named, once one is in Kitokey's models folder (D143, D241).
pub(crate) fn llm_serving() -> Option<String> {
    llm::serving(&models_folder())
}

/// The same, or the one it waits for.
pub(crate) fn llm_own() -> String {
    llm_serving().unwrap_or_else(|| llm::model().into())
}

/// How `kitokey-llm` is started: beside Kitokey's program, its model in the models folder, its pid
/// file in Kitokey's own folder (D143).
pub(crate) fn llm_launch() -> llm::Launch {
    let models = models_folder();
    llm::Launch {
        program: program("kitokey-llm", "KITOKEY_LLM"),
        before: Vec::new(),
        pid_file: models.parent().unwrap_or(&models).join(llm::PID_FILE),
        models,
        idle_after: llm::IDLE_AFTER,
    }
}

/// Settings' start-with-the-session switch: on or off, whether it is offered, and who holds it.
/// The desktop's entry where there is one (D32); else the package's startup task (D84), none
/// outside a package, a task that cannot be read not offered and said in the log.
pub(crate) fn startup_shown() -> (bool, bool, Option<autostart::Held>) {
    if let Some(entry) = autostart::file() {
        return (autostart::on(&entry), true, None);
    }
    match autostart::task() {
        Ok(Some(task)) => {
            let (on, held) = autostart::shown(task);
            (on, true, held)
        }
        Ok(None) => (false, false, None),
        Err(detail) => {
            tracing::warn!(%detail, "shell.startup_task_unread");
            (false, false, None)
        }
    }
}

/// Async, so off the main thread: the licence (D83) and, on Windows, the startup task (D84) are
/// each waited for up to 5 s, which would hold the window's messages.
#[tauri::command]
pub(crate) async fn settings_shown(app: AppHandle, shell: State<'_, Shell>) -> Result<SettingsShown, Told> {
    let (autostart, autostart_offered, autostart_held) = startup_shown();
    let (settings, unreadable) = match shell.reread() {
        Ok(settings) => (settings, None),
        Err(why) => (shell.settings(), Some(shell.told(Failure::SettingsLocked(why.refused), why))),
    };
    let reports_sending = reports_sending(&settings);
    let models = settings::whisper_models(&models_folder(), &settings)
        .into_iter()
        .map(|path| Model {
            // One outside Kitokey's folder says where it is: two files may share a name.
            name: match path.parent() {
                Some(parent) if parent != models_folder() => path.display().to_string(),
                _ => path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
            },
            bytes: std::fs::metadata(&path).map_or(0, |data| data.len()),
            path,
        })
        .collect();
    let trial =
        licence::left(&shell.licence(owner(&app)), &settings.sessions, seconds_now()).map(|left| words::trial_left(left, shell.language()));
    Ok(SettingsShown {
        shortcut: shell.shortcut.lock().unwrap().clone(),
        shortcut_settings: keyboard_settings().is_some(),
        services_kept: services_kept::listed(&settings),
        sessions_said: from_home_said(&settings.sessions),
        export_said: settings.export.as_deref().map(from_home_said),
        sessions: settings.sessions,
        after: settings.after,
        reminder: settings.reminder,
        single_keys: settings.single_keys,
        voices: settings.voices,
        voices_model: voices_model(settings.voices_provider.is_some()),
        voices_service: settings
            .voices_provider
            .clone()
            .zip(settings.voices_model.clone())
            .map(|(address, model)| VoicesNamed { address, model }),
        telling: providers::telling(),
        offer: settings.offer,
        autostart,
        autostart_offered,
        destinations: settings.destinations.clone(),
        version: kitokey_shell::VERSION,
        updates: if cfg!(windows) {
            Some("store")
        } else if cfg!(target_os = "linux") {
            Some("packages")
        } else {
            None
        },
        autostart_held,
        keep_audio: settings.keep_audio,
        model: settings.model.clone(),
        engine: settings.engine,
        transcription_provider: settings.transcription_provider.clone(),
        transcription_model: settings.transcription_model.clone(),
        transcription_agreed: settings.transcription_agreed.clone(),
        transcription_withdrawn: settings.transcription_withdrawn,
        models,
        hearing: providers::hearing(),
        meeting_language: settings.meeting_language.clone(),
        languages: spoken::OFFERED.to_vec(),
        offered: offered()
            .iter()
            .enumerate()
            .map(|(index, listed)| Offered {
                file: model::file(&listed.published),
                bytes: published_at(index).bytes,
                good: listed.good.map(|good| words::offered_good(shell.language(), good)),
                here: models_folder().join(model::file(&listed.published)).is_file(),
                used: models_folder().join(model::file(&listed.published)) == settings.model,
                recommended: model::file(&listed.published) == model::file(&model::DEFAULT),
            })
            .collect(),
        language: settings.language.map(Language::code),
        developer: settings.developer,
        log: settings.log,
        appearance: settings.appearance,
        unreadable,
        report: errors::reports::last(),
        reports_sending,
        trial,
        sells: purchases::sells(),
    })
}

/// A folder as people write it: from their home, with a tilde.
pub(crate) fn from_home_said(folder: &Path) -> String {
    match dirs::home_dir().and_then(|home| folder.strip_prefix(home).ok().map(PathBuf::from)) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => folder.display().to_string(),
    }
}

/// One choice the page changed.
#[derive(serde::Deserialize)]
pub(crate) struct Change {
    sessions: Option<PathBuf>,
    after: Option<After>,
    reminder: Option<bool>,
    offer: Option<bool>,
    autostart: Option<bool>,
    keep_audio: Option<KeepAudio>,
    model: Option<PathBuf>,
    /// Apple's SpeechAnalyzer, or Whisper again (D42); a model chosen is Whisper's.
    engine: Option<Engine>,
    developer: Option<bool>,
    log: Option<Log>,
    /// The language meetings are spoken in (D65): a code, or empty for « detected ».
    meeting_language: Option<String>,
    /// The sidebar folded or not (D61).
    folded: Option<bool>,
    /// J, K and « ? » taken as shortcuts or not (D128).
    single_keys: Option<bool>,
    /// The voices step after a transcript, on or off (D202).
    voices: Option<bool>,
    /// The language Kitokey speaks (D64): `fr`, `en`, or empty for the system's.
    language: Option<String>,
    /// Every window's look (D98).
    appearance: Option<Appearance>,
    /// The full window's zoom, as Ctrl + and Ctrl − leave it (D175); one they never reach is not kept.
    zoom: Option<f64>,
    /// How fast a meeting is played (D257); one its player does not offer is not kept.
    speed: Option<f64>,
    /// The folder every summary is written to too (D109): a path, or empty for none.
    export: Option<String>,
    /// This computer chosen back for one step (D223): its service no longer named, what was agreed to kept.
    here: Option<Job>,
}

/// What an engine is chosen for: to hear a meeting, to tell its voices, or to write its minutes.
#[derive(serde::Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Job {
    Transcribe,
    Voices,
    Write,
}

/// Writes a change to the settings file, then holds it: the next recording follows it. Nothing
/// is written over a file that could not be read, and a model is only one found on this computer.
#[tauri::command]
pub(crate) fn settings_saved(app: AppHandle, shell: State<'_, Shell>, change: Change) -> Result<(), Told> {
    let apple = change.engine == Some(Engine::SpeechAnalyzer);
    let (sessions_chosen, export_chosen) = (change.sessions.is_some(), change.export.is_some());
    // The change goes onto what the file says now: what the user changed by hand stays.
    let _saving = shell.saving.lock().unwrap();
    let mut settings = shell.read_or_told()?;
    // A folder for the sessions: a whole path, made when it is not there yet, and one Kitokey can write in: the Mac's
    // sandbox takes a path typed and refuses what is written there (#1758).
    if let Some(sessions) = change.sessions {
        if sessions.as_os_str().is_empty() {
            return Err(shell.told(Failure::FolderUnnamed, "no folder is named"));
        }
        let sessions = settings::from_home(sessions);
        if !sessions.is_absolute() {
            return Err(shell.told(Failure::FolderNotWhole, "no whole path, from the root or from ~"));
        }
        sessions::writable(&sessions).map_err(|error| shell.told(Failure::FolderUnmade, error))?;
        settings.sessions = sessions;
    }
    // The export folder (D109): the same; empty, none.
    if let Some(export) = change.export {
        settings.export = match export.trim() {
            "" => None,
            written => {
                let folder = settings::from_home(PathBuf::from(written));
                if !folder.is_absolute() {
                    return Err(shell.told(Failure::FolderNotWhole, "no whole path, from the root or from ~"));
                }
                sessions::writable(&folder).map_err(|error| shell.told(Failure::FolderUnmade, error))?;
                Some(folder)
            }
        };
    }
    if let Some(after) = change.after {
        settings.after = after;
    }
    if let Some(reminder) = change.reminder {
        settings.reminder = reminder;
    }
    if let Some(offer) = change.offer {
        settings.offer = offer;
    }
    // The entry first: the settings say what Kitokey wrote of it, once it is written.
    if let Some(on) = change.autostart {
        match autostart::file() {
            Some(entry) => autostart::set(&entry, on).map_err(|error| shell.told(Failure::Autostart, error))?,
            None => autostart::turn(on).map_err(|error| shell.told(Failure::Autostart, error))?,
        }
        settings.autostart = Some(on);
    }
    if let Some(developer) = change.developer {
        settings.developer = developer;
    }
    if let Some(language) = change.meeting_language {
        settings.meeting_language = match language.trim() {
            "" => None,
            text => Some(spoken::code(text).ok_or_else(|| shell.told(Failure::Unexpected, "no language's code"))?),
        };
    }
    if let Some(log) = change.log {
        settings.log = log;
    }
    if let Some(folded) = change.folded {
        settings.folded = folded;
    }
    if let Some(single_keys) = change.single_keys {
        settings.single_keys = single_keys;
    }
    if let Some(voices) = change.voices {
        settings.voices = voices;
    }
    if let Some(appearance) = change.appearance {
        settings.appearance = appearance;
    }
    if let Some(zoom) = change.zoom.filter(|zoom| (0.2..=10.0).contains(zoom)) {
        settings.zoom = zoom;
    }
    if let Some(speed) = change.speed.filter(|speed| settings::SPEEDS.contains(speed)) {
        settings.speed = speed;
    }
    let spoken = settings.language;
    if let Some(language) = change.language {
        settings.language = match language.trim() {
            "" => None,
            code => Some(Language::named(code).ok_or_else(|| shell.told(Failure::Unexpected, "no language Kitokey speaks"))?),
        };
    }
    // The same bounds as the file's: a value read refuses is never written.
    if let Some(KeepAudio::Days(days)) = change.keep_audio
        && !(1..=36_500).contains(&days)
    {
        return Err(shell.told(Failure::Unexpected, format!("{days} is no number of days to keep audio")));
    }
    if let Some(keep) = change.keep_audio {
        settings.keep_audio = keep;
    }
    if let Some(model) = change.model {
        if !settings::whisper_models(&models_folder(), &settings).contains(&model) {
            return Err(shell.told(Failure::ModelAbsent, "no model on this computer"));
        }
        settings.model = model;
        settings.hear_with(Engine::Whisper);
    }
    if let Some(engine) = change.engine {
        settings.hear_with(engine);
    }
    match change.here {
        Some(Job::Transcribe) => settings.hear_here(),
        Some(Job::Voices) => settings.tell_here(),
        // Named by nothing, the minutes are written on this computer (D122).
        Some(Job::Write) => {
            settings.minutes_provider = None;
            settings.minutes_model = None;
        }
        None => {}
    }
    shell.write_or_told(&settings)?;
    // A folder just chosen, kept open to the next starts of the Mac's sandboxed app (#1758).
    if let Some(file) = settings::file() {
        for (chosen, name, folder) in [
            (sessions_chosen, folders::SESSIONS, Some(settings.sessions.as_path())),
            (export_chosen, folders::EXPORT, settings.export.as_deref()),
        ] {
            if chosen && let Err(detail) = folders::keep(folder, &file.with_file_name(name)) {
                tracing::warn!(name, %detail, "shell.folder_not_kept");
            }
        }
    }
    if matches!(change.here, Some(Job::Write)) {
        writer_chosen(&shell, &settings);
    }
    let voices_here = matches!(change.here, Some(Job::Voices));
    let relabelled = settings.language != spoken;
    *shell.settings.lock().unwrap() = settings;
    // Another language, spoken at once: the tray's menu; the window draws itself again (D64).
    if relabelled {
        relabel(&app);
    }
    // What the service had not told, no gesture made, is told here as after a start (D239).
    if voices_here {
        shell.voices.chosen(None);
        voices_caught_up(&app);
    }
    // Meetings that waited for the default Whisper model are heard now by SpeechAnalyzer (D42).
    if apple {
        transcribe_next(&app);
    }
    Ok(())
}

/// Sends to the system's trash the audio of the sessions kept longer than the settings say — never
/// deleted, restored from the trash —, and says so once. A session's folder that is a link the
/// user put in the sessions' folder is followed, as the list follows it. A refusal is said once,
/// and again only when its reason changes: `refused` is the last one said.
pub(crate) fn expire(app: &AppHandle, refused: &mut Option<Refusal>) {
    let shell = app.state::<Shell>();
    let Ok(settings) = shell.reread() else { return };
    let KeepAudio::Days(days) = settings.keep_audio else { return };
    if sessions::expired_audio(&settings.sessions, days, seconds_now()).is_empty() {
        return;
    }
    // Listed again once no track is being kept as FLAC: its file would come back (D278).
    let _held = shell.keeping.held();
    let gone = sessions::expired_audio(&settings.sessions, days, seconds_now());
    let meetings: std::collections::HashSet<_> = gone
        .iter()
        .filter_map(|path| path.strip_prefix(&settings.sessions).ok()?.components().next())
        .collect();
    let outcome = trash::delete_all(&gone)
        .map(|()| (meetings.len(), days))
        .map_err(|error| refusal(&error));
    let said_already = matches!((outcome, *refused), (Err(why), Some(said)) if why == said);
    *refused = outcome.err();
    if !said_already {
        if let Err(why) = outcome {
            errors::steps::command(Failure::Trash(why), "");
        }
        tell(app, &words::audio_trashed(shell.language(), &outcome));
    }
}

/// The desktop's keyboard settings, where a global shortcut is changed: GNOME's, when it is there.
pub(crate) fn keyboard_settings() -> Option<PathBuf> {
    // Another desktop's settings do not change what its portal granted.
    if !cfg!(target_os = "linux") || !desktop::gnome(&std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default()) {
        return None;
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|folder| folder.join("gnome-control-center"))
        .find(|program| program.is_file())
}

/// Opens the desktop's keyboard settings: the shortcut is the desktop's to change.
#[tauri::command]
pub(crate) fn shortcut_settings(shell: State<'_, Shell>) -> Result<(), Told> {
    let program =
        keyboard_settings().ok_or_else(|| shell.told(Failure::KeyboardSettings, "no keyboard settings to open on this desktop"))?;
    let mut started = kitokey_shell::background::command(program)
        .arg("keyboard")
        .spawn()
        .map_err(|error| shell.told(Failure::KeyboardSettings, error))?;
    std::thread::spawn(move || started.wait());
    Ok(())
}

/// A folder chosen in the system's own dialog, opened where the sessions are; none when the user
/// closes it.
#[tauri::command]
pub(crate) async fn choose_folder(app: AppHandle) -> Option<PathBuf> {
    use tauri_plugin_dialog::DialogExt;
    let shell = app.state::<Shell>();
    let from = shell.reread().unwrap_or_else(|_| shell.settings()).sessions;
    let chosen = app.dialog().file().set_directory(from).blocking_pick_folder()?;
    chosen.into_path().ok()
}

/// A curated minutes model as its card says it (D224): its size in bytes on this computer, a key for a service's.
#[derive(serde::Serialize)]
pub(crate) struct CardShown {
    id: String,
    bytes: Option<u64>,
    size: Option<usize>,
    speed: usize,
    quality: usize,
    recommended: bool,
    /// The graphics card's memory it is made for, in GB, where its card says it (D226).
    graphics: Option<u64>,
    /// Its file is in the models folder; a service's is never here.
    here: bool,
}

/// The curated minutes models of each place: `here`, then each service by its name.
pub(crate) fn minutes_cards() -> std::collections::BTreeMap<String, Vec<CardShown>> {
    let memory = registry::this_computer_memory().unwrap_or(u64::MAX);
    let shown = |place: &registry::Place| {
        let recommended = &registry::recommended(place, memory).id;
        let cards = place.models.iter().map(|model| {
            let (bytes, size) = match model.size {
                registry::Size::Bytes(bytes) => (Some(bytes), None),
                registry::Size::Small => (None, Some(0)),
                registry::Size::Medium => (None, Some(1)),
                registry::Size::Large => (None, Some(2)),
            };
            CardShown {
                id: model.id.clone(),
                bytes,
                size,
                speed: model.speed as usize,
                quality: model.quality as usize,
                recommended: model.id == *recommended,
                graphics: model.graphics,
                here: bytes.is_some() && models_folder().join(&model.id).is_file(),
            }
        });
        (place.place.clone(), cards.collect())
    };
    registry::list().places.iter().map(shown).collect()
}

/// Who can write the minutes, and who does: the page never receives a key, only whether one is
/// kept for the chosen provider.
#[derive(serde::Serialize)]
pub(crate) struct MinutesShown {
    /// Kitokey's own engine, as Settings save it by name, and whether its model is here (D143, D219).
    llm_provider: &'static str,
    llm_model: String,
    llm_here: bool,
    /// Its model absent, as its download is offered (D224).
    llm_offer: Option<LlmOffer>,
    /// « Recommended », not here, where the model in use left the list: a newer one is available (D241).
    llm_newer: Option<LlmOffer>,
    /// The engine's models on this computer that the list names no more.
    llm_left: Vec<LeftShown>,
    /// The models offered as cards, by place (D224).
    cards: std::collections::BTreeMap<String, Vec<CardShown>>,
    online: Vec<OnlineOffered>,
    provider: Option<String>,
    model: Option<String>,
    key_kept: bool,
    /// Whether the address saved is this machine — read as the agreement reads it: what is sent
    /// there never leaves it, and the page says so whatever the model.
    provider_local: bool,
}

#[tauri::command]
pub(crate) async fn minutes_shown(shell: State<'_, Shell>) -> Result<MinutesShown, Told> {
    let settings = shell.reread().unwrap_or_else(|_| shell.settings());
    let kept = settings
        .minutes_provider
        .as_deref()
        .and_then(providers::host)
        .and_then(|host| keys::key(&host).ok().flatten())
        .is_some();
    let provider_local = settings.minutes_provider.as_deref().is_some_and(providers::local);
    let llm_model = llm_chosen(&settings);
    Ok(MinutesShown {
        llm_provider: llm::MARKER,
        llm_here: models_folder().join(&llm_model).is_file(),
        llm_offer: llm_offer(&llm_model),
        llm_newer: llm_newer(&settings, &llm_model),
        llm_left: llm_left(&llm_model, settings.minutes_provider.as_deref()),
        llm_model,
        cards: minutes_cards(),
        provider_local,
        online: providers::online(),
        provider: settings.minutes_provider,
        model: settings.minutes_model,
        key_kept: kept,
    })
}

/// Who writes the minutes, chosen: a provider's address, a model, and — for one that asks for it —
/// a key, kept in the system's keyring and nowhere else.
#[tauri::command]
pub(crate) async fn minutes_saved(
    app: AppHandle,
    shell: State<'_, Shell>,
    provider: String,
    model: String,
    key: Option<String>,
) -> Result<Option<Told>, Told> {
    // Held until the file is written, never across the keyring's wait.
    let (host, key) = {
        let _saving = shell.saving.lock().unwrap();
        // The choice goes onto what the file says now; a file that cannot be read is not written over,
        // and no key is kept for a choice that is not saved: the file first, then the key.
        let mut settings = shell.read_or_told()?;
        let host = providers::host(provider.trim()).ok_or_else(|| shell.told(Failure::BadAddress, "no provider's address"))?;
        if model.trim().is_empty() {
            return Err(shell.told(Failure::ModelUnnamed, "no model is named"));
        }
        let key = key.map(|key| key.trim().to_string()).filter(|key| !key.is_empty());
        if key.is_some()
            && let Some(why) = shell.keyring.lock().unwrap().clone()
        {
            return Err(shell.told(Failure::Keyring, format!("the system's keyring could not be opened ({why})")));
        }
        settings.minutes_provider = Some(provider.trim().to_string());
        settings.minutes_model = Some(model.trim().to_string());
        shell.write_or_told(&settings)?;
        writer_chosen(&shell, &settings);
        *shell.settings.lock().unwrap() = settings;
        (host, key)
    };
    // Saved: the key now, away from the window and the tray — the keyring may ask the user first.
    // Refused, the choice stays saved and the page says only the key was not kept.
    let not_kept = match key {
        Some(key) => {
            let kept = tauri::async_runtime::spawn_blocking(move || keys::keep(&host, &key)).await;
            kept.map_err(|error| error.to_string())
                .and_then(|kept| kept)
                .err()
                .map(|why| shell.told(Failure::Keyring, why))
        }
        None => None,
    };
    look_again(&app);
    Ok(not_kept)
}

/// What `kitokey-send --check` said of an address (`contracts/posting/v1`): checked, refused, or no answer.
pub(crate) enum Judged {
    Checked,
    Refused,
    Failed(String),
}

/// Asks `kitokey-send --check` whether an address would be refused: the address on its input,
/// never among its arguments, which every user of the machine can read (`posting/v1`).
pub(crate) fn judged(address: &str, name: &str) -> Judged {
    use std::io::Write as _;
    let watch = Watch::of("kitokey-send", None);
    let started = kitokey_shell::background::command(program("kitokey-send", "KITOKEY_SEND"))
        .arg("--check")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    let mut child = match started {
        Ok(child) => child,
        Err(error) => {
            watch.not_started(&error);
            return Judged::Failed(format!("kitokey-send could not start ({error})"));
        }
    };
    let input = serde_json::json!({ "address": address, "name": name }).to_string();
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(input.as_bytes());
    }
    let Ok(output) = child.wait_with_output() else {
        return Judged::Failed("kitokey-send could not be waited for".into());
    };
    let answer = String::from_utf8_lossy(&output.stdout);
    answer.lines().for_each(|line| watch.says(line));
    let said = watch.read(&output.stderr, output.status);
    let last = answer.lines().last().unwrap_or_default().to_string();
    let event: serde_json::Value = serde_json::from_str(&last).unwrap_or_default();
    match (event["event"].as_str(), event["code"].as_str()) {
        (Some("checked"), _) if output.status.success() => Judged::Checked,
        (Some("failed"), Some("address.refused")) => Judged::Refused,
        // Its sentence never holds the address (`posting/v1`): it may go to the log.
        _ => Judged::Failed(said.lines().last().unwrap_or("kitokey-send said nothing").to_string()),
    }
}
