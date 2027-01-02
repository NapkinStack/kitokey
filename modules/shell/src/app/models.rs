//! The models: published, offered, fetched, installed.

use crate::*;

#[derive(serde::Serialize)]
pub(crate) struct LlmOffer {
    file: String,
    bytes: u64,
}

/// Why the last fetch of `file` failed: its notice's sentence, in the user's language (D143).
#[derive(Clone, serde::Serialize)]
pub(crate) struct LlmFailed {
    file: String,
    said: String,
}

/// The default model as published — or, for whoever tries Kitokey, as `KITOKEY_MODEL_PUBLISHED`
/// says: its address, its size in bytes and its SHA-256, separated by spaces.
pub(crate) fn published() -> Published {
    published_at(0)
}

/// One of the models offered, as published — or as `KITOKEY_MODEL_PUBLISHED` says, its
/// entries separated by `;` in the order of the list offered.
pub(crate) fn published_at(index: usize) -> Published {
    // The list may have been read again since the index was taken: none there is the default.
    let listed = offered().get(index).map_or(model::DEFAULT, |listed| listed.published);
    published_named(index).unwrap_or_else(|| store::shown(listed, store::BUILT.as_ref()))
}

/// What `KITOKEY_MODEL_PUBLISHED` says of one of the models offered, if it says it.
pub(crate) fn published_named(index: usize) -> Option<Published> {
    std::env::var("KITOKEY_MODEL_PUBLISHED")
        .ok()
        .and_then(|named| published_from(named.split(';').nth(index)?))
}

/// A model named for a trial: its address, its size in bytes and its SHA-256, separated by spaces.
pub(crate) fn published_from(named: &str) -> Option<Published> {
    let [address, bytes, sha256] = named.split(' ').collect::<Vec<_>>()[..] else {
        return None;
    };
    let leaked = |text: &str| -> &'static str { Box::leak(text.to_owned().into_boxed_str()) };
    Some(Published {
        address: leaked(address),
        host: leaked(registry::host(address)),
        bytes: bytes.parse().ok()?,
        sha256: leaked(sha256),
    })
}

/// Puts the entry that fetches the model in the menu, and says why: nothing is fetched yet.
pub(crate) fn offer(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let wanted = published();
    tell(app, &words::model_needed(shell.language(), wanted.bytes, wanted.host));
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let shell = app.state::<Shell>();
        let _ = shell
            .download
            .set_text(words::download(shell.language(), wanted.bytes, wanted.host));
        let _ = shell.download.set_enabled(true);
        if !shell
            .menu
            .items()
            .unwrap_or_default()
            .iter()
            .any(|item| item.id() == shell.download.id())
        {
            let _ = shell.menu.insert(&shell.download, 3);
        }
    });
}

/// What Apple's SpeechAnalyzer offers on this Mac, in the system's language (D42, D64): asked of
/// `kitokey-speech` beside the shell, away from the window; none where it is not.
#[tauri::command]
pub(crate) async fn speech_shown(shell: State<'_, Shell>) -> Result<Option<speech::Status>, ()> {
    let language = shell.system.code();
    let program = program("kitokey-speech", "KITOKEY_SPEECH");
    Ok(tauri::async_runtime::spawn_blocking(move || speech::status(&program, language))
        .await
        .ok()
        .flatten())
}

/// Apple's model of the system's language (D64), fetched by macOS from Apple on the user's click (D42);
/// then SpeechAnalyzer is who hears. A refusal is logged with what the program said, and said
/// on the page in a sentence of its own.
#[tauri::command]
pub(crate) async fn speech_installed(shell: State<'_, Shell>) -> Result<(), ()> {
    // One download at a time: a second click while macOS fetches it asks nothing more.
    static INSTALLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if INSTALLING.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return Err(());
    }
    let language = shell.system.code();
    let program = program("kitokey-speech", "KITOKEY_SPEECH");
    tracing::info!(language, "shell.speech_install");
    let installed = tauri::async_runtime::spawn_blocking(move || speech::install(&program, language)).await;
    INSTALLING.store(false, std::sync::atomic::Ordering::SeqCst);
    match installed.map_err(|error| error.to_string()).and_then(|done| done) {
        Ok(()) => {
            tracing::info!(language, "shell.speech_installed");
            Ok(())
        }
        Err(detail) => {
            tracing::warn!(detail = %detail, "shell.speech_install_failed");
            Err(())
        }
    }
}

/// The default Whisper model is the one heard with, and not on this computer: offered (D36). Not
/// when Apple's SpeechAnalyzer hears (D42), nor for a model the user named — theirs.
pub(crate) fn default_model_missing(settings: &Settings) -> bool {
    settings.engine == Engine::Whisper && settings.model == Settings::default().model && !settings.model.is_file()
}

/// The same for one meeting: a confidential one is heard by Whisper where a service is named (D60).
pub(crate) fn default_model_missing_for(settings: &Settings, folder: &Path) -> bool {
    let whisper = match settings.engine {
        Engine::Whisper => true,
        Engine::Service => confidential::marked(folder),
        Engine::SpeechAnalyzer => false,
    };
    whisper && settings.model == Settings::default().model && !settings.model.is_file()
}

/// The window's offer of the default model, where it says it is missing (D36): the tray's own
/// fetch. One the user named is theirs: nothing is fetched for it.
#[tauri::command]
pub(crate) fn model_fetch(app: AppHandle) {
    let model = app.state::<Shell>().settings().model;
    if model == Settings::default().model && !model.is_file() {
        fetch(&app, 0);
    }
}

/// `file`, a model of `kitokey-llm`'s, as the list held publishes it — or, for whoever tries Kitokey, as
/// `KITOKEY_LLM_PUBLISHED` says: its address, its size in bytes and its SHA-256, separated by spaces, for the listed
/// model its address names, else for this computer's own; several, `;` between them.
pub(crate) fn llm_published(file: &str) -> Option<Published> {
    if std::env::var("KITOKEY_LLM_PUBLISHED").is_ok() {
        return llm_trial(file);
    }
    let list = registry::list();
    let local = list.named(file)?;
    Some(store::shown(local.published, store::BUILT.as_ref()))
}

fn llm_trial(file: &str) -> Option<Published> {
    let trials = std::env::var("KITOKEY_LLM_PUBLISHED").ok()?;
    trials.split(';').filter_map(published_from).find(|trial| {
        let named = model::file(trial);
        registry::list().named(named).map_or(llm::model(), |_| named) == file
    })
}

/// `file` as offered: `kitokey-llm` shipped, this model of its absent and listed (D143, D224).
pub(crate) fn llm_offer(file: &str) -> Option<LlmOffer> {
    if models_folder().join(file).is_file() || !llm_launch().program.is_file() {
        return None;
    }
    llm_published(file).map(|wanted| LlmOffer {
        file: file.into(),
        bytes: wanted.bytes,
    })
}

/// « Recommended » as offered where `writes`, the model in use, is not the newer one (D241).
pub(crate) fn llm_newer(settings: &Settings, writes: &str) -> Option<LlmOffer> {
    let named = settings.minutes_provider.as_deref().zip(settings.minutes_model.as_deref());
    llm::newer(named, writes).and_then(llm_offer)
}

/// What left the list and is still on this computer: the file a deletion is asked by, its bytes, whether it is in use.
#[derive(serde::Serialize)]
pub(crate) struct LeftShown {
    file: String,
    bytes: u64,
    used: bool,
}

/// `files`, one model's, as shown.
fn left_shown(files: &[String], used: bool) -> LeftShown {
    let size = |file: &String| std::fs::metadata(models_folder().join(file)).map_or(0, |data| data.len());
    LeftShown {
        file: files[0].clone(),
        bytes: files.iter().map(size).sum(),
        used,
    }
}

/// The engine's models that left the list (D241), `writes` the one in use: none said so while a service is the `provider`, though a confidential meeting's minutes still need it.
pub(crate) fn llm_left(writes: &str, provider: Option<&str>) -> Vec<LeftShown> {
    let service = provider.is_some_and(|provider| !llm::is_marker(provider));
    let files = llm::unlisted(&models_folder());
    files
        .iter()
        .map(|file| left_shown(std::slice::from_ref(file), !service && file == writes))
        .collect()
}

/// The files of each voices' entry that left the list.
fn voices_gone_files() -> Vec<Vec<String>> {
    let left = |listed: registry::Voices| telling::gone(&listed, &registry::list().left.voices, &models_folder());
    voices_listed().map_or_else(Vec::new, left)
}

/// The voices' models that left the list: none in use while a `service` tells the voices (D239).
pub(crate) fn voices_gone(service: bool) -> Vec<LeftShown> {
    let used = voices_here()
        .filter(|_| !service)
        .map(|model| [model.segmentation, model.embedding]);
    let used = |file: &String| used.as_ref().is_some_and(|used| used.contains(&models_folder().join(file)));
    let files = voices_gone_files();
    files.iter().map(|files| left_shown(files, files.iter().any(used))).collect()
}

/// The listed models to transcribe with that are on this computer, by their files.
pub(crate) fn hearing_files() -> Vec<&'static str> {
    let listed = offered();
    let files = listed.iter().map(|listed| model::file(&listed.published));
    files.filter(|file| models_folder().join(file).is_file()).collect()
}

/// `file`, a listed model of `kitokey-llm`'s, fetched on the user's click (D143, D224), unless it is here
/// or a fetch is on: room checked first, its sum after. Here, the minutes that waited are made.
#[tauri::command]
pub(crate) fn llm_fetch(app: AppHandle, file: String) {
    let Some(wanted) = llm_wanted(&file) else {
        return;
    };
    // Taken before the page is answered: it reads how far the fetch came at once (D165).
    if llm_taken(&app.state::<Shell>(), &file, wanted.bytes) {
        std::thread::spawn(move || llm_fetch_taken(&app, &file, &wanted, false));
    }
}

/// The one fetch at a time, taken for `file`: said as asked for, on its way. False, another is on.
fn taken(shell: &Shell, file: &str, bytes: u64) -> bool {
    if std::mem::replace(&mut *shell.fetching.lock().unwrap(), true) {
        return false;
    }
    model::ask(&models_folder(), &[file.to_owned()]);
    *shell.fetched.lock().unwrap() = Some((file.to_owned(), 0, bytes));
    true
}

/// The fetch of `file` ended so, and another may be taken.
fn freed(shell: &Shell, file: &str, outcome: &Result<(), model::Failed>) {
    // No more cancelled from here on: a cancel left after its fetch ended would stop the next one.
    *shell.fetched.lock().unwrap() = None;
    model::ended(&models_folder().join(file), outcome);
    if let Err(why) = outcome {
        errors::steps::fetch(file, why);
    }
    *shell.fetching.lock().unwrap() = false;
}

/// As `llm_fetch`, on this thread: true once the fetch has ended, false at once when one is on. `resumed`: taken up
/// at a start, with no gesture.
fn llm_fetch_now(app: &AppHandle, file: &str, resumed: bool) -> bool {
    let Some(wanted) = llm_wanted(file) else {
        return true;
    };
    if !llm_taken(&app.state::<Shell>(), file, wanted.bytes) {
        return false;
    }
    llm_fetch_taken(app, file, &wanted, resumed);
    true
}

/// `file` as listed, when it is still to fetch.
fn llm_wanted(file: &str) -> Option<Published> {
    let wanted = llm_published(file);
    if wanted.is_none() {
        tracing::error!("shell.llm_unlisted");
    }
    wanted.filter(|_| !models_folder().join(file).is_file())
}

/// As `taken`, and why the one before failed is said no more.
fn llm_taken(shell: &Shell, file: &str, bytes: u64) -> bool {
    let taken = taken(shell, file, bytes);
    if taken {
        *shell.llm_failed.lock().unwrap() = None;
    }
    taken
}

/// The fetch of `file`, already taken, to its end.
fn llm_fetch_taken(app: &AppHandle, file: &str, wanted: &Published, resumed: bool) {
    let to = models_folder().join(file);
    {
        // A model named for a trial (the e2e's fakes) is never asked of the store (D192).
        let shop = if std::env::var("KITOKEY_LLM_PUBLISHED").is_ok() {
            None
        } else {
            store::BUILT
        };
        let outcome = llm::fetch_from(wanted, shop.as_ref(), &to, &mut |held| {
            if let Some((_, far, _)) = app.state::<Shell>().fetched.lock().unwrap().as_mut() {
                *far = held;
            }
        });
        let shell = app.state::<Shell>();
        freed(&shell, file, &outcome);
        if let Err(why) = &outcome {
            tracing::error!(file, detail = %why, "shell.llm_fetch_failed");
        }
        let notice = words::llm_fetched(&outcome, shell.language());
        // Cancelled, no failure is drawn: the same button is back (D222).
        if outcome.as_ref().is_err_and(|failed| *failed != model::Failed::Cancelled) {
            *shell.llm_failed.lock().unwrap() = Some(LlmFailed {
                file: file.into(),
                said: notice.body.clone(),
            });
        }
        if model::told(&outcome, resumed) {
            tell(app, &notice);
        }
        // The minutes that waited for this model: made now, as they were asked (D60, D226).
        if outcome.is_ok() {
            let waited = shell.llm_waiting.lock().unwrap().clone();
            for (folder, _) in waited.into_iter().filter(|(_, model)| model == file) {
                let chosen = shell.minutes_tried.lock().unwrap().get(&folder).cloned().flatten();
                write_minutes_from(app, folder, None, chosen, true, Cancel::default());
            }
        }
    }
}

/// One of the models Settings offer, fetched on the user's click, unless it is there (D37).
#[tauri::command]
pub(crate) fn model_offered_fetch(app: AppHandle, file: String) {
    let Some(index) = offered().iter().position(|listed| model::file(&listed.published) == file) else {
        return;
    };
    if !models_folder().join(&file).is_file() {
        fetch(&app, index);
    }
}

/// The fetch running, cancelled on its « Cancel » (D221, D222): it stops at its next step and keeps
/// nothing. `all`, the sidebar's: those that wait their turn too, or the next would start by itself.
/// With none, nothing is stopped.
#[tauri::command]
pub(crate) fn model_cancel(shell: State<'_, Shell>, all: bool) {
    // The one running first, as it was asked for: « Resume » takes them up in that order (#1811, #1828).
    let queue = QUEUE.lock().unwrap();
    let on = shell.fetched.lock().unwrap().as_ref().map(|(file, ..)| file.clone());
    let waiting = queue
        .iter()
        .flatten()
        .map(|(file, _)| file)
        .filter(|file| all && on.as_ref() != Some(*file));
    for file in on.iter().chain(waiting) {
        model::cancel(&models_folder().join(file));
    }
}

/// A model of Settings' list on disk, or one that left it (D241), deleted once the person confirmed (D222): its file
/// leaves the disk, a voices' model's two; the transcription model in use gives way to « Recommended ».
#[tauri::command]
pub(crate) fn model_delete(shell: State<'_, Shell>, file: String) -> Result<(), Told> {
    let listed = offered().iter().any(|listed| model::file(&listed.published) == file)
        || registry::list().named(&file).is_some()
        || llm::unlisted(&models_folder()).contains(&file);
    let voices = voices_gone_files().into_iter().find(|files| files[0] == file);
    if (!listed && voices.is_none()) || shell.fetched.lock().unwrap().as_ref().is_some_and(|(coming, ..)| *coming == file) {
        return Err(shell.told(Failure::ModelAbsent, "no model Kitokey keeps is on disk by that name"));
    }
    let to = models_folder().join(&file);
    let _saving = shell.saving.lock().unwrap();
    let settings = shell.read_or_told()?;
    for file in voices.unwrap_or_else(|| vec![file]) {
        model::delete(&models_folder().join(file)).map_err(|error| shell.told(model::undeleted(&error), error))?;
    }
    let kept = settings.clone().model_deleted(&to);
    if kept != settings {
        shell.write_or_told(&kept)?;
        *shell.settings.lock().unwrap() = kept;
    }
    Ok(())
}

/// Fetches the default model, on the user's click — their agreement. Ready, the entry leaves
/// the menu and the waiting transcript is made; cut or refused, it is said, and the entry
/// takes it up again.
pub(crate) fn fetch(app: &AppHandle, index: usize) {
    let coming = wanted_at(index);
    // Taken before the page is answered: it reads how far the fetch came at once (D165).
    if taken(&app.state::<Shell>(), coming.0, coming.1.bytes) {
        let app = app.clone();
        std::thread::spawn(move || model_fetch_taken(&app, index, coming, false));
    }
}

/// As `fetch`, on this thread: true once the fetch has ended, false at once when one is on. `resumed`: as above.
fn fetch_now(app: &AppHandle, index: usize, resumed: bool) -> bool {
    let coming = wanted_at(index);
    if !taken(&app.state::<Shell>(), coming.0, coming.1.bytes) {
        return false;
    }
    model_fetch_taken(app, index, coming, resumed);
    true
}

/// The model at `index`: the file it is kept as, what is fetched, and the store it is asked of.
fn wanted_at(index: usize) -> (&'static str, Published, Option<store::Store<'static>>) {
    // The list read once: its address and the file it is kept as are one model's, whatever is
    // read again meanwhile.
    let listed = offered().get(index).map_or(model::DEFAULT, |listed| listed.published);
    // A model named for a trial (the e2e's fakes) is never asked of the store (D192).
    let named = published_named(index);
    let shop = if named.is_some() { None } else { store::BUILT };
    let wanted = named.unwrap_or_else(|| store::shown(listed, shop.as_ref()));
    (model::file(&listed), wanted, shop)
}

/// The fetch of the model at `index`, already taken, to its end.
fn model_fetch_taken(app: &AppHandle, index: usize, (file, wanted, shop): (&str, Published, Option<store::Store>), resumed: bool) {
    let to = models_folder().join(file);
    // The tray's entry is the default model's: it says how far that one is, and waits while
    // another comes — one fetch at a time.
    let label = move |app: &AppHandle, text: Option<String>, enabled: bool| {
        let app = app.clone();
        let _ = app.clone().run_on_main_thread(move || {
            let shell = app.state::<Shell>();
            if let Some(text) = text {
                let _ = shell.download.set_text(text);
            }
            let _ = shell.download.set_enabled(enabled);
        });
    };
    // In the language spoken at each step: chosen meanwhile, it is said in it (D64).
    let said = move |app: &AppHandle, held: u64| (index == 0).then(|| words::fetching(app.state::<Shell>().language(), held, wanted.bytes));
    label(app, said(app, 0), false);
    {
        let mut shown = String::new();
        let outcome = store::fetch(&wanted, shop.as_ref(), &to, &mut |held| {
            if let Some((_, far, _)) = app.state::<Shell>().fetched.lock().unwrap().as_mut() {
                *far = held;
            }
            let text = words::fetching(app.state::<Shell>().language(), held, wanted.bytes);
            if text != shown {
                shown.clone_from(&text);
                label(app, said(app, held), false);
            }
        });
        let shell = app.state::<Shell>();
        freed(&shell, file, &outcome);
        let told = model::told(&outcome, resumed);
        let outcome = outcome.map_err(|failed| failed.to_string());
        if let Err(why) = &outcome {
            tracing::error!(file, detail = %why, "shell.model_fetch_failed");
        }
        // The one the transcripts are made with: those in line follow it. Another is chosen
        // in Settings, the choice the user's (D37).
        let chosen = shell.settings().model == to;
        if told {
            tell(app, &words::fetched(&outcome, chosen, shell.language()));
        }
        if outcome.is_err() {
            let text = words::download(shell.language(), published().bytes, published().host);
            label(app, Some(text), true);
            return;
        }
        if index != 0 {
            label(app, None, true);
            return;
        }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            let shell = handle.state::<Shell>();
            let _ = shell.menu.remove(&shell.download);
        });
        // The meetings in line, none other: fetched from Settings, none may wait (D36).
        if chosen {
            transcribe_next(app);
        }
    }
}

/// The tray's menu in the language spoken now (D64): each entry's words, as it stands.
pub(crate) fn relabel(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let shown = match (shell.recording.lock().unwrap().is_some(), *shell.stopping.lock().unwrap()) {
        (false, _) => Shown::Idle,
        (true, false) => Shown::Recording,
        (true, true) => Shown::Stopping,
    };
    let hearing = shell.transcription.lock().unwrap().is_some();
    let writing = shell.writing_minutes.lock().unwrap().is_some();
    show(app, shown);
    transcribing(app, hearing);
    minuting(app, writing);
    let app = app.clone();
    let _ = app.clone().run_on_main_thread(move || {
        let shell = app.state::<Shell>();
        let labels = words::menu(shell.language());
        let _ = shell.open.set_text(labels.open);
        let _ = shell.show_bar.set_text(labels.show_bar);
        let _ = shell.quit.set_text(labels.quit);
        // The model's entry, while it is offered: how far it is, or what it fetches.
        let wanted = published();
        let default = model::file(&model::DEFAULT);
        let text = match shell.fetched.lock().unwrap().as_ref() {
            Some((file, held, _)) if file == default => words::fetching(shell.language(), *held, wanted.bytes),
            _ => words::download(shell.language(), wanted.bytes, wanted.host),
        };
        let _ = shell.download.set_text(text);
    });
}

/// One of the voices' two files, fetched on this thread as a model is: true once ended, false when one is on. Both
/// here, the meetings whose number waited for them have their voices told.
fn voices_fetch_now(app: &AppHandle, wanted: &Published, resumed: bool) -> bool {
    let shell = app.state::<Shell>();
    let file = model::file(wanted);
    if !taken(&shell, file, wanted.bytes) {
        return false;
    }
    let outcome = store::fetch(wanted, voices_store(), &models_folder().join(file), &mut |held| {
        if let Some((_, far, _)) = app.state::<Shell>().fetched.lock().unwrap().as_mut() {
            *far = held;
        }
    });
    freed(&shell, file, &outcome);
    if let Err(failed) = &outcome {
        // Cancelled is no failure (D222).
        if *failed != model::Failed::Cancelled {
            tracing::error!(file, ?failed, "shell.voices_model_failed");
        }
        // The cause and what to do, as the summary engine's: its sentence names neither engine.
        if model::told(&outcome, resumed) {
            *shell.voices_failed.lock().unwrap() = Some(words::llm_fetched(&outcome, shell.language()).body);
        }
    } else {
        voices_caught_up(app);
    }
    true
}

/// The voices' files not here, as a meeting's page offers them (#1795).
pub(crate) fn voices_offer(shell: &Shell) -> Option<telling::Offer> {
    let listed = voices_listed()?;
    let queued = !voices_in_line().is_empty();
    let on = shell.fetched.lock().unwrap().clone();
    let failed = shell.voices_failed.lock().unwrap().clone();
    telling::offer(&listed, &models_folder(), queued, on.as_ref(), failed)
}

/// The voices' files not here, fetched on a meeting's « Télécharger » or its « Réessayer » (#1795): after the
/// model that is on, if any. Pressed on the page of a meeting, `name`, it asks for that one's voices too (D263).
#[tauri::command]
pub(crate) fn voices_fetch(app: AppHandle, shell: State<'_, Shell>, name: Option<String>) {
    if let Some(folder) = name.and_then(|name| session_folder(&shell, &name).ok()) {
        shell.voices_awaited.lock().unwrap().insert(folder);
    }
    let files = voices_files();
    let away = files.iter().map(model::file).filter(|file| !models_folder().join(file).is_file());
    asked_for(&app, away.map(str::to_owned).collect());
}

/// The voices' files asked for and not ended, the one on among them.
fn voices_in_line() -> Vec<String> {
    let theirs = voices_files();
    let queue = QUEUE.lock().unwrap();
    let waiting = queue.iter().flatten().map(|(file, _)| file.clone());
    waiting
        .filter(|file| theirs.iter().any(|published| model::file(published) == file))
        .collect()
}

/// « Cancel » beside their one progress: both files stopped, or the second would start by itself (#1795, D222).
#[tauri::command]
pub(crate) fn voices_cancel(shell: State<'_, Shell>) {
    shell.voices_awaited.lock().unwrap().clear();
    for file in voices_in_line() {
        model::cancel(&models_folder().join(file));
    }
}

/// The voices' two files as listed, none when the list names none.
fn voices_files() -> Vec<Published> {
    voices_listed().map_or_else(Vec::new, |listed| vec![listed.segmentation, listed.embedding])
}

/// The default models still to fetch, each file with its bytes (D221): the default transcription model when it
/// is the one chosen, Kitokey's own minutes model, the voices' files when the step is on — none here, and none for a
/// step that one which left the list still serves (D241).
pub(crate) fn first_models(shell: &Shell) -> Vec<(String, u64)> {
    let settings = shell.settings();
    let whisper = (settings.model == Settings::default().model).then(|| (model::file(&model::DEFAULT), published().bytes));
    let llm = llm_published(llm::model()).filter(|_| llm_serving().is_none());
    let llm = llm.map(|published| (llm::model(), published.bytes));
    let told = !settings.voices || voices_here().is_some();
    let voices = voices_files().into_iter().filter(|_| !told);
    whisper
        .into_iter()
        .chain(llm)
        .chain(voices.map(|published| (model::file(&published), published.bytes)))
        .filter(|(file, _)| !models_folder().join(file).is_file())
        .map(|(file, bytes)| (file.to_owned(), bytes))
        .collect()
}

/// The files to fetch one after the other, each with whether a start takes it up, by the thread that does: none, no
/// thread does. The first is the one on, until it ended: « Cancel » and a page find it here even between two
/// steps (D222, #1795).
static QUEUE: std::sync::Mutex<Option<Vec<(String, bool)>>> = std::sync::Mutex::new(None);

/// Fetches `files` one after the other in the background, each once the fetch that is on has ended (D221).
/// Asked while a queue runs, they join it. One no longer asked for when its turn comes is left out.
fn queued(app: &AppHandle, files: Vec<String>, resumed: bool) {
    let files: Vec<(String, bool)> = files.into_iter().map(|file| (file, resumed)).collect();
    let mut queue = QUEUE.lock().unwrap();
    if let Some(waiting) = queue.as_mut() {
        return waiting.extend(files);
    }
    *queue = Some(files);
    drop(queue);
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            let (next, resumed) = {
                let mut queue = QUEUE.lock().unwrap();
                match queue.as_ref().and_then(|waiting| waiting.first()) {
                    Some(first) => first.clone(),
                    None => return *queue = None,
                }
            };
            while model::asked(&models_folder()).contains(&next) && !file_fetched(&app, &next, resumed) {
                std::thread::sleep(Duration::from_millis(200));
            }
            let mut queue = QUEUE.lock().unwrap();
            queue.as_mut().map(|waiting| waiting.remove(0));
            // Left out, it had no fetch to end its cancel — unless its own button has one on, which the cancel stops.
            let on = app.state::<Shell>().fetched.lock().unwrap().clone();
            if on.is_none_or(|(file, ..)| file != next) {
                model::spent(&models_folder().join(&next));
            }
        }
    });
}

/// The bytes of what is being fetched, `on`, and of the files that wait their turn after it: the sidebar's total
/// (D222). Then those of the files asked for that stopped short: they leave the total, they did not come.
pub(crate) fn coming_bytes(on: Option<&(String, u64, u64)>) -> (u64, u64) {
    let folder = models_folder();
    let queue = QUEUE.lock().unwrap().clone().unwrap_or_default();
    let asked = if queue.is_empty() { Vec::new() } else { model::asked(&folder) };
    let is_on = |file: &String| on.is_some_and(|(one, ..)| one == file);
    // One on disk is come, though its turn is not over.
    let waiting: Vec<_> = queue
        .iter()
        .map(|(file, _)| file)
        .filter(|file| asked.contains(file) && !is_on(file) && !folder.join(file).is_file())
        .collect();
    let stopped = model::stopped_in(&folder);
    let short = stopped.iter().filter(|file| !is_on(file) && !waiting.contains(file));
    let coming = on.map_or(0, |(.., bytes)| *bytes) + waiting.iter().map(|file| bytes_of(file)).sum::<u64>();
    (coming, short.map(|file| bytes_of(file)).sum())
}

/// The size of one of the files a start or the first screen asks for, as listed; none listed so, nothing.
fn bytes_of(file: &str) -> u64 {
    if let Some(published) = llm_published(file) {
        return published.bytes;
    }
    match offered().iter().position(|listed| model::file(&listed.published) == file) {
        Some(index) => published_at(index).bytes,
        None => voices_files()
            .iter()
            .find(|published| model::file(published) == file)
            .map_or(0, |published| published.bytes),
    }
}

/// The file asked for, fetched as what it is: true once ended, false when another fetch is on. Here already, or
/// no longer listed, it is asked for no more.
fn file_fetched(app: &AppHandle, file: &str, resumed: bool) -> bool {
    let to = models_folder().join(file);
    if to.is_file() {
        model::ended(&to, &Ok(()));
        return true;
    }
    if llm_published(file).is_some() {
        return llm_fetch_now(app, file, resumed);
    }
    if let Some(index) = offered().iter().position(|listed| model::file(&listed.published) == file) {
        return fetch_now(app, index, resumed);
    }
    if let Some(wanted) = voices_files().iter().find(|published| model::file(published) == file) {
        return voices_fetch_now(app, wanted, resumed);
    }
    model::ended(&to, &Ok(()));
    true
}

/// The default models, fetched in the background on the first screen's « Download (x GB) » — the
/// person's agreement, their size said first (D221, App Store Review Guidelines 4.2.3(ii)).
#[tauri::command]
pub(crate) fn first_fetch(app: AppHandle) {
    asked_for(
        &app,
        first_models(&app.state::<Shell>()).into_iter().map(|(file, _)| file).collect(),
    );
}

/// Files the person asked for, fetched one after the other: kept before the first is, so that a quit between two of
/// them loses none. Asked for again, whichever button did, the voices' files are no longer said to have failed.
fn asked_for(app: &AppHandle, files: Vec<String>) {
    app.state::<Shell>().voices_failed.lock().unwrap().take();
    model::ask(&models_folder(), &files);
    queued(app, files, false);
}

/// The settings written: where another model or a service was chosen for a step, that step's files stopped short are
/// wanted no more, the one chosen aside, and the newer one offered beside it (D241) — else the sidebar offers « Resume » for a model put aside (#1828).
pub(crate) fn replaced(before: &Settings, now: &Settings) {
    let folder = models_folder();
    let heard = (before.engine, &before.model) != (now.engine, &now.model);
    let written = (&before.minutes_provider, &before.minutes_model) != (&now.minutes_provider, &now.minutes_model);
    let here = now.minutes_provider.as_deref().is_none_or(llm::is_marker);
    let writes = llm_chosen(now);
    let newer = llm_newer(now, &writes).map(|offer| offer.file);
    for file in model::stopped_in(&folder) {
        let to = folder.join(&file);
        let gone = if llm_published(&file).is_some() {
            written && !(here && (writes == file || newer.as_ref() == Some(&file)))
        } else {
            heard
                && offered().iter().any(|listed| model::file(&listed.published) == file)
                && !(now.engine == Engine::Whisper && now.model == to)
        };
        if gone {
            model::unstopped(&to);
        }
    }
}

/// The sidebar's « Resume » (#1811): every file asked for that stopped short, in its order, and no other.
#[tauri::command]
pub(crate) fn models_resume(app: AppHandle) {
    asked_for(&app, model::stopped_in(&models_folder()));
}

/// At a start, the files the person asked for that a quit or a cut left unfinished are taken up, and no other
/// (D221): never a model only because another one was begun.
pub(crate) fn first_resumed(app: &AppHandle) {
    let files = model::asked(&models_folder());
    if !files.is_empty() {
        queued(app, files, true);
    }
}
