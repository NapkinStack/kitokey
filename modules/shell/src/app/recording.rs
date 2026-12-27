//! Recording: started, stopped, heard; the microphones and the sound check.

use std::sync::atomic::Ordering::Relaxed;

use crate::*;

/// What the small window shows (D22), asked ten times a second: whether a recording runs, for
/// how long, and each source's level now.
#[derive(serde::Serialize)]
pub(crate) struct Now {
    recording: bool,
    seconds: f64,
    levels: [f32; 2],
    /// The microphone and the output recorded now, as the system names them (D33).
    devices: [Option<String>; 2],
    /// Whether each side was heard, or why not (D49).
    checks: [recording::Check; 2],
    /// How long each side said silent has been, in seconds: the bar says it at two minutes (D90).
    silent_for: [Option<f64>; 2],
    /// The microphone chosen is not there: Auto stands in (D74).
    microphone_gone: bool,
    /// Whether the transcript is made at the stop, by itself: the small window says so then only.
    transcript_follows: bool,
    /// The meeting being recorded, once its folder holds its session: its context can be written
    /// (D59).
    meeting: Option<String>,
    /// Whether it is said confidential (D60).
    confidential: bool,
    /// The announcement to copy, the reminder on; none, the reminder off (D50).
    announcement: Option<&'static str>,
}

#[tauri::command]
pub(crate) fn recording_now(shell: State<'_, Shell>) -> Now {
    // One lock for both: a second `lock()` in the same expression waits on the first for ever.
    let (checks, silent_for) = {
        let checks = shell.checks.lock().unwrap();
        (checks.now(), checks.silent_for(Instant::now()))
    };
    let (started, levels) = *shell.meter.lock().unwrap();
    let recording = shell.recording.lock().unwrap().is_some();
    let meeting = shell
        .recorded
        .lock()
        .unwrap()
        .clone()
        .filter(|folder| recording && folder.join("session.json").is_file());
    let confidential = meeting.as_deref().is_some_and(confidential::marked);
    let settings = shell.settings();
    let spoken = meeting.as_deref().and_then(spoken::read).or(settings.meeting_language.clone());
    let announcement = settings.reminder.then(|| words::announcement(spoken.as_deref(), shell.language()));
    let meeting = meeting.map(|folder| named(&folder));
    Now {
        recording: shell.recording.lock().unwrap().is_some() && started.is_some(),
        seconds: started.map_or(0.0, |started| started.elapsed().as_secs_f64()),
        levels,
        devices: shell.devices.lock().unwrap().names(),
        checks,
        silent_for,
        microphone_gone: *shell.microphone_gone.lock().unwrap(),
        transcript_follows: shell.settings.lock().unwrap().after != settings::After::Nothing,
        meeting,
        confidential,
        announcement,
    }
}

/// The microphone chosen and what the system offers, as the small window's list shows them (D74).
#[derive(serde::Serialize)]
pub(crate) struct Microphones {
    chosen: Option<recording::Listed>,
    list: Vec<recording::Listed>,
    /// The list could not be read: said, Auto still there.
    unread: bool,
}

/// What capture lists now, on demand: nothing watches for a device, so that one arriving opens nothing.
/// Asynchronous: it waits on a program, up to some seconds.
#[tauri::command]
pub(crate) async fn microphones_listed(app: AppHandle) -> Microphones {
    // The choice as it is when asked: the page knows a choice made since, and keeps its own (D74).
    let settings = app.state::<Shell>().settings();
    let program = program("kitokey-capture", "KITOKEY_CAPTURE");
    let list = tauri::async_runtime::spawn_blocking(move || recording::microphones(&program)).await;
    let list = list.unwrap_or_else(|error| Err(std::io::Error::other(error.to_string())));
    let chosen = settings.microphone.map(|name| recording::Listed {
        description: settings.microphone_description.unwrap_or_else(|| name.clone()),
        name,
    });
    if let Err(error) = &list {
        tracing::warn!(detail = %error, "shell.microphones_unread");
    }
    Microphones {
        chosen,
        unread: list.is_err(),
        list: list.unwrap_or_default(),
    }
}

/// The microphone the next recordings take: one capture listed, or none for Auto.
#[tauri::command]
pub(crate) fn microphone_chosen(shell: State<'_, Shell>, name: Option<String>, description: Option<String>) -> Result<(), Told> {
    let _saving = shell.saving.lock().unwrap();
    let mut settings = shell.read_or_told()?;
    settings.microphone = name;
    settings.microphone_description = description.filter(|_| settings.microphone.is_some());
    shell.write_or_told(&settings)?;
    tracing::info!(auto = settings.microphone.is_none(), "shell.microphone_chosen");
    *shell.settings.lock().unwrap() = settings;
    Ok(())
}

/// « Vérifier le son » opened (D88): capture listens, the microphone the user chose or Auto, for the
/// window that asked. Never beside a recording — its meters are the bar's —: refused then, nothing opened.
#[tauri::command]
pub(crate) async fn sound_check_open(app: AppHandle, window: tauri::WebviewWindow) -> SoundCheckOpened {
    let shell = app.state::<Shell>();
    let microphone = shell.settings().microphone;
    let program = program("kitokey-capture", "KITOKEY_CAPTURE");
    let opened = sound_check::open(&shell.recording, &shell.sound_check, window.label(), || {
        sound_check::SoundCheck::start(&program, microphone.as_deref())
    });
    let before = match opened {
        Ok(before) => before,
        // A recording runs; or the panel closed while its listening started — stopped already.
        Err(sound_check::Refused::Recording | sound_check::Refused::Closed) => return SoundCheckOpened { opened: false },
        Err(sound_check::Refused::NotStarted(error)) => {
            tracing::error!(detail = %error, "shell.sound_check_failed");
            return SoundCheckOpened { opened: false };
        }
    };
    tracing::info!(auto = microphone.is_none(), "shell.sound_check_opened");
    if let Some(before) = before {
        before.stop();
    }
    // A panel that no longer asks — its page gone — leaves nothing open.
    let watched = app.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(250));
            let shell = watched.state::<Shell>();
            let mut slot = shell.sound_check.lock().unwrap();
            if !slot.is_open() {
                return;
            }
            if let Some(gone) = slot.abandoned(SOUND_CHECK_UNASKED) {
                drop(slot);
                tracing::info!("shell.sound_check_abandoned");
                gone.stop();
                return;
            }
        }
    });
    SoundCheckOpened { opened: true }
}

/// Whether the panel's capture listens: not while a recording runs, nor when it could not be started.
#[derive(serde::Serialize)]
pub(crate) struct SoundCheckOpened {
    opened: bool,
}

/// How long a panel may go without asking what is heard before it is taken for gone: it asks ten times a second.
pub(crate) const SOUND_CHECK_UNASKED: Duration = Duration::from_secs(2);

/// What the panel shows now (D88): each side's device and level, a headset's, the test sound heard, and
/// whether a call holds a microphone — no test sound then, it would reach the call.
#[derive(serde::Serialize)]
pub(crate) struct SoundChecked {
    open: bool,
    heard: sound_check::Heard,
    call: bool,
}

#[tauri::command]
pub(crate) fn sound_check_now(shell: State<'_, Shell>) -> SoundChecked {
    let heard = shell.sound_check.lock().unwrap().asked();
    SoundChecked {
        open: heard.is_some(),
        heard: heard.unwrap_or_default(),
        call: !shell.holders.lock().unwrap().is_empty(),
    }
}

/// A test sound is asked (D88): refused while a call holds a microphone; otherwise the meeting's side
/// is listened to for it from now on.
#[tauri::command]
pub(crate) fn sound_check_mark(shell: State<'_, Shell>) -> SoundCheckMarked {
    let call = !shell.holders.lock().unwrap().is_empty();
    let marked = shell.sound_check.lock().unwrap().mark(call);
    tracing::info!(marked, call, "shell.sound_check_test");
    SoundCheckMarked { marked }
}

/// Whether the test sound may play: never while a call holds a microphone, nor with nothing listening.
#[derive(serde::Serialize)]
pub(crate) struct SoundCheckMarked {
    marked: bool,
}

/// The panel closed (D88): capture stops listening, and has ended when this answers.
#[tauri::command]
pub(crate) async fn sound_check_close(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || sound_check_stopped(&app)).await;
}

/// Ends the listening, if any, and waits for it: before a recording starts, and when the panel closes.
pub(crate) fn sound_check_stopped(app: &AppHandle) {
    let check = app.state::<Shell>().sound_check.lock().unwrap().take();
    if let Some(check) = check {
        check.stop();
        tracing::info!("shell.sound_check_closed");
    }
}

/// A window's button: starts a recording, or stops the one running, as `start` says — what the button
/// said when it was pressed, a window sometimes late on what runs (#1955). Answers once a start is
/// decided, started or refused, without the window's thread waiting on it (D83).
#[tauri::command]
pub(crate) async fn record(app: AppHandle, start: bool) {
    if let Some(start) = ask_recording(&app, Some(start)) {
        let _ = tauri::async_runtime::spawn_blocking(move || start.join()).await;
    }
}

/// A step's program: beside this one, as an installation puts it — or, for whoever builds
/// Kitokey, where its variable says (`KITOKEY_CAPTURE`, `KITOKEY_TRANSCRIPTION`), or on the path.
pub(crate) fn program(name: &str, variable: &str) -> PathBuf {
    let name = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let beside = std::env::current_exe().ok().and_then(|own| Some(own.parent()?.join(&name)));
    std::env::var_os(variable)
        .map(PathBuf::from)
        .or_else(|| beside.filter(|path| path.is_file()))
        .unwrap_or_else(|| PathBuf::from(name))
}

/// Starts a recording when there is none, stops it when there is one: the menu's entry and
/// the global shortcut both come here.
pub(crate) fn toggle_recording(app: &AppHandle) {
    ask_recording(app, None);
}

/// A recording started (`start` true), stopped (false), or whichever of the two is not so (none said):
/// already so, nothing is done — a start asked never stops, a stop asked never starts (#1955). A stop is
/// done here and never judged; a start is decided on a thread of its own, which is returned: the licence
/// it reads may wait on the Store, and the window's thread, where the tray, the shortcut and the window
/// call this, never waits on it (D83).
pub(crate) fn ask_recording(app: &AppHandle, start: Option<bool>) -> Option<std::thread::JoinHandle<()>> {
    let shell = app.state::<Shell>();
    // The window the Store's dialogs belong to, asked before any lock is held (D83).
    let owner = owner(app);
    let mut pressed = shell.pressed.lock().unwrap();
    let mut recording = shell.recording.lock().unwrap();
    if start == Some(recording.is_some()) {
        return None;
    }
    if pressed.is_some_and(|last| last.elapsed() < Duration::from_millis(500)) {
        return None;
    }
    *pressed = Some(Instant::now());
    if let Some(running) = recording.as_mut() {
        // Told once: a recording that is stopping is not told again. A stop that cannot be
        // said means the program is already ending: its end is told by what it says.
        if !std::mem::replace(&mut *shell.stopping.lock().unwrap(), true) {
            let _ = running.stop();
            show(app, Shown::Stopping);
        }
        return None;
    }
    let app = app.clone();
    Some(std::thread::spawn(move || start_recording(&app, owner)))
}

/// A recording started, unless the trial refuses it — off the window's thread (`ask_recording`).
pub(crate) fn start_recording(app: &AppHandle, owner: licence::Owner) {
    let shell = app.state::<Shell>();
    // The settings as the file says them now: the user may have changed it by hand.
    let _ = shell.reread();
    let Settings { sessions, microphone, .. } = shell.settings();
    // Every start comes here — the window's, the tray's, the shortcut's, a call's offer —: the
    // trial is judged once, on the licence read now (D83), no lock held while the Store answers.
    let licence = shell.licence(owner);
    let mut recording = shell.recording.lock().unwrap();
    // Started meanwhile, by another start decided first: left as it is.
    if recording.is_some() {
        return;
    }
    if shell.refuses(&licence, &sessions) {
        tracing::info!("shell.recording_refused");
        drop(recording);
        // Said in the full window, which the small one has no room for: brought forward, or opened,
        // on this gesture of the user — once the command that asked has answered.
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || show_full(&handle));
        return;
    }
    // Never listening during a recording (`recording/v1`): the panel's capture ends first (D88).
    sound_check_stopped(app);
    if let Err(error) = sessions::writable(&sessions) {
        tracing::error!(detail = %error, "shell.sessions_refused");
        errors::steps::failed("meetings.unwritable", &error.to_string(), None);
        return tell(
            app,
            &words::trouble(&Trouble::NoFolder(sessions.display().to_string()), shell.language()),
        );
    }
    let started = Recording::start(&program("kitokey-capture", "KITOKEY_CAPTURE"), &sessions, microphone.as_deref());
    match started {
        Ok((running, said)) => {
            *recording = Some(running);
            show(app, Shown::Recording);
            let app = app.clone();
            // On a trial licence, the meeting is counted as made here (PDR-0005).
            let trial = (licence == Ok(Licence::Trial)).then_some(sessions);
            std::thread::spawn(move || listen(&app, &said, trial.as_deref(), false));
        }
        Err(error) => tell(app, &words::trouble(&Trouble::NoRecorder(error.to_string()), shell.language())),
    }
}

/// Tells the user what a recording says, until it has ended; then the tray is at rest again.
/// `found`: a recording found running (#773), started already, which says nothing but its end.
pub(crate) fn listen(app: &AppHandle, said: &Receiver<Said>, trial: Option<&Path>, found: bool) {
    let shell = app.state::<Shell>();
    let mut started = found;
    let mut stopped = None;
    // What the devices are: what is said of one gone, or back, depends on the other.
    let mut sides = words::Sides::default();
    for event in said {
        started |= matches!(event, Said::Started(..));
        shell.devices.lock().unwrap().heard(&event);
        shell.checks.lock().unwrap().heard(&event);
        errors::shorter::RECORDED.heard(&event, Instant::now());
        match &event {
            Said::MicrophoneGone => *shell.microphone_gone.lock().unwrap() = true,
            Said::MicrophoneBack => *shell.microphone_gone.lock().unwrap() = false,
            _ => {}
        }
        if let Said::Started(folder, ..) = &event {
            if let (Some(meetings), Some(name)) = (trial, folder.file_name().and_then(|name| name.to_str()))
                && let Err(error) = trial::made(meetings, name)
            {
                tracing::warn!(kind = ?error.kind(), "shell.trial_not_counted");
            }
            // The context typed before the start, the meeting's own once its folder holds its session
            // (D91) — written before the bar is told of the meeting, which then reads it there.
            let mut next = shell.next_context.lock().unwrap();
            match context::taken(folder, &mut next) {
                Ok(()) => {
                    if let Some(Err(error)) = next_file().map(|file| context::keep_next(&file, "")) {
                        tracing::error!(kind = ?error.kind(), "shell.context_not_cleared");
                    }
                }
                Err(error) => tracing::error!(kind = ?error.kind(), "shell.context_not_taken"),
            }
            drop(next);
            // Kept beside the settings while it runs: a Kitokey started again finds it (#773).
            let kept = shell
                .recording
                .lock()
                .unwrap()
                .as_ref()
                .and_then(|running| recording::Kept::of(running.id(), folder));
            if let (Some(file), Some(kept)) = (recording_file(), kept)
                && let Err(error) = recording::keep(&file, &kept)
            {
                tracing::warn!(kind = ?error.kind(), "shell.recording_not_kept");
            }
            *shell.recorded.lock().unwrap() = Some(folder.clone());
            // Another recording: the one before is no longer said by the bar (D92).
            shell.last.lock().unwrap().take();
            *shell.meter.lock().unwrap() = (Some(Instant::now()), [0.0, 0.0]);
            small_recording(app, true);
        }
        if let Said::Level(source, level) = &event {
            shell.meter.lock().unwrap().1[usize::from(*source == Source::Others)] = *level;
        }
        let notice = match &event {
            // Ended before it had started: nothing was recorded, and that is the trouble.
            Said::Failed(why) if !started => Some(words::trouble(&Trouble::NoRecorder(why.clone()), shell.language())),
            // A window of Kitokey seen: the stop is there already, no notification says it (D44).
            Said::Stopped(folder, _) if window_seen(app) => {
                if shell.settings().after != settings::After::Nothing {
                    stopped = Some(folder.clone());
                }
                None
            }
            Said::Stopped(folder, _) if shell.settings().after != settings::After::Nothing => {
                stopped = Some(folder.clone());
                words::of(&event, shell.settings().reminder, shell.language()).map(|notice| Notice {
                    body: format!("{} {}", notice.body, words::follows(shell.language())),
                    ..notice
                })
            }
            _ => sides.told(&event, shell.settings().reminder, shell.language()),
        };
        if let Some(notice) = notice {
            tell(app, &notice);
        }
    }
    if let Some(Err(error)) = recording_file().map(|file| recording::forget(&file)) {
        tracing::warn!(kind = ?error.kind(), "shell.recording_not_forgotten");
    }
    shell.recorded.lock().unwrap().take();
    *shell.meter.lock().unwrap() = (None, [0.0, 0.0]);
    *shell.devices.lock().unwrap() = recording::Devices::default();
    *shell.checks.lock().unwrap() = recording::Checks::default();
    *shell.microphone_gone.lock().unwrap() = false;
    // The small window comes back to rest, below the other windows again (D35).
    small_recording(app, false);
    let ended = shell.recording.lock().unwrap().take();
    *shell.stopping.lock().unwrap() = false;
    shell.ended.fetch_add(1, Relaxed);
    show(app, Shown::Idle);
    if *shell.leaving.lock().unwrap() {
        app.exit(0);
    }
    // Its output is closed: the program is ending. It is waited for here, however long it
    // takes, so that nothing of it is left in the system's table of programs.
    if let Some(ended) = ended {
        ended.wait();
    }
    tracks_kept(app);
    // Quitting, the stop's transcript is not begun: it is made from the menu next time.
    if let Some(folder) = stopped.filter(|_| !*shell.leaving.lock().unwrap()) {
        // Kept before its transcript is in line, however soon it ends: said by the bar at rest (D92).
        *shell.last.lock().unwrap() = Some((folder.clone(), false));
        transcribe(app, folder, Cancel::default());
    }
}

/// Puts a session in line for its transcript, once — made again as a *Refaire…* asked, the
/// newer ask kept when it is asked again.
pub(crate) fn wait(shell: &Shell, folder: PathBuf, again: Option<Again>, cancel: Cancel) {
    let mut waiting = shell.waiting.lock().unwrap();
    match waiting.iter_mut().find(|(queued, ..)| *queued == folder) {
        Some((_, chosen, _)) if again.is_some() => *chosen = again,
        Some(_) => {}
        None => waiting.push_back((folder, again, cancel)),
    }
}

/// A transcript begun: what makes it, said on its page; its last failure gone.
pub(crate) fn hearing(shell: &Shell, folder: &Path, hearer: &Hearer) {
    *shell.hearing.lock().unwrap() = Some(folder.to_path_buf());
    *shell.hearing_by.lock().unwrap() = Some((hearer.name(), Instant::now()));
    *shell.hearing_host.lock().unwrap() = match hearer {
        // A service on this computer sends nothing away (D60).
        Hearer::Service { provider, .. } if !providers::local(provider) => providers::host(provider),
        _ => None,
    };
    shell.transcripts_failed.lock().unwrap().remove(folder);
    shell.stopped.lock().unwrap().remove(folder);
}

/// How a transcript's making ended, for what follows it.
#[derive(PartialEq)]
pub(crate) enum Heard {
    /// Written, or failed: told, and what follows it made.
    Ended,
    /// Ended because its meeting was said confidential, to be made again here: no failure (D60).
    Here,
    /// Cancelled by the user (D92): no failure, nothing told, nothing made after it.
    Cancelled,
}

/// A transcript ended: counted when written, its reason kept when not — said on its page —, or
/// said stopped when its own token was cancelled.
pub(crate) fn heard(shell: &Shell, folder: &Path, made: &Made, cancelled: bool) -> Heard {
    shell.hearing.lock().unwrap().take();
    let by = shell.hearing_by.lock().unwrap().take();
    shell.hearing_host.lock().unwrap().take();
    if matches!(made, Made::Written(_)) {
        errors::shorter::judged(folder, by.as_ref().map(|(model, _)| model.as_str()));
        measured(shell, Step::Transcript, folder, by);
    }
    let here = shell.heard_here.lock().unwrap().remove(folder);
    // Written all the same, as it was cancelled: written it is — never a whole one thrown away.
    let cancelled = cancelled && !matches!(made, Made::Written(_));
    if cancelled {
        shell.stopped.lock().unwrap().insert(folder.to_path_buf(), "transcript");
    }
    match made {
        Made::Written(_) => *shell.transcripts_made.lock().unwrap().entry(folder.to_path_buf()).or_default() += 1,
        Made::Failed(..) if here || cancelled => {}
        Made::Failed(why, cause) => {
            let why = if why.trim().is_empty() {
                "kitokey-transcription stopped without saying why"
            } else {
                why
            };
            shell
                .transcripts_failed
                .lock()
                .unwrap()
                .insert(folder.to_path_buf(), (why.to_string(), *cause));
        }
    }
    // No transcript for its voices to follow: another gesture asks for them (D239).
    if let Made::Failed(..) = made {
        shell.voices.forgotten(folder);
    }
    match (cancelled, here) {
        (true, _) => Heard::Cancelled,
        (false, true) => Heard::Here,
        (false, false) => Heard::Ended,
    }
}

/// The tracks a recording left as WAV kept as FLAC, on a thread of its own, once no recording, transcript, voices or minutes
/// is under way or waiting, nor the names looked for (D278): at Kitokey's start, and after each recording.
pub(crate) fn tracks_kept(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let shell = app.state::<Shell>();
        shell.keeping.take_up(
            &program("kitokey-capture", "KITOKEY_CAPTURE"),
            &|| shell.settings().sessions,
            &|| names_held(&shell) || shell.names.running(),
        );
    });
}
