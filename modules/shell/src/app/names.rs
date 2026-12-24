//! The names proposed for a meeting's voices (D255): looked for on this computer alone, once its voices are told, giving
//! way to everything the person asks for; then given, set aside or taken back from the meeting's page.

use crate::*;

/// Where the names proposed are kept: `names-proposed.json` beside the settings, the shell's own.
fn names_file() -> PathBuf {
    settings::file().map_or_else(
        || PathBuf::from("names-proposed.json"),
        |file| file.with_file_name("names-proposed.json"),
    )
}

/// A meeting's voices just told: their names are due, when a model of this computer can look for them.
pub(crate) fn names_due(app: &AppHandle, folder: &Path) {
    if llm_serving().is_none() {
        return;
    }
    match app.state::<Shell>().names.due(&names_file(), folder) {
        Ok(()) => names_taken_up(app),
        Err(error) => tracing::warn!(detail = %error, "shell.names_not_due"),
    }
}

/// The names still due looked for, on a thread of its own: just told, asked again, or left by a quit.
pub(crate) fn names_taken_up(app: &AppHandle) {
    if llm_serving().is_none() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let shell = app.state::<Shell>();
        let ask = |folder: &Path, cancel: &Cancel| {
            let model = llm_chosen(&shell.settings());
            let (address, held) = shell.llm.address(&model, llm::context_for(folder, llm::whole(&model)), cancel)?;
            names::ask(
                &program("kitokey-summary", "KITOKEY_SUMMARY"),
                folder,
                &address,
                &model,
                &held.key,
                cancel,
            )
        };
        shell
            .names
            .take_up(&names_file(), &shell.settings().sessions, &|| names_held(&shell), &ask);
    });
}

/// What a search for names gives way to: a recording, a transcript or voices being made (`voices_held`) or on their way,
/// a summary being written, in line, or about to be.
fn names_held(shell: &Shell) -> bool {
    voices_held(shell)
        || !shell.voices_coming.lock().unwrap().is_empty()
        || !shell.between.lock().unwrap().is_empty()
        || shell.writing_minutes.lock().unwrap().is_some()
        || !shell.minutes_waiting.lock().unwrap().is_empty()
}

/// Where the search for a meeting's names stands, for its page.
#[derive(serde::Serialize)]
#[serde(rename_all = "lowercase")]
enum NamesState {
    Searching,
    Failed,
    /// Nobody is named in the meeting.
    None,
    Found,
}

#[derive(serde::Serialize)]
pub(crate) struct NamesShown {
    state: NamesState,
    proposals: names::Found,
    /// The voices without a name in which none was read.
    unheard: std::collections::BTreeSet<String>,
}

/// None: nothing to say of them, never looked for or all answered.
pub(crate) fn names_shown(shell: &Shell, folder: &Path) -> Option<NamesShown> {
    let file = names_file();
    let proposals = names::open(&file, folder).unwrap_or_default();
    let state = if names::wanted(&file, folder) {
        llm_serving()?;
        if shell.names.failed(folder) {
            NamesState::Failed
        } else {
            NamesState::Searching
        }
    } else if !proposals.is_empty() {
        NamesState::Found
    } else if names::nobody(&file, folder) {
        NamesState::None
    } else {
        return None;
    };
    let unheard = names::unheard(&file, folder);
    Some(NamesShown { state, proposals, unheard })
}

/// A search that failed, made again on the person's word.
#[tauri::command]
pub(crate) fn names_again(app: AppHandle, shell: State<'_, Shell>, name: String) -> Result<(), Told> {
    shell.names.again(&session_folder(&shell, &name)?);
    names_taken_up(&app);
    Ok(())
}

/// The name proposed for a voice of the call set aside, or back.
#[tauri::command]
pub(crate) fn name_set_aside(shell: State<'_, Shell>, name: String, voice: String, aside: bool) -> Result<(), Told> {
    let folder = session_folder(&shell, &name)?;
    names::set_aside(&names_file(), &folder, &voice, aside).map_err(|error| shell.told(Failure::Unexpected, error))
}

/// The name given at `when` to a voice of the call taken back.
#[tauri::command]
pub(crate) fn voice_unnamed(shell: State<'_, Shell>, name: String, voice: String, when: String) -> Result<(), Told> {
    voice_changed(&shell, &name, |folder| voices::voice_unnamed(folder, "remote", &voice, &when))?;
    tracing::info!("shell.voice_unnamed");
    Ok(())
}
