//! The models: published, offered, fetched, installed.

use crate::*;

#[derive(serde::Serialize)]
pub(crate) struct LlmOffer {
    file: &'static str,
    bytes: u64,
    host: &'static str,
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

/// `kitokey-llm`'s model as ADR-0010's list ships it — or, for whoever tries Kitokey, as
/// `KITOKEY_LLM_PUBLISHED` says: its address, its size in bytes and its SHA-256, separated by spaces.
pub(crate) fn llm_published() -> Option<Published> {
    if let Ok(named) = std::env::var("KITOKEY_LLM_PUBLISHED") {
        return published_from(&named);
    }
    registry::engine(registry::SHIPPED)
        .ok()
        .map(|listed| store::shown(listed, store::BUILT.as_ref()))
}

/// `kitokey-llm`'s model as offered: its program shipped, its model absent and listed (D143).
pub(crate) fn llm_offer() -> Option<LlmOffer> {
    if llm_here() || !llm_launch().program.is_file() {
        return None;
    }
    llm_published().map(|wanted| LlmOffer {
        file: llm::MODEL,
        bytes: wanted.bytes,
        host: wanted.host,
    })
}

/// `kitokey-llm`'s model, fetched on the user's click (D143), unless it is here
/// or a fetch is on: room checked first, its sum after. Here, the minutes that waited are made.
#[tauri::command]
pub(crate) fn llm_fetch(app: AppHandle) {
    std::thread::spawn(move || llm_fetch_now(&app));
}

/// As `llm_fetch`, on this thread: returns once the fetch has ended, or at once when one is on.
fn llm_fetch_now(app: &AppHandle) {
    let Some(wanted) = llm_published() else {
        return tracing::error!("shell.llm_unlisted");
    };
    if llm_here() {
        return;
    }
    let shell = app.state::<Shell>();
    if std::mem::replace(&mut *shell.fetching.lock().unwrap(), true) {
        return;
    }
    *shell.fetched.lock().unwrap() = Some((llm::MODEL.to_owned(), 0, wanted.bytes));
    *shell.llm_failed.lock().unwrap() = None;
    {
        // A model named for a trial (the e2e's fakes) is never asked of the store (D192).
        let shop = if std::env::var("KITOKEY_LLM_PUBLISHED").is_ok() {
            None
        } else {
            store::BUILT
        };
        let outcome = llm::fetch_from(&wanted, shop.as_ref(), &models_folder(), &mut |held| {
            if let Some((_, far, _)) = app.state::<Shell>().fetched.lock().unwrap().as_mut() {
                *far = held;
            }
        });
        let shell = app.state::<Shell>();
        *shell.fetched.lock().unwrap() = None;
        *shell.fetching.lock().unwrap() = false;
        if let Err(why) = &outcome {
            tracing::error!(detail = %why, "shell.llm_fetch_failed");
        }
        let notice = words::llm_fetched(&outcome, shell.language());
        if outcome.is_err() {
            *shell.llm_failed.lock().unwrap() = Some(notice.body.clone());
        }
        tell(app, &notice);
        // The confidential minutes that waited for an engine on this computer: made now (D60).
        if outcome.is_ok() {
            let waited: Vec<PathBuf> = shell.llm_waiting.lock().unwrap().iter().cloned().collect();
            for folder in waited {
                write_minutes_from(app, folder, None, None, true, Cancel::default());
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

/// Fetches the default model, on the user's click — their agreement. Ready, the entry leaves
/// the menu and the waiting transcript is made; cut or refused, it is said, and the entry
/// takes it up again.
pub(crate) fn fetch(app: &AppHandle, index: usize) {
    let app = app.clone();
    std::thread::spawn(move || fetch_now(&app, index));
}

/// As `fetch`, on this thread: returns once the fetch has ended, or at once when one is on.
fn fetch_now(app: &AppHandle, index: usize) {
    let shell = app.state::<Shell>();
    if std::mem::replace(&mut *shell.fetching.lock().unwrap(), true) {
        return;
    }
    // The list read once: its address and the file it is kept as are one model's, whatever is
    // read again meanwhile.
    let listed = offered().get(index).map_or(model::DEFAULT, |listed| listed.published);
    // A model named for a trial (the e2e's fakes) is never asked of the store (D192).
    let named = published_named(index);
    let shop = if named.is_some() { None } else { store::BUILT };
    let wanted = named.unwrap_or_else(|| store::shown(listed, shop.as_ref()));
    let file = model::file(&listed);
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
    *shell.fetched.lock().unwrap() = Some((file.to_owned(), 0, wanted.bytes));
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
        })
        .map_err(|failed| failed.to_string());
        let shell = app.state::<Shell>();
        *shell.fetched.lock().unwrap() = None;
        *shell.fetching.lock().unwrap() = false;
        if let Err(why) = &outcome {
            tracing::error!(detail = %why, "shell.model_fetch_failed");
        }
        // The one the transcripts are made with: those in line follow it. Another is chosen
        // in Settings, the choice the user's (D37).
        let chosen = shell.settings().model == to;
        tell(app, &words::fetched(&outcome, chosen, shell.language()));
        if outcome.is_err() {
            let text = words::download(shell.language(), published().bytes, published().host);
            return label(app, Some(text), true);
        }
        if index != 0 {
            return label(app, None, true);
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

/// The default models still to fetch, and their bytes (D221): the default transcription model when it
/// is the one chosen, Kitokey's own minutes model, the voices' files when the step is on — none here.
pub(crate) fn first_models(shell: &Shell) -> (bool, bool, Vec<Published>, u64) {
    let settings = shell.settings();
    let whisper = settings.model == Settings::default().model && !settings.model.is_file();
    let llm = !llm_here() && llm_published().is_some();
    let voices: Vec<Published> = voices_listed()
        .filter(|_| settings.voices)
        .map(|listed| vec![listed.segmentation, listed.embedding])
        .unwrap_or_default()
        .into_iter()
        .filter(|published| !models_folder().join(model::file(published)).is_file())
        .collect();
    let bytes = u64::from(whisper) * published_at(0).bytes
        + llm_published().filter(|_| llm).map_or(0, |published| published.bytes)
        + voices.iter().map(|published| published.bytes).sum::<u64>();
    (whisper, llm, voices, bytes)
}

/// Fetches the default models still to fetch, one after the other on this thread (D221): on the first
/// screen's click, and at a start that finds one a quit cut. Each says how it went where it says it.
fn first_fetch_now(app: &AppHandle) {
    let (whisper, llm, voices, _) = first_models(&app.state::<Shell>());
    if whisper {
        fetch_now(app, 0);
    }
    if llm {
        llm_fetch_now(app);
    }
    for published in voices {
        let to = models_folder().join(model::file(&published));
        if let Err(failed) = store::fetch(&published, voices_store(), &to, &mut |_| {}) {
            tracing::error!(?failed, "shell.voices_model_failed");
        }
    }
}

/// The default models, fetched in the background on the first screen's « Download (x GB) » — the
/// person's agreement, their size said first (D221, App Store Review Guidelines 4.2.3(ii)).
#[tauri::command]
pub(crate) fn first_fetch(app: AppHandle) {
    std::thread::spawn(move || first_fetch_now(&app));
}

/// At a start, a default model a quit cut is taken up where it stopped; one cancelled left nothing (D221).
pub(crate) fn first_resumed(app: &AppHandle) {
    let (whisper, llm, voices, _) = first_models(&app.state::<Shell>());
    let folder = models_folder();
    let begun = (whisper && model::begun(&Settings::default().model))
        || (llm && model::begun(&folder.join(llm::MODEL)))
        || voices.iter().any(|published| model::begun(&folder.join(model::file(published))));
    if begun {
        let app = app.clone();
        std::thread::spawn(move || first_fetch_now(&app));
    }
}
