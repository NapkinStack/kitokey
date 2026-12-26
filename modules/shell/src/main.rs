//! `kitokey` — Kitokey as the user meets it: an icon in the tray, a global shortcut,
//! notifications, and a window opened from the tray's menu — or at once with `--window`, the
//! user's gesture too. It starts the program that records and stops it, then the one that
//! hears; it records and hears nothing itself, and a recording goes on if this process does
//! not.
//!
//! Everything it decides is in the library beside it — `recording`, `sessions`, `settings`,
//! `transcription`, `words` —
//! and tried there. Here is only what needs a desktop.
// On Windows a window program, so that no console opens beside Kitokey (#1666); a debug build keeps
// its console for its developer.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    collections::HashMap,
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Mutex, mpsc::Receiver},
    time::{Duration, Instant},
};

use tauri::{
    AppHandle, Manager, RunEvent, State, WebviewUrl, WebviewWindowBuilder, Wry,
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

use tauri_plugin_notification::NotificationExt;

// A call starting is seen only on Linux, by PipeWire (D30).
use kitokey_shell::cancel::Cancel;

mod app;
use app::*;

#[cfg(target_os = "linux")]
use kitokey_shell::microphone;

use kitokey_shell::{
    autostart, canvas,
    confidential::{self, Left, What},
    context, correction, dates, desktop, engines,
    errors::{self, Watch},
    example, exporting, folders, formats, keys,
    licence::{self, Licence},
    llm, log,
    meeting::{self, Read, Transcript},
    meeting_models, migrate,
    minutes::{self, Minutes},
    model::{self, Published},
    named, names, player,
    providers::{self, OnlineOffered},
    recording::{self, Recording, Said, Source},
    registry, search, sending, services_kept,
    sessions::{self, Listed},
    settings::{self, After, Appearance, Engine, KeepAudio, Log, Settings},
    sound_check,
    speakers::{self, Speakers},
    speech,
    speeds::{self, Step},
    spoken, store,
    summarising::{self, Summarising},
    telling,
    transcription::{self, Hearer, Made, Transcription},
    trial, versions, voices,
    words::{self, Failure, Language, Notice, Refusal, Told, Trouble},
};

const TRAY: &str = "kitokey";

/// Why a meeting's minutes were not written, their cause when named, and the model when it was the meeting's own.
type MinutesFailed = (String, Option<summarising::Cause>, Option<String>);

/// What the shell holds while it runs.
struct Shell {
    /// What the user chose: read at start, changed from the window.
    settings: Mutex<Settings>,
    /// The settings file was read once at least: what is held is the user's, not the defaults (#770).
    settings_read: Mutex<bool>,
    /// Held while a change is read onto the file and written: two saves never interleave, the
    /// later undoing the earlier.
    saving: Mutex<()>,
    /// Why the system's keyring could not be opened, when it could not.
    keyring: Mutex<Option<String>>,
    /// The search asked last (D127): a search sees it moved, and stops, once a newer one is asked.
    searches: search::Searches,
    /// What the searches read, kept folded between them, each file read again once it changed (D127 b).
    corpus: search::Corpus,
    /// The system's language, read at start: the interface's unless the user chose one (D64), and
    /// the one SpeechAnalyzer hears in when a meeting names none — never the interface's.
    system: Language,
    /// The recording in progress, when there is one.
    recording: Mutex<Option<Recording>>,
    /// The folder it records into, once it has said so.
    recorded: Mutex<Option<PathBuf>>,
    /// The context typed in the bar before the start, kept for the next recording until the user
    /// clears it, in `next_file` too (D91): taken by the meeting begun, whichever gesture starts it.
    next_context: Mutex<String>,
    /// The menu's entry that starts and stops, relabelled as the recording goes.
    toggle: MenuItem<Wry>,
    /// The user asked to quit while a recording ran: it is stopped first, then Kitokey leaves.
    leaving: Mutex<bool>,
    /// When the recording was last started or told to stop: a second press in the same
    /// half-second is the same gesture, not a second one.
    pressed: Mutex<Option<Instant>>,
    /// The recording was told to stop and has not ended yet.
    stopping: Mutex<bool>,
    /// The menu's entry that makes the transcript of the last recording.
    transcribe: MenuItem<Wry>,
    /// The transcript being made, when there is one: one at a time.
    transcription: Mutex<Option<Transcription>>,
    /// The keys the desktop granted the shortcut, as it says them; none while it has not.
    shortcut: Mutex<Option<String>>,
    /// The menu's entry that has the minutes of the last recording written.
    minutes: MenuItem<Wry>,
    /// The menu's entries that open the window and quit: their words follow the language (D64).
    open: MenuItem<Wry>,
    quit: MenuItem<Wry>,
    /// A transcript made again: where it goes back, and where it was set aside — taken by the
    /// run's end, or by Kitokey quitting, whichever comes first.
    redoing: Mutex<Option<(PathBuf, PathBuf)>>,
    /// The meeting whose transcript is being made, when one is: it cannot be freed meanwhile.
    hearing: Mutex<Option<PathBuf>>,
    /// The recording's meter, for the small window: when it started, and each source's level now.
    meter: Mutex<(Option<Instant>, [f32; 2])>,
    /// Whether each side of the recording was heard (D49).
    checks: Mutex<recording::Checks>,
    /// The microphone named is not there, as the recording last said (D74).
    microphone_gone: Mutex<bool>,
    /// What the recording running is recorded from, for the small window (D33).
    devices: Mutex<recording::Devices>,
    /// The list's small reliefs, by transcript, kept until it changes.
    shapes: Mutex<Shapes>,
    /// The minutes being written, when they are: one at a time, taken from the gesture on.
    minuting: Mutex<Option<Summarising>>,
    /// Minutes made again (*Refaire…*) with a model, waiting for the user's agreement to send,
    /// by meeting: the model chosen, and who the settings named then — changed since, it is
    /// dropped: the page the user agrees on shows the settings as they are.
    asked_again: Mutex<HashMap<PathBuf, AskedAgain>>,
    /// The meeting whose minutes are being written: busy, never freed meanwhile (D19).
    writing_minutes: Mutex<Option<PathBuf>>,
    /// What writes them, and since when: said on the meeting's page (D25).
    minutes_by: Mutex<Option<(String, String, Instant)>>,
    /// Meetings whose minutes wait for the user's agreement to send them, and to which host: set
    /// aside, said on their page, in the order they were set aside; the line never waits behind
    /// them (D25).
    awaiting: Mutex<Vec<(PathBuf, String)>>,
    /// Minutes asked while others were written: made in turn, never dropped (D25).
    minutes_waiting: Mutex<VecDeque<Queued>>,
    /// Why the last minutes of a meeting were not written, until they are (D25).
    /// With their cause, when kitokey-summary named one this version knows: one entry, so
    /// that a later failure never shows an earlier one's cause (D29); and the model, when it was the
    /// meeting's own (D91): its gesture is then in *Refaire…*, not in Settings.
    minutes_failed: Mutex<HashMap<PathBuf, MinutesFailed>>,
    /// The meetings whose summary could not be written to the export folder, and why (D109).
    not_exported: Mutex<HashMap<PathBuf, String>>,
    /// The loopback server the opened meeting is played from, started with the first (D26).
    served: Mutex<Option<player::Served>>,
    /// How many times each meeting's minutes were written since the start: a page drawn with
    /// fewer is drawn again, however quickly they were made (D25).
    minutes_made: Mutex<HashMap<PathBuf, u64>>,
    /// The model each meeting's last minutes were asked with, when one was named (a Refaire…):
    /// tried again, with that one (D25).
    minutes_tried: Mutex<HashMap<PathBuf, Option<(String, String)>>>,
    /// The format a *Refaire…* chose for its meeting (D130), its structure: that making alone;
    /// none, Settings' default.
    format_chosen: Mutex<HashMap<PathBuf, String>>,
    /// The sessions whose transcripts wait for the one being made, or for the model — in
    /// the order they were asked, each once; made again as a *Refaire…* asked (D25, D59).
    waiting: Mutex<VecDeque<(PathBuf, Option<Again>, Cancel)>>,
    /// The examples tried (D126): their minutes follow their transcript, whatever Settings say.
    examples: Mutex<std::collections::HashSet<PathBuf>>,
    /// The model making the transcript, and since when: said on the meeting's page (D25).
    hearing_by: Mutex<Option<(String, Instant)>>,
    /// Why a meeting's last transcript was not made, until one is begun (D25).
    transcripts_failed: Mutex<HashMap<PathBuf, String>>,
    /// How many transcripts each meeting got since the start: its page drawn with fewer is drawn
    /// again (D25).
    transcripts_made: Mutex<HashMap<PathBuf, u64>>,
    /// The same for the transcript: made again as a Refaire… asked, tried again so.
    transcripts_tried: Mutex<HashMap<PathBuf, Option<Again>>>,
    /// The tray's menu, and its entry that fetches the default model — in it only while the
    /// model is needed and not there.
    menu: Menu<Wry>,
    download: MenuItem<Wry>,
    /// The menu's « Afficher la barre d’enregistrement », in it only while the bar is hidden (D90).
    show_bar: MenuItem<Wry>,
    /// The host the transcript being made is sent to, when a service hears it (D60).
    hearing_host: Mutex<Option<String>>,
    /// The host the minutes being written are sent to, when it is not this computer (D60).
    minutes_host: Mutex<Option<String>>,
    /// Makings ended because their meeting was said confidential — its transcript, its minutes —:
    /// made again here, their end is no failure to tell (D60).
    heard_here: Mutex<std::collections::HashSet<PathBuf>>,
    written_here: Mutex<std::collections::HashSet<PathBuf>>,
    /// The token of the transcript being made, set and taken under `transcription`'s lock, and
    /// of the minutes being written, under `writing_minutes`' (« Annuler », D92).
    transcript_token: Mutex<Option<Cancel>>,
    minutes_token: Mutex<Option<Cancel>>,
    /// The making taken from each line and not yet begun, with its token: « Annuler » meanwhile
    /// cancels it, and its start then begins nothing (D92).
    promoted_transcript: Mutex<Option<(PathBuf, Cancel)>>,
    promoted_minutes: Mutex<Option<(PathBuf, Cancel)>>,
    /// What was last cancelled of a meeting — its transcript or its minutes —, said on its page
    /// until a making of it starts again.
    stopped: Mutex<HashMap<PathBuf, &'static str>>,
    /// The meeting last stopped, said by the bar at rest with its stage until its page is opened or
    /// another recording starts (D92); and whether its last step has ended, written or failed.
    last: Mutex<Option<(PathBuf, bool)>>,
    /// Whether the transcript being made is followed by its summary: the page's one bar has two parts (D92).
    hearing_then: Mutex<bool>,
    /// Meetings whose transcript is written and whose summary follows, not yet in line: between the two
    /// steps, the page's bar says the summary's (D92).
    between: Mutex<std::collections::HashSet<PathBuf>>,
    /// How fast this machine made each step, by model, as last measured: what the page's bar says is
    /// left (D92). Kept beside the settings.
    speeds: speeds::Kept,
    /// What had left before a meeting was said confidential, and to which host: said on its page
    /// while it stays so, until Kitokey quits (D60).
    left: Mutex<HashMap<PathBuf, Vec<Left>>>,
    /// The meetings whose minutes wait for a model of Kitokey's own engine, and its file: a meeting's own choice may
    /// be another than the settings' (D60, D219, D224).
    llm_waiting: Mutex<HashMap<PathBuf, String>>,
    /// The model is coming.
    fetching: Mutex<bool>,
    /// The model being fetched, by its file, and how far: the bytes held, of how many (D37).
    fetched: Mutex<Option<(String, u64, u64)>>,
    /// Why `kitokey-llm`'s last fetch failed, as its notice says it: shown where it is offered, with
    /// a retry, until the next fetch begins (D143).
    llm_failed: Mutex<Option<app::models::LlmFailed>>,
    /// Why the voices' files' last fetch failed and what to do, shown where they are offered, until asked again (#1795).
    voices_failed: Mutex<Option<String>>,
    /// A recording was refused, the trial over: the window says why until one starts (D83).
    refused: Mutex<bool>,
    /// A licence that could not be read was said in the log: once (D83).
    licence_unread: Mutex<bool>,
    /// « Vérifier le son » (D88): capture listening while the panel shows (`sound_check::Slot`).
    sound_check: Mutex<sound_check::Slot>,
    /// The applications that hold a microphone now, as the graph says (D30): a call — no test sound then.
    holders: Mutex<std::collections::BTreeSet<u64>>,
    /// `kitokey-llm`, started when a summary needs it, stopped once idle and when Kitokey ends (D143).
    llm: llm::Engine,
    /// The voices steps running, one at most a meeting (ADR-0023, D200): never waited for.
    voices: telling::Steps,
    /// The meetings whose voices step is on its way — its run not started yet —: said « next » on
    /// the page, never « done » (D232, #1770 F1).
    voices_coming: Mutex<std::collections::HashSet<PathBuf>>,
    /// The meetings a gesture asked the voices of before their files were here: told once they came, even when told on
    /// another transcript (D263).
    voices_awaited: Mutex<std::collections::HashSet<PathBuf>>,
    /// Who tells a meeting's voices in place of Settings' choice, as its page said: this computer, or a service kept for a
    /// meeting (D239, D254); its alone, until Kitokey quits.
    voices_own: Mutex<HashMap<PathBuf, telling::Own>>,
    /// The searches for the names of a meeting's voices (D255).
    names: names::Searches,
}

impl Shell {
    /// What the user chose, as it stands now.
    fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    /// The language Kitokey speaks now: the one the user chose, or the system's (D64).
    fn language(&self) -> Language {
        self.settings.lock().unwrap().language.unwrap_or(self.system)
    }

    /// Reads the settings file again — the user may have changed it by hand — and holds what it
    /// says; a file that cannot be read is said, by its name and not its path, and what was held
    /// stays.
    fn reread(&self) -> Result<Settings, settings::Unread> {
        let read = settings::file().map_or_else(
            || Ok(Settings::default()),
            |file| {
                settings::read(&file).map_err(|why| settings::Unread {
                    detail: settings::unnamed(&why.detail, &file),
                    ..why
                })
            },
        );
        if let Ok(settings) = &read {
            *self.settings.lock().unwrap() = settings.clone();
            *self.settings_read.lock().unwrap() = true;
        }
        read
    }

    /// The licence, read anew, the Store given Kitokey's window (`owner`, asked before any lock is
    /// held: the toolkit answers it from the window's thread): one that could not be read is said
    /// in the log once, and records (D83).
    fn licence(&self, owner: licence::Owner) -> Result<Licence, String> {
        let read = licence::read(owner);
        if let Err(error) = &read
            && !std::mem::replace(&mut *self.licence_unread.lock().unwrap(), true)
        {
            tracing::warn!(detail = %error, "shell.licence_unread");
        }
        read
    }

    /// Whether a recording starting now is refused, the trial over — judged at each start, never
    /// during a recording (D83) —, kept for the window to say.
    fn refuses(&self, licence: &Result<Licence, String>, sessions: &Path) -> bool {
        let refused = licence::refused(licence, sessions, seconds_now());
        *self.refused.lock().unwrap() = refused;
        refused
    }

    /// Whether a recording runs as the header says it: one told to stop is over for the user (D68).
    fn recording_on(&self) -> bool {
        self.recording.lock().unwrap().is_some() && !*self.stopping.lock().unwrap()
    }

    /// What a command that failed tells the page, the raw text going to the log too: a detail holds
    /// nothing of a meeting, no key and no path (`tests/log.rs`).
    fn told(&self, failure: Failure, detail: impl std::fmt::Display) -> Told {
        let detail = log::command_failed(&failure, &detail.to_string(), settings::file().as_deref());
        self.said(failure, &detail)
    }

    /// The same, when its own line has already logged the failure.
    fn said(&self, failure: Failure, detail: &str) -> Told {
        words::told(failure, detail, self.language(), self.settings().developer)
    }

    /// The settings read again for a command.
    fn read_or_told(&self) -> Result<Settings, Told> {
        self.reread().map_err(|why| self.told(Failure::SettingsUnread(why.refused), why))
    }

    /// The settings written for a command.
    fn write_or_told(&self, settings: &Settings) -> Result<(), Told> {
        let file = settings::file().ok_or_else(|| self.told(Failure::SettingsUnwritten, "this system names no folder for settings"))?;
        settings::write(&file, settings).map_err(|error| self.told(Failure::SettingsUnwritten, error))?;
        replaced(&self.settings(), settings);
        Ok(())
    }
}

/// How a transcript is made again: with the Whisper model a *Refaire…* picked, this time only;
/// or by whoever the settings name to hear, its minutes after it — *Refaire la transcription et le
/// compte rendu*, the context's button (D59, D113).
#[derive(Clone, PartialEq)]
enum Again {
    Model(PathBuf),
    Settings,
    /// By whoever the meeting's own models name, else Settings — the transcript alone: *Refaire…*
    /// once « Avancé » chose (D91).
    Own,
}

/// Where the tray is in the life of a recording.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    Idle,
    Recording,
    Stopping,
}

fn main() {
    // Asked by a package or a person, answered before anything is logged or read.
    if std::env::args_os().skip(1).eq(["--version"]) {
        println!("kitokey {}", kitokey_shell::VERSION);
        return;
    }
    // The logs' level the user chose in the developer mode, unless the environment names one:
    // set before anything runs beside it, so that the shell and every program it starts read it.
    if std::env::var_os("KITOKEY_LOG").is_none()
        && let Some(level) = settings::file()
            .and_then(|file| settings::log_level(&file))
            .filter(|level| *level != Log::Info)
    {
        // SAFETY: the program's first step, before any thread of it exists.
        unsafe { std::env::set_var("KITOKEY_LOG", level.as_str()) };
    }
    // What the shell does is logged — never what was said — in the user's state folder (ADR-0007).
    let _run = log::start("shell");
    tracing::info!("shell.started");
    #[cfg(target_os = "linux")]
    errors::fault::nothing_kept();
    // From here on, an error of Kitokey's own is seen, before its window too (D261).
    if let Some(folder) = errors::reports::folder() {
        errors::running::watch(&folder);
    }
    // What the bar kept for the next recording before D125, never read again: removed, said once.
    if let Some(folder) = settings::file().as_deref().and_then(Path::parent) {
        for name in settings::leftovers_removed(folder) {
            tracing::info!(file = name, "shell.leftover_removed");
        }
    }
    let app = tauri::Builder::default()
        // One Kitokey per session: a second start hands its arguments over and leaves — from
        // the applications' menu (`--window`) its window opens; started again with the session,
        // nothing does (D35, #386). The plugin comes first, as its documentation asks.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            if args.iter().skip(1).any(|arg| arg == "--window") {
                open_window(app);
            }
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        // « Vérifier le son »'s window destroyed with the panel open: its listening goes with it, within
        // the second capture promises (D88) — stopped off the window's thread. A window hidden closes
        // the panel itself (`visibilitychange`, `ui/window.js`).
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Destroyed = event
                && let Some(shell) = window.app_handle().try_state::<Shell>()
                && let Some(gone) = shell.sound_check.lock().unwrap().of_window(window.label())
            {
                std::thread::spawn(move || {
                    gone.stop();
                    tracing::info!("shell.sound_check_closed");
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            app::listing::listed,
            app::minutes::voices_given,
            app::minutes::voices_again,
            app::minutes::voices_on_this_computer,
            app::listing::searched,
            app::listing::search_warmed,
            app::sending::destination_added,
            app::sending::destination_forgotten,
            app::recording::microphones_listed,
            app::recording::microphone_chosen,
            app::recording::sound_check_open,
            app::recording::sound_check_now,
            app::recording::sound_check_mark,
            app::recording::sound_check_close,
            app::models::model_fetch,
            app::models::first_fetch,
            app::models::voices_fetch,
            app::models::voices_cancel,
            app::models::model_offered_fetch,
            app::models::model_cancel,
            app::models::models_resume,
            app::models::model_delete,
            app::settings::registry_refresh,
            app::models::speech_shown,
            app::services::transcription_saved,
            app::services::meeting_service_kept,
            app::services::meeting_service_forgotten,
            app::services::transcription_tested,
            app::services::transcription_models,
            app::services::transcription_model_gone,
            app::models::speech_installed,
            app::models::llm_fetch,
            app::listing::header,
            app::listing::meeting_seen,
            app::minutes::makings,
            app::recording::record,
            app::listing::buy,
            app::recording::recording_now,
            app::windows::small_window,
            app::windows::bar_fit,
            app::windows::bar_drag,
            app::windows::bar_hide,
            app::windows::full_window,
            app::minutes::minutes_asked,
            app::minutes::minutes_again,
            app::minutes::busy_meetings,
            app::minutes::freed,
            app::minutes::minutes_redo,
            app::minutes::formats_offered,
            app::minutes::format_changed,
            app::minutes::making_cancelled,
            app::meetings::context_shown,
            app::meetings::context_saved,
            app::meetings::context_redo,
            app::meetings::next_context,
            app::meetings::next_context_kept,
            app::meetings::language_set,
            app::meetings::speakers_named,
            app::meetings::meeting_models_shown,
            app::meetings::meeting_models_chosen,
            app::meetings::models_offered,
            app::transcripts::transcript_redo_own,
            app::writing::previous_back,
            app::writing::previous_forgotten,
            app::meetings::title_saved,
            app::meetings::title_suggested,
            app::meetings::confidential_set,
            app::sending::sending_of,
            app::sending::summary_sent,
            app::transcripts::transcript_redo,
            app::transcripts::transcript_corrected,
            app::meetings::line_named,
            app::meetings::voice_named,
            app::names::names_again,
            app::names::name_set_aside,
            app::names::name_given,
            app::names::name_taken_back,
            app::transcripts::transcript_asked,
            app::transcripts::example_tried,
            app::transcripts::transcript_again,
            app::meetings::opened,
            app::files::open_folder,
            app::files::dates_resolved,
            app::files::date_google,
            app::files::about_open,
            app::files::dates_file_chosen,
            app::files::dates_ics,
            app::files::export_file_chosen,
            app::files::meeting_export,
            app::files::open_logs,
            app::files::diagnostic,
            app::meetings::peaks_of,
            app::settings::settings_shown,
            app::settings::settings_saved,
            app::windows::text_scale,
            app::settings::minutes_shown,
            app::settings::minutes_saved,
            app::services::minutes_models,
            app::voices_service::voices_models,
            app::voices_service::voices_tried,
            app::voices_service::voices_saved,
            app::services::services_offered,
            app::services::minutes_tested,
            app::settings::agreement_shown,
            app::settings::agreed,
            app::settings::local_instead,
            app::settings::choose_folder,
            app::settings::shortcut_settings,
            app::files::page_failed
        ])
        .setup(|app| {
            // Where the bar was left, on Windows and macOS (D231): its place alone — its size is the
            // bar's, its being shown the user's —, opened again only on a screen present; GNOME chooses.
            #[cfg(not(target_os = "linux"))]
            {
                use tauri_plugin_window_state::StateFlags;
                let kept = tauri_plugin_window_state::Builder::new()
                    .with_state_flags(StateFlags::POSITION)
                    .with_filter(|label| label == "small")
                    .build();
                if let Err(error) = app.handle().plugin(kept) {
                    tracing::warn!(detail = %error, "shell.bar_place_unkept");
                }
            }
            let system = Language::system();
            // Wholeheard became Kitokey (D86), Summit Wholeheard (D28): what the user held under an earlier name, carried over
            // once, before anything is read; a failure leaves everything where it was, and says so.
            let carried = migrate::Places::here().map(|places| migrate::carry_over(&places));
            match &carried {
                Some(Ok(carried)) if carried.settings || carried.data => tell(app.handle(), &words::carried_over(system)),
                Some(Err(error)) => {
                    eprintln!("kitokey: the earlier name's folders could not all be carried over: {error}");
                    tracing::error!(detail = %error, "shell.carry_failed");
                    tell(app.handle(), &words::carry_failed(system));
                }
                _ => {}
            }
            // The list of models kept, before the settings are read: they name the model written with (D241).
            registry::begin(&kept_list(), registry::PUBLIC_KEY);
            // Wholeheard's entry, when there is one, is Kitokey's from now on (D86), on or off as it
            // was; then started with the user's session, written once by itself (D32). A settings
            // file that cannot be read writes nothing, and is said below.
            if let (Some(entry), Some(file)) = (autostart::file(), settings::file()) {
                let start = autostart::at_start(&entry, &file);
                if let Err(error) = &start.carried {
                    tracing::warn!(kind = ?error.kind(), "shell.autostart_not_carried");
                }
                match start.written {
                    Ok(true) => tracing::info!("shell.autostart_written"),
                    Ok(false) => {}
                    Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {}
                    Err(error) => tracing::warn!(kind = ?error.kind(), "shell.autostart_refused"),
                }
            }
            // On Windows, the package's startup task as Windows holds it at this start (D84), for the
            // trial to record, and on macOS the login item (#642); none outside a package or a bundle.
            if autostart::file().is_none() {
                match autostart::task() {
                    Ok(Some(task)) => tracing::info!(state = ?task, "shell.startup_task"),
                    Ok(None) => {}
                    Err(detail) => tracing::warn!(%detail, "shell.startup_task_unread"),
                }
            }
            // The folders chosen, opened again to the Mac's sandboxed app (#1758), before anything is read there.
            if let Some(file) = settings::file() {
                for name in [folders::SESSIONS, folders::EXPORT] {
                    if let Err(detail) = folders::open(&file.with_file_name(name)) {
                        tracing::warn!(name, %detail, "shell.folder_not_opened");
                    }
                }
            }
            let read = settings::file().map_or_else(|| Ok(Settings::default()), |file| settings::read(&file));
            // The first run (D58): never set up, nothing recorded — the assistant, once.
            let welcome = read.as_ref().is_ok_and(settings::welcome_due);
            // Spoken from its first word in the language the user chose, else the system's (D64).
            let language = read.as_ref().ok().and_then(|settings| settings.language).unwrap_or(system);
            let labels = words::menu(language);
            let toggle = MenuItem::with_id(app, "toggle", labels.start, true, None::<&str>)?;
            let again = MenuItem::with_id(app, "transcribe", labels.transcribe, true, None::<&str>)?;
            let minutes = MenuItem::with_id(app, "minutes", labels.minutes, true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", labels.quit, true, None::<&str>)?;
            let open = MenuItem::with_id(app, "open", labels.open, true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &toggle, &again, &minutes, &quit])?;
            let download = MenuItem::with_id(app, "download", "", true, None::<&str>)?;
            let show_bar = MenuItem::with_id(app, "show_bar", labels.show_bar, true, None::<&str>)?;
            TrayIconBuilder::with_id(TRAY)
                .icon(Image::from_bytes(include_bytes!("../icons/tray.png"))?)
                .tooltip("Kitokey")
                .menu(&menu.clone())
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => open_window(app),
                    "show_bar" => show_small(app),
                    "toggle" => {
                        toggle_recording(app);
                    }
                    "transcribe" => {
                        let shell = app.state::<Shell>();
                        // The latest session is the one being recorded: its transcript follows its stop.
                        if shell.recording.lock().unwrap().is_some() {
                            return;
                        }
                        match transcription::latest(&shell.settings().sessions) {
                            Some(last) => transcribe(app, last, Cancel::default()),
                            None => tell(app, &words::trouble(&Trouble::NoSession, shell.language())),
                        }
                    }
                    "minutes" => {
                        let shell = app.state::<Shell>();
                        // The latest session is the one being recorded: it has no transcript yet.
                        if shell.recording.lock().unwrap().is_some() {
                            return;
                        }
                        match transcription::latest(&shell.settings().sessions) {
                            Some(last) => make_minutes(app, last),
                            None => tell(app, &words::trouble(&Trouble::NoSession, shell.language())),
                        }
                    }
                    "download" => fetch(app, 0),
                    "quit" => leave(app),
                    _ => {}
                })
                .build(app)?;
            app.manage(Shell {
                settings: Mutex::new(read.clone().unwrap_or_default()),
                settings_read: Mutex::new(read.is_ok()),
                saving: Mutex::new(()),
                llm: llm::Engine::new(llm_launch()),
                voices: telling::Steps::new(program(telling::PROGRAM, "KITOKEY_VOICES")),
                voices_coming: Mutex::default(),
                voices_awaited: Mutex::default(),
                voices_own: Mutex::default(),
                names: names::Searches::default(),
                keyring: Mutex::new(None),
                searches: search::Searches::default(),
                corpus: search::Corpus::default(),
                system,
                recording: Mutex::new(None),
                recorded: Mutex::new(None),
                next_context: Mutex::new(next_file().map(|file| context::read_next(&file)).unwrap_or_default()),
                toggle,
                leaving: Mutex::new(false),
                pressed: Mutex::new(None),
                stopping: Mutex::new(false),
                transcribe: again,
                transcription: Mutex::new(None),
                shortcut: Mutex::new(None),
                minutes: minutes.clone(),
                open: open.clone(),
                quit: quit.clone(),
                minuting: Mutex::new(None),
                shapes: Mutex::new(HashMap::new()),
                meter: Mutex::new((None, [0.0, 0.0])),
                checks: Mutex::default(),
                microphone_gone: Mutex::default(),
                devices: Mutex::new(recording::Devices::default()),
                redoing: Mutex::new(None),
                hearing: Mutex::new(None),
                writing_minutes: Mutex::new(None),
                minutes_by: Mutex::new(None),
                minutes_waiting: Mutex::new(VecDeque::new()),
                awaiting: Mutex::new(Vec::new()),
                minutes_failed: Mutex::new(HashMap::new()),
                not_exported: Mutex::new(HashMap::new()),
                served: Mutex::new(None),
                minutes_made: Mutex::new(HashMap::new()),
                minutes_tried: Mutex::new(HashMap::new()),
                format_chosen: Mutex::new(HashMap::new()),
                asked_again: Mutex::new(HashMap::new()),
                waiting: Mutex::new(VecDeque::new()),
                examples: Mutex::default(),
                hearing_by: Mutex::new(None),
                transcripts_failed: Mutex::new(HashMap::new()),
                transcripts_made: Mutex::new(HashMap::new()),
                transcripts_tried: Mutex::new(HashMap::new()),
                menu,
                download,
                show_bar,
                hearing_host: Mutex::new(None),
                minutes_host: Mutex::new(None),
                heard_here: Mutex::default(),
                written_here: Mutex::default(),
                transcript_token: Mutex::default(),
                minutes_token: Mutex::default(),
                promoted_transcript: Mutex::default(),
                promoted_minutes: Mutex::default(),
                stopped: Mutex::default(),
                last: Mutex::default(),
                hearing_then: Mutex::default(),
                between: Mutex::default(),
                speeds: speeds::Kept::of(speeds_file().as_deref()),
                left: Mutex::default(),
                llm_waiting: Mutex::default(),
                fetching: Mutex::new(false),
                fetched: Mutex::new(None),
                llm_failed: Mutex::new(None),
                voices_failed: Mutex::new(None),
                refused: Mutex::new(false),
                licence_unread: Mutex::new(false),
                sound_check: Mutex::default(),
                holders: Mutex::default(),
            });
            // The trial's first day, kept at the first start on a trial licence (PDR-0005).
            let shell = app.state::<Shell>();
            let licence = shell.licence(owner(app.handle()));
            let sessions = shell.settings().sessions;
            if licence == Ok(Licence::Trial)
                && let Err(error) = trial::begin(&sessions, seconds_now())
            {
                tracing::warn!(kind = ?error.kind(), "shell.trial_not_begun");
            }
            // What the licence read at the start is, and whether a recording would be refused: what
            // the Store answered, said once, for whoever reads after it (D83).
            let answer = licence
                .as_ref()
                .map_or_else(|_| "unread".to_string(), |licence| format!("{licence:?}"));
            let refused = licence::refused(&licence, &sessions, seconds_now());
            tracing::info!(licence = %answer, refused, "shell.licence_read");
            if let Err(why) = read {
                // The sentence of `settings.rs` to the log, by the file's name; the user is told which
                // setting and what to do (#783).
                let detail = settings::file().map_or_else(|| why.detail.clone(), |file| settings::unnamed(&why.detail, &file));
                tracing::warn!(%detail, "shell.settings_unread");
                tell(app.handle(), &words::trouble(&Trouble::Settings(why.refused), language));
            }
            // A recording a Kitokey ended before this one left running: shown, and stopped from here (#773).
            found(app.handle());
            shortcut(app.handle());
            offers(app.handle());
            ends_on_sigterm(app.handle());
            first_resumed(app.handle());
            voices_caught_up(app.handle());
            names_taken_up(app.handle());
            // The audio kept longer than the settings say goes to the trash, now and every hour.
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let mut refused = None;
                loop {
                    expire(&handle, &mut refused);
                    std::thread::sleep(Duration::from_secs(3600));
                }
            });
            // The keyring a provider's key is kept in: refused, a key cannot be kept, and the
            // settings page says so when one is given.
            let keyring = keys::open_system_keyring().err();
            *app.state::<Shell>().keyring.lock().unwrap() = keyring;
            if welcome {
                show_welcome(app.handle());
            } else if std::env::args().skip(1).any(|arg| arg == "--window") {
                open_window(app.handle());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Kitokey could not start");
    // No window is no reason to leave: Kitokey lives in the tray until the user quits it.
    app.run(|app, event| {
        match event {
            RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            // No engine left behind (D143), and Kitokey never held by one still starting: bounded, the
            // engine's start, as long as its model takes to load, would keep Kitokey alive after its window and its SIGTERM (#1493).
            RunEvent::Exit => {
                errors::running::leaves();
                let shell = app.state::<Shell>();
                shell.voices.end();
                shell.names.end();
                shell.llm.stop_within(Duration::from_millis(500));
            }
            _ => {}
        }
    });
}

/// SIGTERM — the session ending, the system shutting down — ends Kitokey as « Annuler » ends a making
/// (D92): what is being made stopped, its program's group with it, then Kitokey leaves, within two
/// seconds, its single-instance name released (#961). Unhandled, SIGTERM ended Kitokey alone, and a
/// making's group, its own (`process_group`), lived on, orphaned. A recording is left as it is: its
/// program is the session's, never stopped because the shell was.
#[cfg(unix)]
fn ends_on_sigterm(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        use tokio::signal::unix::{SignalKind, signal};
        let mut terminated = match signal(SignalKind::terminate()) {
            Ok(terminated) => terminated,
            Err(error) => {
                tracing::warn!(detail = %error, "shell.sigterm_unheard");
                return;
            }
        };
        terminated.recv().await;
        errors::running::leaves();
        let shell = app.state::<Shell>();
        // The engine first: at a logout the display goes with the bus that sent SIGTERM, and GDK then
        // ends the process at once, RunEvent::Exit never reached (D143, the release run of 2026-12-07).
        // The search for names before it: one that saw its engine die would say it failed (D255).
        shell.names.end();
        shell.llm.stop_within(Duration::from_millis(500));
        shell.voices.end();
        tracing::info!("shell.terminated");
        let tokens: Vec<Cancel> = [&shell.transcript_token, &shell.minutes_token]
            .into_iter()
            .filter_map(|slot| slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone())
            .chain(
                [&shell.promoted_transcript, &shell.promoted_minutes]
                    .into_iter()
                    .filter_map(|slot| {
                        slot.lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .as_ref()
                            .map(|(_, token)| token.clone())
                    }),
            )
            .collect();
        // The groups being made, read before they are cancelled. A token stops its program on a thread
        // of its own — TERM, a second's grace, KILL — and returns at once: Kitokey waits for those groups
        // to be empty, within 1.8 s, or what was deaf to TERM outlives it (s961g2).
        let groups: Vec<i32> = [
            shell
                .transcription
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .as_ref()
                .and_then(Transcription::group),
            shell
                .minuting
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .as_ref()
                .and_then(Summarising::group),
        ]
        .into_iter()
        .flatten()
        .collect();
        tokens.iter().for_each(Cancel::cancel);
        let until = Instant::now() + Duration::from_millis(1800);
        // SAFETY: signal 0 sends nothing: it asks whether a group still holds a process.
        while Instant::now() < until && groups.iter().any(|&group| unsafe { libc::kill(-group, 0) } == 0) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        app.exit(0);
    });
}

#[cfg(not(unix))]
fn ends_on_sigterm(_: &AppHandle) {}

type MadeAt = Option<chrono::DateTime<chrono::FixedOffset>>;

/// When each version of a meeting's transcript and summary was made (D113, D189, #1070): the one shown first,
/// then each kept (`versions`) — none where the file is absent or says no time.
struct Versions {
    transcripts: Vec<(PathBuf, MadeAt)>,
    minutes: Vec<(PathBuf, MadeAt)>,
}

impl Versions {
    /// Whether the summary made at `summary` was made on the transcript made at `transcript`, among all of them.
    fn on(&self, summary: MadeAt, transcript: MadeAt) -> bool {
        let (Some(summary), Some(transcript)) = (summary, transcript) else {
            return false;
        };
        let next = self
            .transcripts
            .iter()
            .filter_map(|(_, made)| *made)
            .filter(|made| *made > transcript)
            .min();
        made_on(summary, transcript, next)
    }

    /// A transcript and the summary made from it are one version (#1070, the coordinator's decision,
    /// 2026-11-21): the kept summary made on the kept transcript at `kept`, the newest, that comes back with it
    /// when the one shown was made on the transcript shown.
    fn paired(&self, kept: &Path) -> Option<PathBuf> {
        let made = self.transcripts.iter().find(|(file, _)| file == kept)?.1;
        let shown = self.transcripts.first()?.1;
        self.on(self.minutes.first()?.1, shown).then_some(())?;
        self.summary_of(made)
    }

    /// The kept summary made on the transcript made at `transcript`, the newest.
    fn summary_of(&self, transcript: MadeAt) -> Option<PathBuf> {
        self.minutes
            .iter()
            .skip(1)
            .filter(|(_, made)| self.on(*made, transcript))
            .max_by_key(|(_, made)| *made)
            .map(|(file, _)| file.clone())
    }

    /// The summary shown was made on a transcript kept, not on the one shown.
    fn minutes_on_other(&self) -> bool {
        let (Some((_, shown)), Some((_, minutes))) = (self.transcripts.first(), self.minutes.first()) else {
            return false;
        };
        !self.on(*minutes, *shown) && self.transcripts.iter().skip(1).any(|(_, kept)| self.on(*minutes, *kept))
    }
}

/// Minutes asked while others were being written, as they were asked.
struct Queued {
    folder: PathBuf,
    agreed: Option<String>,
    chosen: Option<(String, String)>,
    /// Its own token, from the line to its end (D92).
    cancel: Cancel,
}

/// Minutes made again with a model, asked before the user agreed to send them.
struct AskedAgain {
    choice: (String, String),
    named: Option<(String, String)>,
}

/// Seconds since 1970, by the system's clock.
fn seconds_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64)
}

#[cfg(test)]
mod tests {
    use super::{Versions, system_dark};
    use std::path::PathBuf;

    #[test]
    fn a_kept_transcript_comes_back_with_the_summary_made_on_it_among_three() {
        let at = |hour: u32| Some(chrono::DateTime::parse_from_rfc3339(&format!("2026-12-14T{hour:02}:00:00+01:00")).unwrap());
        let file = |name: &str| PathBuf::from(name);
        // Three transcripts made at 9, 11 and 13 h, the one shown the newest; a summary made after each.
        let all = Versions {
            transcripts: vec![(file("t13"), at(13)), (file("t9"), at(9)), (file("t11"), at(11))],
            minutes: vec![(file("m14"), at(14)), (file("m12"), at(12)), (file("m10"), at(10))],
        };
        assert_eq!(all.paired(&file("t9")), Some(file("m10")));
        assert_eq!(all.paired(&file("t11")), Some(file("m12")));
        assert!(!all.minutes_on_other());
        // The summary shown made on the transcript of 11 h: none comes back with a kept one, and the page says so.
        let other = Versions {
            minutes: vec![(file("m12"), at(12)), (file("m10"), at(10))],
            ..all
        };
        assert_eq!(other.paired(&file("t9")), None);
        assert!(other.minutes_on_other());
        // A kept transcript no summary was made on comes back alone.
        let alone = Versions {
            transcripts: vec![(file("t13"), at(13)), (file("t11"), at(11))],
            minutes: vec![(file("m14"), at(14))],
        };
        assert_eq!(alone.paired(&file("t11")), None);
    }

    /// Those the window itself starts and waits for (D261): not there, then stopped by a panic.
    #[cfg(unix)]
    #[test]
    fn a_program_the_window_starts_is_reported_when_it_is_missing_and_when_it_panics() {
        use kitokey_shell::errors::reports::{keep_in, kept};
        let folder = tempfile::tempdir().unwrap();
        keep_in(&folder.path().join("reports"));
        let program = folder.path().join("program");
        // SAFETY: no other test of this program reads or writes its environment.
        unsafe { std::env::set_var("KITOKEY_SEND", &program) };
        let tried = |code: &str| {
            crate::app::sending::sent(folder.path(), "slack", "https://a.example", "m", false);
            crate::app::settings::judged("https://a.example", "m");
            let _ = crate::app::services::service_tried(("kitokey-summary", &program), "https://a.example/v1", "m", None, None);
            let seen: Vec<_> = kept().into_iter().filter(|seen| seen.code == code).collect();
            let seen: Vec<_> = seen.iter().map(|seen| (seen.program.as_str(), seen.count)).collect();
            assert_eq!(seen, [("kitokey-send", 2), ("kitokey-summary", 1)], "{code}");
        };
        tried("not_started.missing");
        std::fs::write(
            &program,
            "#!/bin/sh\necho \"thread 'main' panicked at src/a.rs:1:1:\" >&2; exit 101\n",
        )
        .unwrap();
        std::fs::set_permissions(&program, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        tried("panic");
    }

    #[test]
    fn the_system_is_dark_only_when_the_window_reads_it_dark() {
        assert!(system_dark(Ok(tauri::Theme::Dark)));
        assert!(!system_dark(Ok(tauri::Theme::Light)));
        assert!(!system_dark(Err(tauri::Error::WindowNotFound)));
    }
}
