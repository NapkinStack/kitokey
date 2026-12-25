//! Minutes asked, queued, made one at a time, cancelled, and their progress said (D25).

use crate::*;

/// What a meeting lacks, made on the user's word from its page (D18): its minutes — through the
/// same gate as the tray's, the agreement included —, or its transcript.
#[tauri::command]
pub(crate) fn minutes_asked(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    make_minutes(&app, folder);
    Ok(())
}

/// The number of voices a person gave a meeting (ADR-0023, D200): kept, and the voices step started
/// with it once its transcript is complete — the one running stopped first. `here`, chosen with it (D254): on this
/// computer for this meeting alone, or by Settings' service; none, whichever tells them already. `kept`: by that service,
/// kept for a meeting (D250), its warning accepted for this one (`agreed`) or before. Returns at once.
#[tauri::command]
pub(crate) fn voices_given(
    app: AppHandle,
    shell: State<'_, Shell>,
    name: String,
    hint: u32,
    here: Option<bool>,
    kept: Option<String>,
    agreed: Option<bool>,
) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let on = shell.settings().voices;
    if let Some(address) = kept {
        voices_by_kept(&shell, &folder, &name, address, agreed == Some(true))?;
    } else {
        match here {
            Some(true) => voices_kept_here(&shell, &folder),
            Some(false) => voices_as_settings(&shell, &folder),
            // Said while its transcript is made too: a gesture (D239).
            None => voices_gesture(&shell, &folder),
        }
    }
    // Kept before the page is answered, the run on another number stopped: the page drawn again says it at once.
    shell
        .voices
        .given(&folder, hint, None, on)
        .map_err(|error| shell.told(Failure::MeetingFile, error.to_string()))?;
    std::thread::spawn(move || voices_run(&app, &folder, on, Some(hint)));
    Ok(())
}

/// A transcript written, after a stop or a Refaire: the voices step started when a number is kept, on a
/// thread of its own, the minutes never waiting for it (ADR-0023, D200).
pub(crate) fn voices_after_written(app: &AppHandle, folder: &Path) {
    let on = app.state::<Shell>().settings().voices;
    let (app, folder) = (app.clone(), folder.to_path_buf());
    std::thread::spawn(move || voices_run(&app, &folder, on, None));
}

/// The voices step for a meeting, started with the number given, or with the one kept when the transcript was
/// written. Its model's files not here, nothing is fetched (#1795): its page offers them, and the step runs once
/// they came (`voices_caught_up`). A failure is logged only: the meeting keeps « Les autres ».
pub(crate) fn voices_run(app: &AppHandle, folder: &Path, on: bool, given: Option<u32>) {
    if !on || (given.is_none() && telling::hint(folder).is_none()) {
        return;
    }
    // On its way until its run starts, or it cannot: the page says it « next » meanwhile (#1770 F1).
    let shell = app.state::<Shell>();
    if voices_online(&shell, folder).is_none() && voices_here().is_none() {
        shell.voices_awaited.lock().unwrap().insert(folder.to_path_buf());
    }
    shell.voices_coming.lock().unwrap().insert(folder.to_path_buf());
    let started = voices_started(&shell, folder, given, on);
    shell.voices_coming.lock().unwrap().remove(folder);
    match started {
        Ok(Some(told)) if told.recv() == Ok(telling::Told::Made) => names_due(app, folder),
        Ok(_) => {}
        Err(error) => tracing::error!(detail = %error, "shell.voices_not_started"),
    }
}

/// The voices step's run started, a service chosen or its model here — registered among those running before it is no longer said on its
/// way.
pub(crate) fn voices_started(
    shell: &Shell,
    folder: &Path,
    given: Option<u32>,
    on: bool,
) -> std::io::Result<Option<Receiver<telling::Told>>> {
    shell.voices.told_by(folder, given, || voices_teller(shell, folder), on)
}

/// The voices of every meeting whose number is kept and whose voices are not made, newest first and one at a time:
/// their files came (#1795), or Kitokey starts, a quit having left some. Told on another transcript, only where a
/// gesture waits for the files: the row of its steps offers it (D263). On this computer alone: no gesture is made
/// here, so a service is sent nothing and its page offers it (D239).
pub(crate) fn voices_caught_up(app: &AppHandle) {
    static ONE: Mutex<()> = Mutex::new(());
    let app = app.clone();
    std::thread::spawn(move || {
        let _one = ONE.lock().unwrap();
        let shell = app.state::<Shell>();
        for listed in sessions::list(&shell.settings().sessions, None) {
            let asked = shell.voices_awaited.lock().unwrap().contains(&listed.folder);
            if !telling::left_to_tell(&listed.folder, shell.settings().voices, asked) {
                continue;
            }
            if !matches!(voices_teller(&shell, &listed.folder), Some(telling::Teller::Here(_))) {
                continue;
            }
            // Free twice in a row: between a recording's end and its transcript's start, nothing says it runs.
            let mut free = 0;
            while free < 2 {
                std::thread::sleep(Duration::from_millis(500));
                free = if voices_held(&shell) { 0 } else { free + 1 };
            }
            // Read again: a service chosen while it waited.
            let Some(here @ telling::Teller::Here(_)) = voices_teller(&shell, &listed.folder) else {
                continue;
            };
            match shell.voices.written(&listed.folder, &here, shell.settings().voices) {
                Ok(Some(told)) => {
                    shell.voices_awaited.lock().unwrap().remove(&listed.folder);
                    if told.recv() == Ok(telling::Told::Made) {
                        names_due(&app, &listed.folder);
                    }
                }
                Ok(None) => {}
                Err(error) => tracing::error!(detail = %error, "shell.voices_not_started"),
            }
        }
    });
}

/// What the voices caught up wait for: a recording, a transcript being made or whose turn comes, another voices step.
/// A transcript that waits for its model's download holds nothing.
pub(crate) fn voices_held(shell: &Shell) -> bool {
    let settings = shell.settings();
    shell.recording.lock().unwrap().is_some()
        || shell.hearing.lock().unwrap().is_some()
        || shell
            .waiting
            .lock()
            .unwrap()
            .iter()
            .any(|(folder, again, _)| may_begin(&settings, folder, again.as_ref()))
        || !shell.voices.running().is_empty()
}

/// A gesture made on the meeting, for the service that tells its voices now, agreed to (D239): it may, once.
pub(crate) fn voices_gesture(shell: &Shell, folder: &Path) {
    shell.voices.chosen(telling::agreed(&shell.settings()));
    let service = voices_online(shell, folder).map(|service| service.provider);
    shell.voices.gesture(folder, service.as_deref());
}

/// The same for a transcript made again: its voices are told as Settings say again, whatever was said for it (D239).
pub(crate) fn voices_as_settings(shell: &Shell, folder: &Path) {
    shell.voices_own.lock().unwrap().remove(folder);
    voices_gesture(shell, folder);
}

/// A meeting's voices told on this computer, whatever Settings chose; a service's run on it is stopped (D239).
fn voices_kept_here(shell: &Shell, folder: &Path) {
    shell.voices_own.lock().unwrap().insert(folder.to_path_buf(), telling::Own::Here);
    shell.voices.withdrawn(folder);
}

/// A meeting's voices told by a service kept (D250), Settings unchanged; a run by another is stopped, and this is its
/// gesture. Refused, nothing changed: a confidential meeting (D60), none kept there, its warning not accepted for it.
fn voices_by_kept(shell: &Shell, folder: &Path, name: &str, address: String, agreed: bool) -> Result<(), Told> {
    if confidential::marked(folder) {
        return Err(shell.told(Failure::Unexpected, "a meeting said confidential is sent to no service"));
    }
    {
        let _saving = shell.saving.lock().unwrap();
        let mut settings = shell.read_or_told()?;
        let mut kept = settings.meeting_services.iter();
        let one = kept.find(|one| one.step == meeting_models::Step::Voices && one.address == address);
        let known = one
            .map(|one| one.agreed(name))
            .ok_or_else(|| shell.told(Failure::Unexpected, "no such service is kept for the voices"))?;
        if !known {
            if !agreed {
                return Err(shell.told(Failure::Unexpected, "the voices' service is not agreed to for this meeting"));
            }
            services_kept::agree(&mut settings.meeting_services, meeting_models::Step::Voices, &address, name);
            shell.write_or_told(&settings)?;
            *shell.settings.lock().unwrap() = settings;
        }
    }
    shell
        .voices_own
        .lock()
        .unwrap()
        .insert(folder.to_path_buf(), telling::Own::Kept(address));
    shell.voices.withdrawn(folder);
    voices_gesture(shell, folder);
    Ok(())
}

/// What a meeting's page says of the service that tells its voices (D239).
#[derive(serde::Serialize)]
pub(crate) struct VoicesService {
    host: String,
    /// Its address, when it is one kept for a meeting (D250) and not Settings'.
    kept: Option<String>,
    state: VoicesState,
    /// Why it did not, and what to do, when the program named a cause.
    said: Option<&'static str>,
}

/// Nothing left to ask, a gesture waited for, or a failure.
#[derive(serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum VoicesState {
    Chosen,
    Offer,
    Failed,
}

/// The service that tells a meeting's voices, none when they are told on this computer.
pub(crate) fn voices_service(shell: &Shell, folder: &Path) -> Option<VoicesService> {
    let service = voices_online(shell, folder)?;
    let host = providers::host(&service.provider)?;
    let own = shell.voices_own.lock().unwrap().get(folder).cloned();
    let kept = Some(service.provider.clone()).filter(|address| own == Some(telling::Own::Kept(address.clone())));
    // Another service's failure is not this one's.
    let failed = shell.voices.failed(folder).filter(|failed| failed.host.as_ref() == Some(&host));
    let waits = telling::waits(folder, shell.settings().voices)
        && !shell.voices.running().iter().any(|running| running == folder)
        && !shell.voices.may(folder, &telling::Teller::Service(service));
    let state = match (&failed, waits) {
        (Some(_), _) => VoicesState::Failed,
        (None, true) => VoicesState::Offer,
        (None, false) => VoicesState::Chosen,
    };
    let said = failed
        .and_then(|failed| failed.cause)
        .map(|cause| words::cause(cause, shell.language()));
    Some(VoicesService { host, kept, state, said })
}

/// The service that tells a meeting's voices, its key not read: none once said to be told here.
fn voices_online(shell: &Shell, folder: &Path) -> Option<telling::Service> {
    let own = shell.voices_own.lock().unwrap().get(folder).cloned();
    telling::service_of(&shell.settings(), folder, own.as_ref())
}

/// Whether a voices step can follow the transcript being made: a gesture made for a service, or the files here (#1795).
fn voices_may_follow(shell: &Shell, folder: &Path, files_here: bool) -> bool {
    match voices_online(shell, folder) {
        Some(service) => shell.voices.may(folder, &telling::Teller::Service(service)),
        None => files_here,
    }
}

/// « Tell the voices apart » or « Try again », on a meeting whose voices a service tells: a gesture, then its step (D239).
#[tauri::command]
pub(crate) fn voices_again(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    voices_gesture(&shell, &folder);
    voices_after_written(&app, &folder);
    Ok(())
}

/// « On this computer », in place of the service: for this meeting alone, Settings unchanged. The voices' files not
/// here, its page offers them and the step runs once they came (D239, #1795).
#[tauri::command]
pub(crate) fn voices_on_this_computer(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    voices_kept_here(&shell, &folder);
    voices_after_written(&app, &folder);
    Ok(())
}

/// The hosts a meeting's sound left to for its voices: the one that told them, and the one it began to leave to since
/// Kitokey started — none of them this computer.
pub(crate) fn voices_left(shell: &Shell, folder: &Path) -> Vec<confidential::Left> {
    let began = shell
        .voices
        .sent(folder)
        .filter(|host| !providers::local(&format!("http://{host}")))
        .map(|host| confidential::Left { what: What::Sound, host });
    telling::left(folder).into_iter().chain(began).collect()
}

/// Who tells a meeting's voices now: the service the settings chose, with its key, unless the meeting is confidential or
/// said to be told here; else the model on this computer, none while its files are not here.
pub(crate) fn voices_teller(shell: &Shell, folder: &Path) -> Option<telling::Teller> {
    if let Some(service) = voices_online(shell, folder) {
        let key = providers::host(&service.provider).and_then(|host| keys::key(&telling::key_account(&host)).ok().flatten());
        return Some(telling::Teller::Service(telling::Service { key, ..service }));
    }
    voices_here().map(telling::Teller::Here)
}

/// The voices step's model, both its files here: the list's, or until then one that left it (D241).
pub(crate) fn voices_here() -> Option<telling::Model> {
    let listed = voices_listed();
    if listed.is_none() {
        tracing::error!("shell.voices_unlisted");
    }
    telling::serving(&listed?, &registry::list().left.voices, &models_folder())
}

/// The voices step's model as the list held names it — or, for whoever tries Kitokey, its two files as
/// `KITOKEY_VOICES_PUBLISHED` names them, segmentation then embedding, separated by `;`.
pub(crate) fn voices_listed() -> Option<registry::Voices> {
    let listed = registry::list().voices.clone();
    let Ok(named) = std::env::var("KITOKEY_VOICES_PUBLISHED") else {
        return Some(listed);
    };
    let (segmentation, embedding) = named.split_once(';')?;
    Some(registry::Voices {
        segmentation: published_from(segmentation)?,
        embedding: published_from(embedding)?,
        ..listed
    })
}

/// Where the voices' files are asked first: a trial's named files are never asked of the store (D192).
pub(crate) fn voices_store() -> Option<&'static store::Store<'static>> {
    if std::env::var("KITOKEY_VOICES_PUBLISHED").is_ok() {
        None
    } else {
        store::BUILT.as_ref()
    }
}

/// *Try again*, on a meeting whose minutes were not made: asked as they were last, with the model
/// a Refaire… named then.
#[tauri::command]
pub(crate) fn minutes_again(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    let chosen = shell.minutes_tried.lock().unwrap().get(&folder).cloned().flatten();
    write_minutes(&app, folder, None, chosen);
    Ok(())
}

/// *Refaire…*: the minutes made again, with the model chosen on the page, this time only — the
/// settings' choice when none is named. Through the same gate; the minutes there stay until the
/// new ones are whole, then go to the trash.
#[tauri::command]
pub(crate) fn minutes_redo(
    app: AppHandle,
    shell: State<'_, Shell>,
    name: String,
    provider: Option<String>,
    model: Option<String>,
    format: Option<String>,
) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    // The format chosen in its dialog, for this making (D130); none, Settings' default.
    match format {
        Some(format) => shell.format_chosen.lock().unwrap().insert(folder.clone(), format),
        None => shell.format_chosen.lock().unwrap().remove(&folder),
    };
    // The settings' model, as they name it now, when none is chosen: still a redo, which waits
    // its turn behind the meeting's own making — never taken for a second first one.
    let chosen = match provider.zip(model) {
        Some(choice) => Some(choice),
        None => {
            let settings = own(&shell.read_or_told()?, &folder);
            settings.minutes_provider.zip(settings.minutes_model)
        }
    };
    write_minutes(&app, folder, None, chosen);
    Ok(())
}

/// The formats: those offered in Settings' order, then the built-in ones hidden (`formats::offered`).
#[tauri::command]
pub(crate) fn formats_offered(shell: State<'_, Shell>) -> Vec<formats::Offered> {
    formats::offered(&shell.settings().formats, shell.language())
}

/// What Settings is told of a change to the formats (D130): the structure it concerns, or why it was
/// refused — nothing changed then —, and the formats as they stand.
#[derive(serde::Serialize)]
pub(crate) struct FormatAnswer {
    structure: Option<String>,
    refused: Option<formats::Refused>,
    formats: Vec<formats::Offered>,
}

/// A change to the formats, from Settings (D130): applied to the settings read again, written, and
/// held, so « Refaire… » offers the result at once.
#[tauri::command]
pub(crate) fn format_changed(shell: State<'_, Shell>, change: formats::Change) -> Result<FormatAnswer, Told> {
    let _saving = shell.saving.lock().unwrap();
    let mut settings = shell.read_or_told()?;
    let answer = settings::format_changed(&mut settings, change, shell.language(), |settings| shell.write_or_told(settings))?;
    if let Err(refused) = answer {
        return Ok(FormatAnswer {
            structure: None,
            refused: Some(refused),
            formats: formats::offered(&settings.formats, shell.language()),
        });
    }
    tracing::info!("shell.format_changed");
    let formats = formats::offered(&settings.formats, shell.language());
    *shell.settings.lock().unwrap() = settings;
    Ok(FormatAnswer {
        structure: answer.ok(),
        refused: None,
        formats,
    })
}

/// « Annuler » on a meeting's page (D92, the decider's word of 2026-11-13): what is being made of
/// it — its transcript, its minutes — ends within two seconds, and what waits its turn leaves the
/// line. The version already whole stays; the user may at once start another making.
#[tauri::command]
pub(crate) fn making_cancelled(shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    // Each making of it cancelled by its own token: waiting in a line — taken out —, taken from one
    // and not yet begun, or being made, read under its kind's lock. Its start and its end read the
    // same token: whichever comes first, the other sees it.
    let taken = |slot: &Mutex<Option<(PathBuf, Cancel)>>| {
        if let Some((taken, token)) = slot.lock().unwrap().as_ref()
            && *taken == folder
        {
            token.cancel();
        }
    };
    {
        let mut waiting = shell.waiting.lock().unwrap();
        waiting.retain(|(queued, _, token)| {
            let ours = *queued == folder;
            if ours {
                token.cancel();
            }
            !ours
        });
        taken(&shell.promoted_transcript);
    }
    {
        let mut waiting = shell.minutes_waiting.lock().unwrap();
        waiting.retain(|queued| {
            let ours = queued.folder == folder;
            if ours {
                queued.cancel.cancel();
            }
            !ours
        });
        taken(&shell.promoted_minutes);
    }
    {
        let _running = shell.transcription.lock().unwrap();
        if shell.hearing.lock().unwrap().as_deref() == Some(folder.as_path())
            && let Some(token) = shell.transcript_token.lock().unwrap().as_ref()
        {
            token.cancel();
        }
    }
    {
        let writing = shell.writing_minutes.lock().unwrap();
        if writing.as_deref() == Some(folder.as_path())
            && let Some(token) = shell.minutes_token.lock().unwrap().as_ref()
        {
            token.cancel();
        }
    }
    // The transcript its voices were to follow does not come: another gesture asks for them (D239).
    shell.voices.forgotten(&folder);
    tracing::info!(session = %name, "shell.making_cancelled");
    Ok(())
}

/// The slot of a making taken from a line freed once its start has been tried — begun, or not —,
/// unless it already holds the next one taken.
pub(crate) fn free(slot: &Mutex<Option<(PathBuf, Cancel)>>, token: &Cancel) {
    let mut slot = slot.lock().unwrap();
    if slot.as_ref().is_some_and(|(_, taken)| taken.same(token)) {
        *slot = None;
    }
}

/// The meetings that cannot be freed now: the one being recorded, the one being transcribed.
pub(crate) fn busy(shell: &Shell) -> Vec<PathBuf> {
    let recording = shell.recording.lock().unwrap().is_some();
    let recorded = shell.recorded.lock().unwrap().clone().filter(|_| recording);
    recorded
        .into_iter()
        .chain(shell.hearing.lock().unwrap().clone())
        .chain(shell.writing_minutes.lock().unwrap().clone())
        .collect()
}

/// Their names, for the page that frees space (D19).
#[tauri::command]
pub(crate) fn busy_meetings(shell: State<'_, Shell>) -> Vec<String> {
    busy(&shell)
        .iter()
        .filter_map(|folder| folder.file_name().map(|name| name.to_string_lossy().into_owned()))
        .collect()
}

/// Frees space on the user's word (D19): the meetings' audio alone — their transcript and minutes
/// still read —, or the whole meetings; to the system's trash, never deleted, restored from there.
/// A meeting being recorded, transcribed or its minutes written is refused.
#[tauri::command]
pub(crate) fn freed(shell: State<'_, Shell>, names: Vec<String>, whole: bool) -> Result<(), Told> {
    let busy = busy(&shell);
    let mut gone = Vec::new();
    for name in &names {
        let folder = session_folder(&shell, name)?;
        if busy.contains(&folder) {
            return Err(shell.told(
                Failure::Busy,
                format!("{name} is being recorded, transcribed or its minutes written"),
            ));
        }
        if whole {
            gone.push(folder);
        } else {
            gone.extend(sessions::audio_of(&folder));
        }
    }
    if gone.is_empty() {
        return Ok(());
    }
    // Its reason alone: the system's own wording names a file.
    trash::delete_all(&gone).map_err(|error| shell.told(Failure::Trash(refusal(&error)), "the system's trash refused"))
}

/// Has a session's minutes written by whoever the settings name. Nothing leaves this machine for
/// a host the user has not agreed to: the window is opened to ask, and nothing is sent until then.
pub(crate) fn make_minutes(app: &AppHandle, folder: PathBuf) {
    write_minutes(app, folder, None, None);
}

/// A making of minutes is over: its meeting free, its failure kept for its page, and the next
/// one asked meanwhile started — those that cannot start yet (an agreement to give) left as said.
pub(crate) fn minutes_ended(app: &AppHandle, folder: &Path, failed: Option<(String, Option<summarising::Cause>)>, own: Option<&str>) {
    let shell = app.state::<Shell>();
    // What says it is being written goes first, the meeting freed last: nothing started in
    // between is left without its model, nor the tray's entry greyed off; its model freed with the meeting (#1754).
    let by = shell.minutes_by.lock().unwrap().clone();
    shell.minutes_host.lock().unwrap().take();
    if failed.is_none() {
        measured(&shell, Step::Minutes, folder, by.map(|(model, _, since)| (model, since)));
    }
    if let Some((why, cause)) = failed {
        let why = if why.trim().is_empty() {
            "kitokey-summary stopped without saying why".to_string()
        } else {
            why
        };
        shell
            .minutes_failed
            .lock()
            .unwrap()
            .insert(folder.to_path_buf(), (why, cause, own.map(str::to_string)));
    } else {
        *shell.minutes_made.lock().unwrap().entry(folder.to_path_buf()).or_default() += 1;
    }
    minutes_next(app);
}

/// The meeting whose minutes ended freed, and the next one asked meanwhile started.
pub(crate) fn minutes_next(app: &AppHandle) {
    let shell = app.state::<Shell>();
    minuting(app, false);
    {
        // Freed with its token and its model, under the one lock: « Annuler » and `makings` after this find none (#1754).
        let mut writing = shell.writing_minutes.lock().unwrap();
        let ended = writing.take();
        shell.minutes_token.lock().unwrap().take();
        shell.minutes_by.lock().unwrap().take();
        // Said confidential while it was written, and a service wrote the minutes there: written
        // again here, next (D60). Decided under the lock `confidential_set` reads it under: after
        // this, that one finds it freed and writes them again itself (#1545).
        if let Some(ended) = ended.filter(|ended| shell.written_here.lock().unwrap().remove(ended))
            && matches!(
                read_minutes(&ended, shell.language()),
                Read::Present(minutes) if minutes.provider.as_deref().is_some_and(|provider| provider != "local")
            )
        {
            shell.minutes_waiting.lock().unwrap().push_front(Queued {
                folder: ended,
                agreed: None,
                chosen: None,
                cancel: Cancel::default(),
            });
        }
    }
    if *shell.leaving.lock().unwrap() {
        return;
    }
    loop {
        // Taken from the line under its lock, and said taken: « Annuler » meanwhile withdraws it.
        let next = {
            let mut waiting = shell.minutes_waiting.lock().unwrap();
            let next = waiting.pop_front();
            *shell.promoted_minutes.lock().unwrap() = next.as_ref().map(|next| (next.folder.clone(), next.cancel.clone()));
            next
        };
        let Some(next) = next else {
            return;
        };
        // Started, or set aside (an agreement to give, a reason it cannot): the next one then.
        let token = next.cancel.clone();
        write_minutes_from(app, next.folder, next.agreed.as_deref(), next.chosen, true, next.cancel);
        free(&shell.promoted_minutes, &token);
        if shell.writing_minutes.lock().unwrap().is_some() {
            return;
        }
    }
}

/// Minutes ended because their meeting was said confidential (D60): no failure kept nor told —
/// they are made again here, first in line.
pub(crate) fn minutes_ended_here(app: &AppHandle, folder: &Path) {
    let shell = app.state::<Shell>();
    shell.written_here.lock().unwrap().remove(folder);
    let mut waiting = shell.minutes_waiting.lock().unwrap();
    waiting.retain(|queued| queued.folder != folder);
    waiting.push_front(Queued {
        folder: folder.to_path_buf(),
        agreed: None,
        chosen: None,
        cancel: Cancel::default(),
    });
    drop(waiting);
    shell.minutes_host.lock().unwrap().take();
    minutes_next(app);
}

/// Minutes the user cancelled (D92): said stopped on their page, the ones there kept, nothing
/// told; the next ones asked meanwhile started.
pub(crate) fn minutes_cancelled(app: &AppHandle, folder: &Path) {
    let shell = app.state::<Shell>();
    shell.minutes_host.lock().unwrap().take();
    shell.stopped.lock().unwrap().insert(folder.to_path_buf(), "minutes");
    minutes_next(app);
}

/// What is being made in the background, for the pages (D25): the minutes being written, by
/// what and for how long, those waiting their turn, the transcript being made and those waiting,
/// and why a meeting's last minutes were not written.
#[derive(serde::Serialize)]
pub(crate) struct Makings {
    minutes: Option<Making>,
    minutes_waiting: Vec<String>,
    transcript: Option<Hearing>,
    /// Between their transcript and their summary, not yet in line (D92).
    between: Vec<String>,
    /// The meetings whose voices step runs, and the one whose step follows the transcript being made: its
    /// number kept, the step on (D232, ADR-0023).
    voices: Vec<String>,
    voices_next: Vec<String>,
    /// The meetings whose voices were not told, until their step starts again (D263).
    voices_untold: Vec<String>,
    /// How many times each meeting's voices were made since the start, or a service failed to tell them, and their names
    /// were due or their search ended (D255), by its name:
    /// its page drawn before shows it.
    voices_made: HashMap<String, u64>,
    /// The voices' files, offered on a meeting's page while they are not here (#1795).
    voices_offer: Option<telling::Offer>,
    /// The same where the step runs with files that left the list: newer ones, offered in Settings alone (D241).
    voices_newer: Option<telling::Offer>,
    transcripts_waiting: Vec<String>,
    /// The line waits for the default Whisper model, offered in the menu, or coming.
    model_needed: bool,
    model_coming: bool,
    /// The bytes of the files coming, those that wait their turn too: the sidebar's total (D222).
    coming_bytes: u64,
    /// The bytes of the files asked for that stopped short: they leave that total, they did not come (D222), and the
    /// sidebar offers « Resume » while there are any, whichever they are (#1828).
    short_bytes: u64,
    /// The window's offer of it: its size, said as the window says sizes (D36).
    model_offer_bytes: u64,
    /// The bytes of the default models still to fetch: the first screen's button and its progress (D221).
    first_bytes: u64,
    /// Any model being fetched, and how far (D37).
    model_fetching: Option<Fetching>,
    /// A making not made, by its meeting's name: what its program said of it in developer mode,
    /// else nothing — the page says it in plain words (D29).
    transcripts_failed: HashMap<String, String>,
    transcripts_made: HashMap<String, u64>,
    failed: HashMap<String, String>,
    /// The minutes' cause and its gesture, in the user's language, when one was named (D29).
    failed_said: HashMap<String, String>,
    awaiting: HashMap<String, String>,
    made: HashMap<String, u64>,
    /// The meetings whose minutes wait for a model of Kitokey's own engine (D60, D219), and that model as offered: none
    /// when it cannot be, the engine not shipped (D143).
    llm_waiting: HashMap<String, Option<LlmOffer>>,
    /// Why its last fetch failed: its notice's sentence, in the user's language (D143).
    llm_failed: Option<LlmFailed>,
    /// Its models that are here, by their files: Settings say each on this computer (D143, D224).
    llm_files: Vec<String>,
    /// The listed models to transcribe with that are here, by their files (D225).
    hearing_files: Vec<&'static str>,
    /// What the user last cancelled of a meeting, by its name: `transcript` or `minutes` (D92).
    stopped: HashMap<String, &'static str>,
    /// The minutes left of a meeting's making, by its name, from the speeds measured here: none
    /// measured for one of its steps, or thirty seconds or less, none (D92).
    left: HashMap<String, u64>,
    /// Every summary is written to a folder too (D109); those not written there, by their meeting.
    export: bool,
    not_exported: Vec<String>,
}

#[derive(serde::Serialize)]
pub(crate) struct Fetching {
    file: String,
    held: u64,
    bytes: u64,
}

#[derive(serde::Serialize)]
pub(crate) struct Hearing {
    name: String,
    model: String,
    seconds: u64,
    /// Its summary follows it (D92).
    then: bool,
}

#[derive(serde::Serialize)]
pub(crate) struct Making {
    name: String,
    model: String,
    host: String,
    seconds: u64,
    /// Its model still loading, after `LONG_LOAD`: said in the place of what is being written.
    loading: bool,
}

/// Past this, a wait is explained (NN/g, response times: ten seconds keep the attention).
const LONG_LOAD: Duration = Duration::from_secs(10);

pub(crate) fn named(folder: &Path) -> String {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[tauri::command]
pub(crate) fn makings(shell: State<'_, Shell>) -> Makings {
    let developer = shell.settings().developer;
    let said = |why: &String| words::shown_detail(why, developer);
    // Read under one hold: a second hold of the same lock in the struct below would never be
    // given, its first still held to the statement's end.
    // Before the one being fetched: placed between the two reads, a model is never counted twice (D221).
    let first_bytes = first_models(&shell).iter().map(|(_, bytes)| bytes).sum();
    let fetched = shell.fetched.lock().unwrap().clone();
    let (failed, failed_said) = {
        let failures = shell.minutes_failed.lock().unwrap();
        let failed = failures.iter().map(|(folder, (why, ..))| (named(folder), said(why))).collect();
        // Failed by the meeting's own model: named, and chosen again where it was chosen — the
        // sentence its notification says too (D91).
        let causes = failures
            .iter()
            .filter_map(|(folder, (_, cause, own))| Some((named(folder), words::cause_said((*cause)?, own.as_deref(), shell.language()))))
            .collect();
        (failed, causes)
    };
    // Read in the order a meeting goes through them — its transcript, between the two steps, its
    // summary —, each set before the one before is cleared: a meeting made is never read in none (D92).
    let transcript = shell
        .hearing
        .lock()
        .unwrap()
        .as_deref()
        .zip(shell.hearing_by.lock().unwrap().clone())
        .map(|(folder, (model, since))| Hearing {
            name: named(folder),
            model,
            seconds: since.elapsed().as_secs(),
            then: *shell.hearing_then.lock().unwrap(),
        });
    let between: Vec<String> = shell.between.lock().unwrap().iter().map(|folder| named(folder)).collect();
    // The meeting and its model read under the lock they are set and freed under: never one without the other (#1754).
    let (writing, by) = {
        let writing = shell.writing_minutes.lock().unwrap();
        (writing.clone(), shell.minutes_by.lock().unwrap().clone())
    };
    let settings = shell.settings();
    let (voices_newer, voices_offer) = if voices_here().is_some() {
        // A service tells the voices: no newer model is offered beside it (D239).
        (voices_offer(&shell).filter(|_| settings.voices_provider.is_none()), None)
    } else {
        (None, voices_offer(&shell))
    };
    let left = time_left(&shell, &settings, writing.clone().zip(by.clone()));
    let (transcripts_waiting, model_needed) = {
        let waiting = shell.waiting.lock().unwrap();
        let names = waiting.iter().map(|(folder, ..)| named(folder)).collect();
        let needed = default_model_missing(&settings) || waiting.iter().any(|(folder, ..)| default_model_missing_for(&settings, folder));
        (names, needed)
    };
    let (coming_bytes, short_bytes) = coming_bytes(fetched.as_ref());
    Makings {
        minutes: writing.zip(by).map(|(folder, (model, host, since))| Making {
            name: named(&folder),
            model,
            host,
            seconds: since.elapsed().as_secs(),
            loading: shell.llm.loading_for().is_some_and(|loading| loading >= LONG_LOAD),
        }),
        minutes_waiting: shell
            .minutes_waiting
            .lock()
            .unwrap()
            .iter()
            .map(|queued| named(&queued.folder))
            .collect(),
        transcript,
        between,
        voices: shell.voices.running().iter().map(|folder| named(folder)).collect(),
        voices_next: shell
            .hearing
            .lock()
            .unwrap()
            .as_deref()
            // Nothing to tell them with, no step will follow: none is promised (#1795, D239).
            .filter(|folder| {
                settings.voices && voices_may_follow(&shell, folder, voices_offer.is_none()) && telling::hint(folder).is_some()
            })
            .map(named)
            .into_iter()
            .chain(shell.voices_coming.lock().unwrap().iter().map(|folder| named(folder)))
            .collect(),
        voices_untold: shell.voices.failures().iter().map(|folder| named(folder)).collect(),
        voices_made: {
            let mut made = shell.voices.made();
            for (folder, times) in shell.names.all_told() {
                *made.entry(folder).or_default() += times;
            }
            made.iter().map(|(folder, times)| (named(folder), *times)).collect()
        },
        voices_offer,
        voices_newer,
        transcripts_waiting,
        model_needed,
        coming_bytes,
        short_bytes,
        first_bytes,
        // The default model coming, not another: one fetch at a time, said as such (D37).
        model_coming: fetched.as_ref().is_some_and(|(file, ..)| file == model::file(&model::DEFAULT)),
        model_fetching: fetched.map(|(file, held, bytes)| Fetching { file, held, bytes }),
        model_offer_bytes: published().bytes,
        transcripts_failed: shell
            .transcripts_failed
            .lock()
            .unwrap()
            .iter()
            .map(|(folder, why)| (named(folder), said(why)))
            .collect(),
        transcripts_made: shell
            .transcripts_made
            .lock()
            .unwrap()
            .iter()
            .map(|(folder, times)| (named(folder), *times))
            .collect(),
        failed,
        failed_said,
        made: shell
            .minutes_made
            .lock()
            .unwrap()
            .iter()
            .map(|(folder, times)| (named(folder), *times))
            .collect(),
        awaiting: shell
            .awaiting
            .lock()
            .unwrap()
            .iter()
            .map(|(folder, host)| (named(folder), host.clone()))
            .collect(),
        llm_waiting: shell
            .llm_waiting
            .lock()
            .unwrap()
            .iter()
            .map(|(folder, file)| (named(folder), llm_offer(file)))
            .collect(),
        llm_failed: shell.llm_failed.lock().unwrap().clone(),
        llm_files: llm::files(&models_folder()),
        hearing_files: hearing_files(),
        stopped: shell
            .stopped
            .lock()
            .unwrap()
            .iter()
            .map(|(folder, what)| (named(folder), *what))
            .collect(),
        left,
        export: settings.export.is_some(),
        not_exported: shell.not_exported.lock().unwrap().keys().map(|folder| named(folder)).collect(),
    }
}

/// Where the speeds measured here are kept: beside the settings (D92).
pub(crate) fn speeds_file() -> Option<PathBuf> {
    settings::file().map(|file| file.with_file_name("speeds.json"))
}

/// A step written, measured: the seconds it took for each second of its meeting's audio, kept for its
/// model — nothing of the meeting (D92). Unwritten, the speed stays for this run alone.
pub(crate) fn measured(shell: &Shell, step: Step, folder: &Path, by: Option<(String, Instant)>) {
    let (Some((model, since)), Some(audio)) = (by, sessions::length(folder)) else {
        return;
    };
    let made_in = since.elapsed().as_secs_f64();
    if let Err(error) = shell.speeds.measured(speeds_file().as_deref(), step, &model, made_in, audio) {
        tracing::info!(detail = %error, "shell.speeds_unwritten");
    }
}

/// A step still ahead of a meeting: which, by what model, and the seconds it has run, if begun.
pub(crate) type Ahead = (Step, String, Option<f64>);

/// The minutes left of each meeting being made, from its length and the speeds measured here: its
/// step running less what it has run, and its summary when one follows (D92). One step with no speed
/// kept, or the model of its summary not known yet — a confidential meeting's is chosen as it starts —:
/// no number, never half of one. The minutes being written as `makings` read them, with their model (#1754).
pub(crate) fn time_left(shell: &Shell, settings: &Settings, written: Option<(PathBuf, (String, String, Instant))>) -> HashMap<String, u64> {
    let kept = shell.speeds.now();
    let next = |folder: &Path| {
        if confidential::marked(folder) {
            return None;
        }
        let listed = settings::whisper_models(&models_folder(), settings);
        meeting_models::applied_to(settings, folder, &listed).settings.minutes_model
    };
    let mut making: Vec<(PathBuf, Option<Vec<Ahead>>)> = Vec::new();
    let hearing = shell.hearing.lock().unwrap().clone();
    let hearing_by = shell.hearing_by.lock().unwrap().clone();
    let then = *shell.hearing_then.lock().unwrap();
    if let (Some(folder), Some((model, since))) = (hearing, hearing_by) {
        let heard = (Step::Transcript, model, Some(since.elapsed().as_secs_f64()));
        let steps = if then {
            next(&folder).map(|minutes| vec![heard, (Step::Minutes, minutes, None)])
        } else {
            Some(vec![heard])
        };
        making.push((folder, steps));
    }
    let between: Vec<PathBuf> = shell.between.lock().unwrap().iter().cloned().collect();
    for folder in between {
        let steps = next(&folder).map(|minutes| vec![(Step::Minutes, minutes, None)]);
        making.push((folder, steps));
    }
    if let Some((folder, (model, _, since))) = written {
        making.push((folder, Some(vec![(Step::Minutes, model, Some(since.elapsed().as_secs_f64()))])));
    }
    making
        .into_iter()
        .filter_map(|(folder, steps)| {
            let steps = steps?;
            let steps: Vec<(Step, &str, Option<f64>)> = steps.iter().map(|(step, model, ran)| (*step, model.as_str(), *ran)).collect();
            let minutes = speeds::said(kept.left(&steps, sessions::length(&folder)?)?)?;
            Some((named(&folder), minutes))
        })
        .collect()
}

/// Who writes the minutes changed, or a host agreed for the next ones: the meetings set aside
/// are looked at again, in the line — made now, or still waiting for the word, said anew.
pub(crate) fn look_again(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let aside: Vec<PathBuf> = shell.awaiting.lock().unwrap().drain(..).map(|(folder, _)| folder).collect();
    let named = shell
        .reread()
        .ok()
        .and_then(|settings| settings.minutes_provider.zip(settings.minutes_model));
    for folder in aside {
        let chosen = shell
            .asked_again
            .lock()
            .unwrap()
            .remove(&folder)
            .filter(|asked| asked.named == named)
            .map(|asked| asked.choice);
        write_minutes_from(app, folder, None, chosen, true, Cancel::default());
    }
}

/// The minutes' entry while they are written, and after.
pub(crate) fn minuting(app: &AppHandle, now: bool) {
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let shell = app.state::<Shell>();
        let labels = words::menu(shell.language());
        let _ = shell.minutes.set_text(if now { labels.minuting } else { labels.minutes });
        let _ = shell.minutes.set_enabled(!now);
    });
}

/// A meeting's minutes, their sections named as the page names them in `language`: v1 to v4's
/// three by their place, v5's by their ids (D111).
pub(crate) fn read_minutes(folder: &Path, language: Language) -> Read<minutes::Minutes> {
    let words = words::window(language);
    minutes::minutes_named(
        folder,
        words.meeting.minutes_sections,
        &minutes::named_by_id(words.meeting.minutes_sections, words.meeting.structure_sections),
    )
}
